from fastapi import APIRouter, Body, Depends, HTTPException, Request

from app.core.window_guard import require_window
from app.services import models

router = APIRouter(tags=["models"])


@router.get("/models")
def listing() -> dict:
    return models.status()


@router.post("/models/nedo/download", dependencies=[Depends(require_window)])
def download(args: dict = Body(default_factory=dict)) -> dict:
    try:
        return models.start_download(args.get("url"))
    except ValueError as exc:
        raise HTTPException(status_code=400, detail=str(exc)) from exc


@router.post("/models/nedo/import", dependencies=[Depends(require_window)])
async def import_file(request: Request) -> dict:
    data = await request.body()
    try:
        return models.import_bytes(data)
    except ValueError as exc:
        raise HTTPException(status_code=400, detail=str(exc)) from exc


@router.delete("/models/nedo", dependencies=[Depends(require_window)])
def remove() -> dict:
    return models.remove()
