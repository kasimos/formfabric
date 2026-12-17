<p align="center">
  <img src="assets/app-icon/formfabric-256.png" width="128" height="128" alt="FormFabric icon">
</p>

<h1 align="center">FormFabric</h1>

<p align="center">
  <b>Garment design; sewing patterns draped on a body with a real cloth simulation.</b><br>
  Draw pattern pieces, sew them edge to edge, drape them, animate and export,<br>
  in one window on your own computer. Agents drive it over MCP.
</p>

<p align="center">
  <img alt="version v0.48.2" src="https://img.shields.io/badge/version-v0.48.2-f97316?style=flat-square">
  <img alt="Rust 1.99" src="https://img.shields.io/badge/Rust-1.99-000000?style=flat-square&logo=rust&logoColor=white">
  <img alt="TypeScript and Vite" src="https://img.shields.io/badge/TypeScript-Vite-3178C6?style=flat-square&logo=typescript&logoColor=white">
  <img alt="macOS, Linux, Windows" src="https://img.shields.io/badge/macOS%20%C2%B7%20Linux%20%C2%B7%20Windows-native-2f7bf5?style=flat-square">
  <img alt="License: Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-3a3a3a?style=flat-square">
  <img alt="Status: Live - v0.48.2" src="https://img.shields.io/badge/status-Live%20--%20v0.48.2-2ea043?style=flat-square">
</p>

<p align="center">
  <a href="https://formai.tools/"><b>Download FormFabric on formai.tools</b></a> ·
  <a href="#run-it-from-source">Run it from source</a>
</p>

<br>

<p align="center">
  <img src="docs/images/formfabric-pattern-and-drape.png" alt="The FormFabric Pattern workspace with the Dress Front piece selected: the pattern piece with a script F logo and colored seam lines on the left, the dress draped on a navy body in the 3D View with a swirling orange, violet and teal print and the F logo, and the Inspector showing the piece's name, position, particle distance, perimeter and area" width="100%">
  <br>
  <sub>The Pattern workspace: Dress Front selected on the flat pattern, the printed dress draped on a body in the 3D View.</sub>
</p>

<p align="center"><a href="#features">Features</a> · <a href="#everything-in-the-box">In the box</a> · <a href="#built-for-agents">Agents</a> · <a href="#under-the-hood">Under the hood</a> · <a href="#download">Download</a> · <a href="#run-it-from-source">Run from source</a></p>

<br>

<table>
  <tr>
    <td width="25%" valign="top"><h3>Pattern first</h3>Draw panels in millimetres with exact numeric input, darts, notches and seam allowance, and exchange them as DXF-AAMA.</td>
    <td width="25%" valign="top"><h3>Real cloth</h3>A native solver settles the fabric under gravity, contact and seams, with an opt-in GPU path on Metal, Vulkan and DX12.</td>
    <td width="25%" valign="top"><h3>To any 3D tool</h3>Export OBJ, FBX, glTF, USD and Alembic with UVs and caches, or save the whole garment as a <code>.ffbrc</code> project.</td>
    <td width="25%" valign="top"><h3>Agent-ready</h3>Every action is one engine command, so the window, a Python script and an AI agent over MCP drive the same document.</td>
  </tr>
</table>

<br>

## Features

- **Sewing patterns.** Flat panels carry seams, darts, grain lines and notches, with a live seam check in millimetres.
- **Exact drafting.** Draw panels in millimetres with numeric input, seam allowance and DXF-AAMA exchange.
- **Cloth simulation.** Fast, normal, quality and final presets, with pins, wind and body collision with skin offset. A third solver, Neural, runs NVIDIA & Dalian University of Technology's NeDO learned optimizer; its model is a one-click download, never bundled.
- **Real bodies.** Drape on the rigged CC0 MPFB2 bodies or your own, pose them within human joint ranges, then refit and re-drape as the pattern changes.
- **Finishing details.** Zippers, buttons, topstitch, piping, elastic, pleats and gather.
- **Animation.** A timeline with motion import and retargeting, recorded caches in layers, and keys for wind, fabric values and pins.
- **Export.** Weld or unweld, thick or thin, quad remesh with seam-matched borders, texture baking and game-ready output.
- **Any 3D tool.** OBJ, FBX, glTF, USD and Alembic with UVs and caches, or the whole garment as a `.ffbrc` project.
- **Assistant.** Sizes in 13 size systems & 78 charts, fabric advice for 79 uses from 69 fabrics, & sewing plans for 52 garments w/ cutting sizes, steps & fabric to buy. Drafts a plan into the garment in one click. In the app, in the terminal (`./formfabric assist`, or `python manual-cmd/main.py` w/ nothing installed) & over MCP.
- **Home & library.** The window opens on Home: recent garments w/ previews, the four sample garments as templates & a Trash you can restore from, over a Garments folder on your own disk. Files outside that folder are never moved or deleted.

