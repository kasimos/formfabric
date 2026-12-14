# HASHOUT_LOG · native

Living context for the Rust engine. What would be comments in the crates lives here, newest first. Read before editing anything under `native/`.

## v0.47.0 · 2026-12-14 · the gpu solver in motion, and a drape test for the physics

- `ffb-gpu/src/solver.rs` :: `move_colliders`, `step`, `apply_fix` · recording on the gpu ran (`sim.state` device_active gpu, lavapipe llvmpipe in the sandbox) but the gpu stepper set the body to the frame's end pose and had neither the seam hold nor the crossed-face push: MPFB2 female dress walk, 81 frames, seam gap 2.8 mm, 17 to 30 body points through (cpu: 0.1 mm, 0). Now `move_colliders` records the path and `step` sweeps it in sub-frames (`moving::split`, `moving::lerp`), reading back only the last; then `apply_fix` runs `Solver::correct` (new, `ffb-sim/src/correct.rs`: `push_faces` then `hold_seams` on given positions) on a cpu twin that shares pins, params and colliders, and writes moved vertices back position-only. A vertex moved more than 0.5 mm also gets zero velocity: keeping it pumped the hem (self-intersections 851); zeroed, 53 (cpu 55). Measured: seam gap 0.08 to 0.53 mm, 0 to 1 body points through, 63 s on lavapipe against 24 s for the cpu solver on two cores. Lavapipe is the gpu emulated on the cpu; no real-gpu timing was possible here.
- `ffb-commands/src/sim_cmds/drapetest.rs` :: `fabric.drape_test` · the BS 5058 Cusick test: a ring-meshed specimen (one ring on the disc edge) clamped inside the disc, settled on the session method and device until the fastest vertex is under 2 mm/s for 10 frames, shadow area by 1 mm rasterising, coefficient (shadow minus disc) over (specimen minus disc), nodes from the outline in 5 degree bins.
- Measured with it (300 mm on 180 mm, 10 mm mesh): Implicit settles every preset in 0.6 to 6 s, 35 to 98 percent, in the published range (101 apparel fabrics 14 to 95 percent; 30 to 98 percent for this geometry); order runs taffeta, silk and knits low to canvas, denim and leather high. Chiffon at 52 percent looks stiff for 46 g/m2; its bending is provisional. VBD does not reach the same state for light shirting: poplin 8.4 percent at 3x8, 4.0 at 3x200, 28.2 at 40x8, never settled, dropping 70 mm on a 60 mm ring (stretching too); denim agrees with Implicit only at the final preset. Iterations do not converge it, substeps help, self contact is not the cause. The gpu VBD reaches 40.5 percent, also unsettled. This is the main reason VBD garments look limp. Next: find why the VBD substep does not reach the backward Euler minimum on light, stiff-in-plane cloth; the drape test is the gauge. The Implicit walk tangles the back of the skirt at the normal preset (no self contact), so the auto method stays VBD for now.

## v0.46.0 · 2026-12-14 · smoother cloth on the body, every solver following a moving body

- `ffb-sim/src/implicit/mod.rs` :: `step_implicit`, `ffb-sim/src/neural.rs` :: `step_neural` · only VBD used the collider path that `move_colliders` records; Implicit and Neural set the body to the frame's end pose for every substep, so a walking leg jumped 30 to 60 mm through the skirt each frame. Both now split the frame the same way (`moving::split`, 6 mm of body travel per substep, at most 8 times) and move the body along the path each substep.
- `ffb-sim/src/seamhold.rs` · not for Neural. On MPFB2 female in the dress, standing (35 frames): with the hold, the skirt rose into a stiff flare (self-intersections 491, body points covered 562 to 444); without it, 157 and 511, seams still under 0.4 mm. Moving vertices outside DAT's tracking makes it read the cloth as tangled.
- Neural still shortens and lumps the skirt over a walk (81 frames: covered 562 to 330, self-intersections 3484, 760 s on two CPU cores against 23 s for VBD). Left for a later version; VBD is the recording method.
- `ffb-sim/src/facepush.rs` :: `push_faces` · body points pushed any cloth face within the skin offset (3 mm) in front of them out to the offset, which at fine resolution raised a bump over every body vertex under the cloth (rows of dimples over breasts, hips and back at 11 mm spacing). Now a face is pushed only when a body point has crossed it, to 1 mm clear (`CLEAR_MM`); the vertex skin offset keeps cloth off the skin as before. Measured: MPFB2 female dress at 11 mm, standing, no dimples and no poke-through (before: dimples; with the face push off entirely, the breast tips poke through); MPFB2 walk at 22 mm, no poke-through in any frame, seam gap under 0.2 mm; X Bot dress walk, no poke-through; X Bot T-shirt walk 3 to 9 body points through at the robot's shell edges (0.45.0: 1 to 7).
- `ffb-commands/src/sample_cmds.rs` :: `load` · `particle_distance` (4 to 40 mm) drafts the sample's panels at that spacing, so the fitted placement is made for the finer mesh; setting it on panels afterwards re-meshes them back to their flat placement. 22 mm: 3539 triangles, 21-frame standing drape 7 s; 11 mm: 14255 triangles, 25 s.

## v0.45.0 · 2026-12-14 · seams that stay sewn, the walk on MPFB2, characters without their clothes

- `ffb-sim/src/seamhold.rs` :: `hold_seams` · seams were zero-length links as stiff as the fabric, so they stretched open under motion like the fabric does: on the Female Locomotion walk the sample dress's waist seam opened 17.9 mm on Sophie and 8.7 mm on X Bot, the T-shirt's sleeve seams 26 to 37 mm. A seam (rest length 0) now latches once its sides come within the closing gap or 5 mm (`LATCH_MM`; T-shirt seams settle near 3 mm); after that, at the end of every substep (after the body and face pushes, before self-contact settles) and every frame (after untangling), its sides are brought together over 10 passes, each moving by its inverse-mass share, pinned sides fixed. The joined point is then set outside the bodies as one point and its sides follow (`set_out_held`), three rounds, ending on a close. Tried and dropped: resolving each moved vertex alone opens seams that lie on the body (the two sides find different surfaces, 15 to 22 mm at the shoulder); holding again after self-contact pulled armpit seams across the arm (penetration 55 mm).
- Measured (probe `motionfit`, walk, 81 frames, seam gap / self-intersections, before and after): Sophie dress 17.9 / 330 to 0.04 / 57; X Bot dress 11.2 / 33 to 0.42 / 47; X Bot T-shirt 7.4 / 688 to 4.6 / 544; Jennifer T-shirt 26.2 / 263 to 6.5 / 300. T-shirt seams under the arm still part by a few millimetres where the arm presses the sleeve to the side.
- `ffb-anim/src/retarget.rs` :: legs in `Retargeter::new` · a leg was a thigh whose direct child is a calf. MPFB2 splits thigh and shin into twist segments (upperleg01, upperleg02, lowerleg01, lowerleg02), so no legs were found: the crouched-source calibration never ran and the feet were never grounded, and every Mixamo walk on the built-in bodies played crouched, lunging and off the floor. Calf and foot are now found up to two unmapped joints down (`TWIST_DEPTH`). MPFB2 female on Female Locomotion now removes 57.8 degrees of knee bend and 16.3 of neck lean (male 55.4 and 40.5) and walks upright on the floor. Mixamo-to-Mixamo plays the clip directly and is unchanged.
- `ffb-body/src/import/mod.rs` :: `leave_out` · `Raw.meshes` holds each mesh's name and vertex range (FBX node name, glTF mesh or node name); `Options.leave_out` drops the triangles of meshes whose names contain a given word and compacts. An unknown word is refused with the file's mesh names. Checked on Sophie: `Ch02_Cloth` comes off, but her `Ch02_Body` has no torso or arms under it (Mixamo removes hidden skin), and Amy, Eve and Jennifer carry their clothes in the body mesh; none of the owner's Mixamo women can be undressed. Clothing tests use MPFB2 female (rigged, nude) and, for still drapes, ClothCraft's MakeHuman mannequin (CC0, MIT repository, used outside the tree).
- Solvers compared on MPFB2 female in the sample dress on the walk (`solvers.png` in the hand-back): VBD (the default for seamed garments) holds together but is coarse (cloth edges about 23 mm); implicit crumples; Neural (NeDO) is fine standing but rides the skirt up to the hips in motion with 2459 self-intersections, and takes 539 s for 81 frames on two CPU cores against 24 s. Next.

## v0.44.0 · 2026-12-14 · figures in pieces, and MetaHuman packages

- `ffb-body/src/import/mod.rs` :: `read_parts`, `merge`, `read_raw` · each file is read to a `Raw` (what `read_sample` did before `finish`), the raws are merged, and `finish` runs once, so units, the up axis and grounding apply to the whole figure and a head keeps its place on the body. When every part knows its unit (FBX and glTF do), each is scaled to millimetres before the merge and the merged unit is 1; otherwise positions are left as read. Joints join by exact name; a new joint's parent is looked up by its parent's name; weights are remapped to the merged joint indices; a part without weights gets empty ones, which `finish` replaces with computed weights (the existing fallback for weights summing under 0.5); a part without colours gets light grey when another part has colours.
- `ffb-commands/src/body_cmds/parts.rs` :: `unpack`, `unreal_message` · a .zip is unpacked into a fresh folder under the system temporary folder (named by process id and time, removed when the `Unpacked` value drops, also on error), entries through `enclosed_name` only, dot-files and `__MACOSX` skipped, at most 4096 entries and 2 GB. Mesh files are ordered body, then head or face, then the rest, by file name. A zip holding `Manifest.json` and `.uasset` files, an `.mhpkg` or an `.uasset` is refused with export steps; the name and engine version come from `Manifest.json`.
- Why `.mhpkg` is not read: checked on the owner's 18 packages (UE 5.8). Each is a stored zip of `.uasset` files plus `Manifest.json` and `FileList.json`; the character asset's bulk data is compressed (no raw MetaHuman DNA header, `DNA` followed by a version, appears anywhere; three PNG thumbnails do), and editable characters such as MHC_Maria (8.9 MB) hold the parametric state from which Unreal builds the mesh. Reading them would mean reimplementing Unreal's package format and Epic's character assembly.
- The owner's `mhc_elle_meshes.zip` (body, head and two eyes as FBX, no skeleton, no materials, metres, Y up): head 24,049 vertices, body 30,455; merged 56,044 vertices, 1,630 mm tall, A pose.
- Automatic rigging through formrig (frg-rig `guess` and `build`, frg-skin `bind`, as a pinned git dependency) was built and not shipped: on Elle the guessed elbow and wrist markers sit about 150 mm too high (wrist at 1,004 mm, hands hang near 850 mm), the upper-arm bone runs beside the chest, and a voxel bind gave 536 of the chest-side vertices to the upper arm, so a T pose pulled the chest out into wings. Heat binding falls back to voxel on open meshes, and Elle's body is open at the neck. The code is kept outside the repository for the next attempt, which places the arm markers from the arm's own geometry first.

