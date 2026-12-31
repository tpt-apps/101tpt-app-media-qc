//! Cadence-backed standalone audio inspection for TPT Media QC.
//!
//! Cadence owns WAV, AIFF/AIFC and FLAC decoding; this adapter reduces decoded
//! PCM to the stable [`tpt_app_media_qc_model::inspection::Inspection`] model.
//! Audio is decoded in fixed-size blocks, so file length does not determine
//! memory use. True peak (BS.1770-4 Annex 2 oversampling) and gated integrated
//! loudness (BS.1770-4 K-weighting) are measured inline from the same blocks;
//! loudness range (EBU Tech 3342) is measured from the same blocks.

use std::fs::File;
use std::path::Path;

use tpt_app_media_qc_core::error::{Error, Result};
use tpt_app_media_qc_model::asset::{Asset, StreamKind};
use tpt_app_media_qc_model::inspection::{AudioMeasurements, Inspection};
use tpt_app_media_qc_model::TimeRange;
use tpt_app_media_qc_pipeline::{InspectionLevel, Inspector};
use tpt_av_cadence_aiff::AiffDecoder;
use tpt_av_cadence_core::{CadenceError, Decoder};
use tpt_av_cadence_flac::FlacDecoder;
use tpt_av_cadence_opus::packet::parse_packet;
use tpt_av_cadence_opus::{celt_frame_size, OpusDecoder};
use tpt_av_cadence_wav::WavDecoder;
use tpt_kinetix_core::codec::{CodecId, MediaType};
use tpt_kinetix_demux::{Demuxer, MkvDemuxer, Mp4Demuxer, TsDemuxer};

use crate::loudness::{LoudnessMeter, TruePeakMeter};
use crate::{is_iso_bmff, is_mkv, is_mpeg_ts, DEFAULT_MAX_DECODE_INPUT_BYTES};

const DECODE_BUFFER_FRAMES: usize = 4096;
const MAX_AUDIO_CHANNELS: usize = 64;
const DIGITAL_SILENCE_DB: f64 = -300.0;
const OPUS_RATE_HZ: u32 = 48_000;
const MAX_OPUS_CHANNELS: u64 = 2;

/// Measurement-only audio analysis settings. Rule thresholds remain in the QC
/// profile; this configuration controls how raw measurements are detected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioAnalyzerConfig {
    /// Frames at or below this peak level are candidates for silence.
    pub silence_threshold_db: f64,
    /// Do not retain shorter silence ranges, avoiding millisecond zero-length
    /// segments at high sample rates.
    pub silence_min_duration_ms: u64,
    /// Maximum retained silence ranges. Further ranges set
    /// `silence_truncated`, which makes the silence rule inconclusive.
    pub max_silence_ranges: usize,
}

impl Default for AudioAnalyzerConfig {
    fn default() -> Self {
        Self {
            silence_threshold_db: -60.0,
            silence_min_duration_ms: 1,
            max_silence_ranges: 65_536,
        }
    }
}

/// Full-decode inspector for standalone audio files supported by Cadence.
#[derive(Clone, Copy, Debug, Default)]
pub struct CadenceAudioInspector {
    config: AudioAnalyzerConfig,
}

impl CadenceAudioInspector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_config(config: AudioAnalyzerConfig) -> Self {
        Self { config }
    }

    fn decode_file(
        &self,
        asset: &Asset,
        stream_idx: u64,
    ) -> std::result::Result<AudioMeasurements, AudioDecodeFailure> {
        let extension = path_extension(&asset.path).ok_or_else(|| {
            AudioDecodeFailure::Unsupported(
                "audio file has no extension; use WAV, AIFF/AIFC or FLAC".into(),
            )
        })?;
        let file =
            File::open(&asset.path).map_err(|error| AudioDecodeFailure::Failed(error.into()))?;

        match extension.as_str() {
            "wav" | "wave" => self.decode_with(
                WavDecoder::from_source(Box::new(file)).map_err(AudioDecodeFailure::from)?,
                stream_idx,
            ),
            "aif" | "aiff" | "aifc" => self.decode_with(
                AiffDecoder::from_source(Box::new(file)).map_err(AudioDecodeFailure::from)?,
                stream_idx,
            ),
            "flac" => self.decode_with(
                FlacDecoder::from_source(Box::new(file)).map_err(AudioDecodeFailure::from)?,
                stream_idx,
            ),
            _ => Err(AudioDecodeFailure::Unsupported(format!(
                "Cadence audio adapter does not decode .{extension}; supported standalone containers are WAV, AIFF/AIFC and FLAC"
            ))),
        }
    }

    fn decode_with<D: Decoder>(
        &self,
        mut decoder: D,
        stream_idx: u64,
    ) -> std::result::Result<AudioMeasurements, AudioDecodeFailure> {
        let (sample_rate, channels) = {
            let info = decoder.info();
            (info.sample_rate, usize::from(info.channels))
        };
        if channels == 0 || channels > MAX_AUDIO_CHANNELS {
            return Err(AudioDecodeFailure::Unsupported(format!(
                "audio channel count {channels} is outside the supported range 1..={MAX_AUDIO_CHANNELS}"
            )));
        }

        let mut samples = vec![0.0f32; DECODE_BUFFER_FRAMES * channels];
        let mut analyzer = AudioFrameAnalyzer::new(stream_idx, sample_rate, channels, self.config)?;
        loop {
            let frames = decoder
                .decode(&mut samples)
                .map_err(AudioDecodeFailure::from)?;
            if frames == 0 {
                break;
            }
            let decoded_samples = frames.checked_mul(channels).ok_or_else(|| {
                AudioDecodeFailure::Failed(Error::Probe(
                    "Cadence returned an overflowing audio sample-frame count".into(),
                ))
            })?;
            if decoded_samples > samples.len() {
                return Err(AudioDecodeFailure::Failed(Error::Probe(
                    "Cadence returned more audio samples than its output buffer can hold".into(),
                )));
            }
            analyzer.push(&samples[..decoded_samples])?;
        }
        if analyzer.frame_count == 0 {
            return Err(AudioDecodeFailure::Failed(Error::Probe(
                "Cadence audio decoder produced no sample frames".into(),
            )));
        }
        Ok(analyzer.finish())
    }
}

