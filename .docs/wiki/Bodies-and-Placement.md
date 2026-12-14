# Bodies and placement

A body is a collider for the cloth: a mesh with a skeleton and skin weights, a collision skin offset and friction. Placement puts flat panels around it before the drape.

## Where it lives

| Path | Holds |
| --- | --- |
| `native/crates/ffb-body/src/` | bodies, import, measurements, resize, poses, skinning, placement volumes and points |
| `native/crates/ffb-commands/src/body_cmds/` | body commands |
| `native/crates/ffb-commands/src/place_cmds/` | placement and Place Panel |
| `assets/bodies/` | the two CC0 bodies (licence text beside each) |
| `frontend/src/workspace/body/` | the Body drawer, pose, placement and collision editors |

## Bodies

- `body_load_default` adds a library body: MPFB2 Female (the default) or MPFB2 Male, derived from the CC0 MakeHuman community assets, rigged and weighted. The earlier built-in Basic Form was removed in 0.39.1: its 20-joint skeleton and coarse weights could not pose believably.
- `body_import` reads OBJ, glTF, GLB (skins and skeletons included), FBX (native builds only; every skinned mesh in the file shares one skeleton made from all their bones and the parents above them, so clothes, hair and body all follow a pose) or Alembic `.abc` (Ogawa; every polygon mesh in the file, concatenated, with transforms ignored; `sample` picks the frame of an animated file, default the first; HDF5 files are not read) and stands the body on y = 0. Give `units` and `up` when the file is not metres and y up. `leave_out` drops FBX or glTF meshes by a word in their names (case ignored), such as the clothing modelled on a downloaded character (`["cloth"]` drops Mixamo's `Ch02_Cloth`); an unknown word is refused with the file's mesh names. Mixamo characters usually have no skin under their modelled clothes, so dress the built-in bodies instead.
- A figure exported in pieces imports as one body: `body_import` with the body file as `path` and the head, eyes or teeth as `parts`, or `path` naming a .zip that holds them (body files first, then head or face, then the rest). The pieces keep their places relative to each other and are converted to millimetres and stood on the ground together; skeletons join by joint name and weights follow. This is how a MetaHuman comes in: in Unreal Engine, export the body and face skeletal meshes as FBX and import them together. A MetaHuman package (`.mhpkg`, the zip MetaHuman Creator writes for Fab) holds Unreal assets, compressed and stored as Unreal's own package format, and a MetaHuman made in Unreal 5.8 as an editable character stores its parameters rather than its mesh: only Unreal can open it, so importing one is refused with these export steps. An imported figure without a skeleton can be draped on but not posed, animated or drafted on; automatic rigging is planned.
- An imported figure keeps its own look: FBX and glTF materials give each vertex a colour, from the base colour texture where the file has one (PNG, embedded or beside the file) and from the material colour otherwise. The 3D View draws the figure in those colours. The colours are saved with the project in `bodies/<id>.rgb`; versions before 0.42.1 keep that entry untouched. `body_colors` returns them as base64, three bytes per vertex. Colour is per vertex, so texture detail finer than the mesh is averaged away. JPEG and TGA textures are not read yet.
- `body_list`, `body_show`, `body_remove`, and `body_set` (collision skin offset 0 to 100 mm, default 3, friction, name).
- `body_resize` deforms to height, inseam, chest or bust, waist, hip, shoulder width and arm length in millimetres; targets are met within 1 mm. `body_measure` reads the same measurements back.
- `body_pose` poses by linear blend skinning: a named pose (rest, A, T) or joint rotations; `body_joints` lists the skeleton and the reach handles (hand_l, hand_r, foot_l, foot_r, head).
- `body_pose` `reach` moves a hand or foot to a world point within human joint ranges. The elbow and knee are hinges: they bend only forward (elbow) or backward (knee), from straight to 145 and 138 degrees, never past straight and never sideways, and keep the figure's own carrying angle. The forearm and hand ride with the upper arm; the wrist bends (up to 60 degrees) only when the hand would otherwise touch the body. The foot keeps its world angle only within 13 degrees of the shin. The upper arm stays within 170 degrees of elevation, 50 behind the body and 30 across it, and twists at most 70 degrees about itself, with the shoulder girdle taking one third of the elevation above 30 degrees (the scapulohumeral rhythm); the thigh within 125 flexion, 17 extension, 35 abduction and 20 adduction, twisting at most 40. Limbs split into twist segments (MPFB2's upperleg01 and 02) are bent at the real hip, knee and ankle. The elbow or knee takes the most natural position that lands (down first, then forward and out), or goes toward `pole`. A point out of range leaves the limb at its limit and `residual` says how far it fell short. The head turns up to 70 degrees each way, looks down 50 and up 60, with the neck taking 40 percent. The sources for every limit are in `native/HASHOUT_LOG.md` under v0.39.1 and v0.39.2.
- Reach respects the body's surface: the forearm and hand (or shin and foot) never pass into the head, neck, torso or the other limbs. A target inside the body leaves the hand resting on the skin where it first touched on the way there, sliding along the surface toward the target; a drag therefore slides the hand along the body. The posed mesh uses dual-quaternion skinning, which keeps volume at twisted and bent joints. `mirror` (left or right) copies one side's pose onto the other in world space, by joint names that differ only in their side (Left/Right, .L/.R, _l/_r, l_/r_).
- In the window: Body drawer, Poses, Handles draws the skeleton through the body in the 3D View with a ring on each hand, foot and the head; drag a ring and the limb follows in the plane facing the camera. One drag is one undo step. Mirror left to right and Mirror right to left sit under it.
- `fitshell_set` replaces the body as the collider with an offset shell for a fitting ease, see [[3D-Editing]].

## Placement

- `place_defaults` builds the default placement volumes (torso, neck, arms, thighs, shins) and points (front, back, left, right, skirt, neck, sleeves, cuffs, trouser legs) from the joints.
- `place_volume_set` and `place_point_set` create, edit or remove your own; `place_points` lists them with world position and normal for the current pose.
- `place_panel` puts a panel on a point (offset, `flip` to face inward); `place_reset` and `arrange_reset` return panels to the flat layout. `arrange_place` sets an exact origin and rotation in 3D, which the gizmo in the 3D View also does as one undo step.
- The samples (`sample_load`) place their panels for you (`particle_distance`, 4 to 40 mm, default 22, sets their cloth resolution: 11 mm gives finer folds at about four times the points and three to four times the time); hand-drafted garments need `place_panel` or `arrange_place` before `sim_reset`.

## Contract for new body work

- Volumes are authored data on the body, sized from joint distances, never fitted to a mesh and never learned from garments.
- A body import must convert to millimetres, y up, standing on the ground, and keep skin and skeleton when the file has them.
- Body data is part of the project file; keep it undoable.

## Known limits

FBX body import is compiled and exercised only lightly; reach limits the shoulder, elbow, wrist, hip, knee, ankle and neck but does not move the hips or the spine, the per-joint Euler sliders are not limited, the upper arm is not checked against the torso, and the MPFB2 shoulder weights dent at the extension limit (weight painting is planned); Pose transitions come from pose keys and lead-in, see [[Animation]].
