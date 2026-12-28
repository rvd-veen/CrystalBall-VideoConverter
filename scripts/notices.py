"""Collects the license texts of the Rust crates that end up in the Windows exe."""
import json
import pathlib
import subprocess
import sys

meta = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--locked",
     "--filter-platform", "x86_64-pc-windows-msvc"]))
used = {node["id"] for node in meta["resolve"]["nodes"]}
with open(sys.argv[1], "w", encoding="utf-8") as out:
    out.write("Third-party Rust components in Crystal Ball Video Converter\n")
    for package in sorted(meta["packages"], key=lambda p: p["name"]):
        if package["id"] not in used or package["name"] == "crystalball-videoconverter":
            continue
        out.write(f"\n{'=' * 70}\n{package['name']} {package['version']} - {package.get('license')}\n")
        root = pathlib.Path(package["manifest_path"]).parent
        for path in sorted(root.rglob("*")):
            name = path.name.upper()
            if path.is_file() and path.suffix.lower() != ".rs" and any(
                    key in name for key in ("LICENSE", "LICENCE", "COPYING", "NOTICE", "OFL", "UFL")):
                out.write(f"\n--- {path.relative_to(root)}\n{path.read_text(encoding='utf-8', errors='replace')}\n")
