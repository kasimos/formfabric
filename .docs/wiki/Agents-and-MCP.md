# Agents and MCP

An agent drafts and drapes garments through the same 255 commands the window uses. There is no separate agent API.

## Where it lives

| Path | Holds |
| --- | --- |
| `native/crates/ffb-commands/src/` | the registry; the catalogue binary is `src/bin/catalogue.rs` (`ffb-catalogue`) |
| `backend/app/mcp_stdio.py` | the stdio MCP server started by `./formfabric mcp` |
| `backend/app/services/mcp_tools.py`, `routers/mcp.py` | the tool list and the HTTP MCP endpoint `/api/mcp` with its consent flow |
| `backend/app/services/agents.py` | outside-agent consent state |
| `backend/app/services/window_link.py` | how the stdio server finds the running window and asks it to approve a change |
| `frontend/src/dock/` | the family's shared agent dock, module 2.3.1, unchanged (hashes in its `MANIFEST.json`); `frontend/src/dock-adapter.ts` connects it to the service |
| `frontend/src/agent/` | formfabric's own Chat pane and the outside-agent consent dialog |
| `backend/app/services/claude_code.py`, `agent_programs.py`, `agent_lookup.py`, `cmd_chat.py`, `cmd_terminal.py` | the dock's engine side: Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity and Ollama tabs, finding the programs, Chat and the shell |
| `backend/app/services/providers.py`, `backend/app/routers/providers.py`, `frontend/src/ui/providers.ts`, `frontend/src/ui/model-assistant.ts` | model providers (Preferences, Providers) and the Model Assistant tab, off by default, which runs formfabric's commands through `list_commands`, `describe_command` and `run_command` |
| `android/`, `backend/formfabric_android.py`, `frontend/src/ui/termux.ts` | Android: the dock shows the Model Assistant, Ollama by its address and the Termux agents (Claude Code, Codex, OpenCode and Grok Build inside Termux); the other tabs stay on the desktop |
| `setup/agents.py` | `agents sync`, `agents check` and `agents install [--dry-run]` |
| `agents/manifest.json` | the agent kit's manifest (`form-agent-manifest`, version 1), written by `agents sync` |
| `.mcp.json`, `.codex/config.toml`, `.cursor/mcp.json` | MCP registration for Claude Code, Codex and Cursor |
| `.claude/skills/`, `.agents/skills/` | the skills; `.agents` mirrors `.claude` for Codex |

## Connecting

- Inside this folder the three config files above start `./formfabric mcp` (stdio); Antigravity reads `~/.gemini/config/mcp_config.json`, which `./formfabric agents install` writes. `./formfabric agents install` registers formfabric for Claude Code, Codex, Cursor and Antigravity outside the folder (`--dry-run` shows what it would write; a second run changes nothing, other servers are kept, and a server named formfabric that it did not write is left alone); a packaged app sets `FORMFABRIC_LAUNCHER` so the registration points at the app.
- Over HTTP, `POST http://127.0.0.1:<port>/api/mcp` serves the same tools to a caller holding a key: the window key, a dock tab's in-app key, or the agent key. The agent key is made fresh at every launch and written to `mcp-agent.key` in the data folder (mode 0600); an outside agent sends it as `Authorization: Bearer`. A missing or wrong key answers `401` with `WWW-Authenticate: Bearer realm="formfabric"` and a JSON body naming the endpoint and the key file. The port is the engine's port: `8380` in `./formfabric boot`, the one the desktop app prints, or `port` in `window-link.json` in the data folder. Both the port and the key change at every launch, so a saved HTTP client configuration has to read them again each time; `./formfabric mcp` (stdio), whose registration does not change between launches, is the stable connection. An outside agent holding the agent key, or a dock tab with its in-app key, may also read `GET /api/mcp/status` for `window`, `enabled`, `asking`, `waiting`, `pending`, `declined` and `always`, without the window's seal fields, which only the window reads; a missing or stale key there gets the same `401` and body as `/api/mcp`. Every other `/api/` route needs the window key, except `/api/health`, `/api/version`, `/api/engine/catalogue`, the claim route and the stdio permit route. Pictures that the page loads by address (the Chat pane's) carry a ticket from `/api/window/ticket`, signed for that one address and good for 60 seconds. The window routes need the window token; a Claude Code, Codex, OpenCode, Cursor, Antigravity or Grok Build tab started in the agent dock gets an in-app key made for that tab, from its environment (OpenCode: a remote MCP entry in the private config file `OPENCODE_CONFIG` names, reading the key from the environment; Antigravity: the `formfabric_tab` entry in `.agents/mcp_config.json` of a working folder made for that tab alone; Grok, which reads project `.mcp.json` files as Claude Code does: the same entry in `.mcp.json` of its own folder; both mode 0600, removed with the folder when the tab closes, so two such tabs open at once each keep their own), and the key stops working when the tab closes.
- Over stdio (`./formfabric mcp`), read-only tools always answer. A tool that changes the garment first asks the person in the open formfabric window, with the same prompt the window shows for agents over HTTP, and runs only when they allow it. When no formfabric window is open, or the person declines, the change is refused with a sentence that says why, and nothing changes. The question names the agent, the tool and every argument in full (hidden characters escaped), and the person answers Decline, Allow (this call only) or Always for this tool. Always is not offered for tools that store settings or folders, nor for a call that touches a file outside the agent folders. At most four questions wait at once, and an unanswered one is refused after 90 seconds; a call whose question is still waiting when the engine shuts down or its request is cancelled leaves the queue, so the window stops showing its question, and the cancellation carries on so shutdown and timeouts are not held up. A new question flashes the desktop window and its taskbar button until the person answers or the question goes away. `sim_settings` and `view_units` with no arguments only read, so they answer without asking. The same rules hold over HTTP; dock tabs skip the tool question but are still asked about files outside the agent folders. The stdio server keeps its own garment, separate from the one the window shows, so an allowed change goes to that garment.
- Files: a path an agent gives must be a full absolute path written plainly (no spaces around it, no `.` or `..` parts, no doubled or trailing slash), or the call is refused before anything is asked. Agents read and write freely in the `Agent` folder inside the data folder (mode 0700) and in the folders the person lists in the `agentFolders` setting (window only); any other place is asked about every time. The rest of the data folder is closed to agents. A read follows no link, refuses a hard-linked file, and checks that the file it opens is the one it checked. A write never replaces a file: the engine writes into a private stage folder, and each file is then created new beside its target, so an existing file is never touched; when a format writes more files than the one named, the person confirms the exact list first. `link_start`, `library_set_roots` and `component_save` with a path are for the window only. A file the garment keeps a reference to (a print image, a fabric map, a stage picture) follows the same read rules, and one outside the agent folders is asked about every time; after the answer formfabric copies it into its own `.agent-refs` folder and the garment points at that copy, so a file changed while the question waits is never read. Otherwise such an argument takes only a plain name. Agents pick components by library id (`component/sleeve-l`), never by file path. Saving into or removing from the library folders (`library_add`, `library_remove`, `component_save` without a path) is asked every time, with no Always.
- In the packaged app the frozen engine answers `formfabric-engine mcp` (stdio) and `formfabric-engine agents`, which formportal's connect relies on.

