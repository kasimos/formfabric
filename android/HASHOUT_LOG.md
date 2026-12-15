# HASHOUT_LOG · android

Living context for the Android shell, newest first. Read before editing.

## v0.48.0 · 2026-12-15 · formfabric for Android

- Frame: FormPDF's Kotlin and Chaquopy shell as formcel adapted it, with formfabric's names. `MainActivity` injects `__FFB_ENGINE__` and `__FFB_WINDOW__` (the window key the engine prints with `FFB_WINDOW_KEY_STDOUT=1`) and `__FORM_PLATFORM__` at document start for the engine's origin only. Form factor: desktop at 1024 dp or wider with a mouse or touchpad, tablet at 600 dp, phone below; it is re-sent with a `form-platform` event when devices or the configuration change.
- Engine: `formfabric_android.start(home)` sets `FORMFABRIC_DATA_DIR` to `files/Formfabric`, `FFB_PLATFORM=android`, `FFB_DIST` to the staged window and `FFB_NOTICES` to the APK's notices, then serves uvicorn on a free loopback port with h11 and wsproto (no uvloop or httptools on Android). It returns the address and the key on two lines. `Engine.kt` waits on `wait()` on its own thread and clears `EngineProvider` when it returns; `stop()` (from `MainActivity.onDestroy` when the activity finishes) clears it first.
- Engine module: `ffb-py` is built for `aarch64-linux-android` with `--no-default-features`, so the wgpu solver is left out; the CPU solvers, the stream and the IO run. The cc crate builds ufbx with the NDK clang that `android_wheels.py` names in `CC_aarch64_linux_android`.
- Files: VIEW and SEND take `application/x-formfabric` and the DXF types. Android gives most `.ffbrc` files `application/octet-stream`, which the filters do not claim, so those open through Home's file picker instead. Shared files are copied to `Formfabric/Inbox` and opened by path. The save sheet copies a file that lies inside the data folder; the file stays where the engine wrote it.
- Keys: `Secrets.seal` and `Secrets.open` (AES-256-GCM, a Keystore key that never leaves the device) seal `provider-keys.sealed`; `providers.py` calls them through Chaquopy's `jclass`.
- No custom permission is declared; the engine provider answers only callers with the same signing key (`EngineProvider.kt`). The Termux permission is asked at run time from the Termux agents tab.
