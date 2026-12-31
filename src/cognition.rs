//! Bounded, provenance-first memory and feedback for VESPER.
//!
//! The runtime keeps four responsibilities in one SQLite database: transient
//! working context (the current request), append-only episodic outcomes,
//! versioned semantic documents, and the existing allowlisted Skill registry.
//! Feedback can change retrieval ranking only after an external evaluator signal
//! is supplied. It cannot change risk policy, handlers, permissions, or signing.

use crate::skills::SkillManifest;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params, params_from_iter};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    time::Duration,
};

const MAX_DOCUMENT_BYTES: usize = 256 * 1024;
const MAX_TOTAL_KNOWLEDGE_BYTES: i64 = 25 * 1024 * 1024;
const MAX_CHUNK_BYTES: usize = 1_600;
const MAX_QUERY_BYTES: usize = 256;
const MAX_QUERY_TERMS: usize = 32;
const MAX_RETRIEVAL_LIMIT: usize = 20;
const MAX_EXPERIENCE_BYTES: i64 = 32 * 1024 * 1024;
const MAX_EXPERIENCES: i64 = 50_000;
const MAX_SKILL_VERSIONS: i64 = 256;

#[derive(Clone)]
pub struct CognitionEngine {
    path: PathBuf,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeDocument {
    pub document_id: String,
    pub source_id: String,
    pub version: String,
    pub title: String,
    pub source_uri: String,
    pub source_timestamp: Option<String>,
    pub evidence_tier: String,
    pub confidence: f64,
    pub supersedes_document_id: Option<String>,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct KnowledgeIngestResult {
    pub document_id: String,
    pub source_id: String,
    pub version: String,
    pub chunks: usize,
    pub replayed: bool,
    pub supersedes_document_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct KnowledgeChunk {
    pub document_id: String,
    pub source_id: String,
    pub version: String,
    pub title: String,
    pub source_uri: String,
    pub source_timestamp: Option<String>,
    pub ingested_at: String,
    pub evidence_tier: String,
    pub source_confidence: f64,
    pub chunk_index: usize,
    pub section: String,
    pub text: String,
    pub relevance: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExperienceInput {
    pub experience_id: String,
    pub task_family: String,
    pub skill_id: Option<String>,
    pub skill_version: Option<String>,
    pub outcome: String,
    pub evaluator_type: String,
    pub evaluator_signal_id: String,
    pub evidence_reference: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ExperienceRecord {
    pub experience_id: String,
    pub task_family: String,
    pub skill_id: Option<String>,
    pub skill_version: Option<String>,
    pub outcome: String,
    pub evaluator_type: String,
    pub evaluator_signal_id: String,
    pub evidence_reference: Option<String>,
    pub reflection: String,
    pub created_at: String,
    pub replayed: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SkillCandidate {
    pub skill_id: String,
    pub version: String,
    pub name: String,
    pub description: String,
    pub handler: String,
    pub permissions: Vec<String>,
    pub input_schema: serde_json::Value,
    pub output_schema: serde_json::Value,
    pub timeout_ms: u64,
    pub max_input_bytes: usize,
    pub max_output_bytes: usize,
    pub enabled: bool,
    pub lexical_relevance: f64,
    pub signal_linked_outcomes: usize,
    pub smoothed_reported_success_rate: f64,
    pub adjusted_relevance: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SkillVersionRef {
    pub skill_id: String,
    pub version: String,
}

#[derive(Debug, Serialize)]
pub struct CognitiveContext {
    pub query: String,
    pub route: &'static str,
    pub route_reason: &'static str,
    pub recommended_skill: Option<SkillVersionRef>,
    pub skill_margin: f64,
    pub knowledge: Vec<KnowledgeChunk>,
    pub experiences: Vec<ExperienceRecord>,
    pub skill_candidates: Vec<SkillCandidate>,
    pub action_taken: bool,
    pub authority: &'static str,
}

#[derive(Debug, Serialize)]
pub struct CognitionMetrics {
    pub knowledge_documents: i64,
    pub active_knowledge_documents: i64,
    pub knowledge_chunks: i64,
    pub knowledge_bytes: i64,
    pub signal_linked_experiences: i64,
    pub reported_successes: i64,
    pub reported_failures: i64,
    pub reported_abstentions: i64,
    pub registered_skill_versions: i64,
    pub enabled_skill_versions: i64,
    pub financial_outcome_learning: &'static str,
}

impl CognitionEngine {
    pub fn new(path: PathBuf) -> rusqlite::Result<Self> {
        let engine = Self { path };
        let db = engine.connect()?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS cognitive_documents (
                document_id TEXT PRIMARY KEY,
                source_id TEXT NOT NULL,
                version TEXT NOT NULL,
                title TEXT NOT NULL,
                source_uri TEXT NOT NULL,
                source_timestamp TEXT,
                evidence_tier TEXT NOT NULL,
                confidence REAL NOT NULL,
                supersedes_document_id TEXT,
                request_json TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
                UNIQUE(source_id, version)
             );
             CREATE INDEX IF NOT EXISTS idx_cognitive_documents_source
                ON cognitive_documents(source_id, created_at DESC);
             CREATE TABLE IF NOT EXISTS cognitive_chunks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                document_id TEXT NOT NULL REFERENCES cognitive_documents(document_id),
                chunk_index INTEGER NOT NULL,
                section TEXT NOT NULL,
                content TEXT NOT NULL,
                UNIQUE(document_id, chunk_index)
             );
             CREATE TABLE IF NOT EXISTS cognitive_terms (
                chunk_id INTEGER NOT NULL REFERENCES cognitive_chunks(id),
                term TEXT NOT NULL,
                frequency INTEGER NOT NULL,
                PRIMARY KEY(chunk_id, term)
             );
             CREATE INDEX IF NOT EXISTS idx_cognitive_terms_lookup
                ON cognitive_terms(term, chunk_id);
             CREATE TABLE IF NOT EXISTS cognitive_experiences (
                experience_id TEXT PRIMARY KEY,
                task_family TEXT NOT NULL,
                skill_id TEXT,
                skill_version TEXT,
                outcome TEXT NOT NULL,
                evaluator_type TEXT NOT NULL,
                evaluator_signal_id TEXT NOT NULL,
                evidence_reference TEXT,
                input_json TEXT NOT NULL,
                reflection TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
             );
             CREATE INDEX IF NOT EXISTS idx_cognitive_experience_skill
                ON cognitive_experiences(skill_id, skill_version, outcome);
             CREATE INDEX IF NOT EXISTS idx_cognitive_experience_family
                ON cognitive_experiences(task_family, created_at DESC);",
        )?;
        Ok(engine)
    }

    fn connect(&self) -> rusqlite::Result<Connection> {
        let db = Connection::open(&self.path)?;
        db.busy_timeout(Duration::from_secs(10))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        Ok(db)
    }

    pub fn ingest(&self, document: KnowledgeDocument) -> Result<KnowledgeIngestResult, String> {
        validate_document(&document)?;
        let encoded_document =
            serde_json::to_string(&document).map_err(|_| "invalid_knowledge_document")?;
        let mut db = self.connect().map_err(storage_error)?;
        let db_tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage_error)?;

        if let Some((old_hash, chunk_count)) = db_tx
            .query_row(
                "SELECT request_json,(SELECT COUNT(*) FROM cognitive_chunks c WHERE c.document_id=d.document_id)
                 FROM cognitive_documents d WHERE document_id=?1",
                [&document.document_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()
            .map_err(storage_error)?
        {
            if old_hash != encoded_document {
                return Err("knowledge_document_id_conflict".into());
            }
            return Ok(KnowledgeIngestResult {
                document_id: document.document_id,
                source_id: document.source_id,
                version: document.version,
                chunks: chunk_count as usize,
                replayed: true,
                supersedes_document_id: document.supersedes_document_id,
            });
        }

        if db_tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM cognitive_documents WHERE source_id=?1 AND version=?2)",
                params![document.source_id, document.version],
                |row| row.get::<_, bool>(0),
            )
            .map_err(storage_error)?
        {
            return Err("knowledge_source_version_conflict".into());
        }

        if let Some(previous_id) = &document.supersedes_document_id {
            let previous_source = db_tx
                .query_row(
                    "SELECT source_id FROM cognitive_documents WHERE document_id=?1",
                    [previous_id],
                    |row| row.get::<_, String>(0),
                )
                .optional()
                .map_err(storage_error)?
                .ok_or("superseded_knowledge_document_not_found")?;
            if previous_source != document.source_id {
                return Err("superseded_knowledge_source_mismatch".into());
            }
            let already_superseded = db_tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM cognitive_documents WHERE supersedes_document_id=?1)",
                    [previous_id],
                    |row| row.get::<_, bool>(0),
                )
                .map_err(storage_error)?;
            if already_superseded {
                return Err("knowledge_document_already_superseded".into());
            }
        }

        let existing_bytes = db_tx
            .query_row(
                "SELECT COALESCE(SUM(length(CAST(request_json AS BLOB))),0) FROM cognitive_documents",
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_err(storage_error)?;
        if existing_bytes.saturating_add(document.content.len() as i64) > MAX_TOTAL_KNOWLEDGE_BYTES
        {
            return Err("knowledge_storage_limit_reached".into());
        }

        let chunks = split_document(&document.title, &document.content);
        db_tx
            .execute(
                "INSERT INTO cognitive_documents(
                    document_id,source_id,version,title,source_uri,source_timestamp,
                    evidence_tier,confidence,supersedes_document_id,request_json,content
                 ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                params![
                    document.document_id,
                    document.source_id,
                    document.version,
                    document.title,
                    document.source_uri,
                    document.source_timestamp,
                    document.evidence_tier,
                    document.confidence,
                    document.supersedes_document_id,
                    encoded_document,
                    document.content
                ],
            )
            .map_err(storage_error)?;

        for (index, (section, text)) in chunks.iter().enumerate() {
            db_tx
                .execute(
                    "INSERT INTO cognitive_chunks(document_id,chunk_index,section,content)
                     VALUES(?1,?2,?3,?4)",
                    params![document.document_id, index as i64, section, text],
                )
                .map_err(storage_error)?;
            let chunk_id = db_tx.last_insert_rowid();
            let indexed_text = format!("{} {} {}", document.title, section, text);
            for (term, frequency) in term_frequencies(&indexed_text) {
                db_tx
                    .execute(
                        "INSERT INTO cognitive_terms(chunk_id,term,frequency) VALUES(?1,?2,?3)",
                        params![chunk_id, term, frequency as i64],
                    )
                    .map_err(storage_error)?;
            }
        }
        db_tx.commit().map_err(storage_error)?;

        Ok(KnowledgeIngestResult {
            document_id: document.document_id,
            source_id: document.source_id,
            version: document.version,
            chunks: chunks.len(),
            replayed: false,
            supersedes_document_id: document.supersedes_document_id,
        })
    }

    pub fn recall(&self, query: &str, limit: usize) -> Result<CognitiveContext, String> {
        validate_query(query, limit)?;
        let knowledge = self.retrieve_knowledge(query, limit.min(10))?;
        let all_skill_candidates = self.retrieve_skills(query, MAX_SKILL_VERSIONS as usize)?;
        let experiences = self.retrieve_experiences(query, 5)?;
        let enabled_candidates = all_skill_candidates
            .iter()
            .filter(|candidate| candidate.enabled)
            .collect::<Vec<_>>();
        let (route, route_reason, recommended_skill, skill_margin) =
            match enabled_candidates.first() {
                Some(best) if best.lexical_relevance >= 0.5 => {
                    let margin = enabled_candidates
                        .get(1)
                        .map(|next| best.adjusted_relevance - next.adjusted_relevance)
                        .unwrap_or(best.adjusted_relevance);
                    if margin >= 0.15 {
                        (
                            "fast_path_candidate",
                            "one enabled Skill matches the goal with a clear retrieval margin",
                            Some(SkillVersionRef {
                                skill_id: best.skill_id.clone(),
                                version: best.version.clone(),
                            }),
                            margin,
                        )
                    } else {
                        (
                            "deliberate_review",
                            "Skill matches are ambiguous; compare retrieved evidence before acting",
                            None,
                            margin,
                        )
                    }
                }
                Some(_) => (
                    "deliberate_review",
                    "no Skill met the deterministic relevance threshold",
                    None,
                    0.0,
                ),
                None if !all_skill_candidates.is_empty() => (
                    "deliberate_review",
                    "matching Skill metadata is available but its version is disabled",
                    None,
                    0.0,
                ),
                None => (
                    "no_match",
                    "no enabled Skill matched; use retrieved knowledge or abstain",
                    None,
                    0.0,
                ),
            };
        let candidate_limit = limit.min(10);
        let mut skill_candidates = all_skill_candidates
            .iter()
            .take(candidate_limit)
            .cloned()
            .collect::<Vec<_>>();
        if let Some(recommended) = &recommended_skill {
            if !skill_candidates.iter().any(|candidate| {
                candidate.skill_id == recommended.skill_id
                    && candidate.version == recommended.version
            }) {
                if let Some(candidate) = all_skill_candidates.iter().find(|candidate| {
                    candidate.skill_id == recommended.skill_id
                        && candidate.version == recommended.version
                }) {
                    if skill_candidates.len() == candidate_limit {
                        skill_candidates.pop();
                    }
                    skill_candidates.push(candidate.clone());
                }
            }
        }

        Ok(CognitiveContext {
            query: query.to_owned(),
            route,
            route_reason,
            recommended_skill,
            skill_margin,
            knowledge,
            experiences,
            skill_candidates,
            action_taken: false,
            authority: "context assembly only; no Skill executed and no financial action authorized",
        })
    }

    fn retrieve_knowledge(&self, query: &str, limit: usize) -> Result<Vec<KnowledgeChunk>, String> {
        let terms = tokenize(query);
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["?"; terms.len()].join(",");
        let sql = format!(
            "WITH candidates AS (
                 SELECT c.id,COUNT(DISTINCT t.term) AS matched_terms,MAX(d.created_at) AS newest
                 FROM cognitive_terms t
                 JOIN cognitive_chunks c ON c.id=t.chunk_id
                 JOIN cognitive_documents d ON d.document_id=c.document_id
                 WHERE t.term IN ({placeholders})
                   AND NOT EXISTS (
                       SELECT 1 FROM cognitive_documents newer
                       WHERE newer.supersedes_document_id=d.document_id
                   )
                 GROUP BY c.id
                 ORDER BY matched_terms DESC,newest DESC,c.id DESC
                 LIMIT 500
             )
             SELECT c.id,d.document_id,d.source_id,d.version,d.title,d.source_uri,
                    d.source_timestamp,d.created_at,d.evidence_tier,d.confidence,
                    c.chunk_index,c.section,c.content,t.term,t.frequency
             FROM candidates ranked
             JOIN cognitive_chunks c ON c.id=ranked.id
             JOIN cognitive_documents d ON d.document_id=c.document_id
             JOIN cognitive_terms t ON t.chunk_id=c.id AND t.term IN ({placeholders})
             WHERE NOT EXISTS (
                 SELECT 1 FROM cognitive_documents newer
                 WHERE newer.supersedes_document_id=d.document_id
             )"
        );
        let db = self.connect().map_err(storage_error)?;
        let mut statement = db.prepare(&sql).map_err(storage_error)?;
        let mut bind_terms = terms.clone();
        bind_terms.extend(terms.iter().cloned());
        let rows = statement
            .query_map(params_from_iter(bind_terms.iter()), |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    KnowledgeChunk {
                        document_id: row.get(1)?,
                        source_id: row.get(2)?,
                        version: row.get(3)?,
                        title: row.get(4)?,
                        source_uri: row.get(5)?,
                        source_timestamp: row.get(6)?,
                        ingested_at: row.get(7)?,
                        evidence_tier: row.get(8)?,
                        source_confidence: row.get(9)?,
                        chunk_index: row.get::<_, i64>(10)? as usize,
                        section: row.get(11)?,
                        text: row.get(12)?,
                        relevance: 0.0,
                    },
                    row.get::<_, String>(13)?,
                    row.get::<_, i64>(14)? as usize,
                ))
            })
            .map_err(storage_error)?;