#[derive(Debug)]
enum AudioDecodeFailure {
    Unsupported(String),
    Failed(Error),
}

impl From<CadenceError> for AudioDecodeFailure {
    fn from(error: CadenceError) -> Self {
        match error {
            CadenceError::UnsupportedFeature(reason) => Self::Unsupported(reason),
            other => Self::Failed(Error::Probe(format!(
                "Cadence audio decode failed: {other}"
            ))),
        }
    }
}

fn path_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
}

struct AudioFrameAnalyzer {
    stream_idx: u64,
    sample_rate: u32,
    channels: usize,
    silence_threshold_linear: f64,
    silence_min_duration_ms: u64,
    max_silence_ranges: usize,
    frame_count: u64,
    sample_count: u64,
    peak: f64,
    clipping_events: u64,
    sample_sum: f64,
    left_right_sum: f64,
    left_square_sum: f64,
    right_square_sum: f64,
    silence_start: Option<u64>,
    silence: Vec<TimeRange>,
    silence_truncated: bool,
    /// ITU-R BS.1770-4 gated loudness, driven from the same blocks.
    loudness: LoudnessMeter,
    /// ITU-R BS.1770-4 Annex 2 true-peak, driven from the same blocks.
    true_peak: TruePeakMeter,
}

impl AudioFrameAnalyzer {
    fn new(
        stream_idx: u64,
        sample_rate: u32,
        channels: usize,
        config: AudioAnalyzerConfig,
    ) -> std::result::Result<Self, AudioDecodeFailure> {
        if sample_rate == 0 {
            return Err(AudioDecodeFailure::Failed(Error::Probe(
                "Cadence returned a zero audio sample rate".into(),
            )));
        }
        let silence_threshold_linear = if config.silence_threshold_db.is_finite() {
            10f64
                .powf(config.silence_threshold_db / 20.0)
                .clamp(0.0, 1.0)
        } else {
            0.0
        };
        Ok(Self {
            stream_idx,
            sample_rate,
            channels,
            silence_threshold_linear,
            silence_min_duration_ms: config.silence_min_duration_ms,
            max_silence_ranges: config.max_silence_ranges,
            frame_count: 0,
            sample_count: 0,
            peak: 0.0,
            clipping_events: 0,
            sample_sum: 0.0,
            left_right_sum: 0.0,
            left_square_sum: 0.0,
            right_square_sum: 0.0,
            silence_start: None,
            silence: Vec::new(),
            silence_truncated: false,
            loudness: LoudnessMeter::new(sample_rate, channels),
            true_peak: TruePeakMeter::new(channels),
        })
    }

    fn push(&mut self, samples: &[f32]) -> std::result::Result<(), AudioDecodeFailure> {
        if samples.len() % self.channels != 0 {
            return Err(AudioDecodeFailure::Failed(Error::Probe(
                "Cadence returned an incomplete audio sample frame".into(),
            )));
        }

        for frame in samples.chunks_exact(self.channels) {
            let mut frame_peak = 0.0f64;
            for sample in frame {
                let value = f64::from(*sample);
                if !value.is_finite() {
                    return Err(AudioDecodeFailure::Failed(Error::Probe(
                        "Cadence returned a non-finite audio sample".into(),
                    )));
                }
                let magnitude = value.abs();
                frame_peak = frame_peak.max(magnitude);
                self.peak = self.peak.max(magnitude);
                self.clipping_events = self
                    .clipping_events
                    .saturating_add((magnitude >= 1.0) as u64);
                self.sample_sum += value;
                self.sample_count = self.sample_count.saturating_add(1);
            }
            if self.channels == 2 {
                let left = f64::from(frame[0]);
                let right = f64::from(frame[1]);
                self.left_right_sum += left * right;
                self.left_square_sum += left * left;
                self.right_square_sum += right * right;
            }

            if frame_peak <= self.silence_threshold_linear {
                self.silence_start.get_or_insert(self.frame_count);
            } else {
                self.flush_silence(self.frame_count);
            }
            self.loudness.push_frame(frame);
            self.true_peak.push_frame(frame);
            self.frame_count = self.frame_count.saturating_add(1);
        }
        Ok(())
    }

    fn flush_silence(&mut self, end_frame: u64) {
        let Some(start_frame) = self.silence_start.take() else {
            return;
        };
        let start_ms = frame_timestamp_ms(start_frame, self.sample_rate);
        let end_ms = frame_timestamp_ms(end_frame, self.sample_rate);
        if end_ms.saturating_sub(start_ms) >= self.silence_min_duration_ms {
            if self.silence.len() < self.max_silence_ranges {
                self.silence.push(TimeRange::new(start_ms, end_ms));
            } else {
                self.silence_truncated = true;
            }
        }
    }

