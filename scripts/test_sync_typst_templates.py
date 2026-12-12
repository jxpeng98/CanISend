"""Run with python3 -m unittest discover -s scripts -p test_sync_typst_templates.py."""

import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import sync_typst_templates as sync


def copy_fixture(root):
    for relative in ["crates/canisend-resources", "release"]:
        shutil.copytree(sync.ROOT / relative, root / relative)
    shutil.copyfile(sync.ROOT / "AGENTS.md", root / "AGENTS.md")
    guide = root / "docs/guides/typst-templates.md"
    guide.parent.mkdir(parents=True)
    shutil.copyfile(sync.ROOT / "docs/guides/typst-templates.md", guide)


def commit_fixture(directory):
    git = ["git", "-C", str(directory), "-c", "core.autocrlf=false",
           "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
           "-c", "core.hooksPath=.no-hooks"]
    subprocess.run([*git, "init", "--quiet"], check=True)
    subprocess.run([*git, "add", "typst.toml", f"{directory.name}.typ"], check=True)
    subprocess.run([*git, "commit", "--quiet", "--no-gpg-sign", "-m", "Synthetic package"], check=True)


class TemplateSyncTest(unittest.TestCase):
    def test_upgrade_preserves_history_is_idempotent_and_rejects_invalid_input(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            copy_fixture(root)
            pins = json.loads((root / "release/modernpro-sources.json").read_bytes())
            resources = root / "crates/canisend-resources/resources"
            inputs = []
            for name, pin in pins.items():
                directory = root / name
                directory.mkdir()
                major, minor, patch_version = map(int, pin["version"].split("."))
                version = f"{major}.{minor}.{patch_version + 1}"
                (directory / "typst.toml").write_text(
                    f'[package]\nname = "{name}"\nversion = "{version}"\n'
                    f'entrypoint = "{name}.typ"\nlicense = "MIT"\ncompiler = "0.16.0"\n')
                body = (resources / f"templates/{name}.typ").read_bytes()[:pin["source_bytes"]]
                (directory / f"{name}.typ").write_bytes(body + b"// synthetic upgrade\n")
                commit_fixture(directory)
                inputs.append(directory)
            inputs.sort(key=lambda path: path.name != "modernpro-cv")
            history_path = root / "crates/canisend-resources/history/academic-job.json"
            history = json.loads(history_path.read_bytes())
            pack_path = resources / "workflow-packs/org.canisend.academic-job/manifest.json"
            old_manifest = pack_path.read_text()
            package_path = root / "release/alpha-package-contract.json"
            package = json.loads(package_path.read_bytes())
            package["contracts"]["resource_manifest"]["entry_count"] = 0
            package_path.write_bytes(sync.encoded(package))
            declarations_before = json.loads((resources / "manifest.json").read_bytes())
            snapshot_guides = {item["id"]: (resources / item["path"]).read_bytes()
                               for item in declarations_before if item["id"] in sync.HOST_GUIDES}
            with patch.object(sync, "ROOT", root), patch.object(sync, "RESOURCES", resources):
                for source in [inputs[0] / "modernpro-cv.typ", inputs[1] / "typst.toml"]:
                    original = source.read_bytes()
                    source.write_bytes(original + b"\n")
                    with self.assertRaisesRegex(ValueError, "upstream file differs"):
                        sync.synchronize(*inputs)
                    self.assertEqual(pack_path.read_text(), old_manifest)
                    self.assertEqual(json.loads(history_path.read_bytes()), history)
                    self.assertEqual(json.loads((root / "release/modernpro-sources.json").read_bytes()), pins)
                    source.write_bytes(original)
                with self.assertRaises(ValueError):
                    sync.synchronize(*inputs, check=True)
                self.assertEqual(pack_path.read_text(), old_manifest)
                sync.synchronize(*inputs)
                self.assertEqual(json.loads(package_path.read_bytes())["contracts"]["resource_manifest"]["entry_count"],
                                 len(json.loads((resources / "manifest.json").read_bytes())))
                upgraded = json.loads(history_path.read_bytes())
                self.assertEqual(upgraded[:-1], history)
                self.assertEqual(upgraded[-1]["manifest"], old_manifest)
                declarations = json.loads((resources / "manifest.json").read_bytes())
                for item in declarations:
                    if item["id"] in sync.GUIDANCE_RESOURCES:
                        guide = (resources / item["path"]).read_text()
                        if item["id"] in sync.HOST_GUIDES:
                            old = next(entry for entry in declarations_before if entry["id"] == item["id"])
                            self.assertEqual(item, old)
                            self.assertEqual((resources / item["path"]).read_bytes(),
                                             snapshot_guides[item["id"]])
                            self.assertNotIn("@preview/", guide)
                            continue
                        for directory in inputs:
                            version = sync.tomllib.loads((directory / "typst.toml").read_text())["package"]["version"]
                            self.assertIn(f"@preview/{directory.name}:{version}", guide)
                            self.assertIn(f"@local/{directory.name}:{version}", guide)
                            self.assertIn(sync.sha((directory / f"{directory.name}.typ").read_bytes()), guide)
                            self.assertIn("Typst 0.16.0 or later", guide)
                            self.assertNotIn(f"@preview/{directory.name}:{pins[directory.name]['version']}", guide)
                for path in [root / "AGENTS.md", root / "docs/guides/typst-templates.md"]:
                    for directory in inputs:
                        version = sync.tomllib.loads((directory / "typst.toml").read_text())["package"]["version"]
                        self.assertIn(f"@preview/{directory.name}:{version}", path.read_text())
                    self.assertIn("Typst 0.16.0 or later", path.read_text())
                    self.assertIn("SHA-256", path.read_text())
                snapshot = {path: path.read_bytes() for path in root.rglob("*") if path.is_file()}
                sync.synchronize(*inputs, check=True)
                sync.synchronize(*inputs)
                self.assertTrue(all(path.read_bytes() == body for path, body in snapshot.items()))
                (inputs[1] / "typst.toml").write_text('[package]\nname = "wrong"\nversion = "0.0.0"\n')
                commit_fixture(inputs[1])
                with self.assertRaisesRegex(ValueError, "unexpected package identity"):
                    sync.synchronize(*inputs)
                self.assertEqual(pack_path.read_bytes(), snapshot[pack_path])
                self.assertEqual(history_path.read_bytes(), snapshot[history_path])
                damaged = resources / "templates/modernpro-cv.typ"
                damaged.write_bytes(damaged.read_bytes() + b"// unrecorded edit\n")
                with self.assertRaisesRegex(ValueError, "current Pack resource was modified"):
                    sync.synchronize(*inputs)
                self.assertEqual(history_path.read_bytes(), snapshot[history_path])

    @unittest.skipUnless(shutil.which("typst") and shutil.which("pdftotext"),
                         "standalone PDF regression requires typst and pdftotext")
    def test_standalone_cv_guidance_preserves_long_nested_lists(self):
        pin = json.loads((sync.ROOT / "release/modernpro-sources.json").read_bytes())["modernpro-cv"]
        guide = (sync.RESOURCES / "skills/canisend-materials/references/typst.md").read_text()
        profile, cv, *_ = re.findall(r"```typst\n(.*?)\n```", guide, re.S)
        markers = [f"MARK{i:02}" for i in range(1, 21)]
        items = "\n".join(f"      - #lorem(40) {marker}" for marker in markers)
        draft, count = re.subn(r"(^      - .*\n)+", items + "\n", cv, flags=re.M)
        self.assertEqual(count, 1)
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            # Test the documented offline fallback with the upstream prefix, excluding the adapter.
            package = root / "packages/local/modernpro-cv" / pin["version"]
            package.mkdir(parents=True)
            source = (sync.RESOURCES / "templates/modernpro-cv.typ").read_bytes()[:pin["source_bytes"]]
            self.assertEqual(sync.sha(source), pin["source_sha256"])
            (package / pin["source_entrypoint"]).write_bytes(source)
            (package / "typst.toml").write_text(
                f'[package]\nname = "modernpro-cv"\nversion = "{pin["version"]}"\n'
                f'entrypoint = "{pin["source_entrypoint"]}"\ncompiler = "{pin["compiler"]}"\n')
            (root / "cv.typ").write_text(profile + "\n" + draft.replace("@preview/", "@local/"))
            subprocess.run(["typst", "compile", "--ignore-system-fonts", "--package-path", "packages",
                            "--package-cache-path", "cache", "cv.typ", "cv.pdf"], cwd=root, check=True)
            text = subprocess.check_output(["pdftotext", "-layout", "cv.pdf", "-"], cwd=root, text=True)
            self.assertEqual(re.findall(r"MARK\d+", text), markers)
            self.assertIn("\f", text.strip())

    def test_guidance_refresh_repairs_drift_without_changing_templates_or_pack_history(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            copy_fixture(root)
            resources = root / "crates/canisend-resources/resources"
            declarations_path = resources / "manifest.json"
            declarations = json.loads(declarations_path.read_bytes())
            before = {path: path.read_bytes() for path in root.rglob("*") if path.is_file()}
            guide = resources / "agent/codex/AGENTS.md"
            guide.write_text(guide.read_text().replace(".agents/skills/canisend-materials/SKILL.md",
                                                      "stale/skills/canisend-materials/SKILL.md"))
            with patch.object(sync, "ROOT", root), patch.object(sync, "RESOURCES", resources):
                with self.assertRaisesRegex(ValueError, "template synchronization required"):
                    sync.refresh_guidance(check=True)
                self.assertIn("stale/skills/canisend-materials/SKILL.md", guide.read_text())
                sync.refresh_guidance()
                self.assertEqual(guide.read_bytes(), before[guide])
                updated = json.loads(declarations_path.read_bytes())
                for old, new in zip(declarations, updated, strict=True):
                    if old["id"] == "agent.codex.guide":
                        major, minor, patch_version = map(int, old["version"].split("."))
                        self.assertEqual(new["version"], f"{major}.{minor}.{patch_version + 1}")
                    else:
                        self.assertEqual(old, new)
                for path, body in before.items():
                    if path not in [declarations_path, root / "release/alpha-package-contract.json"]:
                        self.assertEqual(path.read_bytes(), body)
                snapshot = {path: path.read_bytes() for path in root.rglob("*") if path.is_file()}
                sync.refresh_guidance(check=True)
                sync.refresh_guidance()
                self.assertTrue(all(path.read_bytes() == body for path, body in snapshot.items()))

    def test_guidance_rejects_bad_pins_or_missing_markers_before_any_write(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            copy_fixture(root)
            resources = root / "crates/canisend-resources/resources"
            pins_path = root / "release/modernpro-sources.json"
            original = pins_path.read_bytes()
            pins = json.loads(original)
            pins["modernpro-cv"]["version"] = "0.0.0"
            pins_path.write_bytes(sync.encoded(pins))
            with patch.object(sync, "ROOT", root), patch.object(sync, "RESOURCES", resources):
                before = {path: path.read_bytes() for path in root.rglob("*") if path.is_file()}
                with self.assertRaisesRegex(ValueError, "pin differs"):
                    sync.refresh_guidance()
                self.assertTrue(all(path.read_bytes() == body for path, body in before.items()))
                pins_path.write_bytes(original)
                guide = root / "AGENTS.md"
                guide.write_text(guide.read_text().replace(sync.GUIDANCE_END, ""))
                before = {path: path.read_bytes() for path in root.rglob("*") if path.is_file()}
                with self.assertRaisesRegex(ValueError, "guidance markers"):
                    sync.refresh_guidance()
                self.assertTrue(all(path.read_bytes() == body for path, body in before.items()))