## Names

MCP tools are the command ids with dots as underscores: `sample.load` is `sample_load`, `sim.step` is `sim_step`. Errors come back as `{ok: false, error: {code, message}}` over HTTP and as tool errors over MCP. Common codes: `bad_args` (schema failed), `unknown_command`, `unsaved_changes` (`sample_load` without `force`), `unsupported`, `outside_library`, `port_mismatch`. A 503 or "engine module is not built" means run `./formfabric engine build`.

## The skills

| Skill | Use |
| --- | --- |
| `formfabric-modeling` | operating formfabric through its tools; ends with the generated tool reference between `[ffb-tools:begin]` and `[ffb-tools:end]` |
| `formfabric-assist` | the assistant's read-only `assist_*` tools (sizes, fabric advice, sewing plans) and drafting a plan into the garment; see [[Assistant]] |
| `formfabric-harness` | changing formfabric's code; routes to sub-skills `engine`, `pattern`, `shell-ui`, `service`, `desktop`, `release`, `agents` |

After any command change run `./formfabric engine build`, then `./formfabric agents sync` (and `agents sync --check` to confirm). The reference is generated; never edit between the markers.

## A typical agent session

1. `system_capabilities` and `pattern_get` to see the build and the document.
2. `sample_load` (name `tshirt`, ask the person before `force`), or draft with `pattern_draw_panel` and sew with `sew_segment`.
3. `sim_reset`, `sim_step` (frames 60 to 120), `sim_state`, then `map_show` or `map_stats` to inspect.
4. `export_run` to an absolute path. Everything is undoable with `history_undo`; use `history_list` to find the last good step.

## Live Link to Unreal

`link_start` (absolute `folder`, `every_frames`, `format` usd) writes `garment.usda` into the folder at once and replaces it atomically every N simulation frames, on document changes, on a reset and 250 ms after the frame stops moving. `link_state` shows writes and the last error; `link_stop` ends it, and so does any `file_` command. Point Unreal's USD Stage at the file; the recipe is `docs/integration/unreal-live-link.md` and has not been run against Unreal. The whole layer is rewritten each time.

## GoF hand-off

`formfabric.gof.send` (Python only) writes a GLB or FBX bundle and merges an entry into `gof.json` for formsculpt and formsurface receivers. It needs no format change; extra fields are proposals in `docs/integration/gof-handoff.md`.

## Contract

Declare commands only in `ffb-commands` with a description, ranges and a note on whether the call is safe to repeat; the schema, the palette label, the MCP tool and the skill reference all come from it. Never hand an agent a token the window did not grant.