## v0.43.1 · 2026-12-13 · the sample dress clears modelled clothes

- `ffb-commands/src/sample_cmds/draft.rs` :: `clear_taper` · the dress side seam runs straight from the chest line (`chest_half - 10`) to the waist; at every 10 mm over the lower three quarters of that run the torso ring perimeter plus 40 mm, over four, must lie inside the line, and the waist half-width is raised to the smallest value that achieves it (solving the linear taper for the waist end). The report gives `waist_finished`. Measured waist plus ease stays the floor. Sophie: measured waist 884.6 at the sweater tuck, sweater hem 1042 at 50 mm above it, finished waist 1112 (was 965); X Bot 752 (was 674); Jennifer 729 (662); David, Amy and MPFB2 Female unchanged.
- The same clearance for the skirt's waistband was tried and left out: the skirt slides off Sophie with or without it (her closed sweater shell covers the band's height and her legs and shorts are open shells), so it was not shown to help.
- G3 experiments not kept (measured on X Bot and Sophie walking in the sample dress, `probe` `motionfit`): splitting a body collider into connected shells and taking the deepest inside shell, and body point against cloth triangle penalties inside the VBD iterations (15 mm and 35 mm reach). Neither lowered poke-through; both raised penetration (X Bot 0.54 mm to 5.8 and 11.7) and self-intersections. Sophie's surfaces are mostly open (legs, shorts, hair cards; game characters drop hidden skin), so inside tests on them are unreliable. The probe's poke count also counts the underside of a sweater hem (normals pointing down into the gap) and a hand lying on a skirt; it now counts only body vertices the dress covered at frame 0, and the hem underside still inflates it. Renders were the deciding check.

## v0.43.0 · 2026-12-13 · sending to FormShot

