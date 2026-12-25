"""VESPER's minimal, security-first runtime body."""

import os
import logging
from contextlib import asynccontextmanager
from datetime import datetime, timezone
from typing import Literal

from fastapi import Depends, FastAPI, HTTPException, Query
from pydantic import BaseModel, ConfigDict, Field

from app.capabilities import list_capabilities
from app.security import require_api_token
from app.store import append_event, initialize_store, recent_events

logging.basicConfig(level=os.getenv("VESPER_LOG_LEVEL", "INFO").upper())
logger = logging.getLogger("vesper")
_started_at = datetime.now(timezone.utc)


@asynccontextmanager
async def lifespan(_: FastAPI):
    initialize_store()
    logger.info("VESPER runtime initialized; external capabilities remain disabled")
    yield


app = FastAPI(
    title="VESPER Runtime API",
    version="0.1.0",
    description="A minimal, auditable runtime body. External and financial capabilities are disabled by default.",
    lifespan=lifespan,
    docs_url=None,
    redoc_url=None,
    openapi_url=None,
)


class EventInput(BaseModel):
    model_config = ConfigDict(extra="forbid")
    event_type: str = Field(min_length=2, max_length=80, pattern=r"^[a-zA-Z0-9_.:-]+$")
    summary: str = Field(min_length=1, max_length=500)
    source: str = Field(default="runtime", min_length=1, max_length=80)
    outcome: Literal["observed", "success", "failure", "warning", "unknown"] = "observed"


@app.get("/")
async def root() -> dict[str, str]:
    return {"service": "VESPER", "runtime": "online", "health": "/health"}


@app.get("/health")
async def health() -> dict[str, str]:
    return {"status": "ok", "service": os.getenv("VESPER_SERVICE_NAME", "VESPER")}


@app.get("/v1/identity", dependencies=[Depends(require_api_token)])
async def identity() -> dict[str, str]:
    return {
        "name": "VESPER",
        "role": "Autonomous intelligence and operations runtime",
        "version": app.version,
        "operating_principle": "SURVIVE. BUILD. DISCOVER. EXECUTE. VERIFY. LEARN. COMPOUND.",
    }


@app.get("/v1/status", dependencies=[Depends(require_api_token)])
async def runtime_status() -> dict:
    capabilities = list_capabilities()
    return {
        "service": "VESPER",
        "runtime": "online",
        "started_at": _started_at.isoformat(),
        "uptime_seconds": max(0, int((datetime.now(timezone.utc) - _started_at).total_seconds())),
        "storage": "sqlite",
        "capabilities_enabled": [item["id"] for item in capabilities if item["enabled"]],
        "capabilities_disabled": [item["id"] for item in capabilities if not item["enabled"]],
        "financial_execution": "locked",
        "wallet_connected": False,
    }


@app.get("/v1/capabilities", dependencies=[Depends(require_api_token)])
async def capabilities() -> dict:
    return {
        "principle": "Capability does not imply authority. External actions require separate policy and approval.",
        "items": list_capabilities(),
    }


@app.post("/v1/events", status_code=201, dependencies=[Depends(require_api_token)])
async def create_event(event: EventInput) -> dict:
    try:
        return {"event": append_event(event.event_type, event.summary, event.source, event.outcome)}
    except Exception:
        logger.exception("Failed to persist an operational event")
        raise HTTPException(status_code=503, detail="Event storage is unavailable") from None


@app.get("/v1/events", dependencies=[Depends(require_api_token)])
async def get_events(limit: int = Query(default=50, ge=1, le=100)) -> dict:
    try:
        return {"events": recent_events(limit), "limit": limit}
    except Exception:
        logger.exception("Failed to read operational events")
        raise HTTPException(status_code=503, detail="Event storage is unavailable") from None
