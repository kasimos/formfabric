import asyncio
import json
import math
import unicodedata
from pathlib import Path

from app.services import agent_paths, agents, assist, engine

INSTRUCTIONS = (
    "formfabric is a garment pattern and 3D drape app running on this computer; these tools change the garment its engine holds, "
    "which the formfabric window shows live when it is open. Start with pattern_get for the panels and "
    "system_capabilities for what this build can do. Units are millimetres, x to the right and y up in the pattern plane. "
    "Every change is one undoable step (history_undo). Read-only tools always answer; a tool that changes the garment first asks the "
    "person in the open formfabric window (deny, once, or always for that tool), and is refused when no window is open or the person declines. "
    "Files: give full absolute paths. Agents read and write inside formfabric's Agent folder (in its data folder) and the folders the person "
    "granted; any other path is asked about every time, and a file that already exists is never replaced. "
    "The assist_ tools are the formfabric assistant: sizes in 13 size systems, fabric advice, and sewing plans for 52 garments; "
    "they only answer, change nothing, and work even when the engine is not built. "
    "Over HTTP, GET /api/mcp/status with the same Authorization header reports whether the window is live and whether a consent question is waiting or declined."
)
HINTS = ("readOnlyHint", "destructiveHint", "idempotentHint", "openWorldHint")
ASK_ARGS_MAX = 20_000
HIDDEN = ("Cc", "Cf", "Zl", "Zp", "Co", "Cs", "Cn")
SECRET_KEYS = ("token", "password", "secret", "api_key", "apikey")
SNAPSHOT = Path(__file__).resolve().parents[3] / "python" / "formfabric" / "catalogue.json"
READ_WHEN_EMPTY = frozenset({"sim.settings", "view.units"})


class ToolContractError(RuntimeError):
    pass


def checked(tool: dict) -> dict:
    name, title, hints = tool.get("name"), tool.get("title"), tool.get("annotations") or {}
    if not isinstance(title, str) or not title.strip() or title == name:
        raise ToolContractError(f"{name} has no real title")
    if any(not isinstance(hints.get(h), bool) for h in HINTS):
        raise ToolContractError(f"{name} must declare all four hints as booleans")
    if hints["readOnlyHint"] and hints["destructiveHint"]:
        raise ToolContractError(f"{name} cannot be both read-only and destructive")
    schema = dict(tool.get("inputSchema") or {"type": "object", "properties": {}})
    schema["additionalProperties"] = False
    return {**tool, "inputSchema": schema, "annotations": {**{h: hints[h] for h in HINTS}, "title": title}}


def _snapshot() -> list[dict]:
    try:
        return json.loads(SNAPSHOT.read_text(encoding="utf-8"))["commands"]
    except (OSError, ValueError, KeyError):
        return []


def tools() -> list[dict]:
    commands = engine.catalogue()["commands"] if engine.available() else _snapshot()
    listed = [
        {"name": c["name"], "title": c["label"], "description": c["description"], "inputSchema": c["inputSchema"], "annotations": c["annotations"]}
        for c in commands
    ]
    return [checked(t) for t in listed + assist.tools()]


def needs_engine(name) -> bool:
    return name not in assist.NAMES


def read_only(name: str) -> bool:
    return name in assist.NAMES or engine.read_only(name)


def command_of(name: str) -> str:
    if name in assist.NAMES:
        return name
    if not engine.available():
        return next((c["id"] for c in _snapshot() if c.get("name") == name), name)
    return engine._meta().get(name, (name, None))[0]


def dispatch(name: str, args: dict) -> dict:
    return assist.dispatch(name, args) if name in assist.NAMES else engine.dispatch(name, args)


def text(payload: dict, error: bool = False) -> dict:
    out = {"content": [{"type": "text", "text": json.dumps(payload)}], "structuredContent": payload}
    if error:
        out["isError"] = True
    return out


def refusal(message: str) -> dict:
    return {"content": [{"type": "text", "text": message}], "structuredContent": {"error": "refused", "message": message}, "isError": True}


