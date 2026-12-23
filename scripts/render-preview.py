#!/usr/bin/env python3
"""Create a terminal-style SVG preview from a real one-shot app status."""
import html
import argparse
from pathlib import Path

parser = argparse.ArgumentParser(description="Render a terminal-style status preview")
parser.add_argument("platform")
parser.add_argument("status", choices=("YES", "NO"))
parser.add_argument("output", type=Path)
args = parser.parse_args()
platform, status, output = args.platform, args.status, args.output
word_color = "#ff6262" if status == "YES" else "#62d995"
label = html.escape(platform)
svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="900" height="520" viewBox="0 0 900 520">
<rect width="900" height="520" rx="24" fill="#111318"/>
<rect x="0" y="0" width="900" height="58" rx="24" fill="#252a33"/>
<circle cx="32" cy="29" r="8" fill="#ff6b6b"/><circle cx="60" cy="29" r="8" fill="#ffd166"/><circle cx="88" cy="29" r="8" fill="#62d995"/>
<text x="450" y="36" fill="#e8edf4" font-family="sans-serif" font-size="18" text-anchor="middle">Is My PC Hot? — {label} CI preview</text>
<text x="450" y="300" fill="{word_color}" font-family="monospace" font-size="150" font-weight="bold" text-anchor="middle">{status}</text>
<text x="450" y="390" fill="#aab4c3" font-family="sans-serif" font-size="19" text-anchor="middle">One-shot status captured by the native CI runner</text>
<text x="450" y="430" fill="#788494" font-family="sans-serif" font-size="15" text-anchor="middle">Not a simulated sensor reading; missing sensors conservatively produce YES.</text>
</svg>'''
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(svg, encoding="utf-8")
