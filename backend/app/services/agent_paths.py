import os
import posixpath
import re
import shutil
import stat
import sys
import tempfile
from dataclasses import dataclass, field, replace
from pathlib import Path

from app.core import config, prefs

AGENT_FOLDER = "Agent"
STAGE_FOLDER = ".agent-io"
SETTING = "agentFolders"
FOLDERS_MAX = 50
NOFOLLOW = getattr(os, "O_NOFOLLOW_ANY", 0) or getattr(os, "O_NOFOLLOW", 0)
DIRECTORY = getattr(os, "O_DIRECTORY", 0)
CLOEXEC = getattr(os, "O_CLOEXEC", 0)
READ_LIMIT = 1024 * 1024 * 1024
READS = {"file.open", "exchange.import_dxf", "fabric.import", "body.import", "trim.import", "motion.import", "motion.takes"}
WRITES = {"file.save", "exchange.export_dxf", "fabric.export", "export.run", "gameready.run", "schematic.export", "capture.write", "bake.run"}
WINDOW_ONLY = {
    "link.start": "link_start keeps writing into a folder after the call, so only the person can start it, in the formfabric window.",
    "library.set_roots": "library_set_roots stores folders for later use, so only the person can set them, in the formfabric window.",
    "component.save": "component_save with a path is for the formfabric window; leave path out and it saves into the first library folder.",
}
OPTIONAL_PATH = {"component.save": "path"}
MARK = "x-ffb-path"
FILE, FOLDER, REF, LIBRARY = "file", "folder", "ref", "library"
REFS_FOLDER = ".agent-refs"
PLAIN_NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._ -]{0,199}")
LIBRARY_ID = re.compile(r"[a-z]{1,20}/[a-z0-9_-]{1,80}")
STORED_WRITES = {"library.add", "library.remove", "component.save"}
STORED_NOTE = "Writes into the library folders"


class Refused(PermissionError):
    pass


@dataclass
class Plan:
    command: str
    args: dict
    reads: list[tuple[str, str, tuple[int, ...]]] = field(default_factory=list)
    writes: list[tuple[str, str, tuple[int, int]]] = field(default_factory=list)
    refs: list[tuple[str, str, tuple[int, ...]]] = field(default_factory=list)
    outside: list[str] = field(default_factory=list)


@dataclass
class Staged:
    plan: Plan
    stage: Path
    reply: dict
    files: list[tuple[Path, str, str, tuple[int, int]]] = field(default_factory=list)
    swaps: list[tuple[str, str]] = field(default_factory=list)

    def finals(self) -> list[str]:
        return [os.path.join(parent, rel) for _, rel, parent, _ in self.files]


def agent_dir() -> Path:
    folder = config.data_dir() / AGENT_FOLDER
    folder.mkdir(parents=True, exist_ok=True)
    if os.name != "nt":
        os.chmod(folder, 0o700)
    return folder


def valid_folders(value) -> list[str]:
    if not isinstance(value, list) or len(value) > FOLDERS_MAX:
        raise ValueError(f"{SETTING} must be a list of at most {FOLDERS_MAX} absolute folder paths")
    for item in value:
        try:
            exact(item, SETTING)
        except Refused as exc:
            raise ValueError(str(exc)) from None
    return list(value)


def granted() -> list[str]:
    extra = prefs.load().get(SETTING)
    named = [x for x in extra if isinstance(x, str) and os.path.isabs(x)] if isinstance(extra, list) else []
    return [os.path.realpath(agent_dir()), *[os.path.realpath(p) for p in named]]


def _identities(folders: list[str]) -> set[tuple[int, int]]:
    found = set()
    for folder in folders:
        try:
            st = os.stat(folder)
        except OSError:
            continue
        found.add((st.st_dev, st.st_ino))
    return found


def inside(real: str, folders: list[str]) -> bool:
    wanted = _identities(folders)
    here = real
    while wanted:
        try:
            st = os.stat(here)
            if (st.st_dev, st.st_ino) in wanted:
                return True
        except OSError:
            pass
        up = os.path.dirname(here)
        if up == here:
            return False
        here = up
    return False


def exact(value, key: str) -> str:
    if not isinstance(value, str) or not value:
        raise Refused(f"{key} must be a non-empty absolute path.")
    if value != value.strip() or any(ord(c) < 32 or ord(c) == 127 for c in value):
        raise Refused(f"{key} must be given exactly, with no leading or trailing spaces or control characters.")
    if not os.path.isabs(value):
        raise Refused(f"{key} must be an absolute path; {value!r} is relative.")
    parts = value.replace("\\", "/").split("/")
    if ".." in parts or "." in parts:
        raise Refused(f"{key} must not contain '..' or '.' parts.")
    if posixpath.normpath(value) != value:
        raise Refused(f"{key} must be a plain absolute path with no doubled or trailing slashes.")
    return value


def _file_ident(st: os.stat_result) -> tuple[int, ...]:
    return st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns


