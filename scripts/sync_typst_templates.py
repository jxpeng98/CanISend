#!/usr/bin/env python3
"""Sync ModernPro bundles and pinned Preview guidance; run the Rust source gate afterwards.

Python 3.11+. No network access. Historical Pack bindings remain embedded.
"""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tomllib


ROOT = Path(__file__).resolve().parents[1]
RESOURCES = ROOT / "crates/canisend-resources/resources"
MARKER = "// CanISend offline adapter."
GUIDANCE_START = "<!-- canisend:typst-preview:start -->"
GUIDANCE_END = "<!-- canisend:typst-preview:end -->"
HOST_GUIDES = {
    "agent.antigravity.guide": ("antigravity", ".agents/skills"),
    "agent.codex.guide": ("codex", ".agents/skills"),
    "agent.claude.guide": ("claude", ".claude/skills"),
    "agent.generic.guide": ("generic", "skills"),
}
GUIDANCE_RESOURCES = {
    *HOST_GUIDES,
    "skill.canisend-materials.typst",
}


def agent_guidance(host, skill_root):
    return f'''## Authoring and upgrades

For a standalone CV, letter or statement, use the installed [Materials Skill]({skill_root}/canisend-materials/SKILL.md).
It links to the current Typst imports and examples. Use the globally installed Skill if you chose global scope.
After a binary upgrade, refresh project Skills with `canisend --workspace PATH workspace upgrade`.
To install missing Skills use `workspace upgrade --host {host}`; for global Skills use
`host setup --host {host} --scope global`. Check `host status --host {host}` in the same scope and reconnect.
Keep user edits when setup reports a conflict. Exported Agent packs are snapshots; regenerate them after workflow changes.
'''


def compiler_requirement(pins):
    cv = pins["modernpro-cv"]["compiler"]
    letter = pins["modernpro-coverletter"]["compiler"]
    if cv == letter:
        return f"Both packages require Typst {cv} or later."
    return f"CVs require Typst {cv} or later. Letters and statements require Typst {letter} or later."


