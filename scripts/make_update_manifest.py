#!/usr/bin/env python3
"""Build Tauri's static latest.json from signed release artifacts."""

import argparse
import json
from pathlib import Path
from urllib.parse import quote

RELEASE_BASE = "https://github.com/YogirajParmar/DocAlert-Rust-/releases/download"
SUPPORTED = {
    "darwin-aarch64", "darwin-x86_64", "windows-x86_64", "windows-aarch64",
    "linux-x86_64", "linux-aarch64",
}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True, help="SemVer, for example 0.2.0")
    parser.add_argument("--tag", required=True, help="GitHub release tag, for example v0.2.0")
    parser.add_argument("--asset", action="append", required=True,
                        help="platform=path/to/updater-bundle (repeat for each target)")
    parser.add_argument("--output", type=Path, default=Path("latest.json"))
    args = parser.parse_args()
    if args.tag != f"v{args.version}":
        parser.error("Release tag must be v followed by the manifest version")

    platforms = {}
    for value in args.asset:
        platform, separator, filename = value.partition("=")
        if not separator or platform not in SUPPORTED or platform in platforms:
            parser.error(f"Invalid or repeated platform asset: {value}")
        artifact = Path(filename)
        signature = Path(f"{artifact}.sig")
        if not artifact.is_file() or not signature.is_file():
            parser.error(f"Missing artifact or signature: {artifact}")
        platforms[platform] = {
            "url": f"{RELEASE_BASE}/{quote(args.tag, safe='')}/{quote(artifact.name, safe='')}",
            "signature": signature.read_text(encoding="utf-8").strip(),
        }

    args.output.write_text(json.dumps({"version": args.version, "platforms": platforms}, indent=2) + "\n",
                           encoding="utf-8")


if __name__ == "__main__":
    main()
