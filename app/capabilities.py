"""Explicit capability inventory. Declaring a capability never grants authority."""

from typing import Any

_CAPABILITIES: tuple[dict[str, Any], ...] = (
    {"id": "health", "name": "Service health", "enabled": True, "stage": "operational", "authority": "none"},
    {"id": "identity", "name": "VESPER identity", "enabled": True, "stage": "operational", "authority": "none"},
    {"id": "audit_log", "name": "Append-only operational event log", "enabled": True, "stage": "operational", "authority": "internal-write"},
    {"id": "research", "name": "Research and evidence synthesis", "enabled": False, "stage": "planned", "authority": "read-only-when-integrated"},
    {"id": "market_data", "name": "Market data ingestion", "enabled": False, "stage": "planned", "authority": "read-only"},
    {"id": "stellar_read", "name": "Stellar public-network data", "enabled": False, "stage": "planned", "authority": "read-only"},
    {"id": "wallet_read", "name": "Wallet/account observation", "enabled": False, "stage": "planned", "authority": "read-only"},
    {"id": "wallet_signing", "name": "Transaction signing", "enabled": False, "stage": "locked", "authority": "explicit-transaction-approval-required"},
    {"id": "trade_execution", "name": "Trade and asset execution", "enabled": False, "stage": "locked", "authority": "explicit-transaction-approval-required"},
    {"id": "skill_ingestion", "name": "GitHub skill discovery and validation", "enabled": False, "stage": "planned", "authority": "repository-write-after-validation"},
    {"id": "scheduler", "name": "Scheduled autonomous workflows", "enabled": False, "stage": "planned", "authority": "bounded-by-policy"},
    {"id": "external_actions", "name": "External side-effecting actions", "enabled": False, "stage": "locked", "authority": "explicit-approval-required"},
)


def list_capabilities() -> list[dict[str, Any]]:
    """Return defensive copies so callers cannot mutate the registry."""
    return [dict(item) for item in _CAPABILITIES]
