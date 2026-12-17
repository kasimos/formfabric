# Troubleshooting

Start with `./formfabric doctor`: it checks the toolchain, the installs and the ports.

| Symptom | Cause | Fix |
| --- | --- | --- |
| 503, "engine module is not built" | the `ffb_engine` Python module is missing or stale | `./formfabric engine build`, then restart the service |
| A new command is missing in menus, MCP or the skill | the engine was not rebuilt or the reference not synced | `./formfabric engine build`, then `./formfabric agents sync` |
| Window opens but nothing draws; 401 or 403 on `/api/` | the page was opened without this launch's claim address, or the key went to another page | open the `formfabric window: open ...#claim=...` address the launcher printed in its terminal, or restart `./formfabric boot`; the service gives its key only to the page that brings that one-time code |
| 401 on `POST /api/mcp` | an outside HTTP agent sent no agent key or the one from an earlier launch | send `Authorization: Bearer` with the token in `mcp-agent.key` from the data folder; the port and key change each launch, so use `./formfabric mcp` (stdio) for a saved configuration |
| A changing tool waits with no prompt visible | the formfabric window is behind other windows or minimised | check the taskbar: a new question flashes the formfabric window; read `GET /api/mcp/status` with the agent key to see whether a question is waiting or was declined |
| Port already in use | 8380 or 5380 taken | stop the other process or set `FFB_PORT` and `FFB_FRONTEND_PORT`; the Vite HMR port is the frontend port plus one |
| `sample_load` fails with `unsaved_changes` | the open project has edits | save, or pass `force` true after asking the person |
| The drape does nothing | no placement, or cloth not built | `sim_reset` first; place panels with `place_panel` or `arrange_place` when the garment is hand-drafted |
| Cloth crumples or seams stay open | seam lengths differ, or the wrong method | `sew_check`; leave `method` on `auto` (block descent for sewn garments); raise `close_frames` |
| Cloth passes through itself in motion | self contact limits | known open gap; use the Quality preset on short runs and read the cache validation numbers |
| Drape is slow | CPU speed above a few thousand vertices | raise `particle distance` with `pattern_set_props`, use the Fast preset, or try `device` gpu if the build has the gpu feature |
| `device` gpu reports unavailable | no adapter or no gpu feature | the simulation stays on the CPU; this is expected on machines without a GPU |
| `bad_args` | arguments failed the schema | read the parameter list in the skill reference and resend |
| `outside_library` | a path outside the library roots | use `library_roots` to see the roots, or `library_set_roots` |
| `port_mismatch` on `component_swap` | a joined port is missing or out of tolerance | `component_check`, then fix the port or pass `ease` |
| Restore dialog on start | the last session ended without a clean shutdown | Restore or Discard, see [[Recovery]] |
| Python script cannot reach the service | token or host | see [[Python-API-and-Plugins]]; the window terminal has no token on purpose |
| Export opens wrong in Blender | axis or units | pass `axis` z_up and the units the target expects; glTF is always metres and Y up |
| Alembic file will not open elsewhere | formfabric writes Ogawa files with its own writer, checked against our own reader only | try USD, glTF, MDD, PC2 or FBX, and report the reader and version |
| Welded export still has open edges | weld joins only sewn seam edges; a quad rim with a notch triangle can leave open wall edges on a thick mesh | export triangles, or fix the rim with the topology tools |
| `build_app --dry-run` reports a file not executable | a lost file mode | restore the executable bit on `build_app` and the `setup/` scripts |
| Browser console shows a missing WebGPU adapter | headless or software rendering | expected; the solver runs natively, not in the webview |

## Getting help

Run the narrowest failing command through the Python API or the MCP server and read the engine's `code` and message; they are the engine's own. Report issues from Help, Report Issue. Include the version (`system_info`), the platform and the steps. Known open items are listed in `CHANGELOG.md`.
