import asyncio
import secrets
import time
import unicodedata

from app.core import prefs

INAPP_HEADER = "x-formfabric-inapp"
INAPP_TOKEN = secrets.token_urlsafe(24)
TAB_TOKENS: set[str] = set()


def issue() -> str:
    token = secrets.token_urlsafe(32)
    TAB_TOKENS.add(token)
    return token


def revoke(token: str | None) -> None:
    TAB_TOKENS.discard(token or "")


def is_inapp(given: str | None) -> bool:
    if not isinstance(given, str) or not given:
        return False
    raw = given.encode("utf-8")
    return any(secrets.compare_digest(raw, t.encode("utf-8")) for t in [INAPP_TOKEN, *TAB_TOKENS])


LIVE_SECONDS = 4.0
DECLINE_SECONDS = 120.0
ASK_SECONDS = 90.0
WAITING_MAX = 4
NAME_MAX = 60
CHOICES = ("deny", "once", "always")
NO_ALWAYS = frozenset({"library_set_roots", "link_start", "component_save", "library_add", "library_remove", "sim_settings", "view_units"})
SWITCHED_OFF = "Agents are switched off in formfabric (Preferences, Plugins, Allow outside agents), the agent dock's tabs and Chat included. Ask the person to switch that on, then retry."
NO_WINDOW = "The formfabric window is not open, so nobody can approve this call and it was not made. Read-only tools still work. Ask the person to open formfabric, then retry."
BUSY = "Four questions are already waiting in the formfabric window. Wait for the person to answer them, then retry."
NO_ANSWER = "Nobody answered the question in the formfabric window within 90 seconds, so the call was not made. Ask the person to check the window, then retry."
CANCELLED = "The question was cancelled before anyone answered it in the formfabric window, so the call was not made. Ask the person to check the window, then retry."
DECLINED = "The person declined {tool} in the formfabric window. Do not retry unless they ask you to."

_last_poll = 0.0
ALWAYS_TOOLS: set[str] = set()
_declined: dict[str, float] = {}
_queue: list[dict] = []


def seen() -> None:
    global _last_poll
    _last_poll = time.monotonic()


def window_live() -> bool:
    return time.monotonic() - _last_poll <= LIVE_SECONDS


def shown_name(name) -> str:
    text = unicodedata.normalize("NFKC", name if isinstance(name, str) else "")
    out = "".join(c if unicodedata.category(c) not in ("Cc", "Cf", "Zl", "Zp", "Co", "Cs", "Cn") else f"\\u{ord(c):04x}" for c in text).strip()
    return out[:NAME_MAX] or "unnamed"


def label(name) -> str:
    return f"Outside agent: {shown_name(name)}"


def always_offered(tool: str, paths: bool = False) -> bool:
    return not paths and tool not in NO_ALWAYS


def pending() -> dict | None:
    if not _queue:
        return None
    first = _queue[0]
    return {k: first[k] for k in ("id", "tool", "who", "question", "always", "asked")}


def switched_off() -> str | None:
    return SWITCHED_OFF if prefs.load().get("agentsAllowed") is False else None


def status() -> dict:
    stored = prefs.load()
    now = time.monotonic()
    return {"window": window_live(), "enabled": stored.get("agentsAllowed") is not False, "always": sorted(ALWAYS_TOOLS), "asking": bool(_queue),
            "waiting": len(_queue), "declined": sorted(t for t, until in _declined.items() if until > now), "seal": stored["seal"],
            "sealBroken": stored["sealBroken"], "sealWasBroken": stored["sealWasBroken"]}


def answer(ask_id, choice) -> bool:
    if choice not in CHOICES:
        return False
    for item in list(_queue):
        if item["id"] != ask_id:
            continue
        if choice == "always" and not item["always"]:
            choice = "once"
        item["answer"] = choice
        _queue.remove(item)
        item["event"].set()
        return True
    return False


def reset() -> None:
    ALWAYS_TOOLS.clear()
    _declined.clear()
    for item in list(_queue):
        item["answer"] = "deny"
        item["event"].set()
    _queue.clear()


def _decline_key(tool: str, paths: bool) -> str:
    return f"{tool} outside" if paths else tool


async def permit(tool: str, inapp: bool = False, question: str = "", paths: bool = False, who: str = "") -> str | None:
    key = _decline_key(tool, paths)
    if _declined.get(key, 0.0) > time.monotonic():
        return DECLINED.format(tool=tool) + " It was declined less than two minutes ago."
    if not paths and (inapp or (tool in ALWAYS_TOOLS and always_offered(tool, paths))):
        return None
    if not window_live():
        return NO_WINDOW
    if len(_queue) >= WAITING_MAX:
        return BUSY
    item = {"id": secrets.token_urlsafe(9), "tool": tool, "who": "In-app agent" if inapp else label(who), "question": question,
            "always": always_offered(tool, paths), "asked": time.time(), "event": asyncio.Event(), "answer": None}
    _queue.append(item)
    try:
        await asyncio.wait_for(item["event"].wait(), ASK_SECONDS)
    except asyncio.TimeoutError:
        if item in _queue:
            _queue.remove(item)
        return NO_ANSWER
    except asyncio.CancelledError:
        if item in _queue:
            _queue.remove(item)
        return CANCELLED
    if item["answer"] == "always":
        ALWAYS_TOOLS.add(tool)
    if item["answer"] in ("once", "always"):
        return None
    _declined[key] = time.monotonic() + DECLINE_SECONDS
    return DECLINED.format(tool=tool)
