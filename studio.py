#!/usr/bin/env python3
"""Offline build and launch helper. Uses only Python's standard library."""
import argparse
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from zipfile import ZipFile, BadZipFile

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "generated"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def materialize(name, data):
    path = (OUT / name).resolve()
    require(OUT in path.parents, "Unsafe archive path")
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.is_file() and path.read_bytes() == data:
        return
    tmp = path.with_suffix(path.suffix + ".tmp")
    require(not tmp.is_symlink(), "Unexpected symlink")
    tmp.write_bytes(data)
    os.replace(tmp, path)


def prepare():
    require(not OUT.is_symlink(), "Generated directory must be local")
    packages = {}
    for line in (ROOT / "SHA256SUMS").read_text("utf-8").splitlines():
        sha, file = line.split()
        require(Path(file).name == file, "Expected a package name")
        require(sha == digest((ROOT / file).read_bytes()), "Bad checksum for " + file)
        packages[file] = ROOT / file
    for key in ("dependencies.zip", "shape-data.zip"):
        with ZipFile(packages[key]) as archive:
            for member in archive.namelist():
                materialize(member, archive.read(member))
    catalog = json.loads((ROOT / "catalog.json").read_bytes())
    require(len(catalog) == 522, "Unexpected catalog size")
    seen = set()
    data = bytearray()
    with ExitStack() as stack:
        archives = {k: stack.enter_context(ZipFile(packages[k]))
                    for k in ("characters.zip", "motion.zip", "rigs.zip")}
        for row in catalog:
            key = row["id"]
            require(key not in seen and row["license"] == "CC0", "Invalid asset " + key)
            seen.add(key)
            part = archives[row["package"]].read(row["entry"])
            require(len(data) == row["offset"] and len(part) == row["bytes"]
                    and digest(part) == row["sha256_bytes"], "Corrupt asset " + key)
            data.extend(part)
    materialize("human.bin", data)
    print("已核验 522 项资源 / Verified 522 assets", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["prepare", "build", "test", "check", "panel"],
                        nargs="?", default="panel")
    action = parser.parse_args().action
    prepare()
    if action == "prepare":
        return
    require(shutil.which("cargo"), "请安装 Rust 和 Cargo / Install Rust and Cargo first")
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target"))
    cargo = ["cargo", "--offline", "--locked",
             "--config", 'source.crates-io.replace-with="bundled"',
             "--config", 'source.bundled.directory="generated/vendor"']
    if action == "test":
        subprocess.run(cargo + ["test", "--release"], cwd=ROOT, env=env, check=True)
        return
    subprocess.run(cargo + ["build", "--release", "--bins"], cwd=ROOT, env=env, check=True)
    if action == "build":
        return
    binary = ROOT / "target" / "release" / ("sculta.exe" if os.name == "nt" else "sculta")
    args = ["check"] if action == "check" else ["panel", "--open"]
    subprocess.run([str(binary), "human", *args], cwd=ROOT, check=True)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        sys.exit(130)
    except (OSError, ValueError, BadZipFile, KeyError, subprocess.CalledProcessError) as error:
        sys.exit("运行失败 / Studio error — " + str(error))

