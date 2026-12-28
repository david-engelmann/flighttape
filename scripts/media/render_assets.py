#!/usr/bin/env python3
"""Deterministic brand SVG, icon/social PNG, and real-output demo GIF generator for flighttape."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
DOCS_ASSETS = REPO_ROOT / "docs" / "assets"
VERSION = "1.1.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0b0f17",
        "bg1": "#111827",
        "bg2": "#0b1120",
        "surface": "#151f32",
        "surface2": "#131c2e",
        "frame": "#243247",
        "stroke": "#334155",
        "title": "#f8fafc",
        "head": "#e2e8f0",
        "body": "#cbd5e1",
        "muted": "#94a3b8",
        "accent": "#f59e0b",
        "accent2": "#34d399",
        "amber_bg": "#2a1e09",
        "amber_ink": "#fde68a",
        "green_bg": "#0c291a",
        "green_ink": "#86efac",
        "red_bg": "#311217",
        "red_ink": "#fca5a5",
        "blue_bg": "#0d2538",
        "blue_ink": "#7dd3fc",
        "purple_bg": "#1e1538",
        "purple_ink": "#ddd6fe",
    },
    "light": {
        "bg0": "#f8fafc",
        "bg1": "#f1f5f9",
        "bg2": "#e2e8f0",
        "surface": "#ffffff",
        "surface2": "#f1f5f9",
        "frame": "#cbd5e1",
        "stroke": "#cbd5e1",
        "title": "#0f172a",
        "head": "#1e293b",
        "body": "#334155",
        "muted": "#475569",
        "accent": "#d97706",
        "accent2": "#0f766e",
        "amber_bg": "#fffbeb",
        "amber_ink": "#b45309",
        "green_bg": "#f0fdf4",
        "green_ink": "#15803d",
        "red_bg": "#fef2f2",
        "red_ink": "#b91c1c",
        "blue_bg": "#eff6ff",
        "blue_ink": "#1d4ed8",
        "purple_bg": "#f5f3ff",
        "purple_ink": "#5b21b6",
    },
}

FONT_SANS = 'ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif'
FONT_MONO = 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace'

BENCH_HOST = "Hosted ubuntu-latest (AMD EPYC 7763, 4 CPUs, --release)"
BENCH_BINARY_SIZE = "1,009.9 KiB"
BENCH_ROWS = [
    ("201 events", "45.5 KiB", 4.12, 2.22, 2.60, "90,541 events/s"),
    ("1,001 events", "226.8 KiB", 14.66, 6.42, 7.82, "155,919 events/s"),
    ("2,001 events", "454.3 KiB", 28.74, 11.77, 15.18, "170,008 events/s"),
]


def render_icon_svg() -> str:
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256" role="img" aria-label="flighttape emblem">
  <defs>
    <linearGradient id="ft-icon-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0b0f17"/>
      <stop offset="100%" stop-color="#111827"/>
    </linearGradient>
    <linearGradient id="ft-icon-acc" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f59e0b"/>
      <stop offset="100%" stop-color="#34d399"/>
    </linearGradient>
  </defs>
  <rect x="8" y="8" width="240" height="240" rx="52" fill="url(#ft-icon-bg)" stroke="#1e293b" stroke-width="4"/>
  <rect x="34" y="34" width="188" height="188" rx="36" fill="#171209" stroke="url(#ft-icon-acc)" stroke-width="4.5"/>
  <circle cx="92" cy="112" r="30" fill="none" stroke="#fbbf24" stroke-width="7"/>
  <circle cx="164" cy="112" r="30" fill="none" stroke="#fbbf24" stroke-width="7"/>
  <circle cx="92" cy="112" r="8.5" fill="#fbbf24"/>
  <circle cx="164" cy="112" r="8.5" fill="#fbbf24"/>
  <line x1="92" y1="142" x2="164" y2="142" stroke="#e2e8f0" stroke-width="7" stroke-linecap="round"/>
  <line x1="68" y1="176" x2="188" y2="176" stroke="#34d399" stroke-width="7" stroke-linecap="round"/>
</svg>
"""


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 168" width="960" height="168" role="img" aria-label="flighttape {VERSION_TAG} brand lockup">
  <defs>
    <linearGradient id="ft-lk-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <linearGradient id="ft-lk-acc-{mode}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{p['accent']}"/>
      <stop offset="100%" stop-color="{p['accent2']}"/>
    </linearGradient>
    <pattern id="ft-lk-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#ft-lk-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#ft-lk-grid-{mode})"/>
  <path d="M 24 4.75 L 936 4.75" stroke="url(#ft-lk-acc-{mode})" stroke-width="2.5" stroke-linecap="round"/>

  <rect x="34" y="34" width="84" height="84" rx="20" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="2"/>
  <circle cx="62" cy="70" r="12" fill="none" stroke="{p['accent']}" stroke-width="3.2"/>
  <circle cx="90" cy="70" r="12" fill="none" stroke="{p['accent']}" stroke-width="3.2"/>
  <circle cx="62" cy="70" r="3.4" fill="{p['accent']}"/>
  <circle cx="90" cy="70" r="3.4" fill="{p['accent']}"/>
  <line x1="62" y1="82" x2="90" y2="82" stroke="{p['head']}" stroke-width="3" stroke-linecap="round"/>
  <line x1="50" y1="98" x2="102" y2="98" stroke="{p['accent2']}" stroke-width="3" stroke-linecap="round"/>

  <text x="142" y="78" font-family='{FONT_SANS}' font-size="44" font-weight="800" fill="{p['title']}" letter-spacing="-1.2">flighttape</text>
  <rect x="356" y="49" width="76" height="26" rx="13" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="394" y="66" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['amber_ink']}">{VERSION_TAG}</text>

  <text x="142" y="114" font-family='{FONT_SANS}' font-size="17" font-weight="500" fill="{p['muted']}">Canonical JSON flight tapes for finished AI agent runs.</text>

  <rect x="634" y="42" width="292" height="32" rx="10" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1"/>
  <text x="780" y="62" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['green_ink']}">170,008 events/s validate | SHA-256</text>
  <rect x="634" y="88" width="292" height="32" rx="10" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="780" y="108" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['amber_ink']}">Single-dep Rust (sha2) | Zero server</text>
