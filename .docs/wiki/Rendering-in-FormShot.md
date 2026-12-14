# Rendering in FormShot

FormShot is the nodemode-dev path tracer for product renders. formfabric does not render photoreal images itself; it sends the draped garment and the figures to a FormShot running on the same computer, and FormShot lights, renders and exports them.

## Where it lives

| Path | Holds |
| --- | --- |
| `native/crates/ffb-commands/src/formshot_cmds.rs` | `formshot.send`, `formshot.stop`, `formshot.status`; the scripting channel client; the follow thread |
| `frontend/src/workspace/viz/formshot.ts` | the FormShot menu in the 3D View's toolbar |

## Using it

1. Start FormShot (the app, or `./formshot serve --headless`) with its scripting channel on (the default).
2. In the 3D View, open FormShot in the toolbar. The first line says whether FormShot is running.
3. Send to FormShot sends the garment, the visible figures and the current view's camera. Keep in step keeps sending while you edit and simulate; click it again to stop.

In FormShot the parts arrive in one group per formfabric document. Light them, pick materials and render there: FormShot keeps everything set on its side, and formfabric only updates shapes and placement.

## What is sent

- Each panel of the draped garment as a part, in metres, Y up, with its fabric's colour (converted from sRGB to linear), roughness, metalness and opacity, and the export UVs. A fabric's colour is used when the part first arrives; after that FormShot's material wins.
- Each visible figure, posed. A figure with its own colours (from its file, see [[Bodies-and-Placement]]) is split into up to six parts by colour: similar shades of one hue (light and shaded skin) are one part, so skin, hair, clothing and shoes each get one FormShot material. A figure without colours is one skin-coloured part.
- With Send, the camera: the view's position and target, and a focal length that gives the same horizontal angle on FormShot's 36 mm sensor.

Follow sends the garment again at most about seven times a second while the simulation runs, the last frame once it settles, and after every edit; figures are sent again only when they change. FormShot compares each shape and skips the ones that did not change.

## Finding FormShot

formfabric reads `<home>/.formshot/scripting.json` (`FORMSHOT_HOME` when set, else the user's home), which FormShot writes at start with a port and a token, and talks newline-delimited JSON to `127.0.0.1` on that port: `hello`, then `link.hello`, `link.sync` and `link.camera` as FormShot's `docs/LIVE-LINK.md` describes. The link's source is `formfabric:` and the project path (or `untitled`), fixed for the session from the first send until a file is opened or a new one started.

## Known limits

- Colour per figure part is flat; the figure's textures are not sent.
- FormShot takes materials only when a part first arrives: changing a fabric's colour in formfabric after the first send does not recolour it in FormShot.
- The browser build (no service engine) cannot send.
- Playing an animation clip without simulating moves the figure in the 3D View only; FormShot gets the figure's pose as it is in the document.
