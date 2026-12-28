import init, {
  compare_tapes_json,
  convert_jsonl_json,
  convert_session_json,
  export_html_from_tape,
  inspect_tape_json,
  slice_tape_json,
} from "./pkg/flighttape_playground.js";

const JSONL_REDACT_SAMPLE = [
  JSON.stringify({
    type: "user",
    sessionId: "studio-redact-001",
    timestamp: "2026-02-02T10:00:00.000Z",
    message: {
      role: "user",
      content: "Check /Users/alice/infra/secrets/prod.env for port drift.",
    },
  }),
  JSON.stringify({
    type: "assistant",
    sessionId: "studio-redact-001",
    timestamp: "2026-02-02T10:00:04.000Z",
    message: {
      role: "assistant",
      content: [
        {
          type: "tool_use",
          id: "toolu_studio_1",
          name: "Read",
          input: { path: "/Users/alice/infra/secrets/prod.env" },
        },
      ],
      usage: { input_tokens: 140, output_tokens: 24 },
    },
  }),
  JSON.stringify({
    type: "user",
    sessionId: "studio-redact-001",
    timestamp: "2026-02-02T10:00:05.000Z",
    message: {
      role: "user",
      content: [
        {
          type: "tool_result",
          tool_use_id: "toolu_studio_1",
          content: "PORT=8080\nHOST=localhost",
        },
      ],
    },
  }),
  JSON.stringify({
    type: "assistant",
    sessionId: "studio-redact-001",
    timestamp: "2026-02-02T10:00:12.000Z",
    message: {
      role: "assistant",
      content: [
        {
          type: "text",
          text: "Verified prod.env: PORT is 8080 with zero drift.",
        },
      ],
      usage: { input_tokens: 60, output_tokens: 18 },
    },
  }),
].join("\n") + "\n";

const RUN_B_JSONL = [
  JSON.stringify({
    type: "user",
    sessionId: "studio-compare-002",
    timestamp: "2026-02-02T10:05:00.000Z",
    message: { role: "user", content: "Sort the service endpoints by latency." },
  }),
  JSON.stringify({
    type: "assistant",
    sessionId: "studio-compare-002",
    timestamp: "2026-02-02T10:05:04.000Z",
    message: {
      role: "assistant",
      content: [
        {
          type: "tool_use",
          id: "toolu_cmp_1",
          name: "Bash",
          input: { command: "sort -k2 metrics.tsv" },
        },
      ],
      usage: { input_tokens: 180, output_tokens: 32 },
    },
  }),
  JSON.stringify({
    type: "user",
    sessionId: "studio-compare-002",
    timestamp: "2026-02-02T10:05:06.000Z",
    message: {
      role: "user",
      content: [
        {
          type: "tool_result",
          tool_use_id: "toolu_cmp_1",
          is_error: true,
          content: "metrics.tsv: missing column 2",
        },
      ],
    },
  }),
].join("\n") + "\n";

function buildPresets() {
  const convA = JSON.parse(convert_session_json(JSONL_REDACT_SAMPLE, "auto", true));
  const convB = JSON.parse(convert_session_json(RUN_B_JSONL, "auto", true));

  const leakTape = JSON.parse(convA.tape_json);
  leakTape.events[0].text = "Check /etc/passwd and /home/ops/.ssh/id_rsa before deploy.";
  leakTape.events[1].input.path = "/var/log/agent/runtime.log";

  return [
    {
      id: "convert",
      label: "1. Convert & Redact",
      mode: "jsonl",
      tab: "playback",
      jsonl: JSONL_REDACT_SAMPLE,
      tapeJson: convA.tape_json,
      tapeBJson: convB.tape_json,
      expectedDigest: convA.digest,
    },
    {
      id: "compare",
      label: "2. Compare Two Runs",
      mode: "compare",
      tab: "compare",
      jsonl: JSONL_REDACT_SAMPLE,
      tapeJson: convA.tape_json,
      tapeBJson: convB.tape_json,
      expectedDigest: "",
    },
    {
      id: "tamper",
      label: "3. Tamper & Verify",
      mode: "tape",
      tab: "playback",
      jsonl: JSONL_REDACT_SAMPLE,
      tapeJson: convA.tape_json,
      tapeBJson: convB.tape_json,
      expectedDigest: convA.digest,
    },
    {
      id: "leak",
      label: "4. Path Leak Audit",
      mode: "tape",
      tab: "screen",
      jsonl: JSONL_REDACT_SAMPLE,
      tapeJson: JSON.stringify(leakTape, null, 2) + "\n",
      tapeBJson: convB.tape_json,
      expectedDigest: "",
    },
    {
      id: "slice",
      label: "5. Slice with Provenance",
      mode: "tape",
      tab: "slice",
      jsonl: JSONL_REDACT_SAMPLE,
      tapeJson: convA.tape_json,
      tapeBJson: convB.tape_json,
      expectedDigest: convA.digest,
    },
  ];
}