def result_of(reply: dict) -> dict:
    if reply.get("ok"):
        result = reply["result"]
        if isinstance(result, dict) and "png_base64" in result:
            facts = {k: v for k, v in result.items() if k != "png_base64"}
            return {"content": [{"type": "image", "data": result["png_base64"], "mimeType": result.get("mime", "image/png")}, {"type": "text", "text": json.dumps(facts)}], "structuredContent": facts}
        return text(result if isinstance(result, dict) else {"value": result})
    error = reply.get("error") or {}
    return text({"error": error.get("code"), "message": error.get("message")}, error=True)


def _types(spec: dict) -> list[str]:
    kind = spec.get("type")
    return [kind] if isinstance(kind, str) else [k for k in kind if isinstance(k, str)] if isinstance(kind, list) else []


def _number_text(value) -> float | None:
    if not isinstance(value, str):
        return None
    try:
        x = float(value.strip())
    except ValueError:
        return None
    return x if math.isfinite(x) else None


def _type_ok(types: list[str], value) -> bool:
    if not types:
        return True
    for t in types:
        if t == "string" and isinstance(value, str):
            return True
        if t == "boolean" and (isinstance(value, bool) or value in ("true", "false")):
            return True
        if t == "number" and ((isinstance(value, (int, float)) and not isinstance(value, bool)) or _number_text(value) is not None):
            return True
        if t == "integer":
            x = _number_text(value) if isinstance(value, str) else value
            if isinstance(x, (int, float)) and not isinstance(x, bool) and float(x).is_integer():
                return True
        if t == "array" and isinstance(value, list):
            return True
        if t == "object" and isinstance(value, dict):
            return True
        if t == "null" and value is None:
            return True
    return False


def _takes(schema: dict) -> str:
    props = schema.get("properties") or {}
    required = set(schema.get("required") or [])
    if not props:
        return "it takes no arguments"
    return "it takes " + ", ".join(f"{k} ({'/'.join(_types(v)) or 'any'}{', required' if k in required else ''})" for k, v in props.items())


def bad_args(name: str, args: dict, tool: dict) -> str | None:
    schema = tool.get("inputSchema") or {}
    props = schema.get("properties") or {}
    unknown = sorted(k for k in args if k not in props)
    if unknown:
        return f"{name} does not take {', '.join(unknown)}; {_takes(schema)}."
    missing = [k for k in schema.get("required") or [] if k not in args]
    if missing:
        return f"{name} needs {', '.join(missing)}; {_takes(schema)}."
    for key, value in args.items():
        spec = props.get(key) or {}
        if not _type_ok(_types(spec), value):
            return f"{name}: {key} must be {' or '.join(_types(spec))}; {_takes(schema)}."
        options = spec.get("enum")
        if isinstance(options, list) and value not in options:
            return f"{name}: {key} must be one of {', '.join(json.dumps(o) for o in options)}."
    return None


def shown(value, path: bool = False) -> str:
    hidden = HIDDEN + (("Mn",) if path else ())
    return "".join(c if unicodedata.category(c) not in hidden else f"\\u{ord(c):04x}" for c in value)


def _value(key: str, value, path_keys_: dict[tuple[str, ...], str]) -> str:
    if any(s in key.lower() for s in SECRET_KEYS):
        return "(hidden)"
    return shown(value if isinstance(value, str) else json.dumps(value, ensure_ascii=False), any(at[0] == key for at in path_keys_))


def question(name: str, title: str, args: dict, plan: "agent_paths.Plan | None", keys: dict[tuple[str, ...], str], files: list[str] | None = None) -> str:
    parts = [f"{k}={_value(k, v, keys)}" for k, v in args.items()]
    said = f"{shown(title)} (tool {name}" + (f": {', '.join(parts)}" if parts else "") + ")"
    if command_of(name) in agent_paths.STORED_WRITES:
        said += f". {agent_paths.STORED_NOTE}"
    if plan is not None and plan.outside:
        said += ". Outside the agent folders: " + ", ".join(shown(p, True) for p in plan.outside)
    if plan is not None and plan.writes:
        finals = files if files is not None else [real for _, real, _ in plan.writes]
        said += ". Creates: " + ", ".join(shown(f, True) for f in finals)
    return said


