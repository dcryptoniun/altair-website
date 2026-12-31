#!/usr/bin/env python3
"""Unit tests for scripts/build_docs.py."""

from __future__ import annotations

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import build_docs  # noqa: E402


class BuildDocsTests(unittest.TestCase):
    def _make_sample_docs(self, root: Path, extra_page: str | None = None) -> Path:
        docs_dir = root / "docs"
        (docs_dir / "pages").mkdir(parents=True)
        (docs_dir / "reference").mkdir(parents=True)

        (docs_dir / "manifest.toml").write_text(
            'schema_version = 1\n'
            'default_locale = "en-US"\n'
            'site_base_url = "https://altair.gerstudio.com"\n'
            'docs_json_url = "https://altair.gerstudio.com/data/docs.json"\n\n'
            '[[categories]]\n'
            'id = "getting-started"\n'
            'title = "Getting Started"\n'
            'order = 10\n',
            encoding="utf-8",
        )
        (docs_dir / "reference" / "cli_commands.toml").write_text(
            '[[commands]]\n'
            'command = "altair doctor"\n'
            'summary = "Check health."\n'
            'applies_to = "headless"\n'
            'example = "altair doctor --json"\n'
            'flags = [{ flag = "--json", desc = "Emit JSON." }]\n',
            encoding="utf-8",
        )
        (docs_dir / "reference" / "settings.toml").write_text(
            '[[settings]]\n'
            'key = "language"\n'
            'group = "General"\n'
            'default = "auto"\n'
            'values = "auto | en-US"\n'
            'cli = true\n'
            'desc = "Active UI locale."\n',
            encoding="utf-8",
        )
        (docs_dir / "reference" / "providers.toml").write_text(
            '[[providers]]\n'
            'slug = "scoop"\n'
            'name = "Scoop"\n'
            'group = "Desktop"\n'
            'default_enabled = "Yes"\n'
            'elevation = "Never"\n'
            'id_format = "bucket/pkg"\n'
            'notes = "Unprivileged."\n',
            encoding="utf-8",
        )
        (docs_dir / "pages" / "intro.md").write_text(
            '+++\n'
            'slug = "intro"\n'
            'category = "getting-started"\n'
            'title = "Intro"\n'
            'summary = "Sample intro page."\n'
            'order = 1\n'
            'keywords = ["intro", "sample"]\n'
            '+++\n\n'
            'Hello **world** and *friends* with `code` and [Altair](https://altair.gerstudio.com).\n\n'
            '## CLI\n\n'
            '> [!TIP]\n'
            '> Safe tip here.\n\n'
            '| A | B |\n'
            '| --- | --- |\n'
            '| `x` | `y` |\n\n'
            '{{reference:cli_commands}}\n'
            '{{reference:settings}}\n'
            '{{reference:providers}}\n'
            '{{app-link:settings|Open Settings|Go to settings}}\n'
            '{{widget:badge-generator}}\n',
            encoding="utf-8",
        )
        if extra_page is not None:
            (docs_dir / "pages" / "extra.md").write_text(extra_page, encoding="utf-8")
        return docs_dir

    def test_compile_valid_bundle_and_manifest_sha256(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            docs_dir = self._make_sample_docs(Path(tmp))
            bundle, manifest, bundle_bytes, manifest_bytes = build_docs.compile_docs(docs_dir)

            self.assertEqual(bundle["schema_version"], 1)
            self.assertEqual(manifest["schema_version"], 1)
            self.assertEqual(manifest["sha256"], hashlib.sha256(bundle_bytes).hexdigest())
            self.assertEqual(len(manifest["sha256"]), 64)
            self.assertEqual(manifest["size_bytes"], len(bundle_bytes))
            self.assertEqual(json.loads(manifest_bytes)["version"], bundle["version"])
            self.assertEqual(bundle["pages"][0]["slug"], "intro")

            block_types = [b["type"] for b in bundle["pages"][0]["blocks"]]
            self.assertIn("paragraph", block_types)
            self.assertIn("heading", block_types)
            self.assertIn("callout", block_types)
            self.assertIn("table", block_types)
            self.assertIn("command-ref", block_types)
            self.assertIn("app-link", block_types)
            self.assertIn("widget", block_types)

            # Preserves generated_at when content version is unchanged
            bundle2, manifest2, _, _ = build_docs.compile_docs(
                docs_dir, existing_bundle=bundle, existing_manifest=manifest
            )
            self.assertEqual(manifest2["generated_at"], manifest["generated_at"])
            self.assertEqual(manifest2["sha256"], manifest["sha256"])
            self.assertEqual(bundle2["version"], bundle["version"])

    def test_rejects_raw_html_outside_code(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            docs_dir = self._make_sample_docs(
                Path(tmp),
                extra_page=(
                    '+++\n'
                    'slug = "extra"\n'
                    'category = "getting-started"\n'
                    'title = "Extra"\n'
                    'summary = "Bad html."\n'
                    'order = 2\n'
                    '+++\n\n'
                    'Unsafe <script>alert(1)</script> tag.\n'
                ),
            )
            with self.assertRaises(build_docs.DocsError):
                build_docs.compile_docs(docs_dir)

    def test_allows_angle_brackets_inside_code_spans(self) -> None:
        spans = build_docs.parse_inline_spans("Use `<slug>` or `altair://app/<id>`.", "test")
        self.assertEqual(spans[1], {"kind": "code", "text": "<slug>"})
        self.assertEqual(spans[3], {"kind": "code", "text": "altair://app/<id>"})

    def test_rejects_disallowed_link_schemes(self) -> None:
        for bad in ("javascript:alert(1)", "http://example.com", "file:///etc/passwd"):
            with self.assertRaises(build_docs.DocsError):
                build_docs.parse_inline_spans(f"[x]({bad})", "test")

    def test_rejects_unresolved_doc_link(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            docs_dir = self._make_sample_docs(
                Path(tmp),
                extra_page=(
                    '+++\n'
                    'slug = "extra"\n'
                    'category = "getting-started"\n'
                    'title = "Extra"\n'
                    'summary = "Broken internal link."\n'
                    'order = 2\n'
                    '+++\n\n'
                    'See [missing](doc:does-not-exist).\n'
                ),
            )
            with self.assertRaises(build_docs.DocsError):
                build_docs.compile_docs(docs_dir)

    def test_rejects_unallowlisted_app_route(self) -> None:
        with self.assertRaises(build_docs.DocsError):
            build_docs.parse_inline_spans("[bad](app:exec-shell)", "test")

    def test_real_repo_docs_compile_cleanly(self) -> None:
        repo_root = Path(__file__).resolve().parent.parent
        bundle, manifest, _, _ = build_docs.compile_docs(repo_root / "docs")
        self.assertGreaterEqual(len(bundle["pages"]), 18)
        self.assertEqual(len(bundle["categories"]), 7)
        self.assertEqual(len(manifest["sha256"]), 64)


if __name__ == "__main__":
    unittest.main()
