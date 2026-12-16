"""Builds the Android wheels that neither PyPI nor Chaquopy's repository publishes, for the versions in
backend/requirements_android.txt, into the folder Gradle's pip reads with --find-links.

  python3 setup/android_wheels.py --ndk "$NDK_HOME" --out android/staged/wheels

Today that is pydantic-core and formfabric's own engine module, ffb-py from native/crates/ffb-py (the module
ffb_engine, built without the optional wgpu solver), both Rust, built with maturin against Chaquopy's libpython for
arm64-v8a.
"""
import argparse
import base64
import csv
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
REQUIREMENTS = REPO / "backend" / "requirements_android.txt"
CHAQUOPY_PYTHON = "3.13.16-0"
TARGET_URLS = (
    "https://repo.maven.apache.org/maven2/com/chaquo/python/target/{v}/target-{v}-arm64-v8a.zip",
    "https://maven-central.storage-download.googleapis.com/maven2/com/chaquo/python/target/{v}/target-{v}-arm64-v8a.zip",
)
TARGET_SHA256 = "fae8cfd4d3910b6f978b22279fe820c0c6ba49d0ea20f7b106aa6130f1c8f355"
ABI = "arm64-v8a"
TRIPLE = "aarch64-linux-android"
API = 24
SUFFIX = ".cpython-313-aarch64-linux-android.so"
BUILT = ("pydantic-core", "ffb-py")
LOCAL = {"ffb-py": REPO / "native" / "crates" / "ffb-py"}
FEATURES = {"ffb-py": ["--no-default-features"]}


def pinned(name: str) -> str:
    for line in REQUIREMENTS.read_text(encoding="utf-8").splitlines():
        found = re.match(r"\s*([A-Za-z0-9._-]+)\s*==\s*([^\s;#]+)", line)
        if found and re.sub(r"[-_.]+", "-", found.group(1)).lower() == name:
            return found.group(2)
    raise SystemExit(f"{name} is not pinned in {REQUIREMENTS}")


def fetch(url: str, tries: int = 6) -> bytes:
    for attempt in range(tries):
        try:
            with urllib.request.urlopen(url, timeout=300) as response:
                return response.read()
        except urllib.error.HTTPError as err:
            if err.code not in (429, 500, 502, 503, 504) or attempt == tries - 1:
                raise
            time.sleep(15 * (attempt + 1))
    raise SystemExit(f"could not fetch {url}")


def target() -> bytes:
    for url in TARGET_URLS:
        address = url.format(v=CHAQUOPY_PYTHON)
        try:
            data = fetch(address, tries=3)
        except (urllib.error.URLError, OSError) as err:
            print(f"{address}: {err}; trying the next source", file=sys.stderr)
            continue
        if hashlib.sha256(data).hexdigest() != TARGET_SHA256:
            raise SystemExit(f"the Chaquopy runtime from {address} does not match its pinned SHA-256")
        return data
    raise SystemExit("no source served the Chaquopy runtime")


def runtime(work: Path) -> Path:
    folder = work / "chaquopy-target"
    with zipfile.ZipFile(io.BytesIO(target())) as bundle:
        bundle.extractall(folder)
    libs = folder / "jniLibs" / ABI
    if not (libs / "libpython3.13.so").is_file():
        raise SystemExit("Chaquopy's target has no libpython3.13.so for " + ABI)
    return libs


def sdist(name: str, version: str, work: Path) -> Path:
    meta = json.loads(fetch(f"https://pypi.org/pypi/{name}/{version}/json"))
    url = next(u["url"] for u in meta["urls"] if u["packagetype"] == "sdist")
    with tarfile.open(fileobj=io.BytesIO(fetch(url)), mode="r:gz") as archive:
        archive.extractall(work / "src", filter="data")
    return next((work / "src").iterdir())


def renamed_suffix(wheel: Path) -> None:
    with zipfile.ZipFile(wheel) as old:
        items = [(info, old.read(info)) for info in old.infolist()]
    fixed, record_name = [], ""
    for info, data in items:
        name = re.sub(r"\.cpython-[^/]*\.so$", SUFFIX, info.filename)
        if name.endswith(".dist-info/RECORD"):
            record_name = name
            continue
        fixed.append((name, data))
    rows = [(name, "sha256=" + base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode(), str(len(data)))
            for name, data in fixed]
    out = io.StringIO()
    csv.writer(out, lineterminator="\n").writerows(rows + [(record_name, "", "")])
    with zipfile.ZipFile(wheel, "w", zipfile.ZIP_DEFLATED) as new:
        for name, data in fixed:
            new.writestr(name, data)
        new.writestr(record_name, out.getvalue())


def built_already(name: str, out: Path) -> Path | None:
    have = list(out.glob(f"{name.replace('-', '_')}-{pinned(name)}-*android*{ABI.replace('-', '_')}.whl"))
    return have[0] if have else None


def build(name: str, ndk: Path, out: Path, work: Path, libs: Path) -> Path:
    version = pinned(name)
    source = LOCAL[name] if name in LOCAL else sdist(name, version, work)
    work.mkdir(parents=True, exist_ok=True)
    tools = ndk / "toolchains" / "llvm" / "prebuilt" / ("darwin-x86_64" if sys.platform == "darwin" else "linux-x86_64") / "bin"
    clang = tools / f"{TRIPLE}{API}-clang"
    if not clang.is_file():
        raise SystemExit(f"no {clang.name} in {tools}: is --ndk the NDK folder?")
    config = work / "pyo3.cfg"
    config.write_text("\n".join(["implementation=CPython", "version=3.13", "shared=true", f"abi3={'true' if name in LOCAL else 'false'}", "lib_name=python3.13",
                                 f"lib_dir={libs}", "pointer_width=64", "build_flags=", "suppress_build_script_link_lines=false"]) + "\n",
                      encoding="utf-8")
    env = dict(os.environ, PYO3_CONFIG_FILE=str(config), CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=str(clang),
               CC_aarch64_linux_android=str(clang), CXX_aarch64_linux_android=str(tools / f"{TRIPLE}{API}-clang++"),
               AR_aarch64_linux_android=str(tools / "llvm-ar"))
    built = work / "wheels"
    subprocess.run([sys.executable, "-m", "maturin", "build", "--release", "--target", TRIPLE, "-i", "python3.13", "-o", str(built), *FEATURES.get(name, [])],
                   cwd=source, env=env, check=True)
    wheel = next(built.glob("*.whl"))
    renamed_suffix(wheel)
    out.mkdir(parents=True, exist_ok=True)
    target = out / wheel.name
    shutil.copy2(wheel, target)
    print(f"{name} {version}: built {target.name}")
    return target


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ndk", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    out = args.out.resolve()
    missing = []
    for name in BUILT:
        have = built_already(name, out)
        if have:
            print(f"{name} {pinned(name)}: already built ({have.name})")
        else:
            missing.append(name)
    if not missing:
        return 0
    with tempfile.TemporaryDirectory(prefix="formfabric-android-wheels-") as temp:
        work = Path(temp)
        libs = runtime(work)
        for name in missing:
            build(name, args.ndk, out, work / name, libs)
    return 0


if __name__ == "__main__":
    sys.exit(main())
