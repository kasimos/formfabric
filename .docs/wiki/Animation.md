# Animation

An animation is a timeline of body motion and key tracks, recorded into a cache layer of cloth positions that you scrub, play and export.

## Where it lives

| Path | Holds |
| --- | --- |
| `native/crates/ffb-anim/src/` | BVH, glTF and FBX readers, retargeting, interpolation, clips, the cache format |
| `native/crates/ffb-commands/src/anim_cmds/` | timeline, motions, keys, recording, playback |
| `frontend/src/workspace/anim/` | the timeline dock, motion panel, key widgets |

## Motions

`motion_import` reads a `.bvh`, `.glb` or `.gltf` animation (linear, step and cubic spline channels) or, on desktop builds, an `.fbx`, and retargets it onto a body by joint-name mapping with rest-pose alignment (A pose or T pose source). Options: `root` (`keep`, `inplace`, `off`), `scale`, `loop`, `align`, `lead_in` (frames blending from the current pose to the first motion pose), `start`, `fps`, `units`, `up`, and `animation`, which picks a glTF animation or an FBX take by name or index (default: the first one that holds animation, so a file of many takes such as an animation pack is no longer read as its default take only). It returns which joints mapped. `motion_set` changes them later; `motion_remove` deletes. BVH, glTF and FBX motions are exercised; FBX was tried in the window with seven Mixamo figures and nine Mixamo packs (162 takes).

The retarget copies each limb's world direction from the clip, but three things are not copied. The clavicle follows the arm by the scapulohumeral rhythm (0.065 degrees of clavicle elevation per degree of arm elevation, after Ludewig et al. 2009), so a source character's shoulder girdle never shrugs the body. When an FBX file holds three or more takes, `motion_import` measures the source character's stance across all of them: if its knees never straighten past 25 degrees anywhere (a crouched or hunched character, as in Mixamo packs downloaded with one), that least bend becomes the body's straight knee and the spine, neck and head lose their average lean; the legs keep the clip's foot direction while the knee straightens. The result reports what it removed in `retarget.stance_removed_deg` and stores it as `retarget.posture`; pass `"posture": {}` to keep the clip's stance exactly. Every frame the body is set on the floor where the clip's feet are on theirs. Legs are found through twist segments (MPFB2's upperleg01 and 02, lowerleg01 and 02), so the built-in bodies get the same calibration and grounding as a Mixamo rig.

`motion_takes` lists the animations in a file (FBX takes with their length, glTF animations, a BVH's one motion), or in the file a body was imported from (`body_import` keeps the full path as `origin`). In the window, Timeline, Import Motion: choosing a file fills a Clip list with every take and its length; with no file the list comes from the selected figure's own file. Import sets the play range to the clip and starts playback.

`anim_preview` shows the bodies posed at a frame (motions, pose keys and morphs) without simulating cloth and without changing the saved pose. The timeline calls it while playing or scrubbing wherever there is no recorded cache, so an imported clip plays on its figure at once; Record still simulates the cloth.

## Keys, morphs and the timeline

- `anim_get` reads frame rate, play range, current frame, motions, tracks and cache layers; `anim_set` sets frame rate, range or current frame.
- `key_set` and `key_remove` set keys on tracks: `body.ID.pose`, `body.ID.MEASUREMENT`, `wind.FIELD`, `panel.ID.state.FIELD`, `fabric.ID.FIELD`, `pin:ID`, with `step`, `linear` or `smooth` interpolation. A pin track takes an `[x, y, z]` position in millimetres through `target: "pin:ID"`; recording applies the body, measurement, wind and pin tracks every frame, pins before each solver step. Pin keys do not move the cloth in live `sim_step` runs.
- `anim_auto_key` with `on` true keys every change you make to wind, panel state, fabric physical values or a pin target at the current frame, amending the same undo step. It skips body pose and measurement values, which live outside the garment document. The timeline has an Auto Key toggle.
- `morph_set` morphs one body into another made from the same mesh over a number of frames; the collider moves through the blend like a motion.

## Recording and playback

1. Drape the garment first (see [[Draping-and-the-Solver]]); recording continues from the current draped state unless `reset` is true.
2. `anim_record` runs on a background thread: for each frame it poses the bodies, moves the colliders, applies wind tracks and steps the cloth (`steps` solver frames per timeline frame, default 2). With `validate` it measures body penetration, self intersections and vertex displacement each frame. `storage` is `f32` or `quantized`.
3. `job_state` reports phase, frame and warnings; when `ready` is true `job_harvest` stores the result as a cache layer (one undo step). `anim_stop` keeps the frames recorded so far.
4. `cache_set` renames, shows, hides or activates a cache; `cache_remove` deletes one; `cache_frame` streams one frame; `anim_play` and `anim_pause` play and pause. Caches are saved in the project.

## Cache layers

A cache layer has a `kind` (`pattern` or `trim`), a start frame, an `offset` and a `locked` flag. A recording that has hardware bindings (buttons, snaps, trim items) also stores a `trim` layer with one point per hardware item; trim layers are data, so playback does not stream them and `cache_frame` returns their points as `trims`.

| Command | Does |
| --- | --- |
| `cache_cut` | `id`, `frame`: splits a layer into two layers at that frame |
| `cache_merge` | `ids`: merges layers into the top selected one; gaps between them are filled by linear interpolation of panel positions and body offsets |
| `cache_move` | `id`, `frames`: moves a layer in time |
| `cache_lock` | `id`, `locked`: a locked layer refuses move, cut, remove, rename, merge and re-record |
| `anim_record` with `layer` | records again into an existing layer |

`cache_frame` and `anim_play` without an `id` resolve the visible pattern layers top down (the last layer in the list is the top, and it wins at a frame it covers); with an `id` they use that layer alone. Merge needs the same panels and bodies in every layer. The timeline offers cut, merge (shift or ctrl click to select several), lock and move by a number of frames in a fixed-height row.

## Known limits

Simulate Cloth (Timeline, Import Motion) records the chosen clip in one click: 30 frames for the garment to settle, a 20 frame lead-in, then the clip. On a Mixamo figure in the sample dress a one second walk records in about 35 s on two cores. The body is kept off the cloth between cloth vertices too, so a figure's own modelled clothes stay under a garment unless they are wider than the garment can stretch (then a seam strains open a few millimetres); recording takes about half as long again for it. The body moves through each frame in steps of at most 6 mm rather than jumping to its next pose, so a swinging hand pushes the skirt instead of passing through it. A fast stride can tangle a long hem, and the Neural method breaks seams on a moving body (measured: 6752 crossing pairs), so record animation with the default method.

The walk (`tshirt`, 120 frames) keeps the T-shirt out of the body, but cloth crossing itself was measured in most frames at v0.15.0, and the skirt moved up to 72 mm between frames; the recorded validation numbers tell you this per cache, so read them before exporting. Not built: layer reorder by drag, per-layer override blending, tack keys, body pose and measurement auto key, and strip, zipper and stitch trim caches. Cut and merge of a quantized cache re-quantize it and were not measured.

## Contract for new animation work

Recording must stay cancellable and report per-frame validation. A new track target must be added to the key target list in the command description and to the replay path used by recording.
