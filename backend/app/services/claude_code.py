import json
import os
import secrets
import threading
import time
from pathlib import Path

from app.core import config, prefs, seal
from app.services import agent_lookup, agents, terminal
from app.services.commands import CommandError, command

KEEP_ENV = {"CLAUDE_CODE_OAUTH_TOKEN", "CLAUDE_CODE_USE_BEDROCK", "CLAUDE_CODE_USE_VERTEX", "CLAUDE_CONFIG_DIR"}
OVERRIDES = {"claude": "FFB_CLAUDE_BIN", "codex": "FFB_CODEX_BIN", "cursor": "FFB_CURSOR_BIN", "antigravity": "FFB_ANTIGRAVITY_BIN", "grok": "FFB_GROK_BIN",
             "opencode": "FFB_OPENCODE_BIN", "ollama": "FFB_OLLAMA_BIN"}
OTHERWISE = "give its path in the Agents settings"
INSTALL = "Claude Code is not installed: install it from https://claude.com/claude-code, run claude once in a terminal to sign in, then open it here again"
NOTE = ("You are Claude Code running in the terminal dock inside formfabric, the garment pattern and 3D drape app open on this computer. "
        "Work with the formfabric MCP server's tools: start with pattern_get for the panels and their outlines, and system_capabilities for what the engine can do. "
        "The tools act on the garment open in the window, the person sees every change happen, "
        "and each change is one undo step.")
TOKEN_ENV = "FFB_INAPP_TOKEN"
BESIDE = ".formfabric-tab"
PASTE = ("\x1b[200~", "\x1b[201~")
FILES: dict[str, list[Path]] = {}
_cache: dict = {"at": 0.0, "value": None}


def child_env(path: str | None = None) -> dict:
    return agent_lookup.child_env(path, terminal.base_env(), keep=KEEP_ENV)


def _pref(key: str) -> str:
    value = prefs.load().get(key)
    return value.strip() if isinstance(value, str) else ""


def _runnable(path: str) -> bool:
    return agent_lookup.runnable(path)


def located(program: str = "claude", fresh: bool = False) -> agent_lookup.Found:
    setting = _pref("claudeBin") if program == "claude" else None
    found = agent_lookup.find(program, setting, (OVERRIDES[program],), env=terminal.base_env(), fresh=fresh)
    return agent_lookup.check(found, child_env(found.path) if found.path else None, fresh=fresh)


def cli() -> str | None:
    found = located("claude")
    return found.path if found.state == "runs" else None


def info(fresh: bool = False) -> dict:
    if not fresh and _cache["value"] is not None and time.time() - _cache["at"] < 60:
        return _cache["value"]
    found = located("claude", fresh)
    _cache["value"], _cache["at"] = agent_lookup.answer(found, agent_lookup.install("claude"), OTHERWISE), time.time()
    return _cache["value"]


def mcp_config() -> str:
    return json.dumps({"mcpServers": {"formfabric": {"type": "http", "url": config.engine_url() + "/api/mcp", "headers": {agents.INAPP_HEADER: "${" + TOKEN_ENV + "}"}}}})


def workdir() -> Path:
    raw = _pref("claudeFolder") or os.environ.get("FFB_AGENT_DIR", "").strip()
    folder = Path(raw).expanduser() if raw else config.data_dir() / "Agent"
    try:
        folder.mkdir(parents=True, exist_ok=True)
    except OSError as e:
        raise CommandError(f"Claude Code cannot start in {folder}: {e.strerror or e}; choose another folder in the Agents settings", 400) from None
    return folder


def _private_file(path: Path, text: str) -> Path:
    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w", encoding="utf-8") as fh:
        fh.write(text)
    return path


def private_file(key: str, stem: str, text: str) -> str:
    folder = config.data_dir() / "AgentTokens"
    folder.mkdir(mode=0o700, parents=True, exist_ok=True)
    path = _private_file(folder / f"{stem}-{secrets.token_hex(8)}{'.json' if stem == 'mcp' else '.txt'}", text)
    FILES.setdefault(key, []).append(path)
    return str(path)


def forget(key: str) -> None:
    for gone in FILES.pop(key, []):
        try:
            gone.unlink()
            if gone.parent.name == BESIDE:
                gone.parent.rmdir()
        except OSError:
            pass


def spaced(word: str) -> bool:
    return any(c in word for c in " \t")


def plain(path: str) -> str:
    return agent_lookup.short_name(path) if spaced(path) else path


def beside(folder: Path, key: str, *paths: str) -> list[str]:
    home = folder / BESIDE
    home.mkdir(mode=0o700, exist_ok=True)
    out = []
    for path in paths:
        source = Path(path)
        copy = _private_file(home / f"{secrets.token_hex(8)}{source.suffix}", source.read_text(encoding="utf-8"))
        FILES.setdefault(key, []).append(copy)
        out.append(os.path.join(BESIDE, copy.name))
    return out


def windows_words(path: str, key: str, token: str, folder: Path, note: str = NOTE) -> tuple[str, str, str]:
    body = json.loads(mcp_config())
    body["mcpServers"]["formfabric"]["headers"][agents.INAPP_HEADER] = token
    mcp_file, note_file = private_file(key, "mcp", json.dumps(body)), private_file(key, "note", note)
    path, mcp_file, note_file = plain(path), plain(mcp_file), plain(note_file)
    if spaced(mcp_file) or spaced(note_file):
        mcp_file, note_file = beside(folder, key, mcp_file, note_file)
    return path, mcp_file, note_file


