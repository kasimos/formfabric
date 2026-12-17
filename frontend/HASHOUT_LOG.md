# HASHOUT_LOG · frontend

Living context for the window. What would be comments in `frontend/` lives here, newest first. Read before editing.

## v0.48.2 · 2026-12-17 · consent prompt attention (kasimos, #48)

- `agent/agent-link.ts` :: `attention` - when a new MCP consent question appears, the desktop window requests critical user attention (flashes the window and taskbar button on Windows, bounces the dock on macOS, urgency on Linux) and clears it when the person answers, the question disappears or the link stops. Uses the already-granted `core:window:allow-request-user-attention` permission; no new strings.
- `styles/agent.css` :: `.ff-consent` - the consent overlay sat at `--z-modal` (1000), below the fixed Home root at `--z-home` (10000), so questions raised while the person was on Home were rendered behind it and looked missing. It now uses `--z-overlay-modal`, above Home and the other modal bands.

## after v0.48.1 · 2026-12-16 · Vite 8.3.8, no version change

- package.json, package-lock.json :: GHSA-p4f5-76q4-ffq7 (critical): Vite 8.3.0 to 8.3.6 lets a dev server exposed to the network run code sent to it, and `npm audit` reported it on 8.3.5, against the family rule of zero audit findings. Vite moves to 8.3.8, still an exact pin; 8.3.7 has the fix and 8.3.8 is the newest 8.3 release. Not 8.4.x, so the window stays on the minor it was built and checked with. The dev server was never exposed (`server.host` is false) and Vite does not ship in the app, so no user was at risk.
- The lockfile is npm's output (`npm install --save-exact vite@8.3.8`); it also moves Vite's own dependencies (rolldown 1.2.16 to 1.2.19, @rolldown/pluginutils 1.0.1 to 1.1.2) and adds rolldown's optional wasm32-wasi binding with its helpers.
- Checked: `npm ci`, `npm audit --audit-level=low` (0 vulnerabilities), `npm run typecheck` and `npm run build` pass.

## v0.48.0 · 2026-12-15 · titlebar, providers, Model Assistant, Android