## Everything in the box

<table>
  <tr>
    <td width="33%" valign="top">
      <h4>Draft and sew</h4>
      Panels · Rectangles and ellipses · Curve tools · Darts · Slash and spread · Mirror and linked instances · Seams · Pleats · Gather · Tack
    </td>
    <td width="33%" valign="top">
      <h4>Drape and finish</h4>
      CC0 MPFB2 bodies · Anatomical posing · Pins · Grab and pinch · Fit shell · Refit and re-drape · Zippers · Buttons · Topstitch · Piping · Elastic
    </td>
    <td width="33%" valign="top">
      <h4>Formats</h4>
      Opens: <code>.ffbrc</code>, DXF-AAMA, OBJ, glTF, FBX, Alembic · Saves: <code>.ffbrc</code>, OBJ, FBX, glTF, GLB, USD, Alembic, MDD, PC2 · Native: <code>.ffbrc</code>
    </td>
  </tr>
</table>

## Built for agents

255 engine commands are declared once, in one registry; the UI, the Python package and the MCP server call the same ones.

```sh
./formfabric py -m formfabric commands   # list the engine commands
./formfabric py my_script.py             # run a script against the engine
./formfabric mcp                         # MCP server on stdio for Claude Code, Codex, OpenCode, Cursor, Antigravity and Grok Build
./formfabric assist                      # the assistant: size, chart, fabric, pattern, yardage, list (python3 only)
python manual-cmd/main.py                # the same assistant w/ no install at all
```

`.mcp.json`, `.codex/config.toml` and `.cursor/mcp.json` are already wired in this repo. See [`AGENTS.md`](AGENTS.md).

The agent dock (Ctrl+J, Cmd+J on a Mac) holds a shell, Chat & tabs that run the real Claude Code, Codex, OpenCode, Grok Build, Cursor & Antigravity w/ formfabric's MCP server already connected, each tab w/ its own key that ends when the tab closes, plus Ollama w/ the model you chose. A program that is not installed shows its install line & an Install button that runs the maker's installer in a new tab, then opens the program.

**Model Assistant.** Preferences, Providers picks a language model: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio or your own OpenAI-compatible address, w/ its model list & key. Keys stay in the system keychain, or encrypted in the data folder (mode 0600) where there is none. Turn the Model Assistant on there (it is off by default) & ask it in the dock's Model Assistant tab (Window, Model Assistant); it changes the garment through formfabric's own commands, each one undoable.

```sh
./formfabric agents install             # register formfabric w/ Claude Code, Codex, Cursor & Antigravity (--dry-run to preview)
./formfabric agents sync                # refresh the skills' tool reference, the .agents mirror & agents/manifest.json
./formfabric agents check               # validate the agent kit
```

## Under the hood