def preview_guidance(pins):
    cv = pins["modernpro-cv"]["version"]
    letter = pins["modernpro-coverletter"]["version"]
    return f'''## Typst Preview templates

For standalone documents, run `typst --version` first. {compiler_requirement(pins)}
If the CLI is missing or too old, deliver the editable source and report the required version.
Switching package namespaces cannot fix a compiler mismatch. For managed Deliverables,
CanISend supplies its own offline compiler.

Keep the full version in each import. Change it only during a reviewed upgrade.

| Material | Package import | Local fallback | Entry point |
| --- | --- | --- | --- |
| CV or industry résumé | `@preview/modernpro-cv:{cv}` | `@local/modernpro-cv:{cv}` | `cv` |
| Cover letter | `@preview/modernpro-coverletter:{letter}` | `@local/modernpro-coverletter:{letter}` | `coverletter` |
| Research or teaching statement | `@preview/modernpro-coverletter:{letter}` | `@local/modernpro-coverletter:{letter}` | `statement` |

Define the same reviewed `profile` values inline in each document. These fictional values are
syntax examples, not applicant facts; replace them with user-reviewed information:

```typst
#let profile = (
  name: [Fictional Candidate],
  contacts: ((text: [candidate\\@example.invalid], link: "mailto:candidate@example.invalid"),),
)
```

Use the relevant snippet after the profile definition. Prefer a single column for a CV.
ModernPro CV {cv} keeps each bullet inside an entry together. A long nested list can extend
past the page even when compilation succeeds. The helper below keeps the heading with the
first detail and lets the list flow across pages. For an existing long entry, add the helper
after the import and change `#entry(` to `#flowing-entry(`, keeping the same arguments.

```typst
#import "@preview/modernpro-cv:{cv}": cv, section, entry
#let flowing-entry(details: none, description: none, ..fields) = {{
  block(sticky: true, below: 0pt, entry(..fields))
  if details in (none, [], "") {{ description }} else {{ details }}
}}
#show: cv.with(profile: profile, theme: (font: "Libertinus Serif"), options: (last-updated: false))
#section("Experience")
#flowing-entry(
  title: [Research Assistant], right: [2023–2025], meta: [Example Lab],
  details: [
    - Prepared survey data for analysis
      - Cleaned survey records.
      - Documented the team's data dictionary.
  ],
)
```

For a cover letter, supply reviewed recipient values and write short paragraphs:

```typst
#import "@preview/modernpro-coverletter:{letter}": coverletter
#show: coverletter.with(
  profile: profile,
  recipient: (organization: [Example Organization], greeting: [Dear Hiring Team,]),
  theme: (font: "Libertinus Serif"),
)
Replace with reviewed letter text.
```

Use the same package for each statement; set its title and headings to the actual requirements:

```typst
#import "@preview/modernpro-coverletter:{letter}": statement
#show: statement.with(profile: profile, title: [Research Statement], theme: (font: "Libertinus Serif"))
= Research agenda
Replace with reviewed statement text.
```

Compile with `typst compile cv.typ cv.pdf` or the corresponding letter or statement paths.
Escape Typst syntax in user text, including `\\@` in content blocks. Omit optional icons
and photos unless requested. If the compiler reports a syntax or font problem, fix it
in the source or environment. Check the PDF visually and
compare its extracted text (`pdftotext -layout cv.pdf -`) with the draft. Verify the contacts,
page breaks, number of items and last item in each long list before delivery.

### Offline fallback for standalone files

Cached `@preview` packages work offline. Only if the exact package cannot be downloaded or
found in the cache, check for an already installed local package. CanISend does not install
these packages. Run `typst info` and open `local/<name>/<version>/` under its package path.

1. Check the package name, version, compiler requirement and entry point in `typst.toml`.
   Verify the entry file with `shasum -a 256 FILE` on macOS, `sha256sum FILE` on Linux or
   `Get-FileHash FILE -Algorithm SHA256` on Windows. Compare the digest with the table below.
2. If the package is absent or any check fails, stop and report the missing or mismatched
   item. Preserve the source. Never substitute a different version or copy a template file.
3. In a temporary copy of the draft, change only `@preview` to `@local` and compile again.
   Preserve the portable `@preview` import in the editable original and disclose the fallback.

| Entry file | SHA-256 |
| --- | --- |
| `modernpro-cv.typ` | `{pins["modernpro-cv"]["source_sha256"]}` |
| `modernpro-coverletter.typ` | `{pins["modernpro-coverletter"]["source_sha256"]}` |

### Managed Deliverables and upgrades

CanISend-managed Deliverables use the verified template in their exact bound Workflow Pack,
through structured content, review and guarded export. The embedded renderer works offline and
does not compile arbitrary Preview imports or user-authored Typst. A standalone PDF is not a
CanISend-reviewed export. Do not replace managed projections with these examples or treat template
placeholders as Evidence. Existing Applications retain their original Pack/template identity.

After upgrading the CLI, run `canisend --workspace PATH workspace upgrade` to refresh project
Skills, including this template guidance; global Skills use `host setup --host HOST --scope global`.
Reconnect the Host and reread the installed Materials Skill for current pins and APIs. Bundled
Host guides delegate authoring details to this Skill; a durable pointer in user-owned `AGENTS.md`
does not need new version numbers on each template upgrade. Exported Agent packs still contain
resource snapshots; use the selected Workspace/Host's managed Skills for ongoing work, and
regenerate a pack when its protocol or workflow instructions change. Never overwrite a user's
`AGENTS.md` or `CLAUDE.md`.

API references: [CV](https://typst.app/universe/package/modernpro-cv/),
[letters and statements](https://typst.app/universe/package/modernpro-coverletter/),
[package versions and caching](https://github.com/typst/packages/blob/main/README.md).
'''


def replace_guidance(path, block):
    body = path.read_text()
    if body.count(GUIDANCE_START) != 1 or body.count(GUIDANCE_END) != 1:
        raise ValueError(f"missing or duplicate Preview guidance markers: {path}")
    before, rest = body.split(GUIDANCE_START)
    _, after = rest.split(GUIDANCE_END)
    return (before + GUIDANCE_START + "\n" + block + GUIDANCE_END + after).encode()


