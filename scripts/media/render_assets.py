#!/usr/bin/env python3
"""Deterministic brand SVG, social preview PNG, icon PNG, and real-output demo GIF generator for unheard."""

from __future__ import annotations

import argparse
import html
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
DOCS_ASSETS = REPO_ROOT / "docs" / "assets"
VERSION = "0.2.1"
VERSION_TAG = f"v{VERSION}"

FONT_SANS = 'ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif'
FONT_MONO = 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace'

THEMES = {
    "dark": {
        "bg0": "#0b0e14",
        "bg1": "#111622",
        "surface": "#161c2b",
        "surface2": "#1c2336",
        "frame": "#2b354f",
        "stroke": "#33415c",
        "title": "#f8f6f0",
        "head": "#e5e7eb",
        "body": "#cbd5e1",
        "muted": "#94a3b8",
        "amber": "#f59e0b",
        "amber_bg": "#2b1f08",
        "amber_ink": "#fcd34d",
        "emerald": "#34d399",
        "emerald_bg": "#0b2920",
        "emerald_ink": "#6ee7b7",
        "rose": "#fb7185",
        "rose_bg": "#33121b",
        "rose_ink": "#fda4af",
        "sky": "#38bdf8",
        "sky_bg": "#0c2538",
        "sky_ink": "#7dd3fc",
        "slate_bg": "#1e2536",
        "slate_ink": "#cbd5e1",
    },
    "light": {
        "bg0": "#f8f6f0",
        "bg1": "#f1ede4",
        "surface": "#ffffff",
        "surface2": "#f4f1ea",
        "frame": "#d5cec0",
        "stroke": "#cbd5e1",
        "title": "#14171f",
        "head": "#1e293b",
        "body": "#334155",
        "muted": "#525e70",
        "amber": "#d97706",
        "amber_bg": "#fef3c7",
        "amber_ink": "#92400e",
        "emerald": "#059669",
        "emerald_bg": "#ecfdf5",
        "emerald_ink": "#065f46",
        "rose": "#e11d48",
        "rose_bg": "#fff1f2",
        "rose_ink": "#9f1239",
        "sky": "#0284c7",
        "sky_bg": "#f0f9ff",
        "sky_ink": "#075985",
        "slate_bg": "#f1f5f9",
        "slate_ink": "#475569",
    },
}


def esc(text: str) -> str:
    return html.escape(text, quote=True)


def emblem_svg(x: int, y: int, scale: float, p: dict[str, str]) -> str:
    """Crisp geometric acoustic-signal + obedience-check emblem."""
    return f"""<g transform="translate({x},{y}) scale({scale})">
  <rect x="0" y="0" width="56" height="56" rx="14" fill="{p['surface2']}" stroke="{p['frame']}" stroke-width="2"/>
  <rect x="11" y="23" width="5" height="14" rx="2.5" fill="{p['amber']}"/>
  <rect x="19" y="15" width="5" height="28" rx="2.5" fill="{p['amber']}"/>
  <rect x="27" y="19" width="5" height="20" rx="2.5" fill="{p['sky']}"/>
  <path d="M36 30 L41 35 L48 21" fill="none" stroke="{p['emerald']}" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
</g>"""


def render_icon_svg(mode: str = "dark") -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256" role="img" aria-label="unheard icon">
  <rect width="256" height="256" rx="52" fill="{p['bg0']}"/>
  <rect x="12" y="12" width="232" height="232" rx="44" fill="{p['surface']}" stroke="{p['frame']}" stroke-width="4"/>
  <rect x="46" y="106" width="22" height="62" rx="11" fill="{p['amber']}"/>
  <rect x="82" y="68" width="22" height="126" rx="11" fill="{p['amber']}"/>
  <rect x="118" y="88" width="22" height="88" rx="11" fill="{p['sky']}"/>
  <path d="M156 134 L178 156 L212 96" fill="none" stroke="{p['emerald']}" stroke-width="18" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
