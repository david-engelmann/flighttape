//! Standalone offline HTML flight recorder exporter (`flighttape export-html`).
//!
//! Emits one self-contained, zero-network HTML file embedding the canonical
//! tape JSON (with `<` escaped as `\u003c` so untrusted payloads can never
//! break out of `<script>`), interactive filtering, search, timeline rendering,
//! copyable SHA-256 digest, and one-click `.tape.json` download.

use crate::identity::{canonical_bytes, tape_digest, DigestError};
use crate::value::Value;

fn escape_json_for_script(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 16);
    for ch in raw.chars() {
        match ch {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            other => out.push(other),
        }
    }
    out
}

fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn str_field(obj: Option<&Value>, key: &str, fallback: &str) -> String {
    obj.and_then(|v| v.get(key))
        .and_then(|v| match v {
            Value::Str(t) => t.as_str(),
            _ => None,
        })
        .unwrap_or_else(|| fallback.to_string())
}

/// Render a validated (or digestible) flight tape as a standalone offline HTML document.
pub fn render_tape_html(tape: &Value) -> Result<String, DigestError> {
    let digest = tape_digest(tape)?;
    let canon = canonical_bytes(tape)?;
    let canon_str = String::from_utf8(canon).unwrap_or_else(|_| "{}".to_string());
    let safe_json = escape_json_for_script(&canon_str);
    let safe_digest = escape_html(&digest);

    let run = tape.get("run");
    let harness = escape_html(&str_field(run, "harness", "unknown"));
    let session_id = escape_html(&str_field(run, "session_id", "unknown"));
    let outcome = escape_html(&str_field(tape.get("outcome"), "status", "unknown"));
    let title = format!("flighttape: {session_id} ({harness}, {outcome})");

    Ok(format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="auto">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{title}</title>
  <style>
    :root {{
      color-scheme: light dark;
      --bg: #f6f8fb;
      --surface: #ffffff;
      --surface-2: #eef2f7;
      --border: #d0d7e2;
      --text: #161d29;
      --muted: #556275;
      --accent: #b45309;
      --accent-soft: rgba(180, 83, 9, 0.12);
      --sound: #0f766e;
      --sound-bg: rgba(15, 118, 110, 0.13);
      --defect: #b91c1c;
      --defect-bg: rgba(185, 28, 28, 0.14);
      --blue: #1d4ed8;
      --blue-bg: rgba(29, 78, 216, 0.12);
      --mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
      --sans: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }}
    @media (prefers-color-scheme: dark) {{
      html[data-theme="auto"] {{
        --bg: #0b0f17;
        --surface: #111827;
        --surface-2: #172133;
        --border: #243247;
        --text: #e8eef7;
        --muted: #94a3b8;
        --accent: #f59e0b;
        --accent-soft: rgba(245, 158, 11, 0.15);
        --sound: #34d399;
        --sound-bg: rgba(52, 211, 153, 0.14);
        --defect: #f87171;
        --defect-bg: rgba(248, 113, 113, 0.15);
        --blue: #60a5fa;
        --blue-bg: rgba(96, 165, 250, 0.14);
      }}
    }}
    * {{ box-sizing: border-box; }}
    body {{ margin: 0; font-family: var(--sans); background: var(--bg); color: var(--text); line-height: 1.5; }}
    header {{
      border-bottom: 1px solid var(--border);
      background: var(--surface);
      padding: 16px 24px;
      display: flex;
      flex-wrap: wrap;
      justify-content: space-between;
      align-items: center;
      gap: 12px;
    }}
    h1 {{ margin: 0; font-size: 18px; letter-spacing: -0.02em; }}
    .sub {{ font-size: 12px; color: var(--muted); font-family: var(--mono); word-break: break-all; margin-top: 2px; }}
    .actions {{ display: flex; flex-wrap: wrap; gap: 8px; }}
    button {{
      font-family: var(--sans);
      font-size: 12px;
      font-weight: 600;
      padding: 6px 12px;
      border-radius: 8px;
      border: 1px solid var(--border);
      background: var(--surface-2);
      color: var(--text);
      cursor: pointer;
    }}
    button:hover {{ border-color: var(--accent); }}
    main {{ max-width: 1040px; margin: 0 auto; padding: 20px 24px 48px; }}
    .stats {{
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
      margin-bottom: 16px;
    }}
    .pill {{
      font-family: var(--mono);
      font-size: 12px;
      padding: 4px 10px;
      border-radius: 999px;
      border: 1px solid var(--border);
      background: var(--surface);
    }}
    .pill.sound {{ color: var(--sound); background: var(--sound-bg); border-color: transparent; font-weight: 700; }}
    .pill.defect {{ color: var(--defect); background: var(--defect-bg); border-color: transparent; font-weight: 700; }}
    .pill.accent {{ color: var(--accent); background: var(--accent-soft); border-color: transparent; font-weight: 700; }}
    .pill.blue {{ color: var(--blue); background: var(--blue-bg); border-color: transparent; }}
    .toolbar {{
      display: flex;
      flex-wrap: wrap;
      gap: 10px;
      margin-bottom: 16px;
      align-items: center;
    }}
    input[type="search"], select {{
      font-family: var(--sans);
      font-size: 13px;
      padding: 7px 11px;
      border-radius: 8px;
      border: 1px solid var(--border);
      background: var(--surface);
      color: var(--text);
    }}
    input[type="search"] {{ flex: 1; min-width: 220px; }}
    .event {{
      border: 1px solid var(--border);
      border-radius: 12px;
      background: var(--surface);
      padding: 12px 14px;
      margin-bottom: 10px;
    }}
    .event.err {{ border-color: var(--defect); }}
    .ev-head {{
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
      align-items: center;
      justify-content: space-between;
      margin-bottom: 6px;
    }}
    .ev-meta {{ display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }}
    .seq {{ font-family: var(--mono); font-size: 12px; font-weight: 700; color: var(--accent); }}
    .kind {{ font-family: var(--mono); font-size: 12px; font-weight: 600; }}
    .ts {{ font-family: var(--mono); font-size: 11px; color: var(--muted); }}
    pre {{
      margin: 6px 0 0;
      padding: 10px;
      border-radius: 8px;
      background: var(--surface-2);
      font-family: var(--mono);
      font-size: 12px;
      white-space: pre-wrap;
      word-break: break-word;
      overflow-x: auto;
    }}
    .empty {{ color: var(--muted); font-size: 14px; padding: 24px 0; text-align: center; }}
    footer {{ text-align: center; font-size: 12px; color: var(--muted); padding: 16px 0; }}
  </style>
</head>
<body>
  <header>
    <div>
      <h1>flighttape Flight Recorder</h1>
      <div class="sub" id="digest-line">SHA-256: {safe_digest}</div>
    </div>
    <div class="actions">
      <button id="copy-digest" type="button">Copy SHA-256</button>
      <button id="download-json" type="button">Download .tape.json</button>
      <button id="toggle-theme" type="button">Theme</button>
    </div>
  </header>
  <main>
    <div class="stats" id="stats"></div>
    <div class="toolbar">
      <input id="search" type="search" placeholder="Filter events by text, tool, class, or call_id...">
      <select id="kind-filter">
        <option value="">All kinds</option>
        <option value="message">message</option>
        <option value="tool_call">tool_call</option>
        <option value="tool_result">tool_result</option>
      </select>
      <label style="font-size:12px;color:var(--muted);display:flex;align-items:center;gap:5px;">
        <input id="sidechain-toggle" type="checkbox" checked> Include sidechains
      </label>
    </div>
    <div id="timeline"></div>
    <footer>Exported offline by flighttape (Canonical Form 1, zero network calls).</footer>
  </main>
  <script id="flighttape-data" type="application/json">{safe_json}</script>
  <script>
  (function() {{
    const raw = document.getElementById("flighttape-data").textContent;
    const tape = JSON.parse(raw);
    const digest = "{safe_digest}";
    const statsEl = document.getElementById("stats");
    const timelineEl = document.getElementById("timeline");
    const searchEl = document.getElementById("search");
    const kindEl = document.getElementById("kind-filter");
    const sideEl = document.getElementById("sidechain-toggle");

    function addPill(text, cls) {{
      const span = document.createElement("span");
      span.className = "pill " + (cls || "");
      span.textContent = text;
      statsEl.appendChild(span);
    }}

    const run = tape.run || {{}};
    const totals = run.totals || {{}};
    const outcome = (tape.outcome && tape.outcome.status) || "unknown";
    const outcomeCls = outcome === "completed" ? "sound" : (outcome === "failed" ? "defect" : "accent");
    addPill("harness: " + (run.harness || "unknown"), "blue");
    addPill("session: " + (run.session_id || "unknown"), "");
    addPill("outcome: " + outcome, outcomeCls);
    addPill("events: " + ((tape.events && tape.events.length) || 0), "");
    addPill("tool_calls: " + (totals.tool_calls || 0), "");
    addPill("tokens: " + ((totals.input_tokens || 0) + (totals.output_tokens || 0)), "");
    addPill("redacted: " + (run.redacted_values || 0), "");

    function render() {{
      const q = searchEl.value.trim().toLowerCase();
      const kf = kindEl.value;
      const showSide = sideEl.checked;
      timelineEl.innerHTML = "";
      const events = (tape.events || []).filter(function(ev) {{
        if (!showSide && ev.sidechain) return false;
        if (kf && ev.kind !== kf) return false;
        if (q && JSON.stringify(ev).toLowerCase().indexOf(q) === -1) return false;
        return true;
      }});
      if (!events.length) {{
        const p = document.createElement("div");
        p.className = "empty";
        p.textContent = "No events match the current filters.";
        timelineEl.appendChild(p);
        return;
      }}
      events.forEach(function(ev) {{
        const card = document.createElement("div");
        card.className = "event" + (ev.is_error ? " err" : "");
        const head = document.createElement("div");
        head.className = "ev-head";
        const meta = document.createElement("div");
        meta.className = "ev-meta";
        const seq = document.createElement("span");
        seq.className = "seq";
        seq.textContent = "#" + ev.seq;
        const kind = document.createElement("span");
        kind.className = "kind";
        kind.textContent = ev.kind + (ev.role ? " (" + ev.role + ")" : "");
        meta.appendChild(seq);
        meta.appendChild(kind);
        if (ev.tool) {{
          const tp = document.createElement("span");
          tp.className = "pill accent";
          tp.textContent = ev.tool;
          meta.appendChild(tp);
        }}
        if (ev.tool_class) {{
          const cp = document.createElement("span");
          cp.className = "pill blue";
          cp.textContent = ev.tool_class;
          meta.appendChild(cp);
        }}
        if (ev.is_error) {{
          const ep = document.createElement("span");
          ep.className = "pill defect";
          ep.textContent = "error";
          meta.appendChild(ep);
        }}
        if (ev.sidechain) {{
          const sp = document.createElement("span");
          sp.className = "pill";
          sp.textContent = "sidechain";
          meta.appendChild(sp);
        }}
        head.appendChild(meta);
        if (ev.timestamp) {{
          const ts = document.createElement("span");
          ts.className = "ts";
          ts.textContent = ev.timestamp;
          head.appendChild(ts);
        }}
        card.appendChild(head);
        const body = document.createElement("pre");
        if (ev.kind === "message") {{
          body.textContent = ev.text || "";
        }} else if (ev.kind === "tool_call") {{
          body.textContent = (ev.call_id ? "[" + ev.call_id + "]\n" : "") + JSON.stringify(ev.input || {{}}, null, 2);
        }} else if (ev.kind === "tool_result") {{
          body.textContent = (ev.call_id ? "[" + ev.call_id + "]\n" : "") + (ev.content || "");
        }} else {{
          body.textContent = JSON.stringify(ev, null, 2);
        }}
        card.appendChild(body);
        timelineEl.appendChild(card);
      }});
    }}

    searchEl.addEventListener("input", render);
    kindEl.addEventListener("change", render);
    sideEl.addEventListener("change", render);
    document.getElementById("copy-digest").addEventListener("click", function() {{
      if (navigator.clipboard) navigator.clipboard.writeText(digest);
    }});
    document.getElementById("download-json").addEventListener("click", function() {{
      const blob = new Blob([JSON.stringify(tape, null, 2) + "\n"], {{ type: "application/json" }});
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = (run.session_id || "flighttape") + ".tape.json";
      a.click();
      URL.revokeObjectURL(a.href);
    }});
    document.getElementById("toggle-theme").addEventListener("click", function() {{
      const html = document.documentElement;
      const cur = html.getAttribute("data-theme") || "auto";
      html.setAttribute("data-theme", cur === "dark" ? "light" : "dark");
    }});
    render();
  }})();
  </script>
</body>
</html>
"##
    ))
}