def guidance_files(pins, declarations):
    declared_guides = {item["id"] for item in declarations} & GUIDANCE_RESOURCES
    if declared_guides != GUIDANCE_RESOURCES:
        raise ValueError("missing Preview guidance resource declarations")
    for name in ["modernpro-cv", "modernpro-coverletter"]:
        pin = pins[name]
        declaration = next(item for item in declarations if item["id"] == "template." + name)
        if (pin["package"] != name or pin["version"] != declaration["version"]
                or pin["source_entrypoint"] != name + ".typ"
                or not re.fullmatch(r"\d+\.\d+\.\d+", pin.get("compiler", ""))
                or not re.fullmatch(r"[0-9a-f]{64}", pin.get("source_sha256", ""))
                or not re.fullmatch(r"\d+\.\d+\.\d+", pin["version"])):
            raise ValueError(f"Preview guidance pin differs from the template: {name}")
    block = preview_guidance(pins)
    files = {}
    for declaration in declarations:
        if declaration["id"] in GUIDANCE_RESOURCES:
            path = RESOURCES / declaration["path"]
            guide = HOST_GUIDES.get(declaration["id"])
            body = replace_guidance(path, agent_guidance(*guide) if guide else block)
            files[path] = body
            if body != path.read_bytes():
                major, minor, patch = map(int, declaration["version"].split("."))
                declaration["version"] = f"{major}.{minor}.{patch + 1}"
    files[ROOT / "docs/guides/typst-templates.md"] = replace_guidance(
        ROOT / "docs/guides/typst-templates.md", block)
    cv = pins["modernpro-cv"]["version"]
    letter = pins["modernpro-coverletter"]["version"]
    files[ROOT / "AGENTS.md"] = replace_guidance(ROOT / "AGENTS.md", f'''## Typst templates

For standalone files, run `typst --version` first. {compiler_requirement(pins)}
Import `@preview/modernpro-cv:{cv}` for CVs and `@preview/modernpro-coverletter:{letter}` for
letters and statements. Use the [template guide](docs/guides/typst-templates.md) for long
lists and upgrades. If a package is unavailable, verify the same-named `@local` package and
version against the guide's SHA-256 before using it in a temporary copy.
Keep these pins aligned with `release/modernpro-sources.json` and the embedded template contract.
`scripts/sync_typst_templates.py` updates this section, shipped Host guides and Materials Skills
alongside template changes. Use `--guidance-only --check` to check guidance without source checkouts.
Managed rendering retains its offline, exact-Pack boundary; user-owned Preview documents use
the external Typst compiler.
''')
    return files


def bind_resource_manifest(files, declarations):
    path = RESOURCES / "manifest.json"
    files[path] = catalog_bytes(path, declarations)
    package_path = ROOT / "release/alpha-package-contract.json"
    package = json.loads(files.get(package_path, package_path.read_bytes()))
    package["contracts"]["resource_manifest"]["sha256"] = sha(files[path])
    package["contracts"]["resource_manifest"]["entry_count"] = len(declarations)
    files[package_path] = encoded(package)


def apply_files(files, check):
    drift = [path for path, body in files.items() if path.read_bytes() != body]
    if check and drift:
        raise ValueError("template synchronization required: " + ", ".join(str(p.relative_to(ROOT)) for p in drift))
    if not check:
        for path in drift:
            path.write_bytes(files[path])


def refresh_guidance(check=False):
    pins = json.loads((ROOT / "release/modernpro-sources.json").read_bytes())
    declarations = json.loads((RESOURCES / "manifest.json").read_bytes())
    files = guidance_files(pins, declarations)
    bind_resource_manifest(files, declarations)
    apply_files(files, check)
    print(f"Typst Preview guidance: {'verified' if check else 'synchronized'}")