</svg>
"""


def render_hero_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 360" width="1200" height="360" role="img" aria-label="flighttape {VERSION_TAG} overview">
  <defs>
    <linearGradient id="ft-hr-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <linearGradient id="ft-hr-acc-{mode}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{p['accent']}"/>
      <stop offset="100%" stop-color="{p['accent2']}"/>
    </linearGradient>
    <pattern id="ft-hr-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="352" rx="18" fill="url(#ft-hr-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="352" rx="18" fill="url(#ft-hr-grid-{mode})"/>
  <path d="M 22 4.75 L 1178 4.75" stroke="url(#ft-hr-acc-{mode})" stroke-width="2.5" stroke-linecap="round"/>

  <rect x="46" y="46" width="54" height="54" rx="14" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.6"/>
  <circle cx="64" cy="69" r="7.5" fill="none" stroke="{p['accent']}" stroke-width="2.2"/>
  <circle cx="82" cy="69" r="7.5" fill="none" stroke="{p['accent']}" stroke-width="2.2"/>
  <circle cx="64" cy="69" r="2.1" fill="{p['accent']}"/>
  <circle cx="82" cy="69" r="2.1" fill="{p['accent']}"/>
  <line x1="64" y1="77" x2="82" y2="77" stroke="{p['head']}" stroke-width="2.2" stroke-linecap="round"/>
  <line x1="56" y1="87" x2="90" y2="87" stroke="{p['accent2']}" stroke-width="2.2" stroke-linecap="round"/>

  <text x="116" y="84" font-family='{FONT_SANS}' font-size="38" font-weight="800" fill="{p['title']}" letter-spacing="-0.8">flighttape</text>
  <rect x="304" y="58" width="72" height="24" rx="12" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="340" y="74" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber_ink']}">{VERSION_TAG}</text>

  <text x="46" y="134" font-family='{FONT_SANS}' font-size="20" font-weight="600" fill="{p['head']}">One canonical flight tape for every finished agent run</text>
  <text x="46" y="166" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Normalizes raw session logs into path-redacted 1.0 JSON with totals and outcomes.</text>
  <text x="46" y="188" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Canonical Form 1 SHA-256 digests verify any cited tape across every machine.</text>

  <rect x="46" y="224" width="184" height="28" rx="14" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="138" y="242" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['amber_ink']}">Rust + CLI + MCP</text>
  <rect x="242" y="224" width="176" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="330" y="242" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">Canonical Form 1</text>
  <rect x="430" y="224" width="168" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="514" y="242" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">POSIX Redaction</text>

  <rect x="46" y="264" width="184" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="138" y="282" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">Compare &amp; Slice</text>
  <rect x="242" y="264" width="176" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="330" y="282" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">WASM Tape Studio</text>
  <rect x="430" y="264" width="168" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="514" y="282" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">Single dep (sha2)</text>

  <rect x="618" y="34" width="550" height="292" rx="14" fill="{p['surface']}" stroke="{p['frame']}" stroke-width="1.2"/>

  <rect x="636" y="54" width="514" height="52" rx="9" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="652" y="74" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['amber_ink']}">CONVERT  |  claude-code-jsonl</text>
  <text x="652" y="93" font-family='{FONT_MONO}' font-size="12" fill="{p['head']}">Sort records in /Users/alice/repo</text>
  <text x="1136" y="74" text-anchor="end" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber_ink']}">REDACTED 1</text>
  <text x="1136" y="93" text-anchor="end" font-family='{FONT_MONO}' font-size="11" fill="{p['amber_ink']}">tape_version 1.0 (5 events)</text>

  <rect x="636" y="118" width="514" height="52" rx="9" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1.2"/>
  <text x="652" y="138" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['green_ink']}">VALIDATE  |  flighttape validate</text>
  <text x="652" y="157" font-family='{FONT_MONO}' font-size="12" fill="{p['head']}">seq 0..4, call_id paired, finite</text>
  <text x="1136" y="138" text-anchor="end" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['green_ink']}">0 DEFECTS</text>
  <text x="1136" y="157" text-anchor="end" font-family='{FONT_MONO}' font-size="11" fill="{p['green_ink']}">outcome: completed</text>

  <rect x="636" y="182" width="514" height="52" rx="9" fill="{p['blue_bg']}" stroke="{p['blue_ink']}" stroke-width="1.2"/>
  <text x="652" y="202" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['blue_ink']}">DIGEST  |  Canonical Form 1</text>
  <text x="652" y="221" font-family='{FONT_MONO}' font-size="12" fill="{p['head']}">UTF-16 keys + ECMAScript floats</text>
  <text x="1136" y="202" text-anchor="end" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['blue_ink']}">SHA-256</text>
  <text x="1136" y="221" text-anchor="end" font-family='{FONT_MONO}' font-size="11" fill="{p['blue_ink']}">a88422b41393c0f6...</text>

  <rect x="636" y="246" width="514" height="52" rx="9" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1.2"/>
  <text x="652" y="266" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['green_ink']}">SCREEN  |  flighttape screen</text>
  <text x="652" y="285" font-family='{FONT_MONO}' font-size="12" fill="{p['head']}">Walk text, content, tool_call.input</text>
  <text x="1136" y="266" text-anchor="end" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['green_ink']}">CLEAN</text>
  <text x="1136" y="285" text-anchor="end" font-family='{FONT_MONO}' font-size="11" fill="{p['green_ink']}">paths_found: 0 (exit 0)</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    stages = [
        ("1. INGEST LOG", "Claude / Codex / Gemini / OAI", "Auto-detect + tool_class", p["blue_bg"], p["blue_ink"], p["blue_ink"]),
        ("2. REDACT PATHS", "Multi-segment POSIX", "Basename + redacted count", p["amber_bg"], p["amber_ink"], p["accent"]),
        ("3. VALIDATE TAPE", "Schema + seq + pairing", "Monotonic ISO timestamps", p["green_bg"], p["green_ink"], p["green_ink"]),
        ("4. CANONICAL PIN", "Canonical Form 1 SHA-256", "Digest never stored in file", p["purple_bg"], p["purple_ink"], p["purple_ink"]),
        ("5. READ &amp; GATE", "CLI, MCP, HTML &amp; Deck", "100-Run WASM Tape Deck", p["red_bg"], p["red_ink"], p["red_ink"]),
    ]
    cards = []
    for idx, (title, sub, metric, bg, ink, border) in enumerate(stages):
        x = 32 + idx * 230
        cards.append(
            f'  <rect x="{x}" y="94" width="210" height="214" rx="14" fill="{p["surface"]}" stroke="{border}" stroke-width="1.4"/>\n'
            f'  <rect x="{x + 14}" y="112" width="182" height="30" rx="8" fill="{bg}"/>\n'
            f'  <text x="{x + 105}" y="131" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11.5" font-weight="700" fill="{ink}">{title}</text>\n'
            f'  <text x="{x + 105}" y="178" text-anchor="middle" font-family=\'{FONT_SANS}\' font-size="13.5" font-weight="600" fill="{p["head"]}">{sub}</text>\n'
            f'  <rect x="{x + 16}" y="246" width="178" height="34" rx="17" fill="{p["surface2"]}" stroke="{p["stroke"]}" stroke-width="1"/>\n'
            f'  <text x="{x + 105}" y="267" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11" font-weight="600" fill="{p["body"]}">{metric}</text>'
        )
        if idx < 4:
            ax1 = x + 212
            ax2 = x + 228
            cards.append(
                f'  <line x1="{ax1}" y1="201" x2="{ax2}" y2="201" stroke="{p["accent"]}" stroke-width="2" stroke-linecap="round"/>'
            )
    body = "\n".join(cards)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 340" width="1200" height="340" role="img" aria-label="flighttape five-stage recording and verification architecture">
  <defs>
    <linearGradient id="ft-hw-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="ft-hw-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="332" rx="18" fill="url(#ft-hw-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="332" rx="18" fill="url(#ft-hw-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">How Flighttape Normalizes, Pins, and Screens Runs</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Every run converts once into tape_version 1.0; every reader verifies the same Canonical Form 1 SHA-256 digest.</text>
{body}
</svg>
"""


