import asyncio
import json

from fastapi import APIRouter, Body, Depends, HTTPException

from app.core.window_guard import require_window, require_window_read
from app.services import keys, mcp_tools, providers

router = APIRouter(tags=["providers"])
STEPS = 12
LIST_LIMIT = 400
SYSTEM = ("You are the Model Assistant inside FormFabric, a garment pattern and cloth simulation app. Change the open garment only "
          "through run_command, which runs one of FormFabric's own commands (the same ones its menus and agents use); every change "
          "undoes in one step. Find commands with list_commands and read one with describe_command before you run it. Lengths are in "
          "millimetres. Answer in short, plain sentences and say what you changed.")
TOOLS = [
    {"name": "list_commands", "description": "Lists FormFabric's commands: name, title and group. Give group to list one group only.",
     "schema": {"type": "object", "properties": {"group": {"type": "string"}}, "additionalProperties": False}},
    {"name": "describe_command", "description": "Describes one command: what it does and the arguments it takes, as JSON Schema.",
     "schema": {"type": "object", "properties": {"name": {"type": "string"}}, "required": ["name"], "additionalProperties": False}},
    {"name": "run_command", "description": "Runs one command with its arguments and returns its result.",
     "schema": {"type": "object", "properties": {"name": {"type": "string"}, "args": {"type": "object"}}, "required": ["name"], "additionalProperties": False}},
]


def _view() -> dict:
    data = providers.load()
    return {"providers": data, "assistant": providers.assistant(), "keys": providers.key_views(data), "keys_note": keys.note(),
            "presets": [{"id": p.id, "name": p.name, "base_url": p.base_url, "local": p.local} for p in providers.PRESETS]}


@router.get("/providers", dependencies=[Depends(require_window_read)])
def read() -> dict:
    return _view()


@router.put("/providers", dependencies=[Depends(require_window)])
def write(body: dict = Body(...)) -> dict:
    try:
        providers.save(providers.normalised(body["providers"]) if "providers" in body else None,
                       bool(body["assistant"].get("enabled")) if isinstance(body.get("assistant"), dict) else None)
    except (providers.ProviderError, ValueError) as exc:
        raise HTTPException(400, str(exc)) from None
    return _view()


@router.post("/providers/key", dependencies=[Depends(require_window)])
async def set_key(body: dict = Body(...)) -> dict:
    pid = str(body.get("id") or "")
    if not providers.find(providers.load(), pid):
        raise HTTPException(404, "no such provider")
    try:
        if body.get("key"):
            await asyncio.to_thread(providers.key_set, pid, str(body["key"]))
        else:
            await asyncio.to_thread(providers.key_clear, pid)
    except (providers.ProviderError, OSError) as exc:
        raise HTTPException(400, str(exc)) from None
    return _view()


@router.get("/providers/models", dependencies=[Depends(require_window_read)])
async def list_models(id: str) -> dict:
    p = providers.find(providers.load(), id)
    if p is None:
        raise HTTPException(404, "no such provider")
    try:
        return {"models": await asyncio.to_thread(providers.models, p)}
    except providers.ProviderError as exc:
        raise HTTPException(502, str(exc)) from None


def _listing(group: str | None) -> list[dict]:
    from app.services import engine

    rows = engine.catalogue()["commands"] if engine.available() else []
    want = (group or "").lower()
    out = [{"name": c["name"], "title": c["label"], "group": c.get("group", "")} for c in rows if not want or str(c.get("group", "")).lower() == want]
    if not want or want == "assist":
        out += [{"name": t["name"], "title": t["title"], "group": "assist"} for t in mcp_tools.assist.tools()]
    return out[:LIST_LIMIT]


async def _use(name: str, args: dict) -> tuple[str, bool]:
    from app.routers import mcp

    if name == "list_commands":
        return json.dumps(_listing(str(args.get("group") or "") or None)), True
    tool = next((t for t in mcp_tools.tools() if t["name"] == str(args.get("name") or "")), None)
    if tool is None:
        return f"No command called {args.get('name')!r}; use list_commands to find one.", False
    if name == "describe_command":
        return json.dumps({"name": tool["name"], "title": tool["title"], "description": tool["description"], "arguments": tool["inputSchema"]}), True
    if name == "run_command":
        given = args.get("args") if isinstance(args.get("args"), dict) else {}
        result = await mcp.call_tool(tool["name"], given, inapp=True, who="Model Assistant")
        parts = [c.get("text", "") if c.get("type") == "text" else f"[{c.get('type')}]" for c in result.get("content") or [] if isinstance(c, dict)]
        return ("Error: " if result.get("isError") else "") + "\n".join(parts)[:20000], not result.get("isError")
    return f"No tool called {name}.", False


@router.post("/assistant", dependencies=[Depends(require_window)])
async def ask(body: dict = Body(...)) -> dict:
    question = str(body.get("question") or "").strip()
    if not question:
        raise HTTPException(400, "ask a question")
    if not providers.assistant()["enabled"]:
        raise HTTPException(409, "The Model Assistant is off. Turn it on in Preferences, Providers.")
    p = providers.find(providers.load())
    done: list[dict] = []
    try:
        talk = providers.Conversation(p, SYSTEM, question[:8000], TOOLS)
        for _ in range(STEPS):
            text, calls = await asyncio.to_thread(talk.step)
            if not calls:
                return {"text": text, "steps": done, "provider": p["name"], "model": p["model"]}
            results = []
            for call in calls:
                said, ok = await _use(call["name"], call["args"])
                done.append({"tool": call["name"], "command": str(call["args"].get("name") or ""), "ok": ok})
                results.append((call, said))
            talk.answer(results)
    except providers.ProviderError as exc:
        raise HTTPException(502, str(exc)) from None
    return {"text": "Stopped after the most steps one question may take; ask again to go on.", "steps": done, "provider": p["name"], "model": p["model"]}