def encoded(value):
    return (json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def catalog_bytes(path, value):
    """Keep the existing hand-formatted catalogs reviewable."""
    text = path.read_text()
    before = json.loads(text)
    rows = value if isinstance(value, list) else value["resources"]
    old_rows = before if isinstance(before, list) else before["resources"]
    for old, new in zip(old_rows, rows, strict=True):
        if old != new:
            for separators in [(",", ":"), (", ", ": ")]:
                text = text.replace(json.dumps(old, separators=separators),
                                    json.dumps(new, separators=separators))
    if isinstance(value, dict):
        text = text.replace(f'"version": "{before["version"]}"',
                            f'"version": "{value["version"]}"', 1)
        text = text.replace(before["content_digest"], value["content_digest"])
    if json.loads(text) != value:
        raise ValueError(f"unsupported catalog layout: {path}")
    return text.encode()


def committed_package(directory, name):
    """Bind the manifest and entrypoint to one commit before updating any pins."""
    git = ["git", "-C", str(directory)]
    commit = subprocess.check_output([*git, "rev-parse", "--verify", "HEAD"], text=True).strip()

    def read_committed(filename):
        try:
            blob = subprocess.check_output([*git, "cat-file", "blob", f"{commit}:{filename}"],
                                           stderr=subprocess.PIPE)
        except subprocess.CalledProcessError as error:
            raise ValueError(f"missing committed file: {name}/{filename}") from error
        path = directory / filename
        if path.is_symlink() or not path.is_file() or path.read_bytes() != blob:
            raise ValueError(f"upstream file differs from {commit}: {name}/{filename}")
        return blob

    package = tomllib.loads(read_committed("typst.toml").decode())["package"]
    if (package.get("name") != name or package.get("entrypoint") != name + ".typ"
            or package.get("license") != "MIT"
            or not re.fullmatch(r"\d+\.\d+\.\d+", package.get("version", ""))
            or not re.fullmatch(r"\d+\.\d+\.\d+", package.get("compiler", ""))):
        raise ValueError(f"unexpected package identity or compiler requirement: {name}")
    return commit, package, read_committed(package["entrypoint"])


def synchronize(cv, letter, check=False):
    declarations = json.loads((RESOURCES / "manifest.json").read_bytes())
    pack_path = RESOURCES / "workflow-packs/org.canisend.academic-job/manifest.json"
    pack = json.loads(pack_path.read_bytes())
    history_path = ROOT / "crates/canisend-resources/history/academic-job.json"
    history = json.loads(history_path.read_bytes())
    old = {
        "manifest": pack_path.read_bytes().decode(),
        "resources": {item["path"]: (RESOURCES / item["path"]).read_bytes().decode()
                      for item in pack["resources"]},
    }
    for item in pack["resources"]:
        body = old["resources"][item["path"]].encode()
        if len(body) != item["size_bytes"] or sha(body) != item["sha256"]:
            raise ValueError(f"current Pack resource was modified: {item['path']}")
    contract_path = ROOT / "release/typst-template-contract.json"
    contract = json.loads(contract_path.read_bytes())
    pins = {}
    files = {}
    changed = False
    for name, directory in [("modernpro-cv", cv), ("modernpro-coverletter", letter)]:
        commit, package, source = committed_package(directory, name)
        version = package["version"]
        path = RESOURCES / "templates" / (name + ".typ")
        previous = path.read_bytes().decode()
        adapter = MARKER + previous.split(MARKER, 1)[1]
        adapter = re.sub(r"@preview/" + name + r":\d+\.\d+\.\d+", f"@preview/{name}:{version}", adapter)
        body = source + (b"" if source.endswith(b"\n") else b"\n") + adapter.encode()
        changed |= body != path.read_bytes()
        files[path] = body
        pin = {
            "license": "MIT", "package": name,
            "repository": "https://github.com/jxpeng98/" + ("Typst-CV-Resume" if name == "modernpro-cv" else "typst-coverletter"),
            "source_entrypoint": package["entrypoint"],
            "source_commit": commit,
            "source_sha256": sha(source), "source_bytes": len(source),
            "source_patches": [], "compiler": package["compiler"], "version": version,
        }
        pins[name] = pin
        for item in declarations:
            if item["id"] == "template." + name:
                item["version"] = version
        for item in pack["resources"]:
            if item["id"] == name:
                item.update(version=version, size_bytes=len(body), sha256=sha(body))
        for item in contract["templates"]:
            if item["resource_id"] == "template." + name:
                item.update(resource_version=version, bytes=len(body), sha256=sha(body), upstream=pin)

    if changed:
        if any(json.loads(item["manifest"])["version"] == pack["version"] for item in history):
            raise ValueError("current Pack version already archived; refusing to replace history")
        history.append(old)
        major, minor, patch = map(int, pack["version"].split("."))
        pack["version"] = f"{major}.{minor}.{patch + 1}"
        pack["content_digest"] = "0" * 64
        # This is the workflow-pack/v1 wire digest; the Rust loader validates it.
        digest = hashlib.sha256(b"canisend.workflow-pack-bundle/v1\0")
        def segment(data):
            digest.update(len(data).to_bytes(8, "big"))
            digest.update(data)
        segment(b"manifest")
        segment(json.dumps(pack, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode())
        for item in sorted(pack["resources"], key=lambda item: item["path"]):
            path = RESOURCES / item["path"]
            segment(b"resource-path")
            segment(item["path"].encode())
            segment(b"resource-bytes")
            segment(files.get(path, path.read_bytes()))
        pack["content_digest"] = digest.hexdigest()
    for item in declarations:
        if item["path"] == str(pack_path.relative_to(RESOURCES)):
            item["version"] = pack["version"]
    contract["baseline"] = "modernpro-source-pinned-v3"
    files.update(guidance_files(pins, declarations))
    files.update({pack_path: catalog_bytes(pack_path, pack),
                  history_path: encoded(history), contract_path: encoded(contract),
                  ROOT / "release/modernpro-sources.json": encoded(pins)})
    package_path = ROOT / "release/alpha-package-contract.json"
    package = json.loads(package_path.read_bytes())
    for binding in package["contracts"]["workflow_packs"]:
        if binding["id"] == pack["id"]:
            binding.update(version=pack["version"], content_digest=pack["content_digest"])
    files[package_path] = encoded(package)
    bind_resource_manifest(files, declarations)
    apply_files(files, check)
    print(f"Typst templates: {'verified' if check else 'synchronized'}; academic Pack {pack['version']}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cv", type=Path, nargs="?")
    parser.add_argument("coverletter", type=Path, nargs="?")
    parser.add_argument("--guidance-only", action="store_true",
                        help="refresh Preview guidance from committed pins without template source checkouts")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if args.guidance_only:
        if args.cv or args.coverletter:
            parser.error("--guidance-only does not take source directories")
        refresh_guidance(args.check)
    else:
        if not args.cv or not args.coverletter:
            parser.error("provide both template source directories or --guidance-only")
        synchronize(args.cv, args.coverletter, args.check)
