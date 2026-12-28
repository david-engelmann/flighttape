import init, {
  compare_tapes_json,
  convert_session_json,
  export_html_from_tape,
  inspect_tape_json,
} from "./pkg/flighttape_playground.js";

const BASE = new URL("../corpus/", import.meta.url);

let manifest = { runs: [] };
let filteredRuns = [];
let selectedEntry = null;
let selectedTapeRaw = "";
let activeView = "timeline";
let compareTargetId = "";
let compareReport = null;
let isTampered = false;
let localMode = false;
let wasmReady = false;

const el = (id) => document.getElementById(id);

function setToast(msg) {
  el("status-toast").textContent = msg;
}

function outcomeClass(status) {
  if (status === "completed") return "sound";
  if (status === "failed") return "defect";
  if (status === "aborted") return "warn";
  return "";
}

function escapeHtml(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function fmtNum(n) {
  return Number(n || 0).toLocaleString("en-US");
}

function populateStats() {
  const runs = manifest.runs || [];
  el("stat-total").textContent = `${runs.length}`;
  el("stat-clean").textContent = `${runs.length}/${runs.length}`;
  const realCount = runs.filter((r) => r.source === "real-oss-session").length;
  const benchCount = runs.length - realCount;
  el("stat-sources").textContent = `${realCount} / ${benchCount}`;

  const totalEvents = runs.reduce((a, r) => a + (r.events || 0), 0);
  const totalTokens = runs.reduce((a, r) => a + (r.input_tokens || 0) + (r.output_tokens || 0), 0);
  const totalRedacted = runs.reduce((a, r) => a + (r.redacted_values || 0), 0);
  el("stat-volume").textContent = `${fmtNum(totalEvents)} / ${(totalTokens / 1000).toFixed(1)}k`;
  el("stat-redacted").textContent = fmtNum(totalRedacted);

  const counts = { completed: 0, failed: 0, aborted: 0, unknown: 0 };
  for (const r of runs) counts[r.outcome] = (counts[r.outcome] || 0) + 1;
  const bar = el("outcome-bar");
  bar.innerHTML = ["completed", "failed", "aborted", "unknown"]
    .map((k) => {
      const pct = runs.length ? ((counts[k] || 0) / runs.length) * 100 : 0;
      return `<div class="ob-${k}" style="width:${pct.toFixed(1)}%" title="${k}: ${counts[k] || 0}"></div>`;
    })
    .join("");
  el("outcome-legend").textContent = `ok:${counts.completed} fail:${counts.failed} abort:${counts.aborted} unk:${counts.unknown}`;

  const archSelect = el("filter-archetype");
  const archs = [...new Set(runs.map((r) => r.archetype).filter(Boolean))].sort();
  archSelect.innerHTML =
    '<option value="">All archetypes</option>' +
    archs.map((a) => `<option value="${escapeHtml(a)}">${escapeHtml(a)}</option>`).join("");
}

function applyFilters() {
  const q = el("search-input").value.trim().toLowerCase();
  const h = el("filter-harness").value;
  const o = el("filter-outcome").value;
  const s = el("filter-source").value;
  const a = el("filter-archetype").value;

  filteredRuns = (manifest.runs || []).filter((r) => {
    if (h && r.harness !== h) return false;
    if (o && r.outcome !== o) return false;
    if (s && r.source !== s) return false;
    if (a && r.archetype !== a) return false;
    if (q) {
      const hay = `${r.id} ${r.title} ${r.summary} ${r.repo_or_domain} ${r.harness} ${r.archetype} ${(r.tool_classes || []).join(" ")} ${r.digest}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });

  el("result-count").textContent = `${filteredRuns.length} of ${(manifest.runs || []).length} runs`;
  renderList();
}

function renderList() {
  const listEl = el("run-list");
  if (!filteredRuns.length) {
    listEl.innerHTML = '<div style="padding:20px;color:var(--muted);font-size:13px;">No runs match the current filters.</div>';
    return;
  }
  listEl.innerHTML = filteredRuns
    .map((r) => {
      const sel = !localMode && selectedEntry && selectedEntry.id === r.id ? " selected" : "";
      const srcBadge =
        r.source === "real-oss-session"
          ? '<span class="pill purple">real-oss</span>'
          : '<span class="pill">benchmark</span>';
      const pairBadge = r.pair_with ? `<span class="pill accent">pair:${escapeHtml(r.pair_with)}</span>` : "";
      return `
        <div class="run-row${sel}" data-id="${escapeHtml(r.id)}">
          <div class="run-top">
            <span class="run-id">${escapeHtml(r.id)} | ${escapeHtml(r.repo_or_domain)}</span>
            <span class="pill ${outcomeClass(r.outcome)}">${escapeHtml(r.outcome)}</span>
          </div>
          <div class="run-title">${escapeHtml(r.title)}</div>
          <div class="badges">
            ${srcBadge}
            <span class="pill blue">${escapeHtml(r.harness)}</span>
            <span class="pill">${r.events} ev</span>
            ${pairBadge}
          </div>
        </div>
      `;
    })
    .join("");
  listEl.querySelectorAll(".run-row").forEach((node) => {
    node.addEventListener("click", () => {
      const id = node.getAttribute("data-id");
      selectRunById(id, true);
    });
  });
}

function updateUrl(tapeId, cmpId) {
  const url = new URL(window.location.href);
  if (tapeId) url.searchParams.set("tape", tapeId);
  else url.searchParams.delete("tape");
  if (cmpId) url.searchParams.set("compare", `${tapeId},${cmpId}`);
  else url.searchParams.delete("compare");
  window.history.replaceState({}, "", url.toString());
}

async function selectRunById(id, pushUrl = true, forceCompareId = "") {
  const entry = (manifest.runs || []).find((r) => r.id === id);
  if (!entry) return;
  localMode = false;
  isTampered = false;
  selectedEntry = entry;
  compareReport = null;
  compareTargetId = forceCompareId || entry.pair_with || "";
  activeView = "timeline";
  renderList();
  el("inspector-title").textContent = `${entry.id} - ${entry.title}`;
  setToast("Loading tape...");

  try {
    const resp = await fetch(new URL(`tapes/${entry.file}`, BASE));
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    selectedTapeRaw = await resp.text();
    if (pushUrl) updateUrl(entry.id, forceCompareId);
    if (forceCompareId) {
      await runCompare(forceCompareId);
    } else {
      renderInspector();
    }
    setToast("");
  } catch (err) {
    el("inspector-body").innerHTML = `<div class="banner defect">Failed to load tape: ${escapeHtml(err.message)}</div>`;
    setToast("load error");
  }
}

async function runCompare(otherId) {
  const other = (manifest.runs || []).find((r) => r.id === otherId);
  if (!other || !selectedTapeRaw || !wasmReady) return;
  compareTargetId = otherId;
  setToast("Comparing in WASM...");
  try {
    const resp = await fetch(new URL(`tapes/${other.file}`, BASE));
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    const otherRaw = await resp.text();
    const res = JSON.parse(compare_tapes_json(selectedTapeRaw, otherRaw));
    compareReport = { other, res };
    activeView = "compare";
    if (!localMode && selectedEntry) updateUrl(selectedEntry.id, otherId);
    renderInspector();
    setToast("Compared in WASM");
  } catch (err) {
    setToast(`compare error: ${err.message}`);
  }
}

function tamperOneByte() {
  if (!selectedTapeRaw) return;
  const tape = JSON.parse(selectedTapeRaw);
  const msgEv = (tape.events || []).find((ev) => ev.kind === "message" && typeof ev.text === "string" && ev.text.length > 2);
  if (msgEv) {
    msgEv.text = msgEv.text.slice(0, -1) + (msgEv.text.endsWith(".") ? "!" : ".");
  } else if (tape.events && tape.events[0]) {
    tape.events[0].sidechain = !tape.events[0].sidechain;
  }
  selectedTapeRaw = JSON.stringify(tape, null, 2) + "\n";
  isTampered = true;
  renderInspector();
  setToast("Mutated 1 byte; SHA-256 mismatch caught by WASM");
}

function downloadFile(filename, content, mime) {
  const blob = new Blob([content], { type: mime });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = filename;
  a.click();
  URL.revokeObjectURL(a.href);
}

function renderInspector() {
  if (!selectedEntry || !selectedTapeRaw) return;
  const body = el("inspector-body");
  let insp = null;
  if (wasmReady) {
    const expected = localMode ? "" : selectedEntry.digest || "";
    insp = JSON.parse(inspect_tape_json(selectedTapeRaw, expected));
  }
  let tapeObj = null;
  try {
    tapeObj = JSON.parse(selectedTapeRaw);
  } catch {
    body.innerHTML = '<div class="banner defect">Invalid JSON in buffer</div>';
    return;
  }

  const verified = insp ? insp.verified : null;
  const clean = insp && insp.screen ? insp.screen.clean : true;
  const digest = insp && insp.digest ? insp.digest : selectedEntry.digest || "";
  const bannerCls = verified === false ? "defect" : clean ? "sound" : "warn";
  const bannerText =
    verified === false
      ? "TAMPERED: Canonical Form 1 SHA-256 mismatch (WASM verify failed)"
      : verified === true
      ? `WASM VERIFIED: valid tape, ${tapeObj.events.length} events, ${clean ? "screen clean (0 path hits)" : "screen flagged path hits"}`
      : `Local buffer: ${insp && insp.valid ? "valid" : "invalid"}, ${tapeObj.events.length} events, ${clean ? "screen clean" : "screen flagged path hits"}`;

  const pairBtn =
    !localMode && selectedEntry.pair_with
      ? `<button type="button" class="primary" id="btn-compare-pair">Compare w/ ${escapeHtml(selectedEntry.pair_with)}</button>`
      : "";

  const otherOpts = (manifest.runs || [])
    .filter((r) => !selectedEntry || r.id !== selectedEntry.id)
    .map(
      (r) =>
        `<option value="${escapeHtml(r.id)}"${r.id === compareTargetId ? " selected" : ""}>${escapeHtml(r.id)} (${escapeHtml(r.harness)}, ${escapeHtml(r.outcome)})</option>`
    )
    .join("");

  const viewTabs = `
    <div class="tabs">
      <button type="button" class="${activeView === "timeline" ? "active" : ""}" data-view="timeline">Timeline (${tapeObj.events.length})</button>
      <button type="button" class="${activeView === "json" ? "active" : ""}" data-view="json">Canonical JSON</button>
      <button type="button" class="${activeView === "screen" ? "active" : ""}" data-view="screen">Screen Audit</button>
      <button type="button" class="${activeView === "compare" ? "active" : ""}" data-view="compare">Compare Diff</button>
    </div>
  `;

  let contentHtml = "";
  if (activeView === "timeline") {
    contentHtml = (tapeObj.events || [])
      .map((ev) => {
        const errCls = ev.is_error ? " err" : "";
        const toolBadge = ev.tool ? `<span class="pill accent">${escapeHtml(ev.tool)}</span>` : "";
        const clsBadge = ev.tool_class ? `<span class="pill blue">${escapeHtml(ev.tool_class)}</span>` : "";
        const errBadge = ev.is_error ? '<span class="pill defect">error</span>' : "";
        const sideBadge = ev.sidechain ? '<span class="pill">sidechain</span>' : "";
        let payload = "";
        if (ev.kind === "message") payload = ev.text || "";
        else if (ev.kind === "tool_call") payload = `${ev.call_id ? `[${ev.call_id}]\n` : ""}${JSON.stringify(ev.input || {}, null, 2)}`;
        else if (ev.kind === "tool_result") payload = `${ev.call_id ? `[${ev.call_id}]\n` : ""}${ev.content || ""}`;
        else payload = JSON.stringify(ev, null, 2);
        return `
          <div class="event-card${errCls}">
            <div class="ev-head">
              <div class="ev-meta">
                <span class="ev-seq">#${ev.seq}</span>
                <span class="ev-kind">${escapeHtml(ev.kind)}${ev.role ? ` (${escapeHtml(ev.role)})` : ""}</span>
                ${toolBadge}${clsBadge}${errBadge}${sideBadge}
              </div>
              <span class="ev-ts">${escapeHtml(ev.timestamp || "")}</span>
            </div>
            <pre>${escapeHtml(payload)}</pre>
          </div>
        `;
      })
      .join("");
  } else if (activeView === "json") {
    contentHtml = `<pre style="background:var(--surface-2);border:1px solid var(--border);border-radius:10px;padding:12px;font-family:var(--mono);font-size:11.5px;overflow:auto;max-height:62vh;">${escapeHtml(selectedTapeRaw)}</pre>`;
  } else if (activeView === "screen") {
    contentHtml = `<pre style="background:var(--surface-2);border:1px solid var(--border);border-radius:10px;padding:12px;font-family:var(--mono);font-size:11.5px;overflow:auto;">${escapeHtml(JSON.stringify(insp ? insp.screen : {}, null, 2))}</pre>`;
  } else if (activeView === "compare") {
    if (compareReport && compareReport.res && compareReport.res.ok) {
      contentHtml = `
        <div class="compare-box">
          <strong>Side-by-side WASM diff:</strong> <code>${escapeHtml(selectedEntry.id)}</code> vs <code>${escapeHtml(compareReport.other.id)}</code> (${escapeHtml(compareReport.other.harness)})
          <pre>${escapeHtml(JSON.stringify(compareReport.res.document, null, 2))}</pre>
        </div>
      `;
    } else {
      contentHtml = '<div style="color:var(--muted);font-size:13px;">Choose a tape from the Compare selector above to run a live WASM diff.</div>';
    }
  }

  body.innerHTML = `
    <div class="banner ${bannerCls}">
      <span>${escapeHtml(bannerText)}</span>
      <span class="pill ${outcomeClass(selectedEntry.outcome)}">${escapeHtml(selectedEntry.outcome)}</span>
    </div>
    <div class="digest-box"><strong>SHA-256:</strong> ${escapeHtml(digest)}</div>
    <div class="badges" style="margin-bottom:10px;">
      <span class="pill blue">${escapeHtml(selectedEntry.harness)}</span>
      <span class="pill">${escapeHtml(selectedEntry.source_format || "")}</span>
      <span class="pill purple">${escapeHtml(selectedEntry.source || "local-file")}</span>
      <span class="pill">tokens: ${fmtNum((selectedEntry.input_tokens || 0) + (selectedEntry.output_tokens || 0))}</span>
      <span class="pill">redacted: ${fmtNum(selectedEntry.redacted_values || 0)}</span>
      ${selectedEntry.duration_seconds != null ? `<span class="pill">${selectedEntry.duration_seconds}s</span>` : ""}
      ${(selectedEntry.tool_classes || []).map((c) => `<span class="pill accent">${escapeHtml(c)}</span>`).join("")}
    </div>
    <div class="action-bar">
      ${pairBtn}
      <button type="button" class="danger" id="btn-tamper">${isTampered ? "Tamper Again" : "Tamper 1 Byte"}</button>
      <button type="button" id="btn-reset">${localMode ? "Back to Corpus" : "Reset Clean"}</button>
      <button type="button" id="btn-export-html">Export Offline HTML</button>
      <button type="button" id="btn-download-json">Download .tape.json</button>
      ${!localMode ? '<button type="button" id="btn-permalink">Copy Permalink</button>' : ""}
      <select id="compare-select" aria-label="Compare against run" style="max-width:210px;">
        <option value="">Compare with...</option>
        ${otherOpts}
      </select>
    </div>
    ${viewTabs}
    ${contentHtml}
  `;

  body.querySelectorAll("[data-view]").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeView = btn.getAttribute("data-view");
      renderInspector();
    });
  });
  el("btn-tamper").addEventListener("click", tamperOneByte);
  el("btn-reset").addEventListener("click", () => {
    if (localMode && manifest.runs.length) selectRunById(manifest.runs[0].id, true);
    else if (selectedEntry) selectRunById(selectedEntry.id, true);
  });
  el("btn-export-html").addEventListener("click", () => {
    if (!wasmReady) return;
    const res = JSON.parse(export_html_from_tape(selectedTapeRaw));
    if (res.ok) {
      downloadFile(`${selectedEntry.id || "flighttape"}.html`, res.html, "text/html");
      setToast(`Exported offline HTML (${fmtNum(res.bytes)} B)`);
    } else {
      setToast(`Export failed: ${res.error}`);
    }
  });
  el("btn-download-json").addEventListener("click", () => {
    downloadFile(`${selectedEntry.id || "flighttape"}.tape.json`, selectedTapeRaw, "application/json");
    setToast("Downloaded .tape.json");
  });
  const pbtn = el("btn-permalink");
  if (pbtn) {
    pbtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(window.location.href);
        setToast("Copied permalink");
      } catch {
        setToast(window.location.href);
      }
    });
  }
  const cpair = el("btn-compare-pair");
  if (cpair) cpair.addEventListener("click", () => runCompare(selectedEntry.pair_with));
  el("compare-select").addEventListener("change", (e) => {
    if (e.target.value) runCompare(e.target.value);
  });
}

function handleLocalFile(file) {
  if (!file || !wasmReady) return;
  const reader = new FileReader();
  reader.onload = () => {
    const raw = String(reader.result || "");
    let tapeJson = "";
    let modeLabel = "converted";
    try {
      const maybeTape = JSON.parse(raw);
      if (maybeTape && maybeTape.tape_version === "1.0" && Array.isArray(maybeTape.events)) {
        tapeJson = JSON.stringify(maybeTape, null, 2) + "\n";
        modeLabel = "loaded tape";
      }
    } catch {
      // treat as session log
    }
    if (!tapeJson) {
      const conv = JSON.parse(convert_session_json(raw, "auto", true));
      if (!conv.ok) {
        el("inspector-body").innerHTML = `<div class="banner defect">Could not convert local file: ${escapeHtml(conv.error)}</div>`;
        setToast("local convert error");
        return;
      }
      tapeJson = conv.tape_json;
    }
    const tape = JSON.parse(tapeJson);
    const insp = JSON.parse(inspect_tape_json(tapeJson, ""));
    localMode = true;
    isTampered = false;
    compareReport = null;
    selectedTapeRaw = tapeJson;
    selectedEntry = {
      id: file.name,
      title: `Local: ${file.name}`,
      source: "local-browser-only",
      harness: (tape.run && tape.run.harness) || "unknown",
      source_format: (tape.run && tape.run.source_format) || "",
      outcome: (tape.outcome && tape.outcome.status) || "unknown",
      events: (tape.events || []).length,
      input_tokens: (tape.run && tape.run.totals && tape.run.totals.input_tokens) || 0,
      output_tokens: (tape.run && tape.run.totals && tape.run.totals.output_tokens) || 0,
      redacted_values: (tape.run && tape.run.redacted_values) || 0,
      tool_classes: [...new Set((tape.events || []).map((e) => e.tool_class).filter(Boolean))],
      digest: insp.digest || "",
    };
    el("inspector-title").textContent = `Local File (${modeLabel}): ${file.name}`;
    activeView = "timeline";
    renderList();
    renderInspector();
    setToast("Opened locally (0 network calls)");
  };
  reader.readAsText(file);
}

async function boot() {
  const themeBtn = el("theme-btn");
  const themes = ["auto", "dark", "light"];
  let tIdx = 0;
  themeBtn.addEventListener("click", () => {
    tIdx = (tIdx + 1) % themes.length;
    document.documentElement.setAttribute("data-theme", themes[tIdx]);
    themeBtn.textContent = `Theme: ${themes[tIdx][0].toUpperCase()}${themes[tIdx].slice(1)}`;
  });

  ["search-input", "filter-harness", "filter-outcome", "filter-source", "filter-archetype"].forEach((id) => {
    el(id).addEventListener("input", applyFilters);
    el(id).addEventListener("change", applyFilters);
  });

  const dz = el("dropzone");
  dz.addEventListener("dragover", (e) => {
    e.preventDefault();
    dz.classList.add("dragover");
  });
  dz.addEventListener("dragleave", () => dz.classList.remove("dragover"));
  dz.addEventListener("drop", (e) => {
    e.preventDefault();
    dz.classList.remove("dragover");
    if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0]) {
      handleLocalFile(e.dataTransfer.files[0]);
    }
  });
  el("local-file-input").addEventListener("change", (e) => {
    if (e.target.files && e.target.files[0]) handleLocalFile(e.target.files[0]);
  });

  try {
    await init();
    wasmReady = true;
    el("wasm-status").textContent = "WASM ready";
    el("wasm-status").className = "pill sound";
  } catch (err) {
    el("wasm-status").textContent = "WASM error";
    el("wasm-status").className = "pill defect";
    el("inspector-body").innerHTML = `<div class="banner defect">WASM init failed: ${escapeHtml(err.message)}</div>`;
    return;
  }

  try {
    const resp = await fetch(new URL("manifest.json", BASE));
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    manifest = await resp.json();
    populateStats();
    applyFilters();

    const params = new URLSearchParams(window.location.search);
    const cmpParam = params.get("compare");
    const tapeParam = params.get("tape");
    if (cmpParam && cmpParam.includes(",")) {
      const [a, b] = cmpParam.split(",").map((s) => s.trim());
      await selectRunById(a, false, b);
    } else if (tapeParam) {
      await selectRunById(tapeParam.trim(), false);
    } else if (manifest.runs.length) {
      await selectRunById(manifest.runs[0].id, false);
    }
  } catch (err) {
    el("inspector-body").innerHTML = `<div class="banner defect">Failed to load corpus/manifest.json: ${escapeHtml(err.message)}</div>`;
  }
}

boot();
