"""Small, durable SQLite event store; no credentials or signing material are accepted."""

import os
import sqlite3
from contextlib import contextmanager
from pathlib import Path
from typing import Any, Iterator


def database_path() -> Path:
    data_dir = Path(os.getenv("VESPER_DATA_DIR", "/data"))
    data_dir.mkdir(parents=True, exist_ok=True)
    return data_dir / "vesper.sqlite3"


def connect() -> sqlite3.Connection:
    connection = sqlite3.connect(database_path(), timeout=10)
    connection.row_factory = sqlite3.Row
    connection.execute("PRAGMA journal_mode=WAL")
    connection.execute("PRAGMA busy_timeout=10000")
    return connection


@contextmanager
def connection_scope() -> Iterator[sqlite3.Connection]:
    db = connect()
    try:
        yield db
        db.commit()
    except Exception:
        db.rollback()
        raise
    finally:
        db.close()


def initialize_store() -> None:
    with connection_scope() as db:
        db.execute(
            """CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                event_type TEXT NOT NULL,
                summary TEXT NOT NULL,
                source TEXT NOT NULL,
                outcome TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
            )"""
        )
        db.execute("CREATE INDEX IF NOT EXISTS idx_events_created_at ON events(created_at DESC)")


def append_event(event_type: str, summary: str, source: str, outcome: str) -> dict[str, Any]:
    with connection_scope() as db:
        cursor = db.execute(
            "INSERT INTO events(event_type, summary, source, outcome) VALUES (?, ?, ?, ?)",
            (event_type, summary, source, outcome),
        )
        row = db.execute("SELECT * FROM events WHERE id = ?", (cursor.lastrowid,)).fetchone()
        return dict(row)


def recent_events(limit: int) -> list[dict[str, Any]]:
    with connection_scope() as db:
        rows = db.execute(
            "SELECT * FROM events ORDER BY id DESC LIMIT ?", (limit,)
        ).fetchall()
        return [dict(row) for row in rows]
