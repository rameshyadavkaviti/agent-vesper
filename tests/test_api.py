from fastapi.testclient import TestClient

from app.main import app


def test_health_is_public(monkeypatch, tmp_path):
    monkeypatch.setenv("VESPER_DATA_DIR", str(tmp_path))
    with TestClient(app) as client:
        response = client.get("/health")
    assert response.status_code == 200
    assert response.json()["status"] == "ok"


def test_private_routes_fail_closed_without_token(monkeypatch, tmp_path):
    monkeypatch.delenv("VESPER_API_TOKEN", raising=False)
    monkeypatch.setenv("VESPER_DATA_DIR", str(tmp_path))
    with TestClient(app) as client:
        response = client.get("/v1/status")
    assert response.status_code == 503


def test_authenticated_event_round_trip(monkeypatch, tmp_path):
    monkeypatch.setenv("VESPER_API_TOKEN", "test-token-that-is-not-a-real-secret")
    monkeypatch.setenv("VESPER_DATA_DIR", str(tmp_path))
    headers = {"Authorization": "Bearer test-token-that-is-not-a-real-secret"}
    with TestClient(app) as client:
        created = client.post(
            "/v1/events",
            headers=headers,
            json={"event_type": "test.completed", "summary": "Runtime test passed"},
        )
        listed = client.get("/v1/events", headers=headers)
    assert created.status_code == 201
    assert listed.status_code == 200
    assert listed.json()["events"][0]["summary"] == "Runtime test passed"


def test_capability_registry_keeps_financial_actions_locked(monkeypatch, tmp_path):
    monkeypatch.setenv("VESPER_API_TOKEN", "test-token")
    monkeypatch.setenv("VESPER_DATA_DIR", str(tmp_path))
    with TestClient(app) as client:
        response = client.get("/v1/capabilities", headers={"Authorization": "Bearer test-token"})
    assert response.status_code == 200
    items = {item["id"]: item for item in response.json()["items"]}
    assert items["wallet_signing"]["enabled"] is False
    assert items["trade_execution"]["enabled"] is False
