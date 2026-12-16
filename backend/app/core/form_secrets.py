"""Shared key store for Form apps (CONTRACTS.md C5, rules a to f).

Copy unchanged. The app calls configure() once, then get/set/delete/names.
Order: the OS keychain through keyring; only when no keychain answers, an
AES-GCM sealed file in the data folder whose key file lives in the user
config folder. On Android the caller passes the unwrapped data key and no
key file is written. Values are never logged and os.environ is never changed.
"""

import json
import os
import sys
import threading
from pathlib import Path

__all__ = ["SecretsError", "Store", "configure", "store", "get", "set", "delete", "names", "migrate_plain", "where"]

MAGIC = b"FSS1"
NONCE = 12
KEY_BYTES = 32
FILE_NAME = "secrets.sealed"
KEY_NAME = "secrets.key"
INDEX = ".names"


class SecretsError(Exception):
    """A stored secret or its key cannot be used. The message never holds a value."""


def config_dir(app_id: str) -> Path:
    if sys.platform == "win32":
        base = os.environ.get("APPDATA") or str(Path.home() / "AppData" / "Roaming")
        return Path(base) / f"{app_id}-keys"
    if sys.platform == "darwin":
        return Path.home() / "Library" / "Application Support" / f"{app_id}-keys"
    base = os.environ.get("XDG_CONFIG_HOME") or str(Path.home() / ".config")
    return Path(base) / app_id


def _check_name(name) -> str:
    if not isinstance(name, str) or not name or name.startswith(".") or any(ord(c) < 32 for c in name):
        raise SecretsError("a secret name must be a non-empty string without control characters, not starting with a dot")
    return name


def _keychain():
    try:
        import keyring
        from keyring.backends import fail, null

        found = keyring.get_keyring()
    except Exception:
        return None
    if isinstance(found, (fail.Keyring, null.Keyring)) or getattr(found, "priority", 1) <= 0:
        return None
    return found


def _write_private(path: Path, data: bytes, exclusive: bool = False) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        os.chmod(path.parent, 0o700)
    except OSError:
        pass
    if exclusive:
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, "wb") as f:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        return
    tmp = path.with_name(f".{path.name}.{os.getpid()}.{threading.get_ident()}.tmp")
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        os.replace(tmp, path)
    except BaseException:
        try:
            tmp.unlink()
        except OSError:
            pass
        raise
    try:
        os.chmod(path, 0o600)
    except OSError:
        pass


