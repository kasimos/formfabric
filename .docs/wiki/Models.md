# Models

formfabric ships no learned weights. A feature that needs a model offers a Download model button, and nothing is fetched until you choose it.

## The list

| Model | Used by | Size | Licence | Source |
| --- | --- | --- | --- | --- |
| `nedo-2026-12-08` | the Neural solver method ([[Draping-and-the-Solver]]) | 462,235 bytes | Apache-2.0 | `github.com/zhojyu/nedo`, `checkpoints/2026-12-08.pt` at commit `50b39c715a5ccbe2599a58eaea6a425e58de780c` |

The file is checked against its SHA-256 (`5df65e05d5b5f9247aa3b35abc78bd22505d395375afcaa14f8263476f85762a`) before it is kept; a file that does not match is deleted. Import file takes a copy you already have and accepts only that exact file. Models live in `models/` in formfabric's data folder.

Upstream trained this model on garments from HOOD and ContourCraft, motions from the VTO dataset and the SMPL body model. The SMPL model licence restricts commercial use of networks trained with it; the download dialog says so before anything is fetched. Check that your use is allowed.

## Routes

| Route | Does |
| --- | --- |
| `GET /api/models` | status of each model: present, damaged, download progress, licence and source |
| `POST /api/models/nedo/download` | starts the download (the window only); an optional `url` must be https and must still match the checksum |
| `POST /api/models/nedo/import` | the body is the file; kept only if it matches the checksum |
| `DELETE /api/models/nedo` | removes the file |

The engine finds the folder through `FFB_MODELS_DIR`, which the service sets at start. The checkpoint is read by formfabric's own reader (`ffb-neural`), which understands only the plain data PyTorch writes for weights and never runs code from the file.
