# Changelog

## v0.48.2 · 2026-12-17

A small fix release for agents and the consent question, from kasimos's report and pull request (#47, #48).

### Fixed

- The question that asks whether an agent may change the garment showed behind the Home screen, so it looked as if no question came (#47, on Windows 11 and on every system). It now shows above everything, and the window and its taskbar button flash until it is answered.
- An agent connecting over HTTP without its key, or with one from an earlier launch, is now told where the endpoint and the key file are, with a standard 401 answer.

### Improved

- Agents can read whether the window is open and whether a question is waiting or was declined, over HTTP with the same key they use for the tools.
- `sim_settings` and `view_units` with no arguments only read, so they answer without asking.

## v0.48.1 · 2026-12-16

A small fix release.

### Fixed

- The Android app builds again: the build fetches Python's Android runtime from Google's mirror when Maven Central turns it away, and checks it against a pinned fingerprint.
- The Android build uses the maturin version that pydantic-core needs to build its Android wheel.

## v0.48.0 · 2026-12-15

FormFabric for Android, a Model Assistant with the language model provider of your choice, OpenCode and Ollama in the dock, and FormFabric's own titlebar on Linux and Windows.

- New: FormFabric for Android, on tablets, Samsung DeX, Chromebooks and phones running Android 14 or newer (64-bit Arm). It is the same window and garment engine as on a computer: the desktop layout with a mouse on a wide screen, a touch-sized layout on tablets and the pattern view first on phones, with the full menu row on each. `.ffbrc` projects and DXF patterns open from Files or Share; exports and File, Save a Copy to the Device go out through Android's save sheet. The GPU solver stays on the desktop; the other solvers run.
- New: on Android, Claude Code, Codex, OpenCode and Grok Build run inside Termux. The dock's Termux agents tab lists the ones Termux has, and explains the two setup steps when Termux is not ready. An Ollama tab reaches an Ollama server by its address, in Termux or on another computer, and lists its models.
- New: Preferences, Providers: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio or a provider of your own, with its address, its model list and its key. OpenCode's models are each sent to the endpoint they need. Keys stay in the system keychain; where there is none (Android, some Linux desktops) they are kept encrypted in FormFabric's data folder, on Android with a key held by the Android Keystore.
- New: the Model Assistant, off by default and turned on in Preferences, Providers. Ask it in the dock's Model Assistant tab (Window, Model Assistant); it changes the garment through FormFabric's own commands, each one undoable.
- New: OpenCode and Ollama in the agent dock, with Install OpenCode and Install Ollama. An OpenCode tab gets FormFabric's tools; an Ollama tab runs the model chosen for the Ollama provider.
- New: Linux and Windows: FormFabric's own titlebar with the menus, minimise, maximise or restore and close, with resize edges on every side, from the first start. On Linux, Preferences, Workspace, Use the desktop's titlebar (or View, Use the Desktop's Titlebar) switches to your desktop's titlebar with the menus in the row under it.
- Changed: Grok is now shown as Grok Build.
- Changed: macOS: the menus are only in the menu bar at the top of the screen. The Keep the menus in the window option and View, Menus in Window are gone, and so is the Custom Title Bar option on Linux and Windows, where the own titlebar is now the default.
- Known: the Android app was not built or run on a device in this release's checks, and the new titlebar was checked on no Linux or Windows desktop and the menu bar on no Mac.

## v0.47.0 · 2026-12-14

The GPU solver in motion, and a drape test that measures the fabric physics.

- Fixed: recording motion on the GPU let the body poke through and seams open (2.8 mm), because the GPU solver had none of the CPU's moving-body handling. It now sweeps the body through the frame, holds seams and pushes crossed cloth out, matching the CPU on the walk test (seams under 0.6 mm, nothing through).
- New: Drape Test (`fabric.drape_test`) runs the BS 5058 Cusick test on any fabric or preset and reports the drape coefficient, the number of folds and the outline, so a fabric's weight and stiffness can be checked against laboratory values.
- Known: the drape test shows the VBD solver drapes light, firm fabrics such as poplin far too limp (8 percent where the Implicit solver and lab ranges give 70 or so). Implicit gives correct drape for a still garment; the fix to VBD is next.

## v0.46.0 · 2026-12-14

Smoother cloth on the body, and finer samples.

- Fixed: at fine cloth resolution a garment showed rows of small bumps over the body. Cloth now rests smoothly on the skin, and the body is still kept from poking through.
- Fixed: the Implicit and Neural solvers moved an animated body a whole frame at once, so legs jumped through skirts; they now move it through the frame as VBD does.
- Fixed: with the Neural solver, a standing skirt rose into a stiff flare.
- New: the samples can be loaded at a finer cloth resolution (`particle_distance`, 4 to 40 mm; default 22) for finer folds.
- Known: the Neural solver still shortens a skirt over a walk and is about 20 times slower than VBD without a GPU; record motion with VBD.

## v0.45.0 · 2026-12-14

Garments stay sewn while the figure moves.

- Fixed: seams pulled open during motion (the sample dress's waist seam opened up to 18 mm on a walk). Once a seam has closed it now stays closed, also where it lies on the body.
- Fixed: Mixamo motion on the built-in MPFB2 bodies played crouched, lunging and off the floor. Their split thigh and shin bones are now recognised as legs, so the crouch in a Mixamo pack is taken out and the feet stay on the floor.
- New: Import Body can leave meshes out by name (`leave_out`), such as clothing modelled on a downloaded character. Mixamo characters usually have no body under their modelled clothes, so for dressing a figure use the built-in bodies.
- Known: the Neural (NeDO) solver lets a skirt ride up when the figure moves, and is slow without a GPU.

## v0.44.0 · 2026-12-14

Bring a MetaHuman in as one figure.

- New: Import Body takes a figure exported in pieces (a MetaHuman's body, head and eyes): the other files as parts, or one .zip holding them all. The pieces stay where they belong and are converted and stood on the ground together; their skeletons join by joint name.
- New: importing a MetaHuman package (.mhpkg) explains that it holds Unreal assets and how to export the body and head from Unreal Engine as FBX.
- Known: a figure without a skeleton, such as a MetaHuman exported without one, can be draped on but not posed, animated or used for the sample garments yet.

## v0.43.1 · 2026-12-13

The sample dress fits over a figure's own clothes.

- Fixed: on figures modelled with clothes (Mixamo's Sophie, with a sweater and shorts), the sample dress was drafted to the narrowest waist and the sweater hem and shorts showed through it. The dress now clears the body all the way from the chest to the waist; figures without such bulges get the same dress as before.
- Known: the sample skirt slides off figures whose modelled sweater covers the waist (Sophie); this was so before.

## v0.43.0 · 2026-12-13

Render your garment photoreal in FormShot.

- New: FormShot in the 3D View's toolbar sends the draped garment, the posed figures and the current camera to FormShot running on the same computer. Keep in step keeps FormShot updated while you edit and simulate.
- Figures with their own colours arrive in FormShot as a few parts, one per colour (skin, hair, clothing, shoes), each with its own material.
- For agents and scripts: `formshot_send`, `formshot_stop`, `formshot_status`.

## v0.42.1 · 2026-12-13

Imported figures look like themselves, and seams look sewn.

- New: a figure imported from FBX or glTF keeps its own skin, hair and clothing colours from the file's textures and materials (Mixamo's Sophie shows her face, sweater and shoes); the colours are saved with the project.
- Fixed: the seams of a draped garment showed as a dotted line and a crease in the shading; they now meet and shade as one surface.
- Known: with real colours, a figure's own modelled clothes can show through a garment in small spots, where they did before but were the same colour as the skin.

## v0.42.0 · 2026-12-13

The 3D view looks like a photo studio.

- New: four lighting looks in the 3D view's toolbar: Studio, Dark studio, Outdoor and Plain. Studio puts the figure in a seamless grey cove with a key, fill and rim light.
- New: cloth has a fabric sheen and a fine weave picked from the fabric's name (plain, twill, knit, satin, leather); colours are tone mapped so whites no longer clip.
- New: soft shadows on the floor and on the figure, and ambient occlusion in folds, under the hem and between the legs.
- A project's own lights and environment still take over from the look.

## v0.41.2 · 2026-12-13

Imported motions move the figure like a person, and the clothes stay on the outside.

- Fixed: shoulders ballooned into pads, figures walked crouched with the head hanging, and hands clenched, when a Mixamo pack recorded on a hunched character played on another figure. The pack's built-in stance is measured across all its takes and removed; the collarbones now follow the arms as a person's do; packs whose figure stands straight (Breakdance, Capoeira) play exactly as before.
- Fixed: a swinging hand or leg passed through a skirt between two frames. The figure now moves through each frame in small steps, so it pushes the cloth instead.
- Fixed: robot mannequins such as X Bot measured a waist of a few centimetres, from the gap between their body shells.
- Known: on a very wide hip the dress's side seams can hang in points at the hem.

## v0.41.1 · 2026-12-13

The figure stays inside the garment when it moves.

- Fixed: a figure's body and its own modelled clothes showed through a garment between the cloth's points; the cloth is now kept off the body there too. On the sample walk the visible poke-through drops by about two thirds.
- Fixed: waist, hip and crotch measurements of imported figures (Mixamo and similar) read too small or too high, so sample garments were drafted too tight; Sophie's waist now measures 884 mm instead of 761 mm.
- Fixed: hands clenched into claws when a Mixamo animation pack played on a figure; the wrist now follows the clip.
- Known: where a figure's modelled clothes are wider than the garment can stretch, a seam strains open a few millimetres, and recording takes about half as long again.

## v0.41.0 · 2026-12-13

Dress a figure and watch the cloth move with it, in one click.

- New: Simulate Cloth in Import Motion: pick a clip and the garment settles on the figure, the figure eases into the clip, and the cloth is simulated through it; progress shows in the timeline and the result plays back when it finishes.
- Measured: the default solver is the right choice for moving figures; the Neural method breaks seams on a moving body and should not be used for animation yet.
- Known limits: a clothed figure's own modelled clothes can show through a garment, and a fast stride can tangle a long hem.

## v0.40.0 · 2026-12-13

Your own figures play their animations.

- New: Import Motion lists every clip in a file (a Mixamo animation pack shows all its takes with their lengths), or the clips in the figure's own file; pick one and it plays on the figure straight away.
- New: playing or scrubbing the timeline shows the figure moving even before anything is recorded; Record then simulates the garment on the moving figure.
- Fixed: the sample garments now draft on Mixamo figures (their joint names were not recognised).
- Known limits: a clothed figure's own clothes can show through a garment where they sit very close; a fast stride can tangle a long hem. The figure's own materials and textures are not shown yet.

## v0.39.2 · 2026-12-13

Posed bodies no longer pass through themselves.

- Fixed: a hand or arm could be dragged straight through the face, neck or chest. Now the hand stops on the skin and slides along it; the elbow finds the most natural clear position and the wrist bends when the hand meets the body. Feet and shins do the same against the other leg.
- Fixed: on the MPFB2 bodies the knee raise bent the leg in the middle of the shin. It now bends at the knee.
- Fixed: shoulders and elbows lost volume and pinched when an arm twisted or went far back. Bodies now keep their shape at bent and twisted joints, and the upper arm and thigh no longer twist past what a body can.
- Known limits: the MPFB2 shoulder still dents slightly with the arm far back (its built-in weights); the joint sliders in Poses are not limited yet.

## v0.39.1 · 2026-12-13

Posing moves the body the way people move.

- Fixed: dragging a hand or foot bent elbows and knees in any direction, twisted forearms and wrists, and let shoulders, hips and the neck go past what a body can do. Now elbows and knees bend only the natural way and no further than a person can, hands and feet follow the arm and leg, shoulders, hips and the neck stay within normal human ranges, and the shoulder blade rises with the arm. The limits come from the CDC's normal joint range of motion study and published clinical norms.
- Changed: the built-in Basic Form mannequin is gone; it could not pose believably. The MPFB2 Female is the default body, with the MPFB2 Male beside it in the library.
- Known limits: the joint sliders in Poses are not limited yet; dragging does not move the hips or bend the spine.

## v0.39.0 · 2026-12-13

Pose the mannequin by dragging it.

- New: in the Body drawer, Poses, Handles shows the skeleton through the body with a ring on each hand, foot and the head. Drag a ring in the 3D View and the arm or leg follows, bending at the elbow or knee; drag the head ring and the head turns to look. One drag is one undo step.
- New: Mirror left to right and Mirror right to left copy one side's pose onto the other.
- New for agents: body_pose takes reach (a handle and a point) and mirror; body_joints lists the handles.
- Fixed: the modeling skill's tool reference is regenerated with each release, so the agents check passes again (it failed on main after 0.36.0).
- Known limits: no joint limits yet beyond how two bones can bend, and the hips do not move with a drag.

## v0.38.0 · 2026-12-13

The Neural method uses the GPU.

- New: with Device set to GPU, the Neural method runs its network on the graphics card, the larger part of each step; the gradient and the self contact checks stay on the CPU for now. Drape settings show which card is used.
- The GPU network gives the same answer as the CPU one: it was checked against the original PyTorch implementation to within a few millionths of the largest step.
- Known limits: the speed on real graphics cards has not been measured yet; it was built and checked on a software graphics device.

## v0.37.0 · 2026-12-13

The Neural method keeps cloth from passing through itself.

- New: with the Neural method, every step is checked against the pairs of cloth that are close, and cut short where it would cross; layers are also held apart by the contact thickness. On a sheet folding onto itself over a sphere, Block Descent Quality crossed itself in up to 169 places and Implicit Quality in 146; Neural crossed nowhere, in any frame.
- Changed: the Neural presets no longer turn on the older self contact passes; Neural does not use them.
- Seams still close: pairs at a seam are left to the seam.
- Under the hood: Divide and Truncate, as published with NeDO (adapted from Newton); NOTICE.md credits both.

## v0.36.0 · 2026-12-13

A third solver, Neural: NVIDIA and Dalian University of Technology's NeDO learned optimizer drapes the garment, with its model downloaded only when you ask.

- New: Drape settings, Solver, Method offers Neural (NeDO). It solves the same implicit Euler step as Implicit, guided by a small network; Iterations sets its budget per substep, and more iterations come closer to the exact answer. Its presets run 10 substeps per frame (the step it was trained at) by 5, 10, 20 or 30 iterations.
- New: Download model. formfabric ships no weights; the Neural method shows where its model comes from, its licence and what it was trained on, and downloads it only when you choose to, checking it against a fixed checksum. Until then the Neural method runs Implicit and says so. The wiki's new Models page lists the model and its routes.
- Known limits: on the CPU the Neural method is much slower than Implicit and Block Descent (about 1 second per frame on the 1,900-vertex sample dress on two cores at the Fast preset); its speed comes with the GPU path. Self contact for it follows in 0.37.0.
- Under the hood: the network runs three times faster than in 0.35.0.

## v0.35.0 · 2026-12-13

The groundwork for a neural cloth solver: formfabric can run the Neural Deformable Optimizer (NeDO) by NVIDIA and Dalian University of Technology, with no PyTorch.

- Under the hood: the new engine crate `ffb-neural` reads a NeDO checkpoint and runs its network. It matches upstream's own implementation to within a few millionths of the largest step. Nothing in the window changes yet; the solver, and a Download model button, follow in 0.36.0.
- No weights are included or shipped. The model will be downloaded only when you ask for it.

## v0.34.2 · 2026-12-13

Figures from FBX files follow a pose with every part of them, and animation packs give up all their takes.

- Fixed: a figure imported from an FBX file with several skinned meshes (body, clothes, hair) took its skeleton and weights from the first of them, so the others stayed still when the figure was posed or moved, and joints that mesh did not use were missing. Every skinned mesh now shares one skeleton made from all their bones.
- Fixed: Import Motion read only the default take of an FBX file, so an animation pack of many takes gave its first. Choose the take by name or number with `animation`; with none, the first take that holds animation is read.
- Fixed: the window asked for a stylesheet that does not exist at every start.

## v0.34.1 · 2026-12-11

Agents work by the FormAI family's MCP standard: you decide each change, file by file, and nothing reaches formfabric without a key.

- Changed: the window is opened with the address the launcher prints in its terminal (`formfabric window: open ...#claim=...`). The service gives its key only to the page that brings that one-time code, no longer to the first page that asks. The desktop app does this for you.
- Changed: an outside agent asks for each change. The window shows the agent, the tool and every argument in full, and you answer Decline, Allow (this call only) or Always for this tool. Always is not offered for tools that store settings or folders, nor for a file outside the agent folders. An unanswered question is declined after 90 seconds, and nothing changes while no formfabric window is open.
- Changed: agents read and write freely only in the `Agent` folder inside formfabric's data folder and in the folders you list for agents; anywhere else is asked about every time. A file an agent writes is always created new, never written over an existing one, and when a format writes more than one file you confirm the exact list first.
- Changed: every route of the service needs a key. An outside agent over HTTP uses the agent key formfabric makes at each launch (`mcp-agent.key` in the data folder, readable only by you), and that key opens the MCP route and nothing else. Tabs in the agent dock keep their own key, which ends when the tab closes.
- Improved: pictures, fabric maps and stage images an agent points at are copied into formfabric before they are used, and saving into or removing from your component library is asked every time.
- Fixed: a file replaced while you were being asked about it could still be read when the new file took the old one's place on disk; it is now refused.
- Fixed: `./formfabric boot` printed its window address on the old port 5280; it now uses 5380, the window's port since 0.34.0.

## v0.34.0 · 2026-12-11

The FormAI suite update: Grok as a fifth agent, one-click installs, safe starts on Windows, an interface size, 26 themes with the FormFabric accent, and a menu entry for the Linux AppImage.

- The agent dock is the family's module 2.3.0. Grok (xAI's Grok Build, `grok`) is the fifth agent beside Claude Code, Codex, Cursor and Antigravity: it gets its own tab and status, and its tab reads formfabric's MCP server from a `.mcp.json` in a folder of its own, with a key that ends when the tab closes. The dock now opens on Claude Code when it is installed.
- Install buttons: a program that is not on the computer gets an Install button in the dock, and the command palette has Install Claude Code, Install Codex, Install Cursor, Install Antigravity and Install Grok. One click runs the maker's own installer in a new terminal tab that shows the command (PowerShell on Windows, your login shell elsewhere); when it ends, the dock looks for the program again and opens it.
- The agent finder is the family's 1.2.0: Grok's install lines and folders, Cursor's Windows install line, and short (8.3) names on Windows when the program's path and another word both have a space.
- Windows: Chat sends your message to Claude Code on standard input, never on the command line, so a message with quotes, parentheses, ampersands or percent signs is no longer refused or changed by the command interpreter. When Claude Code is a batch-file launcher, the Claude Code tab puts its note and connection settings in private files, and a first message the command interpreter would change is typed into the tab once it is ready. Codex's settings pass the command interpreter unchanged.
- Windows: the shell tab starts PowerShell when `COMSPEC` names no program.
- Windows: the installer stops a running `formfabric-engine.exe` before it replaces or removes files, so installing over a running copy no longer stops with an error.
- Linux AppImage no longer crashes at start on Wayland desktops; it uses the system's Wayland libraries when present; FORMFABRIC_BUNDLED_WAYLAND=1 keeps the AppImage's own copies; deb, rpm and Flatpak are not affected.
- Linux AppImage: on its first start the app adds itself to your applications menu with its icon, says so once with a Remove button, and Preferences, Workspace, Window has a switch to turn this off at any time.
- Interface size: Preferences, Interface, Interface size makes the whole window larger or smaller, with presets of 75, 90, 100, 110, 125 and 150% and a custom value from 50 to 200%. The View menu has Zoom In, Zoom Out and Actual Size, on Ctrl or Cmd with plus, minus and 0. The desktop app uses the window's own page zoom, so text stays sharp, and the size is applied before the window first shows.
- Themes: the picker offers 26 themes, 9 of them light, with FORM-DARK first. New people start with FORM-DARK and the FormFabric accent, a warm amber (`#eda146`); if you already chose a theme and an accent, they stay exactly as you saved them, and you can switch at any time. Deep Ocean, Rose Noir, Terminal Green and High Contrast leave the picker but keep working for anyone who has one chosen. AMOLED Black is now true black on every panel. Text on accent-coloured buttons, menus and tabs turns black or white by contrast, so it stays readable with any accent.
- The Home side panel reads FormFabric by nodemode.ai.
- Changed: the engine now listens on 8380, was 8280, and the window from source on 5380 and 5381, were 5280 and 5281, so FormFabric and FormPublisher can run at the same time. The desktop app picks its own port and the MCP setups run over standard input, so nothing you saved needs changing; set `FFB_PORT` and `FFB_FRONTEND_PORT` to choose other ports.
- Fixed: a new terminal is numbered among the shell tabs only, so Claude Code and Install tabs no longer push it to Terminal 3; Chat says where it looked when Claude Code is missing, as the Claude Code tab does; a zoom kept by an older version becomes your interface size once instead of adding to it; Light or Dark goes back to FORM-DARK instead of Studio Dark.
- The new words are in every language of the app.

## v0.33.0 · 2026-12-06

The formfabric assistant: what size you are, which fabric to use, and how to make a garment, in the app, in a terminal and for agents.

- Window, Assistant (or the new button at the right of the Pattern View bar) opens a drawer with four tabs. Size predicts a size from chest or bust, waist and hip, or estimates it from height and weight and says so, with the label in 13 size systems: international letters, India, US, UK, Europe, France, Italy, Japan, China, Korea, Australia, Brazil and Mexico. Size chart shows any of the 78 charts (women's tops, bottoms and dresses, men's tops and bottoms, children by height). Fabric ranks fabrics for a use in plain words, from 79 uses and 69 fabrics, with weight, stretch, drape, breathability, warmth, care, cost, sustainability and the formfabric fabric preset. Pattern turns a request such as "make a saree blouse in size L, 110 cm wide" into a sewing plan for one of 52 garments: cutting sizes, notions, stitches, ordered steps, difficulty, hours and the fabric to buy, with lining counted apart.
- Draft into garment adds one rectangular panel per piece of the plan to the open garment.
- `./formfabric assist` (and `formfabric.bat assist`) opens the assistant as a numbered menu, or answers at once with `size`, `chart`, `fabric`, `pattern`, `yardage` or `list`; `--json` prints the whole answer. It needs only python3.
- The new `manual-cmd` folder runs the same assistant with plain Python and nothing installed: `python manual-cmd/main.py`, or one script per tool, each of which asks its questions when given no arguments.
- Agents get six read-only MCP tools (`assist_size`, `assist_size_chart`, `assist_fabric`, `assist_pattern`, `assist_yardage`, `assist_catalogue`) and the `formfabric-assist` skill. The tools never ask the window, and they are listed and answer even when the engine module is not built; a call to an engine tool without the engine is still refused with the sentence that says how to build it.
- The Python package has `formfabric.assist`, and `python -m formfabric assist` runs the same command line.
- The wiki has an Assistant page with the charts' body ranges, the ease each fit adds, and how the fabric to buy is worked out.
- The drawer's labels are in every language of the app; the answers are in English, and the drawer says so.
- Inspired by a contribution from @sonamaryantony; the assistant is new code, and NOTICE.md says so.

## v0.32.0 · 2026-11-30

Menus stay under the menu bar and say when more rows are below, About FormFabric lists the third-party licences, and an outside agent asks the open window before it changes the garment.

- A menu opened from the menu bar is now at most three quarters of the window tall and never runs past the bottom edge; what does not fit scrolls. Before, in a short window a long menu such as View or Window kept a minimum height and could reach past the window's bottom.
- A submenu of a menu-bar menu never rises over the menu bar. Before, a long submenu could be moved up to the top of the window, over the bar.
- A menu that is cut off fades out its bottom rows and shows a small pill with a down arrow while more rows are below. The hint is there as soon as the menu opens, goes away at the last row and comes back when you scroll up; with reduced motion it shows and hides without fading. A menu that fits shows nothing.
- Right-click menus, such as the menu of a garment card on Home, keep opening at the pointer but never cover the menu bar, take the same three-quarter limit and show the same hint.
- About FormFabric has a Third-party notices section with the full licence texts of what ships with the app, loaded the first time you open it.
- An outside agent that uses formfabric's MCP tools over standard input now asks the open window before any tool that changes the garment, through the same prompt agents over HTTP get. With no window open, or when you decline, the change is refused with a sentence that says why.
- Chat and Claude Code pass your messages to the agent program unchanged, and on Windows a message that the command interpreter would change is refused with a sentence that says how to send it instead.
- A data folder that starts with a tilde is read as a folder under your home folder by the engine and the service alike.
- The desktop window accepts only its own address as a window origin.

## v0.31.0 · 2026-11-23

formfabric has tests.

- `./formfabric test` runs two layers: interface logic (vitest with happy-dom, `frontend/tests/unit`) and the service (pytest against the real FastAPI app, `backend/tests`). `./formfabric test unit` or `./formfabric test engine` runs one. `docs/TESTING.md` says how to run them and what a test must do to be accepted.
- 1,006 new cases run the app and check what a user or a calling program would notice: pattern, camera and unit maths against closed forms, the guards on every write route, the library, the recovery journal, the MCP surface against JSON-RPC 2.0, the Python package, and what the shell and its dialogs build in the document. With the 53 cases that were already here, 1,059 pass.
- No app code changed. Where a test showed the app to be wrong, the test stays as a strict expected failure whose reason starts with `DEFECT:`. There are 5 such cases: over HTTP and over stdio the MCP endpoint answers a message without a method, or with a method that is not a string, with -32601 where JSON-RPC 2.0 says -32600; the stdio server answers array params with -32603 where -32602 is meant; and the Python package sends a `nan` width to the engine although its README says arguments are checked against their minimum and maximum. `git grep -n "DEFECT:" backend/tests frontend/tests` lists them.
- CI runs the tests on every pull request in one job, `test`, on Linux.
- Not run for this version: the native engine in `native/` and the desktop shell in `src-tauri/` have no tests yet, and no test here needs the built engine (where it is absent, the stated refusal is what is tested). `./formfabric agents sync` and `./formfabric agents check` were not run because they need the built engine: the version in the generated skill reference and in `python/formfabric/catalogue.json` was changed by hand to what the generator writes. The tests did not run on macOS or Windows.

## v0.30.0 · 2026-11-20

A new theme, AMOLED Black.

- AMOLED Black is a true-black theme for OLED screens, where a black pixel is off. The window, panels, Home, the Pattern and 3D views and the agent panel are black, and panels are told apart by their borders. Inputs and fields keep a dark grey fill so they stay visible. Text is light grey, 17.9, 8.6 and 5.7 to 1 on black. Pick it in Preferences, Interface, Theme; its name is in every language of the app.

## v0.29.1 · 2026-11-20

The window no longer asks for live events before it has its key.

- At each start the window asked the engine for its live events a moment before it held its key, was refused once and asked again 1.5 seconds later. It now waits for its key first, so a normal start shows no refused request, and the events reach the window from the first try.

## v0.29.0 · 2026-11-20

The window's key comes from the engine alone, FormFabric uses the family's design names, and Preferences says when the agent choice was changed outside the app.

- The engine makes the window's key itself each time it starts and takes none from outside: a key handed to it in its environment is ignored, and the log says so. The desktop app reads the engine's own key and gives it to its window; started from source, the engine gives it once to the first page that asks. A page reloaded after the engine restarted asks for the new key instead of sending the old one.
- Every design name of FormVis now works in FormFabric with FormVis's values. You see two small differences in the agent dock: its terminal text is one point larger (13 instead of 12), and the dim behind the dock's first-run guide and the outside-agent dialog is a little darker.
- When the saved agent choice was changed outside the app, Preferences says so in one sentence under "Allow outside agents", in every language, and the program path saved with it is not used. The space for the sentence is kept free, so nothing moves when it appears.

## v0.28.0 · 2026-11-20

Antigravity tabs keep to themselves, and your choice about agents is protected.

- Each Antigravity tab in the agent dock works in a folder of its own, so two tabs open at once each keep their own connection to formfabric, and closing one leaves the other connected. The folder is removed when its tab closes.
- Your choice about outside agents and the Claude Code program you set are now protected with a key kept in your system's keychain. If the settings file is changed outside the app, formfabric asks again instead of following it, and does not run a program path it did not set. Your choice from an earlier version is kept as it was. Without a keychain the app works as before.
- Switching off "Allow outside agents" now also stops the agents in the dock's tabs and in Chat from using formfabric's tools.
- The README's status says released, built and tested on macOS, Windows and Linux.

## v0.27.0 · 2026-11-20

FormFabric is brought to the family's standard for the window, the engine's start and stop, and the checks on every change. Nothing in this release was run on macOS or Windows, and the desktop shell was not compiled on the build machine.

- Only FormFabric's own window can change things. The window claims the service's key before its first request; every request that changes something, runs something or reads your files without that key is refused with "Only the formfabric window can do this". An agent's key opens formfabric's MCP tools only. A second page that asks for the key is turned away.
- The engine keeps a log, `Logs/formfabric-engine.log` in your formfabric folder, and keeps its errors there when it has no console.
- A second engine on the same folder is refused with a sentence that says which one holds it, and an engine left running by an app that is gone is stopped and replaced, so autosave and crash recovery work after a crash or a forced quit.
- On Windows the engine ends with the app however the app ends, and it runs without a console window (`FFB_ENGINE_WINDOWED=0` keeps one when you build it yourself).
- The app waits at most 90 seconds for the engine. When the engine cannot start, the message says why, shows the engine's last lines, its exit code and where its log is, and you see it before the app closes.
- The agent panel's first-run guide says that Codex, Cursor and Antigravity each get a button when they are installed, and the start page and the README name all four programs.
- Every pull request now runs the backend tests, the agent kit check and the script checks.

## v0.26.0 · 2026-11-20

The family's agent dock, module 2.2.0, replaces formfabric's own terminal dock. Nothing in this release was run on macOS or Windows.

- The dock now runs the real Claude Code, Codex, Cursor and Antigravity in its tabs, beside the shell and formfabric's own Chat, each with formfabric's MCP server already connected. A program that is not installed shows the line that installs it; the engine finds a program however formfabric was started (your setting, its development override, the engine's PATH, the usual install folders, then your shell's PATH).
- Every agent tab, Claude Code's included, gets its own key to formfabric's tools, and the key stops working when the tab closes. Antigravity's key is written to `.agents/mcp_config.json` in its own folder, readable only by you, and taken out again when its tab closes.
- The dock can sit at the bottom or in a column at the right, keeps its height and open state from before, and offers a short first-run guide. Cmd or Ctrl+J shows and hides it; Shift adds Claude Code, Alt Chat, as before.
- `./formfabric agents install` registers formfabric with Antigravity too, changes nothing on a second run and leaves alone a server named formfabric that it did not write; `./formfabric agents check` validates the agent kit; `./formfabric agents sync` also writes `agents/manifest.json`.
- Removed: the old dock's `frontend/src/dock/index.ts` and `terminal-dock.ts`. The Chat pane and the outside-agent dialog moved to `frontend/src/agent/`. No engine route was removed.

## v0.25.3 · 2026-11-19

- Mac builds pass Apple's notarization: the engine's bundled Python framework is signed in place, as part of its framework, and `_internal/Python` is signed as its own file. 0.25.2 was refused for it ("The signature of the binary is invalid"). Nothing in the app changed.

## v0.25.2 · 2026-11-18

- Mac builds are signed with the new Developer ID and notarized by Apple, so macOS opens the downloaded app without asking first. Nothing in the app changed.

## v0.25.1 · 2026-11-17

- The desktop build runs again: `@tauri-apps/api` and `@tauri-apps/cli` move to 2.12.5 to match the `tauri` crate (2.12 in `src-tauri/Cargo.lock`). Tauri refuses to build when the two are on different minor releases, which stopped the 0.25.0 release on every platform.

## v0.25.0 · 2026-11-16

A polish round before the public release: crash recovery keeps far more of your work and brings back the garment's file, the service refuses unsafe files and, when you switch them off, outside agents, glTF exports at the right size, and the window no longer shifts at load or loses keyboard focus. Nothing in this release was run on macOS or Windows; the desktop shell was compile-checked on Linux only, and no signing ran.

Crash recovery:

- After a crash, pins, panel arrangement and placement, folds, body tape, wind, fit shell, UV layout, export thickness, quad remesh, retopology guides and drawn topology are restored too; before, they were lost until the next autosave. View, animation, motion, key, morph, measurement, stage, light, fur and placement edits are repeated as well.
- Box and lasso pins, Apply Drape and Refit save the autosave right away, so their result is kept exactly after a crash.
- An undo or redo of work from before the last autosave is kept after a crash; it used to bring the undone step back. Undo after a restore no longer lands on the wrong step.
- A restored garment keeps its file: the window shows its real name with the unsaved mark, and Save writes to the original file. If that file is gone or cannot be written, the garment comes back untitled as before.
- The restore says in plain words what came back, and which kinds of command were left out or could not be repeated and why, in all 27 languages.
- A recovery that was restored or dismissed is never offered again at a later launch.
- A second formfabric on the same data folder keeps no autosave and no crash journal. The service now says so, and Home and the workspace show a notice that stays until you dismiss it.

Agents, safety and the desktop app:

- "Allow outside agents" in Preferences now does what it says: switched off, agents connecting over MCP (HTTP or stdio) and the other outside-agent paths are refused with a clear message, while the window and its own Claude Code dock keep working. It stays on by default.
- Open, Import DXF, Import fabric, Import body, Import trim and Import motion refuse folders, devices, pipes and oversized files with a clear message instead of hanging.
- The packaged app no longer accepts the development origins.
- The desktop app looks for updates at the family download store, https://dl.formai.studio/formfabric/updates/latest.json, instead of a GitHub releases feed the public cannot read.
- The desktop app shows a message and quits when its engine is missing, offers Keep Waiting or Quit when the engine stays silent at start, and offers Restart or Quit when the engine stops.
- The unused outbound network module is removed from the service.

Export and capture:

- glTF and GLB export in metres by default, the unit glTF defines, so a garment opens at the right size in other tools and Import Body accepts the app's own file. Other formats keep millimetres, and the unit can still be chosen.
- Video and Turntable capture record MP4 where WebM is not available, as in the macOS WebView, and the recording is saved to the chosen path.
- UV, Export, Bake and Game-Ready name the panel that cannot be meshed.
- The Game-Ready dialog no longer offers a Quads option the engine ignored (the export is always triangulated).

Pattern View and 3D View:

- Delete in Edit Points with no point selected no longer deletes the whole panel; it asks you to select a point first. A point selection no longer moves to another point after undo or an inserted point.
- Seam mismatch and the units button in the status bar follow the unit chosen in Preferences instead of always showing millimetres.
- Style lines show in the Pattern View with every tool, as in the 3D View.
- Seam Check says the request failed instead of "All seams match" when the check could not run.
- The statistics line, the map legend and the panel state strip are no longer hidden behind the open timeline. Opening a drawer closes the one that was open, the Maps menu closes after a choice, and the timeline cannot be scrubbed while a recording runs.
- After a reload with an open garment, the Pattern View fits the garment, unless you have already panned or zoomed.

Window and keyboard:

- The workspace bar no longer shifts its buttons while the drawers load, and Home's template grid shows placeholder cards while the templates load instead of pushing the page down.
- Space on a button reached with the keyboard presses that button; it no longer starts the drape.
- Buttons in the Body, Fabric, Output, Library, Objects, Trims and Animation drawers keep keyboard focus after Enter or Space and show the focus ring.
- Esc closes the topmost thing first: menu, then popover, then drawer, then tool. Panel controls are reached by Tab in reading order.
- Panels that are empty or cannot load say what is going on and what to do, also while the engine is not running; the Pattern View says how to start when the garment has no panels.
- The window notices within a few seconds when the service stops, shows it offline and reconnects when it comes back. On a slow connection the status bar no longer flips back to online while the engine is offline.
- Close Garment has a shortcut: Ctrl+W (Cmd+W on macOS) in the desktop app, Ctrl+Alt+W in a browser, where Ctrl+W would close the tab.
- The window shows the app's favicon.

Preferences:

- The default seam allowance sets the starting width of the Seam Allowance tool.
- Sixteen preferences that nothing reads yet are shown disabled with "Not available yet" instead of looking live.

For developers:

- CI checks the version sites, the language tables, the agent tool reference and the build contract, and its actions use the family's pinned versions.
- The agent tool reference and the Python catalogue are regenerated at this version.
- The Timeline, Preferences, Fabric and UV panels write an attribute only when its value changes.

Not run, and left open:

- The desktop shell's engine dialogs, MP4 capture in WebKit, the desktop Close Garment key and the packaged app on macOS and Windows were not run.

## v0.24.0 · 2026-11-15

formfabric joins the Form family standard for Home, the menu bar and the splash, with a full review of the engine, the window, the service and the desktop app behind it. Nothing in this release was run on macOS or Windows; the desktop shell was compile-checked on Linux only, and no signing ran.

Home and the garment library:

- Home replaces the old two-page launcher: a side panel with Start, Recent, Templates and Trash with counts, the open garment, Agents, Local only and Preferences, and a main column with your recent garments with previews and the templates, with filters and search. It shows at launch and when the garment is closed (two preferences, both on by default), Esc leaves it while a garment is open, and the brand mark, File, Home and Alt+Ctrl+H (Alt+Cmd+H on macOS) bring it back.
- A Garments folder under the data folder is the library and the default place to save. From Home a garment in it can be opened, duplicated, moved to Trash, restored, deleted for good, and the Trash emptied, each with an undo toast or a confirm bar.
- A file that lives outside the library is never moved or deleted; Home offers only Remove from recent for it.
- The four sample garments are templates with their own previews, each making a new garment.
- Close Garment is a new command in the File menu; the app had no way to close a document.
- Clear Recent now lasts: the list is cleared in the service too.

Menu bar, splash and desktop:

- The family menu bar: one menu list feeds the bar in the window and the native macOS menu bar, File starts with Home, and the native menu follows Open Recent as it changes.
- Pattern, Sew, Drape, Body, Fabric, View and Help list their engine commands again; Drape and Fabric showed only "Nothing here yet". The Topology Tool has its menu entry.
- The family splash replaces the app's own orange one, with the app's icon and "Starting formfabric".
- A double-clicked `.ffbrc` opens in the running window, and on Linux there is one running instance per data folder.
- Quit, Cmd+Q and the window's close button ask about unsaved work.
- Home's and the menu bar's strings in all 27 languages.

Saving and unsaved work:

- Save on a garment that already has a name saves to it without opening the path dialog again.
- New, Open and Open Recent ask before discarding unsaved work.
- Save can no longer replace a good project with one that will not open: what was written is read back first, and the last good file stays when the check fails.
- After Open, New or Import DXF, a crash before the next autosave no longer replays later edits onto an empty garment. A second service or the stdio MCP on the same data folder no longer writes over the autosave.
- A normal quit no longer looks like a crash at the next launch: the service stops within a second and closes its recovery journal first, also on Windows. The engine exits when the desktop shell goes away.

Fixes, engine:

- Damaged project, body, motion and component files are refused with a message instead of crashing the engine, hanging the import or asking for huge amounts of memory.
- DXF-AAMA import: Import as New keeps seams off the wrong panels; decimal commas and a byte order mark are read correctly; a plain notch on the T-shirt samples is kept.
- Commands that left a broken number in the pattern (splitting a zero-length segment, a huge pose angle) are refused, so the saved project opens again. Open Sample on a body it cannot use no longer leaves an empty project.
- Mirroring a panel keeps the seams on its inner lines on their segment; a duplicated panel's prints can be edited and deleted.
- After a command that changed the garment and then failed, the 3D view, the seam repair and the solver no longer stay one step behind. Broken seams in a file are pruned on open, outside the undo history.
- Cloth solver: an extreme triangle can no longer make the self-contact search allocate until the process dies; a very large body no longer panics the GPU solver.

Fixes, window:

- Pattern: a value typed in the inspector is committed before a click on the canvas, so it no longer lands on the piece clicked next. A two-finger press no longer stops the window following the engine. Editing Position X no longer rewrites Y from its rounded value.
- Exact Input shows and reads the unit chosen in Preferences; with inches chosen a typed 2 no longer means 2 mm. A number field left untouched no longer writes its rounded value back.
- 3D View: the view comes back after a lost WebGL context; one click with the Topology tool no longer leaves the camera orbiting; the analysis map's legend and colours follow the engine; the mesh stream reconnects after a dropped connection.
- The window reconnects after the engine link drops and shows "Engine offline" while it is down.
- Export follows the project's Thickness setting; Bake is offered only when a bake can run; UV layout holds its limits; fabric presets load again after a failed first try.
- Open Sample starts a new document: the old selection and a half-finished tool gesture no longer carry over.
- Video capture stops its tracks and refuses up front where the window cannot record WebM.

Fixes, service and scripts:

- MCP over stdio reads UTF-8 names on Windows; malformed MCP requests answer with the reason instead of an error 500; a plugin that exits no longer produces a bare error.
- The macOS build signs framework libraries so the engine starts inside the signed app (the fault formtools 0.8.1 and formtxt 0.32.1 fixed). No macOS build ran here.
- Killing `./formfabric` from the terminal also stops Vite.

Fixes from the final check:

- A garment the engine already holds is taken up by the window as an unsaved, untitled garment: an agent's draft leaves Home and shows, and a reload of the window keeps unsaved work. After a reload in the browser a saved garment also reads as untitled, and Save offers the library folder.
- A long menu opened from the menu bar stays under the bar and scrolls, instead of running off the window.
- 3D View: only the primary pointer drives the view, as in the Pattern View. A fault in the in-page preview engine no longer throws on every pointer move; later calls are refused and snapping falls back to the grid.
- Home matches formdeck in three details: the brand line, the count badges and the hero button.
- A fault inside a simulation step stops the run and says so, instead of leaving it marked as running.

Not run, and left open:

- The native macOS menu bar, Alt+Cmd+H beside the system's Hide Others, the Windows quit path and the packaged app were not run.
- Project files already saved with a broken number before this release stay unopenable.

## v0.23.5 · 2026-11-04

- The README hero is now the owner's screenshot of the printed dress on the body; the old plain-white-dress screenshots are removed.

## v0.23.4 · 2026-11-04

- README rewritten to the Form family layout, with screenshots of a draped dress in `docs/images/`.

## v0.23.3 · 2026-11-03

- The unified v3 app icon for the desktop icons, the window favicon (now a PNG) and the README.
- The compiled app name is FormFabric (window and splash titles).
- `.github/CODEOWNERS` added.

## v0.23.2 · 2026-11-02

- CI: every action moved to its Node 24 major (`checkout@v6`, `setup-node@v6`, `setup-python@v6`). GitHub removed Node 20 from its hosted runners in September 2026, and all four jobs failed within seconds on the first push.
- The encyclopedia (behaviour specification, parity matrix, open gaps, fabric data) moved out of the repository into the planning sidecar.
- README rewritten in the form family layout, with the new icon.

## v0.23.1 · 2026-11-02

Fixes from the owner's test run, and a new icon.

- 3D View: a fabric's base colour image map now shows (the engine's `base_color` key was not read).
- 3D View: a fabric's map repeat size is honoured when it arrives as a width and height pair, instead of falling back to 200 mm.
- 3D View: texture images stored as local files load through the service with the window token, as the fabric panel previews already did.
- A new app icon (desktop icons and the window favicon).

## v0.23.0 · 2026-11-02

Phases 19 to 23, released together. They close the parity rows that were partial at v0.18.0: of 125 rows, 115 are landed, 1 is partial and 9 are deferred, six of them pending the owner's sign-off. v1.0.0 follows that sign-off.

Workspace and viewer (Phase 19):

- The Animate and Render workspace tabs, each applying its layout; UV and Retopo open the Output drawer section.
- An Object Browser drawer: scene tree and typed fabric, graphic, button, buttonhole, topstitch, puckering, trim and zipper lists, with copy, merge and fabric order.
- Arrangement files (`.ffplace`) in the Library.
- A background image on the Stage.
- Capture: multi-view layouts of 2 to 10 camera views, separate images, ppi in the PNG, a transparent GIF turntable.

Animation (Phase 20):

- Cache layers can be cut, merged, moved and locked; the top layer wins where layers overlap.
- Auto key, keyable pins, and trims recorded into their own cache layer.

Export and retopology (Phase 21):

- Weld, Unweld and Weld Selected for every mesh and cache format.
- Thick export with quad output; FBX trims; diffuse, metalness, roughness and opacity bakes with seam fill.
- Retopo: draw points and faces on panels, merge, divide, remesh, with ghost points across seams.

Solver and finishing (Phase 22):

- Refit pushes cloth out of the new body first (0.0 mm inside the male body, from 22.3 mm).
- Skive, the softening counterpart of Bond.
- An opt-in Untangle pass (Normal or Flipped Normal).

Alembic and quad regularity (Phase 23):

- Alembic export (static and animated caches) and Alembic body import, from formfabric's own Ogawa code, checked with the Alembic 1.8.12 library's tools.
- An integer edge regularity pass for the quad remesher (min-cost flow), behind a flag.

Also: an independent audit's 22 findings fixed (hostile Alembic files, cache arithmetic, topology loading, texture reads, export rollback), the toolchain's new clippy lints cleared, every new string in all 29 languages, 255 commands.

## v0.18.0 · 2026-11-02

Phases 16, 17 and 18, plus the solver work carried from v0.15.0, released together. The plan names v1.0.0 for Phase 18, but its exit (every parity row landed or explicitly deferred) is not met: 92 rows are landed, 3 deferred and 30 partial, so this is v0.18.0.

Workspace (Phase 16):

- Library drawer with roots, kinds, search, tags, thumbnails and insert.
- Snapshots with 3D thumbnails, restore and compare.
- Garment components with named ports, joins, swap and a port check (the drafted T-shirt's sleeve swaps for a sleeveless variant and back).
- Crash recovery: the service keeps a journal of commands since the last autosave and offers to restore it on the next start (checked by killing the service during a drape).
- Named layouts that persist; settings, shortcuts and layouts export and import.
- Key Hints, and per-scope conflict detection in the Shortcut Editor.

Agents and family (Phase 17):

- A Python package, `python/formfabric`, with every command as a function and in-process and HTTP backends.
- Python plugins with argument validation and timeouts, and a sample drape-and-export plugin.
- Live Link: a USD layer rewritten while draping, for Unreal's USD Stage (untested against Unreal).
- The packaged engine serves MCP and agents correctly; 232 MCP tools.
- Drafts for formcompiler (`apps/formfabric.json`), the formportal catalogue and product entries, and a GoF hand-off proposal, in `docs/integration`.
- A VERSION file with a version check across every site, and `build_app --dry-run`.

Documentation (Phase 18):

- README, a 19-page wiki in `.docs/wiki`, and updated CLAUDE.md and AGENTS.md.
- A NOTICE audit of every distributed dependency (433 Rust crates, 6 npm and 22 Python packages, all permissive).
- A status for every parity-matrix row; current open gaps in 15-OPEN-GAPS.

Solver:

- Self contact is stable on sewn garments in motion and on at every preset. On the walk, seams stay within 3.3 mm and no cloth goes inside the body. Before, Quality exploded with 177 mm moves and 51 mm seams. The T-shirt still shows up to 61 intersecting pairs.
- Desktop builds use every core for both solvers. On the 2-core sandbox, 5,041 vertices went from 206 ms to 150 to 180 ms of CPU per frame; the 8 ms and 50 ms targets are not met there.
- GPU path: hinge gradients and collisions now match the CPU. The reported wind and layer bugs were test artefacts.

Security and fixes from the release audit:

- The library is confined to its roots, and its index recovers from corruption.
- Component and snapshot files are validated.
- Crash recovery cannot be taken over by a second running backend.
- The Python client sends the window token only to loopback addresses.
- Paths written to the Codex config are escaped.
- Build scripts use `npm ci`.

## v0.15.0 · 2026-11-02

Phases 13, 14 and 15, plus the drape problems reported from testing v0.9.0, built together and released as one version.

Fixed from the owner's report:

- **Collisions:** contact only searched within the 3 mm skin offset, so cloth that got deeper was never pushed out (garments sank 12 to 38 mm into the body). Every substep now reaches 40 mm and clamps the approach to the body. Penetration is 0 mm at every sampled frame of every sample garment and of a 120-frame walk.
- **Shrink-wrap look and seams:** on sewn garments the implicit solver never converged. The cloth crumpled and rode up onto the shoulders, which looked like shrink-wrap. Drapes of sewn garments now use block descent by default. The drafted T-shirt hangs to the hip with seams within 4 mm and the neckline within 13 mm of the neck.
- **Space did nothing:** on a garment the drape runner starved state reads, so the window never saw a frame. The first frame now arrives in 0.3 s.
- **Claude Code dock lag:** the chat pane relaid the page on every streamed token (500 messages took 288 s under 4x CPU throttling, now 5.7 s). The terminal output is batched, its backpressure is acknowledged by bytes, and dragging the dock no longer re-renders the 3D and Pattern Views on each step.

New:

- **Sample garments:** File, Open Sample drafts a T-shirt, A-line skirt or sleeveless dress from the current body's measurements.
- **Animation:** BVH, glTF and FBX motion import with retargeting and lead-in; key tracks for body pose and measurements, wind, panel state and fabric; recorded cache layers saved in the project; playback, scrubbing and body morph; a timeline dock.
- **Export:** OBJ, glTF, GLB, FBX, USD, MDD and PC2 with UVs, materials, thickness and the animated cache, checked in Blender 5.2. Also UV layout with UDIM tiles and a UV Editor, field-aligned quad remeshing with seam-matched borders and retopo guides, baked normal, AO and displacement maps, and game-ready export.
- **Visualization:** strain, stress, pressure, fit, contact and thickness maps; compare maps; 3D length, circumference and distance measures; stage lights with shadows, HDRI and ground; saved views; fur; schematic SVG and PDF export; snapshot, video and turntable capture.
- **3D tools:** Style Lines (stiffen or fold bands) and Fit Shell.
- **GPU solver:** opt-in through the solver device setting.

Not yet:

- The walk keeps the T-shirt out of the body, but the cloth passes through itself in 92 of 120 frames (the Quality preset's self contact is unstable on sewn garments).
- CPU speed is far from the targets: about 15 to 22 ms per frame at 676 vertices, about 200 to 260 ms at 5,000.
- The GPU path pushes wind the wrong way and lets layers interpenetrate.
- Alembic export is deferred.

## v0.12.0 · 2026-11-01

Phases 10, 11 and 12, built in parallel and released together.

Phase 10, solver:

- An implicit solver (Gauss-Newton with preconditioned conjugate gradients) is now the default. It converges: a hanging 1 m square stays within 0.007 mm of the reference after 3 s.
- Cloth self contact, Untangle, and layer order from each panel's layer.
- Presets: Fast, Normal, Quality and Final.
- A GPU solver on wgpu compute, checked against the CPU on a hanging square. It is not yet used by Drape.
- Not yet met: speed on large garments (about 22 ms per frame at 676 vertices and 273 ms at 5,041 on the Normal preset), and GPU self contact.

Phase 11, 3D editing:

- Pinch; box and lasso pins; Freeze, Disable, Stiffen, Hold Shape and Shrink per panel; Wind with an arrow in the 3D View; Fold Place; Body Tape.
- Refit to another body by blend, measurement sweep or re-drape.
- A seam-closing phase at the start of a drape.
- Choice of solver method and device.
- Not yet met: a whole shirt hanging cleanly on the shoulders, and Refit leaving no cloth inside the new body. Style Lines and Fit Shell move to Phase 13.

Phase 12, trims:

- Buttons and buttonholes with fastening; zippers.
- Topstitch and puckering.
- Edge finishes: piping, binding, elastic (shirring), tape, bond, press and crease.
- Prints, quilting, rip, mend and fray.
- Imported trim meshes.
- All of it works in the Pattern View, the 3D View, the inspector and MCP, with undo that follows seam edits.

Security and fixes from two independent audits:

- The engine and service now use a per-launch window token from the desktop shell. It is never inherited by terminal or agent processes and never appears in a URL.
- Host checks against DNS rebinding.
- Import caps on file size, vertex and triangle counts, and glTF buffers confined to the model folder.
- Bounded simulation calls; undo history capped by size.
- Quilting no longer explodes the drape.
- Placement wraps panels around the body.
- Seams close relative to the cloth's stiffness.

## v0.9.0 · 2026-11-01

Phases 7, 8 and 9, built in parallel and released together.

Phase 7, solver and drape:

- A CPU cloth solver (Vertex Block Descent) with an orthotropic membrane, directional bending with buckling, seams, fold lines, pins, grab, pressure, body and primitive collisions with friction, optional self collision, and an implicit conjugate-gradient reference for comparison.
- Drape from the window or MCP: on and off with Space, Step, Reset, Normal, Fast and Fine presets, pins, grab while draping, Apply.
- Not yet met: the plan's 2 mm accuracy against the reference and interactive speed on large garments (see BUILD_NOTES); Phase 10's GPU solver addresses them.

Phase 8, sewing:

- Seam, Free Seam, Multi Seam, Edit Seam, Seam Fold, Seam Tension, Seam Side, Seam Check, Tack, Pleats and Gather, in the Pattern View and over MCP; seam lines in 3D.

Phase 9, bodies and placement:

- Default female and male bodies from MakeHuman community assets via MPFB2 (CC0 1.0), and formfabric's own Basic Form.
- Import OBJ, glTF and GLB with skins, and FBX on desktop; the Body Editor resizes to target measurements; A, T and joint poses; skin offset and friction.
- Placement volumes and points from the skeleton, Place Panel with wrapping, Auto Seam proposals.

Security and fixes from an independent audit: engine and terminal calls only from the window or with the in-app token; absolute paths, required extensions and atomic writes; size caps on project, fabric and DXF files; control characters refused in names; engine panics no longer stop the service; stream connection limits; dropdowns and caption buttons update in place; per-item shortcut reset.

## v0.6.0 · 2026-11-01

Phases 4, 5 and 6, built in parallel and released together.

Phase 4, pattern tools:

- Seam allowance with miter, square, round and mirror corners and per-segment widths; offset outlines.
- Notches (slit, V, T, U) that stay in place through point edits and transforms; grain lines; fold and dart roles on inner lines with fold angle and strength; match lengths.
- Darts on the outline and internal darts, slash and spread, Mirror Edit and Instances with linked copies that undo with their source, unfold, spiral, trace.
- DXF-AAMA (ASTM D6673) and plain DXF import and export.
- Eleven new Pattern View tools with keys and Exact Input; the Inspector edits seam allowance, notches, inner roles and links.

Phase 5, meshing and 3D View:

- Constrained Delaunay meshing of every panel at its particle distance, minimum angle 20 degrees, with per-segment vertex counts ready for seams.
- Meshes stream from the native engine to the 3D View as panels change.
- The 3D View draws meshed panels with their fabric's front and back surfaces, four view styles, stats, view presets, picking shared with the Pattern View, and a placement gizmo.

Phase 6, fabric:

- Fabrics with physical properties in SI units, 15 presets traced to measured data (8 marked provisional), Fabric Lab, looks with PBR maps, colorways, `.ffab` files.
- The Fabric panel beside the Inspector.

Fixes: drag start no longer spikes; menus update in place; the i18n check reads the real tables and every string is translated; projects reopen bit-exact; enhanced selects show one control.

## v0.3.0 · 2026-10-31

Phase 3, the pattern core.

- Pattern View: draw and edit panels on a millimetre grid with ten tools (Transform, Edit, Draw Panel, Rectangle, Ellipse, Inner Shape, Inner Line, Split, Curvature, Measure), Bezier curve points, snapping, rulers and framing.
- Exact Input for every tool, with arithmetic in numeric fields.
- Drags preview in the in-page engine and land as one undo step.
- Inspector for name, position, rotation, grain, particle distance and layer, with perimeter and area.
- Split workspace with Pattern View, a 3D View floor and a resizable splitter; 2D, split and 3D layouts.
- 24 pattern commands in the engine, reachable from the window and over MCP.
- Interface strings translated into 27 languages.
- Fixes: change events only when the document changes; Mod+Shift shortcuts fire; the installer builds the preview engine.

## v0.2.0 · 2026-10-31

Phase 2, the engine skeleton.

- Rust engine workspace with one command registry that drives menus, palette, shortcuts, Exact Input dialogs and MCP; typed undo history.
- `.ffbrc` project files: save and reopen, unknown entries preserved.
- The `ffb_engine` Python module behind the service, a wasm build for in-page previews, and the binary frame stream the solver will use.
- MCP over stdio and HTTP generated from the catalogue; harness and modeling skills kept in sync with it.
- CI checks on `main` and `compile_v*` branches.
- Recent projects from the service, native Open and Save dialogs in the desktop app.

## v0.1.0 · 2026-10-31

Phase 1, the family shell.

- Launcher and setup scripts for macOS, Linux and Windows, including the install, install-desktop and desktop build verbs formcompiler runs.
- Tauri 2 desktop shell with the family splash, reveal and title bar, and the `.ffbrc` file association.
- FastAPI engine service with the events stream, HTTP and stdio MCP, and the terminal, Claude Code and Chat services.
- The window shell: 28 themes, 30 languages, menus, palette, shortcut editor, status bar, launcher home screen, Preferences.
- The terminal, Claude Code and Chat dock.

## v0.0.1 · 2026-10-31

The planning release. No application code yet.

- The formfabric encyclopedia of Marvelous Designer in `docs/encyclopedia/`: 16 research chapters from primary sources, an index, a parity matrix mapping every feature to a formfabric module, name and build phase, and the list of open gaps.
- Apache-2.0 license, copyright 2026 NodeAgentc, Inc., with the trademark notice.