class Store:
    def __init__(self, app_id: str, data_dir, android_key=None, key_dir=None):
        if not isinstance(app_id, str) or not app_id or any(c in app_id for c in "/\\:"):
            raise SecretsError("the app id must be a plain non-empty name")
        self.app_id = app_id
        self.data_dir = Path(data_dir)
        self.file = self.data_dir / FILE_NAME
        self._aad = b"form-secrets:" + app_id.encode("utf-8")
        self._lock = threading.RLock()
        self._mode = None
        self._kr = None
        self._android = None
        if android_key is not None:
            raw = bytes(android_key)
            if len(raw) != KEY_BYTES:
                raise SecretsError("the Android data key must be 32 bytes")
            self._android = raw
            self._mode = "android"
            self.key_file = None
            return
        self.key_file = Path(key_dir or config_dir(app_id)) / KEY_NAME
        if self.key_file.parent.resolve() == self.data_dir.resolve():
            raise SecretsError("the key folder and the data folder are the same; the key must live apart from the sealed file")

    # where the secrets go
    def mode(self) -> str:
        with self._lock:
            if self._mode is None:
                kr = _keychain()
                if kr is not None:
                    try:
                        kr.get_password(self.app_id, INDEX)
                    except Exception:
                        kr = None
                self._kr = kr
                self._mode = "keychain" if kr is not None else "file"
            return self._mode

    def where(self) -> dict:
        mode = self.mode()
        if mode == "keychain":
            return {"store": "system", "backend": type(self._kr).__name__}
        if mode == "android":
            return {"store": "file", "backend": "encrypted file, its key in the Android Keystore"}
        return {"store": "file", "backend": "encrypted file readable only by you, its key in the user config folder"}

    # sealed file
    def _key(self, create: bool):
        if self._android is not None:
            return self._android
        try:
            raw = self.key_file.read_bytes()
        except FileNotFoundError:
            if not create:
                return None
            if self.file.exists():
                raise SecretsError(f"the key file {self.key_file} is missing, so the sealed secrets in {self.file} cannot be opened; restore the key file or remove the sealed file to start over")
            try:
                _write_private(self.key_file, os.urandom(KEY_BYTES), exclusive=True)
            except FileExistsError:
                pass
            return self._key(False)
        except OSError as err:
            raise SecretsError(f"the key file {self.key_file} cannot be read ({type(err).__name__})") from None
        if len(raw) != KEY_BYTES:
            raise SecretsError(f"the key file {self.key_file} is not a 32-byte key; it was left as it is")
        return raw

    def _read_map(self) -> dict:
        try:
            blob = self.file.read_bytes()
        except FileNotFoundError:
            return {}
        except OSError as err:
            raise SecretsError(f"the sealed file {self.file} cannot be read ({type(err).__name__})") from None
        key = self._key(False)
        if key is None:
            raise SecretsError(f"the key file {self.key_file} is missing, so the sealed secrets in {self.file} cannot be opened")
        if len(blob) < len(MAGIC) + NONCE + 16 or not blob.startswith(MAGIC):
            raise SecretsError(f"the sealed file {self.file} is damaged")
        from cryptography.exceptions import InvalidTag
        from cryptography.hazmat.primitives.ciphers.aead import AESGCM

        body = blob[len(MAGIC):]
        try:
            plain = AESGCM(key).decrypt(body[:NONCE], body[NONCE:], self._aad)
        except InvalidTag:
            raise SecretsError(f"the sealed file {self.file} does not open with its key; nothing was changed") from None
        try:
            found = json.loads(plain.decode("utf-8"))
        except ValueError:
            raise SecretsError(f"the sealed file {self.file} opened but holds no valid map") from None
        if not isinstance(found, dict) or not all(isinstance(k, str) and isinstance(v, str) for k, v in found.items()):
            raise SecretsError(f"the sealed file {self.file} opened but holds no valid map")
        return found

    def _write_map(self, values: dict) -> None:
        from cryptography.hazmat.primitives.ciphers.aead import AESGCM

        key = self._key(True)
        nonce = os.urandom(NONCE)
        plain = json.dumps(values, sort_keys=True, separators=(",", ":")).encode("utf-8")
        _write_private(self.file, MAGIC + nonce + AESGCM(key).encrypt(nonce, plain, self._aad))

    def _file_change(self, name: str, value) -> None:
        values = self._read_map()
        if value is None:
            if name not in values:
                return
            values.pop(name)
        else:
            values[name] = value
        self._write_map(values)

    # keychain index (names only, never values)
    def _index(self) -> list:
        try:
            raw = self._kr.get_password(self.app_id, INDEX)
        except Exception as err:
            raise SecretsError(f"the system keychain did not answer ({type(err).__name__})") from None
        try:
            found = json.loads(raw) if raw else []
        except ValueError:
            found = []
        return sorted({n for n in found if isinstance(n, str)}) if isinstance(found, list) else []

    def _index_put(self, names_: list) -> None:
        self._kr.set_password(self.app_id, INDEX, json.dumps(sorted(dict.fromkeys(names_))))

    # public
    def get(self, name: str):
        _check_name(name)
        with self._lock:
            if self.mode() != "keychain":
                return self._read_map().get(name)
            try:
                value = self._kr.get_password(self.app_id, name)
            except Exception as err:
                raise SecretsError(f"the system keychain did not answer for {name!r} ({type(err).__name__})") from None
            if value is not None:
                return value
            if not self.file.exists():
                return None
            value = self._read_map().get(name)
            if value is not None:
                self._keychain_set(name, value)
                self._file_change(name, None)
            return value

    def _keychain_set(self, name: str, value: str) -> None:
        try:
            self._kr.set_password(self.app_id, name, value)
            if self._kr.get_password(self.app_id, name) != value:
                raise SecretsError(f"the system keychain did not keep {name!r}")
            known = self._index()
            if name not in known:
                self._index_put(known + [name])
        except SecretsError:
            raise
        except Exception as err:
            raise SecretsError(f"the system keychain refused {name!r} ({type(err).__name__})") from None

    def set(self, name: str, value: str) -> None:
        _check_name(name)
        if not isinstance(value, str):
            raise SecretsError("a secret value must be a string")
        with self._lock:
            if self.mode() == "keychain":
                self._keychain_set(name, value)
                if self.file.exists():
                    self._file_change(name, None)
            else:
                self._file_change(name, value)

    def delete(self, name: str) -> None:
        _check_name(name)
        with self._lock:
            if self.mode() == "keychain":
                try:
                    from keyring.errors import PasswordDeleteError

                    try:
                        self._kr.delete_password(self.app_id, name)
                    except PasswordDeleteError:
                        pass
                    known = self._index()
                    if name in known:
                        self._index_put([n for n in known if n != name])
                except SecretsError:
                    raise
                except Exception as err:
                    raise SecretsError(f"the system keychain refused to delete {name!r} ({type(err).__name__})") from None
                if not self.file.exists():
                    return
            self._file_change(name, None)

    def names(self) -> list:
        with self._lock:
            if self.mode() != "keychain":
                return sorted(self._read_map())
            found = {*self._index()}
            if self.file.exists():
                found |= {*self._read_map()}
            return sorted(found)

    def migrate_plain(self, name: str, value):
        """Seal a legacy plain value. Returns the stored value; the caller removes
        its plain copy only after this returns without raising."""
        _check_name(name)
        if not isinstance(value, str) or not value:
            return None
        with self._lock:
            kept = self.get(name)
            if kept is not None:
                return kept
            self.set(name, value)
            if self.get(name) != value:
                raise SecretsError(f"{name!r} could not be sealed; keep the plain copy")
            return value


_current: dict = {"store": None}


def configure(app_id: str, data_dir, android_key=None, key_dir=None) -> Store:
    _current["store"] = Store(app_id, data_dir, android_key=android_key, key_dir=key_dir)
    return _current["store"]


def store() -> Store:
    if _current["store"] is None:
        raise SecretsError("form_secrets.configure() was not called")
    return _current["store"]


def get(name: str):
    return store().get(name)


def set(name: str, value: str) -> None:
    store().set(name, value)


def delete(name: str) -> None:
    store().delete(name)


def names() -> list:
    return store().names()


def migrate_plain(name: str, value):
    return store().migrate_plain(name, value)


def where() -> dict:
    return store().where()