def render_canonical_vs_tamper_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 340" width="1200" height="340" role="img" aria-label="Canonical Form 1 identity, path leak screening, and tamper or diff checks">
  <defs>
    <linearGradient id="ft-ct-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="ft-ct-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="332" rx="18" fill="url(#ft-ct-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="332" rx="18" fill="url(#ft-ct-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">Canonical Form 1 Identity vs. Leak Screening vs. CI Gates</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Portable byte canonicalization across languages, non-echoing path screening, and atomic output guarantees.</text>

  <rect x="34" y="96" width="356" height="206" rx="14" fill="{p['surface']}" stroke="{p['blue_ink']}" stroke-width="1.4"/>
  <rect x="52" y="114" width="320" height="28" rx="8" fill="{p['blue_bg']}"/>
  <text x="212" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['blue_ink']}">1. CANONICAL FORM 1 (FT-26)</text>
  <text x="52" y="170" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">UTF-16 key sort | 4300-digit ints</text>
  <text x="52" y="196" font-family='{FONT_MONO}' font-size="12.5" fill="{p['blue_ink']}">ECMAScript shortest round-trip f64</text>
  <text x="52" y="234" font-family='{FONT_SANS}' font-size="13.5" fill="{p['head']}">Same bytes on Python, Rust, and WASM.</text>
  <text x="52" y="258" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Refuses NaN, Infinity, lone surrogates.</text>
  <text x="52" y="282" font-family='{FONT_MONO}' font-size="11.5" fill="{p['blue_ink']}">verify checks 1-byte tamper in ms</text>

  <rect x="422" y="96" width="356" height="206" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.4"/>
  <rect x="440" y="114" width="320" height="28" rx="8" fill="{p['amber_bg']}"/>
  <text x="600" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber_ink']}">2. REDACTION &amp; SCREEN AUDIT</text>
  <text x="440" y="170" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">/Users/alice/app.py -&gt; app.py</text>
  <text x="440" y="196" font-family='{FONT_MONO}' font-size="12.5" fill="{p['amber_ink']}">screen catches leftover POSIX paths</text>
  <text x="440" y="234" font-family='{FONT_SANS}' font-size="13.5" fill="{p['head']}">Walks message.text, content, input.</text>
  <text x="440" y="258" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Reports event seq &amp; path, never raw text.</text>
  <text x="440" y="282" font-family='{FONT_MONO}' font-size="11.5" fill="{p['amber_ink']}">screen -o refuses input overwrite</text>

  <rect x="810" y="96" width="356" height="206" rx="14" fill="{p['surface']}" stroke="{p['green_ink']}" stroke-width="1.4"/>
  <rect x="828" y="114" width="320" height="28" rx="8" fill="{p['green_bg']}"/>
  <text x="988" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['green_ink']}">3. DIFF, ROLLUP &amp; SLICE</text>
  <text x="828" y="170" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">compare --check a.json b.json</text>
  <text x="828" y="196" font-family='{FONT_MONO}' font-size="12.5" fill="{p['green_ink']}">slice --from 0 --to 3 -o out.json</text>
  <text x="828" y="234" font-family='{FONT_SANS}' font-size="13.5" fill="{p['head']}">Atomic sibling-temp 0600 file writes.</text>
  <text x="828" y="258" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Slices carry run.slice_of.digest pin.</text>
  <text x="828" y="282" font-family='{FONT_MONO}' font-size="11.5" fill="{p['green_ink']}">compare --check exits 1 on CI diff</text>
