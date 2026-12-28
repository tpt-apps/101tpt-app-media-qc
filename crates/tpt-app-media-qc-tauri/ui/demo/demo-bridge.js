/*
 * Web demo bridge (GitHub Pages).
 *
 * The desktop UI talks to the Rust engine through window.__TAURI__. In a plain
 * browser that object does not exist, so this file provides a stand-in that
 * serves PRECOMPUTED results from demo/sample-runs.json. Nothing is analysed in
 * the browser: the sample runs were produced by the same engine code path as
 * the desktop app (see the generator notes in demo/README.md).
 *
 * Inside the desktop app, withGlobalTauri defines __TAURI__ before this runs,
 * so the early return below leaves the real app untouched.
 */
(() => {
  if (globalThis.__TAURI__) return;

  // Set to the Gumroad product URL once the listing exists. Empty = button hidden.
  const GUMROAD_URL = "";
  const SAMPLES_URL = "demo/sample-runs.json";

  let dataPromise = null;
  const loadData = () => {
    dataPromise ??= fetch(SAMPLES_URL).then((response) => {
      if (!response.ok) throw `Demo data could not be loaded (${response.status}).`;
      return response.json();
    });
    return dataPromise;
  };

  const fileName = (path) => path.split("/").pop() || path;

  const downloadJson = (value, name) => {
    const blob = new Blob([JSON.stringify(value, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const link = Object.assign(document.createElement("a"), { href: url, download: name });
    document.body.append(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
  };

  const handlers = {
    async list_profiles() {
      return (await loadData()).profiles;
    },
    async expand_media_paths({ paths }) {
      return paths;
    },
    async scan_asset({ path, profile }) {
      const { runs } = await loadData();
      const forSample = runs.filter((entry) => entry.sample === path);
      const entry = forSample.find((candidate) => candidate.profile === profile) ?? forSample[0];
      if (!entry) throw "No precomputed analysis exists for this sample in the demo.";
      return structuredClone(entry.run);
    },
    async export_report({ run, path, format }) {
      if (format !== "json") {
        throw "PDF and HTML reports are produced by the desktop app. JSON export works in the demo.";
      }
      downloadJson(run, fileName(path));
      return path;
    },
    async open_path() {},
  };

  const dialog = {
    async open(options = {}) {
      if (options.filters?.some((filter) => filter.name === "YAML profile")) {
        throw "Custom profile files need the desktop app. Pick a bundled profile instead.";
      }
      if (options.directory) {
        throw "Folder import needs the desktop app. Demo samples are added from Import media.";
      }
      const { samples } = await loadData();
      return samples.map((sample) => sample.path);
    },
    async save({ defaultPath }) {
      return defaultPath;
    },
  };

  globalThis.__TAURI__ = {
    core: {
      invoke: async (command, args = {}) => {
        const handler = handlers[command];
        if (!handler) throw `Command '${command}' is not available in the web demo.`;
        return handler(args);
      },
    },
    dialog,
    demo: true,
  };

  const style = document.createElement("style");
  style.textContent = `
    .demo-banner { position: fixed; top: 0; left: 0; right: 0; z-index: 1000; display: flex; flex-wrap: wrap;
      gap: 8px 16px; align-items: center; justify-content: center; padding: 8px 16px; font: 13px/1.4 system-ui, sans-serif;
      background: #1d2a1f; color: #e6f2e8; border-bottom: 1px solid #3f6b47; }
    .demo-banner a { color: #9be7ad; font-weight: 600; }
    .demo-banner a[hidden] { display: none; }
    /* The desktop layout is sized to 100vh; leave room for the banner in demo mode only. */
    html.demo-mode .app-shell { margin-top: 40px; height: calc(100vh - 40px); min-height: 0; }
    html.demo-mode .workspace { height: calc(100vh - 40px); }
    html.demo-mode .view-stack { height: calc(100vh - 132px); }
    html.demo-mode .sidebar { padding-top: 16px; }
  `;
  document.head.append(style);

  const showBanner = () => {
    document.documentElement.classList.add("demo-mode");
    const banner = document.createElement("div");
    banner.className = "demo-banner";
    banner.setAttribute("role", "status");
    banner.innerHTML = `<strong>Web demo</strong><span>Sample media only. Results are precomputed by the desktop engine; nothing is analysed in your browser.</span><a href="${GUMROAD_URL}" target="_blank" rel="noopener" ${GUMROAD_URL ? "" : "hidden"}>Buy the full offline app →</a>`;
    document.body.prepend(banner);
    const badge = document.querySelector(".local-badge");
    if (badge) badge.lastChild.textContent = " Demo mode (sample data)";
    const footNote = document.querySelector(".sidebar-foot p");
    if (footNote) footNote.textContent = "Full app runs fully offline on your machine.";
  };

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", showBanner, { once: true });
  } else {
    showBanner();
  }
})();
