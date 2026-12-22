#!/usr/bin/env python3
"""Build the offline plugin, then optionally test it on a local SolidCraft CLI."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target"
PACKAGE = ROOT / "dist" / "electronics-assets"


def cargo(*args, offline=False, env=None, capture=False):
    command = ["cargo", *args, "--locked"]
    if offline:
        command.append("--offline")
    command += ["--target-dir", str(TARGET)]
    return subprocess.run(command, cwd=ROOT, env=env, check=True,
                          stdout=subprocess.PIPE if capture else None).stdout


def cli_run(cli, *args):
    subprocess.run([cli, *map(str, args)], cwd=ROOT, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="Use already cached Rust dependencies")
    parser.add_argument("--check", action="store_true", help="Run package checks and host cases")
    parser.add_argument("--cli", default=os.environ.get("SOLIDCRAFT_CLI", "solidcraft-cli"))
    args = parser.parse_args()
    PACKAGE.mkdir(parents=True, exist_ok=True)

    wasm_env = os.environ.copy()
    flags = wasm_env.get("CARGO_ENCODED_RUSTFLAGS")
    flags = flags.split("\x1f") if flags else wasm_env.get("RUSTFLAGS", "").split()
    cargo_home = Path(wasm_env.get("CARGO_HOME", Path.home() / ".cargo"))
    flags.extend([f"--remap-path-prefix={ROOT}=/source/solidcraft-electronics-assets",
                  f"--remap-path-prefix={cargo_home}=/cargo"])
    wasm_env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)

    cargo("build", "--release", "--lib", "--target", "wasm32-unknown-unknown",
          offline=args.offline, env=wasm_env)
    cargo("build", "--bin", "manifest", "-p", "solidcraft-electronics-assets", offline=args.offline)
    cargo("build", "-p", "electronics-assets-componentize", offline=args.offline)
    suffix = ".exe" if os.name == "nt" else ""
    subprocess.run([str(TARGET / "debug" / f"electronics-assets-componentize{suffix}"),
                    str(TARGET / "wasm32-unknown-unknown" / "release" / "solidcraft_electronics_assets.wasm"),
                    str(PACKAGE / "electronics-assets.wasm")], check=True)
    manifest = subprocess.check_output([str(TARGET / "debug" / f"manifest{suffix}")], cwd=ROOT)
    (PACKAGE / "plugin.json").write_bytes(manifest)
    version = json.loads(manifest)["version"]
    icon_files = ("icons/electronics-model.svg", "icons/electronics-tools.svg")
    (PACKAGE / "icons").mkdir(exist_ok=True)
    for name in icon_files:
        shutil.copy2(ROOT / name, PACKAGE / name)
    cases = PACKAGE / "tests"
    cases.mkdir(exist_ok=True)
    for path in sorted((ROOT / "tests" / "host").glob("*.json")):
        shutil.copy2(path, cases / path.name)
    archive = PACKAGE.parent / f"electronics-assets-{version}.zip"
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for name in ("plugin.json", "electronics-assets.wasm", *icon_files):
            entry = zipfile.ZipInfo(name, date_time=(2020, 1, 1, 0, 0, 0))
            entry.external_attr = 0o644 << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            zf.writestr(entry, (PACKAGE / name).read_bytes(), compresslevel=9)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    (archive.parent / f"{archive.name}.sha256").write_text(f"{digest}  {archive.name}\n", encoding="ascii")
    print(f"Package: {archive}", flush=True)

    if args.check:
        cli_run(args.cli, "plugin", "check", archive)
        cli_run(args.cli, "plugin", "test", PACKAGE, "--json", "--require-cases", "--out", TARGET / "host-tests")


if __name__ == "__main__":
    main()