def _check_read(given: str) -> tuple[str, str, tuple[int, ...]]:
    if os.path.islink(given):
        raise Refused(f"{given} is a link; formfabric does not follow a link for an agent. Give the real path.")
    real = os.path.realpath(given)
    try:
        st = os.stat(real)
    except OSError:
        raise Refused(f"{given} does not exist.") from None
    if not stat.S_ISREG(st.st_mode):
        raise Refused(f"{given} is not a regular file.")
    if st.st_nlink > 1:
        raise Refused(f"{given} has other names (a hard link), so agents may not read it. Copy it into the Agent folder instead.")
    return given, real, _file_ident(st)


def _check_write(given: str) -> tuple[str, str, tuple[int, int]]:
    folder = os.path.dirname(given)
    if not os.path.isdir(folder):
        raise Refused(f"The folder of {given} does not exist.")
    parent = os.path.realpath(folder)
    real = os.path.join(parent, os.path.basename(given))
    if os.path.lexists(given) or os.path.lexists(real):
        raise Refused(f"{given} already exists. formfabric never replaces a file for an agent; choose a new name.")
    st = os.stat(parent)
    return given, real, (st.st_dev, st.st_ino)


def window_only(command: str, args: dict) -> str | None:
    if command not in WINDOW_ONLY or (command in OPTIONAL_PATH and OPTIONAL_PATH[command] not in args):
        return None
    return WINDOW_ONLY[command]


def _given(args: dict, at: tuple[str, ...]) -> list:
    here = args
    for key in at:
        if not isinstance(here, dict) or key not in here:
            return []
        here = here[key]
    if here is None:
        return []
    return here if isinstance(here, list) else [here]


def _named(value, key: str, kind: str) -> bool:
    """True for an absolute path the read gate must check; False for a plain name or library id the engine resolves itself."""
    if not isinstance(value, str):
        raise Refused(f"{key} must be text.")
    if kind == LIBRARY:
        if LIBRARY_ID.fullmatch(value):
            return False
        raise Refused(f"{key} must be a library id such as component/sleeve-l; agents may not name a component file by path.")
    if os.path.isabs(value):
        return True
    if PLAIN_NAME.fullmatch(value) and ".." not in value:
        return False
    raise Refused(f"{key} must be a plain name (no /, \\, :, ~ or ..) or a plain absolute path.")


def plan(command: str, args: dict, keys_of: dict[tuple[str, ...], str]) -> Plan:
    refused = window_only(command, args)
    if refused:
        raise Refused(refused)
    found = [(at, kind, value) for at, kind in keys_of.items() for value in _given(args, at)]
    if any(kind not in (REF, LIBRARY) for _, kind, _ in found) and command not in READS | WRITES:
        raise Refused(f"{command} takes a path that formfabric does not check for agents, so agents may not use it.")
    out = Plan(command, dict(args))
    folders = granted()
    data = os.path.realpath(config.data_dir())
    for at, kind, value in found:
        key = ".".join(at)
        if kind in (REF, LIBRARY) and not _named(value, key, kind):
            continue
        given = exact(value, key)
        if kind == REF or command in READS:
            entry = _check_read(given)
            (out.refs if kind == REF else out.reads).append(entry)
            where = entry[1]
        else:
            entry = _check_write(given)
            out.writes.append(entry)
            where = os.path.dirname(entry[1])
        if inside(entry[1], [data]) and not inside(entry[1], folders[:1]):
            raise Refused(f"{given} is in formfabric's own data folder, which agents may not read or write; use its Agent folder.")
        if not inside(where, folders):
            out.outside.append(entry[1])
    return out


def _new_stage() -> Path:
    root = config.data_dir() / STAGE_FOLDER
    root.mkdir(parents=True, exist_ok=True)
    if os.name != "nt":
        os.chmod(root, 0o700)
    return Path(tempfile.mkdtemp(dir=root))


def _fd_path(fd: int) -> str | None:
    if sys.platform == "darwin":
        import fcntl

        try:
            return fcntl.fcntl(fd, fcntl.F_GETPATH, b"\0" * 1024).rstrip(b"\0").decode("utf-8", "surrogateescape")
        except OSError:
            return None
    try:
        return os.readlink(f"/proc/self/fd/{fd}")
    except OSError:
        return None


def _open_checked(real: str, ident: tuple[int, ...]) -> int:
    fd = os.open(real, os.O_RDONLY | NOFOLLOW | CLOEXEC)
    st = os.fstat(fd)
    where = _fd_path(fd)
    same = where is None or os.path.realpath(where) == real
    if not stat.S_ISREG(st.st_mode) or st.st_nlink > 1 or _file_ident(st) != ident or st.st_size > READ_LIMIT or not same:
        os.close(fd)
        raise Refused(f"{real} changed after it was checked; formfabric did not read it.")
    return fd


def _copy_in(real: str, ident: tuple[int, ...], target: Path) -> None:
    fd = _open_checked(real, ident)
    try:
        out = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL | NOFOLLOW | CLOEXEC, 0o600)
        try:
            while chunk := os.read(fd, 1 << 20):
                os.write(out, chunk)
        finally:
            os.close(out)
    finally:
        os.close(fd)