    fn finish(mut self) -> AudioMeasurements {
        self.flush_silence(self.frame_count);
        let peak_db = if self.peak > 0.0 {
            20.0 * self.peak.log10()
        } else {
            DIGITAL_SILENCE_DB
        };
        let dc_offset_percent = (self.sample_count > 0)
            .then(|| (self.sample_sum / self.sample_count as f64 * 100.0).clamp(-100.0, 100.0));
        let phase_correlation = (self.channels == 2)
            .then(|| {
                let denominator = (self.left_square_sum * self.right_square_sum).sqrt();
                (denominator > 0.0).then(|| (self.left_right_sum / denominator).clamp(-1.0, 1.0))
            })
            .flatten();

        let loudness_lufs = self.loudness.integrated_loudness_lufs();
        let true_peak = self.true_peak.finish();
        let true_peak_db = (true_peak > 0.0).then(|| 20.0 * true_peak.log10());

        AudioMeasurements {
            stream_idx: self.stream_idx,
            decoded_frame_count: Some(self.frame_count),
            decode_errors: 0,
            silence: self.silence,
            silence_truncated: self.silence_truncated,
            clipping_events: self.clipping_events,
            peak_db: Some(peak_db),
            true_peak_db,
            loudness_lufs,
            loudness_range_lu: self.loudness.loudness_range_lu(),
            phase_correlation,
            dc_offset_percent,
        }
    }
}

fn frame_timestamp_ms(frame: u64, sample_rate: u32) -> u64 {
    let timestamp = (frame as u128 * 1000 + sample_rate as u128 / 2) / sample_rate as u128;
    timestamp.min(u64::MAX as u128) as u64
}

impl Inspector for CadenceAudioInspector {
    fn name(&self) -> &str {
        "tpt-cadence-audio"
    }

    fn inspect_metadata(&self, _asset: &Asset) -> Result<Inspection> {
        Err(Error::Unsupported(
            "CadenceAudioInspector provides audio decode; use a metadata inspector for pass 1"
                .into(),
        ))
    }

    fn inspect_decode(
        &self,
        asset: &Asset,
        metadata: &Inspection,
        level: InspectionLevel,
    ) -> Result<Inspection> {
        if level != InspectionLevel::Full {
            return Ok(metadata.clone());
        }
        // Opus inside a container is decoded from its packets, in process.
        if let Some(target) = opus_target(metadata) {
            let outcome = self.decode_embedded_opus(asset, target);
            return Ok(finish_audio_decode(
                metadata,
                target.stream_idx,
                outcome,
                path_extension(&asset.path),
            ));
        }
        let Some(stream_idx) = metadata.audio.iter().map(|audio| audio.stream_idx).min() else {
            let mut inspection = metadata.clone();
            inspection.diagnostics.insert(
                "audio_decode".into(),
                serde_json::json!({
                    "status": "not_applicable",
                    "reason": "metadata inspection reported no audio streams",
                }),
            );
            return Ok(inspection);
        };

        let outcome = self.decode_file(asset, stream_idx);
        Ok(finish_audio_decode(
            metadata,
            stream_idx,
            outcome,
            path_extension(&asset.path),
        ))
    }
}

impl CadenceAudioInspector {
    fn decode_embedded_opus(
        &self,
        asset: &Asset,
        target: OpusTarget,
    ) -> std::result::Result<AudioMeasurements, AudioDecodeFailure> {
        if asset.size_bytes > DEFAULT_MAX_DECODE_INPUT_BYTES {
            return Err(AudioDecodeFailure::Unsupported(format!(
                "file is {} bytes; the in-memory demuxer limit is {DEFAULT_MAX_DECODE_INPUT_BYTES} bytes",
                asset.size_bytes
            )));
        }
        let bytes = std::fs::read(&asset.path)
            .map_err(|error| AudioDecodeFailure::Failed(error.into()))?;
        decode_opus_track(bytes, target, self.config)
    }
}

/// Turns a decode outcome into the inspection: measurements replace the
/// metadata entry for `stream_idx`, and `audio_decode` records the status.
fn finish_audio_decode(
    metadata: &Inspection,
    stream_idx: u64,
    outcome: std::result::Result<AudioMeasurements, AudioDecodeFailure>,
    container: Option<String>,
) -> Inspection {
    match outcome {
        Ok(measurement) => {
            let mut decoded = metadata.clone();
            decoded.audio.retain(|audio| audio.stream_idx != stream_idx);
            decoded.audio.push(measurement);
            decoded.audio.sort_by_key(|audio| audio.stream_idx);
            let (frames, silence_limit) = decoded
                .audio_for(stream_idx)
                .map_or((None, false), |audio| {
                    (audio.decoded_frame_count, audio.silence_truncated)
                });
            decoded.diagnostics.insert(
                "audio_decode".into(),
                serde_json::json!({
                    "status": "complete",
                    "backend": "tpt-cadence",
                    "container": container,
                    "frames": frames,
                    "measurements": [
                        "silence",
                        "clipping",
                        "sample_peak",
                        "phase_correlation_stereo",
                        "dc_offset",
                        "true_peak",
                        "bs1770_loudness",
                        "loudness_range"
                    ],
                    "unmeasured": [],
                    "silence_range_limit_reached": silence_limit
                }),
            );
            decoded
        }
        Err(AudioDecodeFailure::Unsupported(reason)) => {
            incomplete_audio_inspection(metadata, stream_idx, &reason, false)
        }
        Err(AudioDecodeFailure::Failed(error)) => {
            incomplete_audio_inspection(metadata, stream_idx, &error.to_string(), true)
        }
    }
}

