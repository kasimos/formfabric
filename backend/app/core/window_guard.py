import asyncio
import hashlib
import hmac
import json
import logging
import os
import posixpath
import re
import secrets
import stat
import sys
import time
from pathlib import Path
from urllib.parse import parse_qsl, urlencode

from fastapi import HTTPException, Request, WebSocket, WebSocketDisconnect

from app.core import config

_ORIGIN = re.compile(r"^([a-z][a-z0-9+.\-]*)://(\[[0-9a-f:]+\]|[a-z0-9._\-]+)(?::([0-9]{1,5}))?$")
_DEFAULT_PORT = {"http": 80, "https": 443}
REFUSAL = "Only the formfabric window can do this"
CLAIM_CLOSED = "This engine hands its window key only to the window it opened. Open formfabric (the app, or the address ./formfabric printed in its terminal)."
WINDOW_HEADER = "x-ffb-window"
READS = ("GET", "HEAD")
OPEN = ("/api/window/key", "/api/mcp/permit")
OPEN_READS = ("/api/health", "/api/version", "/api/engine/catalogue")
AGENT_PATHS = ("/api/mcp",)
AGENT_READS = ("/api/mcp/status",)
TICKET_READS = (re.compile(r"/api/chat/image/[^/]+"),)
TICKET_LIFE = 60
CLAIM_ENV = "FFB_WINDOW_CLAIM_CODE"
CLAIM_PRINT_ENV = "FFB_WINDOW_CLAIM_PRINT"
CLAIM_LINE = "formfabric window: open "
SESSION_FILE = "window-session.json"
SESSION_MAX = 4096
SEAL_LABEL = b"formfabric window session v2\n"
CALLER = "ffb_caller"
CLAIM = {"claimed": False, "secondClaim": False}
_log = logging.getLogger("formfabric.window_guard")
HANDSHAKE_SECONDS = 5


def _digest(value: str) -> bytes:
    return hashlib.sha256(value.encode("utf-8")).digest()


def agent_refusal() -> dict:
    from app.core import agent_key

    key = agent_key.path_in(config.data_dir())
    endpoint = f"{config.engine_url()}/api/mcp"
    return {
        "detail": (
            f"formfabric's MCP endpoint at {endpoint} needs its agent key: send Authorization: Bearer with the token from {key}. "
            "The key and port change each launch; connect through ./formfabric mcp for a stable setup, or run ./formfabric agents install."
        ),
        "endpoint": endpoint,
        "keyFile": str(key),
    }


_CLAIM_GIVEN = os.environ.pop(CLAIM_ENV, "").strip()
CLAIM_CODE = _CLAIM_GIVEN or secrets.token_urlsafe(18)
_DIGEST: dict[str, bytes] = {"key": _digest(config.window_token())}
_SESSION: dict[str, Path | None] = {"path": None}
_TICKET_KEY = secrets.token_bytes(32)


def exact(value: str) -> str | None:
    found = _ORIGIN.match(value.strip().lower())
    if found is None:
        return None
    scheme, host, port = found.groups()
    number = int(port) if port else None
    if number == _DEFAULT_PORT.get(scheme):
        number = None
    return f"{scheme}://{host}" + (f":{number}" if number is not None else "")


def window_origins() -> set[str]:
    return {key for key in (exact(o) for o in config.window_origins()) if key is not None}


def allowed_hosts() -> set[str]:
    hosts = set()
    for origin in window_origins():
        found = _ORIGIN.match(origin)
        if found is not None and found.group(2) in ("127.0.0.1", "localhost"):
            hosts.add(found.group(2) + (f":{found.group(3)}" if found.group(3) else ""))
    return hosts


def host_ok(headers) -> bool:
    return headers.get("host", "").strip().lower() in allowed_hosts()


def key_valid(given) -> bool:
    return isinstance(given, str) and bool(given) and hmac.compare_digest(_digest(given), _DIGEST["key"])


def announce() -> None:
    if config.INHERITED_IGNORED:
        _log.warning("%s was set and is ignored: the engine makes its own window key", config.INHERITED_ENV)
    if config.key_stdout() and sys.stdout is not None:
        print(config.KEY_LINE + config.window_token(), flush=True)


