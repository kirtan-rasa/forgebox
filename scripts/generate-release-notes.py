#!/usr/bin/env python3
"""Generate human-readable ForgeBox release notes from CHANGELOG.md and release assets."""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path
from typing import Callable


REPOSITORY = "kirtan-rasa/forgebox"
SITE_URL = "https://kirtan-rasa.github.io/forgebox/"
DOWNLOADS: list[tuple[str, str, Callable[[str], bool]]] = [
    ("Arch Linux", "x86_64", lambda name: name.endswith("-x86_64.pkg.tar.zst")),
    ("Arch Linux ARM", "ARM64", lambda name: name.endswith(("-aarch64.pkg.tar.zst", "-aarch64.pkg.tar.xz"))),
    ("Fedora", "x86_64", lambda name: name.endswith(".x86_64.rpm")),
    ("Fedora", "ARM64", lambda name: name.endswith(".aarch64.rpm")),
    ("Debian / Ubuntu", "x86_64", lambda name: name.endswith("_amd64.deb")),
    ("Debian / Ubuntu", "ARM64", lambda name: name.endswith("_arm64.deb")),
    ("Other Linux distributions", "x86_64", lambda name: name.lower().endswith("_x86_64.appimage")),
    ("Other Linux distributions", "ARM64", lambda name: name.lower().endswith("_aarch64.appimage")),
]

HEADING_NAMES = {
    "Added": "Features",
    "Improved": "Improvements",
    "Fixed": "Bug Fixes",
    "Changed": "Changes",
    "Security": "Security",
    "Removed": "Removed",
}


def changelog_entry(changelog: str, version: str) -> str:
    lines = changelog.splitlines()
    heading_pattern = re.compile(r"^##\s+\[?v?([0-9][^\]\s]*)(?:\])?(?:\s|$)")
    start = None
    for index, line in enumerate(lines):
        match = heading_pattern.match(line)
        if match and match.group(1) == version:
            start = index + 1
            break
    if start is None:
        raise ValueError(f"CHANGELOG.md has no entry for version {version}.")

    end = len(lines)
    for index in range(start, len(lines)):
        if lines[index].startswith("## "):
            end = index
            break

    content = lines[start:end]
    while content and not content[0].strip():
        content.pop(0)
    while content and not content[-1].strip():
        content.pop()

    for index, line in enumerate(content):
        match = re.match(r"^###\s+(.+?)\s*$", line)
        if match:
            name = HEADING_NAMES.get(match.group(1), match.group(1))
            content[index] = f"### {name}"
    return "\n".join(content).strip()


def required_asset(assets: list[Path], label: str, predicate: Callable[[str], bool]) -> Path:
    matches = sorted(path for path in assets if predicate(path.name))
    if len(matches) != 1:
        raise ValueError(f"Expected exactly one {label} asset, found {len(matches)}.")
    return matches[0]


def generate_notes(version: str, changelog: str, assets_dir: Path) -> str:
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?", version):
        raise ValueError(f"Invalid release version: {version}")

    assets = [path for path in assets_dir.iterdir() if path.is_file()]
    base_url = f"https://github.com/{REPOSITORY}/releases/download/v{version}"

    changes = changelog_entry(changelog, version)
    lines = [
        f"# ForgeBox v{version}",
        "",
        f"[Website and quick installer]({SITE_URL}) · [Repository](https://github.com/{REPOSITORY})",
        "",
    ]
    if changes:
        lines.extend(["## What's changed", "", changes, ""])
    else:
        lines.extend(["## What's changed", "", "See the full changelog for this version.", ""])

    lines.extend([
        "## Downloads",
        "",
        "| Platform | Architecture | Package |",
        "|---|---|---|",
    ])

    for platform, architecture, predicate in DOWNLOADS:
        asset = required_asset(assets, f"{platform} {architecture}", predicate)
        lines.append(
            f"| {platform} | {architecture} | "
            f"[{asset.name}]({base_url}/{asset.name}) |"
        )

    key = required_asset(assets, "RPM signing key", lambda name: name == "forgebox-rpm-signing-key.asc")
    checksums = required_asset(assets, "SHA-256 manifest", lambda name: name == "SHA256SUMS.txt")

    fence = chr(96) * 3
    lines.extend([
        "",
        "## Verification",
        "",
        f"- [SHA-256 checksums]({base_url}/{checksums.name})",
        f"- [RPM signing public key]({base_url}/{key.name})",
        "",
        "## Quick install",
        "",
        "On supported Linux systems, run:",
        "",
        fence + "sh",
        f"curl -f {SITE_URL}install.sh | sh",
        fence,
        "",
        "[Full changelog](https://github.com/" + REPOSITORY + "/blob/main/CHANGELOG.md)",
        "",
        "Source archives are available in the Assets section below.",
    ])
    return "\n".join(lines) + "\n"


def self_test() -> None:
    version = "1.2.3"
    changelog = (
        "## 1.2.3 - 2026-12-30\n\n"
        "### Added\n- A test feature.\n\n"
        "### Fixed\n- A test bug.\n\n"
        "## 1.2.2\n- Older entry.\n"
    )
    names = [
        "forgebox-1.2.3-1-x86_64.pkg.tar.zst",
        "forgebox-1.2.3-1-aarch64.pkg.tar.xz",
        "forgebox-1.2.3-1.fc45.x86_64.rpm",
        "forgebox-1.2.3-1.fc45.aarch64.rpm",
        "forgebox_1.2.3_amd64.deb",
        "forgebox_1.2.3_arm64.deb",
        "forgebox_1.2.3_x86_64.AppImage",
        "forgebox_1.2.3_aarch64.AppImage",
        "forgebox-rpm-signing-key.asc",
        "SHA256SUMS.txt",
    ]
    with tempfile.TemporaryDirectory(prefix="forgebox-release-notes-test-") as temp:
        root = Path(temp)
        for name in names:
            (root / name).write_text("fixture", encoding="utf-8")
        result = generate_notes(version, changelog, root)
        for expected in (
            "# ForgeBox v1.2.3",
            "### Features",
            "### Bug Fixes",
            "test feature",
            "test bug",
            "Arch Linux ARM",
            "SHA256SUMS.txt",
            "forgebox-rpm-signing-key.asc",
        ):
            if expected not in result:
                raise AssertionError(f"Generated release notes are missing: {expected}")
        if "Older entry" in result:
            raise AssertionError("The generator included the previous release's changelog entry.")
    print("Release notes generator self-test passed.")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version")
    parser.add_argument("--changelog", type=Path, default=Path("CHANGELOG.md"))
    parser.add_argument("--assets", type=Path, default=Path("public-release"))
    parser.add_argument("--output", type=Path, default=Path("release-notes.md"))
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    try:
        if args.self_test:
            self_test()
            return 0
        if not args.version:
            raise ValueError("--version is required unless --self-test is used.")
        notes = generate_notes(
            args.version,
            args.changelog.read_text(encoding="utf-8"),
            args.assets,
        )
        args.output.write_text(notes, encoding="utf-8")
    except (OSError, ValueError, AssertionError) as error:
        print(f"Release notes generation failed: {error}", file=sys.stderr)
        return 1

    print(f"Generated release notes: {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