fn incomplete_audio_inspection(
    metadata: &Inspection,
    stream_idx: u64,
    reason: &str,
    count_decode_error: bool,
) -> Inspection {
    let mut inspection = metadata.clone();
    if count_decode_error {
        if let Some(audio) = inspection
            .audio
            .iter_mut()
            .find(|audio| audio.stream_idx == stream_idx)
        {
            audio.decoded_frame_count = Some(0);
            audio.decode_errors = audio.decode_errors.saturating_add(1);
        }
    }
    inspection.diagnostics.insert(
        "audio_decode".into(),
        serde_json::json!({
            "status": "incomplete",
            "backend": "tpt-cadence",
            "reason": reason,
            "decode_error_recorded": count_decode_error
        }),
    );
    inspection
}

// ---------------------------------------------------------------------------
// Opus inside MP4, Matroska/WebM and MPEG-TS
// ---------------------------------------------------------------------------

/// The Opus stream the metadata pass chose.
#[derive(Clone, Copy, Debug)]
struct OpusTarget {
    stream_idx: u64,
    /// The container's own identifier (track id, track number or PID).
    native_id: u64,
    channels: Option<u64>,
}

fn opus_target(metadata: &Inspection) -> Option<OpusTarget> {
    metadata.streams.iter().find_map(|stream| {
        if stream.kind != StreamKind::Audio || stream.codec.as_deref() != Some("opus") {
            return None;
        }
        let native_id: u64 = stream.metadata.get("native_id")?.parse().ok()?;
        Some(OpusTarget {
            stream_idx: stream.index.as_u64(),
            native_id,
            channels: stream.channels,
        })
    })
}

/// Demuxes `bytes` and returns the demuxer with the packet stream id of the
/// Opus track: the chosen one by native id, else the first Opus track.
fn demux_opus(
    bytes: Vec<u8>,
    target: OpusTarget,
) -> std::result::Result<(Box<dyn Demuxer>, u32, bool), AudioDecodeFailure> {
    fn demux_error(container: &str, error: impl std::fmt::Display) -> AudioDecodeFailure {
        AudioDecodeFailure::Failed(Error::Probe(format!(
            "Kinetix {container} demux failed: {error}"
        )))
    }

    // Each Opus track as `(native id, Packet::stream_index)`.
    // MPEG-TS packets carry Opus control headers (see `split_ts_opus`).
    let framed = is_mpeg_ts(&bytes) && !is_mkv(&bytes) && !is_iso_bmff(&bytes);
    let (tracks, demuxer): (Vec<(u64, u32)>, Box<dyn Demuxer>) = if is_mkv(&bytes) {
        let demuxer = MkvDemuxer::new(bytes).map_err(|e| demux_error("MKV", e))?;
        let tracks: Vec<(u64, u32)> = demuxer
            .tracks()
            .iter()
            .filter(|t| t.codec_id == "A_OPUS")
            .map(|t| (u64::from(t.track_number), t.track_number as u32))
            .collect();
        (tracks, Box::new(demuxer) as Box<dyn Demuxer>)
    } else if is_iso_bmff(&bytes) {
        let demuxer = Mp4Demuxer::new(bytes).map_err(|e| demux_error("MP4", e))?;
        let tracks: Vec<(u64, u32)> = demuxer
            .tracks()
            .iter()
            .enumerate()
            .filter(|(_, t)| t.media_type == MediaType::Audio && t.codec == Some(CodecId::Opus))
            .map(|(index, t)| (u64::from(t.track_id), index as u32))
            .collect();
        (tracks, Box::new(demuxer) as Box<dyn Demuxer>)
    } else if is_mpeg_ts(&bytes) {
        let demuxer = TsDemuxer::new(bytes).map_err(|e| demux_error("MPEG-TS", e))?;
        let tracks: Vec<(u64, u32)> = demuxer
            .streams()
            .iter()
            .filter(|s| s.media_type == MediaType::Audio && s.codec == Some(CodecId::Opus))
            .map(|s| (u64::from(s.pid), u32::from(s.pid)))
            .collect();
        (tracks, Box::new(demuxer) as Box<dyn Demuxer>)
    } else {
        return Err(AudioDecodeFailure::Unsupported(
            "Opus decode supports MP4, Matroska/WebM and MPEG-TS containers".into(),
        ));
    };

    let chosen = tracks
        .iter()
        .copied()
        .find(|(id, _)| *id == target.native_id)
        .or_else(|| tracks.first().copied());
    match chosen {
        Some((_, packet_stream)) => Ok((demuxer, packet_stream, framed)),
        None => Err(AudioDecodeFailure::Unsupported(
            "the container holds no Opus track".into(),
        )),
    }
}