def type_when_ready(session: terminal.Session, text: str, limit: float = 45.0) -> None:
    def wait() -> None:
        started, seen, still = time.time(), "", 0.0
        while session.alive and time.time() - started < limit:
            time.sleep(0.3)
            now = session.scrollback()[-2000:]
            still = still + 0.3 if now and now == seen else 0.0
            seen = now
            if still >= 1.5:
                terminal.write(session.id, PASTE[0] + text + PASTE[1] + "\r")
                return
    threading.Thread(target=wait, name=f"first-message-{session.id}", daemon=True).start()


def argv(path: str, prompt: str | None, resume: str | None = None, env: dict | None = None, mcp: str | None = None, note: str | None = None) -> list[str]:
    cmd = [path, "--mcp-config", mcp or mcp_config(), "--allowedTools", "mcp__formfabric"] + (["--append-system-prompt-file", note] if note else ["--append-system-prompt", NOTE])
    if resume:
        cmd += ["--resume", resume]
    if prompt:
        cmd.append(prompt)
    return agent_lookup.start_argv(cmd, env)


def launch(path: str, prompt: str | None, resume: str | None, env: dict, token: str, folder: Path) -> tuple[list[str], str | None]:
    try:
        return argv(path, prompt, resume, env), None
    except agent_lookup.CommandLineRefused:
        if not agent_lookup.windows():
            raise
    path, mcp, note = windows_words(path, token, token, folder)
    try:
        return argv(path, prompt, resume, env, mcp, note), None
    except agent_lookup.CommandLineRefused:
        if not prompt:
            raise
    return argv(path, None, resume, env, mcp, note), prompt


@command("claudecode.status", "Claude Code",
         description="Whether the Claude Code CLI is installed (its path and version), the folder it starts in, and the terminal tab it runs in when open.")
def status() -> dict:
    tab = next((s.describe() for s in terminal.SESSIONS.values() if s.kind == "claude"), None)
    chosen = _pref("claudeBin")
    note = f"{chosen} is not a program formfabric can run, so it uses the one found on this computer" if chosen and not _runnable(chosen) else ""
    return info(fresh=True) | {"folder": str(workdir()), "terminal": tab, "binNote": note, "firstMessage": _pref("claudeFirstMessage")}


@command("claudecode.open", "Open Claude Code", {"prompt": {"type": "string", "description": "a first message to start the session with"},
                                                  "cols": {"type": "integer"}, "rows": {"type": "integer"}, "fresh": {"type": "boolean"},
                                                  "resume": {"type": "string", "description": "a Claude Code session id to continue, such as the Chat tab's"}},
         description="Starts the person's own Claude Code sign-in in a terminal tab of formfabric's dock, connected to formfabric's MCP tools without the outside-agent prompt. Reuses the running tab unless fresh is true or resume names a conversation to continue. The window only.")
def open_(prompt: str | None = None, cols: int | None = None, rows: int | None = None, fresh: bool | None = None, resume: str | None = None) -> dict:
    running = next((s for s in terminal.SESSIONS.values() if s.kind == "claude" and s.alive), None)
    if running is not None and not fresh and not resume:
        if prompt:
            terminal.write(running.id, prompt + "\r")
        return running.describe()
    found = info()
    if not found["installed"]:
        found = info(fresh=True)
    if not found["installed"]:
        raise CommandError(found.get("said") or INSTALL, 400)
    prompt = prompt or _pref("claudeFirstMessage") or None
    env = child_env(found["path"])
    token = agents.issue()
    try:
        folder = workdir()
        command_line, later = launch(found["path"], prompt, resume, env, token, folder)
        session = terminal.open_session(str(folder), cols or 100, rows or 30, "Claude Code (from Chat)" if resume else "Claude Code",
                                        command_line, env | {TOKEN_ENV: token}, "claude")
    except BaseException as exc:
        agents.revoke(token)
        forget(token)
        if isinstance(exc, agent_lookup.CommandLineRefused):
            raise CommandError(str(exc), 400) from None
        raise
    session.on_close.append(lambda: agents.revoke(token))
    session.on_close.append(lambda: forget(token))
    if later:
        type_when_ready(session, later)
    return session.describe()


@command("agents.prefs", "Agent Settings", {"claudeFolder": {"type": "string"}, "claudeBin": {"type": "string"}, "claudeFirstMessage": {"type": "string"}, "agentsAllowed": {"type": "boolean"},
                                             "agentFolders": {"type": "array", "items": {"type": "string"}, "maxItems": 50}},
         description="Reads, or changes when values are given, the folder Claude Code starts in, the Claude Code program to run, a first message for new sessions, whether outside agents may run commands and the extra folders agents may read and write without asking. The window only.")
def agent_prefs(claudeFolder: str | None = None, claudeBin: str | None = None, claudeFirstMessage: str | None = None, agentsAllowed: bool | None = None, agentFolders: list | None = None) -> dict:
    changes = {k: v for k, v in {"claudeFolder": claudeFolder, "claudeBin": claudeBin, "claudeFirstMessage": claudeFirstMessage, "agentsAllowed": agentsAllowed, "agentFolders": agentFolders}.items() if v is not None}
    current = prefs.update(changes) if changes else prefs.load()
    if agentsAllowed is False:
        agents.reset()
    _cache["value"] = None
    return {k: current[k] for k in (*prefs.DEFAULTS, *seal.REPORTS)}