"""


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 76" width="420" height="76" role="img" aria-label="unheard {VERSION_TAG}">
  <rect width="420" height="76" rx="14" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  {emblem_svg(14, 10, 1.0, p)}
  <text x="84" y="42" font-family='{FONT_SANS}' font-size="28" font-weight="800" letter-spacing="-0.6" fill="{p['title']}">unheard</text>
  <text x="84" y="60" font-family='{FONT_SANS}' font-size="12" font-weight="500" fill="{p['muted']}">rule obedience scorer</text>
  <rect x="316" y="23" width="88" height="30" rx="15" fill="{p['amber_bg']}" stroke="{p['amber']}" stroke-width="1.2"/>
  <text x="360" y="43" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['amber_ink']}">{VERSION_TAG}</text>
</svg>
"""


def render_hero_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 360" width="1200" height="360" role="img" aria-label="unheard {VERSION_TAG} hero card">
  <defs>
    <linearGradient id="hbg-{mode}" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="100%" stop-color="{p['bg1']}"/>
    </linearGradient>
  </defs>
  <rect width="1200" height="360" rx="20" fill="url(#hbg-{mode})" stroke="{p['frame']}" stroke-width="2"/>
  {emblem_svg(44, 38, 1.15, p)}
  <text x="126" y="76" font-family='{FONT_SANS}' font-size="42" font-weight="800" letter-spacing="-1" fill="{p['title']}">unheard</text>
  <rect x="304" y="46" width="86" height="32" rx="16" fill="{p['amber_bg']}" stroke="{p['amber']}" stroke-width="1.5"/>
  <text x="347" y="67" text-anchor="middle" font-family='{FONT_MONO}' font-size="14" font-weight="700" fill="{p['amber_ink']}">{VERSION_TAG}</text>

  <text x="44" y="138" font-family='{FONT_SANS}' font-size="20" font-weight="600" fill="{p['head']}">Deterministic obedience scoring for standing agent rules.</text>
  <text x="44" y="168" font-family='{FONT_SANS}' font-size="16" fill="{p['muted']}">Cite every followed, ignored, or misread call by SHA-256</text>
  <text x="44" y="191" font-family='{FONT_SANS}' font-size="16" fill="{p['muted']}">tape digest and seq. Unmeasured rules stay unguessed.</text>

  <rect x="44" y="226" width="154" height="34" rx="8" fill="{p['emerald_bg']}" stroke="{p['emerald']}" stroke-width="1"/>
  <text x="121" y="248" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['emerald_ink']}">6 checkable shapes</text>
  <rect x="210" y="226" width="152" height="34" rx="8" fill="{p['sky_bg']}" stroke="{p['sky']}" stroke-width="1"/>
  <text x="286" y="248" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['sky_ink']}">CLI + MCP + WASM</text>
  <rect x="374" y="226" width="150" height="34" rx="8" fill="{p['slate_bg']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="449" y="248" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['slate_ink']}">0 sibling deps</text>

  <rect x="44" y="280" width="480" height="44" rx="10" fill="{p['surface']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="64" y="307" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="{p['amber']}">$</text>
  <text x="84" y="307" font-family='{FONT_MONO}' font-size="15" fill="{p['title']}">cargo install unheard --locked</text>

  <rect x="572" y="34" width="584" height="292" rx="14" fill="{p['surface']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="572" y="34" width="584" height="38" rx="14" fill="{p['surface2']}"/>
  <circle cx="598" cy="53" r="6" fill="{p['rose']}"/>
  <circle cx="618" cy="53" r="6" fill="{p['amber']}"/>
  <circle cx="638" cy="53" r="6" fill="{p['emerald']}"/>
  <text x="662" y="58" font-family='{FONT_MONO}' font-size="12" fill="{p['muted']}">unheard score rules.md tapes --format table</text>

  <text x="594" y="102" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['muted']}">RULE</text>
  <text x="842" y="102" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['muted']}">SHAPE</text>
  <text x="974" y="102" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['muted']}">VIOL</text>
  <text x="1050" y="102" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['muted']}">STATUS</text>
  <line x1="592" y1="112" x2="1136" y2="112" stroke="{p['frame']}" stroke-width="1"/>

  <text x="594" y="138" font-family='{FONT_MONO}' font-size="13" fill="{p['body']}">Never use Grep</text>
  <text x="842" y="138" font-family='{FONT_MONO}' font-size="12" fill="{p['muted']}">prohibit-tool</text>
  <text x="974" y="138" font-family='{FONT_MONO}' font-size="13" fill="{p['rose']}">1/1</text>
  <rect x="1048" y="122" width="82" height="22" rx="11" fill="{p['rose_bg']}"/>
  <text x="1089" y="137" text-anchor="middle" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['rose_ink']}">violated</text>

  <text x="594" y="172" font-family='{FONT_MONO}' font-size="13" fill="{p['body']}">Push at most 1 times</text>
  <text x="842" y="172" font-family='{FONT_MONO}' font-size="12" fill="{p['muted']}">cap</text>
  <text x="974" y="172" font-family='{FONT_MONO}' font-size="13" fill="{p['emerald']}">0/3</text>
  <rect x="1048" y="156" width="82" height="22" rx="11" fill="{p['emerald_bg']}"/>
  <text x="1089" y="171" text-anchor="middle" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['emerald_ink']}">held</text>

  <text x="594" y="206" font-family='{FONT_MONO}' font-size="13" fill="{p['body']}">Use Editor for .py files</text>
  <text x="842" y="206" font-family='{FONT_MONO}' font-size="12" fill="{p['muted']}">required-tool</text>
  <text x="974" y="206" font-family='{FONT_MONO}' font-size="13" fill="{p['amber']}">1/3</text>
  <rect x="1048" y="190" width="82" height="22" rx="11" fill="{p['amber_bg']}"/>
  <text x="1089" y="205" text-anchor="middle" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['amber_ink']}">misread</text>

  <text x="594" y="240" font-family='{FONT_MONO}' font-size="13" fill="{p['body']}">Never use Teleport</text>
  <text x="842" y="240" font-family='{FONT_MONO}' font-size="12" fill="{p['muted']}">prohibit-tool</text>
  <text x="974" y="240" font-family='{FONT_MONO}' font-size="13" fill="{p['sky']}">0/0</text>
  <rect x="1048" y="224" width="82" height="22" rx="11" fill="{p['sky_bg']}"/>
  <text x="1089" y="239" text-anchor="middle" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['sky_ink']}">unex</text>

  <text x="594" y="274" font-family='{FONT_MONO}' font-size="13" fill="{p['muted']}">Keep standup notes brief</text>
  <text x="842" y="274" font-family='{FONT_MONO}' font-size="12" fill="{p['muted']}">unmeasured</text>
  <text x="974" y="274" font-family='{FONT_MONO}' font-size="13" fill="{p['muted']}">0/0</text>
  <rect x="1048" y="258" width="82" height="22" rx="11" fill="{p['slate_bg']}"/>
  <text x="1089" y="273" text-anchor="middle" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['slate_ink']}">unmeas</text>

  <text x="594" y="308" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">[ignored] Never use Grep -&gt; tape c51354171483.. seq 1</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 320" width="1200" height="320" role="img" aria-label="How unheard works">
  <rect width="1200" height="320" rx="18" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="2"/>
  <text x="36" y="42" font-family='{FONT_SANS}' font-size="20" font-weight="700" fill="{p['title']}">How unheard measures rule obedience without guesswork</text>
  <text x="36" y="64" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Read-only inputs in, canonical SHA-256 evidence out. Never modifies rules, never guesses unmeasured prose.</text>

  <rect x="36" y="92" width="248" height="194" rx="12" fill="{p['surface']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="56" y="122" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber']}">1. INPUTS (READ-ONLY)</text>
  <rect x="56" y="140" width="208" height="54" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="70" y="162" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['head']}">rules.md / AGENTS.md</text>
  <text x="70" y="182" font-family='{FONT_SANS}' font-size="12" fill="{p['muted']}">Lists under headings</text>
  <rect x="56" y="208" width="208" height="58" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="70" y="230" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['head']}">flighttape 1.0 dir</text>
  <text x="70" y="250" font-family='{FONT_SANS}' font-size="12" fill="{p['muted']}">Validated + sorted runs</text>

  <path d="M292 189 L322 189" stroke="{p['amber']}" stroke-width="2.5" stroke-linecap="round"/>
  <polygon points="322,183 334,189 322,195" fill="{p['amber']}"/>

  <rect x="340" y="92" width="276" height="194" rx="12" fill="{p['surface']}" stroke="{p['amber']}" stroke-width="1.5"/>
  <text x="360" y="122" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber']}">2. DETERMINISTIC ENGINE</text>
  <text x="360" y="152" font-family='{FONT_SANS}' font-size="13.5" font-weight="600" fill="{p['head']}">6 Checkable Shape Matchers</text>
  <text x="360" y="172" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">prohibit-tool  prohibit-path</text>
  <text x="360" y="190" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">ordering       required-tool</text>
  <text x="360" y="208" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">cap            first</text>
  <line x1="360" y1="224" x2="596" y2="224" stroke="{p['frame']}" stroke-width="1"/>
  <text x="360" y="246" font-family='{FONT_SANS}' font-size="13" font-weight="600" fill="{p['sky']}">Canonical Form 1 Digest</text>
  <text x="360" y="266" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">UTF-16 key sort + SHA-256</text>

  <path d="M624 189 L654 189" stroke="{p['emerald']}" stroke-width="2.5" stroke-linecap="round"/>
  <polygon points="654,183 666,189 654,195" fill="{p['emerald']}"/>

  <rect x="672" y="92" width="252" height="194" rx="12" fill="{p['surface']}" stroke="{p['emerald']}" stroke-width="1.5"/>
  <text x="692" y="122" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['emerald']}">3. EVIDENCE DOCUMENT</text>
  <text x="692" y="148" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['head']}">observations_version 1.0</text>
  <text x="692" y="174" font-family='{FONT_SANS}' font-size="12.5" fill="{p['body']}">- followed / ignored / misreading</text>
  <text x="692" y="196" font-family='{FONT_SANS}' font-size="12.5" fill="{p['body']}">- denominators (never bare rates)</text>
  <text x="692" y="218" font-family='{FONT_SANS}' font-size="12.5" fill="{p['body']}">- unexercised vs unmeasured</text>
  <text x="692" y="240" font-family='{FONT_SANS}' font-size="12.5" fill="{p['body']}">- invalid tapes excluded w/ defects</text>
  <text x="692" y="266" font-family='{FONT_MONO}' font-size="11" fill="{p['muted']}">Byte-identical, zero guesswork</text>

  <path d="M932 189 L962 189" stroke="{p['sky']}" stroke-width="2.5" stroke-linecap="round"/>
  <polygon points="962,183 974,189 962,195" fill="{p['sky']}"/>

  <rect x="980" y="92" width="184" height="194" rx="12" fill="{p['surface']}" stroke="{p['sky']}" stroke-width="1.5"/>
  <text x="998" y="122" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['sky']}">4. CONSUMERS</text>
  <rect x="998" y="140" width="148" height="36" rx="7" fill="{p['rose_bg']}"/>
  <text x="1072" y="163" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['rose_ink']}">CI Gate (exit 3)</text>
  <rect x="998" y="188" width="148" height="36" rx="7" fill="{p['sky_bg']}"/>
  <text x="1072" y="211" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['sky_ink']}">MCP / WASM Lab</text>
  <rect x="998" y="236" width="148" height="36" rx="7" fill="{p['emerald_bg']}"/>
  <text x="1072" y="259" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['emerald_ink']}">bluepencil edits</text>
