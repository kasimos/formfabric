import os
import secrets
import sys
from pathlib import Path

from app import __version__

APP_NAME = "formfabric"
VERSION = __version__
_frontend_raw = os.environ.get("FFB_FRONTEND_PORT", "").strip()
FRONTEND_PORT = int(_frontend_raw) if _frontend_raw.isdigit() and 0 < int(_frontend_raw) < 65534 else 5380
BACKEND_PORT = 8380
REPO = Path(__file__).resolve().parents[3]


def dist_dir() -> Path | None:
    configured = os.environ.get("FFB_DIST")
    if configured:
        path = Path(configured)
        return path if (path / "index.html").is_file() else None
    path = REPO / "frontend" / "dist"
    return path if (path / "index.html").is_file() else None


NOTICES_NAME = "THIRD-PARTY-NOTICES.txt"


def notices_path() -> Path:
    given = os.environ.get("FFB_NOTICES", "").strip()
    if given:
        return Path(given)
    bundled = getattr(sys, "_MEIPASS", None)
    return Path(bundled) / NOTICES_NAME if is_frozen() and bundled else REPO / NOTICES_NAME


def engine_port() -> int:
    raw = os.environ.get("FFB_PORT", "").strip()
    return int(raw) if raw.isdigit() and int(raw) > 0 else BACKEND_PORT


def engine_url() -> str:
    return f"http://127.0.0.1:{engine_port()}"


def window_url() -> str:
    given = os.environ.get("FFB_WINDOW_URL", "").strip().rstrip("/")
    return given if given.startswith(("http://127.0.0.1:", "http://localhost:")) else engine_url()


def data_dir() -> Path:
    raw = os.environ.get("FORMFABRIC_DATA_DIR", "").strip()
    path = Path(raw).expanduser() if raw else Path.home() / "Formfabric"
    path.mkdir(parents=True, exist_ok=True)
    return path


def is_desktop() -> bool:
    return os.environ.get("FFB_DESKTOP") == "1"


def is_frozen() -> bool:
    return bool(getattr(sys, "frozen", False))


def is_android() -> bool:
    return os.environ.get("FFB_PLATFORM") == "android" or hasattr(sys, "getandroidapilevel")


def not_on_android(what: str) -> str:
    return f"{what} is not available in FormFabric for Android. Use FormFabric on a computer for it."


def cors_origins() -> list[str]:
    configured = os.environ.get("FFB_CORS_ORIGINS")
    if configured:
        return [o.strip() for o in configured.split(",") if o.strip()]
    if is_frozen():
        return []
    return [f"http://localhost:{FRONTEND_PORT}", f"http://127.0.0.1:{FRONTEND_PORT}"]


def window_origins() -> list[str]:
    preview = FRONTEND_PORT + 2
    own = engine_port()
    dev = [] if is_frozen() else [f"http://localhost:{preview}", f"http://127.0.0.1:{preview}"]
    return [*cors_origins(), *dev, f"http://127.0.0.1:{own}", f"http://localhost:{own}"]


INHERITED_ENV = "FFB_WINDOW_TOKEN"
KEY_STDOUT_ENV = "FFB_WINDOW_KEY_STDOUT"
KEY_LINE = "formfabric-window-key: "
INHERITED_IGNORED = os.environ.pop(INHERITED_ENV, None) is not None
_OWN_KEY = secrets.token_urlsafe(32)


def key_stdout() -> bool:
    return os.environ.get(KEY_STDOUT_ENV) == "1"


def window_token() -> str:
    return _OWN_KEY