</svg>
"""


def render_benchmark_chart_svg(mode: str) -> str:
    p = THEMES[mode]
    max_ms = max(r[2] for r in BENCH_ROWS)
    bar_max = 420.0
    rows_svg = []
    for idx, (label, size, conv_ms, val_ms, scr_ms, tput) in enumerate(BENCH_ROWS):
        y = 104 + idx * 62
        w_val = max(14, int(round(bar_max * (val_ms / max_ms))))
        rows_svg.append(
            f'  <text x="34" y="{y + 18}" font-family=\'{FONT_MONO}\' font-size="13" font-weight="700" fill="{p["head"]}">{label} ({size})</text>\n'
            f'  <rect x="278" y="{y - 2}" width="{int(bar_max)}" height="28" rx="7" fill="{p["surface2"]}" stroke="{p["stroke"]}" stroke-width="1"/>\n'
            f'  <rect x="278" y="{y - 2}" width="{w_val}" height="28" rx="7" fill="{p["accent"]}"/>\n'
            f'  <text x="716" y="{y + 18}" font-family=\'{FONT_MONO}\' font-size="12.5" font-weight="700" fill="{p["amber_ink"]}">{val_ms:.2f} ms validate | {conv_ms:.2f} ms convert | {tput}</text>'
        )
    joined = "\n".join(rows_svg)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 300" width="1200" height="300" role="img" aria-label="flighttape hosted benchmark profile">
  <defs>
    <linearGradient id="ft-bm-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="ft-bm-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="292" rx="18" fill="url(#ft-bm-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="292" rx="18" fill="url(#ft-bm-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">Conversion, Validation, and Digest Throughput</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="13.5" fill="{p['muted']}">{BENCH_HOST} | {BENCH_BINARY_SIZE} stripped binary | scripts/bench.py</text>
{joined}
</svg>
"""


