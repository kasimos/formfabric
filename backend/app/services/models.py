import hashlib
import os
import threading
import urllib.request
from pathlib import Path

from app.core import config

MODEL = {
    "id": "nedo-2026-12-08",
    "title": "Neural Deformable Optimizer (NeDO)",
    "file": "nedo-2026-12-08.pt",
    "url": "https://raw.githubusercontent.com/zhojyu/nedo/50b39c715a5ccbe2599a58eaea6a425e58de780c/checkpoints/2026-12-08.pt",
    "sha256": "5df65e05d5b5f9247aa3b35abc78bd22505d395375afcaa14f8263476f85762a",
    "bytes": 462235,
    "license": "Apache-2.0",
    "source": "github.com/zhojyu/nedo at 50b39c7 (NVIDIA and Dalian University of Technology)",
    "used_by": "the Neural solver method",
    "note": "Upstream trained this model on garments from HOOD and ContourCraft, motions from the VTO dataset and the SMPL body model. The SMPL model licence restricts commercial use of networks trained with it; check that your use is allowed before you download.",
}
LIMIT = 4 * 1024 * 1024
_lock = threading.Lock()
_job: dict = {"state": "idle", "done": 0, "total": MODEL["bytes"], "error": None}
_verified: dict = {}


def folder() -> Path:
    path = config.data_dir() / "models"
    path.mkdir(parents=True, exist_ok=True)
    return path


def ensure_env() -> None:
    os.environ["FFB_MODELS_DIR"] = str(folder())


def target() -> Path:
    return folder() / MODEL["file"]


def _digest(path: Path) -> str | None:
    try:
        stat = path.stat()
    except OSError:
        return None
    key = (str(path), stat.st_size, stat.st_mtime_ns)
    if _verified.get("key") != key:
        h = hashlib.sha256()
        with path.open("rb") as f:
            for chunk in iter(lambda: f.read(1 << 16), b""):
                h.update(chunk)
        _verified.update(key=key, sha=h.hexdigest())
    return _verified["sha"]


def status() -> dict:
    path = target()
    present = path.is_file()
    good = present and _digest(path) == MODEL["sha256"]
    with _lock:
        job = dict(_job)
    return {
        "models": [{
            **{k: MODEL[k] for k in ("id", "title", "license", "source", "used_by", "note", "bytes", "sha256")},
            "present": good,
            "damaged": present and not good,
            "download": job,
        }],
        "folder": str(folder()),
    }


def _fail(message: str) -> None:
    with _lock:
        _job.update(state="failed", error=message)


def _fetch(url: str) -> None:
    part = target().with_suffix(".part")
    h = hashlib.sha256()
    done = 0
    try:
        request = urllib.request.Request(url, headers={"User-Agent": f"formfabric/{config.VERSION}"})
        with urllib.request.urlopen(request, timeout=60) as response, part.open("wb") as out:
            while True:
                chunk = response.read(1 << 15)
                if not chunk:
                    break
                done += len(chunk)
                if done > LIMIT:
                    raise ValueError(f"the download is larger than the model ({MODEL['bytes']} bytes), so it was stopped")
                h.update(chunk)
                out.write(chunk)
                with _lock:
                    _job["done"] = done
        if h.hexdigest() != MODEL["sha256"]:
            raise ValueError("the downloaded file does not match the model's checksum, so it was not kept")
        os.replace(part, target())
        with _lock:
            _job.update(state="done", done=done, error=None)
    except (OSError, ValueError) as exc:
        part.unlink(missing_ok=True)
        _fail(str(exc) if isinstance(exc, ValueError) else f"the model could not be downloaded: {exc}")


def start_download(url: str | None = None) -> dict:
    source = (url or MODEL["url"]).strip()
    if not source.startswith("https://"):
        raise ValueError("a model address must start with https://")
    with _lock:
        if _job["state"] == "running":
            return status()
        _job.update(state="running", done=0, total=MODEL["bytes"], error=None)
    threading.Thread(target=_fetch, args=(source,), name="formfabric-model-download", daemon=True).start()
    return status()


def import_bytes(data: bytes) -> dict:
    if len(data) > LIMIT or hashlib.sha256(data).hexdigest() != MODEL["sha256"]:
        raise ValueError(f"this file is not the model formfabric runs ({MODEL['file']}, SHA-256 {MODEL['sha256'][:12]}...); formfabric only loads that exact file")
    part = target().with_suffix(".part")
    part.write_bytes(data)
    os.replace(part, target())
    with _lock:
        _job.update(state="done", done=len(data), error=None)
    return status()


def remove() -> dict:
    target().unlink(missing_ok=True)
    with _lock:
        _job.update(state="idle", done=0, error=None)
    return status()