def _open_parent(parent: str, ident: tuple[int, int]) -> int:
    fd = os.open(parent, os.O_RDONLY | DIRECTORY | NOFOLLOW | CLOEXEC)
    st = os.fstat(fd)
    if not stat.S_ISDIR(st.st_mode) or (st.st_dev, st.st_ino) != ident:
        os.close(fd)
        raise Refused(f"{parent} changed after it was checked; formfabric wrote nothing there.")
    return fd


def _staged_files(box: Path) -> list[str]:
    found = []
    for root, _dirs, names in os.walk(box):
        for name in names:
            full = Path(root) / name
            if stat.S_ISREG(os.lstat(full).st_mode):
                found.append(str(full.relative_to(box)))
    return sorted(found)


def _swap(value, swaps: list[tuple[str, str]]):
    if isinstance(value, str):
        for old, new in swaps:
            value = value.replace(old, new)
        return value
    if isinstance(value, list):
        return [_swap(v, swaps) for v in value]
    if isinstance(value, dict):
        return {k: _swap(v, swaps) for k, v in value.items()}
    return value


def _replace_arg(value, given: str, staged: str):
    if isinstance(value, dict):
        return {k: _replace_arg(v, given, staged) for k, v in value.items()}
    if isinstance(value, list):
        return [_replace_arg(v, given, staged) for v in value]
    return staged if value == given else value


def keep_refs(p: Plan) -> Plan:
    """Copy each checked reference into formfabric's own folder and point the arguments at the copy, so the engine never opens the agent's path."""
    if not p.refs:
        return p
    root = config.data_dir() / REFS_FOLDER
    root.mkdir(parents=True, exist_ok=True)
    if os.name != "nt":
        os.chmod(root, 0o700)
    root = Path(os.path.realpath(root))
    args = p.args
    for given, real, ident in p.refs:
        target = Path(tempfile.mkdtemp(dir=root)) / os.path.basename(given)
        _copy_in(real, ident, target)
        args = _replace_arg(args, given, str(target))
    return replace(p, args=args, refs=[])


def stage_run(p: Plan, dispatch) -> Staged:
    """Copy checked inputs into a private stage, run the command there, and list what it wrote. Nothing outside the stage changes."""
    stage = _new_stage()
    out = Staged(p, stage, {})
    args = dict(p.args)
    try:
        for given, real, ident in p.reads:
            target = stage / f"in{len(out.swaps)}" / os.path.basename(given)
            target.parent.mkdir()
            _copy_in(real, ident, target)
            args = _replace_arg(args, given, str(target))
            out.swaps.append((str(target), given))
        boxes = []
        for given, real, ident in p.writes:
            box = stage / f"out{len(boxes)}"
            box.mkdir()
            args = _replace_arg(args, given, str(box / os.path.basename(given)))
            out.swaps.append((str(box), os.path.dirname(given)))
            boxes.append((box, os.path.dirname(real), ident))
        out.reply = dispatch(p.command, args)
        if out.reply.get("ok"):
            for box, parent, ident in boxes:
                out.files += [(box, rel, parent, ident) for rel in _staged_files(box)]
            taken = [f for f in out.finals() if os.path.lexists(f)]
            if taken:
                raise Refused(f"{', '.join(taken)} already exists. formfabric never replaces a file for an agent; choose a new name.")
    except BaseException:
        discard(out)
        raise
    return out


def _publish_one(box: Path, rel: str, parent_fd: int) -> None:
    parts = rel.split(os.sep)
    fds = [parent_fd]
    try:
        for part in parts[:-1]:
            try:
                os.mkdir(part, 0o755, dir_fd=fds[-1])
            except FileExistsError:
                pass
            fds.append(os.open(part, os.O_RDONLY | DIRECTORY | NOFOLLOW | CLOEXEC, dir_fd=fds[-1]))
        out = os.open(parts[-1], os.O_WRONLY | os.O_CREAT | os.O_EXCL | NOFOLLOW | CLOEXEC, 0o644, dir_fd=fds[-1])
        try:
            with open(box / rel, "rb") as handle:
                while chunk := handle.read(1 << 20):
                    os.write(out, chunk)
        finally:
            os.close(out)
    finally:
        for fd in fds[1:]:
            os.close(fd)


def publish(s: Staged) -> dict:
    """Move what the command wrote out of the stage, creating each final file new (never replacing one)."""
    made: list[str] = []
    try:
        for box, rel, parent, ident in s.files:
            fd = _open_parent(parent, ident)
            try:
                _publish_one(box, rel, fd)
            except FileExistsError:
                return {"ok": False, "error": {"code": "exists", "message": f"{os.path.join(parent, rel)} appeared while the person was asked; formfabric replaced nothing. Already written: {', '.join(made) or 'nothing'}."}}
            finally:
                os.close(fd)
            made.append(os.path.join(parent, rel))
        return {**s.reply, "result": _swap(s.reply.get("result"), s.swaps)}
    finally:
        discard(s)


def finish_read(s: Staged) -> dict:
    try:
        return _swap(s.reply, s.swaps)
    finally:
        discard(s)


def discard(s: Staged) -> None:
    shutil.rmtree(s.stage, ignore_errors=True)
