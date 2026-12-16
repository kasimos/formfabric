---
name: android
description: "Covers formfabric for Android and the suite-wide surfaces that came with it: the Kotlin and Chaquopy shell in android/, backend/formfabric_android.py, setup/build_android, setup/android_wheels.py and setup/notices_android.py, the window's Android form factors and menu row, the Termux bridge and the engine provider, the model providers and the Model Assistant (backend/app/services/providers.py, routers/providers.py, frontend/src/ui/providers.ts), OpenCode and Ollama in the agent dock, and the titlebar on Linux, Windows and macOS. Load when editing any of these files or the menus and titlebar."
---

# Android, providers, dock and titlebar

## Purpose

Keep formfabric's Android build, its model providers and its window chrome in line with the suite contracts (C2 to C5, C9, C10) while the desktop app stays as it is.

## Procedure

1. Android shell: `android/` is FormPDF's frame with formfabric's names. `applicationId` `ai.nodemode.formfabric`, minSdk 34, targetSdk and compileSdk 35, ABI arm64-v8a, AGP 8.13.2, Kotlin 2.2.21, Chaquopy 17.2.0 with Python 3.13, Java 17. `MainActivity` shows the engine's own page in a WebView and injects `__FFB_ENGINE__`, `__FFB_WINDOW__` and `__FORM_PLATFORM__` at document start.
2. Engine on Android: `Engine.kt` calls `formfabric_android.start(home)`, which serves the FastAPI app on 127.0.0.1 with `FFB_PLATFORM=android` and returns the address and the window key. The Rust engine is the Python module `ffb_engine` from `native/crates/ffb-py`, built for `aarch64-linux-android` without the `gpu` feature by `setup/android_wheels.py`. The terminal and the desktop agent programs say they are not available on Android (`config.not_on_android`).
3. Shared files: `Termux.kt` and `EngineProvider.kt` are the suite's copies with only the package line changed. `EngineProvider.clear()` runs when the engine stops, fails to start or ends on its own. No custom permission is declared.
4. Files: `.ffbrc` and DXF arrive through the VIEW and SEND filters into `Formfabric/Inbox` and open in the window; exports and Save a Copy to the Device go out through Android's save sheet (`ui/android.ts`, `Files.kt`).
5. Form factors: the boot script in `index.html` sets `data-platform` and `data-form`; `styles/android.css` keeps the full menu row on every form factor, touch-sized on tablet and phone, scrolling sideways when narrow. A phone starts on the pattern-only layout.
6. Providers (C2): nine presets and any number of own entries, stored under `providers` and `assistant` in `preferences.json`. Keys go through the suite's shared store (`backend/app/core/form_secrets.py`, copied unchanged; never edit it here) via `services/keys.py`: the system keychain first, otherwise `secrets.sealed` (AES-GCM, 0600) in the data folder with its key in the user config folder; on Android the data key comes from the shared `SecretKey.kt` and is passed to `formfabric_android.start` in the process, never through an environment variable. OpenCode uses `https://opencode.ai/inference/openai/v1` and picks `/responses`, `/messages` or `/chat/completions` per model.
7. Model Assistant: off by default, turned on in Preferences, Providers. It drives formfabric's own commands through three tools (`list_commands`, `describe_command`, `run_command`), each run through the same MCP call path as the in-app agent.
8. Agent dock (C3): OpenCode and Ollama are registered at run time in `agent_programs.py`; Grok shows as Grok Build. The shared dock module and `agent_lookup.py` stay hash-locked and unchanged. On Android the dock shows the Model Assistant, Ollama (a server reached by its address) and Termux agents tabs only.
9. Titlebar (C4): Linux and Windows build the main window with `decorations: false` and draw formfabric's own titlebar; the Linux setting "Use the desktop's titlebar" is read by `src-tauri/src/titlebar.rs` when the window is built. macOS keeps the global menu bar only; the boot script decides the macOS classes before first paint.

## Gate

`npm run build`, `cargo check --locked` in `src-tauri`, `cargo check -p ffb-py --no-default-features --target aarch64-linux-android`, the backend started once, `formfabric_android.start` run on Linux, and `python3 setup/i18n.py check` clean.

## Hands back

The edit and the checks it ran, with anything not run named.