let presets = [];
let activePresetId = "convert";
let activeMode = "jsonl";
let activeTab = "playback";

const jsonlEditor = document.getElementById("jsonl-editor");
const tapeEditor = document.getElementById("tape-editor");
const tapeBEditor = document.getElementById("tape-b-editor");
const expectedDigestEl = document.getElementById("expected-digest");
const statusBanner = document.getElementById("status-banner");
const defectsBox = document.getElementById("defects-box");
const digestHex = document.getElementById("digest-hex");
const verifyBadge = document.getElementById("verify-badge");
const redactionBadge = document.getElementById("redaction-badge");
const summaryChips = document.getElementById("summary-chips");
const timelineView = document.getElementById("timeline-view");
const inspectorOut = document.getElementById("inspector-out");
const sliceControls = document.getElementById("slice-controls");
const sliceFrom = document.getElementById("slice-from");
const sliceTo = document.getElementById("slice-to");
const sliceKinds = document.getElementById("slice-kinds");
const actionFeedback = document.getElementById("action-feedback");

function esc(s) {
  return String(s)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

function setTab(tab) {
  activeTab = tab;
  for (const btn of document.querySelectorAll(".tab-btn")) {
    btn.classList.toggle("active", btn.dataset.tab === tab);
  }
  render();
}

function renderTimeline(tape) {
  const events = (tape && Array.isArray(tape.events)) ? tape.events : [];
  timelineView.innerHTML = events
    .map((ev) => {
      let badgeClass = "badge-blue";
      if (ev.kind === "tool_call") badgeClass = "badge-warn";
      else if (ev.kind === "tool_result") badgeClass = ev.is_error ? "badge-defect" : "badge-sound";

      let body = "";
      if (ev.kind === "message") body = ev.text || "";
      else if (ev.kind === "tool_call") body = `${ev.tool || ""} (${ev.call_id || ""})\n${JSON.stringify(ev.input || {})}`;
      else if (ev.kind === "tool_result") body = `${ev.call_id || ""}${ev.is_error ? " [ERROR]" : ""}\n${ev.content || ""}`;
      else body = JSON.stringify(ev);

      const roleLabel = ev.role ? ` (${ev.role})` : "";
      const stamp = ev.timestamp ? ev.timestamp : "no timestamp";
      return `
        <div class="event-card">
          <div class="event-top">
            <span>#${ev.seq} ${esc(ev.kind)}${esc(roleLabel)}</span>
            <span class="badge ${badgeClass}">${esc(stamp)}</span>
          </div>
          <div class="event-body">${esc(body)}</div>
        </div>
      `;
    })
    .join("");
}

function render() {
  let primaryTapeJson = tapeEditor.value;
  let conv = null;

  if (activeMode === "jsonl") {
    const harnessSel = document.getElementById("harness-select");
    const classifyToggle = document.getElementById("classify-tools-toggle");
    const harness = harnessSel ? harnessSel.value : "auto";
    const classify = classifyToggle ? classifyToggle.checked : true;
    conv = JSON.parse(convert_session_json(jsonlEditor.value, harness, classify));
    if (conv.ok) {
      primaryTapeJson = conv.tape_json;
      tapeEditor.value = conv.tape_json;
      const redactedCount = conv.tape?.run?.redacted_values ?? 0;
      const detected = conv.tape?.run?.harness ?? harness;
      redactionBadge.textContent = `${detected} | ${redactedCount} path(s) redacted`;
    } else {
      redactionBadge.textContent = "Conversion failed";
    }
  }

  const expected = expectedDigestEl.value.trim();
  const info = JSON.parse(inspect_tape_json(primaryTapeJson, expected));
  const defects = info.defects || [];
  const screen = info.screen;
  const screenHits = screen ? screen.paths_found : 0;

  digestHex.textContent = info.digest || (info.digest_error ? `ERROR: ${info.digest_error}` : "-");

  if (info.verified === true) {
    verifyBadge.hidden = false;
    verifyBadge.className = "badge badge-sound";
    verifyBadge.textContent = "DIGEST MATCHES";
  } else if (info.verified === false) {
    verifyBadge.hidden = false;
    verifyBadge.className = "badge badge-defect";
    verifyBadge.textContent = "DIGEST MISMATCH";
  } else {
    verifyBadge.hidden = true;
  }

  if (!info.ok || !info.valid) {
    statusBanner.className = "status-banner status-defect";
    const errs = !info.ok ? [info.error] : defects;
    statusBanner.innerHTML = `<span>EXIT 1: ${errs.length} structural defect(s)</span><span class="badge badge-defect">INVALID TAPE</span>`;
    defectsBox.hidden = false;
    defectsBox.innerHTML = errs.map((d) => `<div>${esc(d)}</div>`).join("");
  } else if (info.verified === false) {
    statusBanner.className = "status-banner status-defect";
    statusBanner.innerHTML = `<span>EXIT 1: Canonical Form 1 SHA-256 mismatch (tape modified)</span><span class="badge badge-defect">TAMPERED</span>`;
    defectsBox.hidden = true;
  } else if (screenHits > 0) {
    statusBanner.className = "status-banner status-warn";
    statusBanner.innerHTML = `<span>EXIT 1 (screen): ${screenHits} unredacted POSIX path hit(s) detected</span><span class="badge badge-warn">PATH LEAK</span>`;
    defectsBox.hidden = true;
  } else {
    const evCount = info.tape?.events?.length ?? 0;
    const outcomeStatus = info.tape?.outcome?.status ?? "unknown";
    statusBanner.className = "status-banner status-sound";
    statusBanner.innerHTML = `<span>valid tape, ${evCount} events | outcome: ${esc(outcomeStatus)} | screen clean</span><span class="badge badge-sound">SOUND</span>`;
    defectsBox.hidden = true;
  }

  if (info.ok && info.tape) {
    const r = info.tape.run || {};
    const totals = r.totals || {};
    const chips = [
      `harness: ${r.harness || "?"}`,
      `session: ${r.session_id || "?"}`,
      `outcome: ${info.tape.outcome?.status || "?"}`,
      `redacted_values: ${r.redacted_values ?? 0}`,
      `input_tokens: ${totals.input_tokens ?? 0}`,
      `output_tokens: ${totals.output_tokens ?? 0}`,
      `screen_hits: ${screenHits}`,
    ];
    summaryChips.innerHTML = chips.map((c) => `<span class="chip">${esc(c)}</span>`).join("");
  } else {
    summaryChips.innerHTML = "";
  }

  sliceControls.hidden = activeTab !== "slice";

  if (activeTab === "playback" && info.ok && info.valid) {
    timelineView.hidden = false;
    inspectorOut.hidden = true;
    renderTimeline(info.tape);
  } else {
    timelineView.hidden = true;
    inspectorOut.hidden = false;
    if (activeTab === "playback") {
      inspectorOut.textContent = info.error || defects.join("\n");
    } else if (activeTab === "json") {
      inspectorOut.textContent = primaryTapeJson;
    } else if (activeTab === "screen") {
      inspectorOut.textContent = screen ? JSON.stringify(screen, null, 2) : (info.error || defects.join("\n"));
    } else if (activeTab === "slice") {
      const sliced = JSON.parse(
        slice_tape_json(primaryTapeJson, sliceFrom.value, sliceTo.value, sliceKinds.value)
      );
      inspectorOut.textContent = sliced.ok
        ? `// Sliced digest: ${sliced.digest}\n// run.slice_of: ${JSON.stringify(sliced.slice_of)}\n\n${sliced.tape_json}`
        : `error, ${sliced.error}`;
    } else if (activeTab === "compare") {
      const cmp = JSON.parse(compare_tapes_json(primaryTapeJson, tapeBEditor.value));
      inspectorOut.textContent = cmp.ok
        ? JSON.stringify(cmp.document, null, 2)
        : `error, ${cmp.error}`;
    }
  }
}

function loadPreset(id) {
  activePresetId = id;
  const p = presets.find((x) => x.id === id) || presets[0];
  activeMode = p.mode;
  document.getElementById("jsonl-wrap").hidden = activeMode !== "jsonl";
  document.getElementById("tape-wrap").hidden = activeMode === "jsonl";
  document.getElementById("compare-wrap").hidden = activeMode !== "compare";
  document.getElementById("tape-label").textContent =
    activeMode === "compare" ? "Baseline Tape A" : "Flighttape 1.0 JSON";

  jsonlEditor.value = p.jsonl;
  tapeEditor.value = p.tapeJson;
  tapeBEditor.value = p.tapeBJson;
  expectedDigestEl.value = p.expectedDigest;
  const harnessSel = document.getElementById("harness-select");
  if (harnessSel) harnessSel.value = "auto";
  const classifyToggle = document.getElementById("classify-tools-toggle");
  if (classifyToggle) classifyToggle.checked = true;
  actionFeedback.textContent = "";

  for (const btn of document.querySelectorAll(".preset-btn")) {
    btn.classList.toggle("active", btn.dataset.id === p.id);
  }
  setTab(p.tab);
}

async function boot() {
  await init();
  presets = buildPresets();

  const presetRow = document.getElementById("presets");
  presetRow.innerHTML = presets
    .map((p) => `<button type="button" class="preset-btn" data-id="${p.id}">${esc(p.label)}</button>`)
    .join("");
  presetRow.addEventListener("click", (ev) => {
    const btn = ev.target.closest(".preset-btn");
    if (btn) loadPreset(btn.dataset.id);
  });

  for (const btn of document.querySelectorAll(".tab-btn")) {
    btn.addEventListener("click", () => setTab(btn.dataset.tab));
  }

  for (const el of [jsonlEditor, tapeEditor, tapeBEditor, expectedDigestEl, sliceFrom, sliceTo, sliceKinds]) {
    el.addEventListener("input", render);
  }
  const harnessSel = document.getElementById("harness-select");
  const classifyToggle = document.getElementById("classify-tools-toggle");
  if (harnessSel) harnessSel.addEventListener("change", render);
  if (classifyToggle) classifyToggle.addEventListener("change", render);

  const exportBtn = document.getElementById("export-html-btn");
  if (exportBtn) {
    exportBtn.addEventListener("click", () => {
      const res = JSON.parse(export_html_from_tape(tapeEditor.value));
      if (res.ok) {
        const blob = new Blob([res.html], { type: "text/html" });
        const a = document.createElement("a");
        a.href = URL.createObjectURL(blob);
        a.download = "flighttape.html";
        a.click();
        URL.revokeObjectURL(a.href);
        actionFeedback.textContent = `Exported standalone HTML (${res.bytes} bytes).`;
      } else {
        actionFeedback.textContent = `Export failed: ${res.error}`;
      }
    });
  }

  const studioFile = document.getElementById("studio-file-input");
  if (studioFile) {
    studioFile.addEventListener("change", (ev) => {
      const file = ev.target.files && ev.target.files[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => {
        jsonlEditor.value = String(reader.result || "");
        activeMode = "jsonl";
        document.getElementById("jsonl-wrap").hidden = false;
        document.getElementById("tape-wrap").hidden = true;
        document.getElementById("compare-wrap").hidden = true;
        actionFeedback.textContent = `Loaded ${file.name} locally (0 network calls).`;
        render();
      };
      reader.readAsText(file);
    });
  }

  document.getElementById("tamper-btn").addEventListener("click", () => {
    if (activeMode === "jsonl") {
      loadPreset("tamper");
    }
    if (!expectedDigestEl.value.trim() && digestHex.textContent.length === 64) {
      expectedDigestEl.value = digestHex.textContent;
    }
    const raw = tapeEditor.value;
    if (raw.includes("140")) {
      tapeEditor.value = raw.replace("140", "141");
    } else if (raw.includes("zero drift")) {
      tapeEditor.value = raw.replace("zero drift", "ZERO drift");
    } else {
      tapeEditor.value = raw.replace('"status": "completed"', '"status": "failed"');
    }
    actionFeedback.textContent = "Mutated 1 field; Canonical Form 1 digest verification failed.";
    render();
  });

  document.getElementById("leak-btn").addEventListener("click", () => {
    if (activeMode === "jsonl") {
      loadPreset("tamper");
    }
    tapeEditor.value = tapeEditor.value.replace(
      '"prod.env"',
      '"/Users/alice/infra/secrets/prod.env"'
    );
    actionFeedback.textContent = "Injected raw POSIX path; screen caught the hit without echoing it.";
    setTab("screen");
  });

  document.getElementById("reset-btn").addEventListener("click", () => loadPreset(activePresetId));

  const themes = ["auto", "dark", "light"];
  let tIdx = 0;
  document.getElementById("theme-btn").addEventListener("click", (ev) => {
    tIdx = (tIdx + 1) % themes.length;
    document.documentElement.dataset.theme = themes[tIdx];
    ev.target.textContent = `Theme: ${themes[tIdx][0].toUpperCase()}${themes[tIdx].slice(1)}`;
  });

  loadPreset("convert");
}

boot();