- `ffb-commands/src/formshot_cmds.rs` · a client of FormShot's live link (FormShot `docs/LIVE-LINK.md`, `docs/SCRIPTING.md`, checked against FormShot 0.23.0 at 92775b1 running headless). `net::connect` reads the discovery file, connects to 127.0.0.1 with a 3 s timeout and a 120 s read timeout, says `hello`; `with_conn` keeps one connection, sends `link.hello` once per source (which resets formfabric's `txn` to 0, as FormShot forgets it), and reconnects once on a lost connection. Replies are matched by id; event lines are skipped. Link ops carry their arguments in `args`.
- `garment_upserts` · from `link_scene` (the same export scene the USD link writes): one part per export object, quads split, normals from `vertex_normals`, positions times 0.001, identity matrix (world placement), the first group's material. Fabric colours are sRGB in the document (the viewport treats them so), FormShot wants linear: `srgb_to_linear`.
- `body_upserts`, `swatches`, `merge_shades` · FormShot materials are one colour per part, so a coloured figure is split: farthest-point seeds (every seventh vertex, at least 0.22 apart in square-root linear space, at most 6), eight k-means rounds, then clusters merged when their sRGB chromaticity is within 0.07 and their luminance within 2.2 times (Sophie's lit and shaded skin merge; her hair, 4.8 times darker, and her sweater, 0.105 away, stay apart). A triangle goes to the label two of its vertices share, else its first vertex's. Normals come from the whole posed mesh, so part borders shade smoothly.
- Keys and material names carry the colour (`body/<id>/<hex>`, `<name> #<hex>`): FormShot applies a material only when a part first arrives and shares a material by name within a link, so a reused key or name kept stale colours in the first runs.
- Source is fixed per session (`formfabric:<path>` or `formfabric:untitled`) from the first send until `file.new` or `file.open`; deriving it on every send made a save start a second group in FormShot.
- `follow` · the USD link's pattern: a thread polls the sim frame every 50 ms, sends at most every 150 ms while frames move, once more 250 ms after they stop, and at once after an edit (`after_change` rebuilds the payload and bumps `version`; that sync is `complete`, so removed panels hide). Figures are resent only when the payload's body version changed. Twenty failures in a row stop following with "FormShot stopped answering". On wasm the module compiles with dead-code allowed; `formshot.send` answers `unsupported`.
- Measured on the sandbox (two cores, headless FormShot, CPU): first send of X Bot in the sample dress 99 ms, 3 parts; Sophie 108 to 121 ms, 2 panels and 4 figure parts; a follow frame 34 to 37 ms; FormShot's still 640 x 800 at 64 samples with denoise 20 s.

## v0.42.1 · 2026-12-13 · figures keep their own colours

- `ffb-body/src/import/paint.rs` :: `decode_png`, `Image::sample`, `Paint` · its own PNG decoder (the `png` crate, already in the lock through `ffb-io`; `ffb-io` depends on `ffb-body`, so the decoder cannot be shared the other way), 64 megapixel cap, bilinear sampling with wrap. `Paint` averages every sample that lands on a vertex, so a vertex on a UV seam gets the mean of its corners. Vertices no material touched are light grey.
- `import/fbx.rs` :: `look_of`, `texture_bytes` · the material's `pbr.base_color` when ufbx filled it, else `fbx.diffuse_color`. Texture bytes from the embedded content, the video element, the first file texture of a layered texture, then the file next to the FBX by relative path or bare name, then the absolute path. FBX UV origin is bottom left, hence `1 - v`. FBX colour values are taken as sRGB, as three.js reads them. Mixamo's textured figures (Sophie, Amy, David, Jennifer, Eve) embed PNG; X Bot and Y Bot have flat colours only.
- `import/gltf_reader.rs` :: `paint_primitive` · `baseColorFactor` (linear, converted to sRGB bytes) times `COLOR_0` times the base colour texture at its own `texCoord` set; images from a buffer view, a data URI or a file inside the model folder (`external`'s checks). A primitive with no material, texture or colours paints nothing.
- `import/mod.rs` :: `compact` carries `colors` through the same remap as weights. `finish` keeps them only when there is one per vertex.
- `ffb-body` :: `Body::colors` is `#[serde(skip)]`: it never enters the body JSON, the light snapshot drops it, and `ffb-io` writes it as `bodies/<id>.rgb` (3 bytes per vertex) beside the `.json` and `.bin`. An older version keeps the entry as unknown and writes it back; `attach_rgb` ignores it when the count no longer matches.
- `ffb-commands/src/body_cmds/view.rs` :: `body.colors` (`body_colors`) · base64 RGB in the stream's vertex order, or null.

## unreleased · 2026-12-09 · the form-mcp standard

- `ffb-commands/src/lib.rs` :: `hints`, `FILE_OUT` · `Hints` lost `Default`; every hint set goes through the `const fn hints`, which fails the build for read-only and destructive together. `EXTERNAL` (open world, not destructive) is gone: the file writers (`file.save`, `exchange.export_dxf`, `fabric.export`, `export.run`, `gameready.run`, `schematic.export`, `capture.write`, `bake.run`, `component.save`, `library.add`, `link.start`) are `FILE_OUT` (destructive, closed world), and the importers (`fabric.import`, `body.import`, `trim.import`, `exchange.import_dxf`) are `WRITE`. A local file is not the open world.
- Schemas · every argument that names a file or folder carries `"x-ffb-path"`: `file` for the path a command reads or writes in the call, `folder` for `link.start` `folder` and `library.set_roots` `paths`, `ref` for a file the engine keeps and reads later (`print.add` and `print.set` `image`, the fabric `maps` slots, `stage.set` `hdri` and `background.image`), `library` for a library id (`component.insert` `from`, `component.check` and `component.swap` `with`). `stage.set` `background` now lists `image` under `properties`. The service gates agent calls by this mark.
- `ffb-commands/src/fabric_cmds/package.rs` :: `read_map` · a map name that is not stored in the project and is not an absolute path is `not_found`; it is no longer read relative to the engine's working folder.

## v0.32.0 · 2026-11-30

- `ffb-commands/src/library_cmds/store.rs` :: `data_dir`, `data_dir_from` · `FORMFABRIC_DATA_DIR` given as `~` or starting `~/` (or `~\` on Windows only) resolves under the home folder, as the service's `config.data_dir()` does with `expanduser`; extra slashes after the tilde stay under the home folder too. Before, the engine took it as a relative folder under its working directory, so the library and its roots file lived apart from the garments and autosave. `~user` is still taken literally here.

## v0.25.0 · 2026-11-16

- `ffb-commands/src/output_cmds/scene.rs` :: `collect` · a panel that cannot be meshed fails UV layout, Export, Bake and Game-Ready with `panel <id> "<name>" cannot be meshed: <reason>`; the error used to give the reason only. The commands still stop on the first such panel (skipping it is a product choice).
- `ffb-io/src/export/mod.rs` :: `formats` · the gltf and glb entries of `export.formats` carry their own `units` option with default `m` (glTF 2.0's unit); every other format keeps `mm`. `export.run` already fell back to metres for gltf, glb and abc when `units` was absent (`output_cmds/export.rs` `common`), but the window's Export dialog sends every option at its advertised default, so it wrote millimetres and Import Body with automatic units refused the dress ("860598 mm tall"). `format_options` (the `export.run` and `gameready.run` schemas) is unchanged, so Game-Ready, scene export and the link are not affected. Alembic's advertised default stays `mm` although its fallback is metres (left as is).
- `ffb-commands/src/viz_cmds/capture.rs` :: `capture.write` · `kind` accepts `mp4` (schema enum, the `matches!` in `write`, `magic_ok`). An MP4 starts with a box whose type at bytes 4..8 is `ftyp` (ISO/IEC 14496-12); the first four bytes are the box size and vary, so only the type is checked. The window records MP4 where `MediaRecorder` has no WebM (the macOS WebView) and writes it through the engine once the schema lists `mp4` (`frontend/HASHOUT_LOG.md`, `viz/capture.ts` `writesKind`); before, it downloaded the file instead of saving it to the chosen path. The description changed with it, so the agent skill references and `python/formfabric/catalogue.json` need `./formfabric agents sync` and the snapshot.

## v0.24.0 · 2026-11-15

### Command audit (ffb-commands, first half)

- `component_cmds.rs` :: `create_run` · port `groups` are summed with `checked_add`; the plain sum wrapped in release builds, so `[u64::MAX, 2]` passed for one span and `Port::runs` sliced out of range. `ffb-pattern` `Port::runs` now uses a checked fold as well (see File hardening).
- `component_cmds/file.rs` :: `check_numbers` · a panel's `place3d.pose` must be finite. It is the only `f32` data in a panel and serde reads `1e39` as infinity; the project then saved `null` and could not be opened.
- `exchange_cmds/import.rs` :: `run` · imported panel ids always start after the ids in use, also for `as_new`. Numbering from 1 made the replaced panels' seams, tacks, pins and style lines match the new panels; with fresh ids the sew and component hooks prune seams, tacks and components in the same undo step, and pins and style lines are left pointing at no panel, as after `pattern.delete`.
- `body_cmds/library.rs` :: `title` · upper-cases the first letter by `chars()`; the byte slice panicked on a folder such as `élan-form`, which took `body.list`, `body.load_default` and `sample.load` down.
- `body_cmds/ops.rs` :: `quaternion` · `{axis, angle}` takes an angle within 1e6 degrees. A larger one became infinity in `f32` and a NaN pose, saved as `null`.
- `anim_cmds.rs` :: `after_change` · `sample.load` is treated like `file.*`: it resets the document without `file.new` when a body is kept, and a running recording went on and was harvested into the new project.
- `fabric_cmds/package.rs` :: `read_map`, `MAP_EXTENSIONS` · a map read from disk must be a regular image file (png, jpg, jpeg, webp, tif, tiff, bmp, gif) of at most `ffab::MAX_IMAGE`. Any path was packed before, including `/proc/self/environ`, and `ffab::unpack` refuses larger maps anyway. Project entries are not limited.
- `args.rs` :: `write_atomic` · returns `unsupported` on wasm32 before `SystemTime::now` and `process::id`, which panic there.
- `lib.rs` :: `dispatch` · the hooks run whenever the epoch moved, also when the command returned an error; the error is returned unchanged. With `?` on the run call a command that changed the document and then failed (a late failure in `sample.load` after its reset) left the stream, seam repair, solver and anim clean-up one step behind. Hooks never read the command result, and nothing runs when the epoch did not move.
- `file_cmds.rs` :: `open_data` · runs `sew::prune` then `trim::prune` on the garment before `Session::reset`, outside the history. The hooks skip both for `file.*`, so seams with an empty side or a segment past the outline survived until the first edit and were then removed inside that edit's undo step. A no-op on the four sample projects. `args::validate` still checks only presence, type and enum; central range checks were left for after the release.

### Pre-release audit · commands from mesh_cmds onward

- `pattern_cmds/points.rs` :: `split_line` · `count` on a segment shorter than 1e-6 mm returns `invalid_geometry`. `t_at_length` gives 0 for every piece there and `path::split_many` divides by the previous parameter, so the split wrote a NaN point that `file.save` stored as `null` and `file.open` refused.
- `sample_cmds.rs` :: `pick_body`, `no_skeleton` · the body is validated before the document is reset. A session body is checked with `Info::new` first; a default body is loaded with `body.load_default` first, checked, then carried across the nested `file.new` and renumbered to id 1, so the end state of a successful call is unchanged. Before, a body without a skeleton or an unknown body name failed after the garment and history were already gone (the window always sends `force: true`).
- `sim_cmds.rs` :: `after_change`, `viz_cmds/run.rs` :: `after_change` · `sample.load` is treated like a `file.` command: the overlay signature cache is cleared and an active map or comparison job is stopped. With a kept body `sample.load` resets through `Session::reset` without a nested `file.new`, so both survived into the new garment. Same change as `anim_cmds.rs`.
- `place_cmds/volumes.rs` :: `edit_volume` · `joints` must hold exactly two entries; shorter lists indexed out of bounds (the dispatcher does not enforce `minItems`).
- `sew_cmds/pleat.rs` :: `gather` · a seam with an empty side a returns `bad_args` instead of underflowing `len() - 1`. Reachable only from a damaged project, since `file.open` does not validate seams.
- `pattern_tools_cmds/tools.rs` :: `trace_run`, `pattern_tools_cmds/links.rs` :: `instance_run` · the new panel name is validated before the first mutation. Both commands changed the source or the existing copies and then returned the name error, with no undo step.
- `remesh_cmds/ops.rs` :: `remesh` · when every panel fails the garment is restored before the error; `output.retopo.regularize` was written ahead of the run.
- `pattern_cmds/panels.rs` :: `duplicate` · copied prints get fresh ids from `trim::next_print_id`. Print ids are garment-wide and `print.set` and `print.delete` take the first match, so a copy's prints were unreachable.
- `viz_cmds/store.rs` :: `edit` · the `Edit::Garment` step is recorded only when the garment changed; an empty `stage.set` used to add a no-op undo step.
- `trim_cmds/finish.rs` :: `add`, `crease` · ratio (0.2 to 2, elastic kinds), strength (0 to 20) and crease angle (0 to 360) are range checked on creation, with the limits and wording of `finish.set`.
- `snapshot_cmds.rs` :: `now` · guarded for wasm32 (returns 0), like the other clocks in the crate; `SystemTime::now()` panics there.
- Not changed, for later: `sew_cmds/common.rs` :: `count` reads a negative integer as 0; `sew.edit` accepts a seam sewn to itself; `bake.run` deletes already written maps when a later write fails instead of restoring them.

### Solver and GPU (pre-release audit)

- `ffb-sim/src/selfcol.rs` :: `SpatialHash::build` · the "more than 64 cells" test uses saturating spans and a saturating product. The plain `i64` form wrapped for a triangle spanning about 1e20 mm or more, the triangle was kept, and the cell loop allocated until the process aborted.
- `ffb-gpu/src/contact.wgsl` :: `sc_count`, `sc_fill` · the same test returns early when a cell index is beyond plus or minus 2^29 or an axis spans more than 64 cells, before the `i32` product. Both functions carry the identical condition because they must agree on which triangles are hashed. Not run on a GPU; validated with naga 30.0.1.
- `ffb-sim/src/model.rs` :: `Model::build` · `model.triangles` holds only triangles whose indices are in range (it was a clone of `cloth.triangles`), and `tri_pressure` indexes that list. Self contact indexed positions through the unfiltered list.
- `ffb-gpu/src/solver.rs` :: `GpuSolver::new` · `required_limits` takes the adapter's `max_buffer_size` and `max_storage_buffer_binding_size`, never below the defaults. At the defaults (256 MiB, 128 MiB) a mesh collider above about 559,000 triangles (160 bytes each, allocated at 1.5 times) failed validation and wgpu panicked in `set_colliders`, past the CPU fallback.
- `ffb-gpu/src/solver.rs` :: `GpuSolver::step` · the readback uses `try_cast_slice` and stops at the mapped length; a failed mapping keeps the last positions instead of indexing an empty slice.
- `ffb-commands/src/sim_cmds/runtime.rs` :: `spawn` · the step inside the `ffb-sim` thread runs under `catch_unwind`. A panic there ended the thread while `running` stayed true, so the window showed a simulation that never advanced. Now `running` is cleared and `device_note` says the simulation stopped and needs a reset. `anim_cmds/record.rs` and `link_cmds.rs` already guard their threads. Added in the verification pass; no input was found that makes a step panic, so the guarded path itself was not executed.

### File hardening (ffb-io, ffb-body, ffb-anim, ffb-pattern)

- `ffb-io/src/project.rs` :: `save_with_bodies` · the garment JSON is read back as a `Garment` and every body through `body::decode` before the zip is written. serde_json writes NaN and infinity as `null`, which `open` refuses, so a save that would not reopen now fails with a message and the file on disk stays as it was (`file_cmds::save` writes only after this returns). The reader stays strict: a `null` read as 0 would change a pose or a point without telling anyone.
- `ffb-io/src/body.rs` :: `decode` · the byte count uses checked arithmetic (vertex and triangle counts come from the file), and a coordinate that is not finite or lies outside plus or minus `dxf::MAX_COORD_MM` is refused. The bound is there because `measure::Slicer::new` and `place::Ring::slice` size buffers from the body's extent; one vertex at 3e12 mm asked for 9 TB, and an allocation failure aborts the process past the panic guard.
- `ffb-body/src/import/mod.rs` :: `finish` · refuses non-finite points (glTF and FBX let them through; OBJ and Alembic did not) and a body reaching past 100 m after conversion, so nothing can be imported that the save would then refuse. The height message still comes first, because wrong units are the usual cause.
- `ffb-body/src/import/gltf_reader.rs`, `ffb-anim/src/gltf.rs` :: `read`, `parse` · a node that is its own ancestor is an error; the gltf crate does not check it and every parent walk below assumed a tree. `gltf_reader` also checks each index against its primitive's vertex count before `compact` indexes with it.
- `ffb-body/src/import/abc.rs` :: `props` · the entries of a leaf property are charged to the byte budget; many leaves may share one group, and only compounds were counted.
- `ffb-body/src/measure.rs`, `place_defaults.rs`, `ffb-anim/src/retarget.rs` :: `arm_chains`, `leg_chains`, `Retargeter::new` · parent walks stop after one pass over the joints, like `depth` and `ancestors` already did. Joints of a body in a project file are not guaranteed to be a tree.
- `ffb-anim/src/clip.rs` :: `Clip::check` · parents must come before their joints. `order_parents_first` already guarantees it for imports and `world` already assumed it; a stored entry could break it and index past `children` in `Retargeter::new`.
- `ffb-anim/src/bvh.rs`, `gltf.rs`, `fbx.rs` :: `parse` · joints times frames is tested against `MAX_VALUES / 7` before the frame buffers are filled; a 40 KB BVH with channel-less joints used 2.7 GiB before `check` refused it.
- `ffb-io/src/dxf.rs` :: `tokenize` · strips a UTF-8 byte order mark and reads a decimal comma in the real-number group codes (10 to 59, 110 to 149, 210 to 239, 460 to 469, 1010 to 1059). Before, such a value failed to parse and every reader fell back to 0. Text codes keep their commas (`Quantity:0,1`).
- `ffb-io/src/aama/read.rs` :: `plain` · a notch line goes to the containing outline whose boundary is nearest, not the smallest one. Two pieces at the same place (the T-shirt sleeves) otherwise gave both notches to the first piece.
- `ffb-pattern/src/sew/remap.rs` :: `on_reverse`, `apply_pending` · `Op::Reverse` now remaps ends on inner paths too. `xform::bake` reverses the outline and every inner path together when a transform flips the panel, so `apply_pending` reads the inner point counts from the panel at apply time; an open path maps segment s to count - 1 - s. Ends with a segment out of range are left for `prune` (the old expression underflowed). `Op` keeps its shape.
- `ffb-pattern/src/path.rs` :: `split_many` · a ratio that is not finite splits at 0 and ratios are clamped to 0..1. The point count stays one per parameter because dart, slash, notch and seam follow-up index by it.
- `ffb-pattern/src/component.rs` :: `Port::runs` · group sizes are summed with a checked fold; an overflow is treated like any other mismatch.
- Known and left: `ffb-io/src/abc/read.rs` has the same leaf accounting gap and no caller; panel-local points outside `Panel` (pins, hardware anchors, tack ends, prints, style lines) do not follow `pattern.transform` mirror or scale, which needs the garment and so belongs to the command.

## v0.19.0 to v0.23.0 · 2026-11-02

### Workspace and library (Phase 19)

- `scene_cmds.rs` holds `scene.tree`, read only, with no hook. `fabric_cmds/arrange.rs` holds `fabric.copy`, `fabric.merge` and `fabric.order`; `trim_cmds/style.rs` gains `style.copy` and `style.merge`.
- Library kind `place` (`.ffplace`) stores the body placement and arrangement points; `insert_place` lands as one `Edit::Bodies` step. `stage.set` takes `background: {image, fit}`.

### Animation (Phase 20)

- `CacheLayer` gains `kind` (pattern or trim), `locked` and `offset`; `Anim` gains `auto_key`; all serde default so older projects load. Cut and merge write new `cache/<id>.bin` entries (orphans go to the trash and undo restores them), so cache bytes stay out of undo snapshots.
- Frames resolve top down: the last visible layer holding the frame wins. A merge fills gaps by linear interpolation of panel positions and body offsets and quaternions; the top selected layer keeps its id.
- Auto key is a snapshot comparison in the anim hook after each change and amends the last undo step. Pin tracks are `pin:ID` keys applied through `set_pins` before every solver substep while recording.
- A recording with hardware bindings also stores a trim layer (one point per hardware item from the stored barycentric weights). Cache export skips trim layers and starts at `layer.start`.

### Export and retopology (Phase 21)

- `ffb-io/src/export/weld.rs` builds a weld map with a per corner `uv_ix`; OBJ, FBX, USD, glTF (`single_index`) and the cache formats write through it, and cache frames reduce through the same map. `output_cmds/weld.rs` holds the modes and seam groups.
- Thick export works with quads, with walls that follow a welded boundary; `quad_swap` no longer skips thick scenes. Welded thick quads still leave open edges at a notch triangle in the quad rim.
- `bake.run` adds diffuse, metalness, roughness and opacity and `fill_px`. `trim.import` reads FBX through `ffb_body::import::fbx`, now `pub mod`.
- Topology authoring lives in `ffb-remesh` (`topology.rs`, `topo_ghost.rs`) with twelve `topology.*` commands in `remesh_cmds/topo.rs`; data is `Garment.output.retopo["topology"]`. Ghost points are computed per call at the same arc length fraction of the partner seam side (flipped on reversed seams). Duplicate mode keeps both meshes but the OBJ exporter takes the first mesh per panel id.

### Solver (Phase 22)

- Skive is `finish.add` kind `skive` with the percent in `EdgeFinish.strength`: band bending scales by one minus the percent (floor 5 percent) and thickness by the same factor (floor 10 percent); `stiffen_bands` multiplies factors where bands overlap; stretch and shear are untouched.
- `Params.untangle` (off by default, normal, flipped) runs `untangle_frame` from `finish_frame`: newly intersecting pairs separate along the triangle normal, at most 2 mm per vertex per frame at gain 0.5, never seam-near or pinned vertices. Opt-in because it did not reliably lower the T-shirt walk's pairs.
- `Solver::push_out` also projects vertices deeper than the 40 mm contact reach (search 400 mm) to the collider surface plus skin offset. `refit` reports `inside_start_mm` and accepts `maintain` only at maintaining values (Refit never edits the pattern, PATENT_NOTES 2.5).

### Alembic and quad regularity (Phase 23)

- `ffb-io/src/abc/` is formfabric's own Ogawa container and archive writer plus a strict reader; `export/abc.rs` writes the scene. Time starts at 0 with samples 1/fps apart; object aggregate hashes are 32 zero bytes; faces are reversed to Alembic's clockwise order. Blender acceptance is an owner check.
- `ffb-body` cannot depend on `ffb-io`, so body import has its own small Ogawa reader in `import/abc.rs`; `body.import` takes `sample`.
- `ffb-remesh` regularity sits behind `Params.regularize` and `remesh.run{regularize}` (default off, part of the cache key): integer edge offsets, holonomy singularities, a successive shortest path min-cost flow with an outside node for rim edges, long-edge splits, zero-edge collapse and triangle pairing; the geometric extract is the fallback and the Report says why. Irregular vertices 300 to 263 over densities 1 to 3, worse at 1 and 1.5.
- Toolchain: clippy 1.99.1 flags `chunks_exact` with a constant size; use `as_chunks`.

## v0.7.0 to v0.9.0 · 2026-11-01

### Solver (ffb-sim)

- Units inside the solver: millimetres, seconds, grams; `Material::from_physical` converts the SI fabric values. `SeamPair` and `SeamBind` stiffness at or below 0 defaults to the cloth's largest stretch stiffness.
- `triangle_grain` is radians counter-clockwise from +y of the rest shape to the warp: weft axis (cos g, sin g), warp axis (-sin g, cos g). Winding normals must face outward for pressure and fold angles.
- Membrane per triangle: F = Ds Dm^-1 in the grain frame, energy 0.5 ku (|f_u| - 1)^2 + 0.5 kv (|f_v| - 1)^2 + 0.5 ks (f_u . f_v)^2 times rest area; compression at 5 percent of tension. Bending: dihedral hinge 0.5 B 3 l^2 / (A1 + A2) (theta - theta0)^2 with B blended between weft, warp and bias by the hinge direction; buckling softens it under compression.
- Contacts are penalties inside the sweeps (stiffness 1000 m / h^2) with smoothed Coulomb friction from the lagged normal force, then a hard projection. Friction lives inside the solve because friction applied to positions afterwards locked stiff cloth.
- Shrink scales the rest shape in the grain frame; mass uses the unshrunk area. Pressure is in pascals along the outward normal.
- `reference_step` is implicit Euler with conjugate gradient on the same energies, used by `sim.compare`.
- Examples (not tests): `drape_sphere`, `tube_capsule`, `gradcheck`, run with `cargo run --release -p ffb-sim --example ...`.
- Known: VBD under-converges on stiff woven cotton at 10 iterations and is far slower than its target (see BUILD_NOTES for the numbers).

### Simulation runner (sim_cmds)

- `adapter.rs` is the only file naming solver, material, collider and reference APIs. `SimState` holds `Arc<Mutex<Core>>`; the run thread locks Core, steps once, copies positions per panel, unlocks, publishes through the sink and sleeps to the time step. It never touches the Session lock.
- Only positions are published; vertex order per panel equals the mesh order, so the mesh module's topology stays valid. Flat mirrored panels negate x in the rest shape with flipped winding so rest matches the streamed orientation.
- Presets: normal 5 substeps and 10 iterations, fast 3 and 6, fine 10 and 20 with self collision.
- Pins are document data (one `Edit::Garment` each); grab is transient, never an undo step. `sim.apply` keeps the draped shape in an in-memory cache, because `Place3D` holds only a rigid transform and a bend; saving the drape needs a pose field (planned).
- The drape cache's placement signature does not yet include `bend`; mesh publishing does.

### Sewing (ffb-pattern sew, sew_cmds)

- `seam_bindings` returns `Pair{a, b}` (to `SeamPair`) or `Edge{a, b0, b1, w}` (to `SeamBind`: a bound to b0 (1 - w) + b1 w), with rest length 0 and stiffness from the seam's tension. Tacks are read by the runner from `garment.tacks`.
- Full-segment seams with ratio 1 force equal vertex counts on both segments (the larger natural count) through `MeshState::set_segment_counts`; deleting the seam releases them.
- Seam spans follow outline edits through a thread-local queue (`sew/pending.rs`: split, reproject, reverse) drained in `sew_cmds::after_change` and folded into the step with `History::amend_last`. Dart, slash, offset and inner-line edits do not re-map spans yet.
- A turned seam locks fold angle 180 and strength 0. Side `auto` is derived from the panel normal and placement; per PATENT_NOTES there is no guideline-plus-symbol relation, and the layer rank is not built.

### Bodies and placement (ffb-body, body_cmds, place_cmds)

- Body space: millimetres, y up, +z front, left is +x. `Joint.rest` is the local offset in the parent frame; positions and normals are the bind mesh; poses use linear blend skinning.
- The Basic Form is formfabric's own parametric body (ellipse sections along a 20-joint skeleton, smooth union, surface nets, about 21k triangles). The library scans `assets/bodies/*/body.glb` (`FF_BODIES_DIR` overrides).
- Bodies stream as object 1_000_000 + id, resent only on a signature change; a hidden or removed body sends empty topology. Undo uses `Edit::Bodies` (light snapshots for pose, show and set, full ones for add, remove and resize).
- Bodies persist in `.ffbrc` as `bodies/[id].json` plus `bodies/[id].bin`.
- Placement follows PATENT_NOTES: volumes come from joint transforms and a fixed radius profile, never from the mesh surface; points are stored as volume, around, along, offset and are never recomputed when a volume changes. `place.panel` anchors at the point the caller chose; there is no arrange-all.
- `place3d.bend` is a signed radius applied in `ffb-mesh/src/layout.rs`: the panel wraps a cylinder about the volume axis.
- Auto Seam proposes seams from notches with one global max-weight matching, optional per-call tags and a small 3D tie-break; it stores nothing until `apply`, and never resizes panels.

### Hardening

- Release builds unwind (`panic = "unwind"`) and `ffb-py` wraps dispatch, `stream_info` and `stream_demo` in `catch_unwind`, returning `internal` errors; `FFB_CRASH_TEST` enables a forced panic for checking this.
- Writes need absolute paths and the right extension (`.ffbrc`, `.dxf`, `.ffab`) and go through a temp file and rename. Zip reads cap entries (4096), per-entry and total sizes; DXF reads and writes cap coordinates to 100,000 mm and vertex counts.
- Names refuse control characters. Particle distance accepts 0.8 to 700 mm; a panel whose mesh would exceed 2 million triangles is refused. Panels carry `pressure`, passed to the cloth material.
- The stream caps 8 unauthenticated and 32 total connections.

## v0.4.0 to v0.6.0 · 2026-11-01

### Shared plumbing

- `hooks::after_change(session, command_id)` runs once after any command that moved the epoch, undo and redo included. It calls the pattern-tools hook (linked panels) then the mesh hook (re-mesh and stream). Derived state never needs its own undo step.
- `History::amend_last` folds the link regeneration into the step just recorded, so a source edit and its mirrored or instanced copies undo together; it respects an open drag group.
- `Session.sink` is an optional `FrameSink`; `ffb_engine` installs one backed by the ffb-stream publisher when the frame server starts.
- serde_json parses with `float_roundtrip`; without it a reopened project could differ in the last bit of a coordinate.

### Pattern tools

- Offsets: each Bezier segment is flattened to 0.02 mm, vertices moved along mitered normals (exact end tangents keep continuity), joins added only at gaps (miter with a limit of 4 times the distance, square, round, mirror), self-crossings cut by dropping wrongly oriented loops, then refitted with Schneider least-squares cubics at 0.03 mm. A collapsing inward offset is `invalid_geometry`.
- Seam allowance is stored as width, corners and per-segment overrides; the outline is derived (`pattern.get` returns `seam_outline`). Per-segment widths follow splits, deletes and outline reversal.
- Notches stay `{segment, t}`. Splitting re-maps by the de Casteljau interval rule (exact); deleting or smoothing re-projects the old world position. Mirror and uneven scale reverse the outline, so notch segment and t and seam widths are re-mapped there too. Notch angle is measured counter-clockwise from the outline tangent, 90 square, pointing into the panel.
- The drawn `grain_line` (panel-local endpoints) is separate from `panel.grain` (the solver's angle); `pattern.get` adds `grain_line_effective`, defaulting to a vertical line through the centre.
- Derived panels (mirror, instance): regenerated from the source on every change; a direct edit of a derived panel is snapped back in the same step. Mirror `axis` stores the gap-shifted mirror line; instance `axis` stores `[interval, [ordinal, 0]]`.

### Exchange

- formfabric's own DXF R12 reader and writer. AAMA (ASTM D6673) layer use: 1 cut, 2 turn points, 3 curve points (fitted back to cubics), 4 notches, 7 grain, 8 internal lines, 14 sew line (its distance from the cut line gives the seam allowance width), 15 annotation, 80 and 83 for T and U notches. AAMA export writes panel-local coordinates; plain export writes world coordinates.
- Layer 8 lines carry a `FF:role=..;kind=..;angle=..;strength=..` label so fold role and angles survive a round trip; foreign files import those lines as role reference.
- Plain DXF facets: a vertex between two edges under 40 mm turning under 15 degrees becomes a curve point (`smooth_facets`), so curves flattened elsewhere do not import as dozens of corners.
- Graded nests import one size (the sample size); grade rules are not read or written.

### Mesh

- Outline segments are flattened adaptively and resampled to `round(length / d)` points, or a forced count per segment (`MeshState::set_segment_counts`, `mesh.build segment_counts`): the seam API for Phase 7. Fold and dart inner lines are constraint chains; shape and reference lines are not meshed.
- Interior: a triangular lattice clipped 0.65 d from edges, constrained Delaunay with spade (`try_bulk_load_cdt`) plus four frame points, refinement to a 20 degree minimum angle with outline vertex counts preserved. Inside faces come from formfabric's own flood fill, because spade treats closed inner loops as holes and internal darts must stay filled.
- Cache per panel: FNV-1a of outline, fold and dart lines, particle distance, options and forced counts. Without a sink, meshing happens on demand only.
- Streaming: object id is the panel id. Topology is re-sent only when its signature changes; positions follow topology. 3D uses `place3d` (origin plus quaternion on (x, y, 0)) or the flat layout; `bend` and mirror are not applied in 3D yet.

### Fabric

- Stored in SI: stretch and shear N/m, bending micro newton metres per metre width, density g/m2, thickness mm, ratios 0 to 1. Validation lives in `validate.rs` so nested values report paths such as `physical.density`.
- Presets come from encyclopedia chapter 16 (in the planning sidecar since v0.23.2) with source keys; provisional ones are flagged. The default preset is cotton poplin shirting; `file.new` creates the default fabric.
- Every fabric and colorway change records one `Edit::Garment` snapshot. Colorways override `look.front.color` per fabric at render time.
- `.ffab` is a zip: `fabric.json` (`format formfabric-fabric`, schema 1) plus `maps/` images.

## v0.2.0 to v0.3.0 · 2026-10-31

### Workspace

- `members = ["crates/*"]`: a new crate joins without editing `Cargo.toml`. `rust-version` 1.88; the sandbox builds on 1.97, CI pins 1.99.1 through `rust-toolchain.toml`.
- Release profile: one codegen unit, thin LTO, `panic = "abort"`.

### ffb-core

- `bvh.rs` is formsculpt's `fsc-core` BVH with hidden-face handling removed. `mesh.rs` keeps positions, normals, UVs and indices only. `units.rs` (mm, cm, in) and `ids.rs` are new. Geometry is always millimetres; units are a display choice.

### ffb-commands

- One registry in the shape of formsculpt's `fsc-commands`, assembled per module: each `*_cmds.rs` returns its commands and `lib.rs` concatenates them in a `LazyLock`. Dispatch accepts the dotted id or the MCP name (id with dots replaced by underscores).
- `args.rs` validates every call against the command's own `inputSchema` (required, type, enum, `additionalProperties: false`) after coercing quoted scalars, so every command gets `bad_args` for free. Error codes: `unknown_command`, `bad_args`, `not_found`, `io`, `open_failed`, `save_failed`, `nothing_to_undo`, `nothing_to_redo`, `history_conflict`, `invalid_geometry`.
- History: typed `Edit` (Units, Garment, Panel, Many). `begin_group` and `end_group` make a drag one step; while a group is open, consecutive `Panel` edits on the same panel merge (first before, last after), so a 200-move drag is one edit. Undo and redo close an open group. Camera-per-step from formsculpt is not carried; the view is not in the document.
- `Session` holds the garment, history, path, unknown zip entries and an `epoch` that bumps on every change for the service's `engine.changed` event.
- JSON keys in the catalogue print alphabetically (serde_json without `preserve_order`).

### ffb-pattern and the pattern commands

- Segment i runs from point i to point i+1, closed outlines wrap. A segment is cubic when either end has a handle, else a line. Handles are offsets from their point.
- Point kinds: `corner` keeps handles as given; `curve` recomputes handles from the neighbours (chord-scaled tangent) after moves, deletes and kind changes; `smooth` keeps user handles collinear. `add_point` and `split_line` never refresh handles, so the shape is unchanged exactly (de Casteljau).
- `curvature(amount)` builds a symmetric cubic whose midpoint sits `amount` mm off the chord (handle offset `amount / 0.75`); positive is to the right of the segment direction, outward on a counter-clockwise outline.
- `smooth` is an exact circular fillet (handle `4/3 tan(sweep/4) R`).
- Placement: world = position + rotate(rotation, mirrored local point). Outlines are stored local and counter-clockwise; `draw_panel` reverses clockwise input and puts the position at the lower left of the bounds. Every point command takes `space: world | local`, world by default.
- `transform` applies mirror, scale, rotate, translate about a pivot (default the centre of the selection's world bounds). Uniform scale, rotation and translation change placement; mirror and uneven scale are baked into the outline.
- Panels and inner shapes share one id space. History addresses panels by index, commands by id. Multi-panel commands build one `Edit::Many` themselves so they work inside an open drag group. A command that changes nothing records no step and returns `changed: false`.
- `select` is a pure hit test; selection is a UI concern. Area uses a 0.02 mm flatten tolerance.
- Keys: A transform, Z edit, Delete, Mod+D duplicate, F2 rename. F belongs to the view.
- Later phases: offset outline, mirror and linked edits, unfold, dart, slash and spread, notch, grain line editing.

### ffb-io

- `.ffbrc` is a zip: `manifest.json` (`format`, `schema` 1, `app_version`) and `garment.json`. Entries it does not know are read into `Session.unknown` and written back on save. A schema above 1 is refused.

### ffb-py

- Module `ffb_engine` (abi3, Python 3.12 and later): `version()`, `catalogue()`, `Engine().dispatch(name, args_json)`, `stream_info()` (starts the frame server lazily, returns port and token), `stream_demo(n)` (a 32 by 32 test grid waving at about 30 fps; Phase 7 replaces it with the solver).
- Built by `./formfabric engine build` with maturin into `backend/venv`.

### ffb-wasm

- Plain C ABI, no wasm-bindgen, no threads, no imports from the page: `ffb_alloc`, `ffb_free`, `ffb_dispatch` and `ffb_load` return a pointer to a little-endian u32 length followed by JSON; free it with `ffb_free(ptr, 4 + length)`. `ffb_load` accepts a bare `pattern.get` result or the reply envelope.

### ffb-stream

- Frame v1, little endian, 44-byte header: `FFBS`, version u16, kind u16 (1 topology, 2 positions), frame u32, object u32, vertex count u32, origin 3 f32, scale 3 f32. Positions are 3 u16 per vertex, quantised per frame to the bounding box (worst error extent / 131070 per axis). Topology is a u32 triangle count, the indices, then one u16 panel id per triangle. Decoders reject anything malformed.
- Server: 127.0.0.1 on an OS port, a 48-hex-character token from `getrandom` checked in constant time (query `?token=` or the first text message within 5 s), non-loopback peers dropped. Each client has a slot with pending topology in order and only the newest positions per object, so a slow client never queues stale frames. Late joiners get the retained topology and newest positions first.
- One targeted clippy allow (`result_large_err`) on the handshake callback, where the error type is tungstenite's.

### v0.10.0 to v0.12.0

- Body import: files capped at 1 GB, non-regular files refused, vertices 5 million, triangles 10 million, joints 1024. glTF external buffers must be plain relative paths that canonicalize inside the model folder; data URIs capped at 256 MB, buffers at 512 MB. `Body.source` is a file name only.
- ffb-gpu: `GpuSolver` runs the VBD substep in WGSL over a 7-colour graph colouring with sphere, plane and mesh colliders. Kept out of ffb-wasm; the runner reaches it through a `gpu` cargo feature. float32 and lagged hinges make it drift from the CPU path after first contact (24 mm mean at 1 s on the sphere drape); no self collision yet.
- ffb-sim `external.rs`: `Solver::set_external_forces` feeds per-vertex forces (wind) into `ext` in `begin_substep`. Both the VBD and implicit paths read it.
- Panel pose: `Place3D.pose` holds the simulated vertex positions written by `sim.apply` (one undo step). Assembly starts from `pose` when its vertex count still matches the mesh, else from the placement; `bend` is part of the drape cache signature.
- Runner: frozen panels become pins, disabled panels and their seams are dropped, stiffen scales stretch and bending, hold shape adds a weak spring to the current shape, shrink feeds the material. Ripped seams are not bound. Bodies hidden with `body.show` do not collide.
- Runner limits: `sim.step` and `sim.compare` refuse above 60k vertices and stop at a wall-time budget, reporting frames done; the core lock is released between frames; state reads never wait on a step. `time_step` is clamped to 1/240 to 1/15 s. Pins are deduplicated per vertex and capped at 10,000; pin edits record `Edit::Pins` (pins only), and a box or lasso gesture is one undo step.
- Refit (PATENT_NOTES): blend for the same topology, a measurement sweep for different topology, or redrape. The body morphs while solving; no correspondence map and no reference garment.
- Trims: `ffb_pattern::trim` holds styles, hardware, zippers, stitches, finishes and prints. Sew edits re-map stitch, zipper and finish spans in the same undo step (`sew_cmds/sync.rs` clones the drained ops to `trim_cmds::follow`). A zipper's `Binding.seam` is the zipper id. Elastic shortens the strip through `shrink_weft`, not a seam ratio. Piping and elastic strips use a split edge so the host mesh is not refined. `trim.import` stores the OBJ mesh in the style params. Crease is a fold line and shirring is an alias of elastic. `stitch.set` and `finish.set` edit after creation; a strip finish regenerates its panel and seam, so those ids change.
- Implicit solver: `Method::Vbd | Implicit`, default Implicit. Gauss-Newton blocks with exact gradients in a block-CSR matrix, block-Jacobi PCG with pin and contact filtering. A diagonal-modified incomplete Cholesky preconditioner was tried and rejected (fewer iterations, slower overall, diverged at first contact).
- Presets fast, normal, quality, final (the engine still accepts `fine`). Implicit substeps 2, 3, 4, 6; block descent 3x6, 5x10, 8x15, 12x25; self contact on for quality (1.0 mm) and final (0.8 mm). `Params::default()` is implicit normal.
- Self contact: `contact.rs` (vertex-triangle and edge-edge over `selfcol::SpatialHash`), `self_intersections()`, `untangle()`. Layer rank comes from `Panel.layer` through `Cloth.vertex_layer`; pairs of different rank get the contact thickness times min(rank difference, 3) on the higher layer's side, in contact only, with no seam link or pair data (PATENT_NOTES 2.1). It runs only with self contact on.
- Registry keys: Shift+B, H, F, Z, S, E, I, A trim tools; Shift+C pinch; X box pins; L lasso pins; D fold place; K body tape.

### v0.13.0 to v0.15.0

- Data model: `Garment.anim`, `output`, `viz` and `style_lines` (`ffb_pattern::{anim, output, viz}`). Hook order: pattern tools, sew, body, place, trim, edit3d, mesh, sim, anim, output, remesh, viz. Large data never enters `Garment` or undo snapshots.
- Collision: body contact used to search only within the skin offset, so vertices that went deeper were never resolved (12 to 30 mm inside). `collide.rs` now reaches `DEEP_REACH` (40 mm), and `end_substep` clamps each vertex's approach toward a collider (half the skin offset within max(8 skin offsets, 20 mm)) for both solvers. The closing phase ends on one continuous ramp.
- Placement: the `Wrapper` in `ffb-body/src/place.rs` gains `PanelSpan` and `fit_span`, a shoulder-ridge pass (arc-length blend of the top 200 mm band), per-row ease of the radial offset, and sleeve starts along the arm axis. `mesh.get` returns the analytic bend, not the pose the solver starts from.
- Implicit solver: `coarse.rs` adds a two-level preconditioner, used when under 1/12 of vertices are constrained; the first Newton step solves with a 5 times looser tolerance.
- ffb-gpu: `AnyStepper` over the CPU and GPU solvers; GPU spatial hash and vertex-triangle self contact. Sphere drape parity needs the CPU's frozen-gradient scheme ported.
- Animation: `Session.anim`. Caches are `cache/<id>.bin` entries (magic FFAC, JSON header with per-frame stats, f32 or 16-bit quantized positions, body joint quaternions) and converted motions `motion/<id>.bin` (FFMC); orphans move to a six-entry trash so undo keeps their data. `anim.record` pins `time_step` to 1/(fps times steps), skips the closing phase, replaces mesh colliders every sub-frame and marks the cloth stale afterwards. `job.state` stores a finished recording as a cache layer (one undo step). Retarget is a world-space delta transfer with per-bone alignment from rest directions; root motion defaults to in place.
- Export: `ffb-io/src/export` writes OBJ and MTL, glTF and GLB (metres, Y up always), FBX 7.4 ASCII and binary, usda, MDD and PC2; Alembic is deferred. UV islands use shelf packing with UDIM tiles; thickness is an extrusion at export; bake writes normal, AO and displacement maps; the `quads` option writes the quad remesh to OBJ, FBX and USD. New dependency `png` 0.17.
- Remesh: `ffb-remesh` prescribes boundary samples so both sides of a seam match, then fills from 4-RoSy orientation and position fields, pairs a border band into quads and cleans up; `decimate` (quadric) and `lift` are public; `Session.remesh` and `quad_meshes()` feed exporters. The QuadriFlow min-cost-flow step is not implemented.
- Visualization: ffb-stream frame kind 3 carries per-vertex scalars (u16 over the header min and max, 65535 for no data, map id and component in the scale fields); a follower thread re-streams maps while the sim runs. Measures live under `Garment.viz.compare["measures"]`; Style Line and Fit Shell settings under `Garment.selection["edit3d2"]`, both until they get real fields. Schematic export has its own SVG and PDF writers.

### v0.16.0 to v1.0.0

- Solver threads: ffb-sim's `rayon` feature is on by default for non-wasm targets (a target-gated optional dependency, absent from wasm32). Block descent's state evaluation, colour sweeps and end-of-substep collision, and the implicit assembly, preconditioner build and SpMV run in parallel; `RAYON_NUM_THREADS` limits them. Vertices farther than offset plus edge plus 2 min(edge, 10) mm from every collider skip collider queries. `Solver::vbd_profile()` gives phase timers.
- Self contact (`contact.rs`):
  - The push is limited to 1,200 mm/s per substep and never enters the velocity.
  - Three rings around each vertex are excluded.
  - `guard_self_contact`, called from `end_substep`, rolls back moves that create a new intersection.
- Components (PATENT_NOTES 2.6, never "block"): `ffb-pattern/src/component.rs` has Component, Port, PortRef and Join; `Garment.components` and `Garment.joins`. Joins become real seams, and checks compare port names and lengths only. A port whose segment is split is marked invalid, not remapped.
- New command modules:
  - `snapshot_cmds`: snapshots are `snapshot/<id>.json` entries with optional PNG thumbnails.
  - `library_cmds`: a user library of new `.ffstyle`, `.ffpose`, `.ffmotion` and `.ffcomp` JSON formats with an index, read only inside configured roots.
  - `component_cmds`, plus `b64.rs`.
  - `link_cmds`: Live Link writes a usda by atomic replace when the sim frame advances by `every_frames` or the document changes.

### v0.34.2

- `ffb-body/src/import/fbx.rs`: the skeleton is the union of every skin deformer's bones on every mesh, each walked up to the root through bone parents; a bone's bind comes from the first cluster that names it, an ancestor without a cluster takes its `node_to_world`. Each mesh remaps its own cluster indices onto that skeleton. Before, the first skinned mesh's clusters were the whole skeleton and every other mesh got zero weights (Mixamo Sophie kept 32 of 65 joints). Bones that carry no weight and have no weighted child, such as Mixamo's `HeadTop_End` and finger tips, are not added (Y Bot: 52).
- `ffb-anim/src/fbx.rs`: `parse` takes a take name or index (`motion_import` `animation`); with none it reads the first take whose time range is not empty, instead of `scene.anim`, the default take. `takes(path)` lists every take with its length. Checked on 9 Mixamo animation packs: 162 takes, each read on its own.

### v0.35.0

- `ffb-neural`: NeDO's learned optimizer with no PyTorch. `weights.rs` reads a PyTorch checkpoint zip (stored entries, `archive/data.pkl` plus one little-endian f32 file per tensor) and checks the 24 names and shapes; `pickle.rs` runs only the opcodes `torch.save` protocol 2 writes for a state dict (21 seen in the real file, plus the list and boolean ones) and refuses any other opcode, so no code in a checkpoint is ever run. `GLOBAL` names are kept as text and only `collections OrderedDict` and `torch._utils _rebuild_tensor_v2` mean anything.
- Network: width 96, depth 1, LayerNorm eps 1e-5, SiLU, exact erf GELU (the fused kernel's `_gelu`), tanh direction head, scale head on the mean of the output-normalised hidden state over every vertex, `2 tanh(x/2) - 1`, log scale floor -20. The neighbour mean runs over mesh edges in both directions plus a self loop per vertex. `erf` is the Numerical Recipes rational form (fractional error under 1.2e-7).
- Features: gradient, last gradient and last update, pinned rows zeroed; the first two over the free RMS (peak times the RMS of gradient over peak, counted over free vertices times 3), the third over the per-axis step scale; each soft-clipped at 10.
- Parity, measured outside the tree against `LearnedOptimizer` from upstream at `50b39c7` on PyTorch 2.15 CPU, 2,070 vertices, 45 pinned, gradients at three scales (1, 1e-3, 1e4): largest update error 2.5e-6 of the peak update, log scale within 4.8e-7. One step is about 47 ms on 2,070 vertices on a shared two-core machine with rayon.
- wasm32 builds with `--no-default-features` (no rayon).

### v0.36.0

- `Method::Neural` (`ffb-sim/src/neural.rs`). Each substep: `begin_substep` with the adaptive start, then per iteration the gradient from `implicit::gradient` (the implicit assembly with `hess` false and no constraint rows: inertia, triangles, hinges, links, grab), plus a body penalty of 50 times mass over h squared times the depth inside the skin offset; pinned rows zeroed; the network's step; pins put back; each moved vertex projected out of the colliders with `resolve`; the history takes the step actually applied. Then `end_substep`, the same as the other methods.
- Units: positions are millimetres, so the history's first step scale is upstream's 1e-4 m as 0.1 mm, and the log scale is capped at ln(0.5 x 0.85 x 20 mm), upstream's cap for its 20 mm query radius.
- The model is loaded from `FFB_MODELS_DIR/nedo-2026-12-08.pt` and cached by path and modification time. Without it the step runs `step_implicit` and keeps the reason for the state's `neural.error`.
- `ffb-neural` linear layers run on transposed weights so the inner loop is a contiguous multiply-add the compiler vectorises: 47 to 15 ms per step on 2,070 vertices, parity unchanged.
- Measured (probe outside the tree, hanging square, 30 frames, against `reference_step`): 441 vertices, 10 x 30: stretch +0.0035 (reference +0.0035), mean distance 1.99 mm; 10 x 10: +0.0023, 9.9 mm; 10 x 5: +0.0082, 7.3 mm. Residual falls with iterations (388,452 at 5, 363 at 30).

### v0.37.0

- `ffb-sim/src/dat.rs`: Divide and Truncate in f64. `detect` takes vertex-triangle and edge-edge pairs within the 20 mm query from `selfcol::SpatialHash`, built with cell and margin of the query plus half the longest edge (with the query alone, edge-edge pairs near an edge's end were missed); it skips pairs inside one ring (a vertex's own triangles and its neighbours', edges sharing or neighbouring a vertex) and any pair with a seam-near or pinned vertex (`seam_flags`), or seams could not close. Upstream filters two rings; on a sheet folding over a sphere that let two-ring triangles cross (40 pairs), one ring gives none. `project` is upstream's: per pair a certified separating axis (closest-feature axis, then face and edge-cross fallbacks), a division plane placed by how fast each side approaches, each vertex's step cut where it would reach the plane times gamma 0.85, then the 8.5 mm sphere around the detection positions; leaving it asks for a new detection.
- `neural.rs`: detection at each substep start from `xn`, the adaptive start truncated before the first iteration (up to 8 rounds, keeping the truncated result), each network step projected out of the body first and truncated last, so DAT has the final word; a thickness penalty from DAT's vertex-triangle pairs (50 m/h squared times the depth inside the collision thickness, split to the triangle by barycentric weights).
- `solver.rs` `end_substep`: for Neural the approach cap and the swept body test are off (the iterations already keep the cloth out of the body, and those two moved vertices after the truncation: measured, the one place a crossing was born) and so are the older self contact passes.
- Measured with a probe outside the tree: two sheets on a floor, 60 frames, no crossing for any method; a sheet on a 150 mm sphere, 40 frames, worst crossed pairs Block Descent Quality 169, Implicit Quality 146, Neural Fast 0 (stretch +0.005). The sample dress with Neural Fast in the window: seam gap 0.39 mm at frame 71, about 1.4 s per frame on two cores.

### v0.38.0

- `ffb-neural/src/accel.rs`: `Accelerator` (run: features in, the mesh-mean of the output-normalised hidden state and the directions out) and `AcceleratorFactory`, with one global slot. `Optimizer::new` asks the installed factory for an accelerator for its mesh; `step` uses it and falls back to the CPU network on any error. `Network::controller_pooled` takes the pooled vector, so the GPU never reads back the n by 96 hidden state. `ffb-sim` keeps no wgpu dependency.
- `ffb-gpu/src/neural.rs`, `neural.wgsl`: three compute passes (encode with norm1, the graph block with the 384-wide GELU MLP, output norm and direction head, then a 96-thread pool) over one scratch buffer of 3 x n x 96 floats, so the stage stays within the default limit of 8 storage buffers. Weights are uploaded once, transposed as on the CPU, with each tensor's offset written into the shader as a `const`. The erf is the CPU's rational form. One thread per vertex.
- `AnyStepper::new` installs the factory only for Neural with Device GPU and an adapter, and clears it otherwise; the note reads `gpu: the network on <adapter>; gradient and contact on the cpu`, and `runtime.rs` reports such a stepper as on the GPU.
- Parity on llvmpipe (Mesa's software Vulkan, installed in the build sandbox only) against upstream's PyTorch CPU: 3.3e-6 of the peak update, log scale within 4.8e-7. In the window: the sample dress, Neural Fast, Device GPU: the note names the adapter and the drape runs (seam gap 0.06 mm at frame 6); about 12 s per frame on the software device.

### v0.39.0

- `ffb-body/src/ik.rs`: reach handles for posing. `two_bone` is formrig's `frg-control/src/ik.rs` (at `685083e`) on formfabric's `[f32; 3]` and `[f32; 4]` math, without stretch or soft reach: the reach is clamped to just under the chain length, the bend plane comes from the pole, else the current bend when it is over 2 percent of the chain, else a default (elbows down and back, knees forward), and the end joint keeps its world rotation. Ported rather than depended on so the engine, the wasm build and CI never fetch formrig.
- World rotations are written back as pose deltas through `set_world_rot` (delta = conj(rest) x conj(parent world) x world), the inverse of `skin::frames`, with frames recomputed after each joint.
- `leg_chains` and `head_joint` find feet (foot or ankle, not toe, end or ball) and the shallowest head joint; arms come from `measure::arm_chains`. `look_at` uses the head's bind forward (+Z in bind space), clamps to 75 degrees and gives the neck 40 percent.
- `mirror` pairs joints by side-swapped names, orders them by the skeleton order and sets each target to the x-reflected world delta of its source (q x, -y, -z, w) times its own bind rotation, so it works on rigs whose two sides have different local axes.
- Measured with a probe outside the tree on the Basic Form and three Mixamo figures (Sophie, Y Bot, David): reachable targets land with residual 0 for hands, feet and head; bone lengths drift at most 0.0002 mm; mirror lands the copied hand within 0.5 mm of the reflected point (the rigs' own bind asymmetry is 0.05 to 0.14 mm).
- `body_cmds/ops.rs`: `body.pose` takes `reach` and `mirror` after name and joints; `view.rs`: `body.joints` returns `handles`.

### v0.39.1

- The Basic Form is removed (`ffb-body/src/form.rs`): its 20-joint skeleton and coarse weights crumpled at the shoulder in any reach. `body.load_default` without a name loads the first library body (MPFB2 Female); `body.list` lists only `assets/bodies`.
- v0.39.0's reach was plain two-bone geometry: it kept the hand's world rotation (twisting the wrist and forearm), let elbows and knees bend in any plane the pole chose, and had no shoulder, hip or neck limits. `ik.rs` now models the joints:
  - Elbow and knee are hinges. The hinge axis is fixed in the upper bone from the bind pose (upper bone crossed with the flexion direction: forward for the forearm, backward for the shank). The upper bone is twisted about itself so the hinge is normal to the plane of upper bone and target; the lower bone is turned only about that hinge, from the bind (zero) to the limit, so there is no hyperextension, no sideways bend and no forearm twist. The forearm keeps the figure's own carrying angle (0 to 7.5 degrees on the test figures), so the elbow angle is solved for the shoulder-to-hand distance (four Newton steps) and the shoulder then swings the whole limb onto the target when that stays inside the cone.
  - The hand keeps its local rotation and rides with the forearm. The foot keeps its world rotation only within 13 degrees of the shin.
  - The upper arm direction, in the frame of the joint above the shoulder girdle, is held within 170 degrees of elevation from hanging, 50 degrees behind the frontal plane and 30 across the midline (the components are pinned together and only the free ones rescaled). The thigh, in the hips' frame, within 125 flexion, 17 extension, 35 abduction and 20 adduction.
  - The shoulder girdle (clavicle or Mixamo Shoulder) turns up about the torso's forward axis by one third of the arm's elevation above 30 degrees, relative to the bind, and the arm is solved twice so the shoulder's move is included.
  - The elbow or knee swivels about the shoulder-to-hand line: the natural direction first (elbow down and slightly out, knee forward), then 25 to 180 degrees either side, keeping the first that lands within 0.5 mm, else the closest.
  - The head is set from yaw and pitch in the frame of the joint above the neck: 70 degrees each way, 50 down, 60 up; the neck takes 40 percent.
- Limits and their sources (degrees):

| Limit | Value | Sources |
| --- | --- | --- |
| Elbow flexion | 145 | CDC Normal Joint Range of Motion Study, adults 20-44: 144.6 men, 150.0 women; elbow normative review (PMC6555111): 130 to 154 |
| Elbow extension | 0 | CDC: 0.8 men, 4.7 women; PMC6555111: -6 to 11 |
| Knee flexion | 138 | CDC: 137.7 men, 141.9 women; Sports Health 2020 table of AAOS norms lists knee separately (not used) |
| Shoulder elevation | 170 | CDC shoulder flexion: 168.8 men, 172.0 women |
| Shoulder extension | 50 | defined ROM table (PMC9218764): -50 to 180; one source |
| Arm across the midline | 30 | engineering bound, not a clinical norm |
| Scapulohumeral rhythm | 2:1 after 30 | Inman 1944 as reported by McClure 2001 (J Shoulder Elbow Surg) and Braman 2009 (2.3 raising) |
| Hip flexion, extension | 125, 17 | CDC: 130.4 and 17.4 men; Sports Health 2020 (AAOS): 128.4, 17.0 |
| Hip abduction, adduction | 35, 20 | Sports Health 2020: 33.0, 13.8; Roaas and Andersson 1982 (Acta Orthop Scand): 38.5, 30.5 |
| Ankle hold | 13 | CDC ankle dorsiflexion: 12.7 men, 13.8 women |
| Neck rotation, flexion, extension | 70, 50, 60 | Chiropractic and Manual Therapies 2018 (s12998-018-0223-x): 146 total rotation, 127 total flexion and extension; one quantitative source |
| Upper arm axial rotation | 70 each way | defined ROM table (PMC9218764): external rotation -90 to 90; held at 70, the AAOS internal value; one source |
| Hip axial rotation | 40 each way | Sports Health 2020 (AAOS): internal 42.1, external 43.9 |
| Wrist flexion and extension | 60 | defined ROM table (PMC9218764): -60 to 60; one source |

- Measured with a probe outside the tree on both MPFB2 bodies and seven Mixamo figures (Sophie, David, Jennifer, Y Bot, X Bot, Amy, Eve), 600 reaches each plus 150 head turns: no backward bend, no off-hinge bend beyond the figure's carrying angle, bone lengths within 0.0005 mm, every limit held (within 0.8 degrees, the shoulder swing's tolerance), every reachable target landed within 1 mm (Amy 296 of 299), no NaN.

### v0.39.2

- The owner looked at 0.39.1 in the window and found three failures the numeric probe could not see: the knee raise bent mid-shin on the MPFB2 bodies, the shoulder broke at the extension limit, and a hand pushed toward the chin went through the face and neck. All three were confirmed on close-up front and side renders before any fix.
- Leg chain: the MPFB2 rig splits each limb into twist segments (`upperleg01`/`02`, `lowerleg01`/`02`). `leg_chains` took `lowerleg01 -> lowerleg02 -> foot`, so the "knee" was mid-shin. `run_top` now climbs through parents whose name has the same stem (side tokens, rig prefix and trailing digits removed), giving `upperleg01 -> lowerleg01 -> foot`. Mixamo chains are unchanged.
- Skinning: `skin::posed_positions` is dual-quaternion skinning (rotation and translation blended as unit dual quaternions, signs aligned to the first influence) instead of linear blend skinning, which collapses volume where a joint twists or bends far (the candy-wrapper at the shoulder). Every consumer (the view, collision, animation, recording) goes through it. `posed_subset` skins a vertex list only.
- Axial twist: the upper arm and thigh twist about their own axis, measured as the swing-twist split of the bind-relative rotation in the torso frame, is held to 70 and 40 degrees.
- Contact (`contact.rs`): the moving part is every vertex whose dominant joint is under the lower bone (forearm and hand, shin and foot); obstacles are every vertex with no weight over 0.05 on the limb's own subtree from the shoulder girdle or hip (head, neck, torso, the other limbs). A `Scene` grids the obstacle triangles once per reach (45 mm cells); a check skins only the moving vertices and takes, per vertex, the nearest obstacle triangle within 45 mm and its face normal: behind the face is penetration. Penetration counts only beyond what the start pose already had plus 0.5 mm.
- Reach with contact: if the whole reach is clear it is used. Otherwise the hand moves from where it was toward the target and stops at the first contact (six bisection steps), then slides once along the surface by the remaining motion's tangent part, stopping again at contact. A drag is many small reaches, so the hand follows the cursor and slides along the body; one large jump cannot wander over the body.
- Elbow choice under contact: the natural swivel, then eleven elbow directions in the torso frame ordered from down and slightly out, through forward and out, to level; legs try the knee forward then slightly out or in. Each is scored by the miss plus 50 per mm of penetration plus 2 per rank; the first that lands without penetration wins. For the first seven, if only contact stops it, the wrist bends 25, 45 then 60 degrees either way about the hand's flexion axis (the axis across the palm, from a principal component fit of the hand's vertices) before moving on.
- Abandoned on the way, recorded so they are not retried: projecting a target inside the body onto the nearest surface (inside the head the nearest surface is the inside of the mouth); a ray from the body's centre (it touches the top of the head); pushing the goal along the averaged penetration normal (the hand drifts 15 to 20 cm away); a 20-angle wrist grid on every elbow candidate (12 s per reach); repeated slides (the hand walked over the head).
- Measured with probes outside the tree. Contact (exact nearest-triangle signed distance, brute force, independent of the grid): no penetration in any of eight poses on MPFB2 Female and Male, Sophie and Amy; a reach takes 3 to 50 ms when clear and up to about 1.3 s when it has to search around the body. Anatomy, 600 reaches and 150 head turns per figure on all nine figures: every limit held, no backward or off-hinge bend, bone lengths within 0.0006 mm, 290 to 302 of about 300 reachable targets landed (the rest are blocked by the body). Window: front and side renders of the gallery on four figures; the throttled drag as before (hand within 1 px, two undos back within 0.6 px).
- Known: a target pushed into the face or chest stops on the skin (residual 150 to 440 mm from the inside point); the shoulder at the extension limit still shows a dent on the MPFB2 bodies, which is their shoulder weights, not the pose.

### v0.40.0

- `motion.takes` (anim_cmds/ops.rs): FBX takes from `ffb_anim::fbx::takes` (empty takes dropped), glTF names from `gltf::animation_names`, BVH as one. Without a path it reads the body's `origin`, a new `Body` field (serde default, so older projects load) that `body.import` sets to the full path; `source` stays the file name.
- `anim.preview`: builds the rigs with `rig::build_rigs` (the recorder's own path, so a preview and a recording pose the body the same way), caches them in `AnimState::preview` keyed by the session epoch and body count, evaluates each at the frame and sends the skinned positions to the sink through `body_cmds::preview`, which marks the body's stream entry stale so the next change re-sends its saved pose. It is a READ command: nothing is recorded.
- `sample_cmds/info.rs`: joint lookup ignores a `rig:` prefix (Mixamo's `mixamorig:Neck`), and `is_arm` matches any name with `arm` (Mixamo `LeftArm`, `LeftForeArm`), so the sample garments draft on Mixamo figures.
- Measured: Sophie (Mixamo) in the sample dress, Basic Locomotion "walking" with 30 settle frames and a 20 frame lead-in, recorded 83 frames in 37 s on two cores; worst body penetration 2.9 mm, up to 25 self-intersecting pairs at the hem mid-stride, seam gap 2.1 mm at the end. The figure's own sweater shows through the dress where they sit within about 1 mm (render and collision offset, for 0.41.0).

### v0.41.0

- Measured on the same walk (Sophie, sample dress, 83 frames, two cores): default (auto, Block Descent normal) 28 s, worst body penetration 2.9 mm, at most 25 self-intersecting pairs, seam gap 2.1 mm; Block Descent quality 76 s, 2.9 mm, 63 pairs, 3.0 mm; Neural fast 1164 s, 2.9 mm, 6752 pairs and a 17.9 mm seam gap. Neural with Divide and Truncate holds on a still body (0.37.0) but fails on a moving one: do not record animation with it until that is fixed. The default stays.
- Body penetration is the same for every method, which points at the figure's own modelled sweater folds sitting within the 3 mm skin offset, not the solver.

### v0.41.1

- The owner's frame strip of 0.41.0 showed the figure's sweater and legs through the walking dress. A probe outside the tree measured it from the streamed frames (the same positions the window draws): for every body vertex inside the garment's box, a ray along its normal and against it; a vertex with cloth behind it and none in front pokes through. 0.41.0: about 250 to 350 of every third body vertex poke through on every frame, up to 30 mm, while no cloth vertex is more than 2.9 mm inside the body. Collision tested cloth vertices only, and the cloth's 23 mm triangles spanned the folds and hem ridges of the modelled sweater.
- `ffb-sim/src/facepush.rs`: after the per-vertex collision of each substep, every collider vertex inside the cloth's box casts along its own normal against the cloth triangles (a 25 mm grid over the cloth, rebuilt per pass). If the cloth surface sits less than the skin offset in front of it, or up to 30 mm behind it and inside the body (signed distance below zero, so a hand beside a skirt does not drag the skirt through itself), the triangle's free vertices move along the body normal by barycentric share, at most 8 mm a pass, two passes. Linked seam partners move with the larger push so a seam does not open, every moved vertex is resolved against the colliders again (a vertex pushed into the torso by an arm comes back out), and the pushed vertices are marked in contact so the push adds no outward velocity. `Prepared::surface_points` exposes a mesh collider's vertices and vertex normals for this.
- Measurement (`ffb-body/src/measure.rs`): `Slicer` welds vertices by position before chaining slice segments (imported meshes split vertices at UV seams), and `torso_loop` joins the other loops of a slice into the largest one when their centre falls inside it or they touch it within 8 mm, then takes the hull. On Sophie the waist slice was three open arcs and the largest gave 761 mm against a real 884 mm, and the minimum search placed the waist on the sweater hem. Crotch: with leg joints, the search runs from 12 percent of the height below the hip joints up to just under them and takes the height where two large leg loops become one (fallback 4.5 percent below the hips); Y Bot and X Bot had their crotch above the hips, Eve above them too.
- Retarget (`ffb-anim/src/retarget.rs`): a joint with several mapped children (the hand with its five fingers) gets its alignment from the mean of its children, when they all lie within 60 degrees of that mean (so the hips and upper chest, whose children fan out, keep none). Mixamo animation packs carry no bind pose; their default pose is a hand pose, and the wrist went 30 to 50 degrees off the clip (claw hands). Probe: wrist, elbow, knee and finger angles now equal the clip's within 2 degrees through the walk.
- Measured on the walk (Female Locomotion "walking", Sophie, sample dress, two cores): poke-through down from 230 to 350 to 70 to 175 sampled vertices, the remainder mostly where her sweater hem is wider than the dress can stretch; worst cloth penetration 1.6 mm; 46 s instead of 29 s. The seam gap reads 4 to 23 mm while the dress strains over the hem ridge, against 1 to 3 mm without the push.

### v0.41.2

- The owner looked at the 0.41.1 frames and called the rigs broken: shoulders ballooned into pads, the figure walked crouched with clawed hands, and the body went through the clothes. Checked against two independent FBX readers (ufbx's own `evaluate_scene` and three.js's FBXLoader in Node): our decode matches both to the millimetre and the stance foot stays planted with the toes on zero, so the data is read right. Across the owner's packs, Locomotion, Female Locomotion, Gestures, Action Adventure and Free Test never straighten a knee below 37 to 51 degrees in any take (an idle stands at 66), and the neck leans 50 degrees forward; Breakdance and Capoeira straighten to 0 to 18. Those five packs were baked onto a crouched, hunched character, and the retarget copied that build onto the body bone by bone.
- Isolation probe (`isolate`, outside the tree): the upper arm alone hangs cleanly; the clavicle alone (34 and 20 degrees, lopsided) lifts the girdle; both together push the deltoid up into the pad. Lowering bind arms 75 to 85 degrees with twist of plus or minus 90 skins cleanly under both skinning methods, so the weights were not the cause.
- `ffb-anim/src/retarget.rs`: joints are of three kinds. Spine, neck and head inherit their parent's correction plus their own; the clavicle follows the humerus instead of the source (0.065 degrees of elevation per degree of arm elevation from the bind, after Ludewig et al. 2009, J Bone Joint Surg Am 91(2):378: clavicle about 6 degrees at rest to 17 at full elevation); everything else keeps the source's world direction, as before. `calibrate` samples every take of the file (16 per take): when the least knee bend anywhere is over 25 degrees and under 90 (a crouched source), that bend becomes the body's straight knee and each spine, neck and head segment loses its mean lean over 10 degrees. A source whose knees straighten somewhere is untouched (Breakdance: no change), and so is a file with fewer than three takes. The leg solve keeps the clip's hip-to-ankle direction and takes the offset out of the knee only, so the leg straightens under the body instead of tipping it back. Every frame the body is grounded: the lowest foot or toe above its bind height matches the source's lowest foot above that clip's floor. Results are stored in the motion's `retarget.posture`, so playback and recording rebuild the same pose without the file.
- Head alignment: a source head with several unmapped children (eyes, jaw) took its parent's alignment; it now aligns on HeadTop_End when both skeletons have it.
- Measured on X Bot with Female Locomotion: removed knee 42.8, head 42.5, neck 18.3, spine 13.5 degrees; idle now stands straight-legged and upright; walk stance knee about 15, swing about 60.
- `ffb-sim/src/moving.rs`: the recorder used to set the body's pose once per frame, so a hand swinging 30 to 60 mm a frame jumped across 23 mm cloth triangles. `Solver::move_colliders` keeps the previous pose; the next step splits each substep so no body vertex travels more than 6 mm in one (up to 8 times as many substeps) and interpolates the body between the two poses. Slow frames cost nothing more; the walk recorded in 50 to 56 s against 52. The GPU stepper takes the end pose as before.
- Measured on X Bot in the sample dress (front, side and back close-ups of the hands, frames 48 to 72): the hands stay outside the skirt and press on it; seam gap through the walk 1 to 2 mm (was 6 to 8). The probe's ray count of body points with cloth behind them also counts the back of a hand resting on the skirt, so it reads high wherever a hand touches.
- `ffb-body/src/measure.rs`: the waist is at least 0.55 of the hip girth. X Bot's narrowest slice is the gap between its chest and pelvis shells (228 mm); human figures measured here range from 0.61 (Jennifer) up, so they are unchanged.