def claim_printable() -> bool:
    if config.key_stdout():
        return False
    if os.environ.get(CLAIM_PRINT_ENV) == "1":
        return True
    try:
        return sys.stderr is not None and sys.stderr.isatty()
    except (AttributeError, ValueError):
        return False


def claim_line(base: str) -> str:
    return f"{CLAIM_LINE}{base}/#claim={CLAIM_CODE}"


def announce_claim(base: str) -> bool:
    if not claim_printable() or CLAIM["claimed"]:
        return False
    print(claim_line(base), file=sys.stderr, flush=True)
    return True


def claim_open() -> bool:
    return not config.key_stdout() and (CLAIM["claimed"] or claim_printable() or bool(_CLAIM_GIVEN))


def _seal(key: bytes) -> str:
    return hmac.new(_digest(CLAIM_CODE), SEAL_LABEL + key.hex().encode("ascii"), hashlib.sha256).hexdigest()


def _read_private(target: Path) -> bytes:
    fd = os.open(target, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_CLOEXEC", 0))
    with os.fdopen(fd, "rb") as handle:
        st = os.fstat(handle.fileno())
        mine = os.name == "nt" or st.st_uid == os.getuid()
        if not stat.S_ISREG(st.st_mode) or not mine or stat.S_IMODE(st.st_mode) != 0o600 or st.st_size > SESSION_MAX:
            raise ValueError("the window session record is not a private file of this user")
        return handle.read(SESSION_MAX)


def _save() -> None:
    target = _SESSION["path"]
    if target is None or not CLAIM["claimed"] or not _CLAIM_GIVEN:
        return
    record = {"key": _DIGEST["key"].hex(), "seal": _seal(_DIGEST["key"])}
    temp = target.with_name(f".{SESSION_FILE}.{secrets.token_hex(6)}")
    try:
        fd = os.open(temp, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            json.dump(record, handle)
        os.replace(temp, target)
    except OSError:
        temp.unlink(missing_ok=True)


def restore(data: Path) -> bool:
    if not _CLAIM_GIVEN or config.key_stdout():
        return False
    target = Path(data) / SESSION_FILE
    _SESSION["path"] = target
    try:
        record = json.loads(_read_private(target).decode("utf-8"))
        key = bytes.fromhex(record["key"])
        if len(key) != 32 or not hmac.compare_digest(str(record["seal"]).encode("utf-8"), _seal(key).encode("ascii")):
            return False
    except (OSError, ValueError, KeyError, TypeError, AttributeError):
        return False
    _DIGEST["key"] = key
    CLAIM["claimed"] = True
    return True


def code_ok(code) -> bool:
    return isinstance(code, str) and bool(code) and hmac.compare_digest(_digest(code), _digest(CLAIM_CODE))


def claim(code=None) -> str | None:
    if config.key_stdout() or not code_ok(code):
        return None
    if CLAIM["claimed"]:
        CLAIM["secondClaim"] = True
        return None
    CLAIM["claimed"] = True
    _save()
    return config.window_token()


def ticket(path: str, now: float | None = None, query: str = "") -> str:
    expires = int((now if now is not None else time.time()) + TICKET_LIFE)
    return f"{expires}.{_sign(path, expires, query)}"


def _signed_query(query: str) -> str:
    pairs = [(k, v) for k, v in parse_qsl(query, keep_blank_values=True) if k != "ticket"]
    return urlencode(sorted(pairs))


def _sign(path: str, expires: int, query: str = "") -> str:
    message = f"{path}\n{_signed_query(query)}\n{expires}".encode("utf-8", "surrogateescape")
    return hmac.new(_TICKET_KEY, message, hashlib.sha256).hexdigest()


def ticket_path(path: str) -> bool:
    return any(rule.fullmatch(path) for rule in TICKET_READS)


def ticket_ok(path: str, value, query: str = "") -> bool:
    if not isinstance(value, str) or not ticket_path(path):
        return False
    stamp, _, sig = value.partition(".")
    if not stamp.isascii() or not stamp.isdigit() or not sig or len(stamp) > 12:
        return False
    expires = int(stamp)
    if expires < time.time() or expires > time.time() + TICKET_LIFE + 1:
        return False
    return hmac.compare_digest(sig.encode("utf-8", "surrogateescape"), _sign(path, expires, query).encode("ascii"))


def from_window(headers, same_origin_read: bool = False) -> bool:
    if not host_ok(headers):
        return False
    return key_valid(headers.get(WINDOW_HEADER, ""))


def canonical(path: str) -> bool:
    return path == posixpath.normpath(path) and "\\" not in path and "\0" not in path


def guarded(path: str) -> bool:
    norm = posixpath.normpath(path) if path else path
    return norm == "/api" or norm.startswith("/api/") or path.startswith("//")


def bearer(headers) -> str | None:
    scheme, _, value = headers.get("authorization", "").partition(" ")
    return value.strip() if scheme.lower() == "bearer" and value.strip() else None


def caller(scope, headers: dict[str, str]) -> str | None:
    path = str(scope.get("path", ""))
    method = str(scope.get("method", ""))
    if path in AGENT_PATHS or (path in AGENT_READS and method in READS):
        from app.core import agent_key
        from app.services import agents

        if from_window(headers):
            return "window"
        if agents.is_inapp(headers.get(agents.INAPP_HEADER)):
            return "tab"
        if agent_key.valid(bearer(headers)):
            return "agent"
        return None
    if from_window(headers):
        if method not in READS and exact(headers.get("origin", "")) not in window_origins():
            return None
        return "window"
    if method in READS:
        raw = scope.get("query_string", b"").decode("latin-1")
        given = [v for k, v in parse_qsl(raw, keep_blank_values=True) if k == "ticket"]
        if len(given) == 1 and ticket_ok(path, given[0], raw):
            return "window"
    return None


async def _refuse(send, detail: str | dict, status: int = 403, extra: list[tuple[bytes, bytes]] | None = None) -> None:
    body = json.dumps(detail if isinstance(detail, dict) else {"detail": detail}).encode("utf-8")
    headers = [(b"content-type", b"application/json"), (b"content-length", str(len(body)).encode()), *(extra or [])]
    await send({"type": "http.response.start", "status": status, "headers": headers})
    await send({"type": "http.response.body", "body": body})


class WindowKeyGuard:
    def __init__(self, app) -> None:
        self.app = app

    async def __call__(self, scope, receive, send) -> None:
        if scope["type"] != "http":
            await self.app(scope, receive, send)
            return
        path = str(scope.get("path", ""))
        method = str(scope.get("method", ""))
        if not guarded(path):
            await self.app(scope, receive, send)
            return
        if not canonical(path):
            await _refuse(send, REFUSAL)
            return
        if method == "OPTIONS" or path in OPEN or (method in READS and path in OPEN_READS):
            await self.app(scope, receive, send)
            return
        headers = {k.decode("latin-1").lower(): v.decode("latin-1") for k, v in scope.get("headers", [])}
        who = caller(scope, headers)
        if who is None:
            if path in AGENT_PATHS or (path in AGENT_READS and method in READS):
                await _refuse(send, agent_refusal(), 401, [(b"www-authenticate", b'Bearer realm="formfabric"')])
            else:
                await _refuse(send, REFUSAL)
            return
        await self.app({**scope, CALLER: who}, receive, send)


def require_window(request: Request) -> None:
    if not from_window(request.headers):
        raise HTTPException(status_code=403, detail=REFUSAL)


def require_window_read(request: Request) -> None:
    if not from_window(request.headers, same_origin_read=True) and request.scope.get(CALLER) != "window":
        raise HTTPException(status_code=403, detail=REFUSAL)


async def socket_from_window(ws: WebSocket) -> bool:
    if from_window(ws.headers):
        return True
    if not host_ok(ws.headers):
        return False
    try:
        given = await asyncio.wait_for(ws.receive_text(), timeout=HANDSHAKE_SECONDS)
    except (asyncio.TimeoutError, WebSocketDisconnect, RuntimeError):
        return False
    return key_valid(given)