def render_retrospective_arc_svg(mode: str) -> str:
    p = THEMES[mode]
    nodes = [
        (40, 148, 260, 74, "flighttape", "Canonical 1.0 run tape &amp; digest", True),
        (332, 148, 260, 74, "onrecord", "Append-only claim &amp; receipt store", False),
        (624, 148, 260, 74, "tetlock", "Pre-action confession &amp; grading", False),
        (916, 148, 244, 74, "muda", "Monthly Git rework statement", False),
        (80, 264, 320, 72, "unheard", "Rule obedience scorer", False),
        (440, 264, 320, 72, "bluepencil", "Evidence-backed rules editor", False),
        (800, 264, 320, 72, "retroforge", "Multi-tape setup proposal hunks", False),
        (240, 368, 340, 68, "secondtake", "Matched A/B setup regression watch", False),
        (620, 368, 340, 68, "touchstone", "Keep / kill / rerun experiment registry", False),
    ]
    rects = []
    for x, y, w, h, name, sub, is_here in nodes:
        fill = p["amber_bg"] if is_here else p["surface"]
        stroke = p["accent"] if is_here else p["stroke"]
        sw = "2.2" if is_here else "1.3"
        title_col = p["amber_ink"] if is_here else p["title"]
        badge = ""
        if is_here:
            badge = (
                f'  <rect x="{x + w - 94}" y="{y + 10}" width="80" height="20" rx="10" fill="{p["accent"]}"/>\n'
                f'  <text x="{x + w - 54}" y="{y + 24}" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="9.5" font-weight="700" fill="{p["bg0"]}">THIS REPO</text>\n'
            )
        rects.append(
            f'  <rect x="{x}" y="{y}" width="{w}" height="{h}" rx="12" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>\n'
            f'{badge}'
            f'  <text x="{x + 16}" y="{y + 28}" font-family=\'{FONT_MONO}\' font-size="14" font-weight="700" fill="{title_col}">{name}</text>\n'
            f'  <text x="{x + 16}" y="{y + 52}" font-family=\'{FONT_SANS}\' font-size="12" fill="{p["muted"]}">{sub}</text>'
        )
    cards = "\n".join(rects)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 462" width="1200" height="462" role="img" aria-label="Retrospective Line architecture highlighting flighttape">
  <defs>
    <linearGradient id="ft-ra-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="ft-ra-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="454" rx="18" fill="url(#ft-ra-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="454" rx="18" fill="url(#ft-ra-grid-{mode})"/>
  <text x="34" y="42" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">Where Flighttape Fits in the Retrospective Line</text>
  <text x="34" y="64" font-family='{FONT_SANS}' font-size="13.5" fill="{p['muted']}">Standalone recording substrate (sha2 only); downstream tools read validated 1.0 tapes and Canonical Form 1 digests.</text>

  <rect x="370" y="78" width="460" height="48" rx="11" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1.2"/>
  <text x="600" y="100" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['head']}">impatient-programming</text>
  <text x="600" y="117" text-anchor="middle" font-family='{FONT_SANS}' font-size="11.5" fill="{p['muted']}">Ten engineering principles &amp; executable document guard</text>
  <line x1="600" y1="126" x2="600" y2="146" stroke="{p['stroke']}" stroke-width="1.5" stroke-dasharray="4 4"/>
  <line x1="300" y1="185" x2="332" y2="185" stroke="{p['accent']}" stroke-width="2"/>
  <line x1="592" y1="185" x2="624" y2="185" stroke="{p['stroke']}" stroke-width="1.5"/>
  <line x1="170" y1="222" x2="220" y2="264" stroke="{p['accent']}" stroke-width="2"/>
  <line x1="400" y1="300" x2="440" y2="300" stroke="{p['stroke']}" stroke-width="1.5"/>
  <line x1="600" y1="336" x2="420" y2="368" stroke="{p['accent']}" stroke-width="1.8"/>
  <line x1="580" y1="402" x2="620" y2="402" stroke="{p['stroke']}" stroke-width="1.5"/>
{cards}
</svg>
"""


def render_social_card_svg() -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="flighttape {VERSION_TAG} social card">
  <defs>
    <linearGradient id="ft-sc-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0b0f17"/>
      <stop offset="60%" stop-color="#111827"/>
      <stop offset="100%" stop-color="#0b1120"/>
    </linearGradient>
    <linearGradient id="ft-sc-acc" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#f59e0b"/>
      <stop offset="100%" stop-color="#34d399"/>
    </linearGradient>
    <pattern id="ft-sc-grid" width="26" height="26" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="#94a3b8" fill-opacity="0.14"/>
    </pattern>
  </defs>
  <rect width="1280" height="640" fill="url(#ft-sc-bg)"/>
  <rect width="1280" height="640" fill="url(#ft-sc-grid)"/>
  <rect x="0" y="0" width="1280" height="4" fill="url(#ft-sc-acc)"/>

  <text x="56" y="64" font-family='{FONT_MONO}' font-size="17" font-weight="600" fill="#94a3b8">github.com/david-engelmann/flighttape</text>
  <rect x="1136" y="42" width="88" height="32" rx="16" fill="#2a1e09" stroke="#f59e0b" stroke-width="1.5"/>
  <text x="1180" y="63" text-anchor="middle" font-family='{FONT_MONO}' font-size="16" font-weight="700" fill="#fde68a">{VERSION_TAG}</text>

  <rect x="56" y="136" width="78" height="78" rx="18" fill="#171209" stroke="#f59e0b" stroke-width="2.5"/>
  <circle cx="82" cy="170" r="11" fill="none" stroke="#fbbf24" stroke-width="2.8"/>
  <circle cx="108" cy="170" r="11" fill="none" stroke="#fbbf24" stroke-width="2.8"/>
  <circle cx="82" cy="170" r="3" fill="#fbbf24"/>
  <circle cx="108" cy="170" r="3" fill="#fbbf24"/>
  <line x1="82" y1="181" x2="108" y2="181" stroke="#e2e8f0" stroke-width="2.8" stroke-linecap="round"/>
  <line x1="72" y1="195" x2="118" y2="195" stroke="#34d399" stroke-width="2.8" stroke-linecap="round"/>

  <text x="154" y="198" font-family='{FONT_SANS}' font-size="68" font-weight="800" fill="#f8fafc" letter-spacing="-2">flighttape</text>
  <text x="56" y="264" font-family='{FONT_SANS}' font-size="29" font-weight="700" fill="#e2e8f0">Canonical flight tapes for</text>
  <text x="56" y="302" font-family='{FONT_SANS}' font-size="29" font-weight="700" fill="#e2e8f0">finished AI agent runs</text>
  <text x="56" y="350" font-family='{FONT_SANS}' font-size="19" fill="#94a3b8">Path-redacted 1.0 bundles, Canonical Form 1 digests,</text>
  <text x="56" y="378" font-family='{FONT_SANS}' font-size="19" fill="#94a3b8">run diffs, slicing, local MCP, and WASM Tape Studio.</text>

  <rect x="708" y="148" width="516" height="316" rx="18" fill="#0f172a" stroke="#293548" stroke-width="1.5"/>
  <rect x="728" y="170" width="476" height="58" rx="10" fill="#2a1e09" stroke="#f59e0b" stroke-width="1.2"/>
  <text x="744" y="204" font-family='{FONT_MONO}' font-size="14" fill="#fde68a">flighttape convert run.jsonl</text>
  <text x="1188" y="204" text-anchor="end" font-family='{FONT_MONO}' font-size="14" font-weight="800" fill="#fde68a">CONVERT &amp; REDACT</text>

  <rect x="728" y="242" width="476" height="58" rx="10" fill="#0c291a" stroke="#22c55e" stroke-width="1.2"/>
  <text x="744" y="276" font-family='{FONT_MONO}' font-size="14" fill="#86efac">flighttape validate run.json</text>
  <text x="1188" y="276" text-anchor="end" font-family='{FONT_MONO}' font-size="14" font-weight="800" fill="#86efac">VALID (0 DEFECTS)</text>

  <rect x="728" y="314" width="476" height="58" rx="10" fill="#0d2538" stroke="#60a5fa" stroke-width="1.2"/>
  <text x="744" y="348" font-family='{FONT_MONO}' font-size="14" fill="#7dd3fc">flighttape digest run.json</text>
  <text x="1188" y="348" text-anchor="end" font-family='{FONT_MONO}' font-size="14" font-weight="800" fill="#7dd3fc">SHA-256 CANONICAL</text>

  <rect x="728" y="386" width="476" height="58" rx="10" fill="#0c291a" stroke="#34d399" stroke-width="1.2"/>
  <text x="744" y="420" font-family='{FONT_MONO}' font-size="14" fill="#86efac">flighttape screen run.json</text>
  <text x="1188" y="420" text-anchor="end" font-family='{FONT_MONO}' font-size="14" font-weight="800" fill="#86efac">CLEAN (0 LEAKS)</text>

  <rect x="56" y="546" width="256" height="40" rx="20" fill="#2a1e09" stroke="#f59e0b" stroke-width="1.2"/>
  <text x="184" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="700" fill="#fde68a">cargo install flighttape</text>
  <rect x="328" y="546" width="164" height="40" rx="20" fill="#131c2e" stroke="#334155" stroke-width="1.2"/>
  <text x="410" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="#cbd5e1">flighttape mcp</text>
  <rect x="508" y="546" width="184" height="40" rx="20" fill="#131c2e" stroke="#334155" stroke-width="1.2"/>
  <text x="600" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="#cbd5e1">WASM Tape Studio</text>
  <rect x="708" y="546" width="184" height="40" rx="20" fill="#131c2e" stroke="#334155" stroke-width="1.2"/>
  <text x="800" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="#cbd5e1">Single-Dep Rust</text>
  <rect x="908" y="546" width="144" height="40" rx="20" fill="#131c2e" stroke="#334155" stroke-width="1.2"/>
  <text x="980" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="#cbd5e1">Zero Server</text>
</svg>
"""


