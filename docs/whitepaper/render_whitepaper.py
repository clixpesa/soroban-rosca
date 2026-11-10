#!/usr/bin/env python3
"""Render the authoritative Markdown whitepaper to standalone HTML and PDF.

Requires Python's markdown_it package and a local Chromium executable. No
network assets are loaded and no project or contract dependencies are changed.
Run from any directory: python3 docs/whitepaper/render_whitepaper.py
"""

from __future__ import annotations

import argparse
import base64
import html
import mimetypes
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from markdown_it import MarkdownIt


DIRECTORY = Path(__file__).resolve().parent
DOCS = DIRECTORY.parent
DEFAULT_SOURCE = DOCS / "ONCHAIN_ROSCA_VSLAS_WHITEPAPER.md"


def embed_images(fragment: str, source: Path) -> str:
    """Keep the HTML portable by embedding local figures rather than URLs."""
    def image(match: re.Match[str]) -> str:
        tag, location = match.group(0), html.unescape(match.group(1))
        if ":" in location or location.startswith("//"):
            raise ValueError(f"Figures must use local files: {location}")
        path = (source.parent / location).resolve()
        content_type = mimetypes.guess_type(path.name)[0] or "application/octet-stream"
        encoded = base64.b64encode(path.read_bytes()).decode("ascii")
        return tag.replace(match.group(1), f"data:{content_type};base64,{encoded}")

    fragment = re.sub(r'<img\b[^>]*\bsrc="([^"]+)"[^>]*>', image, fragment)

    def figure(match: re.Match[str]) -> str:
        tag = match.group(1)
        alt = re.search(r'\balt="([^"]*)"', tag)
        explicit = match.group(2)
        caption_text = explicit if explicit else alt.group(1) if alt else ""
        caption = f"<figcaption>{caption_text}</figcaption>" if caption_text else ""
        return f"<figure>{tag}{caption}</figure>"

    return re.sub(
        r"<p>(<img\b[^>]*>)</p>(?:\s*<p><em>((?:Figure|Fig\.)\s[\s\S]*?)</em></p>)?",
        figure,
        fragment,
    )


def browser_executable(explicit: str | None) -> str:
    if explicit:
        return str(Path(explicit).expanduser().resolve())
    for name in ("chromium", "chromium-browser", "google-chrome", "chrome"):
        found = shutil.which(name)
        if found:
            return found
    cache = Path.home() / ".cache" / "ms-playwright"
    candidates = sorted(cache.glob("chromium-*/chrome-linux*/chrome"), reverse=True)
    if candidates:
        return str(candidates[0])
    raise FileNotFoundError("Chromium was not found; pass --browser /path/to/chrome or use --html-only")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    parser.add_argument("--html", type=Path)
    parser.add_argument("--pdf", type=Path)
    parser.add_argument("--browser")
    parser.add_argument("--html-only", action="store_true")
    args = parser.parse_args()
    source = args.source.resolve()
    html_path = (args.html or source.with_suffix(".html")).resolve()
    pdf_path = (args.pdf or source.with_suffix(".pdf")).resolve()
    markdown = source.read_text(encoding="utf-8")
    parser_md = MarkdownIt("commonmark", {"html": False, "typographer": False}).enable("table")
    fragment = embed_images(parser_md.render(markdown), source)
    style = (DIRECTORY / "print.css").read_text(encoding="utf-8")
    pagination = (DIRECTORY / "paginate.js").read_text(encoding="utf-8")
    title_match = re.search(r"^#\s+(.+)$", markdown, re.MULTILINE)
    title = title_match.group(1) if title_match else "Onchain RoSCA/VSLAs"
    document = (
        '<!doctype html>\n<html lang="en"><head><meta charset="utf-8">\n'
        '<meta name="viewport" content="width=device-width,initial-scale=1">\n'
        f"<title>{html.escape(title)}</title>\n"
        '<meta name="description" content="Technical protocol whitepaper. '
        'Generated from the accompanying authoritative Markdown source.">\n'
        f"<style>\n{style}\n</style></head><body>\n"
        '<div class="reader-note">Generated from '
        f'<a href="{html.escape(source.name, quote=True)}">{html.escape(source.name)}</a>. '
        'The Markdown source is authoritative. Print at 100% scale on US Letter.</div>\n'
        f'<main id="source">\n{fragment}\n</main>\n'
        '<div id="pages" aria-label="Paginated whitepaper"></div>\n'
        f"<script>\n{pagination}\n</script>\n</body></html>\n"
    )
    html_path.write_text(document, encoding="utf-8")
    print(f"HTML: {html_path}")
    if args.html_only:
        return
    browser = browser_executable(args.browser)
    with tempfile.TemporaryDirectory(prefix="rosca-whitepaper-chromium-") as profile:
        command = [
            browser, "--headless", "--no-sandbox", "--disable-gpu",
            "--disable-background-networking", "--disable-component-update",
            "--disable-sync", "--disable-extensions", "--no-first-run",
            "--no-default-browser-check", f"--user-data-dir={profile}",
            "--no-pdf-header-footer", "--run-all-compositor-stages-before-draw",
            "--virtual-time-budget=4000", f"--print-to-pdf={pdf_path}",
            html_path.as_uri(),
        ]
        result = subprocess.run(command, text=True, capture_output=True, timeout=45)
    if result.returncode or not pdf_path.is_file():
        raise RuntimeError(f"Chromium PDF export failed ({result.returncode}):\n{result.stderr[-4000:]}")
    print(f"PDF:  {pdf_path}")


if __name__ == "__main__":
    main()
