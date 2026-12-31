#!/usr/bin/env python3
"""Compile canonical docs/ Markdown + TOML references into typed AST JSON bundles.

Outputs:
  - public/data/docs.json          (schema_version = 1 typed DocBlock/DocSpan AST)
  - public/data/docs-manifest.json (SHA-256 fail-closed integrity manifest)

Usage:
  python3 scripts/build_docs.py          # Build and write outputs
  python3 scripts/build_docs.py --check  # Validate source & verify outputs match
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path
from typing import Any

SCHEMA_VERSION = 1
MAX_DOCS_JSON_BYTES = 4 * 1024 * 1024
MAX_DOCS_MANIFEST_BYTES = 16_384

ALLOWED_APP_ROUTES = frozenset(
    {
        "discover",
        "browse",
        "packs",
        "library",
        "startup",
        "cleaner",
        "debloater",
        "recovery",
        "updates",
        "queue",
        "logs",
        "settings",
        "support",
        "about",
        "docs",
    }
)

ALLOWED_CALLOUTS = frozenset({"note", "tip", "important", "warning", "caution"})
ALLOWED_WIDGETS = frozenset({"badge-generator"})

SLUG_RE = re.compile(r"^[a-z0-9][a-z0-9-]*$")
FRONTMATTER_RE = re.compile(r"\A\+\+\+\r?\n(.*?)\r?\n\+\+\+\r?\n?(.*)\Z", re.DOTALL)
HEADING_RE = re.compile(r"^(#{1,6})\s+(.+?)\s*$")
FENCE_OPEN_RE = re.compile(r"^```([a-zA-Z0-9_+-]*)(?:\s+title=\"([^\"]+)\")?\s*$")
CALLOUT_OPEN_RE = re.compile(r"^>\s*\[!([A-Z]+)\]\s*(.*)$")
UNORDERED_ITEM_RE = re.compile(r"^[-*]\s+(.*)$")
ORDERED_ITEM_RE = re.compile(r"^\d+\.\s+(.*)$")
DIRECTIVE_RE = re.compile(r"^\{\{([a-z-]+):(.+)\}\}$")
SEPARATOR_CELL_RE = re.compile(r"^:?-{2,}:?$")

# Reject raw HTML tags outside code blocks and inline code spans.
RAW_HTML_TAG_RE = re.compile(r"</?[a-zA-Z][a-zA-Z0-9:-]*(?:\s[^>]*)?/?>|<!--")

# Inline markdown token matcher (code spans take precedence over everything else).
INLINE_TOKEN_RE = re.compile(
    r"(`[^`]+`)"
    r"|(\[[^\]]+\]\([^)]+\))"
    r"|(\*\*[^*]+\*\*)"
    r"|(\*[^*\n]+\*)"
)


class DocsError(ValueError):
    """Validation or compilation error for canonical docs."""


def slugify_heading(text: str) -> str:
    plain = re.sub(r"`([^`]+)`", r"\1", text)
    plain = re.sub(r"\*\*([^*]+)\*\*", r"\1", plain)
    plain = re.sub(r"\*([^*]+)\*", r"\1", plain)
    plain = plain.lower()
    plain = re.sub(r"[^a-z0-9]+", "-", plain).strip("-")
    return plain or "section"


def strip_code_spans(text: str) -> str:
    return re.sub(r"`[^`]+`", "", text)


def assert_no_raw_html(text: str, context: str) -> None:
    stripped = strip_code_spans(text)
    if m := RAW_HTML_TAG_RE.search(stripped):
        raise DocsError(f"{context}: raw HTML is forbidden ({m.group(0)!r})")


def validate_href(href: str, context: str, valid_slugs: set[str] | None = None) -> str:
    href = href.strip()
    if not href:
        raise DocsError(f"{context}: empty link target")
    if href.startswith("https://"):
        if any(ch.isspace() for ch in href):
            raise DocsError(f"{context}: invalid whitespace in URL {href!r}")
        return href
    if href.startswith("doc:"):
        target_slug = href[4:].strip()
        if not SLUG_RE.match(target_slug):
            raise DocsError(f"{context}: invalid doc: slug {target_slug!r}")
        if valid_slugs is not None and target_slug not in valid_slugs:
            raise DocsError(f"{context}: unresolved internal link doc:{target_slug}")
        return href
    if href.startswith("app:"):
        route = href[4:].strip()
        base_route = route.split("/", 1)[0]
        if base_route not in ALLOWED_APP_ROUTES:
            raise DocsError(
                f"{context}: app route {route!r} is not allowlisted"
            )
        return href
    raise DocsError(
        f"{context}: disallowed link scheme in {href!r} "
        "(use https://, doc:<slug>, or app:<route>)"
    )


def parse_inline_spans(text: str, context: str) -> list[dict[str, str]]:
    assert_no_raw_html(text, context)
    spans: list[dict[str, str]] = []
    pos = 0
    for m in INLINE_TOKEN_RE.finditer(text):
        if m.start() > pos:
            chunk = text[pos : m.start()]
            if chunk:
                spans.append({"kind": "text", "text": chunk})
        token = m.group(0)
        if m.group(1):
            spans.append({"kind": "code", "text": token[1:-1]})
        elif m.group(2):
            inner = token[1:-1]
            label, href = inner.split("](", 1)
            validate_href(href, context)
            spans.append({"kind": "link", "text": label, "href": href.strip()})
        elif m.group(3):
            spans.append({"kind": "bold", "text": token[2:-2]})
        elif m.group(4):
            spans.append({"kind": "italic", "text": token[1:-1]})
        pos = m.end()
    if pos < len(text):
        tail = text[pos:]
        if tail:
            spans.append({"kind": "text", "text": tail})
    return spans or [{"kind": "text", "text": ""}]


def split_table_row(line: str) -> list[str]:
    stripped = line.strip()
    if stripped.startswith("|"):
        stripped = stripped[1:]
    if stripped.endswith("|"):
        stripped = stripped[:-1]
    cells: list[str] = []
    cur: list[str] = []
    in_code = False
    i = 0
    while i < len(stripped):
        ch = stripped[i]
        if ch == "\\" and i + 1 < len(stripped) and stripped[i + 1] == "|":
            cur.append("|")
            i += 2
            continue
        if ch == "`":
            in_code = not in_code
            cur.append(ch)
        elif ch == "|" and not in_code:
            cells.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
        i += 1
    cells.append("".join(cur).strip())
    return cells


def is_table_separator(line: str) -> bool:
    if "|" not in line:
        return False
    cells = split_table_row(line)
    return bool(cells) and all(SEPARATOR_CELL_RE.match(c) for c in cells)


def load_toml(path: Path) -> dict[str, Any]:
    if not path.is_file():
        raise DocsError(f"Missing required TOML file: {path}")
    with path.open("rb") as f:
        return tomllib.load(f)


def expand_cli_commands_reference(ref_dir: Path) -> list[dict[str, Any]]:
    data = load_toml(ref_dir / "cli_commands.toml")
    commands = data.get("commands")
    if not isinstance(commands, list) or not commands:
        raise DocsError("cli_commands.toml must contain a non-empty [[commands]] list")
    blocks: list[dict[str, Any]] = []
    seen_cmds: set[str] = set()
    for idx, entry in enumerate(commands):
        cmd = str(entry.get("command", "")).strip()
        summary = str(entry.get("summary", "")).strip()
        applies_to = str(entry.get("applies_to", "headless")).strip()
        if not cmd or not summary:
            raise DocsError(f"cli_commands.toml[{idx}]: command and summary are required")
        if cmd in seen_cmds:
            raise DocsError(f"cli_commands.toml: duplicate command {cmd!r}")
        seen_cmds.add(cmd)
        flags: list[dict[str, str]] = []
        for f_entry in entry.get("flags", []):
            flag_name = str(f_entry.get("flag", "")).strip()
            flag_desc = str(f_entry.get("desc", "")).strip()
            if not flag_name or not flag_desc:
                raise DocsError(f"cli_commands.toml ({cmd}): flag and desc are required")
            flags.append({"flag": flag_name, "desc": flag_desc})
        example = entry.get("example")
        blocks.append(
            {
                "type": "command-ref",
                "command": cmd,
                "summary": summary,
                "flags": flags,
                "example": str(example).strip() if example else None,
                "applies_to": applies_to,
            }
        )
    return blocks


def expand_settings_reference(ref_dir: Path) -> list[dict[str, Any]]:
    data = load_toml(ref_dir / "settings.toml")
    settings = data.get("settings")
    if not isinstance(settings, list) or not settings:
        raise DocsError("settings.toml must contain a non-empty [[settings]] list")
    rows: list[list[list[dict[str, str]]]] = []
    seen_keys: set[str] = set()
    for idx, entry in enumerate(settings):
        key = str(entry.get("key", "")).strip()
        group = str(entry.get("group", "")).strip()
        default = str(entry.get("default", "")).strip()
        values = str(entry.get("values", "")).strip()
        cli = bool(entry.get("cli", False))
        desc = str(entry.get("desc", "")).strip()
        if not key or not group or not desc:
            raise DocsError(f"settings.toml[{idx}]: key, group, and desc are required")
        if key in seen_keys:
            raise DocsError(f"settings.toml: duplicate setting key {key!r}")
        seen_keys.add(key)
        rows.append(
            [
                [{"kind": "code", "text": key}],
                [{"kind": "text", "text": group}],
                [{"kind": "code", "text": default}],
                [{"kind": "text", "text": values}],
                [{"kind": "text", "text": "Yes" if cli else "GUI only"}],
                [{"kind": "text", "text": desc}],
            ]
        )
    return [
        {
            "type": "table",
            "headers": ["Key", "Group", "Default", "Allowed Values", "CLI", "Description"],
            "rows": rows,
        }
    ]


def expand_providers_reference(ref_dir: Path) -> list[dict[str, Any]]:
    data = load_toml(ref_dir / "providers.toml")
    providers = data.get("providers")
    if not isinstance(providers, list) or not providers:
        raise DocsError("providers.toml must contain a non-empty [[providers]] list")
    rows: list[list[list[dict[str, str]]]] = []
    seen_slugs: set[str] = set()
    for idx, entry in enumerate(providers):
        slug = str(entry.get("slug", "")).strip()
        name = str(entry.get("name", "")).strip()
        group = str(entry.get("group", "")).strip()
        default_enabled = str(entry.get("default_enabled", "")).strip()
        elevation = str(entry.get("elevation", "")).strip()
        id_format = str(entry.get("id_format", "")).strip()
        notes = str(entry.get("notes", "")).strip()
        if not slug or not name or not group:
            raise DocsError(f"providers.toml[{idx}]: slug, name, and group are required")
        if slug in seen_slugs:
            raise DocsError(f"providers.toml: duplicate provider slug {slug!r}")
        seen_slugs.add(slug)
        rows.append(
            [
                [{"kind": "bold", "text": name}],
                [{"kind": "code", "text": slug}],
                [{"kind": "text", "text": group}],
                [{"kind": "text", "text": default_enabled}],
                [{"kind": "text", "text": elevation}],
                [{"kind": "code", "text": id_format}],
                [{"kind": "text", "text": notes}],
            ]
        )
    return [
        {
            "type": "table",
            "headers": [
                "Provider",
                "Slug",
                "Group",
                "Default",
                "Elevation",
                "ID Format",
                "Notes",
            ],
            "rows": rows,
        }
    ]


def expand_directive(
    kind: str,
    arg: str,
    ref_dir: Path,
    site_base_url: str,
    context: str,
) -> list[dict[str, Any]]:
    arg = arg.strip()
    if kind == "reference":
        if arg == "cli_commands":
            return expand_cli_commands_reference(ref_dir)
        if arg == "settings":
            return expand_settings_reference(ref_dir)
        if arg == "providers":
            return expand_providers_reference(ref_dir)
        raise DocsError(f"{context}: unknown reference directive {arg!r}")
    if kind == "widget":
        if arg not in ALLOWED_WIDGETS:
            raise DocsError(f"{context}: unknown widget id {arg!r}")
        return [
            {
                "type": "widget",
                "id": arg,
                "fallback_text": "Open the interactive SVG Badge Generator on the Altair website.",
                "web_url": f"{site_base_url.rstrip('/')}/docs/badges",
            }
        ]
    if kind == "app-link":
        parts = [p.strip() for p in arg.split("|")]
        if len(parts) < 2 or len(parts) > 3:
            raise DocsError(
                f"{context}: app-link expects route|Label or route|Label|Description"
            )
        route, label = parts[0], parts[1]
        description = parts[2] if len(parts) == 3 and parts[2] else None
        validate_href(f"app:{route}", context)
        if not label:
            raise DocsError(f"{context}: app-link label cannot be empty")
        return [
            {
                "type": "app-link",
                "label": label,
                "route": route,
                "description": description,
            }
        ]
    raise DocsError(f"{context}: unknown directive {{{{{kind}:{arg}}}}}")


def parse_markdown_blocks(
    body: str,
    context: str,
    ref_dir: Path,
    site_base_url: str,
) -> list[dict[str, Any]]:
    lines = body.splitlines()
    blocks: list[dict[str, Any]] = []
    seen_heading_ids: set[str] = set()
    i = 0
    n = len(lines)

    while i < n:
        raw = lines[i]
        line = raw.strip()
        if not line:
            i += 1
            continue

        line_ctx = f"{context}:{i + 1}"

        # Fenced code block
        if m := FENCE_OPEN_RE.match(line):
            lang = m.group(1) or None
            title = m.group(2) or None
            code_lines: list[str] = []
            i += 1
            closed = False
            while i < n:
                if lines[i].strip() == "```":
                    closed = True
                    i += 1
                    break
                code_lines.append(lines[i])
                i += 1
            if not closed:
                raise DocsError(f"{line_ctx}: unclosed fenced code block")
            blocks.append(
                {
                    "type": "code-block",
                    "language": lang,
                    "title": title,
                    "code": "\n".join(code_lines),
                }
            )
            continue

        # Directive block
        if m := DIRECTIVE_RE.match(line):
            blocks.extend(
                expand_directive(m.group(1), m.group(2), ref_dir, site_base_url, line_ctx)
            )
            i += 1
            continue

        # Heading
        if m := HEADING_RE.match(line):
            level = len(m.group(1))
            text = m.group(2).strip()
            assert_no_raw_html(text, line_ctx)
            # Strip simple inline code backticks from heading text for clean anchors
            clean_text = re.sub(r"`([^`]+)`", r"\1", text)
            base_id = slugify_heading(text)
            heading_id = base_id
            suffix = 2
            while heading_id in seen_heading_ids:
                heading_id = f"{base_id}-{suffix}"
                suffix += 1
            seen_heading_ids.add(heading_id)
            blocks.append(
                {
                    "type": "heading",
                    "level": level,
                    "id": heading_id,
                    "text": clean_text,
                }
            )
            i += 1
            continue

        # Callout blockquote (> [!NOTE] ...)
        if m := CALLOUT_OPEN_RE.match(line):
            kind = m.group(1).lower()
            if kind not in ALLOWED_CALLOUTS:
                raise DocsError(f"{line_ctx}: unsupported callout kind {kind!r}")
            callout_lines: list[str] = []
            title = m.group(2).strip() or None
            if title:
                assert_no_raw_html(title, line_ctx)
            i += 1
            while i < n and lines[i].strip().startswith(">"):
                content = re.sub(r"^>\s?", "", lines[i].strip())
                callout_lines.append(content)
                i += 1
            callout_text = " ".join(c for c in callout_lines if c).strip()
            if not callout_text:
                raise DocsError(f"{line_ctx}: empty callout block")
            blocks.append(
                {
                    "type": "callout",
                    "kind": kind,
                    "title": title,
                    "spans": parse_inline_spans(callout_text, line_ctx),
                }
            )
            continue

        # Pipe table
        if "|" in line and i + 1 < n and is_table_separator(lines[i + 1].strip()):
            headers = split_table_row(line)
            for h in headers:
                assert_no_raw_html(h, line_ctx)
            clean_headers = [re.sub(r"`([^`]+)`", r"\1", h) for h in headers]
            i += 2
            rows: list[list[list[dict[str, str]]]] = []
            while i < n and lines[i].strip() and "|" in lines[i]:
                row_ctx = f"{context}:{i + 1}"
                raw_cells = split_table_row(lines[i])
                if len(raw_cells) != len(headers):
                    raise DocsError(
                        f"{row_ctx}: table row has {len(raw_cells)} cells, expected {len(headers)}"
                    )
                rows.append([parse_inline_spans(cell, row_ctx) for cell in raw_cells])
                i += 1
            blocks.append({"type": "table", "headers": clean_headers, "rows": rows})
            continue

        # Unordered list
        if m := UNORDERED_ITEM_RE.match(line):
            items: list[list[dict[str, str]]] = []
            while i < n:
                cur_line = lines[i].strip()
                item_m = UNORDERED_ITEM_RE.match(cur_line)
                if not item_m:
                    break
                items.append(parse_inline_spans(item_m.group(1).strip(), f"{context}:{i + 1}"))
                i += 1
            blocks.append({"type": "list", "ordered": False, "items": items})
            continue

        # Ordered list
        if m := ORDERED_ITEM_RE.match(line):
            items = []
            while i < n:
                cur_line = lines[i].strip()
                item_m = ORDERED_ITEM_RE.match(cur_line)
                if not item_m:
                    break
                items.append(parse_inline_spans(item_m.group(1).strip(), f"{context}:{i + 1}"))
                i += 1
            blocks.append({"type": "list", "ordered": True, "items": items})
            continue

        # Paragraph (accumulate until blank line or start of another block)
        para_lines: list[str] = [line]
        i += 1
        while i < n:
            nxt = lines[i].strip()
            if (
                not nxt
                or FENCE_OPEN_RE.match(nxt)
                or DIRECTIVE_RE.match(nxt)
                or HEADING_RE.match(nxt)
                or CALLOUT_OPEN_RE.match(nxt)
                or UNORDERED_ITEM_RE.match(nxt)
                or ORDERED_ITEM_RE.match(nxt)
                or ("|" in nxt and i + 1 < n and is_table_separator(lines[i + 1].strip()))
            ):
                break
            para_lines.append(nxt)
            i += 1
        para_text = " ".join(para_lines)
        blocks.append({"type": "paragraph", "spans": parse_inline_spans(para_text, line_ctx)})

    return blocks


def parse_doc_file(
    path: Path,
    ref_dir: Path,
    site_base_url: str,
    valid_categories: set[str],
    require_full_meta: bool = True,
) -> tuple[dict[str, Any], str]:
    raw = path.read_text(encoding="utf-8")
    m = FRONTMATTER_RE.match(raw)
    if not m:
        raise DocsError(f"{path}: missing +++ TOML frontmatter +++")
    meta = tomllib.loads(m.group(1))
    body = m.group(2)

    slug = str(meta.get("slug", path.stem)).strip()
    if not SLUG_RE.match(slug):
        raise DocsError(f"{path}: invalid slug {slug!r}")
    if path.stem != slug and require_full_meta:
        raise DocsError(f"{path}: filename stem {path.stem!r} must match slug {slug!r}")

    title = str(meta.get("title", "")).strip()
    summary = str(meta.get("summary", "")).strip()
    if not title or not summary:
        raise DocsError(f"{path}: title and summary are required")

    blocks = parse_markdown_blocks(body, str(path), ref_dir, site_base_url)
    if not blocks:
        raise DocsError(f"{path}: page body produced zero blocks")

    if require_full_meta:
        category = str(meta.get("category", "")).strip()
        if category not in valid_categories:
            raise DocsError(f"{path}: unknown category {category!r}")
        order = meta.get("order")
        if not isinstance(order, int) or order < 0:
            raise DocsError(f"{path}: order must be a non-negative integer")
        keywords = meta.get("keywords", [])
        if not isinstance(keywords, list) or not all(isinstance(k, str) for k in keywords):
            raise DocsError(f"{path}: keywords must be a list of strings")
        since = meta.get("since")
        page: dict[str, Any] = {
            "slug": slug,
            "category": category,
            "title": title,
            "summary": summary,
            "order": order,
            "keywords": [k.strip() for k in keywords if k.strip()],
            "since": str(since).strip() if since else None,
            "blocks": blocks,
            "i18n": {},
        }
        return page, slug

    return {"title": title, "summary": summary, "blocks": blocks}, slug


def validate_internal_doc_links(pages: list[dict[str, Any]]) -> None:
    valid_slugs = {p["slug"] for p in pages}

    def check_spans(spans: list[dict[str, str]], context: str) -> None:
        for span in spans:
            if span.get("kind") == "link":
                validate_href(span.get("href", ""), context, valid_slugs)

    for page in pages:
        ctx = f"page:{page['slug']}"
        for block in page["blocks"]:
            btype = block["type"]
            if btype in ("paragraph", "callout"):
                check_spans(block["spans"], ctx)
            elif btype == "list":
                for item in block["items"]:
                    check_spans(item, ctx)
            elif btype == "table":
                for row in block["rows"]:
                    for cell in row:
                        check_spans(cell, ctx)


def compile_docs(
    docs_dir: Path,
    existing_bundle: dict[str, Any] | None = None,
    existing_manifest: dict[str, Any] | None = None,
) -> tuple[dict[str, Any], dict[str, Any], bytes, bytes]:
    manifest_toml = load_toml(docs_dir / "manifest.toml")
    schema_version = manifest_toml.get("schema_version")
    if schema_version != SCHEMA_VERSION:
        raise DocsError(f"manifest.toml: expected schema_version={SCHEMA_VERSION}, got {schema_version!r}")

    default_locale = str(manifest_toml.get("default_locale", "")).strip()
    site_base_url = str(manifest_toml.get("site_base_url", "")).strip().rstrip("/")
    docs_json_url = str(manifest_toml.get("docs_json_url", "")).strip()
    if not default_locale:
        raise DocsError("manifest.toml: default_locale is required")
    if not site_base_url.startswith("https://"):
        raise DocsError("manifest.toml: site_base_url must use https://")
    if not docs_json_url.startswith("https://"):
        raise DocsError("manifest.toml: docs_json_url must use https://")

    raw_categories = manifest_toml.get("categories")
    if not isinstance(raw_categories, list) or not raw_categories:
        raise DocsError("manifest.toml: categories must be a non-empty list")

    categories: list[dict[str, Any]] = []
    valid_categories: set[str] = set()
    for idx, cat in enumerate(raw_categories):
        cid = str(cat.get("id", "")).strip()
        title = str(cat.get("title", "")).strip()
        order = cat.get("order")
        if not SLUG_RE.match(cid) or not title or not isinstance(order, int):
            raise DocsError(f"manifest.toml categories[{idx}]: invalid id/title/order")
        if cid in valid_categories:
            raise DocsError(f"manifest.toml: duplicate category id {cid!r}")
        valid_categories.add(cid)
        categories.append(
            {
                "id": cid,
                "title": title,
                "order": order,
                "i18n": dict(cat.get("i18n", {})),
            }
        )
    categories.sort(key=lambda c: (c["order"], c["id"]))
    cat_order = {c["id"]: c["order"] for c in categories}

    pages_dir = docs_dir / "pages"
    ref_dir = docs_dir / "reference"
    md_files = sorted(pages_dir.glob("*.md"))
    if not md_files:
        raise DocsError(f"No Markdown pages found under {pages_dir}")

    pages: list[dict[str, Any]] = []
    seen_slugs: set[str] = set()
    for md_path in md_files:
        page, slug = parse_doc_file(md_path, ref_dir, site_base_url, valid_categories)
        if slug in seen_slugs:
            raise DocsError(f"Duplicate page slug {slug!r}")
        seen_slugs.add(slug)
        pages.append(page)

    pages.sort(key=lambda p: (cat_order[p["category"]], p["order"], p["slug"]))
    validate_internal_doc_links(pages)

    # Optional localized page overrides (docs/i18n/<locale>/<slug>.md)
    locales = [default_locale]
    i18n_dir = docs_dir / "i18n"
    pages_by_slug = {p["slug"]: p for p in pages}
    if i18n_dir.is_dir():
        for loc_dir in sorted(d for d in i18n_dir.iterdir() if d.is_dir()):
            locale = loc_dir.name
            loc_files = sorted(loc_dir.glob("*.md"))
            if not loc_files:
                continue
            for loc_md in loc_files:
                translated, slug = parse_doc_file(
                    loc_md, ref_dir, site_base_url, valid_categories, require_full_meta=False
                )
                if slug not in pages_by_slug:
                    raise DocsError(f"{loc_md}: no base en-US page for slug {slug!r}")
                pages_by_slug[slug]["i18n"][locale] = translated
            if locale not in locales:
                locales.append(locale)

    # Deterministic content hash (independent of timestamps) for automatic versioning
    content_payload = {
        "schema_version": SCHEMA_VERSION,
        "default_locale": default_locale,
        "categories": categories,
        "pages": pages,
    }
    content_digest = hashlib.sha256(
        json.dumps(content_payload, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    ).hexdigest()
    version = f"rev-{content_digest[:12]}"

    # Preserve generated_at when content version is unchanged for reproducible --check runs
    if (
        existing_manifest
        and existing_manifest.get("version") == version
        and isinstance(existing_manifest.get("generated_at"), str)
        and existing_manifest["generated_at"]
    ):
        generated_at = existing_manifest["generated_at"]
    elif (
        existing_bundle
        and existing_bundle.get("version") == version
        and isinstance(existing_bundle.get("generated_at"), str)
        and existing_bundle["generated_at"]
    ):
        generated_at = existing_bundle["generated_at"]
    else:
        generated_at = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    bundle: dict[str, Any] = {
        "schema_version": SCHEMA_VERSION,
        "version": version,
        "generated_at": generated_at,
        "default_locale": default_locale,
        "categories": categories,
        "pages": pages,
    }
    bundle_bytes = (json.dumps(bundle, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    if len(bundle_bytes) > MAX_DOCS_JSON_BYTES:
        raise DocsError(
            f"Compiled docs.json ({len(bundle_bytes)} bytes) exceeds {MAX_DOCS_JSON_BYTES} byte cap"
        )

    sha256_hex = hashlib.sha256(bundle_bytes).hexdigest()
    manifest: dict[str, Any] = {
        "schema_version": SCHEMA_VERSION,
        "version": version,
        "generated_at": generated_at,
        "docs_url": docs_json_url,
        "sha256": sha256_hex,
        "size_bytes": len(bundle_bytes),
        "locales": locales,
    }
    manifest_bytes = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    if len(manifest_bytes) > MAX_DOCS_MANIFEST_BYTES:
        raise DocsError(
            f"Compiled docs-manifest.json ({len(manifest_bytes)} bytes) exceeds {MAX_DOCS_MANIFEST_BYTES} byte cap"
        )

    return bundle, manifest, bundle_bytes, manifest_bytes


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Compile Altair canonical documentation JSON.")
    parser.add_argument(
        "--check",
        action="store_true",
        help="Validate docs and verify committed public/data/docs*.json match exactly.",
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="Repository root directory.",
    )
    args = parser.parse_args(argv)

    root: Path = args.root.resolve()
    docs_dir = root / "docs"
    out_dir = root / "public" / "data"
    bundle_path = out_dir / "docs.json"
    manifest_path = out_dir / "docs-manifest.json"

    existing_bundle = json.loads(bundle_path.read_text(encoding="utf-8")) if bundle_path.is_file() else None
    existing_manifest = json.loads(manifest_path.read_text(encoding="utf-8")) if manifest_path.is_file() else None

    try:
        bundle, manifest, bundle_bytes, manifest_bytes = compile_docs(
            docs_dir,
            existing_bundle=existing_bundle,
            existing_manifest=existing_manifest,
        )
    except DocsError as exc:
        print(f"[build_docs] ERROR: {exc}", file=sys.stderr)
        return 1

    if args.check:
        if not bundle_path.is_file() or not manifest_path.is_file():
            print(
                "[build_docs] ERROR: public/data/docs.json or docs-manifest.json is missing; "
                "run `python3 scripts/build_docs.py`.",
                file=sys.stderr,
            )
            return 1
        actual_bundle = bundle_path.read_bytes()
        actual_manifest = manifest_path.read_bytes()
        if actual_bundle != bundle_bytes:
            print(
                "[build_docs] ERROR: public/data/docs.json is out of date; "
                "run `python3 scripts/build_docs.py`.",
                file=sys.stderr,
            )
            return 1
        if actual_manifest != manifest_bytes:
            print(
                "[build_docs] ERROR: public/data/docs-manifest.json is out of date; "
                "run `python3 scripts/build_docs.py`.",
                file=sys.stderr,
            )
            return 1
        actual_sha = hashlib.sha256(actual_bundle).hexdigest()
        if manifest["sha256"] != actual_sha:
            print("[build_docs] ERROR: SHA-256 mismatch in docs-manifest.json", file=sys.stderr)
            return 1
        print(
            f"[build_docs] OK: {len(bundle['pages'])} pages, {len(bundle['categories'])} categories, "
            f"{manifest['size_bytes']} bytes, sha256={manifest['sha256'][:12]}... ({manifest['version']})"
        )
        return 0

    out_dir.mkdir(parents=True, exist_ok=True)
    bundle_path.write_bytes(bundle_bytes)
    manifest_path.write_bytes(manifest_bytes)
    print(
        f"[build_docs] Built {bundle_path.relative_to(root)} ({manifest['size_bytes']} bytes, "
        f"{len(bundle['pages'])} pages, sha256={manifest['sha256'][:12]}..., {manifest['version']})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