/// Splits one MPEG-TS PES payload into Opus packets. Each packet is preceded by
/// a control header: `0x7F`, then `0xE0` with bit 0x10 for start trim, 0x08 for
/// end trim and 0x04 for a control extension. The packet length follows as
/// lacing bytes (a run of `0xFF`, then one byte below 255), then one 16-bit trim
/// value per flag, then the packet. Trim values are read past, not applied.
fn split_ts_opus(data: &[u8]) -> std::result::Result<Vec<&[u8]>, AudioDecodeFailure> {
    let malformed = || {
        AudioDecodeFailure::Failed(Error::Probe(
            "malformed Opus control header in an MPEG-TS PES packet".into(),
        ))
    };
    let mut packets = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        let (&sync, &flags) = match (data.get(i), data.get(i + 1)) {
            (Some(sync), Some(flags)) => (sync, flags),
            _ => return Err(malformed()),
        };
        if sync != 0x7F || flags & 0xE0 != 0xE0 {
            return Err(malformed());
        }
        if flags & 0x04 != 0 {
            return Err(AudioDecodeFailure::Unsupported(
                "Opus control-header extensions are not decoded".into(),
            ));
        }
        i += 2;
        let mut len = 0usize;
        loop {
            let byte = *data.get(i).ok_or_else(malformed)?;
            i += 1;
            len += usize::from(byte);
            if byte < 255 {
                break;
            }
        }
        if flags & 0x10 != 0 {
            i += 2;
        }
        if flags & 0x08 != 0 {
            i += 2;
        }
        let payload = data.get(i..i + len).ok_or_else(malformed)?;
        packets.push(payload);
        i += len;
    }
    Ok(packets)
}