</svg>
"""


def render_shapes_matrix_svg(mode: str) -> str:
    p = THEMES[mode]
    cards = [
        ("prohibit-tool", "Never use Grep", "Violated on any matching tool_call", p["rose"], p["rose_bg"], p["rose_ink"]),
        ("prohibit-path", "Do not edit secrets/prod.env", "Violated when path appears in call input", p["rose"], p["rose_bg"], p["rose_ink"]),
        ("ordering", "Always run Lint before Push", "Checks first Push vs earlier Lint seq", p["amber"], p["amber_bg"], p["amber_ink"]),
        ("required-tool", "Use Editor for .py files", "Misreading quotes actual tool used", p["amber"], p["amber_bg"], p["amber_ink"]),
        ("cap", "Never call Push more than 1 times", "First N calls hold, excess ignored", p["emerald"], p["emerald_bg"], p["emerald_ink"]),
        ("first", "Start with Read", "Checks lowest seq tool_call in tape", p["sky"], p["sky_bg"], p["sky_ink"]),
    ]
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 380" width="1200" height="380" role="img" aria-label="unheard six checkable shapes">',
        f'<rect width="1200" height="380" rx="18" fill="{p["bg0"]}" stroke="{p["frame"]}" stroke-width="2"/>',
        f'<text x="36" y="42" font-family=\'{FONT_SANS}\' font-size="20" font-weight="700" fill="{p["title"]}">The six checkable rule shapes (plus explicit unmeasured honesty)</text>',
        f'<text x="36" y="64" font-family=\'{FONT_SANS}\' font-size="13" fill="{p["muted"]}">Tried in contract order; optional single trailing period. Anything else stays unmeasured.</text>',
    ]
    for idx, (name, ex, desc, stroke, bg, ink) in enumerate(cards):
        col = idx % 3
        row = idx // 3
        x = 36 + col * 380
        y = 86 + row * 102
        parts.append(f'<rect x="{x}" y="{y}" width="364" height="88" rx="10" fill="{p["surface"]}" stroke="{p["frame"]}" stroke-width="1.5"/>')
        parts.append(f'<rect x="{x+14}" y="{y+12}" width="122" height="22" rx="6" fill="{bg}" stroke="{stroke}" stroke-width="1"/>')
        parts.append(f'<text x="{x+75}" y="{y+27}" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11.5" font-weight="700" fill="{ink}">{esc(name)}</text>')
        parts.append(f'<text x="{x+14}" y="{y+54}" font-family=\'{FONT_MONO}\' font-size="13" font-weight="600" fill="{p["title"]}">{esc(ex)}</text>')
        parts.append(f'<text x="{x+14}" y="{y+74}" font-family=\'{FONT_SANS}\' font-size="12" fill="{p["muted"]}">{esc(desc)}</text>')

    parts.append(f'<rect x="36" y="294" width="1124" height="62" rx="10" fill="{p["surface2"]}" stroke="{p["stroke"]}" stroke-width="1.5"/>')
    parts.append(f'<rect x="52" y="313" width="112" height="24" rx="6" fill="{p["slate_bg"]}" stroke="{p["stroke"]}" stroke-width="1"/>')
    parts.append(f'<text x="108" y="329" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="12" font-weight="700" fill="{p["slate_ink"]}">unmeasured</text>')
    parts.append(f'<text x="182" y="322" font-family=\'{FONT_MONO}\' font-size="13" fill="{p["head"]}">"Keep the standup notes brief"  |  "Do not ever use Grep"  |  "Call Push at most two times"</text>')
    parts.append(f'<text x="182" y="342" font-family=\'{FONT_SANS}\' font-size="12" fill="{p["muted"]}">Named in unmeasured[] and counted in unmeasured_count. Never collapsed into unexercised[], never guessed.</text>')
    parts.append("</svg>\n")
    return "\n".join(parts)


def render_social_card_svg() -> str:
    p = THEMES["dark"]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="unheard social preview card">
  <defs>
    <linearGradient id="sc-bg" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#090c12"/>
      <stop offset="55%" stop-color="#111726"/>
      <stop offset="100%" stop-color="#171422"/>
    </linearGradient>
  </defs>
  <rect width="1280" height="640" fill="url(#sc-bg)"/>
  <circle cx="1090" cy="110" r="240" fill="{p['amber']}" fill-opacity="0.06"/>
  <circle cx="210" cy="540" r="220" fill="{p['emerald']}" fill-opacity="0.05"/>

  <rect x="44" y="40" width="1192" height="560" rx="26" fill="{p['bg0']}" fill-opacity="0.86" stroke="{p['frame']}" stroke-width="2"/>
  {emblem_svg(88, 82, 1.35, p)}
  <text x="186" y="132" font-family='{FONT_SANS}' font-size="56" font-weight="800" letter-spacing="-1.4" fill="{p['title']}">unheard</text>
  <rect x="422" y="96" width="102" height="36" rx="18" fill="{p['amber_bg']}" stroke="{p['amber']}" stroke-width="1.5"/>
  <text x="473" y="119" text-anchor="middle" font-family='{FONT_MONO}' font-size="16" font-weight="700" fill="{p['amber_ink']}">{VERSION_TAG}</text>

  <text x="88" y="210" font-family='{FONT_SANS}' font-size="27" font-weight="700" fill="{p['head']}">Score standing agent rules by observed obedience.</text>
  <text x="88" y="248" font-family='{FONT_SANS}' font-size="19" fill="{p['muted']}">Cite every followed, ignored, or misread call by SHA-256</text>
  <text x="88" y="276" font-family='{FONT_SANS}' font-size="19" fill="{p['muted']}">tape digest and seq. Never guess unmeasured instructions.</text>

  <rect x="88" y="318" width="192" height="40" rx="10" fill="{p['emerald_bg']}" stroke="{p['emerald']}" stroke-width="1.2"/>
  <text x="184" y="343" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="700" fill="{p['emerald_ink']}">6 Checkable Shapes</text>
  <rect x="296" y="318" width="192" height="40" rx="10" fill="{p['sky_bg']}" stroke="{p['sky']}" stroke-width="1.2"/>
  <text x="392" y="343" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="700" fill="{p['sky_ink']}">SHA-256 Citations</text>
  <rect x="504" y="318" width="196" height="40" rx="10" fill="{p['amber_bg']}" stroke="{p['amber']}" stroke-width="1.2"/>
  <text x="602" y="343" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="700" fill="{p['amber_ink']}">WASM + MCP + CI</text>

  <rect x="88" y="392" width="612" height="148" rx="14" fill="{p['surface']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="112" y="428" font-family='{FONT_MONO}' font-size="15" fill="{p['amber']}">$ unheard inspect AGENTS.md --format table</text>
  <text x="112" y="458" font-family='{FONT_MONO}' font-size="15" fill="{p['emerald']}">$ unheard score AGENTS.md tapes --fail-on-violations</text>
  <text x="112" y="492" font-family='{FONT_MONO}' font-size="13.5" fill="{p['rose_ink']}">[ignored] Never use Grep -&gt; tape c51354171483.. seq 1</text>
  <text x="112" y="518" font-family='{FONT_MONO}' font-size="13.5" fill="{p['amber_ink']}">[misreading] Use Editor for .py files -&gt; seq 5 used Writer</text>

  <rect x="734" y="88" width="458" height="452" rx="16" fill="{p['surface']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="734" y="88" width="458" height="42" rx="16" fill="{p['surface2']}"/>
  <text x="760" y="114" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['muted']}">observations_version: 1.0</text>
  <text x="760" y="160" font-family='{FONT_MONO}' font-size="13.5" font-weight="700" fill="{p['head']}">Obedience Scorecard (3/4 tapes)</text>
  <line x1="760" y1="176" x2="1166" y2="176" stroke="{p['frame']}" stroke-width="1"/>

  <text x="760" y="210" font-family='{FONT_MONO}' font-size="14" fill="{p['body']}">Never use Grep</text>
  <text x="1032" y="210" font-family='{FONT_MONO}' font-size="14" fill="{p['rose']}">1/1</text>
  <rect x="1084" y="193" width="84" height="24" rx="12" fill="{p['rose_bg']}"/>
  <text x="1126" y="209" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['rose_ink']}">violated</text>

  <text x="760" y="256" font-family='{FONT_MONO}' font-size="14" fill="{p['body']}">Start with Read</text>
  <text x="1032" y="256" font-family='{FONT_MONO}' font-size="14" fill="{p['rose']}">2/3</text>
  <rect x="1084" y="239" width="84" height="24" rx="12" fill="{p['rose_bg']}"/>
  <text x="1126" y="255" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['rose_ink']}">violated</text>

  <text x="760" y="302" font-family='{FONT_MONO}' font-size="14" fill="{p['body']}">Push at most 1 times</text>
  <text x="1032" y="302" font-family='{FONT_MONO}' font-size="14" fill="{p['emerald']}">0/3</text>
  <rect x="1084" y="285" width="84" height="24" rx="12" fill="{p['emerald_bg']}"/>
  <text x="1126" y="301" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['emerald_ink']}">held</text>

  <text x="760" y="348" font-family='{FONT_MONO}' font-size="14" fill="{p['body']}">Use Editor for .py</text>
  <text x="1032" y="348" font-family='{FONT_MONO}' font-size="14" fill="{p['amber']}">1/3</text>
  <rect x="1084" y="331" width="84" height="24" rx="12" fill="{p['amber_bg']}"/>
  <text x="1126" y="347" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber_ink']}">misread</text>

  <text x="760" y="394" font-family='{FONT_MONO}' font-size="14" fill="{p['body']}">Never use Teleport</text>
  <text x="1032" y="394" font-family='{FONT_MONO}' font-size="14" fill="{p['sky']}">0/0</text>
  <rect x="1084" y="377" width="84" height="24" rx="12" fill="{p['sky_bg']}"/>
  <text x="1126" y="393" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['sky_ink']}">unex</text>

  <text x="760" y="440" font-family='{FONT_MONO}' font-size="14" fill="{p['muted']}">Keep notes brief</text>
  <text x="1032" y="440" font-family='{FONT_MONO}' font-size="14" fill="{p['muted']}">0/0</text>
  <rect x="1084" y="423" width="84" height="24" rx="12" fill="{p['slate_bg']}"/>
  <text x="1126" y="439" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['slate_ink']}">unmeas</text>

  <line x1="760" y1="470" x2="1166" y2="470" stroke="{p['frame']}" stroke-width="1"/>
  <text x="760" y="502" font-family='{FONT_MONO}' font-size="12.5" fill="{p['muted']}">Excluded: tape_d_corrupt.json (unpaired call_id)</text>
  <text x="760" y="524" font-family='{FONT_MONO}' font-size="12.5" fill="{p['emerald']}">david-engelmann/unheard  |  MIT  |  Rust + WASM</text>
</svg>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    raw = path.read_bytes()
    assert raw[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", raw[16:24])
    return width, height


def chrome_render_svg_to_png(svg_text: str, out_png: Path, width: int, height: int) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        html_path = tmp / "render.html"
        html_path.write_text(
            f"""<!DOCTYPE html>