        let mut candidates: HashMap<i64, (KnowledgeChunk, HashMap<String, usize>)> = HashMap::new();
        for row in rows {
            let (id, chunk, term, frequency) = row.map_err(storage_error)?;
            let entry = candidates
                .entry(id)
                .or_insert_with(|| (chunk, HashMap::new()));
            entry.1.insert(term, frequency);
        }
        let mut ranked = candidates
            .into_values()
            .map(|(mut chunk, frequencies)| {
                chunk.relevance = lexical_score(&terms, &frequencies, &chunk.title);
                chunk
            })
            .collect::<Vec<_>>();
        ranked.sort_by(|a, b| {
            b.relevance
                .total_cmp(&a.relevance)
                .then_with(|| a.document_id.cmp(&b.document_id))
                .then_with(|| a.chunk_index.cmp(&b.chunk_index))
        });
        ranked.truncate(limit);
        Ok(ranked)
    }

    fn retrieve_skills(&self, query: &str, limit: usize) -> Result<Vec<SkillCandidate>, String> {
        let terms = tokenize(query);
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let db = self.connect().map_err(storage_error)?;
        let mut statement = db
            .prepare("SELECT manifest_json,enabled FROM skills ORDER BY skill_id,version LIMIT ?1")
            .map_err(storage_error)?;
        let manifests = statement
            .query_map([MAX_SKILL_VERSIONS], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
            })
            .map_err(storage_error)?;
        let mut candidates = Vec::new();
        for row in manifests {
            let (raw, enabled) = row.map_err(storage_error)?;
            let manifest: SkillManifest =
                serde_json::from_str(&raw).map_err(|_| "invalid_skill_manifest")?;
            let searchable = format!(
                "{} {} {} {}",
                manifest.name, manifest.description, manifest.id, manifest.handler
            );
            let lexical_relevance =
                lexical_score(&terms, &term_frequencies(&searchable), &manifest.name);
            if lexical_relevance <= 0.0 {
                continue;
            }
            let (successes, failures): (i64, i64) = db
                .query_row(
                    "SELECT COALESCE(SUM(outcome='success'),0),COALESCE(SUM(outcome='failure'),0)
                     FROM cognitive_experiences
                     WHERE skill_id=?1 AND skill_version=?2",
                    params![manifest.id, manifest.version],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .map_err(storage_error)?;
            let evaluated = successes + failures;
            let smoothed_reported_success_rate =
                (successes as f64 + 1.0) / (evaluated as f64 + 2.0);
            let adjusted_relevance =
                lexical_relevance * (0.65 + 0.35 * smoothed_reported_success_rate);
            candidates.push(SkillCandidate {
                skill_id: manifest.id,
                version: manifest.version,
                name: manifest.name,
                description: manifest.description,
                handler: manifest.handler,
                permissions: manifest.permissions,
                input_schema: manifest.input_schema,
                output_schema: manifest.output_schema,
                timeout_ms: manifest.timeout_ms,
                max_input_bytes: manifest.max_input_bytes,
                max_output_bytes: manifest.max_output_bytes,
                enabled,
                lexical_relevance,
                signal_linked_outcomes: evaluated as usize,
                smoothed_reported_success_rate,
                adjusted_relevance,
            });
        }
        candidates.sort_by(|a, b| {
            b.adjusted_relevance
                .total_cmp(&a.adjusted_relevance)
                .then_with(|| a.skill_id.cmp(&b.skill_id))
                .then_with(|| a.version.cmp(&b.version))
        });
        candidates.truncate(limit);
        Ok(candidates)
    }

    fn retrieve_experiences(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<ExperienceRecord>, String> {
        let terms = tokenize(query);
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let db = self.connect().map_err(storage_error)?;
        let mut statement = db
            .prepare(
                "SELECT experience_id,task_family,skill_id,skill_version,outcome,evaluator_type,
                        evaluator_signal_id,evidence_reference,reflection,created_at
                 FROM cognitive_experiences ORDER BY created_at DESC LIMIT 500",
            )
            .map_err(storage_error)?;
        let rows = statement
            .query_map([], |row| {
                let task_family = row.get::<_, String>(1)?;
                let outcome = row.get::<_, String>(4)?;
                let skill_id = row.get::<_, Option<String>>(2)?;
                let reflection = reflection_for(&task_family, skill_id.as_deref(), &outcome);
                Ok(ExperienceRecord {
                    experience_id: row.get(0)?,
                    task_family,
                    skill_id,
                    skill_version: row.get(3)?,
                    outcome,
                    evaluator_type: row.get(5)?,
                    evaluator_signal_id: row.get(6)?,
                    evidence_reference: row.get(7)?,
                    reflection,
                    created_at: row.get(9)?,
                    replayed: false,
                })
            })
            .map_err(storage_error)?;
        let mut ranked = Vec::new();
        for row in rows {
            let record = row.map_err(storage_error)?;
            let score = lexical_score(
                &terms,
                &term_frequencies(&format!(
                    "{} {} {}",
                    record.task_family,
                    record.skill_id.as_deref().unwrap_or_default(),
                    record.reflection
                )),
                &record.task_family,
            );
            if score > 0.0 {
                ranked.push((score, record));
            }
        }
        ranked.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then_with(|| b.1.created_at.cmp(&a.1.created_at))
        });
        Ok(ranked
            .into_iter()
            .take(limit)
            .map(|(_, record)| record)
            .collect())
    }

    pub fn record_experience(&self, input: ExperienceInput) -> Result<ExperienceRecord, String> {
        validate_experience(&input)?;
        let encoded = serde_json::to_string(&input).map_err(|_| "invalid_experience")?;
        let reflection = reflection_for(
            &input.task_family,
            input.skill_id.as_deref(),
            &input.outcome,
        );
        let mut db = self.connect().map_err(storage_error)?;
        let db_tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage_error)?;

        if let Some((old_hash, created_at)) = db_tx
            .query_row(
                "SELECT input_json,created_at FROM cognitive_experiences WHERE experience_id=?1",
                [&input.experience_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(storage_error)?
        {
            if old_hash != encoded {
                return Err("experience_id_conflict".into());
            }
            return Ok(ExperienceRecord {
                experience_id: input.experience_id,
                task_family: input.task_family,
                skill_id: input.skill_id,
                skill_version: input.skill_version,
                outcome: input.outcome,
                evaluator_type: input.evaluator_type,
                evaluator_signal_id: input.evaluator_signal_id,
                evidence_reference: input.evidence_reference,
                reflection,
                created_at,
                replayed: true,
            });
        }

        if input.skill_id.is_some() {
            let exists = db_tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM skills WHERE skill_id=?1 AND version=?2)",
                    params![input.skill_id, input.skill_version],
                    |row| row.get::<_, bool>(0),
                )
                .map_err(storage_error)?;
            if !exists {
                return Err("experience_skill_version_not_found".into());
            }
        }
        let (experience_count, experience_bytes): (i64, i64) = db_tx
            .query_row(
                "SELECT COUNT(*),COALESCE(SUM(
                    length(input_json)+length(reflection)+length(task_family)+length(evaluator_signal_id)+
                    COALESCE(length(evidence_reference),0)+COALESCE(length(skill_id),0)
                 ),0)
                 FROM cognitive_experiences",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(storage_error)?;
        if experience_count >= MAX_EXPERIENCES
            || experience_bytes + encoded.len() as i64 > MAX_EXPERIENCE_BYTES
        {
            return Err("experience_storage_limit_reached".into());
        }

        db_tx
            .execute(
                "INSERT INTO cognitive_experiences(
                experience_id,task_family,skill_id,skill_version,outcome,evaluator_type,
                evaluator_signal_id,evidence_reference,input_json,reflection
             ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                params![
                    input.experience_id,
                    input.task_family,
                    input.skill_id,
                    input.skill_version,
                    input.outcome,
                    input.evaluator_type,
                    input.evaluator_signal_id,
                    input.evidence_reference,
                    encoded,
                    reflection
                ],
            )
            .map_err(storage_error)?;
        let created_at = db_tx
            .query_row(
                "SELECT created_at FROM cognitive_experiences WHERE experience_id=?1",
                [&input.experience_id],
                |row| row.get::<_, String>(0),
            )
            .map_err(storage_error)?;
        db_tx.commit().map_err(storage_error)?;
        Ok(ExperienceRecord {
            experience_id: input.experience_id,
            task_family: input.task_family,
            skill_id: input.skill_id,
            skill_version: input.skill_version,
            outcome: input.outcome,
            evaluator_type: input.evaluator_type,
            evaluator_signal_id: input.evaluator_signal_id,
            evidence_reference: input.evidence_reference,
            reflection,
            created_at,
            replayed: false,
        })
    }

    pub fn metrics(&self) -> Result<CognitionMetrics, String> {
        let db = self.connect().map_err(storage_error)?;
        let (knowledge_documents, knowledge_bytes): (i64, i64) = db
            .query_row(
                "SELECT COUNT(*),COALESCE(SUM(length(CAST(request_json AS BLOB))),0) FROM cognitive_documents",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(storage_error)?;
        let active_knowledge_documents = db
            .query_row(
                "SELECT COUNT(*) FROM cognitive_documents d WHERE NOT EXISTS (
                    SELECT 1 FROM cognitive_documents newer WHERE newer.supersedes_document_id=d.document_id
                 )",
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_err(storage_error)?;
        let knowledge_chunks = db
            .query_row("SELECT COUNT(*) FROM cognitive_chunks", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(storage_error)?;
        let (
            signal_linked_experiences,
            reported_successes,
            reported_failures,
            reported_abstentions,
        ): (i64, i64, i64, i64) = db
            .query_row(
                "SELECT COUNT(*),COALESCE(SUM(outcome='success'),0),
                        COALESCE(SUM(outcome='failure'),0),COALESCE(SUM(outcome='abstain'),0)
                 FROM cognitive_experiences",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(storage_error)?;
        let (registered_skill_versions, enabled_skill_versions): (i64, i64) = db
            .query_row(
                "SELECT COUNT(*),COALESCE(SUM(enabled),0) FROM skills",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(storage_error)?;
        Ok(CognitionMetrics {
            knowledge_documents,
            active_knowledge_documents,
            knowledge_chunks,
            knowledge_bytes,
            signal_linked_experiences,
            reported_successes,
            reported_failures,
            reported_abstentions,
            registered_skill_versions,
            enabled_skill_versions,
            financial_outcome_learning: "disabled until outcomes are reconciled from an authoritative ledger",
        })
    }
}

fn validate_document(document: &KnowledgeDocument) -> Result<(), String> {
    if !valid_identifier(&document.document_id, 100)
        || !valid_identifier(&document.source_id, 100)
        || !valid_identifier(&document.version, 40)
    {
        return Err("invalid_knowledge_identity".into());
    }
    if document.title.trim().is_empty()
        || document.title.len() > 200
        || document.source_uri.trim().is_empty()
        || document.source_uri.len() > 500
        || document.content.trim().is_empty()
        || document.content.len() > MAX_DOCUMENT_BYTES
        || document.evidence_tier.len() > 40
        || !matches!(
            document.evidence_tier.as_str(),
            "primary" | "official" | "peer_reviewed" | "secondary" | "internal" | "unverified"
        )
        || !document.confidence.is_finite()
        || !(0.0..=1.0).contains(&document.confidence)
        || document
            .source_timestamp
            .as_ref()
            .is_some_and(|value| value.len() > 64)
        || document
            .supersedes_document_id
            .as_ref()
            .is_some_and(|value| !valid_identifier(value, 100))
    {
        return Err("invalid_knowledge_document".into());
    }
    let metadata = format!(
        "{} {} {} {}",
        document.title,
        document.source_uri,
        document.source_timestamp.as_deref().unwrap_or_default(),
        document
            .supersedes_document_id
            .as_deref()
            .unwrap_or_default()
    );
    if contains_stellar_secret(&document.content) || contains_stellar_secret(&metadata) {
        return Err("signing_secret_material_rejected".into());
    }
    Ok(())
}

fn validate_experience(input: &ExperienceInput) -> Result<(), String> {
    if !valid_identifier(&input.experience_id, 100)
        || !valid_identifier(&input.task_family, 100)
        || input.evaluator_signal_id.trim().is_empty()
        || input.evaluator_signal_id.len() > 160
        || input
            .evidence_reference
            .as_ref()
            .is_some_and(|reference| reference.trim().is_empty() || reference.len() > 200)
        || !matches!(input.outcome.as_str(), "success" | "failure" | "abstain")
        || !matches!(
            input.evaluator_type.as_str(),
            "deterministic_test" | "human_verified" | "system_observation"
        )
    {
        return Err("invalid_or_ungrounded_experience".into());
    }
    if contains_stellar_secret(&input.evaluator_signal_id)
        || input
            .evidence_reference
            .as_deref()
            .is_some_and(contains_stellar_secret)
    {
        return Err("signing_secret_material_rejected".into());
    }
    if input
        .task_family
        .to_ascii_lowercase()
        .starts_with("finance.")
        || input
            .skill_id
            .as_deref()
            .is_some_and(|skill_id| skill_id.to_ascii_lowercase().starts_with("finance."))
    {
        return Err("financial_learning_requires_reconciled_realized_outcomes".into());
    }
    match (&input.skill_id, &input.skill_version) {
        (Some(id), Some(version)) if valid_identifier(id, 80) && valid_identifier(version, 40) => {}
        (None, None) => {}
        _ => return Err("invalid_experience_skill_reference".into()),
    }
    Ok(())
}

fn validate_query(query: &str, limit: usize) -> Result<(), String> {
    if query.trim().is_empty()
        || query.len() > MAX_QUERY_BYTES
        || !(1..=MAX_RETRIEVAL_LIMIT).contains(&limit)
    {
        return Err("invalid_retrieval_query".into());
    }
    Ok(())
}

fn valid_identifier(value: &str, max_len: usize) -> bool {
    !value.is_empty()
        && value.len() <= max_len
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
}

fn split_document(title: &str, content: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut section = title.to_owned();
    let mut paragraph = String::new();
    let normalized = content.replace("\r\n", "\n").replace('\r', "\n");
    let flush = |section: &str, paragraph: &mut String, output: &mut Vec<(String, String)>| {
        let value = paragraph.trim();
        if !value.is_empty() {
            let mut start = 0;
            while start < value.len() {
                let mut end = (start + MAX_CHUNK_BYTES).min(value.len());
                while !value.is_char_boundary(end) {
                    end -= 1;
                }
                let chunk = value[start..end].trim();
                if !chunk.is_empty() {
                    output.push((section.to_owned(), chunk.to_owned()));
                }
                start = end;
            }
        }
        paragraph.clear();
    };
    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            flush(&section, &mut paragraph, &mut result);
            let heading = trimmed.trim_start_matches('#').trim();
            if !heading.is_empty() {
                section = heading.chars().take(120).collect();
            }
        } else if trimmed.is_empty() {
            flush(&section, &mut paragraph, &mut result);
        } else {
            if !paragraph.is_empty() {
                paragraph.push('\n');
            }
            paragraph.push_str(line);
            if paragraph.len() >= MAX_CHUNK_BYTES {
                flush(&section, &mut paragraph, &mut result);
            }
        }
    }
    flush(&section, &mut paragraph, &mut result);
    if result.is_empty() {
        result.push((title.to_owned(), content.trim().to_owned()));
    }
    result
}

fn raw_tokens(value: &str) -> Vec<String> {
    const STOP_WORDS: &[&str] = &[
        "a", "an", "and", "are", "as", "at", "be", "by", "for", "from", "in", "is", "it", "of",
        "on", "or", "that", "the", "this", "to", "was", "were", "with",
    ];
    let mut terms = Vec::new();
    let mut current = String::new();
    let flush = |current: &mut String, terms: &mut Vec<String>| {
        if current.len() > 1 && current.len() <= 64 && !STOP_WORDS.contains(&current.as_str()) {
            terms.push(current.clone());
        }
        current.clear();
    };
    for character in value.chars() {
        if character.is_alphanumeric() {
            current.extend(character.to_lowercase());
        } else {
            flush(&mut current, &mut terms);
        }
    }
    flush(&mut current, &mut terms);
    terms
}

fn tokenize(value: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    raw_tokens(value)
        .into_iter()
        .filter(|term| seen.insert(term.clone()))
        .take(MAX_QUERY_TERMS)
        .collect()
}

fn term_frequencies(value: &str) -> HashMap<String, usize> {
    let mut frequencies = HashMap::new();
    for term in raw_tokens(value) {
        *frequencies.entry(term).or_insert(0) += 1;
    }
    frequencies
}

fn lexical_score(query_terms: &[String], frequencies: &HashMap<String, usize>, title: &str) -> f64 {
    if query_terms.is_empty() {
        return 0.0;
    }
    let title_terms = tokenize(title).into_iter().collect::<HashSet<_>>();
    let mut covered = 0.0;
    let mut frequency_bonus = 0.0;
    let mut title_bonus = 0.0;
    for term in query_terms {
        if let Some(frequency) = frequencies.get(term) {
            covered += 1.0;
            frequency_bonus += (frequency.saturating_sub(1).min(2) as f64) / 2.0;
        }
        if title_terms.contains(term) {
            title_bonus += 1.0;
        }
    }
    let denominator = query_terms.len() as f64;
    ((0.75 * covered + 0.10 * frequency_bonus + 0.15 * title_bonus) / denominator).min(1.0)
}

fn reflection_for(task_family: &str, skill_id: Option<&str>, outcome: &str) -> String {
    let capability = skill_id.unwrap_or("unassigned capability");
    match outcome {
        "success" => format!(
            "Caller-reported success linked to an external evaluator signal for task family {task_family} using {capability}; treat as one observation, not a general guarantee."
        ),
        "failure" => format!(
            "Caller-reported failure linked to an external evaluator signal for task family {task_family} using {capability}; require a fresh precondition check before reusing this route."
        ),
        _ => format!(
            "Caller-reported abstention linked to an external evaluator signal for task family {task_family} using {capability}; retain the safe-stop outcome without counting it as success or failure."
        ),
    }
}

fn contains_stellar_secret(content: &str) -> bool {
    content
        .split(|character: char| !character.is_ascii_alphanumeric())
        .any(|token| {
            token.len() == 56
                && token.starts_with('S')
                && token
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || (b'2'..=b'7').contains(&byte))
        })
}

