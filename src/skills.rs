//! Sandboxed built-in Skill registry and runtime.
//! Skills are trusted Rust handlers selected by an allowlisted identifier; uploaded code is never executed.
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

const MAX_MANIFEST_BYTES: usize = 16 * 1024;
const MAX_INPUT_BYTES: usize = 64 * 1024;
const MAX_OUTPUT_BYTES: usize = 64 * 1024;
const MAX_TIMEOUT_MS: u64 = 5_000;
const MAX_CONCURRENT_EXECUTIONS: usize = 4;

#[derive(Clone)]
pub struct SkillEngine {
    path: PathBuf,
    active: Arc<AtomicUsize>,
}

struct ExecutionPermit(Arc<AtomicUsize>);
impl Drop for ExecutionPermit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillManifest {
    pub id: String,
    pub version: String,
    pub name: String,
    pub description: String,
    pub handler: String,
    pub permissions: Vec<String>,
    pub input_schema: Value,
    pub output_schema: Value,
    pub timeout_ms: u64,
    pub max_input_bytes: usize,
    pub max_output_bytes: usize,
}

#[derive(Debug, Serialize)]
pub struct SkillSummary {
    pub id: String,
    pub version: String,
    pub name: String,
    pub handler: String,
    pub enabled: bool,
    pub permissions: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SkillExecution {
    pub skill_id: String,
    pub version: String,
    pub idempotency_key: String,
    pub result: Value,
    pub replayed: bool,
    pub duration_ms: u128,
}

impl SkillEngine {
    pub fn new(path: PathBuf) -> rusqlite::Result<Self> {
        let engine = Self {
            path,
            active: Arc::new(AtomicUsize::new(0)),
        };
        let db = engine.connect()?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS skills(
                skill_id TEXT NOT NULL, version TEXT NOT NULL, manifest_json TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL DEFAULT(strftime('%Y-%m-%dT%H:%M:%fZ','now')),
                PRIMARY KEY(skill_id,version)
             );
             CREATE INDEX IF NOT EXISTS idx_skills_enabled ON skills(skill_id,enabled);
             CREATE TABLE IF NOT EXISTS skill_executions(
                idempotency_key TEXT PRIMARY KEY, skill_id TEXT NOT NULL, version TEXT NOT NULL,
                input_hash TEXT NOT NULL, result_json TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT(strftime('%Y-%m-%dT%H:%M:%fZ','now'))
             );"
        )?;
        let reasoning_manifest = SkillManifest {
            id: "vesper.reasoning".into(),
            version: "1.0.0".into(),
            name: "VESPER Reasoning Assessor".into(),
            description:
                "Validates structured reasoning records and applies fail-closed review routing."
                    .into(),
            handler: "reasoning.assess".into(),
            permissions: vec!["core.read".into()],
            input_schema: json!({"type":"object"}),
            output_schema: json!({"type":"object"}),
            timeout_ms: 5_000,
            max_input_bytes: MAX_INPUT_BYTES,
            max_output_bytes: MAX_OUTPUT_BYTES,
        };
        let manifest_json = serde_json::to_string(&reasoning_manifest)
            .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        db.execute(
            "INSERT OR IGNORE INTO skills(skill_id,version,manifest_json,enabled) VALUES(?1,?2,?3,0)",
            params![reasoning_manifest.id, reasoning_manifest.version, manifest_json],
        )?;
        Ok(engine)
    }
    fn acquire(&self) -> Result<ExecutionPermit, String> {
        let mut current = self.active.load(Ordering::Acquire);
        loop {
            if current >= MAX_CONCURRENT_EXECUTIONS {
                return Err("skill_concurrency_limit_reached".into());
            }
            match self.active.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return Ok(ExecutionPermit(self.active.clone())),
                Err(actual) => current = actual,
            }
        }
    }
    fn connect(&self) -> rusqlite::Result<Connection> {
        let db = Connection::open(&self.path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        Ok(db)
    }
    fn validate(m: &SkillManifest) -> Result<(), String> {
        if m.id.is_empty()
            || m.id.len() > 80
            || !m
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-_".contains(&b))
        {
            return Err("invalid_skill_id".into());
        }
        let v: Vec<&str> = m.version.split('.').collect();
        if v.len() != 3
            || v.iter()
                .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err("invalid_semver_version".into());
        }
        if m.name.trim().is_empty() || m.name.len() > 100 || m.description.len() > 1000 {
            return Err("invalid_skill_metadata".into());
        }
        if m.handler != "core.ping" && m.handler != "reasoning.assess" {
            return Err("handler_not_allowlisted".into());
        }
        if m.permissions != vec!["core.read".to_string()] {
            return Err("permission_not_allowlisted".into());
        }
        if m.input_schema != json!({"type":"object"}) || m.output_schema != json!({"type":"object"})
        {
            return Err("unsupported_schema_contract".into());
        }
        if !(1..=MAX_TIMEOUT_MS).contains(&m.timeout_ms)
            || !(1..=MAX_INPUT_BYTES).contains(&m.max_input_bytes)
            || !(1..=MAX_OUTPUT_BYTES).contains(&m.max_output_bytes)
        {
            return Err("resource_limit_out_of_range".into());
        }
        let encoded = serde_json::to_vec(m).map_err(|_| "invalid_manifest".to_string())?;
        if encoded.len() > MAX_MANIFEST_BYTES {
            return Err("manifest_too_large".into());
        }
        Ok(())
    }
    pub fn register(&self, m: &SkillManifest) -> Result<(), String> {
        Self::validate(m)?;
        let encoded = serde_json::to_string(m).map_err(|e| e.to_string())?;
        let db = self.connect().map_err(|e| e.to_string())?;
        db.execute("INSERT INTO skills(skill_id,version,manifest_json,enabled) VALUES(?1,?2,?3,0)",params![m.id,m.version,encoded]).map_err(|e| if matches!(e,rusqlite::Error::SqliteFailure(ref x,_) if x.code==rusqlite::ErrorCode::ConstraintViolation) {"skill_version_already_exists".into()} else {e.to_string()})?;
        Ok(())
    }
    pub fn set_enabled(&self, id: &str, version: &str, enabled: bool) -> Result<(), String> {
        let db = self.connect().map_err(|e| e.to_string())?;
        let changed = db
            .execute(
                "UPDATE skills SET enabled=?3 WHERE skill_id=?1 AND version=?2",
                params![id, version, enabled as i64],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err("skill_version_not_found".into());
        }
        Ok(())
    }
    pub fn list(&self) -> Result<Vec<SkillSummary>, String> {
        let db = self.connect().map_err(|e| e.to_string())?;
        let mut st = db
            .prepare("SELECT manifest_json,enabled FROM skills ORDER BY skill_id,version")
            .map_err(|e| e.to_string())?;
        let rows = st
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)))
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            let (raw, enabled) = row.map_err(|e| e.to_string())?;
            let m: SkillManifest = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            out.push(SkillSummary {
                id: m.id,
                version: m.version,
                name: m.name,
                handler: m.handler,
                enabled,
                permissions: m.permissions,
            });
        }
        Ok(out)
    }
    pub fn execute(
        &self,
        id: &str,
        version: &str,
        key: &str,
        input: &Value,
    ) -> Result<SkillExecution, String> {
        let _permit = self.acquire()?;
        let started = Instant::now();
        if key.is_empty()
            || key.len() > 128
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err("invalid_idempotency_key".into());
        }
        if id.is_empty() || id.len() > 80 || version.is_empty() || version.len() > 32 {
            return Err("invalid_skill_identity".into());
        }
        let encoded_input = serde_json::to_vec(input).map_err(|e| e.to_string())?;
        let db = self.connect().map_err(|e| e.to_string())?;
        let (raw, enabled): (String, bool) = db
            .query_row(
                "SELECT manifest_json,enabled FROM skills WHERE skill_id=?1 AND version=?2",
                params![id, version],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or("skill_version_not_found")?;
        if !enabled {
            return Err("skill_disabled".into());
        }
        let m: SkillManifest = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        if encoded_input.len() > m.max_input_bytes || encoded_input.len() > MAX_INPUT_BYTES {
            return Err("skill_input_too_large".into());
        }
        if !input.is_object() {
            return Err("skill_input_must_be_object".into());
        }
        let digest = String::from_utf8(encoded_input.clone()).map_err(|e| e.to_string())?;
        if let Some((old_skill, old_version, old_hash, result)) = db
            .query_row(
                "SELECT skill_id,version,input_hash,result_json FROM skill_executions WHERE idempotency_key=?1",
                [key],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?
        {
            if old_skill != id || old_version != version || old_hash != digest {
                return Err("idempotency_key_reused_with_different_request".into());
            }
            return Ok(SkillExecution {
                skill_id: id.into(),
                version: version.into(),
                idempotency_key: key.into(),
                result: serde_json::from_str(&result).map_err(|e| e.to_string())?,
                replayed: true,
                duration_ms: started.elapsed().as_millis(),
            });
        }
        let result = match m.handler.as_str() {
            "core.ping" => {
                json!({"ok":true,"skill":"core.ping","received_fields":input.as_object().map(|o|o.len()).unwrap_or(0)})
            }
            "reasoning.assess" => crate::reasoning::assess(input)?,
            _ => return Err("handler_not_allowlisted".into()),
        };
        if started.elapsed() > Duration::from_millis(m.timeout_ms) {
            return Err("skill_timeout".into());
        }
        let encoded_result = serde_json::to_string(&result).map_err(|e| e.to_string())?;
        if encoded_result.len() > m.max_output_bytes || encoded_result.len() > MAX_OUTPUT_BYTES {
            return Err("skill_output_too_large".into());
        }
        db.execute("INSERT INTO skill_executions(idempotency_key,skill_id,version,input_hash,result_json) VALUES(?1,?2,?3,?4,?5)",params![key,id,version,digest,encoded_result]).map_err(|e|e.to_string())?;
        Ok(SkillExecution {
            skill_id: id.into(),
            version: version.into(),
            idempotency_key: key.into(),
            result,
            replayed: false,
            duration_ms: started.elapsed().as_millis(),
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn manifest() -> SkillManifest {
        SkillManifest {
            id: "example.ping".into(),
            version: "1.0.0".into(),
            name: "Ping".into(),
            description: "Safe built-in runtime probe".into(),
            handler: "core.ping".into(),
            permissions: vec!["core.read".into()],
            input_schema: json!({"type":"object"}),
            output_schema: json!({"type":"object"}),
            timeout_ms: 500,
            max_input_bytes: 1024,
            max_output_bytes: 1024,
        }
    }
    #[test]
    fn registry_persists_versions_and_disabled_default() {
        let d = tempfile::tempdir().unwrap();
        let e = SkillEngine::new(d.path().join("skills.db")).unwrap();
        e.register(&manifest()).unwrap();
        let items = e.list().unwrap();
        let example = items.iter().find(|item| item.id == "example.ping").unwrap();
        assert_eq!(items.len(), 2);
        assert!(!example.enabled);
        let reasoning = items
            .iter()
            .find(|item| item.id == "vesper.reasoning")
            .unwrap();
        assert_eq!(reasoning.version, "1.0.0");
        assert_eq!(reasoning.handler, "reasoning.assess");
        assert!(!reasoning.enabled);
        assert!(e.register(&manifest()).is_err());
    }
    #[test]
    fn built_in_reasoning_skill_is_registered_disabled() {
        let d = tempfile::tempdir().unwrap();
        let e = SkillEngine::new(d.path().join("skills.db")).unwrap();
        let reasoning = e
            .list()
            .unwrap()
            .into_iter()
            .find(|item| item.id == "vesper.reasoning")
            .unwrap();
        assert_eq!(reasoning.version, "1.0.0");
        assert_eq!(reasoning.handler, "reasoning.assess");
        assert!(!reasoning.enabled);
        assert_eq!(reasoning.permissions, vec!["core.read"]);
    }

    #[test]
    fn reasoning_handler_requires_enable_and_dispatches_through_registry() {
        let d = tempfile::tempdir().unwrap();
        let engine = SkillEngine::new(d.path().join("skills.db")).unwrap();
        assert_eq!(
            engine
                .execute("vesper.reasoning", "1.0.0", "reasoning-k1", &json!({}))
                .unwrap_err(),
            "skill_disabled"
        );
        engine
            .set_enabled("vesper.reasoning", "1.0.0", true)
            .unwrap();
        assert_eq!(
            engine
                .execute("vesper.reasoning", "1.0.0", "reasoning-k2", &json!({}))
                .unwrap_err(),
            "invalid_reasoning_record"
        );
    }

    #[test]
    fn runtime_requires_enable_and_is_idempotent() {
        let d = tempfile::tempdir().unwrap();
        let e = SkillEngine::new(d.path().join("skills.db")).unwrap();
        e.register(&manifest()).unwrap();
        assert_eq!(
            e.execute("example.ping", "1.0.0", "k1", &json!({}))
                .unwrap_err(),
            "skill_disabled"
        );
        e.set_enabled("example.ping", "1.0.0", true).unwrap();
        let a = e
            .execute("example.ping", "1.0.0", "k1", &json!({"x":1}))
            .unwrap();
        assert!(!a.replayed);
        assert!(
            e.execute("example.ping", "1.0.0", "k1", &json!({"x":1}))
                .unwrap()
                .replayed
        );
        assert_eq!(
            e.execute("different.skill", "1.0.0", "k1", &json!({"x":1}))
                .unwrap_err(),
            "idempotency_key_reused_with_different_request"
        );
        let b = e
            .execute("example.ping", "1.0.0", "k1", &json!({"x":1}))
            .unwrap();
        assert!(b.replayed);
        assert!(
            e.execute("example.ping", "1.0.0", "k1", &json!({"x":2}))
                .is_err()
        );
    }
    #[test]
    fn runtime_enforces_process_concurrency_quota() {
        let d = tempfile::tempdir().unwrap();
        let e = SkillEngine::new(d.path().join("skills.db")).unwrap();
        let permits: Vec<_> = (0..MAX_CONCURRENT_EXECUTIONS)
            .map(|_| e.acquire().unwrap())
            .collect();
        assert!(e.acquire().is_err());
        drop(permits);
        assert!(e.acquire().is_ok());
    }
    #[test]
    fn manifest_rejects_untrusted_handlers_and_permissions() {
        let mut m = manifest();
        m.handler = "shell.exec".into();
        assert!(SkillEngine::validate(&m).is_err());
        m = manifest();
        m.permissions = vec!["wallet.sign".into()];
        assert!(SkillEngine::validate(&m).is_err());
    }
}