- **Engine:** a Rust workspace of 14 crates, with a native cloth solver (block descent and implicit) and an opt-in wgpu compute path
- **Interface:** vanilla TypeScript and Vite, with the shared Form shell, zero flash on load and every string in 30 languages
- **Service:** Python and FastAPI on 127.0.0.1 only, with autosave, a recovery journal and plugins
- **Desktop:** Tauri 2, with the engine as a sidecar and the frame stream as a binary WebSocket; the Form family splash; on Linux & Windows formfabric's own titlebar w/ the menus in it (Linux: Preferences, Workspace, Use the desktop's titlebar puts them in a row under your desktop's titlebar), on macOS the menus only in the global menu bar
- **Android:** the same window & engine in a Kotlin app, Chaquopy running the engine on 127.0.0.1 (see [Android](#android))
- **Scripting:** a standard-library Python package, plus a Live Link that streams a USD layer to Unreal

## Download

| Platform | Download | Release |
|---|---|---|
| macOS | [Download FormFabric for macOS](https://formai.tools/get/formfabric/macos) | [FormFabric releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formfabric-v&expanded=true) |
| Windows | [Download FormFabric for Windows](https://formai.tools/get/formfabric/windows) | [FormFabric releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formfabric-v&expanded=true) |
| Linux | [Download FormFabric for Linux](https://formai.tools/get/formfabric/linux) | [FormFabric releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formfabric-v&expanded=true) |

All FormFabric builds are compiled and released from [FormCompiler](https://github.com/nodemode-dev/formcompiler); this repo holds the source.

## Android

FormFabric for Android runs on Android 14 or newer (64-bit Arm): tablets, Samsung DeX & Chromebook-class screens first, phones too. It is the same window & engine as on a computer: the desktop layout w/ a mouse on a wide screen, a touch-sized layout on tablets & the pattern view first on phones, w/ the full menu row on each (it scrolls sideways when narrow).

- **Files.** `.ffbrc` projects & DXF patterns open from Files or Share. Exports & File, Save a Copy to the Device go out through Android's save sheet.
- **Engine.** The Rust engine is built as a Python module for Android & runs inside the app; the GPU solver stays on the desktop, the CPU solvers run.
- **Agents.** The dock has the Model Assistant (any provider above), Ollama by its address (in Termux or on another computer) & Termux agents: Claude Code, Codex, OpenCode & Grok Build run inside Termux, and the dock lists the ones Termux has, or the two setup steps when it is not ready. The terminal, Cursor & Antigravity stay on the desktop.

```sh
setup/build_android             # release-dist/formfabric-<version>-android-arm64.apk
```

It needs Java 17, the Android SDK (`ANDROID_SDK_ROOT`), Python 3.13, Node & Rust w/ the `aarch64-linux-android` & `wasm32-unknown-unknown` targets; the NDK is installed when `NDK_HOME` is not set. The APK is signed w/ the family's release key when `FORMAI_ANDROID_KEYSTORE` and its three companions are set, w/ the debug key otherwise. See [`android/README.md`](android/README.md).

## Run it from source

Prefer it in your browser, or want to contribute? Run the web UI straight from this repo.

**Requires:** Node 20.19+ (22 recommended), Python 3.12+, and Rust at the version pinned by `rust-toolchain.toml` (installed by `rustup`). `./formfabric doctor` checks them.

```sh
git clone git@github.com:nodemode-dev/formfabric.git
cd formfabric
./formfabric_oc_install     # installs the backend, the engine and the frontend
./formfabric                # web UI at http://localhost:5380
```

`./formfabric desktop dev` opens the desktop window instead.

On Windows use `formfabric_oc_install.bat` and `formfabric.bat`. The backend listens on 127.0.0.1:8380 only. `FORMFABRIC_DATA_DIR` moves autosaves, recovery, the Library and the Garments folder Home lists.

> [!IMPORTANT]
> **Status:** live. FormFabric is built & released for macOS, Windows & Linux. The Live Link to Unreal has not been tried against Unreal itself ([`docs/integration/unreal-live-link.md`](docs/integration/unreal-live-link.md)); see the [CHANGELOG](CHANGELOG.md) for what each version brings.

**Contributing:** branch from `main`, keep changes to source here, and leave packaging and releases to formcompiler. See [`CONTRIBUTING.md`](CONTRIBUTING.md), [`.docs/BRANCHING.md`](.docs/BRANCHING.md) and [`AGENTS.md`](AGENTS.md).

Layout: `native/` (engine), `frontend/`, `backend/`, `python/`, `src-tauri/`, `setup/`, `assets/`. Docs: [`.docs/wiki`](.docs/wiki) · Agents: [`CLAUDE.md`](CLAUDE.md), [`AGENTS.md`](AGENTS.md) · Contributing: [`.docs/BRANCHING.md`](.docs/BRANCHING.md)

<br>

---

## Maintainers

| Maintainer | Role |
|---|---|
| [@nodemode-ai](https://github.com/nodemode-ai) | Owner |
| [@gbarnai](https://github.com/gbarnai) | Co-owner |

Code owners are set in [`.github/CODEOWNERS`](.github/CODEOWNERS).

## License

FormFabric is licensed under the Apache License 2.0 ([`LICENSE`](LICENSE), SPDX `Apache-2.0`). Copyright 2026 NodeAgentc, Inc. Third-party notices: [`NOTICE.md`](NOTICE.md) (each component & why it is there) & [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) (their full licence texts, also in About FormFabric).

<sub>Screenshot content: the owner's dress project on a CC0 MPFB2 body.</sub>