/// Decodes the Opus track to measurements. Opus renders at 48 kHz; the decoder
/// output is mono or stereo, so wider layouts are reported as unsupported.
/// Pre-skip priming samples (a few milliseconds) are measured like the rest.
fn decode_opus_track(
    bytes: Vec<u8>,
    target: OpusTarget,
    config: AudioAnalyzerConfig,
) -> std::result::Result<AudioMeasurements, AudioDecodeFailure> {
    if let Some(channels) = target.channels {
        if channels == 0 || channels > MAX_OPUS_CHANNELS {
            return Err(AudioDecodeFailure::Unsupported(format!(
                "Opus stream has {channels} channels; only mono and stereo Opus is decoded"
            )));
        }
    }
    let (mut demuxer, packet_stream, framed) = demux_opus(bytes, target)?;

    // Decoder, channel count and analyzer, created from the first packet.
    let mut state: Option<(OpusDecoder, usize, AudioFrameAnalyzer)> = None;
    loop {
        let packet = match demuxer.read_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(error) => {
                return Err(AudioDecodeFailure::Failed(Error::Probe(format!(
                    "Kinetix demux failed: {error}"
                ))))
            }
        };
        if packet.stream_index != packet_stream {
            continue;
        }
        let payloads: Vec<&[u8]> = if framed {
            split_ts_opus(&packet.data)?
        } else {
            vec![&packet.data[..]]
        };
        for payload in payloads {
            let parsed = parse_packet(payload)?;
            if state.is_none() {
                let channels = if parsed.toc.stereo { 2 } else { 1 };
                state = Some((
                    OpusDecoder::new(channels)?,
                    channels,
                    AudioFrameAnalyzer::new(target.stream_idx, OPUS_RATE_HZ, channels, config)?,
                ));
            }
            let Some((decoder, channels, analyzer)) = state.as_mut() else {
                break;
            };
            let buffer_len = parsed.frame_count() * celt_frame_size(&parsed) * *channels;
            let mut pcm = vec![0.0f32; buffer_len];
            let per_channel = decoder.decode_packet(&parsed, payload, &mut pcm)?;
            analyzer.push(&pcm[..per_channel * *channels])?;
        }
    }

    let Some((_, _, analyzer)) = state else {
        return Err(AudioDecodeFailure::Failed(Error::Probe(
            "the Opus track has no packets".into(),
        )));
    };
    if analyzer.frame_count == 0 {
        return Err(AudioDecodeFailure::Failed(Error::Probe(
            "Cadence Opus decoder produced no sample frames".into(),
        )));
    }
    Ok(analyzer.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tpt_app_media_qc_model::asset::{AssetFingerprint, Stream};
    use tpt_app_media_qc_model::inspection::{ContainerInspection, ContainerValidity};

    #[test]
    fn cadence_decodes_a_streaming_wav_into_explicit_measurements() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture.wav");
        let mut samples = vec![0.0; 3_000];
        samples.push(1.0);
        let bytes = fixture_wav(&samples);
        std::fs::write(&path, &bytes).unwrap();
        let asset = test_asset(path, bytes.len() as u64);
        let metadata = Inspection {
            container: ContainerInspection {
                validity: ContainerValidity::Ok,
                ..Default::default()
            },
            audio: vec![AudioMeasurements {
                stream_idx: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let decoded = CadenceAudioInspector::new()
            .inspect_decode(&asset, &metadata, InspectionLevel::Full)
            .unwrap();
        let audio = decoded.audio_for(0).unwrap();
        assert_eq!(audio.decoded_frame_count, Some(3_001));
        assert_eq!(audio.decode_errors, 0);
        assert_eq!(audio.clipping_events, 0);
        assert!(audio.peak_db.unwrap() < 0.0);
        assert_eq!(audio.silence, vec![TimeRange::new(0, 375)]);
        // 375 ms is shorter than a 400 ms BS.1770 gating block, so loudness is
        // deliberately unmeasured.
        assert_eq!(audio.loudness_lufs, None);
        // The full-scale sample sets the *sample* peak at 0 dBFS (within i16
        // quantisation). Its band-limited reconstruction is spread across the
        // oversampling grid, so true peak sits below it; intersample accuracy
        // is pinned by the tone/square-wave references in `loudness::tests`.
        assert!(audio.peak_db.unwrap().abs() < 0.01);
        assert!(
            audio.true_peak_db.expect("true peak must be measured") < 0.0,
            "an isolated impulse must not reconstruct above full scale"
        );
        assert!(!audio.silence_truncated);
        assert_eq!(decoded.diagnostics["audio_decode"]["status"], "complete");
    }

    #[test]
    fn cadence_measures_stereo_phase_and_dc_offset() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture-stereo.wav");
        let bytes = fixture_stereo_wav(&[0.5, -0.5, 0.25, -0.25]);
        std::fs::write(&path, &bytes).unwrap();
        let asset = test_asset(path, bytes.len() as u64);
        let metadata = Inspection {
            container: ContainerInspection {
                validity: ContainerValidity::Ok,
                ..Default::default()
            },
            audio: vec![AudioMeasurements {
                stream_idx: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let decoded = CadenceAudioInspector::new()
            .inspect_decode(&asset, &metadata, InspectionLevel::Full)
            .unwrap();
        let audio = decoded.audio_for(0).unwrap();
        assert_eq!(audio.decoded_frame_count, Some(2));
        assert_eq!(audio.phase_correlation, Some(-1.0));
        assert_eq!(audio.dc_offset_percent, Some(0.0));
        assert!(audio.silence.is_empty());
    }

    #[test]
    fn silence_ranges_are_bounded_and_mark_incomplete() {
        let config = AudioAnalyzerConfig {
            max_silence_ranges: 1,
            ..AudioAnalyzerConfig::default()
        };
        let mut analyzer = AudioFrameAnalyzer::new(0, 1_000, 1, config).unwrap();
        analyzer.push(&[0.0, 1.0, 0.0, 1.0, 0.0]).unwrap();
        let measurement = analyzer.finish();
        assert_eq!(measurement.silence.len(), 1);
        assert!(measurement.silence_truncated);
    }

    #[test]
    fn cadence_reports_gated_loudness_and_true_peak() {
        // Four seconds of 48 kHz stereo at 0.5·sin(2π·1000·t). The reference
        // values come from `ffmpeg -af ebur128=peak=true` on this exact signal
        // (I = −6.0 LUFS, true peak = −6.0 dBTP).
        let sample_rate = 48_000u32;
        let channels = 2u16;
        let frames = (sample_rate * 4) as usize;
        let mut samples = Vec::with_capacity(frames * channels as usize);
        for frame in 0..frames {
            let phase = 2.0 * std::f64::consts::PI * 1000.0 * frame as f64 / sample_rate as f64;
            let value = (0.5 * phase.sin()) as f32;
            samples.push(value);
            samples.push(value);
        }
        let bytes = fixture_pcm_wav_at(&samples, channels, sample_rate);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("tone.wav");
        std::fs::write(&path, &bytes).unwrap();
        let asset = test_asset(path, bytes.len() as u64);
        let metadata = Inspection {
            audio: vec![AudioMeasurements {
                stream_idx: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let decoded = CadenceAudioInspector::new()
            .inspect_decode(&asset, &metadata, InspectionLevel::Full)
            .unwrap();
        let audio = decoded.audio_for(0).unwrap();
        let loudness = audio.loudness_lufs.expect("loudness must be measured");
        assert!(
            (loudness + 6.0).abs() < 0.2,
            "integrated loudness {loudness:.2} LUFS"
        );
        let true_peak = audio.true_peak_db.expect("true peak must be measured");
        assert!(
            (true_peak + 6.02).abs() < 0.2,
            "true peak {true_peak:.2} dBTP"
        );
        // 16-bit quantisation keeps the sample peak at the tone's peak.
        assert!((audio.peak_db.unwrap() + 6.02).abs() < 0.1);
        // A steady tone has essentially no loudness range (EBU Tech 3342).
        assert!(audio.loudness_range_lu.expect("LRA measured") < 0.3);
    }

    #[test]
    fn unsupported_audio_container_does_not_create_decode_coverage() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture.mp3");
        std::fs::write(&path, b"not decoded").unwrap();
        let asset = test_asset(path, 10);
        let metadata = Inspection {
            audio: vec![AudioMeasurements {
                stream_idx: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let decoded = CadenceAudioInspector::new()
            .inspect_decode(&asset, &metadata, InspectionLevel::Full)
            .unwrap();
        assert_eq!(decoded.audio_for(0).unwrap().decoded_frame_count, None);
        assert_eq!(decoded.diagnostics["audio_decode"]["status"], "incomplete");
    }

    /// Opus packets of a 440 Hz tone at half scale, encoded by Cadence's Ogg Opus
    /// encoder and taken back out of the Ogg pages (the two header packets are dropped).
    fn opus_packets(channels: u16, seconds: u32) -> Vec<Vec<u8>> {
        use tpt_av_cadence_core::Encoder;
        use tpt_av_cadence_opus::OggOpusEncoder;

        let rate = 48_000u32;
        let mut ogg = Vec::new();
        {
            let mut enc = OggOpusEncoder::new(&mut ogg, rate, channels, 64_000).unwrap();
            let mut tone = Vec::new();
            for i in 0..rate * seconds {
                let v = 0.5 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / rate as f32).sin();
                for _ in 0..channels {
                    tone.push(v);
                }
            }
            enc.encode(&tone).unwrap();
            enc.finish().unwrap();
        }

        let mut packets = Vec::new();
        let mut current = Vec::new();
        let mut pos = 0usize;
        while ogg.get(pos..pos + 4) == Some(b"OggS") {
            let segments = usize::from(ogg[pos + 26]);
            let table = &ogg[pos + 27..pos + 27 + segments];
            let mut body = pos + 27 + segments;
            for &len in table {
                current.extend_from_slice(&ogg[body..body + usize::from(len)]);
                body += usize::from(len);
                if len < 255 {
                    packets.push(std::mem::take(&mut current));
                }
            }
            pos = body;
        }
        packets.split_off(2)
    }

    fn bx(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend(kind);
        v.extend(payload);
        v
    }

    fn full(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut p = vec![0u8; 4];
        p.extend(payload);
        bx(kind, &p)
    }

    /// A minimal MP4 with one Opus track: one sample per packet, 20 ms each.
    fn opus_mp4(packets: &[Vec<u8>], channels: u8) -> Vec<u8> {
        let ftyp = bx(b"ftyp", b"isom\0\0\x02\0isomiso2");
        let mdat_payload_start = (ftyp.len() + 8) as u32;
        let mut mdat_payload = Vec::new();
        let mut offsets = Vec::new();
        for p in packets {
            offsets.push(mdat_payload_start + mdat_payload.len() as u32);
            mdat_payload.extend(p);
        }
        let mdat = bx(b"mdat", &mdat_payload);
        let n = packets.len() as u32;
        let duration = n * 960;

        // dOps: version, channels, pre-skip 312, 48 kHz input rate, gain 0, family 0.
        let dops = [0, channels, 0x01, 0x38, 0, 0, 0xBB, 0x80, 0, 0, 0];
        let mut entry = vec![0u8; 6];
        entry.extend([0, 1]);
        entry.extend([0u8; 8]);
        entry.extend(u16::from(channels).to_be_bytes());
        entry.extend(16u16.to_be_bytes());
        entry.extend([0u8; 4]);
        entry.extend((48_000u32 << 16).to_be_bytes());
        entry.extend(bx(b"dOps", &dops));
        let opus = bx(b"Opus", &entry);

        let mut stsz = 0u32.to_be_bytes().to_vec();
        stsz.extend(n.to_be_bytes());
        for p in packets {
            stsz.extend((p.len() as u32).to_be_bytes());
        }
        let mut stts = 1u32.to_be_bytes().to_vec();
        stts.extend(n.to_be_bytes());
        stts.extend(960u32.to_be_bytes());
        let mut stsc = 1u32.to_be_bytes().to_vec();
        stsc.extend([0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1]);
        let mut stco = n.to_be_bytes().to_vec();
        for o in &offsets {
            stco.extend(o.to_be_bytes());
        }
        let stbl = bx(
            b"stbl",
            &[
                full(b"stsd", &[1u32.to_be_bytes().to_vec(), opus].concat()),
                full(b"stts", &stts),
                full(b"stsc", &stsc),
                full(b"stsz", &stsz),
                full(b"stco", &stco),
            ]
            .concat(),
        );
        let dinf = bx(
            b"dinf",
            &full(b"dref", &[1u32.to_be_bytes().to_vec(), bx(b"url ", &[0, 0, 0, 1])].concat()),
        );
        let minf = bx(
            b"minf",
            &[full(b"smhd", &[0u8; 4]), dinf, stbl].concat(),
        );
        let mut hdlr_payload = vec![0u8; 4];
        hdlr_payload.extend(b"soun");
        hdlr_payload.extend([0u8; 12]);
        hdlr_payload.extend(b"Handler\0");
        let mut mdhd_payload = Vec::new();
        mdhd_payload.extend(0u32.to_be_bytes());
        mdhd_payload.extend(0u32.to_be_bytes());
        mdhd_payload.extend(48_000u32.to_be_bytes());
        mdhd_payload.extend(duration.to_be_bytes());
        mdhd_payload.extend([0x15, 0xC7, 0, 0]);
        let mdia = bx(
            b"mdia",
            &[
                full(b"mdhd", &mdhd_payload),
                full(b"hdlr", &hdlr_payload),
                minf,
            ]
            .concat(),
        );
        let mut tkhd_payload = Vec::new();
        tkhd_payload.extend(0u32.to_be_bytes());
        tkhd_payload.extend(0u32.to_be_bytes());
        tkhd_payload.extend(1u32.to_be_bytes());
        tkhd_payload.extend([0u8; 68]);
        let trak = bx(b"trak", &[full(b"tkhd", &tkhd_payload), mdia].concat());
        let mut mvhd_payload = Vec::new();
        mvhd_payload.extend(0u32.to_be_bytes());
        mvhd_payload.extend(0u32.to_be_bytes());
        mvhd_payload.extend(48_000u32.to_be_bytes());
        mvhd_payload.extend(duration.to_be_bytes());
        mvhd_payload.extend([0u8; 80]);
        let moov = bx(b"moov", &[full(b"mvhd", &mvhd_payload), trak].concat());
        [ftyp, mdat, moov].concat()
    }

    /// Metadata as the probe would report it for one Opus stream.
    fn opus_metadata(native_id: u64, channels: u64) -> Inspection {
        let mut stream = Stream::primary_audio(0);
        stream.kind = StreamKind::Audio;
        stream.codec = Some("opus".into());
        stream.channels = Some(channels);
        stream
            .metadata
            .insert("native_id".into(), native_id.to_string());
        Inspection {
            streams: vec![stream],
            ..Default::default()
        }
    }

    #[test]
    fn opus_in_mp4_is_decoded_in_process() {
        let packets = opus_packets(1, 1);
        assert!(packets.len() >= 40, "expected about 50 packets, got {}", packets.len());
        let bytes = opus_mp4(&packets, 1);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tone.mp4");
        std::fs::write(&path, &bytes).unwrap();
        let asset = test_asset(path, bytes.len() as u64);

        let decoded = CadenceAudioInspector::new()
            .inspect_decode(&asset, &opus_metadata(1, 1), InspectionLevel::Full)
            .unwrap();
        assert_eq!(decoded.diagnostics["audio_decode"]["status"], "complete");
        assert_eq!(decoded.diagnostics["audio_decode"]["container"], "mp4");
        let audio = decoded.audio_for(0).expect("measurements for the Opus stream");
        let frames = audio.decoded_frame_count.expect("frame count");
        assert!((48_000..=48_960).contains(&frames), "frames {frames}");
        // Opus is lossy, so allow a little overshoot around the -6 dBFS tone.
        let true_peak = audio.true_peak_db.expect("true peak measured");
        assert!((true_peak + 6.0).abs() < 1.5, "true peak {true_peak:.2} dBTP");
        assert!(audio.loudness_lufs.is_some(), "loudness measured");
    }

    /// Opus in Matroska and MPEG-TS, written by ffmpeg. Skipped when ffmpeg is not on PATH.
    /// The sine source defaults to 1/8 amplitude (about -18 dBFS).
    #[test]
    fn opus_in_mkv_and_mpeg_ts_is_decoded_when_ffmpeg_is_available() {
        let available = std::process::Command::new("ffmpeg")
            .arg("-version")
            .output()
            .is_ok_and(|o| o.status.success());
        if !available {
            eprintln!("skipping: ffmpeg is not on PATH");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        // Matroska track number 1; MPEG-TS PID 0x100 (ffmpeg's default).
        for (name, native_id) in [("tone.mkv", 1u64), ("tone.ts", 0x100)] {
            let path = dir.path().join(name);
            let status = std::process::Command::new("ffmpeg")
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:duration=1",
                    "-c:a",
                    "libopus",
                    "-b:a",
                    "64k",
                    "-ac",
                    "1",
                ])
                .arg(&path)
                .status()
                .unwrap();
            assert!(status.success(), "ffmpeg failed for {name}");
            let size = std::fs::metadata(&path).unwrap().len();
            let asset = test_asset(path, size);

            let decoded = CadenceAudioInspector::new()
                .inspect_decode(&asset, &opus_metadata(native_id, 1), InspectionLevel::Full)
                .unwrap();
            let status = &decoded.diagnostics["audio_decode"];
            assert_eq!(status["status"], "complete", "{name}: {status}");
            let audio = decoded.audio_for(0).expect("measurements for the Opus stream");
            let frames = audio.decoded_frame_count.expect("frame count");
            assert!(frames >= 47_000, "{name}: frames {frames}");
            let true_peak = audio.true_peak_db.expect("true peak measured");
            assert!(
                (-24.0..-12.0).contains(&true_peak),
                "{name}: true peak {true_peak:.2} dBTP"
            );
        }
    }

    #[test]
    fn opus_with_more_than_two_channels_is_unsupported_not_failed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("surround.mp4");
        std::fs::write(&path, b"not decoded").unwrap();
        let asset = test_asset(path, 11);
        let decoded = CadenceAudioInspector::new()
            .inspect_decode(&asset, &opus_metadata(1, 6), InspectionLevel::Full)
            .unwrap();
        assert_eq!(decoded.diagnostics["audio_decode"]["status"], "incomplete");
        assert_eq!(decoded.diagnostics["audio_decode"]["decode_error_recorded"], false);
        assert!(decoded.diagnostics["audio_decode"]["reason"]
            .as_str()
            .unwrap()
            .contains("mono and stereo"));
    }

    #[test]
    fn opus_in_an_unsupported_container_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clip.ogg");
        std::fs::write(&path, b"OggS not a container we demux here").unwrap();
        let asset = test_asset(path, 33);
        let decoded = CadenceAudioInspector::new()
            .inspect_decode(&asset, &opus_metadata(1, 2), InspectionLevel::Full)
            .unwrap();
        assert_eq!(decoded.diagnostics["audio_decode"]["status"], "incomplete");
    }

    fn test_asset(path: std::path::PathBuf, size: u64) -> Asset {
        Asset {
            id: Default::default(),
            path,
            fingerprint: AssetFingerprint {
                sha256: "a".repeat(64),
                size_bytes: size,
            },
            size_bytes: size,
            modified_time: None,
            duration: None,
            streams: Vec::new(),
        }
    }

    fn fixture_wav(samples: &[f32]) -> Vec<u8> {
        fixture_pcm_wav(samples, 1)
    }

    fn fixture_stereo_wav(samples: &[f32]) -> Vec<u8> {
        fixture_pcm_wav(samples, 2)
    }

    fn fixture_pcm_wav(samples: &[f32], channels: u16) -> Vec<u8> {
        fixture_pcm_wav_at(samples, channels, 8_000)
    }

    fn fixture_pcm_wav_at(samples: &[f32], channels: u16, sample_rate: u32) -> Vec<u8> {
        let mut pcm = Vec::with_capacity(samples.len() * 2);
        for sample in samples {
            pcm.extend_from_slice(
                &((sample.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16).to_le_bytes(),
            );
        }
        let data_len = pcm.len() as u32;
        let byte_rate = sample_rate * u32::from(channels) * 2;
        let block_align = channels * 2;
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_len).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&channels.to_le_bytes());
        wav.extend_from_slice(&sample_rate.to_le_bytes());
        wav.extend_from_slice(&byte_rate.to_le_bytes());
        wav.extend_from_slice(&block_align.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_len.to_le_bytes());
        wav.extend_from_slice(&pcm);
        wav
    }
}