def path_keys(name: str, tool: dict, spec: dict | None = None, at: tuple[str, ...] = ()) -> dict[tuple[str, ...], str]:
    """Every argument the engine schema marks as a path, by where it sits in the arguments; the mark, not the key name, decides."""
    found: dict[tuple[str, ...], str] = {}
    for key, inner in ((spec if spec is not None else tool.get("inputSchema") or {}).get("properties") or {}).items():
        if not isinstance(inner, dict):
            continue
        if agent_paths.MARK in inner:
            found[at + (key,)] = inner[agent_paths.MARK]
        found.update(path_keys(name, tool, inner, at + (key,)))
    return found


def _reads_only(name: str, args: dict, tool: dict) -> bool:
    if (tool.get("annotations") or {}).get("readOnlyHint"):
        return True
    return not args and command_of(name) in READ_WHEN_EMPTY


def _asks(tool: dict, plan, name: str, args: dict) -> bool:
    return bool(plan and plan.outside) or not _reads_only(name, args, tool)


async def _asked(ask, name: str, said: str, outside: bool) -> str | None:
    if len(said) > ASK_ARGS_MAX:
        return f"The arguments of this {name} call are too long to show the person in full ({len(said)} characters). Split the work into smaller calls."
    return await ask(name, said, outside) or agents.switched_off()


async def call(name: str, args: dict, tool: dict, ask, who: str = "") -> dict:
    """The one path every agent call takes, over HTTP or stdio. ask(tool, question, outside) returns a refusal or None."""
    problem = bad_args(name, args, tool)
    if problem:
        return refusal(problem)
    off = agents.switched_off()
    if off:
        return refusal(off)
    keys = path_keys(name, tool)
    plan = None
    try:
        only = agent_paths.window_only(command_of(name), args)
        if only:
            return refusal(only)
        if keys:
            plan = agent_paths.plan(command_of(name), args, keys)
    except agent_paths.Refused as exc:
        return refusal(str(exc))
    title = tool.get("title") or name
    outside = bool(plan and plan.outside) or command_of(name) in agent_paths.STORED_WRITES
    if _asks(tool, plan, name, args):
        refused = await _asked(ask, name, question(name, title, args, plan, keys), outside)
        if refused:
            return refusal(refused)
    try:
        plan = plan and await asyncio.to_thread(agent_paths.keep_refs, plan)
    except agent_paths.Refused as exc:
        return refusal(str(exc))
    except OSError as exc:
        return refusal(f"formfabric could not copy the agent's file: {exc.strerror or exc}")
    if plan is None or not (plan.reads or plan.writes):
        return result_of(await asyncio.to_thread(dispatch, name, plan.args if plan else args))
    try:
        staged = await asyncio.to_thread(agent_paths.stage_run, plan, lambda c, a: engine.dispatch(c, a, shown=args))
    except agent_paths.Refused as exc:
        return refusal(str(exc))
    except OSError as exc:
        return refusal(f"formfabric could not do that file work for the agent: {exc.strerror or exc}")
    if not plan.writes or not staged.reply.get("ok"):
        return result_of(agent_paths.finish_read(staged))
    planned = {real for _, real, _ in plan.writes}
    if set(staged.finals()) != planned:
        said = "confirm the files " + question(name, title, args, plan, keys, staged.finals())
        refused = await _asked(ask, name, said, True)
        if refused:
            agent_paths.discard(staged)
            return refusal(refused)
    try:
        return result_of(await asyncio.to_thread(agent_paths.publish, staged))
    except OSError as exc:
        return refusal(f"formfabric could not write the agent's files: {exc.strerror or exc}")