SOCIAL_CARD_HTML = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 1280px;
    height: 640px;
    overflow: hidden;
    background: #0b0f17;
    color: #f8fafc;
    font-family: {FONT_SANS};
  }}
  .canvas {{
    position: relative;
    width: 1280px;
    height: 640px;
    background:
      radial-gradient(circle at 82% 20%, rgba(245, 158, 11, 0.16), transparent 45%),
      radial-gradient(circle at 18% 85%, rgba(52, 211, 153, 0.12), transparent 45%),
      linear-gradient(135deg, #0b0f17 0%, #111827 60%, #0b1120 100%);
    padding: 46px 56px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }}
  .top-accent {{
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 4px;
    background: linear-gradient(90deg, #f59e0b, #34d399);
  }}
  .grid-overlay {{
    position: absolute;
    inset: 0;
    background-image: radial-gradient(rgba(148, 163, 184, 0.14) 1px, transparent 1px);
    background-size: 26px 26px;
    pointer-events: none;
  }}
  .top-rule {{
    position: relative;
    display: flex;
    justify-content: space-between;
    align-items: center;
    z-index: 1;
  }}
  .repo {{
    font-family: {FONT_MONO};
    font-size: 17px;
    color: #94a3b8;
    font-weight: 600;
  }}
  .ver-badge {{
    padding: 6px 16px;
    border-radius: 999px;
    background: #2a1e09;
    border: 1.5px solid #f59e0b;
    color: #fde68a;
    font-family: {FONT_MONO};
    font-size: 16px;
    font-weight: 700;
  }}
  .main-grid {{
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: 1.06fr 0.94fr;
    gap: 38px;
    align-items: center;
  }}
  .brand-row {{
    display: flex;
    align-items: center;
    gap: 20px;
    margin-bottom: 22px;
  }}
  h1 {{
    font-size: 68px;
    font-weight: 800;
    letter-spacing: -2px;
    line-height: 1;
  }}
  .headline {{
    font-size: 29px;
    font-weight: 700;
    color: #e2e8f0;
    line-height: 1.25;
    margin-bottom: 14px;
  }}
  .sub {{
    font-size: 19px;
    color: #94a3b8;
    line-height: 1.48;
  }}
  .panel {{
    background: rgba(15, 23, 42, 0.92);
    border: 1.5px solid #293548;
    border-radius: 18px;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.45);
  }}
  .row {{
    border-radius: 10px;
    padding: 13px 16px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-family: {FONT_MONO};
    font-size: 14px;
  }}
  .r-amber {{ background: #2a1e09; border: 1px solid #f59e0b; color: #fde68a; }}
  .r-sound {{ background: #0c291a; border: 1px solid #22c55e; color: #86efac; }}
  .r-blue {{ background: #0d2538; border: 1px solid #60a5fa; color: #7dd3fc; }}
  .r-clean {{ background: #0c291a; border: 1px solid #34d399; color: #86efac; }}
  .tag {{ font-weight: 800; letter-spacing: 0.04em; }}
  .footer {{
    position: relative;
    z-index: 1;
    display: flex;
    gap: 14px;
    flex-wrap: wrap;
  }}
  .pill {{
    padding: 10px 18px;
    border-radius: 999px;
    background: #131c2e;
    border: 1px solid #334155;
    font-family: {FONT_MONO};
    font-size: 15px;
    color: #cbd5e1;
    font-weight: 600;
  }}
  .pill.acc {{
    background: #2a1e09;
    border-color: #f59e0b;
    color: #fde68a;
  }}
</style>
</head>
<body>
  <div class="canvas">
    <div class="top-accent"></div>
    <div class="grid-overlay"></div>
    <div class="top-rule">
      <div class="repo">github.com/david-engelmann/flighttape</div>
      <div class="ver-badge">{VERSION_TAG}</div>
    </div>
    <div class="main-grid">
      <div>
        <div class="brand-row">
          <svg width="78" height="78" viewBox="0 0 84 84">
            <rect x="2" y="2" width="80" height="80" rx="18" fill="#171209" stroke="#f59e0b" stroke-width="2.5"/>
            <circle cx="29" cy="37" r="12" fill="none" stroke="#fbbf24" stroke-width="3"/>
            <circle cx="55" cy="37" r="12" fill="none" stroke="#fbbf24" stroke-width="3"/>
            <circle cx="29" cy="37" r="3.2" fill="#fbbf24"/>
            <circle cx="55" cy="37" r="3.2" fill="#fbbf24"/>
            <line x1="29" y1="49" x2="55" y2="49" stroke="#e2e8f0" stroke-width="3" stroke-linecap="round"/>
            <line x1="19" y1="63" x2="65" y2="63" stroke="#34d399" stroke-width="3" stroke-linecap="round"/>
          </svg>
          <h1>flighttape</h1>
        </div>
        <div class="headline">Canonical flight tapes for finished AI agent runs</div>
        <div class="sub">Multi-harness 1.0 JSON bundles (Claude Code, Codex, Gemini, OpenAI), Canonical Form 1 SHA-256 digests, offline HTML export, stdio MCP server, and 100-Run WASM Flight Tape Deck.</div>
      </div>
      <div class="panel">
        <div class="row r-amber"><span>flighttape convert --harness auto</span><span class="tag">4 HARNESSES</span></div>
        <div class="row r-sound"><span>flighttape validate run.json</span><span class="tag">VALID (0 DEFECTS)</span></div>
        <div class="row r-blue"><span>flighttape export-html run.json</span><span class="tag">OFFLINE VIEWER</span></div>
        <div class="row r-clean"><span>flighttape screen run.json</span><span class="tag">100/100 CLEAN</span></div>
      </div>
    </div>
    <div class="footer">
      <div class="pill acc">100-Run WASM Deck</div>
      <div class="pill">4 Harnesses</div>
      <div class="pill">flighttape mcp</div>
      <div class="pill">export-html</div>
      <div class="pill">Single-Dep Rust</div>
    </div>
  </div>
</body>
</html>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    raw = path.read_bytes()
    assert raw[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", raw[16:24])
    return width, height


def chrome_screenshot(html: str, width: int, height: int, out_png: Path) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        html_path = Path(tmpdir) / "render.html"
        profile_dir = Path(tmpdir) / "chrome-profile"
        tmp_png = Path(tmpdir) / "shot.png"
        html_path.write_text(html, encoding="utf-8")
        proc = subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                f"--user-data-dir={profile_dir}",
                f"--window-size={width},{height}",
                f"--screenshot={tmp_png}",
                f"file://{html_path}",
            ],
            check=False,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if not tmp_png.is_file() or tmp_png.stat().st_size == 0:
            raise RuntimeError(f"headless Chrome failed with exit code {proc.returncode}")
        w, h = png_dimensions(tmp_png)
        assert (w, h) == (width, height), f"expected {width}x{height}, got {w}x{h}"
        shutil.copyfile(tmp_png, out_png)


def render_png_assets() -> None:
    social_tmp = DOCS_ASSETS / "social-card.png"
    chrome_screenshot(SOCIAL_CARD_HTML, 1280, 640, social_tmp)
    shutil.copyfile(social_tmp, DOCS_MEDIA / "social-card.png")
    shutil.copyfile(social_tmp, DOCS_MEDIA / "social-card-dark.png")

    icon_html = f"""<!DOCTYPE html>
<html><head><meta charset="utf-8"><style>
html, body {{ width: 256px; height: 256px; margin: 0; padding: 0; overflow: hidden; background: transparent; }}
</style></head><body>{render_icon_svg()}</body></html>"""
    chrome_screenshot(icon_html, 256, 256, DOCS_MEDIA / "icon.png")


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    """Run real flighttape commands to produce an authentic asciinema v2 cast."""
    ex_a = REPO_ROOT / "examples" / "session-a.jsonl"
    ex_b = REPO_ROOT / "examples" / "session-b.jsonl"
    tape_a = scratch / "run-a.tape.json"
    tape_b = scratch / "run-b.tape.json"
    tampered = scratch / "tampered.tape.json"

    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            text=True,
            capture_output=True,
            cwd=scratch,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    _, ver_out = run_cli(["--version"])
    rc_ca, _ = run_cli(["convert", str(ex_a), "-o", str(tape_a)])
    assert rc_ca == 0
    rc_cb, _ = run_cli(["convert", str(ex_b), "-o", str(tape_b)])
    assert rc_cb == 0
    rc_val, val_out = run_cli(["validate", str(tape_a)])
    assert rc_val == 0
    rc_dig, dig_out = run_cli(["digest", str(tape_a)])
    assert rc_dig == 0
    rc_scr, scr_out = run_cli(["screen", str(tape_a)])
    assert rc_scr == 0
    scr_obj = json.loads(scr_out)
    rc_cmp, cmp_out = run_cli(["compare", "--check", str(tape_a), str(tape_b)])
    assert rc_cmp == 1
    cmp_obj = json.loads(cmp_out)

    tampered.write_text(tape_a.read_text(encoding="utf-8").replace("135", "136", 1), encoding="utf-8")
    rc_ver, ver_err = run_cli(["verify", str(tampered), dig_out])
    assert rc_ver == 1

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.04) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;33m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.015)
        emit("\r\n", 0.14)

    emit(f"\x1b[2J\x1b[H\x1b[1;33m# {ver_out} | canonical 1.0 agent flight tapes\x1b[0m\r\n\r\n", 0.0)

    type_cmd("flighttape convert examples/session-a.jsonl -o a.json && flighttape validate a.json")
    emit(f"\x1b[1;32m{val_out}\x1b[0m\r\n\r\n", 0.65)

    type_cmd("flighttape digest a.json")
    emit(f"\x1b[1;36m{dig_out}\x1b[0m\r\n\r\n", 0.65)

    type_cmd("flighttape screen a.json")
    emit(
        f'\x1b[32m{{"tape": "{scr_obj["tape"][:16]}...", "strings_screened": {scr_obj["strings_screened"]}, "paths_found": {scr_obj["paths_found"]}, "clean": true}}\x1b[0m\r\n\r\n',
        0.9,
    )

    type_cmd("flighttape compare --check a.json b.json")
    changed = cmp_obj["events"]["changed"]
    emit(
        f'\x1b[33m{{"outcome_changed": false, "events_changed": {changed}}}\r\nexit 1 (CI diff gate triggered)\x1b[0m\r\n\r\n',
        1.2,
    )

    type_cmd(f"sed 's/135/136/' a.json > bad.json && flighttape verify bad.json {dig_out[:16]}...")
    emit(f"\x1b[1;31m{ver_err[:74]}...\r\nexit 1 (1-byte tamper caught by Canonical Form 1)\x1b[0m\r\n", 2.0)

    cast_path = scratch / "demo.cast"
    header = json.dumps({"version": 2, "width": 100, "height": 26, "title": f"flighttape {VERSION_TAG}"})
    lines_out = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(lines_out) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "flighttape"
    assert binary.is_file(), f"build release binary first at {binary}"
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        scratch = Path(tmpdir)
        cast_path = build_real_demo_cast(binary, scratch)
        gif_path = DOCS_MEDIA / "demo.gif"
        poster_path = DOCS_MEDIA / "demo-poster.png"
        subprocess.run(
            [
                agg,
                "--theme",
                "monokai",
                "--font-size",
                "16",
                "--cols",
                "100",
                "--rows",
                "26",
                str(cast_path),
                str(gif_path),
            ],
            check=True,
        )
        frames_dir = scratch / "frames"
        frames_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                ffmpeg,
                "-y",
                "-i",
                str(gif_path),
                str(frames_dir / "frame_%04d.png"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        all_frames = sorted(frames_dir.glob("frame_*.png"))
        assert all_frames, "ffmpeg extracted zero frames from demo.gif"
        shutil.copyfile(all_frames[-1], poster_path)
        shutil.copyfile(gif_path, DOCS_MEDIA / "money-shot.gif")
        assert gif_path.stat().st_size < 2_500_000, f"demo.gif too large: {gif_path.stat().st_size}"
        png_dimensions(poster_path)


def render_profile_card_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 280" width="1200" height="280" role="img" aria-label="flighttape {VERSION_TAG} GitHub profile showcase card">
  <defs>
    <linearGradient id="ft-pc-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="ft-pc-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="272" rx="18" fill="url(#ft-pc-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="272" rx="18" fill="url(#ft-pc-grid-{mode})"/>

  <rect x="34" y="34" width="76" height="76" rx="18" fill="{p['surface2']}" stroke="{p['accent']}" stroke-width="2.2"/>
  <circle cx="59" cy="64" r="11" fill="none" stroke="{p['accent']}" stroke-width="2.8"/>
  <circle cx="85" cy="64" r="11" fill="none" stroke="{p['accent']}" stroke-width="2.8"/>
  <circle cx="59" cy="64" r="3" fill="{p['accent']}"/>
  <circle cx="85" cy="64" r="3" fill="{p['accent']}"/>
  <line x1="59" y1="75" x2="85" y2="75" stroke="{p['head']}" stroke-width="2.6" stroke-linecap="round"/>
  <line x1="48" y1="89" x2="96" y2="89" stroke="{p['accent2']}" stroke-width="2.6" stroke-linecap="round"/>

  <text x="130" y="68" font-family='{FONT_SANS}' font-size="38" font-weight="800" fill="{p['title']}" letter-spacing="-1">flighttape</text>
  <rect x="322" y="42" width="78" height="26" rx="13" fill="{p['amber_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="361" y="59" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['amber_ink']}">{VERSION_TAG}</text>
  <text x="130" y="99" font-family='{FONT_SANS}' font-size="16" font-weight="500" fill="{p['muted']}">Black-box flight recorder for AI agent runs. Open 100 audited runs live in your browser.</text>

  <rect x="34" y="138" width="268" height="106" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.3"/>
  <text x="52" y="168" font-family='{FONT_MONO}' font-size="11.5" font-weight="700" fill="{p['amber_ink']}">100-RUN PUBLIC DECK</text>
  <text x="52" y="200" font-family='{FONT_SANS}' font-size="22" font-weight="800" fill="{p['title']}">100 / 100 Verified</text>
  <text x="52" y="226" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">/deck/ | WASM SHA-256 live</text>

  <rect x="320" y="138" width="268" height="106" rx="14" fill="{p['surface']}" stroke="{p['blue_ink']}" stroke-width="1.3"/>
  <text x="338" y="168" font-family='{FONT_MONO}' font-size="11.5" font-weight="700" fill="{p['blue_ink']}">MULTI-HARNESS CORE</text>
  <text x="338" y="200" font-family='{FONT_SANS}' font-size="22" font-weight="800" fill="{p['title']}">4 Native Formats</text>
  <text x="338" y="226" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">Claude | Codex | Gemini | OAI</text>

  <rect x="606" y="138" width="268" height="106" rx="14" fill="{p['surface']}" stroke="{p['green_ink']}" stroke-width="1.3"/>
  <text x="624" y="168" font-family='{FONT_MONO}' font-size="11.5" font-weight="700" fill="{p['green_ink']}">PRIVACY &amp; EXPORT</text>
  <text x="624" y="200" font-family='{FONT_SANS}' font-size="22" font-weight="800" fill="{p['title']}">Zero-Server HTML</text>
  <text x="624" y="226" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">screen audit | export-html</text>

  <rect x="892" y="138" width="274" height="106" rx="14" fill="{p['surface']}" stroke="{p['purple_ink']}" stroke-width="1.3"/>
  <text x="910" y="168" font-family='{FONT_MONO}' font-size="11.5" font-weight="700" fill="{p['purple_ink']}">SINGLE-DEP RUST</text>
  <text x="910" y="200" font-family='{FONT_SANS}' font-size="22" font-weight="800" fill="{p['title']}">14 CLI + 8 MCP</text>
  <text x="910" y="226" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">sha2 only | OIDC trustpub</text>
</svg>
"""


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {
        DOCS_MEDIA / "icon.svg": render_icon_svg(),
        DOCS_ASSETS / "hero.svg": render_hero_svg("dark"),
        DOCS_ASSETS / "social-card.svg": render_social_card_svg(),
        DOCS_MEDIA / "social-card.svg": render_social_card_svg(),
        DOCS_MEDIA / "architecture.svg": render_how_it_works_svg("dark"),
        DOCS_MEDIA / "benchmark-chart.svg": render_benchmark_chart_svg("dark"),
        DOCS_MEDIA / "retrospective-arc.svg": render_retrospective_arc_svg("dark"),
    }
    for mode in ("dark", "light"):
        out[DOCS_ASSETS / f"hero-{mode}.svg"] = render_hero_svg(mode)
        out[DOCS_MEDIA / f"flighttape-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"flighttape-profile-card-{mode}.svg"] = render_profile_card_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"canonical-vs-tamper-{mode}.svg"] = render_canonical_vs_tamper_svg(mode)
        out[DOCS_MEDIA / f"benchmark-chart-{mode}.svg"] = render_benchmark_chart_svg(mode)
        out[DOCS_MEDIA / f"retrospective-arc-{mode}.svg"] = render_retrospective_arc_svg(mode)
    return out


def validate_svg_file(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    assert "\u2014" not in text and "\u2013" not in text, f"typographic dash in {path}"
    root = ET.fromstring(text)
    assert root.tag in ("{http://www.w3.org/2000/svg}svg", "svg"), f"invalid svg tag in {path}"
    assert "viewBox" in root.attrib, f"missing viewBox in {path}"


def check_all() -> None:
    for path, expected in generated_svgs().items():
        actual = path.read_text(encoding="utf-8")
        assert actual == expected, f"stale generated asset: {path}"
        validate_svg_file(path)

    assert png_dimensions(DOCS_ASSETS / "social-card.png") == (1280, 640)
    assert (DOCS_ASSETS / "social-card.png").read_bytes() == (DOCS_MEDIA / "social-card.png").read_bytes()
    assert png_dimensions(DOCS_MEDIA / "icon.png") == (256, 256)
    pw, ph = png_dimensions(DOCS_MEDIA / "demo-poster.png")
    assert pw >= 640 and ph >= 320
    gif_bytes = (DOCS_MEDIA / "demo.gif").read_bytes()
    assert gif_bytes[:6] in (b"GIF87a", b"GIF89a")
    assert 10_000 < len(gif_bytes) < 2_500_000


def main() -> int:
    parser = argparse.ArgumentParser(description="Render and verify flighttape brand visual assets")
    parser.add_argument("--check", action="store_true", help="Verify generated assets without regenerating binaries")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    DOCS_ASSETS.mkdir(parents=True, exist_ok=True)
    if args.check:
        check_all()
        print("render_assets: all visual assets verified cleanly")
        return 0

    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")
    render_png_assets()
    render_demo_gif_and_poster()
    check_all()
    print("render_assets: generated and verified all SVGs, PNGs, demo.gif, and demo-poster.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
