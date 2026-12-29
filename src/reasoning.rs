//! Structured reasoning-record assessment.
//!
//! This module validates caller-supplied, machine-checkable artifacts. It does not
//! generate hidden chain-of-thought, fetch evidence, or authorize actions.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};

const MAX_SUBPROBLEMS: usize = 64;
const MAX_EVIDENCE: usize = 128;
const MAX_HYPOTHESES: usize = 16;
const MAX_CONTRADICTIONS: usize = 64;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReasoningInput {
    schema_version: String,
    task_id: String,
    question: String,
    risk_level: RiskLevel,
    subproblems: Vec<Subproblem>,
    evidence: Vec<Evidence>,
    hypotheses: Vec<Hypothesis>,
    contradictions: Vec<Contradiction>,
    proposed_conclusion: String,
    selected_hypothesis_id: Option<String>,
    calibration: Calibration,
    failure_modes: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum RiskLevel {
    Low,
    Moderate,
    High,
    Critical,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Subproblem {
    id: String,
    description: String,
    depends_on: Vec<String>,
    status: WorkStatus,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum WorkStatus {
    Open,
    Verified,
    Blocked,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    id: String,
    claim: String,
    source_id: String,
    source_uri: String,
    retrieved_at_ms: i64,
    event_at_ms: Option<i64>,
    tier: EvidenceTier,
    status: EvidenceStatus,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum EvidenceTier {
    Primary,
    Official,
    PeerReviewed,
    Secondary,
    Internal,
    Unverified,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum EvidenceStatus {
    Current,
    Stale,
    Unknown,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Hypothesis {
    id: String,
    statement: String,
    supporting_evidence_ids: Vec<String>,
    contrary_evidence_ids: Vec<String>,
    assumptions: Vec<String>,
    invalidation_conditions: Vec<String>,
    confidence: f64,
    independent_check: IndependentCheck,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct IndependentCheck {
    method: String,
    result: VerificationResult,
    evidence_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum VerificationResult {
    Supported,
    Contradicted,
    Inconclusive,
    NotAttempted,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Contradiction {
    id: String,
    description: String,
    evidence_ids: Vec<String>,
    resolution: ContradictionResolution,
    resolution_note: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum ContradictionResolution {
    Unresolved,
    Resolved,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Calibration {
    status: CalibrationStatus,
    scope: Option<String>,
    resolved_sample_count: Option<usize>,
    brier_score: Option<f64>,
    evidence_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum CalibrationStatus {
    Uncalibrated,
    OutOfSampleValidated,
}

#[derive(Debug, Serialize)]
struct Finding {
    code: &'static str,
    severity: &'static str,
    detail: String,
    references: Vec<String>,
}

pub fn assess(input: &Value) -> Result<Value, String> {
    let request: ReasoningInput = serde_json::from_value(input.clone())
        .map_err(|_| "invalid_reasoning_record".to_string())?;
    validate_shape(&request)?;
    let mut findings = Vec::new();
    let evidence: HashMap<&str, &Evidence> = request
        .evidence
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let mut referenced = HashSet::new();

    for hypothesis in &request.hypotheses {
        for id in hypothesis
            .supporting_evidence_ids
            .iter()
            .chain(&hypothesis.contrary_evidence_ids)
            .chain(&hypothesis.independent_check.evidence_ids)
        {
            referenced.insert(id.as_str());
        }
    }
    for contradiction in &request.contradictions {
        for id in &contradiction.evidence_ids {
            referenced.insert(id.as_str());
        }
    }
    for id in &request.calibration.evidence_ids {
        referenced.insert(id.as_str());
    }

    let mut hard_abstain = false;
    let mut review_required = false;
    for id in &referenced {
        let item = evidence
            .get(id)
            .ok_or_else(|| format!("unknown_evidence_reference:{id}"))?;
        match item.status {
            EvidenceStatus::Current => {}
            EvidenceStatus::Stale | EvidenceStatus::Unknown => {
                findings.push(Finding {
                    code: "evidence_not_current",
                    severity: if request.risk_level.is_high() {
                        "critical"
                    } else {
                        "warning"
                    },
                    detail: format!("Evidence {id} is {:?}.", item.status).to_lowercase(),
                    references: vec![(*id).to_string()],
                });
                if request.risk_level.is_high() {
                    hard_abstain = true;
                } else {
                    review_required = true;
                }
            }
        }
        if item.tier == EvidenceTier::Unverified {
            findings.push(Finding {
                code: "unverified_evidence",
                severity: if request.risk_level.is_high() {
                    "critical"
                } else {
                    "warning"
                },
                detail: format!("Evidence {id} is explicitly marked unverified."),
                references: vec![(*id).to_string()],
            });
            if request.risk_level.is_high() {
                hard_abstain = true;
            } else {
                review_required = true;
            }
        }
    }

    if request.risk_level.is_high() && request.subproblems.is_empty() {
        hard_abstain = true;
        findings.push(Finding {
            code: "decomposition_missing",
            severity: "critical",
            detail: "High-stakes reasoning requires an explicit decomposition.".into(),
            references: Vec::new(),
        });
    }

    if request
        .subproblems
        .iter()
        .any(|node| node.status == WorkStatus::Blocked)
    {
        hard_abstain = true;
        findings.push(Finding {
            code: "blocked_subproblem",
            severity: "critical",
            detail: "At least one required subproblem is blocked.".into(),
            references: request
                .subproblems
                .iter()
                .filter(|node| node.status == WorkStatus::Blocked)
                .map(|node| node.id.clone())
                .collect(),
        });
    } else if request
        .subproblems
        .iter()
        .any(|node| node.status == WorkStatus::Open)
    {
        review_required = true;
        findings.push(Finding {
            code: "open_subproblem",
            severity: "warning",
            detail: "At least one subproblem remains open.".into(),
            references: request
                .subproblems
                .iter()
                .filter(|node| node.status == WorkStatus::Open)
                .map(|node| node.id.clone())
                .collect(),
        });
    }

    let material_unresolved: Vec<String> = request
        .contradictions
        .iter()
        .filter(|item| item.resolution == ContradictionResolution::Unresolved)
        .map(|item| item.id.clone())
        .collect();
    if !material_unresolved.is_empty() {
        findings.push(Finding {
            code: "unresolved_contradiction",
            severity: if request.risk_level.is_high() {
                "critical"
            } else {
                "warning"
            },
            detail: "One or more reported contradictions remain unresolved.".into(),
            references: material_unresolved.clone(),
        });
        if request.risk_level.is_high() {
            hard_abstain = true;
        } else {
            review_required = true;
        }
    }

    if request.risk_level.is_high() && request.hypotheses.len() < 2 {
        hard_abstain = true;
        findings.push(Finding {
            code: "alternatives_missing",
            severity: "critical",
            detail: "High-stakes reasoning requires at least two competing hypotheses.".into(),
            references: request.hypotheses.iter().map(|h| h.id.clone()).collect(),
        });
    }

    for hypothesis in &request.hypotheses {
        if hypothesis.independent_check.result == VerificationResult::NotAttempted {
            findings.push(Finding {
                code: "independent_verification_missing",
                severity: if request.risk_level.is_high() {
                    "critical"
                } else {
                    "warning"
                },
                detail: format!(
                    "Hypothesis {} has no completed independent check.",
                    hypothesis.id
                ),
                references: vec![hypothesis.id.clone()],
            });
            if request.risk_level.is_high() {
                hard_abstain = true;
            } else {
                review_required = true;
            }
        }
        if hypothesis.independent_check.result == VerificationResult::Inconclusive
            && request.selected_hypothesis_id.as_deref() == Some(hypothesis.id.as_str())
        {
            findings.push(Finding {
                code: "selected_hypothesis_unresolved",
                severity: if request.risk_level.is_high() {
                    "critical"
                } else {
                    "warning"
                },
                detail: format!(
                    "The independent check for selected hypothesis {} was inconclusive.",
                    hypothesis.id
                ),
                references: vec![hypothesis.id.clone()],
            });
            if request.risk_level.is_high() {
                hard_abstain = true;
            } else {
                review_required = true;
            }
        }
        if hypothesis.independent_check.result == VerificationResult::Contradicted
            && request.selected_hypothesis_id.as_deref() == Some(hypothesis.id.as_str())
        {
            hard_abstain = true;
            findings.push(Finding {
                code: "selected_hypothesis_refuted",
                severity: "critical",
                detail: format!(
                    "Selected hypothesis {} was contradicted by its check.",
                    hypothesis.id
                ),
                references: vec![hypothesis.id.clone()],
            });
        }
    }

    let selected = request
        .selected_hypothesis_id
        .as_ref()
        .and_then(|id| request.hypotheses.iter().find(|h| &h.id == id));
    if let Some(hypothesis) = selected {
        if hypothesis.supporting_evidence_ids.is_empty() {
            hard_abstain = true;
            findings.push(Finding {
                code: "selected_hypothesis_ungrounded",
                severity: "critical",
                detail: "The selected hypothesis has no supporting evidence references.".into(),
                references: vec![hypothesis.id.clone()],
            });
        }
        if request.risk_level.is_high() && hypothesis.invalidation_conditions.is_empty() {
            hard_abstain = true;
            findings.push(Finding {
                code: "invalidation_conditions_missing",
                severity: "critical",
                detail: "High-stakes conclusions require explicit invalidation conditions.".into(),
                references: vec![hypothesis.id.clone()],
            });
        }
    } else {
        review_required = true;
        findings.push(Finding {
            code: "conclusion_not_linked_to_hypothesis",
            severity: "warning",
            detail: "The proposed conclusion is not linked to a selected hypothesis.".into(),
            references: Vec::new(),
        });
    }

    if request.risk_level.is_high() && request.failure_modes.is_empty() {
        hard_abstain = true;
        findings.push(Finding {
            code: "premortem_missing",
            severity: "critical",
            detail: "High-stakes records require at least one stated failure mode.".into(),
            references: Vec::new(),
        });
    }

    let calibration_attested =
        request.calibration.status == CalibrationStatus::OutOfSampleValidated;
    if calibration_attested {
        for id in &request.calibration.evidence_ids {
            if !evidence.contains_key(id.as_str()) {
                return Err(format!("unknown_calibration_evidence_reference:{id}"));
            }
        }
        findings.push(Finding {
            code: "calibration_is_caller_attested",
            severity: "info",
            detail: "Calibration metadata is a caller assertion; this handler does not recompute or independently validate it.".into(),
            references: request.calibration.evidence_ids.clone(),
        });
    }

    let review_status = if hard_abstain {
        "abstain"
    } else if review_required {
        "requires_review"
    } else {
        "accepted_for_review"
    };
    Ok(json!({
        "schema_version": "1.0.0",
        "skill": "reasoning.assess",
        "task_id": request.task_id,
        "review_status": review_status,
        "decision_authority": "analysis_only",
        "confidence_calibration": {
            "status": request.calibration.status,
            "caller_attested": calibration_attested,
            "scope": request.calibration.scope,
            "resolved_sample_count": request.calibration.resolved_sample_count,
            "brier_score": request.calibration.brier_score
        },
        "record": {
            "question": request.question,
            "risk_level": request.risk_level,
            "subproblems": request.subproblems,
            "evidence": request.evidence,
            "hypotheses": request.hypotheses,
            "contradictions": request.contradictions,
            "proposed_conclusion": request.proposed_conclusion,
            "selected_hypothesis_id": request.selected_hypothesis_id,
            "failure_modes": request.failure_modes
        },
        "findings": findings
    }))
}

impl RiskLevel {
    fn is_high(self) -> bool {
        matches!(self, Self::High | Self::Critical)
    }
}

fn validate_shape(request: &ReasoningInput) -> Result<(), String> {
    if request.schema_version != "1.0.0"
        || !valid_id(&request.task_id)
        || request.question.trim().is_empty()
        || request.question.len() > 4_000
        || request.proposed_conclusion.trim().is_empty()
        || request.proposed_conclusion.len() > 4_000
    {
        return Err("invalid_reasoning_record_metadata".into());
    }
    if request.subproblems.len() > MAX_SUBPROBLEMS
        || request.evidence.len() > MAX_EVIDENCE
        || request.hypotheses.is_empty()
        || request.hypotheses.len() > MAX_HYPOTHESES
        || request.contradictions.len() > MAX_CONTRADICTIONS
        || request
            .failure_modes
            .iter()
            .any(|s| s.trim().is_empty() || s.len() > 1_000)
    {
        return Err("reasoning_record_limit_exceeded".into());
    }
    let mut ids = HashSet::new();
    for node in &request.subproblems {
        if !valid_id(&node.id)
            || node.description.trim().is_empty()
            || node.description.len() > 1_000
            || !ids.insert(node.id.as_str())
        {
            return Err("invalid_or_duplicate_subproblem".into());
        }
    }
    validate_dag(&request.subproblems)?;
    let mut evidence_ids = HashSet::new();
    for item in &request.evidence {
        if !valid_id(&item.id)
            || item.claim.trim().is_empty()
            || item.claim.len() > 2_000
            || item.source_id.trim().is_empty()
            || item.source_id.len() > 200
            || item.source_uri.trim().is_empty()
            || item.source_uri.len() > 2_000
            || item.retrieved_at_ms < 0
            || item.event_at_ms.is_some_and(|t| t < 0)
            || !evidence_ids.insert(item.id.as_str())
        {
            return Err("invalid_or_duplicate_evidence".into());
        }
    }
    let mut hypothesis_ids = HashSet::new();
    for item in &request.hypotheses {
        if !valid_id(&item.id)
            || item.statement.trim().is_empty()
            || item.statement.len() > 2_000
            || !item.confidence.is_finite()
            || !(0.0..=1.0).contains(&item.confidence)
            || !hypothesis_ids.insert(item.id.as_str())
            || item
                .assumptions
                .iter()
                .any(|s| s.trim().is_empty() || s.len() > 1_000)
            || item
                .invalidation_conditions
                .iter()
                .any(|s| s.trim().is_empty() || s.len() > 1_000)
            || item.independent_check.method.len() > 1_000
        {
            return Err("invalid_or_duplicate_hypothesis".into());
        }
    }
    if request
        .selected_hypothesis_id
        .as_ref()
        .is_some_and(|id| !hypothesis_ids.contains(id.as_str()))
    {
        return Err("selected_hypothesis_not_found".into());
    }
    let mut contradiction_ids = HashSet::new();
    for item in &request.contradictions {
        if !valid_id(&item.id)
            || item.description.trim().is_empty()
            || item.description.len() > 2_000
            || item.resolution_note.len() > 2_000
            || (item.resolution == ContradictionResolution::Resolved
                && item.resolution_note.trim().is_empty())
            || !contradiction_ids.insert(item.id.as_str())
        {
            return Err("invalid_or_duplicate_contradiction".into());
        }
    }
    match request.calibration.status {
        CalibrationStatus::Uncalibrated => {}
        CalibrationStatus::OutOfSampleValidated => {
            if request
                .calibration
                .scope
                .as_deref()
                .is_none_or(str::is_empty)
                || request.calibration.resolved_sample_count.unwrap_or(0) == 0
                || request.calibration.evidence_ids.is_empty()
                || request
                    .calibration
                    .brier_score
                    .is_none_or(|score| !score.is_finite() || !(0.0..=1.0).contains(&score))
            {
                return Err("invalid_calibration_metadata".into());
            }
        }
    }
    if request
        .calibration
        .brier_score
        .is_some_and(|score| !score.is_finite() || !(0.0..=1.0).contains(&score))
    {
        return Err("invalid_calibration_metadata".into());
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

fn validate_dag(nodes: &[Subproblem]) -> Result<(), String> {
    let by_id: HashMap<&str, &Subproblem> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut indegree: HashMap<&str, usize> = nodes.iter().map(|n| (n.id.as_str(), 0)).collect();
    let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
    for node in nodes {
        let mut unique_deps = HashSet::new();
        for dependency in &node.depends_on {
            if !by_id.contains_key(dependency.as_str()) {
                return Err(format!("unknown_subproblem_dependency:{dependency}"));
            }
            if !unique_deps.insert(dependency.as_str()) {
                return Err("duplicate_subproblem_dependency".into());
            }
            *indegree.get_mut(node.id.as_str()).expect("validated node") += 1;
            children
                .entry(dependency.as_str())
                .or_default()
                .push(node.id.as_str());
        }
    }
    let mut ready: VecDeque<&str> = indegree
        .iter()
        .filter_map(|(id, count)| (*count == 0).then_some(*id))
        .collect();
    let mut visited = 0;
    while let Some(id) = ready.pop_front() {
        visited += 1;
        for child in children.get(id).into_iter().flatten() {
            let count = indegree.get_mut(child).expect("validated child");
            *count -= 1;
            if *count == 0 {
                ready.push_back(child);
            }
        }
    }
    if visited != nodes.len() {
        return Err("cyclic_subproblem_dependencies".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn record() -> Value {
        json!({
            "schema_version":"1.0.0",
            "task_id":"task-1",
            "question":"Should the proposed conclusion be accepted for review?",
            "risk_level":"high",
            "subproblems":[
                {"id":"p1","description":"Check source facts","depends_on":[],"status":"verified"},
                {"id":"p2","description":"Compare explanations","depends_on":["p1"],"status":"verified"}
            ],
            "evidence":[
                {"id":"e1","claim":"Primary source supports H1","source_id":"src-1","source_uri":"https://example.test/a","retrieved_at_ms":100,"event_at_ms":90,"tier":"primary","status":"current"},
                {"id":"e2","claim":"Independent source is consistent","source_id":"src-2","source_uri":"https://example.test/b","retrieved_at_ms":101,"event_at_ms":91,"tier":"official","status":"current"}
            ],
            "hypotheses":[
                {"id":"h1","statement":"H1 is plausible","supporting_evidence_ids":["e1"],"contrary_evidence_ids":[],"assumptions":["source coverage is complete"],"invalidation_conditions":["new primary evidence refutes H1"],"confidence":0.65,"independent_check":{"method":"factored source check","result":"supported","evidence_ids":["e2"]}},
                {"id":"h2","statement":"H2 is an alternative","supporting_evidence_ids":["e2"],"contrary_evidence_ids":["e1"],"assumptions":["source 2 is representative"],"invalidation_conditions":["source 2 is superseded"],"confidence":0.35,"independent_check":{"method":"independent source comparison","result":"inconclusive","evidence_ids":["e1","e2"]}}
            ],
            "contradictions":[],
            "proposed_conclusion":"H1 remains plausible subject to review.",
            "selected_hypothesis_id":"h1",
            "calibration":{"status":"uncalibrated","scope":null,"resolved_sample_count":null,"brier_score":null,"evidence_ids":[]},
            "failure_modes":["Source coverage could be incomplete."]
        })
    }

    #[test]
    fn complete_high_stakes_record_is_accepted_for_review_only() {
        let output = assess(&record()).unwrap();
        assert_eq!(output["review_status"], "accepted_for_review");
        assert_eq!(output["decision_authority"], "analysis_only");
        assert_eq!(output["confidence_calibration"]["caller_attested"], false);
    }

    #[test]
    fn high_stakes_single_hypothesis_abstains() {
        let mut input = record();
        input["hypotheses"].as_array_mut().unwrap().pop();
        assert_eq!(assess(&input).unwrap()["review_status"], "abstain");
    }

    #[test]
    fn unresolved_contradiction_abstains_for_high_stakes() {
        let mut input = record();
        input["contradictions"] = json!([{
            "id":"c1","description":"Sources disagree","evidence_ids":["e1","e2"],
            "resolution":"unresolved","resolution_note":""
        }]);
        assert_eq!(assess(&input).unwrap()["review_status"], "abstain");
    }

    #[test]
    fn stale_referenced_evidence_abstains_for_high_stakes() {
        let mut input = record();
        input["evidence"][0]["status"] = json!("stale");
        assert_eq!(assess(&input).unwrap()["review_status"], "abstain");
    }

    #[test]
    fn missing_independent_check_abstains_for_high_stakes() {
        let mut input = record();
        input["hypotheses"][0]["independent_check"]["result"] = json!("not_attempted");
        assert_eq!(assess(&input).unwrap()["review_status"], "abstain");
    }

    #[test]
    fn selected_hypothesis_with_inconclusive_check_abstains_for_high_stakes() {
        let mut input = record();
        input["hypotheses"][0]["independent_check"]["result"] = json!("inconclusive");
        assert_eq!(assess(&input).unwrap()["review_status"], "abstain");
    }

    #[test]
    fn high_stakes_record_requires_decomposition() {
        let mut input = record();
        input["subproblems"] = json!([]);
        assert_eq!(assess(&input).unwrap()["review_status"], "abstain");
    }

    #[test]
    fn unverified_evidence_abstains_for_high_stakes() {
        let mut input = record();
        input["evidence"][0]["tier"] = json!("unverified");
        assert_eq!(assess(&input).unwrap()["review_status"], "abstain");
    }

    #[test]
    fn dependency_cycle_is_rejected() {
        let mut input = record();
        input["subproblems"][0]["depends_on"] = json!(["p2"]);
        assert_eq!(
            assess(&input).unwrap_err(),
            "cyclic_subproblem_dependencies"
        );
    }

    #[test]
    fn unknown_evidence_reference_is_rejected() {
        let mut input = record();
        input["hypotheses"][0]["supporting_evidence_ids"] = json!(["missing"]);
        assert_eq!(
            assess(&input).unwrap_err(),
            "unknown_evidence_reference:missing"
        );
    }

    #[test]
    fn low_stakes_incomplete_record_routes_to_review() {
        let mut input = record();
        input["risk_level"] = json!("low");
        input["hypotheses"][0]["independent_check"]["result"] = json!("not_attempted");
        assert_eq!(assess(&input).unwrap()["review_status"], "requires_review");
    }

    #[test]
    fn hidden_chain_of_thought_field_is_rejected() {
        let mut input = record();
        input["hidden_chain_of_thought"] = json!("do not persist this");
        assert_eq!(assess(&input).unwrap_err(), "invalid_reasoning_record");
    }
}