fn storage_error(error: rusqlite::Error) -> String {
    format!("storage:{error}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skills::SkillEngine;

    fn document(id: &str, source: &str, title: &str, content: &str) -> KnowledgeDocument {
        KnowledgeDocument {
            document_id: id.into(),
            source_id: source.into(),
            version: "1".into(),
            title: title.into(),
            source_uri: format!("https://example.test/{source}"),
            source_timestamp: Some("2026-01-01T00:00:00Z".into()),
            evidence_tier: "primary".into(),
            confidence: 0.9,
            supersedes_document_id: None,
            content: content.into(),
        }
    }

    fn skill(id: &str, name: &str, description: &str) -> SkillManifest {
        SkillManifest {
            id: id.into(),
            version: "1.0.0".into(),
            name: name.into(),
            description: description.into(),
            handler: "core.ping".into(),
            permissions: vec!["core.read".into()],
            input_schema: serde_json::json!({"type":"object"}),
            output_schema: serde_json::json!({"type":"object"}),
            timeout_ms: 500,
            max_input_bytes: 1024,
            max_output_bytes: 1024,
        }
    }

    fn experience(id: &str, skill_id: &str, outcome: &str) -> ExperienceInput {
        ExperienceInput {
            experience_id: id.into(),
            task_family: "research.asset_review".into(),
            skill_id: Some(skill_id.into()),
            skill_version: Some("1.0.0".into()),
            outcome: outcome.into(),
            evaluator_type: "deterministic_test".into(),
            evaluator_signal_id: format!("ci:{id}"),
            evidence_reference: Some(format!("test-run:{id}")),
        }
    }

    #[test]
    fn knowledge_is_versioned_idempotent_and_retrieved_with_provenance() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vesper.db");
        let engine = CognitionEngine::new(path.clone()).unwrap();
        let _skills = SkillEngine::new(path).unwrap();
        let first = document(
            "doc.v1",
            "source.manual",
            "Risk gate",
            "A deterministic risk gate blocks stale market data before any action.",
        );
        assert!(!engine.ingest(first.clone()).unwrap().replayed);
        assert!(engine.ingest(first.clone()).unwrap().replayed);
        let mut conflicting = first.clone();
        conflicting.title = "Changed title under immutable ID".into();
        assert_eq!(
            engine.ingest(conflicting).unwrap_err(),
            "knowledge_document_id_conflict"
        );
        let context = engine.recall("stale market data risk gate", 5).unwrap();
        assert_eq!(context.knowledge.len(), 1);
        assert_eq!(context.knowledge[0].source_id, "source.manual");
        assert_eq!(context.knowledge[0].evidence_tier, "primary");
        assert!(context.knowledge[0].relevance >= 0.75);

        let mut second = document(
            "doc.v2",
            "source.manual",
            "Risk gate update",
            "The revised risk gate also blocks incomplete portfolio evidence.",
        );
        second.version = "2".into();
        second.supersedes_document_id = Some("doc.v1".into());
        engine.ingest(second).unwrap();
        let old_context = engine.recall("stale market data", 5).unwrap();
        assert!(old_context.knowledge.is_empty());
        let new_context = engine.recall("incomplete portfolio evidence", 5).unwrap();
        assert_eq!(new_context.knowledge[0].document_id, "doc.v2");
        assert_eq!(engine.metrics().unwrap().active_knowledge_documents, 1);
    }

    #[test]
    fn documents_reject_secret_material_and_unbounded_input() {
        let mut private = document("doc.secret", "source.secret", "Secret", "sample");
        private.content = format!("signer value S{}", "A".repeat(55));
        assert_eq!(
            validate_document(&private).unwrap_err(),
            "signing_secret_material_rejected"
        );
        private.content = "x".repeat(MAX_DOCUMENT_BYTES + 1);
        assert_eq!(
            validate_document(&private).unwrap_err(),
            "invalid_knowledge_document"
        );
    }

    #[test]
    fn new_skill_metadata_is_retrievable_while_disabled_versions_stay_blocked() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vesper.db");
        let engine = CognitionEngine::new(path.clone()).unwrap();
        let skills = SkillEngine::new(path).unwrap();
        let manifest = skill(
            "stellar.asset",
            "Stellar asset review",
            "Review issuer, liquidity, and public ledger evidence",
        );
        skills.register(&manifest).unwrap();
        let context = engine.recall("review stellar issuer liquidity", 5).unwrap();
        assert_eq!(context.route, "deliberate_review");
        assert!(context.recommended_skill.is_none());
        assert_eq!(context.skill_candidates.len(), 1);
        assert!(!context.skill_candidates[0].enabled);
    }

    #[test]
    fn signal_linked_feedback_changes_skill_ranking_without_single_sample_certainty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vesper.db");
        let engine = CognitionEngine::new(path.clone()).unwrap();
        let skills = SkillEngine::new(path).unwrap();
        let first = skill(
            "research.asset",
            "Asset research",
            "Review asset issuer evidence and risk",
        );
        let second = skill(
            "research.risk",
            "Risk research",
            "Review asset risk and market evidence",
        );
        skills.register(&first).unwrap();
        skills.register(&second).unwrap();
        skills.set_enabled(&first.id, &first.version, true).unwrap();
        skills
            .set_enabled(&second.id, &second.version, true)
            .unwrap();
        let before = engine
            .recall("asset issuer evidence risk review", 10)
            .unwrap();
        assert_eq!(before.route, "deliberate_review");
        assert!(before.recommended_skill.is_none());

        for index in 0..5 {
            engine
                .record_experience(experience(
                    &format!("asset-success-{index}"),
                    "research.asset",
                    "success",
                ))
                .unwrap();
            engine
                .record_experience(experience(
                    &format!("risk-failure-{index}"),
                    "research.risk",
                    "failure",
                ))
                .unwrap();
        }
        let after = engine
            .recall("asset issuer evidence risk review", 10)
            .unwrap();
        assert_eq!(after.route, "fast_path_candidate");
        assert_eq!(
            after.recommended_skill,
            Some(SkillVersionRef {
                skill_id: "research.asset".into(),
                version: "1.0.0".into()
            })
        );
        assert!(after.skill_candidates[0].signal_linked_outcomes >= 5);
        assert!(after.skill_candidates[0].smoothed_reported_success_rate > 0.75);
    }

    #[test]
    fn outcome_requires_external_signal_and_finance_requires_ledger_reconciliation() {
        let mut input = experience("run-1", "research.asset", "success");
        input.evaluator_signal_id.clear();
        assert_eq!(
            validate_experience(&input).unwrap_err(),
            "invalid_or_ungrounded_experience"
        );
        input.evaluator_signal_id = "ci:run-1".into();
        input.task_family = "finance.strategy_review".into();
        assert_eq!(
            validate_experience(&input).unwrap_err(),
            "financial_learning_requires_reconciled_realized_outcomes"
        );
    }

    #[test]
    fn retrieval_benchmark_reports_top_one_precision_and_recall_latency() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vesper.db");
        let engine = CognitionEngine::new(path.clone()).unwrap();
        let _skills = SkillEngine::new(path).unwrap();
        let cases = [
            (
                "risk gate stale market data",
                "doc.risk",
                "Risk gate",
                "A deterministic risk gate blocks stale market data and drawdown breaches.",
            ),
            (
                "skill idempotency replay",
                "doc.skills",
                "Skill idempotency",
                "A Skill execution key returns a prior result on replay and rejects changed input.",
            ),
            (
                "knowledge provenance source",
                "doc.knowledge",
                "Knowledge provenance",
                "Every retrieved knowledge chunk carries source identity, timestamp, and evidence tier.",
            ),
            (
                "verified feedback learning",
                "doc.learning",
                "Verified feedback",
                "Learning updates require an external evaluator signal and preserve a rollback trail.",
            ),
        ];
        for (index, (_, id, title, content)) in cases.iter().enumerate() {
            engine
                .ingest(document(id, &format!("source.{index}"), title, content))
                .unwrap();
        }
        let started = std::time::Instant::now();
        let mut hits = 0usize;
        for (query, expected_id, _, _) in &cases {
            let context = engine.recall(query, 5).unwrap();
            if context
                .knowledge
                .first()
                .is_some_and(|item| item.document_id == *expected_id)
            {
                hits += 1;
            }
        }
        let elapsed_ms = started.elapsed().as_secs_f64() * 1_000.0;
        let precision_at_1 = hits as f64 / cases.len() as f64;
        let recall_at_5 = cases
            .iter()
            .filter(|(query, expected_id, _, _)| {
                engine
                    .recall(query, 5)
                    .unwrap()
                    .knowledge
                    .iter()
                    .any(|item| item.document_id == *expected_id)
            })
            .count() as f64
            / cases.len() as f64;
        eprintln!(
            "cognition_retrieval_benchmark precision_at_1={precision_at_1:.2} recall_at_5={recall_at_5:.2} four_query_latency_ms={elapsed_ms:.2}"
        );
        assert_eq!(precision_at_1, 1.0);
        assert_eq!(recall_at_5, 1.0);
    }
}