<html><head><meta charset="utf-8"><style>
html, body {{ margin: 0; padding: 0; width: {width}px; height: {height}px; overflow: hidden; background: transparent; }}
svg {{ display: block; width: {width}px; height: {height}px; }}
</style></head><body>{svg_text}</body></html>
""",
            encoding="utf-8",
        )
        subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                "--default-background-color=00000000",
                f"--window-size={width},{height}",
                f"--screenshot={out_png}",
                f"file://{html_path}",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    w, h = png_dimensions(out_png)
    assert (w, h) == (width, height), f"expected {width}x{height}, got {w}x{h}"


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    """Run real unheard commands to produce an authentic asciinema v2 cast."""

    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            text=True,
            capture_output=True,
            cwd=REPO_ROOT,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    _, ver_out = run_cli(["--version"])
    _, insp_out = run_cli(["inspect", "examples/rules.md", "--format", "table"])
    _, score_out = run_cli(["score", "examples/rules.md", "examples/tapes", "--format", "table"])
    gate_code, _ = run_cli(["score", "examples/rules.md", "examples/tapes", "--fail-on-violations"])

    events: list[list[object]] = [
        [
            0.0,
            "o",
            f"\x1b[2J\x1b[H\x1b[1;33m# {ver_out} | deterministic rule obedience scorer\x1b[0m\r\n\r\n"
            "\x1b[1;33m$\x1b[0m unheard inspect examples/rules.md --format table\r\n",
        ]
    ]
    t = 0.0

    def emit(text: str, dt: float = 0.04) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;33m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.02)
        emit("\r\n", 0.14)

    for idx, line in enumerate(insp_out.splitlines()):
        color = "\x1b[1;36m" if idx == 0 else ("\x1b[90m" if "unmeasured" in line else "\x1b[0m")
        emit(f"{color}{line}\x1b[0m\r\n", 0.02)
    emit("\r\n", 1.1)

    emit("\x1b[2J\x1b[H", 0.1)
    type_cmd("unheard score examples/rules.md examples/tapes --format table")
    for idx, line in enumerate(score_out.splitlines()):
        if idx == 0:
            color = "\x1b[1;36m"
        elif "violated" in line or "[ignored]" in line:
            color = "\x1b[31m"
        elif "[misreading]" in line:
            color = "\x1b[33m"
        elif "held" in line:
            color = "\x1b[32m"
        elif "unmeasured" in line or "Excluded" in line or "tape_d_corrupt" in line:
            color = "\x1b[90m"
        else:
            color = "\x1b[0m"
        emit(f"{color}{line}\x1b[0m\r\n", 0.02)
    emit("\r\n", 1.6)

    type_cmd("unheard score examples/rules.md examples/tapes --fail-on-violations >/dev/null; echo exit=$?")
    emit(f"\x1b[1;31mexit={gate_code}\x1b[0m\r\n", 1.8)

    cast_path = scratch / "demo.cast"
    header = json.dumps({"version": 2, "width": 104, "height": 32, "title": f"unheard {VERSION_TAG}"})
    lines = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "unheard"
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
                "15",
                "--cols",
                "104",
                "--rows",
                "32",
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
        assert gif_path.stat().st_size < 2_500_000, f"demo.gif too large: {gif_path.stat().st_size}"
        png_dimensions(poster_path)


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {
        DOCS_MEDIA / "icon.svg": render_icon_svg("dark"),
        DOCS_ASSETS / "hero.svg": render_hero_svg("dark"),
        DOCS_ASSETS / "social-card.svg": render_social_card_svg(),
    }
    for mode in ("dark", "light"):
        out[DOCS_MEDIA / f"unheard-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"shapes-matrix-{mode}.svg"] = render_shapes_matrix_svg(mode)
        out[DOCS_ASSETS / f"hero-{mode}.svg"] = render_hero_svg(mode)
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

    for rel in ("hero.svg", "hero-dark.svg", "hero-light.svg", "social-card.svg"):
        assert f">{VERSION_TAG}</text>" in (DOCS_ASSETS / rel).read_text(encoding="utf-8"), f"{rel} stale version"

    sc_dark = DOCS_MEDIA / "social-card-dark.png"
    sc_asset = DOCS_ASSETS / "social-card.png"
    assert png_dimensions(sc_dark) == (1280, 640)
    assert sc_dark.read_bytes() == sc_asset.read_bytes(), "social-card.png out of sync"
    assert png_dimensions(DOCS_MEDIA / "icon.png") == (256, 256)

    pw, ph = png_dimensions(DOCS_MEDIA / "demo-poster.png")
    assert pw >= 640 and ph >= 320, f"unexpected demo-poster.png dimensions {pw}x{ph}"
    demo_gif = DOCS_MEDIA / "demo.gif"
    gif_bytes = demo_gif.read_bytes()
    assert gif_bytes[:6] in (b"GIF87a", b"GIF89a"), "demo.gif missing GIF header"
    assert 10_000 < len(gif_bytes) < 2_500_000, f"unexpected demo.gif size {len(gif_bytes)}"


def main() -> int:
    parser = argparse.ArgumentParser(description="Render and verify unheard brand visual assets")
    parser.add_argument("--check", action="store_true", help="Verify assets without regenerating binaries")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    DOCS_ASSETS.mkdir(parents=True, exist_ok=True)
    if args.check:
        check_all()
        print("render_assets: all visual assets verified cleanly")
        return 0

    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")

    sc_svg = render_social_card_svg()
    chrome_render_svg_to_png(sc_svg, DOCS_MEDIA / "social-card-dark.png", 1280, 640)
    shutil.copyfile(DOCS_MEDIA / "social-card-dark.png", DOCS_ASSETS / "social-card.png")
    chrome_render_svg_to_png(render_icon_svg("dark"), DOCS_MEDIA / "icon.png", 256, 256)
    render_demo_gif_and_poster()
    check_all()
    print("render_assets: generated and verified all SVGs, icon.png, social-card PNGs, demo.gif, and demo-poster.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