- index.html boot script :: decides the chrome before first paint. In Tauri: macOS gets `has-overlay-titlebar` and `has-native-menus`; elsewhere `window.__FFB_TITLEBAR__` (set by the shell's initialization script) gives `has-desktop-titlebar` or `has-caption-buttons`. On Android `__FORM_PLATFORM__` gives `data-platform="android"` and `data-form`. `has-caption-buttons` reserves the caption buttons' width in the titlebar, so nothing moves when `CaptionButtons` mounts.
- ui/caption-buttons.ts :: `titlebarMode()` is `own`, `desktop`, `mac` or `none`. The buttons, the drag on empty titlebar space, double-click to maximise and eight resize grips (`cv-edges`, hidden while maximised) work only in `own`. `useDesktopTitlebar(on)` calls `titlebar_set`, which writes the setting and sets the live window's decorations; the next start builds the window that way. The old `formfabric.customTitleBar` and `formfabric.menusInWindow` keys are no longer read.
- ui/native-menu.ts :: macOS only, always; a failed build no longer drops `has-native-menus`, so no menu bar is ever drawn in a macOS window.
- ui/providers.ts :: `providerSettings()` builds Preferences, Providers in place: the provider select and the model datalist are patched by key, the key line and the status line have reserved heights. A custom provider is `custom-N`; removing one clears its key first. `ff:providers` tells the Model Assistant tab about changes.
- ui/model-assistant.ts :: the dock's own tab `model-assistant`; the log only appends lines. `app.model_assistant` opens the dock and clicks the tab by its title, as the dock module has no public select for own tabs.
- dock-adapter.ts :: `strings.grok` relabels the module's Grok as Grok Build; OpenCode and Ollama are extra builtin kinds whose labels come from the engine's status rows. The shared dock module is unchanged (2.3.1).
- ui/android.ts, ui/termux.ts, styles/android.css :: the bridge `FormfabricAndroid` answers through `__formfabricAndroidDone(token, text)`; `__formfabricOpen(paths)` opens shared files after the engine is up. On Android the dock offers only the Model Assistant and Termux agents tabs. The titlebar becomes a flex row that scrolls sideways; tablet and phone get 48 px rows, 40 px menu buttons and menu items. A phone starts on Pattern Only when the layout was split. Exports (`ANDROID_EXPORTS` in app.ts) and Save a Copy to the Device hand the written file to the save sheet.
- ui/ollama.ts :: the Android dock's Ollama tab reaches an Ollama server by its address (on the device in Termux or on another computer): Load Models saves the address to the Ollama provider and reads its model list; choosing a model makes Ollama the active provider. Its select is `data-native` and its labels are strings the tables already hold.
- Strings: 41 new ones in all 27 full tables (providers, Model Assistant, Termux agents, the titlebar setting, the install commands, Save a Copy to the Device).

## v0.43.0 · 2026-12-13 · FormShot

- viz/formshot.ts :: `FormShot` · a `Pop` after Schematic: a status note (fixed 22 px line, text changed in place), Send to FormShot, Keep in step (toggles `formshot.send {follow: true}` and `formshot.stop`, marked `is-on` while following; the toolbar button is marked too). Status is read when the menu opens. The camera sent is the orbit camera's eye and target with the focal length for the same horizontal angle on a 36 mm sensor: `36 / 2 / tan(hfov / 2)`, `hfov = 2 atan(tan(fov / 2) aspect)`.
- Eight strings in all 27 full tables: FormShot, Send to FormShot, Keep in step, FormShot is not running, FormShot is ready, Sent to FormShot, Keeping FormShot in step, Render in FormShot, the photoreal renderer.

## v0.42.1 · 2026-12-13 · seams and figure colours

- view3d/scene.ts :: `Scene.weld`, `rimOf` · runs in `upload` when any draped panel (not moved by placement) changed. Normals are recomputed for every such panel, then each rim vertex averages its normal with rim vertices of other panels within 0.75 of the rim edge length (at most 16 mm), weighted by closeness, skipping partners facing more than about 78 degrees away (a fold, not a seam). A rim vertex within 4 mm of the nearest point on a partner's rim edge moves halfway to it, so both sides meet: the solver's 1 to 2 mm seam gap no longer shows the backdrop or darkens under occlusion. Display only; the engine's positions are untouched. Sub-pixel cracks can remain where the two sides' vertex spacing differs.
- view3d/source.ts :: `bodyColors` · when a body's topology arrives, `body.colors` is fetched once and applied only if the body and vertex count are unchanged.
- view3d/scene.ts, renderer.ts · attribute 4 is the figure colour (normalised bytes); disabled it reads the generic value, which `create` sets to (0, 0, 0, 0), and the shader uses the colour only when alpha is 1. The generic value is context state, not VAO state, hence set on every create.

- view3d/studio.ts :: `VIEW_LOOKS`, `studioStage`, `studioFloor`, `studioCove`, `studioSH` · four built-in looks (studio, hero shown as Dark studio, outdoor, flat shown as Plain). Each is three directional lights, an exposure, a floor colour, a cove gradient and a sky function. `studioSH` projects the sky onto nine spherical-harmonic coefficients with the same band weights stagegl uses for an environment image (1, 2/3, 1/4 after the pi factors), so the shader has one irradiance path. A document stage that is active (lights or an environment) always wins over the look: `StageGL.effective()`.
- view3d/stagegl.ts :: `drawCove` · a seamless backdrop (cylinder plus a quarter-round sweep into the floor) drawn before the ground; the ground's studio branch (`uSolid`) fades to the cove colour between 3 % and 16 % of the floor radius and keeps cast shadows visible through the fade with `alpha = max(fade, 0.85 * (1 - shadow))`.
- view3d/fx.ts :: `shadowSoft` · 12 Poisson-disc taps rotated per pixel by a hash, radius in shadow-map texels (2.5 on meshes, 7 on the floor). The rotation trades banding for fine noise.
- view3d/renderer.ts · lit branch: wrapped diffuse (0.45 skin, 0.25 cloth), GGX specular, Charlie sheen for cloth (Estevez and Kulla, Production Friendly Microfacet Sheen BRDF, 2017, the same distribution glTF's KHR_materials_sheen names), spherical-harmonic environment, then exposure and the Khronos PBR Neutral tone map (KhronosGroup/ToneMapping, PBR_Neutral, start of compression 0.8 minus 0.04, desaturation 0.15) and the sRGB curve. State and selection tints are mixed in gamma space so they read the same as before.
- view3d/renderer.ts :: `weaveNormal` · a procedural weave bump in panel-local millimetre UVs (pitch 0.9 plain, 1.2 twill, 1.6 knit, 0.5 satin, 2.5 leather), faded out with `fwidth` once a thread is smaller than a pixel so it never shimmers. `look.ts` :: `weaveOf` picks the weave from the fabric name and kind.
- view3d/post.ts :: `Post` · screen-space ambient occlusion. The world draws into a 4x multisampled colour and depth buffer; colour and depth are resolved by blit; 14 spiral taps at half resolution reconstruct view positions from depth through the projection (`uProj` = proj[0], proj[5], proj[10], proj[14]); the normal comes from depth differences; a 9-tap separable blur weighted by depth; composite `color * mix(1, ao, 0.75)` onto the canvas in the same frame. Radius 90 mm in world units. Off in orthographic and mesh views and in snapshots (`renderSnapshot` draws straight to its own target). If the program fails to compile the view draws without it.
- view3d/hud.ts · the Lighting segment (Studio, Dark studio, Outdoor, Plain) sits after the views; the choice persists under `formfabric.view3d.look`. The five strings are in all 27 full tables.
- Verified under 4x CPU and network throttling: the 3D view opens on the studio with no blank frame, and each look switch goes from the old image to the new one with nothing between.

## unreleased · 2026-12-09 · the form-mcp standard

- engine/window-key.ts :: `liftCode`, `claimCode`, `dropCode` · at load the page lifts `#claim=<code>` into sessionStorage and removes it from the address bar with `history.replaceState`; the claim posts `{code}` and the code is dropped afterwards whether the claim worked or not. With no code nothing is claimed. The key itself stays in sessionStorage as before.
- agent/agent-link.ts :: `AgentLink` · three buttons (Decline, Allow, Always for this tool; Always hidden when the server does not offer it), the server's question text after "Outside agent: <name>.", answers posted as `{id, choice}`. The buttons are disabled for one second whenever a new question appears, so a question that swaps in under the pointer cannot be answered by the click meant for the last one.
- agent/chat-pane.ts :: `ticketed` · Chat pictures load through a 60 s ticket from `/api/window/ticket`; `img.src` never carries the window key.
- New string: "Always for this tool", in every table.

## v0.34.0 · 2026-12-11

### The agent dock 2.3.0

- `dock/` · the family's shared module 2.3.0, copied whole with its `MANIFEST.json` and `CONTRACT.md` (Module 2.3.0: Grok, Install buttons, Claude Code as the first tab). `setup/agents.py` :: `DOCK_VERSION` and the engine's `DOCK_CONTRACT` are 2.3.0; the manifest's dock tab list ends with `grok`. An adapter written for 2.2.x compiles unchanged; the only change without adapter work is the first tab: Claude Code when it is installed, a shell otherwise.
- `dock-adapter.ts` :: `install` calls `agents.install`, so the dock shows Install buttons for missing programs (More agents rows and Claude Code's note) and opens the program when its install tab ends. `shell/window-commands.ts` adds `app.install_claude`, `app.install_codex`, `app.install_cursor`, `app.install_antigravity`, `app.install_grok` (palette: "Install Claude Code" and so on), which send `ff:dock-install`; `app.ts` passes it to `dock.install(kind)`. The module's three new sentences (`Install {program}`, the installing and installed notes) and the five labels are in all 27 full tables.

### The applications menu entry (Linux AppImage)

- `shell/desktop-entry.ts` :: `announceDesktopEntry`, `setDesktopEntry`, `onDesktopEntry` · after the window is revealed, `app.ts` asks the shell for `desktop_entry_status`; when the outcome is `added` (the first start of an AppImage), one toast says so with a Remove button (the toast's own `actions`, 15 s), which calls `desktop_entry_set(false)`. The sentence names Preferences, formfabric's name for Settings. Preferences, Workspace, Window has the switch "Add to the applications menu (AppImage)", hidden unless the shell reports an AppImage; it follows the shell's state, so the Remove button and the switch agree. Outside the desktop app nothing is asked and the row stays hidden. The five sentences are in all 27 full tables.

### Themes: 26, FORM-DARK and the FormFabric accent

- `ui/themes.ts` :: `THEMES`, `RETIRED`, `themeProfile`, `accentInk` · the picker offers exactly 26: FORM-DARK (the family's copy of FormPortal's AMOLED theme), the 13 themes formfabric has of its own (90s, Duck, Pro Dark to Soft Dark), and 12 of the family set it had; 9 are light. Deep Ocean, Rose Noir, Terminal Green and High Contrast, family dark themes at the end of the family list, leave the picker but stay in `RETIRED`, which `readChoice`, `applyTheme` and the pre-paint script still read, so anyone who saved one keeps it.
- New people get FORM-DARK and the FormFabric hue `#eda146` (FormPortal's `design/app-hues.json`); `index.html` and `tokens.css` carry the same defaults so the first paint matches. A saved choice is read as before (`APPEARANCE` stays 3), so existing themes and accents are untouched.
- AMOLED Black is true black: `--bg-tertiary` is `#000000` in the theme and the pre-paint profile, and `:root[data-oled]` sets `--surface-2`, `--surface-raised` and `--group-head` to `#000000`, so panels, raised rows and group heads are black too (FORM-DARK, also `oled`, gets the same surfaces).
- `--accent-contrast` is black or white by contrast with the accent (`accentInk`, WCAG luminance; the pre-paint script computes the same before first paint). `--accent-ink` already names accent-coloured text here, so the readable ink has its own name. Every rule that paints the solid accent behind text uses it: primary buttons and their hover, open submenus and hovered menu items with their shortcut keys, the active Preferences rail tab, and Drape's running button. `--text-on-accent` stays for the danger close button. With `#eda146` the ink is black.
- Light or Dark (`app.theme_toggle`) and the title bar's theme button go from Light back to `DEFAULT_THEME` (FORM-DARK), not the fixed Studio Dark, and Preferences' Dark theme default (`themeDark`) is `form-dark`; a saved `themeDark` is read as saved.

### Interface size

- `ui/ui-scale.ts` is the family's file. `main.ts` calls `bootScale()` first, before the window is claimed or anything is drawn: in a browser tab it sets CSS `zoom` on the root from `formai.uiScale`; in the desktop app it does nothing, because the shell has already applied the page zoom as the page loaded.
- Preferences, Interface, Interface size: a select with the presets 75, 90, 100, 110, 125 and 150% (Custom when the value is none of them) and `Custom size (%)`, a number from 50 to 200 in steps of 5; both follow `UI_SCALE_EVENT`, so a key or menu change shows at once, and `show()` reads the value each time the dialog opens. `app.ts` calls `syncScale()` after the reveal so the window's copy matches the shell's file.
- `shell/window-commands.ts` :: `app.zoom_in`, `app.zoom_out`, `app.zoom_reset` (Zoom In, Zoom Out, Actual Size; keys `Mod+=`, `Mod+-`, `Mod+0`), at the top of the View menu. The keys go through the command table like every other shortcut, so the native menu's accelerators and the page do not both run them (`native.claim`), and the person can rebind them. A chord the table does not hold (`Mod++` with Shift, `Mod+_`) falls to `scaleChord` in the same keydown handler. No canvas uses these chords: the pattern view and the 3D view zoom with the wheel, and the 3D view's `Alt+0` is unchanged. The seven sentences are in all 27 full tables; the View menu is named as each table names it.

### Home side panel and About

- The Home side panel header already had FormDeck's `fd-home-brand` shape and measures (`.cv-home-brand`: the FormFabric mark at 26 px, the name, "by nodemode.ai" in the muted 12 px type, 36 px tall). The name now reads FormFabric, the app's name as the window title and About give it, instead of the lowercase repository name. About already shows `Version ${VERSION}` from `version.ts`.

## v0.33.0 · 2026-12-06

### workspace/assist · the Assistant drawer (AssistDrawer, api.ts)

- refers-to: workspace/assist/drawer.ts :: `AssistDrawer`; workspace/assist/api.ts :: `cleanArgs`, `draftCalls`, `ask`, `loadCatalogue`; workspace/layout.ts (one import line after objects); styles/pattern.css (bar grid 9 controls, `.ff-as-toggle` column 11, zoom 12); shell/layouts.ts `DRAWERS`; shell/menus.ts Window list; objects and library drawers' close-on-other-toggle selectors
- kind: rationale
- The drawer follows the Object Browser's shape: toggle inserted before the zoom label into a column the grid already reserves, so the async mount moves nothing; opening yields the other `.ff-body > aside[data-k]` drawers through their close buttons; open state and tab in localStorage behind try/catch.
- Every form, result skeleton and list is built once. An answer writes text with `setText` and lists with `patchKeyed`; the previous answer stays until the new one is ready, and `delayedIndicator` dims the result area only after 300 ms, so a fast answer never flashes. The result area has a reserved minimum height and starts with `data-empty="1"` (children hidden by visibility, not removed). The error line and the English note keep their height when empty or hidden (`.ff-as-foot[hidden]` is `visibility: hidden`).
- Pickers start with one placeholder option and are filled once from `GET /api/assist` the first time the drawer opens; the selected value is kept when the options arrive.
- Answers come from the service in English; only the drawer's own labels go through `t()`. The note "Answers are in English" shows in every language but English.
- Draft into garment sends one `pattern.rectangle` per piece through `deps.engine.call` (each an undo step), enabled only when the plan has rectangles and the catalogue has `pattern.rectangle`.
- Verified with Chrome at 4x CPU slowdown and 150 ms latency on the built app: the form did not move while answers arrived, the bar's buttons kept their positions, and the draft made 6 panels for a saree blouse.

## v0.32.0 · 2026-11-30

### ui/menu.ts, shell/home/index.ts · right-click and other pointer menus take the floor, the cap and the hint (barFloor, PopupMenu.openAt, Home.openMenu)

- refers-to: ui/menu.ts :: `barFloor` (before `MENU_MORE`), `PopupMenu.openAt`; shell/home/index.ts :: `Home` constructor (`menu`, `menuList`), `wire` (scroll and resize listeners after the menu's `contextmenu`), `openMenu`
- kind: rationale · removed-code
- FORM-MENU-OVERLAP-FIX 1.2.0 rule 5 and section 3b. `barFloor()` is the bottom of `.cv-menubar` plus 4 pixels, or 4 when the bar is not drawn (`has-native-menus` hides it, so its height is 0). A pointer menu still opens at the pointer, below and right, flipped above or left when there is no room, but its top never goes above that floor, it takes `menuCap(floor)` before it is measured, and it shows the hint. Its submenus read the same floor through `root()`, so every opened menu now has one and the `null` branch in `openBeside` is only a guard.
- Pointer menus found: `PopupMenu.openAt` without `below` (no caller today, kept ready) and the Home card menu (right-click on a garment card, or its more button). The card menu is a `.cv-menu` too, so it takes the same list and pill; it keeps its own clamp-at-the-pointer placement with the floor added, and closes on `resize` so a stale cap is never kept. Left alone: the timeline key menu (`.ff-an-menu`, six fixed rows placed inside the animation dock, which sits under the bar), the select dropdowns (`ui/dropdown.ts`, opened at their control) and the map popover (`.ffz-pop`, placed by CSS under its button).

```ts
    if (below) capMenu(this.panel, y); else this.panel.style.maxHeight = '';
    const top = below ? y : Math.max(4, Math.min(fitsBelow ? y : y - h, window.innerHeight - h - 4));
```

```ts
    this.menu = el('<div class="cv-menu cv-home-menu" role="menu" hidden></div>');
    this.menu.textContent = '';
      this.menu.appendChild(b);
    this.menu.style.top = `${Math.round(Math.max(4, Math.min(y, window.innerHeight - h - 4)))}px`;
    (this.menu.firstElementChild as HTMLElement | null)?.focus();
```

### ui/menu.ts, styles/shell.css · the more-below hint (MENU_MORE, menuMore, PopupMenu.list, PopupMenu.showMore; .cv-menu-list, .cv-menu-more)

- refers-to: ui/menu.ts :: `MENU_MORE`, `menuMore` (after `capMenu`), `PopupMenu` constructor, `setItems`, `items`, `showSub`, `openAt`, `openBeside`, `showMore`; styles/shell.css :: after the glass `.cv-menu-sep` rule
- kind: rationale · removed-code
- FORM-MENU-OVERLAP-FIX 1.2.0 rule 8 and section 3a. The menu card is see-through glass, so the rows move into their own scroller, `.cv-menu-list`, and the mask goes on the list: the bottom rows fade into the card's glass, not into a painted band. The card keeps `max-height` and stops scrolling (`.cv-menu:not([hidden])` is a flex column with `overflow: hidden`). `.cv-menu-more` is the 56 by 12 pill, 6 pixels above the bottom, on `--glass-bg` and `--glass-border`, `pointer-events: none`.
- `menuMore(panel, list, on, instant)` sets `has-more` while rows remain below the list's bottom. `instant` sets `no-fade` around the change and reads a computed style so the class lands with no transition: `openAt` and `openBeside` call it while the card is still `visibility: hidden`, so a menu opens with the hint in place and never fades it in. The list's `scroll` calls it with the transitions: 160 ms out at the last row, 490 ms back in (the timing of the state being entered). `--menu-more` is a registered `@property`, so the mask animates; `has-more` adds `scroll-padding-block-end` so a row focused by the arrow keys stops above the fade. Reduced motion drops the transitions.
- Everything that read rows or `scrollTop` from the panel now reads the list; nothing outside `ui/menu.ts` read either. Bar menus and their submenus show it here; pointer menus get it with their floor below.

```ts
    this.panel = el<HTMLElement>('<div class="cv-menu" role="menu" hidden></div>');
    this.panel.addEventListener('scroll', () => { if (this.panel.scrollTop !== this.subTop) this.closeSub(); }, { passive: true });
    this.panel.replaceChildren();
    this.panel.appendChild(sep); this.panel.appendChild(node); this.panel.appendChild(node);
  items(): HTMLButtonElement[] { return Array.from(this.panel.children)...
    this.subTop = this.panel.scrollTop;
    this.panel.scrollTop = 0;   // openAt and openBeside
```

### ui/menu.ts · bar menus and their submenus keep under the bar, at most three quarters of the window (menuCap, capMenu, PopupMenu.floor, openAt below, openBeside)

- refers-to: ui/menu.ts :: `menuCap`, `capMenu` (after `isSub`), `PopupMenu.openAt` (the `below` branch), `PopupMenu.openBeside`
- kind: removed-code · rationale
- FORM-MENU-OVERLAP-FIX 1.2.0, group B. A bar menu already opened at its button's bottom with `below`, but its cap was the room to the window bottom with a 160 pixel minimum, so in a short window the minimum pushed the menu past the window, and nothing held it to three quarters. Submenus clamped their top to 4 pixels from the window top, so a long submenu of a bar menu rose over the bar.
- `menuCap(top)` is `min(75% of innerHeight, innerHeight - top - 4)`, never below 0. `capMenu(panel, top)` sets it as the inline `max-height` while the panel is still `visibility: hidden`. The cap is the card's whole height: `styles/tokens.css` makes every box `border-box`, so padding and border are inside it. A first cut subtracted them as if the card were `content-box` and made every capped menu 14 pixels shorter than the cap; it was measured and removed in the same release.

```ts
export function capMenu(panel: HTMLElement, top: number): void {
  const s = getComputedStyle(panel), edge = parseFloat(s.paddingTop) + parseFloat(s.paddingBottom) + parseFloat(s.borderTopWidth) + parseFloat(s.borderBottomWidth);
  panel.style.maxHeight = `${Math.max(0, menuCap(top) - (edge || 0))}px`;
}
```
- `openAt(x, y, true)` keeps `floor = y` on the root menu. `openBeside` reads the root's floor, caps from it and never places a submenu above it. A pointer menu has `floor = null` here, so its submenus keep the old clamp until the right-click change below.

```ts
    this.panel.style.maxHeight = below ? `${Math.max(160, window.innerHeight - y - 8)}px` : '';
```

```ts
    const w = this.panel.offsetWidth, h = this.panel.offsetHeight, pad = 4;
    const y = Math.max(pad, Math.min(row.top - pad, window.innerHeight - h - pad));
```

### About FormFabric · Third-party notices (ui/notices.ts thirdPartyNotices new; app.ts AboutDialog; engine/service.ts fetchNotices; styles/dialogs.css .cv-about-notices, .cv-about-notices-text)

The About dialog (520 px wide, was 380) ends with a closed `details`, Third-party notices, holding `THIRD-PARTY-NOTICES.txt` as the engine serves it (`/api/notices`). The text, about 1.2 MB, is fetched the first time the section opens, not with the dialog, and kept; a failed fetch says where the same file is and is asked again on the next opening. The `pre` has a fixed 320 px height from the start and scrolls inside itself, so the arrival of the text moves nothing; it carries `data-no-i18n` so the page translator leaves the licence texts alone. The three strings are in every table.

## v0.30.0 · 2026-11-20

### themes · AMOLED Black and the oled flag (ui/themes.ts THEMES['amoled'], ThemeProfile.oled, applyTheme)

- A true-black theme for OLED screens, where a `#000000` pixel is off, as in `/home/claude/form/work/AMOLED_SPEC.md` (FormTxt is the reference). High Contrast is not that theme: its panels are `#0a0a0a` and `#161616` and its borders are bright. AMOLED Black puts `--bg-primary`, `--bg-secondary`, `--bg-node` and `--canvas-bg` at `#000000` and tells panels apart by `--border-color` `#262626` and `--border-light` `#3a3a3a`. `--bg-tertiary` stays `#141414`: inputs and fields use it as their only fill. Text is `#ededed`, `#a6a6a6`, `#858585` (17.9, 8.6 and 5.7 to 1 on black). The accent is the user's own. The profile is FormVis's row byte for byte, `--grid-color` `#262626` included; no `--node-shadow` (a shadow on black shows nothing).
- `oled: true` makes `applyTheme` set `data-oled` on `html`, and remove it for every other theme, touching the attribute only when it changes. CSS hangs the true-black exceptions on `data-oled`, never on the theme id, so another OLED profile only needs the flag.
- The Preferences swatch grid and the Dark theme list are built from `THEMES`, so they list it with no other change. Its name is translated in the 27 full language tables (es-MX and fr-CA take es and fr); no speaker has read them.
- The Pattern View, the 3D View, the UV view and the guides read `--canvas-bg`, `--border-color` (the pattern grid) and the text colours when `nm:ui-settings-changed` fires, so the canvases are black and the grid is `#262626` with no change of theirs.

### index · the OLED flag before first paint (index.html, the inline theme script and the critical style)

- `PROFILES` and `LIGHT` are a second copy of `THEMES` in `src/ui/themes.ts`; a theme in one table and not the other paints Studio Dark first and then switches. `OLED` is the same kind of copy for the `oled` flag: the script sets `data-oled` on `html` before first paint, so the rules below apply on the first frame. The eleventh column of a `PROFILES` row is `--bg-node`.
- The critical style paints `html, body` `#0a0a0a` until the stylesheets arrive, and only `html` takes the profile's colour from the script, so `html[data-oled] body { background: #000000; }` keeps the body, which fills the window while `#app` is hidden, black.

### tokens · true-black surfaces under data-oled (styles/tokens.css `:root[data-oled]`, styles/dialogs.css, shell/home/home.css)

- `--bg-hover` and `--border-soft` go from white at 6% and 8% to 10% and 12%: over black the old values gave 1.10 and 1.14 to 1 (now 1.21 and 1.27).
- `--surface-1` mixes 45% of `--bg-tertiary` into `--bg-primary` and came out `#090909`; it fills the title bar's lower half, the template and garment pictures' frames on Home, the workspace switch and the title bar buttons. Under `data-oled` it is `--bg-primary`.
- `--line-0` mixes `--bg-primary` with black and is the divider under the title bar; on a black window it vanished, and borders are all that part panels here, so under `data-oled` it is `--border-color` (as `body.theme-light` already does).
- `.cv-prefs-group` mixes 55% of `--bg-tertiary` into `--bg-secondary` (`#0b0b0b`); under `data-oled` it is `--bg-secondary` with a 1 px inset ring of `--border-color`, drawn as a shadow so no box changes size when the theme changes.
- `.cv-home-hero` lays an accent glow over `--surface-2`; under `data-oled` it is plain `--surface-2`, except while a file is dragged over it (`.is-drag-over` keeps its accent).
- The agent panel is FormVis's shared `dock/`, unchanged; `styles/dock-tokens.css` already maps its surfaces onto `--bg-primary` and `--bg-secondary`, so it is black with no rule.
- Verified under throttling: the built window against the engine in headless Chrome at 1440 by 900, 4x CPU, 150 ms and 200 kB/s, cache off, AMOLED Black saved, the agent panel open. Cold load (from a black page, 10 frames after navigation) and hard reload (10 frames): 280 sample points (corners and centre of the viewport and of 55 large surfaces), 0 frames with any colour other than `#000000` or the settled value. Workspace and Preferences: no large element with a non-black fill but the 60% scrim. Live switch to Studio Dark and back from the swatches, with a garment open: 5078 elements before, between and after, 0 boxes moved, `data-oled` on, off, on; per switch the terminal (xterm, in the shared `dock/`) rewrites the text of 4 of its style elements and one row span, as it does for any theme change (0 changes in 5 s idle before).

## v0.29.1 · 2026-11-20

### Live events are asked for only once the window holds its key

- `workspace/offline.ts` and `workspace/viz/api.ts` call `onEngineLink` when their modules load, which is before `main.ts` has claimed the window key, so `engine/events.ts` opened `GET /api/events` without the key, was refused (403) and retried 1.5 s later. `window-key.ts` now has `keySettled()`, a promise that settles when `claimWindowKey` has finished (with or without a key), and `events.ts` opens its stream only after it. The dock's own stream (`agent/link.ts`) already started inside `startApp`, after the claim.
- Seen with the real engine and the built window, 10 starts in a row at normal speed and 10 under 4x CPU throttle: 0 refused requests on the events route in the page's network record and in the engine's access log (before: 1 per start); a page without the key is still refused (403).

## v0.29.0 · 2026-11-20

### A sentence when the agent choice was changed outside the app

- Preferences, Plugins, Connected Apps: under "Allow outside agents", `.cv-seal-say` reads `GET /api/mcp/status` each time the dialog opens and says "The agent choice was changed outside formfabric, so the program path saved with it is not used." when `sealBroken` or `sealWasBroken` is true (FormPDF's and FormPath's wording, for what a broken seal does here: the program path is dropped, the choice itself stands). The window pushes `agentsAllowed` at every start, which writes and seals the file again, so the engine also reports `sealWasBroken` for the rest of that launch. The space is reserved (three lines plus 4 px, `dialogs.css`), so the rows below do not move: measured at 980 and 1440 px wide in all 30 languages, the block is 54 px with and without the sentence. In all 27 full tables; es-MX and fr-CA hold only regional differences and show the es and fr sentence.

### The family's design names (FormVis's palette)

- FormFabric shares FormVis's palette: both token files are the same stylized-nodemode base, every shared `:root` and light token had FormVis's value already, and the theme profiles are FormVis's (FormVis has one more, AMOLED Black). So the step is FormVis's values, not names only.
- Added, with FormVis Studio Dark's values: `--cv-options-h`, `--cv-tabs-h`, `--cv-rail-w`, `--cv-layers-w`, `--cv-row-h`, `--cv-thumb`, `--cv-checker-a`, `--cv-checker-b`, `--cv-ants-a`, `--cv-ants-b`, `--cv-pixel-grid`, `--cv-handle-fill`, `--cv-doc-edge`, `--cv-action-blue`, `--cv-action-violet`, `--z-under`, `--z-local-2`, `--z-local-4`, `--z-local-5`, and `--dock-outline`. Every FormVis token name now resolves here.
- Own names kept: `--scrim` is now an alias of FormVis's `--bg-scrim` (FormVis's dock reads that name where formfabric's read `--scrim`), so a scrim is black at 60 percent instead of 45. `--shadow-panel`, `--uv-island-off`, `--axis-*` and `--trim-*` have no FormVis counterpart and stay as they are.
- Shared dock names that differed take FormVis's value: `--dock-raised` (`--surface-raised`), `--dock-tab-border` (`--line-2`, the same colour), `--dock-scrim` (`--bg-scrim`), `--dock-accent-line` (`--accent-line`), `--dock-term-font-size` (13 px, was 12). No rule, literal or layout was touched.

## v0.26.0 · 2026-11-20

### The agent dock 2.2.0 replaces formfabric's own dock

- `dock/` · the family's shared module, 2.2.0, copied byte for byte from formvis (15 files and `MANIFEST.json`; every hash matches). Never edit it here; a change goes to formvis first. `setup/i18n.py` skips this folder: its `t(key, english)` calls pass ids such as `lead`, not English keys; the English goes through the adapter's `t`, which looks it up in the language tables.
- Removed: `dock/index.ts` (`mountDock`) and `dock/terminal-dock.ts` (the old tab strip, terminal and ask line). Moved with `git mv` to `agent/`: `chat-pane.ts` (formfabric's Chat, with its usage meter, Claude Code hand-off and adopt), `agent-link.ts` (the outside-agent consent dialog and the engine epoch poll), `link.ts`, `dom.ts`, `markdown.ts`, `sse.ts`; `engine/service.ts` and `engine/events.ts` import `agent/sse`. `styles/dock.css` became `styles/agent.css` without the old dock's rules.
- `dock-adapter.ts` · `DockAdapter<'antigravity'>` over the service's window commands: tabs Chat, shell, Claude Code, Codex, Cursor, Antigravity. Chat is formfabric's own pane through `chat.pane(host)` with `ask: 'line'`, so the ask line sends to Chat on the Chat tab and opens Claude Code with the text elsewhere, as the old dock did. The socket's exit frame is the text `{"type": "exit"}`; the adapter turns it into `onExit`. No `consent` or `storedChoice`: the outside-agent dialog stays formfabric's own (`agent/agent-link.ts`). No activity tab: formfabric has no such feed.
- `app.ts` · `new Dock(adapter).mount(.cv-dock)`, once; `dock.onTab` keeps the title bar buttons in step; Cmd or Ctrl+Shift+J toggles Claude Code and Alt+J Chat (the old dock's chords), Cmd or Ctrl+J is the module's own. `ff:dock-toggle` (menus, layouts) still opens and closes it.
- Layout: the dock lives in the shell grid's own track (`.cv-app` row 3, `--ft-dock-h`), and `styles/terminal.css` adds the right-side column (`--ft-dock-w`), so opening, closing and resizing change a track size, never a node outside the dock. `index.html`'s pre-paint seed now also sets `data-ft-dock-side` and the width from `formfabric.dock`. The storage key is unchanged, so a saved height and open state carry over; the first-run guide shows once, since the old key has no `seen`.
- `styles/dock-tokens.css` maps every `--dock-*` token onto formfabric's tokens.
- Checked in headless Chrome against the dev server and the live service, CPU throttled 4x: the dock opened in its region, showed the Chat and shell tabs and the Claude Code, Codex, Cursor and Antigravity launchers, ran `echo ui-dock-ok` in the shell, and a `MutationObserver` on `.cv-app` saw no node added or removed outside `.cv-dock` across open, close, open, close; no console errors. The Home screen covers the window, the dock included, as it did before.

## v0.25.0 · 2026-11-16

Polish round: workspace bar, Preferences, outside agents, export units, shortcuts.

- `styles/pattern.css` :: `.ff-bar` · the bar is a grid with one fixed column per drawer button (Fabric, Body, Trims, Timeline, the two Output buttons, Library, Objects) and a 48 px zoom column, each button placed by its class. The buttons are mounted one at a time after `body.app-ready` by their own panels (`insertBefore(zoom)`); in the old flex row each one pushed the earlier ones 36 px left, six layout shifts on every load with a garment open. The columns hold their width while empty, so mount order no longer moves anything. A new drawer button needs its own column and a `grid-column` rule here.
- `ui/settings.ts` :: `later`, `soon` · a preference that nothing reads is shown disabled with the translated note "Not available yet" under its group: Look for updates at start (no updater), Match system appearance, Light theme, Dark theme, Use the graphics processor, Frame pacing, Worker threads, History steps kept, History kept in projects, Renderer, Antialiasing, Shadows, Show the floor, Background, NodeMode address; Solver device was already disabled and now carries the note. The values stay stored, so wiring one later is a one-line change here.
- `workspace/pattern-view/tools-garment.ts` :: `SeamTool` · a panel with no seam allowance yet starts the Seam Allowance dialog at Preferences, Pattern, Default seam allowance (was a fixed 10 mm).
- `app.ts` :: `pushAgents` · "Allow outside agents" is sent to the service (`agents.prefs`, `agentsAllowed`) when the engine link comes up and on every change; the sends are chained so two quick flips cannot arrive out of order. The window's stored value wins over the service's file. The guard itself is in the service (`backend/HASHOUT_LOG.md`, v0.25.0).
- `shell/window-commands.ts` :: `app.close` · Close Garment is Mod+W in the desktop app and Mod+Alt+W in a browser, where Mod+W closes the tab (formvis `close-tab`). Nothing else in the catalogue or the window binds W with a modifier.
- `index.html` · links `/favicon.ico` (32x32) and `/favicon.png` as formvis does, instead of `/icon.png`.
- Export dialog: glTF and GLB start at metres because `export.formats` now says so (`native/HASHOUT_LOG.md`, v0.25.0). A unit the person chose before is kept in localStorage (`export.gltf`, `export.glb`) and still wins.
- Menus: the catalogue marks no command as internal (no flag, no naming rule, no group: `pattern.begin_drag` and `pattern.end_drag` are ordinary `pattern` commands), so File, Export (35 rows) and Pattern (61 rows) are left as they are.

### Pattern and 3D view, workspace panels (polish)

- `pattern-view/tools-edit.ts` :: `EditTool.keydown` · Delete or Backspace with no point selected says "Select a point first" and stops there. It used to fall through to `view.ts` `keydown`, which deletes the selected panel; deleting a panel belongs to Select.
- `state.ts` :: `Selection.prune` · takes the outline length per panel (`layout.ts` passes it on every document change) and drops `pts` and `seg` when their panel's point count changed, because they are indices and would land on another point after undo, redo or an inserted point.
- `pattern-view/render-sew.ts` :: `mmText(v, unit)` · seam mismatch follows the unit preference in the canvas tags, the Seam Check list (`loadPrefs().units`, repainted from `syncPrefs`) and the inspector, as the lengths beside it do.
- `pattern-view/render.ts` :: `Scene.under` · style lines are drawn with every tool, as the 3D View always shows them; `view.ts` passes `StyleLineTool.lines` while another tool is active.
- `doc.ts` :: `pullSew` · a failed `sew.list` or `sew.check` sets `SewSnapshot.failed`; Seam Check then says the request failed instead of "All seams match". A canvas pick repaints the Seam Check rows (`selected` hook).
- `anim/dock.ts` :: `setOpen` · the open timeline puts `has-timeline` on the 3D pane. `anim.css` sets `--ff-an-lift: 274px` there; the map legend, the measure hint and the panel state strip (`drape/ui.ts`, now 34 px up and clear of the legend) add it to their `bottom`, and `View3D.paintOverlay` lifts the statistics line by the dock's height. A class `MutationObserver` on the pane repaints the overlay.
- `anim/dock.ts` · while a recording runs, the ruler does not scrub (`scrub` hook), the Frame field is disabled (`paintAvail`) and the play shortcut does nothing; `cache.frame` would only show cached frames and the view jumped.
- Drawers: Fabric, Body, Trims, Output and Stage close every other open `.ff-body > aside[data-k]` through its close button when they open, as Library and Objects already did; Body and Fabric only closed each other, and Stage covered Body. Esc closes the open drawer (`layout.ts` keydown, after menus and popovers); `viz/pop.ts` marks its Esc handled so it does not also reach the drawer or the tool.
- `viz/maps.ts` · a map choice closes the Maps menu. `viz/pop.ts` returns focus to its button when it closes with focus inside, and buttons in the 3D toolbar, the drape bar, the tool rail and the timeline blur only after a pointer click (`e.detail > 0`), so a keyboard user keeps their place.
- `viz/capture.ts` :: `videoType` · Video and Turntable record WebM when `MediaRecorder` supports it and MP4 otherwise; the Type labels, the path extension and the file follow. `capture.write` accepts png, webm and gif only, so an MP4 is written through the engine only when its schema lists `mp4` (`writesKind`), and is downloaded otherwise. Not run on WebKit.
- `output/bake.ts` :: `GameReadyDialog` · the Quads toggle is gone: `gameready.run` documents `quads` as reserved and always triangulates.
- `offline.ts` · `engineDown`, `onEngineDown`, `emptyLabel`: empty notes in the Body, Fabric and Trims lists, the Objects list, the Library, Snapshots and Components tabs, the timeline hint and the new Pattern View note ("No panels yet ...") say the engine is not running while the link is down, instead of "nothing here" or "not provided by this engine".
- `shell/home/second.ts` · when `/api/recovery` reports `autosave_active: false` with `autosave_off_reason: "second_service"` (contract in the service's v0.25.0 entry), a toast that does not time out says this window keeps no autosave and no crash recovery. Checked at start and on every link-up; the toast root sits above Home.

### Engine link, status bar units, focus (polish leftovers)

- `dock/sse.ts` :: `recheckStreams` · every open event stream registers an `again` hook once its response is open. `recheckStreams()` aborts each open stream and reconnects it at once without reporting an error; only a failed reconnect goes through `retry` and `handlers.error`, so a healthy service shows no "Engine offline" blink. Called on a network-level failure (a `TypeError` from `fetch`) by `engine/service.ts` `call` and `catalogue` and by `dock/agent-link.ts` `tick` (polls every 900 ms). Why: a service stopped without a graceful limit (plain `uvicorn` without `--timeout-graceful-shutdown`) closes its listening socket but stays in "Waiting for connections to close" and keeps both `/api/events` streams alive with `: ping` every 15 s, so the stream never ended, the link stayed `up` and no reconnect happened while every other request was refused. A clean end of the stream was already link down (`events.ts` `error`, `seen`). Dropping the streams also lets that service finish stopping.
- `app.ts` :: `load` · a catalogue that arrives after the link went down is dropped (`loaded` stays false, the next link-up loads again). On a slow network the start-up catalogue (several hundred kB, fetched four times at start) could land after the service stopped and set the status bar back to "Engine 0.24.0" while it was offline.
- `app.ts` :: `refresh` · the status bar's units button shows the unit preference (`loadPrefs().units`), set once at start and on every refresh, as the Pattern View and the inspector do; it showed the document's `view.units` (mm for every sample) while the preference was cm or in.
- Body, Fabric and Output drawer buttons and the bar's drawer toggles (Fabric, Body, Trims, Timeline, Output, UV Editor, Library, Objects) blur only after a pointer click (`e.detail > 0`), the rule the 3D toolbar already uses. The blur is not only there to hide the ring: a button left focused by a mouse click takes Space (`layout.ts` `locked`, so the global Space runs Simulate instead of the pattern pan) and Enter. A keyboard activation keeps focus and shows the `:focus-visible` ring. The two Enter-commits in text fields (`fabric/look.ts`, `fabric/physical.ts`) are unchanged.

### Verification pass (polish check)

- `app.ts` :: the window's shortcut `keydown` · Space on a button that has keyboard focus (`:focus-visible`) is left to the button. Before, the global Simulate shortcut (`sim.toggle`, key Space) took it and called `preventDefault`, so Space on a keyboard-focused drawer toggle or tool started the simulation and did not press the button; with focus now kept after a keyboard activation this happened on the second press. A button focused by a mouse click does not match `:focus-visible`, so Space there still runs Simulate as before. `layout.ts` `locked` and `View3D.onKey` already leave Space on a button alone.

### After a restore, Home placeholders, the Pattern View fit, same-value writes (polish after a restore)

- `app.ts` :: `offerRecovery` callback; `shell/recovery.ts` :: `RecoveryDialog.act`; `workspace/library/api.ts` :: `recoveryAct` · the restore reply's `path` (service v0.25.0, "A restore keeps the document's path") becomes `session.path` with the unsaved mark, so the title shows the real name and Save writes to that file with no dialog. `null` keeps "Untitled". `recoveryAct` now returns the reply object, or `null` on failure.
- `shell/recovery.ts` :: `report`, `reason`, `showReport` · the window builds its own translated sentences from the reply's numbers (`replayed`, `logged`, `skipped_count`, `failed_count`, `truncated`, `base`) instead of showing the service's English `summary`. Everything back: the dialog closes and the toast says what came back. Anything left out, failed or a full journal: the same dialog stays open, its three lines say what came back, what did not and why, Discard hides and Restore becomes Close. The service's reason strings map by their start to translated reasons; an engine error message is shown as the engine wrote it, as everywhere else. The body keeps its height as a minimum and a taller report grows downward (`margin-top` equal to the growth keeps the centred frame's top still).
- `shell/home/index.ts` :: `TPL_SKELETON`, `tplReady` · the Start and Templates grids start with four `is-skeleton` cards (the Recent skeleton's markup, keys `__skeleton0` to `__skeleton3` so `patchList` removes each); `renderTemplates` leaves the grids alone until the first template load has answered, then patches them, also when that load failed, so a failure shows an empty grid rather than placeholders forever. Throttled: 212 by 173 placeholders for about 18 s, then real cards of the same size, no layout shift.
- `workspace/pattern-view/view.ts` :: `moved`, `fitLater`, `fitUnlessMoved`, `fitIfPending`; `workspace/layout.ts` · a fit is pending from the start and runs on the first document the engine answers with (the doc store's change event), once the pane has a size; it runs again when the engine link comes up. A pan or wheel zoom in this page session sets `moved` and stops these automatic fits; Open, New, a sample, DXF as new and a restore still fit as before. An empty first document gives the old default camera, so the first drawn panel does not refit.
- `ui/dom.ts` :: `setAttr` · writes an attribute only when its value differs. Used where the throttled workspace walk found the most same-value writes: `workspace/anim/dock.ts` `paintTip` (aria-label of every timeline button on every repaint) and `paintLayers` (`aria-pressed` of Auto Key, runs every frame); `ui/settings.ts` `markSection` (`aria-selected` of the rail tabs on scroll); `workspace/fabric/look.ts` surface tabs and `workspace/fabric/list.ts` rows (`aria-selected`). Also `workspace/anim/dock.ts` `paintAvail` leaves Cancel and the layer buttons (Cut, Merge, Lock, Move Earlier, Move Later) to `paintLayers` and the line after the loop, which always run after it and set them; before, each repaint enabled them and disabled them again. `workspace/fabric/look.ts` map Pick and Clear use `setDisabled`; `workspace/output/uv.ts` Layout title uses `setTitle`; `shell/home/index.ts` `fill` uses `setClass` for `is-blank`. Same walk, same machine: 150 same-value writes before, 21 after. Left: Remove Key's `disabled` (6, `paintAvail` then `paintKeys`; the job path calls `paintAvail` without `paintKeys`, so skipping it there would leave the button enabled during a recording) and single writes in dialogs and pop-ups.

## v0.24.0 · 2026-11-15

Pre-release audit of the shell, the engine link and the Output, Drape, Fabric and Library panels.

- Menus: `shell/menus.ts` `group()` compares group names without case. The catalogue's groups are lower-case (`sim`, `sew`, `fabric`) and the window's own are capitalised (`Sew`, `Window`), so Drape and Fabric showed only the placeholder and Sew, Body, Pattern, View, Help and File, Export lacked their engine commands. The Output menu also lists `app.output.topology`.
- Save: `runEngine` in `app.ts` fills `file.save` with the session path before the required-argument check, so Save on a named project saves at once. Before, the Exact Input path dialog opened on every save and the fill-in line below it could never run.
- Unsaved changes: `file.new` and `file.open` (Open Recent included) ask through `askSaveChanges` when the session is dirty. Save runs `file.save` first and stops if that save did not finish. The dialog and its strings existed in every table but nothing called them. Exit and the window close button still do not ask.
- Home: plain keys do not run commands while the Home screen covers the workspace; combos with the modifier still do.
- Engine link: `engine/events.ts` reports `down` for any stream failure after the first successful open (`seen`), so a dead service reads Engine offline and blocks engine commands with the reason. Before the first open a network failure is still `connecting` (the service is starting). `load()` in `app.ts` skips commands that are already registered, because `Commands.add` throws on a duplicate and the reconnect path lost its refresh, recent list and Home update.
- Layouts: `ff:dock-toggle` takes an optional `on`. `WorkspaceLayouts.apply` sends the wanted state; `toggleKind('shell')` opened a shell tab instead of closing the dock when a Claude Code or Chat tab was in front.
- Save As uses the native save dialog in the desktop app (`pickPath`), the name prompt only in the browser. The engine refuses relative paths.
- Export dialog: `show(format, thickness)` sets every format's Thickness toggle from the project's `output.thickness.enabled`. The toggle used to start off and was sent as `thickness: false`, which overrode Output, Thickness.
- Bake dialog: map toggles repaint the Bake button (it stayed disabled after the last map was re-ticked, and enabled with none). UV Editor: Padding and Tiles limits follow `uv.layout` (0 to 0.1, 1 to 16).
- Fabric drawer: `loadPresets` runs again when the drawer opens, since the one call at mount fails for good when the engine is not up yet.
- Settings file: `settings-io.ts` asks for a native path only when `@tauri-apps/plugin-fs` loads. It is not a dependency, so the desktop app showed a save dialog and then ignored the chosen path (export), or showed two pickers (import). Until the shell can write a file, export is a download and import a file input everywhere.
- Number fields: `ui/number-fields.ts` `leave` compares the tidied text with the text held at focus as numbers too, so a field shown as `12.50` no longer fires `change` on a plain focus and blur (it wrote the rounded value back and could add an undo step). An emptied field that held nothing still fires when a number is typed.
- Exact Input: a number whose schema says `unit: mm` is shown and read in the unit preference (`loadPrefs().units`, the same factors as `workspace/state.ts` `UNIT_MM`) and sent to the engine in millimetres; limits clamp after the conversion. The label carries the unit, `Width (in)`. Array and point fields stay raw JSON in millimetres and say `(mm)`. `JsonSchema` gained `unit`. A second `ask` while the dialog is open settles the first promise with `null` instead of leaving it pending.
- Mesh stream: `EngineStream` reconnects by itself when its socket closes without `close()` (0.5 s doubling to 8 s, eight tries, only while something is subscribed), and `connect()` does not open a second socket when two connects overlap. `onStreamState` is exported. The service resends every topology to a new client, so `MeshFeed` needs no change; its own retry on link-up still covers a service that was down longer.
- Open: Clear Recent only clears the window's copy (the service has no route to clear `recent.json`); sixteen preferences are stored but read by nothing (list in the audit report); `ChatPane.load` does not retry after a failed first load.

### Pattern View, trims and inspector (release audit)

- `pattern-view/view.ts` `onDown` blurs the focused element before the tool sees the press. Inspector fields commit on blur against the current selection, and the press changes the selection before the browser blurs, so without this a typed value lands on the object just clicked.
- `view.ts` `onDown`, `onMove`, `onUp` ignore non-primary pointers. A second finger used to call the tool's `down` twice for one release pair, leaving `DocStore.holding` above zero; `refresh()` returns early while a hold is open, so the window stopped following the engine until reload.
- `render.ts` `drawScene`: the hover hit is kept across document changes, so its segment index can be gone; an absent segment draws nothing instead of throwing mid-frame.
- `render.ts` `rulers`: label decimals follow the major step (0.1 mm above 20000 % zoom), not a fixed count per unit.
- `layout.ts` `refreshed`: `sample.load` is a new document like `file.new` and `file.open` (ids restart at 1); a new document cancels the active tool, then clears the selection.
- `doc.ts` `cancelTrial` puts the base garment back and reloads it into the preview engine before the refresh. A trial begun before that refresh lands would otherwise take the cancelled result as its base (Match Lengths cancels a trial on every hover change).
- `tools-edit.ts` `SelectTool.up`: an unchanged move, scale or rotate cancels the preview; the engine records `pattern.transform` with scale 1 or translate 0 as an undo step.
- `tools-create.ts` `InnerShapeTool.finish` uses `ellipseMode` (Alt at press), the flag the preview draws with.
- `inspector/index.ts` `commit`: Position sends the edited coordinate from the field and the other one from the document, not from its rounded display text.
- `trims/panel.ts` `optional`: the four "empty means the style's value" inputs carry `data-plain`. `ui/number-fields.ts` restores the old value when a field is emptied and stops the native `change`, so they could not be cleared.
- Open: a point selection is an index and can move to another point after undo. (The number field and Exact Input items this review left open are closed in the notes above.)

### 3D View, maps, timeline and body drawer (release audit)

- Maps: the stream decides which analysis map is shown. `Garment.viz.map` is never written by the engine, so `Maps.sync` only acts on a real name; before, every document refresh read the missing field as "none" and switched the map off (legend hidden, colours cleared) while the engine kept it. `MeshFeed.scalarFrame` forwards the engine's empty clear frame, `Maps.onScalars` turns the map off on it, adopts the map the frames carry when it differs (not while a menu choice is in flight) and resets range and unit. `VizUi` also turns it off on `file.new` and `file.open`, where the old panels can be unsubscribed before their clear frames arrive.
- Topology tool: its capture `pointerup` marks a click with `preventDefault()` and `View3D.onUp` skips its own click when the event is prevented. It used `stopImmediatePropagation()`, so `View3D` never ended the drag it began on `pointerdown` and the camera orbited on every later mouse move.
- Context loss: `View3D` prevents `webglcontextlost` and pauses painting (`lost`). `restore()` runs `Scene.forget()` (null handles, all dirty), `setup()` again (programs and the mesh, extras, stage, fur and style renderers; seams and pins carried over), `Maps.contextRestored()` (ramp textures) and `applyViz()` with a cleared `vizSource` so stage, fur and style lines are pushed again.
- Stream: `MeshFeed.streaming` only guards the connect in flight. It used to stay true after the first connect, so a closed socket was never reopened. (`engine/stream.ts` now reconnects on its own, see above.)
- Style lines: `pullStyle` reschedules when a request is in flight instead of dropping the pull (the late reply of the previous document could stay drawn).
- Overlay: the statistics line sets its font and bottom baseline on every paint; tapes and measures set a middle baseline on the same context.
- Stage: a failed HDRI load only marks `failed` when it is still the selected image, as the backdrop already did.
- Capture: recorder tracks are stopped in `onstop`. No supported WebM type raises "This window cannot record video" before recording, because `capture.write` refuses anything else. The recorder is created before `anim.play`.
- Timeline: `paintList` drops picked cache ids that are no longer layers (Merge Layers stayed enabled on merged-away ids) and re-clamps the row scroll.
- Body drawer: `BodyStore.originals` is cleared on `file.new`, `file.open` and `sample.load`. Body ids restart at 1 per document, so Reset to original could apply the previous document's measurements.
- Open: a stream-sourced panel keeps its last mesh when the engine sends an empty topology; fabric textures are cached for the life of the window; a pixel ratio change with no resize keeps the old backing store; the timeline shortcuts have no default keys.

### Splash, menu bar, quit and opened files (family shell)

- Splash: `public/splash.html` is formvis's file with formfabric's name in it, nothing else differs. The bar uses the family gradient `linear-gradient(90deg, #3A7BFF, #9A5CFF 30%, #FF4F7A 62%, #FFAE2B)`; removed: `linear-gradient(90deg, #f97316, #ffb347 33%, #e8577a 66%, #7c5cff)`. The picture is `favicon.png`, a byte copy of `public/icon.png` (which `index.html` still links). Removed after the `<img>`: the commented-out inline SVG of the weave mark (`<!-- <svg ... id="splash-tile" ... id="splash-warp" ... id="splash-weft" ... </svg> -->`, 3798 bytes, last present in commit 4906f93). `public/favicon.ico` is a byte copy of `src-tauri/icons/icon.ico`, as formvis keeps one, so the browser's own `/favicon.ico` request for the splash page is answered.
- One menu list: `shell/menus.ts` `buildMenus` feeds the window bar, the system menu bar and the palette. File starts with `app.home`, then New, Open, Open Recent, Open Sample, Save, Save As, Export, `app.close` (Close Garment) and Exit last. Help is Keyboard Shortcuts, Demos (a submenu of `ui/demos.ts` `DEMOS` commands, present only when the list has entries), Source Code, Report an Issue, the engine's System group, About last. Removed: `'-', 'app.home'` after Save As in File, `'-', 'app.home'` at the end of Window, `'app.about'` as the first Help item.
- `menus.ts` Pattern: clears `used` and marks the three Edit rows (`EDIT_PATTERN`: Duplicate, Delete Panels, Rename Panel) itself. Before, `used` came from whichever menu was built last, so the window bar showed those rows in Pattern after File but not after Edit, while the system menu (built in order) never did.
- `ui/native-menu.ts` runs only on macOS in the desktop app with View, Menus in Window off (`wantsNativeMenus`). It is the formdeck form on top of formvis's `text_edit` route:
  - `accelerator()`: a combo becomes a menu key only with Mod, Ctrl or Alt, or when it is F1 to F12. The tool keys (A, Z, B, Space, Delete) stay with the page, because a bare key as a menu key equivalent swallows typing. `,` `.` `/` `;` `'` `\` and the arrows have names now, so Preferences shows Cmd+, and Keyboard Shortcuts Cmd+/.
  - `SYSTEM_KEYS` (Cmd+H, Cmd+Q, Cmd+M, Ctrl+Cmd+F) belong to the system items; an app row with one of them, or with a key an earlier row already has, is built without it (File, Exit has Mod+Q in the desktop app and so shows no key beside the system Quit). Home keeps Alt+Cmd+H although Hide Others has it too: decision of record, the same as formdeck. Which of the two macOS runs was not tried.
  - The application menu is built here, not from the list: About (name, version, copyright, licence), Preferences, Services, Hide, Hide Others, Show All, Quit. The five system rows of Window (Minimize, Maximize, Full Screen, Bring All to Front) are appended to the app's own Window menu, which is registered as the Windows menu; Help is registered as the Help menu.
  - `shapeOf` is the menu's signature: every row's id, translated label, first key and whether it ticks. `refresh()` (150 ms after a pointer or key release, a focus change, a session change, an engine change) rebuilds when the signature changed, otherwise sends only the enabled states that changed and the tick states. This is what rebuilds Open Recent, the layout slots, the catalogue menus once the engine answers, a changed shortcut and a changed language.
  - A build touches the page in one place: the constructor sets `has-native-menus` on `<html>` before the first paint, so the window bar is never shown and then hidden; a failed first build removes it and the window bar is the menu.
  - Rows are disabled while a dialog is open (the six Edit rows stay on in a text field), and a row's action does nothing then.
  - `claim(id, by)`: a command reached by its key and by its menu row within 100 ms runs once. `app.ts` asks it before the page's key handler runs a command.
- `shell/desktop.ts` `listenShell`: listens for `formfabric://open-paths` and `formfabric://exit-requested`, then calls `take_pending_opens`, in that order so no file is lost. That call is also what tells the shell the page can answer a quit. `app.ts` opens the first `.ffbrc` of a batch through `file.open` once the catalogue is loaded (`engineReady`), so the Unsaved Changes question applies.
- Quit: `exitApp` in `app.ts` answers the shell's quit and close requests. Unsaved work asks through `askSaveChanges`; Save runs `file.save` and stops the quit when that save did not finish; Cancel answers `confirm_exit` with `cancel`; otherwise `confirm_exit` lets the app exit. File, Exit closes the window, which raises the same request. In a browser the page cannot close itself, so Exit sends `ff:exit` to the same `exitApp`, which asks about unsaved work, tries `window.close()` and says "This page can be closed now." Removed from `app.exit`: `else window.close();`, which did nothing in a tab the person opened.
- `app.menus_in_window` says in a notice that the change applies from the next start.
- Settings file: left as a download and a file input. formvis has no file system plugin either: its settings-like files (tool presets, connection notes) are downloads, and its exports go through the save panel and an engine route.
- Not run: anything on macOS. The system menu tree was built in headless Chrome with the Tauri IPC replaced by a recorder.

### Home (formdeck's structure, the garment library)

- `shell/home/index.ts` replaces `shell/home.ts` (the two-page formvis clone, class `HomeScreen`), by the owner's requirement that Home be structured as formdeck's. The old file and its rules in `styles/shell.css` (`.cv-home*` on `--z-launcher`, `.cv-home-action`, `.cv-home-size*`, `.cv-home-file*`, `.cv-home-none`, the 900 px rule) are removed, and so is the token `--z-launcher`. `.cv-key` stays in `shell.css`: the Shortcuts dialog uses it.
- Structure: one template string built once in the `Home` constructor, the same regions and class suffixes as `formdeck/frontend/src/ui/home.ts` under the `cv-` prefix. Lists are patched by key (`patchList`), text by `setText`, visibility by `hidden`; nothing in the live tree is rebuilt. The card menu's rows are rebuilt only while the menu is hidden.
- Layer: `.cv-home` is `position: fixed; inset: 0` on `--z-home`. `body.nm-home` is set while it is open and raises `#overlay-root` to `--z-home-modal` and `#toast-root` to `--z-home-preview` (rules in `shell/home/home.css`), so dialogs, the card menu and notices sit above it. Inside Home only `--z-raised` is used (edge buttons, confirm bar, drag strip).
- Title bar allowances formdeck does not need (it keeps the system title bar): under `.has-overlay-titlebar` (macOS) the side nav starts below the traffic lights and `.cv-home-drag` is a drag strip over the top row; under `.has-caption-buttons` (Custom Title Bar on Windows and Linux) Home starts below the title bar so Minimize, Maximize and Close stay reachable. Neither was run here.
- Visibility is formvis's one rule in `Home.sync()`: `forced || (!hasGarment && (hadGarment ? homeOnLastClose : autoShowHome))`. `app.ts` calls it from `title()` on every session change. `file.new` and `file.open` call `home.leave()`, since this app replaces its one document and the garment count never rises a second time. Esc closes the card menu, then the confirm bar, then the selection, and leaves Home only when a garment is open.
- `Session.close()` is new: there was no way for the document to close, so `homeOnLastClose` could never apply. `app.close` (Close Garment) asks about unsaved changes, sends `file.new` straight to the engine and closes the session. Trashing the open garment from Home closes it the same way, or, when it has unsaved changes, keeps it open as an untitled dirty document so nothing is lost.
- Previews: `shell/home/thumb.ts` asks the 3D View for a 480 by 270 capture (`ff:thumb`, the event the library drawer already uses) after every successful `file.save` and `PUT`s it as WebP (JPEG where WebP encoding is missing). Home loads previews through `fetch` and a blob URL, not `<img src>`, because the window token header (`x-ffb-window`) can only be added to `fetch`. A preview is decoded off screen and then swapped into a box that already has its 16:9 size; the old picture stays until then.
- Default save place: `savePlace()` in `app.ts` gives Save and Save As the library's next free `Untitled.ffbrc` path when the document has no path.
- Language: Home wraps `t()` to remember which English string each shown string came from, records the static text nodes and attributes once (`collect`), and rewrites them in `relabel()` on `onLanguage`. Dynamic text goes through the render functions again.
- Confirm bar: `position: sticky` with a fixed height and negative margins that cancel it, so asking moves nothing on the page (formdeck's bar pushes the page down by its height). The Start row of recents hides its second row with `grid-auto-rows: 0`; the bottom padding of that grid is 0 so the hidden row does not show a 6 px sliver at narrow widths.
- Brand: `.cv-brand` in the title bar (`titlebar.ts`) runs `app.home` on click, Enter and Space. It shares grid column 1 with the menu bar (`grid-row: 1` on the bar's children, a start margin on the menu bar) so the title bar's column template is untouched.
- `app.home` is spelled `Mod+Alt+H` in `keys`: `comboOf` in `ui/commands.ts` writes Mod first, where formdeck writes `Alt+Mod+H` for the same chord.
- Four icons added to `ui/icons.ts` from formdeck's icon module (same family, Apache-2.0): `upload`, `template`, `inbox`, `cloudOff`.
- Layer table: `--z-raised` 8 (inside Home), `--z-menu` 200 (`#overlay-root` normally), `--z-modal` 1000 (dialog scrim, inside the overlay root), `--z-toast` 3000 (`#toast-root` normally), `--z-home` 10000 (Home), `--z-home-modal` 10010 (`#overlay-root` while Home is open), `--z-home-preview` 10100 (`#toast-root` while Home is open).
- Open: Home has no rename (decision H9); the undo notice is the app's own toast with an action, bottom right, not formdeck's centred toast; file drops in the desktop app arrive through Tauri's `onDragDropEvent` with real paths and were not run.

### Verification pass (release check)

- `app.ts` :: `adopt` · when no garment is open in the window and the engine holds panels, the window takes the document as an unsaved untitled garment (`session.set(null, true)`). It runs once the catalogue has loaded and after every engine change that is not a `file.` command. Two cases needed it: an agent drafting over MCP while Home is up (the window stayed on Home, which covers everything, and Esc does nothing there without a garment), and a page reload in web mode while the engine still held unsaved work (Home showed, and the first Open or template replaced the work without asking). Settings-only changes (`view.units`, `wind.set`) on an empty document do not leave Home, because the test is the panel count. The path is not known to the window after a reload, so the garment reads Untitled and Save offers the library folder; an engine command that reports the open path would be the fuller fix.
- `ui/menu.ts` :: `PopupMenu.openAt`, `MenuBar.open` · a menu opened from the bar takes `below = true`: it keeps its top under the bar and gets a `max-height` down to the window edge (formdeck's `openAt`). With the engine commands back in the menus Pattern has 61 rows; the clamp that keeps a pointer menu inside the window moved it up to the top edge, over the menu bar and its own button, so the neighbouring menus could not be reached by hover. Context menus keep the old placement.
- `workspace/view3d/index.ts` :: `onDown`, `onMove`, `onUp` · only the primary pointer is handled, as in `pattern-view/view.ts`. A second finger replaced `this.drag`, so the first finger's release never ended its grab, gizmo drag or box tool. Not run with two real pointers (headless Chrome did not deliver a touch grab); the mouse paths were re-run.
- `engine/wasm.ts` :: `WasmEngine.send`, `stopped` · a trap or any other throw inside the preview engine marks it stopped and every call answers `{ ok: false, code: internal }` from then on. The module is built with panic abort and holds its session in a `RefCell`, so after one trap every later call trapped too, and `pattern.snap` is called on pointer moves without a `try`. `pattern-view/view.ts` `snap` falls back to grid snapping while `stopped`. Run in Node against the built wasm with a throwing export.
- `shell/home/home.css` · three rules brought to formdeck's values after a side-by-side measurement: `.cv-home-brand` (gap 10, padding 0 8px, no clipping, so "by nodemode.ai" wraps as in formdeck and is no longer cut), `.cv-badge.is-count` (padding 0 5px, line-height 1) and the glow on the hero's primary button. Left as they are on purpose: the active chip keeps weight 400 (500 would move the chips beside it), the confirm bar sits in the top padding (formdeck's pushes the page down by 58 px).

## v0.23.1 · 2026-11-02

From the owner's test run (fixes made on v0.18.0, landed by hand on v0.23.0).

- 3D View fabric maps: the engine's albedo key is `base_color`; `firstMap` checks it first, then `base`, `color`, `albedo`, `diffuse`.
- `map_scale` arrives as `[width_mm, height_mm]`; `scaleOf` takes a number or a pair and uses the first value, because the shader has one scale uniform. A non-uniform repeat needs a second uniform.
- Local texture paths load through `previewUrl` (`fabric/files.ts`: fetch with the window token, cached blob URL); only `http(s):`, `blob:` and `data:` go straight to `img.src`. An `img` request never carries the token.
- Textures upload without `UNPACK_FLIP_Y`: texture v = 0 is the image's top row and lands at local y = `map_offset.y` (the hem), so an image meant to read upright on a panel is stored upside down.
- App icon: `assets/formfabric_icon.png` is now the owner's 1024 px icon (the pinwheel of eight gradient bars on a dark rounded tile) and `src-tauri/icons/*` were regenerated from it with `tauri icon`; `assets/icon.svg` and `frontend/public/icon.svg` (the window favicon) draw the same bars on a 32 unit grid; `ui/brand.ts` already drew this pinwheel and is unchanged.
- Open: prints (`print.add`, `print.set`) draw only in the Pattern View (`trims/draw.ts`), not in 3D. A Vite hot reload reloads the document from the autosave, which can be older than the live engine document and clears undo.

## v0.19.0 to v0.23.0 · 2026-11-02

- Title bar: Animate and Render tabs are live and every tab applies its layout through `applyWorkspace` (the dock is untouched); UV and Retopo are Window items that dispatch `ffb:output-section` on `window` with `detail.section`, which `output/panel.ts` handles without re-rendering the drawer.
- Object Browser (`workspace/objects/`): keyed row patching, fixed 28 px rows and a 58 px tab row, a sort header, state in guarded localStorage. The Graphic tab lists and selects only.
- Stage background picker and the `stagegl.ts` backdrop quad. Capture: eight camera presets, 2 to 10 views, combine or separate files, ppi written into the PNG pHYs chunk (`viz/png.ts`), transparent GIF turntable (`viz/gif.ts`). The Capture dialog body must keep one height across kinds.
- Timeline: auto key toggle, cut, merge (shift or ctrl click selects several), lock and move by N frames in a fixed 30 px row (dock height 274 px), a lock chip reserved in every cache row, pin tracks as rows; playback and scrub resolve layers in the engine by omitting the id.
- Export dialog: weld choice with a reserved 88 px panel picker for weld_selected (persisted as `export.weldPanels`); bake dialog map toggles and a Seam fill row (`bake.opts`).
- `view3d/topology.ts` draws on its own overlay canvas patched by a signature; `View3D` gains `toolbox()` and `pickAt()`. The Output drawer has a Retopo section.
- Trims: finish kind Skive with a Percent row and `--trim-skive`; the drape settings popup has an Untangle select. Body import lists `abc`.

## v0.7.0 to v0.9.0 · 2026-11-01

### Sewing in the Pattern View

- Tool keys: Seam V, Free Seam Shift+V, Edit Seam B, Tack Shift+T, Pleats Shift+P, Gather Shift+G. Each is one undo step with Exact Input.
- Each seam's sides share one colour; connectors at intervals show direction, so a reversed seam is visible. Mismatches reported by `sew.check` turn the seam a warning colour with the difference in mm.
- Seam Side is shown only as a per-end property in the Inspector: no guideline arrow plus operation symbol, per PATENT_NOTES. Multi-seam orientation is a heuristic; Flip fixes crossed connectors.
- Seam Check is a tool-strip toggle; there is no View menu entry yet.

### Drape in the 3D View

- The Drape bar sits in the 3D HUD (`workspace/drape/`, `view3d/extras.ts`): on and off, Step, Reset, presets, Apply, Pin, Clear pins, frame time and vertex count. Space toggles the drape when the pointer is over the 3D pane in the split layout.
- `draping` is `sim.state.running`; the gizmo hides while draping. Grab sends `sim.grab` on a camera-facing plane through the picked point and releases on pointer up. P toggles the pin tool in the 3D pane.
- Bodies render from stream objects 1,000,000 and up with a skin material, unpickable but occluding. Seam lines come from `sew.list` plus mesh boundary parameters and hide while draping. Pin and seam overlays lag the document by about 200 ms (up to 2 s at 4x throttling).
- Alt+1 to Alt+4 pick the view style; Alt+0 toggles stats. Preferences push substeps, gravity and thickness to `sim.settings`; the solver-device row stays disabled.
- The Drape workspace tab only highlights: `onWorkspace` in `app.ts` does nothing yet.

### Body drawer

- `workspace/body/` follows the Fabric drawer pattern and mounts from `layout.ts`. It holds the library (MPFB2 female and male with the CC0 line, Basic Form), import, the Body Editor (measurements with arithmetic, Reset to original), poses and joint sliders committed on release, collision, placement points with Place, and Auto Seam proposals with Apply.
- `body.set` and the other body commands take `id`, not `body`.

### Service guard

- The window must be served from the configured frontend port (`FFB_FRONTEND_PORT`); other origins get 403 from engine calls. Test harnesses must set it.

## v0.4.0 to v0.6.0 · 2026-11-01

### Shell

- Menus build their items once per command list and refresh labels, enabled state, checks and key hints in place; a second open adds or removes no node.
- `StatusBar.setCursor(text)` owns the fixed-width cursor slot; the workspace no longer inserts its own.
- Exact Input still builds its rows on each open, while the dialog is hidden, then shows it once: nothing visible moves.
- `setup/i18n.py` reads the TypeScript tables and every `t()` and `tn()` call; strings reached only through arrays (fabric labels and help) are not found by `extract` but are in every table.
- JetBrains Mono 400 is preloaded, but `--font-mono` lists `ui-monospace` first, so macOS uses the system monospace.

### Pattern View, Phase 4 tools

- Keys: Seam Allowance W, Notch K (1 to 4 pick the kind), Grain Line G, Dart D (Alt for an internal dart), Slash and Spread X, Mirror Edit Y, Instances J (digits set the count), Unfold O, Spiral Q, Trace T, Match Lengths H.
- Trial protocol for the new tools (`DocStore.beginTrial`, `trial`, `commitTrial`, `cancelTrial`): every pointer move reloads the gesture-start garment into wasm, runs the command, and reuses unchanged panel objects; release sends the command once to the service.
- Drag start: Select and Edit open the wasm drag group on pointer down and prime the caches with a zero-delta command and a snap call (`DocStore.prime`); a click without a drag discards the group. This took the first pointer move from up to 42 ms to under 3 ms at 4x throttling.
- Derived panels draw dimmed with a link badge; edits on them are snapped back by the engine.

### 3D View

- Data priority per panel: stream frames, then `mesh.get`, then a local outline triangulation built synchronously on every garment change, so the view is never empty.
- Colours: `look.front.color` and `look.back.color` (the back defaults to the front times 0.72; no fabric is grey 0.62, 0.63, 0.66), with the active colorway's colour overriding the front.
- Shading: linear lighting with view-space key, fill and rim lights, hemisphere ambient, a highlight scaled by one minus roughness and a Fresnel sheen; two-sided through `gl_FrontFacing`. The light idea follows formsculpt's renderer; the shader is new.
- The camera refits when the panel count changes until the user moves it. Keys 1 to 5, 0 and F act only when the pointer is over the 3D pane, the canvas has focus or the layout is 3D.
- Selection is the workspace's shared `Selection`: a click sets it, Shift toggles, an empty click clears.
- The gizmo appears for exactly one selected panel and only when `arrange.place` exists; dragging writes the panel's model matrix (no buffer copy) and commits once on release.
- Measured on this sandbox's software GL at 4x throttling with a 200k-triangle panel: feed 152 ms, in-place position update 54 ms, a completed frame about 1 s. No GPU was available to measure the 60 fps target.

### Fabric panel

- A drawer docked against the Inspector (`right: var(--ff-insp)`, 344 px, `z-index: var(--z-chrome)`), opened from the workspace bar; the Inspector never moves.
- Every edit is one `fabric.*` or `colorway.*` command. Store refreshes are coalesced, skipped while the drawer is closed and replayed when it opens. Lists have reserved heights and update through keyed patching.
- Map picking is desktop-only (native dialog); the path field works in both builds.
- No shortcut or palette entry opens the drawer yet.

## v0.1.0 to v0.3.0 · 2026-10-31

### Shell (from formvis 1.98.6, Apache-2.0, nodemode-ai)

- Copied and renamed from formvis: `ui/dom.ts`, `dialogs.ts`, `dialog-history.ts`, `dropdown.ts`, `number-fields.ts`, `toast.ts`, `menu.ts`, `native-menu.ts`, `caption-buttons.ts`, `commands.ts`, `command-palette.ts`, `i18n.ts`. The copies were produced by a throwaway script that stripped comments and renamed formvis to formfabric while creating the new files; later changes are hand edits.
- `ui/themes.ts` holds formvis's 28-theme table verbatim; `index.html` holds the same table as `PROFILES` for the pre-paint theme boot. The two must agree: change both in the same commit.
- Keys: `cv-` class prefix and token names stay family-wide; the shared `nodemode_ui_settings` and `nm:ui-settings-changed` stay; app keys are `formfabric.*` (`formfabric.layout` holds the layout string, `formfabric.layout.split` the splitter ratio, `formfabric.dock`, `formfabric.recent`).
- Language tables: `ui/i18n/[lang].ts`, 30 languages. `es-MX` and `fr-CA` carry only regional deltas over their parents.
- Menus come from commands. Pattern, Sew, Drape, Body, Fabric, View and Help append every catalogue command of their group; an empty menu shows a disabled entry. Window-only commands use `app.*` ids.
- `comboOf` builds modifiers in the order Mod, Alt, Shift, the order every command registers its keys in. It was Alt, Shift, Mod until v0.3.0, which left Mod+Shift+Z and Mod+Shift+S dead.
- Exact Input (`ui/exact-input.ts`) builds a numeric dialog from any command's JSON schema; menus and the palette open it for commands with required arguments. Values are millimetres even when the display unit is cm or in (to fix when units reach the dialog).
- The session marks itself dirty on any `engine.changed` whose name does not start with `file.`.
- Recent projects come from `GET /api/recent`, with the local copy as a fallback when the service is down.
- Desktop: Open and Save use the Tauri dialog plugin with an `.ffbrc` filter (`shell/file-dialog.ts`); the browser build asks for a path. `set_window_title` and `text_edit` are invoked only when present.
- Dropped from formvis as unused: the jobs list, the title-bar quick search (Mod+K covers it), tabs, home files.
- Preferences: the Drape rows (substeps, gravity, collision thickness, solver device) are present and disabled until Phase 7. Sew, Drape, Animate and Render workspaces and the four templates are disabled until their phases.

### Engine clients

- `engine/service.ts`: base URL from `window.__FFB_ENGINE__` (desktop) or relative (Vite proxy, or a page served by the engine).
- `engine/events.ts`: one shared `EventSource` on `/api/events`; the dock opens its own, by design.
- `engine/stream.ts`: binary frames from the native stream server (format in `native/HASHOUT_LOG.md`); no DOM access. Not yet consumed; Phase 5 draws them.
- `engine/wasm.ts`: loads `public/engine/ffb_wasm.wasm` (built by `./formfabric engine wasm`, git-ignored) and wraps the C ABI. The page mirrors the document with `ffb_load` after every `pattern.get`.

### Dock (from formsculpt, Apache-2.0)

- Terminal, Claude Code and Chat with formsculpt's wire protocol unchanged. The dock row is reserved through `--ft-dock-h`, set before first paint from `formfabric.dock`, so opening it shifts nothing. Robot head for Claude Code, speech bubble for Chat.

### Workspace and Pattern View

- `workspace/layout.ts` builds the DOM once (tools 44 px, pattern pane, 6 px splitter, 3D pane, inspector 296 px). The 2D and 3D layouts collapse the other pane to zero through CSS only; nothing is created or destroyed on toggle. Every later update writes one text, value, class or style variable.
- Pattern View is one canvas with the 2D API. The retained model is the last `pattern.get` plus a per-panel geometry cache in a `WeakMap`; a drag replaces only the touched panel objects, so the rest of the cache stays valid.
- Preview protocol: pointer down opens a wasm drag group; each pointer move runs the same command in wasm and re-reads only the touched panels, synchronously, with no service traffic; pointer up sends `begin_drag`, the final command and `end_drag` to the service, one undo step. The first move of a drag is the slowest (16 to 26 ms at 4x throttling); the rest average about 5 ms.
- Snap runs `pattern.snap` in wasm: points, midpoints and inner shapes (Snap to Points), segments (Snap to Edges), grid (Snap to Grid, the larger of the grid preference and the visible minor step). Tolerance 8 px expressed in mm. Panels being dragged are excluded.
- Tool keys: A select and transform, Z edit points, P draw panel, R rectangle, E ellipse, I inner shape (Alt for an ellipse), L inner line, S split, C curvature, M measure, N snap, U rulers, F frame. Shift snaps directions to 45 degrees and makes squares and circles; Mod constrains to horizontal or vertical; Alt draws from the centre.
- Draw Panel: click corners, press and drag for a smooth curve point, click the first point or Enter to close, Delete pops the last point, Esc cancels, right click opens Exact Input with the points so far.
- Every `engine.changed` except `view.units` refreshes the document (coalesced to one in-flight request).
- The status bar has no cursor slot yet; `layout.ts` inserts one fixed-width span once at mount. Move it into the shell's StatusBar when that grows a `setCursor`.
- 3D View: formsculpt's `OrbitCamera` and `math.ts` (Apache-2.0, comments stripped) over one shader drawing a fading three-decade floor grid with red x and blue z axes, colours read from the theme tokens. Meshed panels arrive in Phase 5.
- Known limits: inner shape points are not editable yet; rotate and scale previews accumulate incrementally (the committed result is exact).

### v0.10.0 to v0.12.0

- Window token: every engine call goes through one fetch wrapper in `engine/service.ts` that adds `x-ffb-window`; the terminal socket passes `ffb_window` as a query parameter. In dev, Vite's proxy adds the header server-side, WebSocket upgrades included. `dock/agent-link.ts` marks the window live with POST.
- 3D tools: the selection overlay is one canvas (`ff3-select`) created once; the wind arrow and tape labels paint on the existing HUD overlay. The renderer has a `uState` uniform and `PanelBuf.stateKind` (0 none, 1 frozen, 2 disabled). The picker's `hitTri`, `hitU`, `hitV` are public for fold mapping. Tool keys come only from the catalogue `keys`, titled with `formatKeys`.
- Trims UI: a drawer plus eight Pattern View tools (Shift+B, H, F, Z, S, E, I, A), drawn in the existing canvas pass with no DOM per item. The selected trim item lives in `trims/state.ts`, pruned on `doc.onChange` in `layout.ts`; Selection is untouched. `trims/hook3d.ts` gives the 3D View line and point buffers.
- Dev ports: Vite's HMR uses the frontend port plus one, so parallel checks must leave a gap of two between frontend ports. A snapshot of `src` served from /tmp avoids reloads while other edits land (needs `server.fs.allow` for the linked node_modules).

### v0.13.0 to v0.15.0

- Timeline dock (`workspace/anim/`): DOM built once, one ruler canvas. Scrubbing is coalesced (latest frame wins, one `anim.set` and one `cache.frame` in flight). Playback prefers the engine's `anim.play`. Cache start and end are 0-based frame indices.
- Output (`workspace/output/`): the Export dialog renders each format's option schema and remembers it per format. File, Export comes from `app.export.*`. `export.run` takes flat arguments, and synchronous output commands do not poll `job.state`. The UV Editor sends one command per gesture. Retopo guides are drawn on an overlay canvas over the Pattern pane and stored per panel in panel space.
- Visualization (`workspace/viz/`, view3d): kind-3 scalar frames decode through `engine/stream.ts` `registerKind`. The view3d module has the Maps menu and legend, the stage (lights, one shadow map, HDRI, ground), saved views, 3D measures, fur strands and style lines. Turntable capture pushes each rendered frame with `requestFrame()`.
- Dock speed:
  - The chat pane batches tokens per frame, scrolls on requestAnimationFrame with a pinned flag, caps the log at 400 nodes and uses content-visibility on settled messages.
  - The terminal writes through a frame queue with a debounced fit. The SSE reader parses in one pass with an idle watchdog.
  - Resizing is two-stage: a CSS stretch while dragging, then one backing-store resize and paint 140 ms after release (`data-ft-dock-drag` on html).
  - Backend: position-tagged terminal chunks (no replay duplicates), coalesced socket frames, pty backpressure (high water at 48 chunks, 1 s cap), and a cached Claude Code lookup.

### v0.16.0 to v1.0.0

- Library drawer (`workspace/library/`):
  - Three tabs: Library, Snapshots and Components.
  - The thumbnail grid is virtualized over pooled cells.
  - Snapshots carry a 3D thumbnail rendered through the capture path.
  - Components pick ports as edge spans in the Pattern View (`components/pick.ts`).
- Shell:
  - `layouts.ts` holds saved layouts (six defaults) in prefs.
  - `settings-io.ts` exports and imports prefs, shortcuts and layouts. On the web it uses download and upload, with no `plugin-fs`.
  - `keyhints.ts` is the Key Hints overlay, shown when you hold the modifier.
  - `recovery.ts` is the start-up recovery dialog.
- `ui/commands.ts` keeps a list per key combo with `scopeOf`, `scopesCollide` and `conflicts`, so the Shortcut Editor detects conflicts per scope.
- One-region hooks into `workspace/layout.ts`, `view3d/index.ts` (the thumbnail render) and `app.ts`.

### v0.34.2

- `index.html` linked `/src/styles/dock.css`, which does not exist: the dock stylesheet is `src/dock/dock.css`, imported by `app.ts`. The link stayed in every build as a 404 on each start; it is gone.

### v0.36.0

- `engine/models.ts`: the models routes through the window's own `fetch` wrapper, which adds the window key to `/api/` requests.
- `workspace/drape/simpanel.ts`: Method gains Neural (NeDO). Its block (Iterations, the model line, Download model) is one element shown only for that method; the model line polls every 500 ms while a download runs and stops when it ends. The model's licence note comes from the service in English, like the assistant's answers.

### v0.39.0

- `workspace/body/posemode.ts`: one shared switch, on and the body id, with listeners; the Poses section's Handles button sets it and follows the selected body.
- `workspace/view3d/posehandles.ts`: draws on the existing overlay canvas only (the skeleton lines through the body and a ring per handle), so turning it on never rebuilds the 3D scene. A drag opens `pattern.begin_drag`, moves the handle in the plane through it facing the camera, keeps one `body.pose` request in flight with the latest point waiting (no queue), refreshes the joints from each reply, and closes with `pattern.end_drag` after the last request, so one drag is one undo step.
- `view3d/index.ts`: a `pose` drag mode ahead of tools, grab and the gizmo; hover shows the grab cursor over a ring.
- Checked in the window (headless Chrome, software GL): the hand followed to within 1 px of the release point, all five rings drawn on every move, two undos (mirror, then the drag) returned every ring within 0.5 px; again with the CPU throttled 4x and 150 ms latency: the same, 24 moves in 11.8 s.

### v0.40.0

- `workspace/anim/motion.ts`: a Clip select under the file path, filled by `motion.takes` when the path changes, after Browse, on opening the panel and when the body changes with no path (the body's own file); it is hidden for files with one animation. The schema's free-text `animation` field is skipped in favour of it. After import the play range is set to the clip and the store plays.
- `workspace/anim/store.ts`: `stream` also runs where there is no cache, calling `anim.preview` for the latest frame only (the same one-in-flight loop as `cache.frame`), and `anim.preview` does not schedule a refresh.
- Checked in the window: Sophie with the Breakdance pack lists 34 clips with lengths; importing one plays it on her (eight frames captured, all different poses).

### v0.41.0

- `workspace/anim/motion.ts`: Simulate Cloth beside Import: imports the chosen clip at frame 30 with a 20 frame lead-in (the garment settles on the still figure first, then the figure eases into the clip), sets the play range from 0 to the clip's end and starts the store's record job (progress in the dock, the cache harvested when it finishes). Disabled while a job runs.
- Checked in the window: Sophie in the sample dress, Basic Locomotion: 7 clips listed, walking picked, Simulate Cloth recorded 83 frames in 34 s, Play shows the cloth moving with her.
