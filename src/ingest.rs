use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

use crate::error::{Result, TrialDbError};
use crate::models::{
    truncate_snippet, CheckpointRecord, FailureTraceRecord, RetiredHypothesisRecord, RunRecord,
};
use crate::store::{RegistryStore, StagedBatch};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Wu25CompletenessPolicy {
    /// Default fail-closed policy: requires complete `n == 500`, `n_valid == 500`,
    /// and `invalid == 0` on every Wu 2025 / LongMemEval-S evaluation import.
    #[default]
    Strict,
    /// Explicit historical opt-in ONLY for legacy snapshots that transparently
    /// recorded a single judge parse invalid out of 500 (`n == 500`, `n_valid >= 499`,
    /// `invalid <= 1`). Still hard-rejects partial `n != 500` or `invalid > 1`.
    AllowSingleHistoricalInvalid,
}

const WU25_EXPECTED_TOTAL: i64 = 500;

const WU25_TOTAL_COUNT_KEYS: &[&str] = &["n", "n_total", "n_questions", "total"];
const WU25_VALID_COUNT_KEYS: &[&str] = &["n_valid", "n_valid_judgments", "valid_judgments"];
const WU25_INVALID_COUNT_KEYS: &[&str] = &[
    "judge_invalid_count",
    "invalid_judgments",
    "n_invalid",
    "invalid",
    "wu25_judge_invalid",
];
const WU25_PREFIXED_COUNT_KEYS: &[&str] = &[
    "wu25_n",
    "wu25_n_total",
    "wu25_n_valid",
    "wu25_n_valid_judgments",
    "wu25_n_invalid",
    "wu25_judge_invalid",
];

fn has_flat_wu25_keys(val: &JsonValue) -> bool {
    json_f64(val, &["wu25_overall", "overall_accuracy"]).is_some()
        || json_f64(val, &["wu25_non_abs", "non_abs_accuracy"]).is_some()
        || json_f64(val, &["wu25_abs", "abs_recall"]).is_some()
        || json_f64(
            val,
            &["wu25_fa", "false_abstain_rate", "false_abstention_rate"],
        )
        .is_some()
        || json_f64(val, &["wu25_multi_session", "multi-session"]).is_some()
        || json_f64(val, &["wu25_ku", "knowledge-update"]).is_some()
        || json_f64(val, &["wu25_pref", "single-session-preference"]).is_some()
        || json_f64(val, &["wu25_ss_a", "single-session-assistant"]).is_some()
        || json_f64(val, &["wu25_ss_u", "single-session-user"]).is_some()
        || json_f64(val, &["wu25_temp", "temporal-reasoning"]).is_some()
}

fn has_wu25_judge_arm_keys(val: &JsonValue) -> bool {
    if json_f64(val, &["overall", "judge_accuracy_overall"]).is_some()
        || json_f64(val, &["non_abs", "judge_accuracy_non_abs"]).is_some()
        || json_f64(val, &["abs_only", "judge_accuracy_abs_only"]).is_some()
        || json_f64(val, &["fa", "false_abstention_rate", "false_abstain_rate"]).is_some()
    {
        return true;
    }
    if let Some(by_type) = val
        .get("by_type")
        .or_else(|| val.get("by_question_type"))
        .and_then(|v| v.as_object())
    {
        for key in [
            "multi-session",
            "knowledge-update",
            "single-session-preference",
            "single-session-assistant",
            "single-session-user",
            "temporal-reasoning",
        ] {
            if let Some(entry) = by_type.get(key) {
                if entry.as_f64().is_some()
                    || json_f64(entry, &["judge_accuracy", "accuracy"]).is_some()
                {
                    return true;
                }
            }
        }
    }
    false
}

fn checkpoint_has_any_wu25(ckpt: &CheckpointRecord) -> bool {
    ckpt.wu25_overall.is_some()
        || ckpt.wu25_non_abs.is_some()
        || ckpt.wu25_abs.is_some()
        || ckpt.wu25_fa.is_some()
        || ckpt.wu25_multi_session.is_some()
        || ckpt.wu25_ku.is_some()
        || ckpt.wu25_pref.is_some()
        || ckpt.wu25_ss_a.is_some()
        || ckpt.wu25_ss_u.is_some()
        || ckpt.wu25_temp.is_some()
}

fn parse_strict_i64_from_obj(
    obj: &serde_json::Map<String, JsonValue>,
    keys: &[&str],
    group_name: &str,
) -> Result<Option<i64>> {
    let mut resolved: Option<(&str, i64)> = None;
    for &k in keys {
        if let Some(raw_v) = obj.get(k) {
            let parsed = raw_v.as_i64().ok_or_else(|| {
                TrialDbError::Validation(format!(
                    "malformed non-integer Wu 2025 {group_name} count field '{k}': {raw_v}"
                ))
            })?;
            if let Some((prev_k, prev_v)) = resolved {
                if prev_v != parsed {
                    return Err(TrialDbError::Validation(format!(
                        "inconsistent Wu 2025 {group_name} count aliases: '{prev_k}'={prev_v} vs '{k}'={parsed}"
                    )));
                }
            } else {
                resolved = Some((k, parsed));
            }
        }
    }
    Ok(resolved.map(|(_, v)| v))
}

fn is_wu25_score_telemetry_key(lower: &str) -> bool {
    lower.contains("wu25") || lower.contains("longmemeval") || lower.contains("own_rag_wu25")
}

fn is_wu25_count_telemetry_key(lower: &str) -> bool {
    WU25_TOTAL_COUNT_KEYS.contains(&lower)
        || WU25_VALID_COUNT_KEYS.contains(&lower)
        || WU25_INVALID_COUNT_KEYS.contains(&lower)
        || WU25_PREFIXED_COUNT_KEYS.contains(&lower)
}

/// Fail closed if untrusted generic `telemetry_json` attempts to inject Wu 2025 /
/// LongMemEval-S scores or overwrite completeness count keys.
fn reject_untrusted_wu25_telemetry_keys(
    obj: &serde_json::Map<String, JsonValue>,
    context: &str,
) -> Result<()> {
    for k in obj.keys() {
        let lower = k.to_ascii_lowercase();
        if is_wu25_score_telemetry_key(&lower) || is_wu25_count_telemetry_key(&lower) {
            return Err(TrialDbError::Validation(format!(
                "{context}: refusing untrusted Wu 2025 score or completeness count key '{k}' in generic telemetry"
            )));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Default)]
struct AncestorWu25Counts {
    total: Option<i64>,
    valid: Option<i64>,
    invalid: Option<i64>,
}

fn merge_ancestor_counts(
    anc: AncestorWu25Counts,
    obj: &serde_json::Map<String, JsonValue>,
    path: &str,
) -> Result<AncestorWu25Counts> {
    let local_total = parse_strict_i64_from_obj(obj, WU25_TOTAL_COUNT_KEYS, "total")?;
    let local_valid = parse_strict_i64_from_obj(obj, WU25_VALID_COUNT_KEYS, "valid")?;
    let local_invalid = parse_strict_i64_from_obj(obj, WU25_INVALID_COUNT_KEYS, "invalid")?;

    let total = match (anc.total, local_total) {
        (Some(a), Some(b)) if a != b => {
            return Err(TrialDbError::Validation(format!(
                "contradictory Wu 2025 total counts at {path}: ancestor={a} vs local={b}"
            )));
        }
        (_, Some(b)) => Some(b),
        (Some(a), None) => Some(a),
        (None, None) => None,
    };
    let valid = match (anc.valid, local_valid) {
        (Some(a), Some(b)) if a != b => {
            return Err(TrialDbError::Validation(format!(
                "contradictory Wu 2025 valid counts at {path}: ancestor={a} vs local={b}"
            )));
        }
        (_, Some(b)) => Some(b),
        (Some(a), None) => Some(a),
        (None, None) => None,
    };
    let invalid = match (anc.invalid, local_invalid) {
        (Some(a), Some(b)) if a != b => {
            return Err(TrialDbError::Validation(format!(
                "contradictory Wu 2025 invalid counts at {path}: ancestor={a} vs local={b}"
            )));
        }
        (_, Some(b)) => Some(b),
        (Some(a), None) => Some(a),
        (None, None) => None,
    };
    Ok(AncestorWu25Counts {
        total,
        valid,
        invalid,
    })
}

fn validate_resolved_wu25_counts(
    counts: AncestorWu25Counts,
    policy: Wu25CompletenessPolicy,
) -> Result<()> {
    match counts.total {
        Some(WU25_EXPECTED_TOTAL) => {}
        Some(other) => {
            return Err(TrialDbError::Validation(format!(
                "refusing incomplete Wu 2025 / LongMemEval-S eval: n={other} (must equal {WU25_EXPECTED_TOTAL})"
            )));
        }
        None => {
            return Err(TrialDbError::Validation(format!(
                "refusing Wu 2025 / LongMemEval-S eval missing total question count field (n/n_total/n_questions must equal {WU25_EXPECTED_TOTAL})"
            )));
        }
    }

    if counts.valid.is_none() && counts.invalid.is_none() {
        return Err(TrialDbError::Validation(format!(
            "refusing Wu 2025 / LongMemEval-S eval missing judgment validity counts (require n_valid_judgments={WU25_EXPECTED_TOTAL} and/or judge_invalid_count=0)"
        )));
    }

    let (min_valid, max_invalid) = match policy {
        Wu25CompletenessPolicy::Strict => (WU25_EXPECTED_TOTAL, 0),
        Wu25CompletenessPolicy::AllowSingleHistoricalInvalid => (WU25_EXPECTED_TOTAL - 1, 1),
    };

    if let Some(v) = counts.valid {
        if !(min_valid..=WU25_EXPECTED_TOTAL).contains(&v) {
            return Err(TrialDbError::Validation(format!(
                "refusing incomplete Wu 2025 / LongMemEval-S eval: n_valid_judgments={v} (expected {min_valid}..={WU25_EXPECTED_TOTAL})"
            )));
        }
    }
    if let Some(i) = counts.invalid {
        if !(0..=max_invalid).contains(&i) {
            return Err(TrialDbError::Validation(format!(
                "refusing Wu 2025 / LongMemEval-S eval with invalid judgments: judge_invalid_count={i} (max allowed {max_invalid})"
            )));
        }
    }
    if let (Some(v), Some(i)) = (counts.valid, counts.invalid) {
        if v + i != WU25_EXPECTED_TOTAL {
            return Err(TrialDbError::Validation(format!(
                "refusing inconsistent Wu 2025 / LongMemEval-S eval: n_valid_judgments ({v}) + judge_invalid_count ({i}) != {WU25_EXPECTED_TOTAL}"
            )));
        }
    }
    Ok(())
}

fn validate_wu25_completeness(
    val: &JsonValue,
    parent: Option<&JsonValue>,
    policy: Wu25CompletenessPolicy,
) -> Result<()> {
    let mut anc = AncestorWu25Counts::default();
    if let Some(pobj) = parent.and_then(|p| p.as_object()) {
        anc = merge_ancestor_counts(anc, pobj, "parent")?;
    }
    let resolved = match val.as_object() {
        Some(obj) => merge_ancestor_counts(anc, obj, "arm")?,
        None => anc,
    };
    validate_resolved_wu25_counts(resolved, policy)
}

fn validate_checkpoint_record_wu25(
    ckpt: &CheckpointRecord,
    policy: Wu25CompletenessPolicy,
) -> Result<()> {
    let tel_val: JsonValue = serde_json::from_str(&ckpt.telemetry_json).map_err(|e| {
        TrialDbError::Validation(format!(
            "checkpoint '{}' has malformed telemetry_json: {e}",
            ckpt.ckpt_id
        ))
    })?;
    let Some(tel_obj) = tel_val.as_object() else {
        return Err(TrialDbError::Validation(format!(
            "checkpoint '{}' telemetry_json must be a JSON object",
            ckpt.ckpt_id
        )));
    };
    let has_telemetry_wu25 = tel_obj.keys().any(|k| {
        let lower = k.to_ascii_lowercase();
        is_wu25_score_telemetry_key(&lower)
            && !WU25_INVALID_COUNT_KEYS.contains(&lower.as_str())
            && !WU25_PREFIXED_COUNT_KEYS.contains(&lower.as_str())
    });
    if !checkpoint_has_any_wu25(ckpt) && !has_telemetry_wu25 {
        return Ok(());
    }
    validate_wu25_completeness(&tel_val, None, policy).map_err(|e| {
        TrialDbError::Validation(format!(
            "checkpoint '{}' failed Wu 2025 completeness guard: {e}",
            ckpt.ckpt_id
        ))
    })
}

fn subtree_has_nested_wu25_arms(node: &JsonValue) -> bool {
    match node {
        JsonValue::Object(obj) => {
            if let Some(arms_map) = obj.get("arms").and_then(|v| v.as_object()) {
                for arm_val in arms_map.values() {
                    if has_wu25_judge_arm_keys(arm_val)
                        || has_flat_wu25_keys(arm_val)
                        || subtree_has_nested_wu25_arms(arm_val)
                    {
                        return true;
                    }
                }
            }
            for (k, v) in obj {
                if matches!(
                    k.as_str(),
                    "arms" | "by_type" | "by_question_type" | "paired_comparisons"
                ) {
                    continue;
                }
                if subtree_has_nested_wu25_arms(v) {
                    return true;
                }
            }
            false
        }
        JsonValue::Array(arr) => arr.iter().any(subtree_has_nested_wu25_arms),
        _ => false,
    }
}

fn validate_all_nested_wu25_arms_recursive(
    node: &JsonValue,
    anc: AncestorWu25Counts,
    path: &str,
    policy: Wu25CompletenessPolicy,
) -> Result<()> {
    match node {
        JsonValue::Object(obj) => {
            if !subtree_has_nested_wu25_arms(node) {
                return Ok(());
            }
            let cur = merge_ancestor_counts(anc, obj, path)?;
            if let Some(arms_map) = obj.get("arms").and_then(|v| v.as_object()) {
                for (arm_name, arm_val) in arms_map {
                    let arm_path = format!("{path}.arms.{arm_name}");
                    if has_wu25_judge_arm_keys(arm_val) || has_flat_wu25_keys(arm_val) {
                        let arm_counts = match arm_val.as_object() {
                            Some(aobj) => merge_ancestor_counts(cur, aobj, &arm_path)?,
                            None => cur,
                        };
                        validate_resolved_wu25_counts(arm_counts, policy).map_err(|e| {
                            TrialDbError::Validation(format!(
                                "nested Wu 2025 arm '{arm_path}' failed completeness guard: {e}"
                            ))
                        })?;
                    }
                    validate_all_nested_wu25_arms_recursive(arm_val, cur, &arm_path, policy)?;
                }
            }
            for (k, v) in obj {
                if matches!(
                    k.as_str(),
                    "arms" | "by_type" | "by_question_type" | "paired_comparisons"
                ) {
                    continue;
                }
                let child_path = format!("{path}.{k}");
                validate_all_nested_wu25_arms_recursive(v, cur, &child_path, policy)?;
            }
            Ok(())
        }
        JsonValue::Array(arr) => {
            for (i, item) in arr.iter().enumerate() {
                let item_path = format!("{path}[{i}]");
                validate_all_nested_wu25_arms_recursive(item, anc, &item_path, policy)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn validate_all_nested_wu25_arms(val: &JsonValue, policy: Wu25CompletenessPolicy) -> Result<()> {
    validate_all_nested_wu25_arms_recursive(val, AncestorWu25Counts::default(), "root", policy)
}

/// In-memory staging overlay for two-phase atomic snapshot ingestion.
/// All validations and merges happen purely in memory; `store.commit_batch` is
/// called ONCE at the end only if 100% of the bundle validates cleanly.
struct StagingOverlay {
    runs: Vec<RunRecord>,
    checkpoints: Vec<CheckpointRecord>,
    batch: StagedBatch,
}

impl StagingOverlay {
    async fn load(store: &RegistryStore) -> Result<Self> {
        Ok(Self {
            runs: store.load_runs_via_sql(None).await?,
            checkpoints: store.load_checkpoints_via_sql().await?,
            batch: StagedBatch::default(),
        })
    }

    fn has_run(&self, run_id: &str) -> bool {
        self.runs.iter().any(|r| r.run_id == run_id)
    }

    fn stage_run(&mut self, mut run: RunRecord) -> Result<RunRecord> {
        run.validate()?;
        run.ensure_config_hash();
        run.validate()?;
        if let Some(pos) = self.runs.iter().position(|r| r.run_id == run.run_id) {
            self.runs[pos] = run.clone();
        } else {
            self.runs.push(run.clone());
        }
        if let Some(pos) = self.batch.runs.iter().position(|r| r.run_id == run.run_id) {
            self.batch.runs[pos] = run.clone();
        } else {
            self.batch.runs.push(run.clone());
        }
        Ok(run)
    }

    fn load_or_new_checkpoint(
        &self,
        ckpt_id: &str,
        run_id: &str,
        step: i64,
    ) -> Result<CheckpointRecord> {
        if let Some(found) = self.checkpoints.iter().find(|c| c.ckpt_id == ckpt_id) {
            if found.run_id != run_id || found.step != step {
                return Err(TrialDbError::Validation(format!(
                    "checkpoint '{ckpt_id}' belongs to (run_id='{}', step={}); refusing to overwrite with (run_id='{run_id}', step={step})",
                    found.run_id, found.step
                )));
            }
            return Ok(found.clone());
        }
        Ok(new_empty_checkpoint(ckpt_id, run_id, step))
    }

    fn stage_checkpoint(&mut self, ckpt: CheckpointRecord) -> Result<CheckpointRecord> {
        ckpt.validate()?;
        if let Some(existing) = self.checkpoints.iter().find(|c| c.ckpt_id == ckpt.ckpt_id) {
            if existing.run_id != ckpt.run_id || existing.step != ckpt.step {
                return Err(TrialDbError::Validation(format!(
                    "checkpoint '{}' belongs to (run_id='{}', step={}); refusing to overwrite with (run_id='{}', step={})",
                    ckpt.ckpt_id, existing.run_id, existing.step, ckpt.run_id, ckpt.step
                )));
            }
        }
        if let Some(pos) = self
            .checkpoints
            .iter()
            .position(|c| c.ckpt_id == ckpt.ckpt_id)
        {
            self.checkpoints[pos] = ckpt.clone();
        } else {
            self.checkpoints.push(ckpt.clone());
        }
        if let Some(pos) = self
            .batch
            .checkpoints
            .iter()
            .position(|c| c.ckpt_id == ckpt.ckpt_id)
        {
            self.batch.checkpoints[pos] = ckpt.clone();
        } else {
            self.batch.checkpoints.push(ckpt.clone());
        }
        Ok(ckpt)
    }

    fn stage_trace(&mut self, tr: FailureTraceRecord) -> Result<()> {
        tr.validate()?;
        if let Some(pos) = self
            .batch
            .failure_traces
            .iter()
            .position(|t| t.trace_id == tr.trace_id)
        {
            self.batch.failure_traces[pos] = tr;
        } else {
            self.batch.failure_traces.push(tr);
        }
        Ok(())
    }

    fn stage_hypothesis(&mut self, hyp: RetiredHypothesisRecord) -> Result<()> {
        hyp.validate()?;
        if let Some(pos) = self
            .batch
            .retired_hypotheses
            .iter()
            .position(|h| h.hyp_id == hyp.hyp_id)
        {
            self.batch.retired_hypotheses[pos] = hyp;
        } else {
            self.batch.retired_hypotheses.push(hyp);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IngestReport {
    pub runs_upserted: usize,
    pub checkpoints_upserted: usize,
    pub failure_traces_upserted: usize,
    pub retired_hypotheses_upserted: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NebiusSnapshotBundle {
    #[serde(default)]
    pub runs: Vec<RunRecord>,
    #[serde(default)]
    pub checkpoints: Vec<CheckpointRecord>,
    #[serde(default)]
    pub failure_traces: Vec<FailureTraceRecord>,
    #[serde(default)]
    pub retired_hypotheses: Vec<RetiredHypothesisRecord>,
    #[serde(default)]
    pub train_summaries: Vec<JsonValue>,
    #[serde(default)]
    pub evals: Vec<JsonValue>,
    /// Live host-keyed snapshot exported by fleet harvesters
    /// (`imports/nebius_snapshot.json` or `nebius_b10_snapshot_v1`).
    #[serde(default)]
    pub schema: Option<String>,
    #[serde(default)]
    pub generated_at_utc: Option<String>,
    #[serde(default)]
    pub generated_utc: Option<String>,
    #[serde(default)]
    pub captured_utc: Option<String>,
    #[serde(default)]
    pub git_sha: Option<String>,
    #[serde(default)]
    pub commit: Option<String>,
    #[serde(default)]
    pub dataset_sha256: Option<String>,
    #[serde(default)]
    pub license_tier: Option<String>,
    #[serde(default)]
    pub hosts: serde_json::Map<String, JsonValue>,
    /// Optional Step 4A zero-training precision/layer diagnostic & hybrid final sections
    /// (`imports/nebius_s4a_c1c_q1b_snapshot.json`).
    #[serde(default)]
    pub step4a_zero_training_precision_layer_diagnostic: Option<JsonValue>,
    #[serde(default)]
    pub cascade3_c1c_clean_ckpt30: Option<JsonValue>,
    #[serde(default)]
    pub qwen4_q1b_clean_ckpt50: Option<JsonValue>,
    /// Optional flat Step 2+ evaluation records (`mindfall.nebius_step2_ckpt10_snapshot.v1`).
    #[serde(default)]
    pub records: Vec<JsonValue>,
}

/// Ingest a single `RunRecord` JSON object or a JSON array of `RunRecord`s.
pub fn ingest_runs_json(store: &RegistryStore, path: &Path) -> Result<usize> {
    let raw = fs::read_to_string(path)?;
    let val: JsonValue = serde_json::from_str(&raw)?;
    let records: Vec<RunRecord> = if val.is_array() {
        serde_json::from_value(val)?
    } else {
        vec![serde_json::from_value(val)?]
    };
    let mut count = 0;
    for rec in records {
        store.upsert_run(rec)?;
        count += 1;
    }
    Ok(count)
}

/// Ingest Mindfall `train_summary.json` into a `CheckpointRecord` (merging into
/// an existing checkpoint if present so eval metrics are never lost).
pub async fn ingest_train_summary(
    store: &RegistryStore,
    path: &Path,
    run_id_override: Option<&str>,
    step_override: Option<i64>,
) -> Result<CheckpointRecord> {
    let raw = fs::read_to_string(path)?;
    let val: JsonValue = serde_json::from_str(&raw)?;
    ingest_train_summary_value(store, &val, run_id_override, step_override).await
}

pub async fn ingest_train_summary_value(
    store: &RegistryStore,
    val: &JsonValue,
    run_id_override: Option<&str>,
    step_override: Option<i64>,
) -> Result<CheckpointRecord> {
    let (ckpt_id, run_id, step) =
        resolve_train_summary_identity(val, run_id_override, step_override)?;
    let mut ckpt = load_or_new_checkpoint(store, &ckpt_id, &run_id, step).await?;
    apply_train_summary_to_checkpoint(&mut ckpt, val)?;
    store.upsert_checkpoint(ckpt)
}

fn resolve_train_summary_identity(
    val: &JsonValue,
    run_id_override: Option<&str>,
    step_override: Option<i64>,
) -> Result<(String, String, i64)> {
    let run_id = run_id_override
        .map(ToString::to_string)
        .or_else(|| json_str(val, &["run_id", "name"]))
        .ok_or_else(|| {
            TrialDbError::Validation(
                "train_summary requires run_id (pass --run-id or include run_id in JSON)".into(),
            )
        })?;
    let step = step_override
        .or_else(|| {
            json_i64(
                val,
                &["step", "global_step", "max_steps", "completed_steps"],
            )
        })
        .or_else(|| {
            val.get("args")
                .and_then(|a| json_i64(a, &["max_steps", "steps"]))
        })
        .or_else(|| {
            val.get("history")
                .and_then(|h| h.as_array())
                .and_then(|arr| arr.last())
                .and_then(|last| json_i64(last, &["step"]))
        })
        .unwrap_or(0);
    let ckpt_id = json_str(val, &["ckpt_id"]).unwrap_or_else(|| format!("{run_id}_ckpt{step}"));
    Ok((ckpt_id, run_id, step))
}

fn apply_train_summary_to_checkpoint(ckpt: &mut CheckpointRecord, val: &JsonValue) -> Result<()> {
    if let Some(v) = json_i64(
        val,
        &[
            "multihop_applied",
            "w20_multihop_applied",
            "w20_multihop_interaction_applied",
        ],
    ) {
        ckpt.multihop_applied = Some(v);
    }
    if let Some(v) = json_f64(
        val,
        &[
            "multihop_i_ab",
            "mean_w20_multihop_i_ab",
            "w20_multihop_mean_i_ab",
            "mean_w20_multihop_interaction_i_ab",
        ],
    ) {
        ckpt.multihop_i_ab = Some(v);
    }
    if let Some(v) = json_i64(
        val,
        &[
            "brier_ins",
            "w20_brier_insuff_count",
            "w20_abstention_brier_insufficient_applied",
        ],
    )
    .or_else(|| {
        val.get("tot_counts")
            .and_then(|tc| json_i64(tc, &["abs_brier", "brier_ins"]))
    }) {
        ckpt.brier_ins = Some(v);
    }
    if let Some(v) = json_i64(
        val,
        &[
            "brier_hp",
            "w20_brier_hard_pos_count",
            "w20_abstention_brier_hard_pos_applied",
        ],
    )
    .or_else(|| {
        val.get("tot_counts")
            .and_then(|tc| json_i64(tc, &["hp_brier", "brier_hp"]))
    }) {
        ckpt.brier_hp = Some(v);
    }
    if let Some(v) = json_i64(
        val,
        &[
            "brier_pc",
            "w20_brier_post_cite_applied",
            "w20_abstention_brier_post_cite_applied",
        ],
    )
    .or_else(|| {
        val.get("tot_counts")
            .and_then(|tc| json_i64(tc, &["post_cite_brier", "brier_pc"]))
    }) {
        ckpt.brier_pc = Some(v);
    }
    if let Some(v) = json_f64(
        val,
        &[
            "gkl",
            "mean_w20_attn_gate_kl",
            "mean_w20_attn_gate_kl_loss",
            "gate_kl",
        ],
    ) {
        ckpt.gkl = Some(v);
    }
    if let Some(v) = json_f64(
        val,
        &[
            "pkl",
            "mean_privileged_clean_support_kl",
            "mean_priv_kl_loss",
            "priv_kl_loss",
        ],
    )
    .or_else(|| {
        val.get("history")
            .and_then(|h| h.as_array())
            .and_then(|arr| {
                let vals: Vec<f64> = arr
                    .iter()
                    .filter_map(|e| json_f64(e, &["pkl", "priv_kl"]))
                    .collect();
                if vals.is_empty() {
                    None
                } else {
                    Some(vals.iter().sum::<f64>() / vals.len() as f64)
                }
            })
    }) {
        ckpt.pkl = Some(v);
    }

    // Merge sanitized scalar telemetry subset into existing telemetry_json
    // (dropping any local path/IP/token keys while preserving prior eval metadata
    // and rejecting any untrusted Wu 2025 metric or completeness count injection).
    if let Some(raw_obj) = val.as_object() {
        for k in raw_obj.keys() {
            let lower = k.to_ascii_lowercase();
            if is_wu25_score_telemetry_key(&lower)
                || WU25_VALID_COUNT_KEYS.contains(&lower.as_str())
                || WU25_INVALID_COUNT_KEYS.contains(&lower.as_str())
                || WU25_PREFIXED_COUNT_KEYS.contains(&lower.as_str())
                || matches!(lower.as_str(), "n_total" | "n_questions")
            {
                return Err(TrialDbError::Validation(format!(
                    "train_summary: refusing untrusted Wu 2025 score or completeness count key '{k}'"
                )));
            }
        }
        if let Some(nested_tel) = raw_obj.get("telemetry_json") {
            let parsed_nested: JsonValue = match nested_tel {
                JsonValue::String(s) => serde_json::from_str(s)?,
                JsonValue::Object(_) => nested_tel.clone(),
                other => {
                    return Err(TrialDbError::Validation(format!(
                        "train_summary telemetry_json must be a JSON object or JSON object string, got {other}"
                    )));
                }
            };
            let nested_obj = parsed_nested.as_object().ok_or_else(|| {
                TrialDbError::Validation(
                    "train_summary telemetry_json must be a JSON object".into(),
                )
            })?;
            reject_untrusted_wu25_telemetry_keys(nested_obj, "train_summary.telemetry_json")?;
        }
    }
    let sanitized = sanitize_telemetry_json(val);
    let mut merged_tel: serde_json::Map<String, JsonValue> =
        serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
    if let Some(new_obj) = sanitized.as_object() {
        for (k, v) in new_obj {
            let lower = k.to_ascii_lowercase();
            if is_wu25_score_telemetry_key(&lower) || is_wu25_count_telemetry_key(&lower) {
                continue;
            }
            merged_tel.insert(k.clone(), v.clone());
        }
    }
    if let Some(tc) = val.get("tot_counts").and_then(|v| v.as_object()) {
        for (k, v) in tc {
            if v.is_number() || v.is_boolean() {
                merged_tel.insert(format!("tot_counts_{k}"), v.clone());
            }
        }
    }
    ckpt.telemetry_json = serde_json::to_string(&merged_tel)?;

    Ok(())
}

/// Ingest Mindfall evaluation JSON (supports gencap, Suite 1, locked_120,
/// HotpotQA 100/500, and Wu 2025 LongMemEval-S Judge JSONs, merging cleanly).
pub async fn ingest_eval_json(
    store: &RegistryStore,
    path: &Path,
    run_id_override: Option<&str>,
    step_override: Option<i64>,
) -> Result<CheckpointRecord> {
    let raw = fs::read_to_string(path)?;
    let val: JsonValue = serde_json::from_str(&raw)?;
    ingest_eval_value(store, &val, run_id_override, step_override).await
}

pub async fn ingest_eval_value(
    store: &RegistryStore,
    val: &JsonValue,
    run_id_override: Option<&str>,
    step_override: Option<i64>,
) -> Result<CheckpointRecord> {
    let (ckpt_id, run_id, step) = resolve_eval_identity(val, run_id_override, step_override)?;
    let mut ckpt = load_or_new_checkpoint(store, &ckpt_id, &run_id, step).await?;
    apply_eval_value_to_checkpoint(&mut ckpt, val, Wu25CompletenessPolicy::Strict)?;
    store.upsert_checkpoint(ckpt)
}

fn resolve_eval_identity(
    val: &JsonValue,
    run_id_override: Option<&str>,
    step_override: Option<i64>,
) -> Result<(String, String, i64)> {
    let run_id = run_id_override
        .map(ToString::to_string)
        .or_else(|| json_str(val, &["run_id"]))
        .ok_or_else(|| {
            TrialDbError::Validation(
                "eval JSON requires run_id (pass --run-id or include run_id in JSON)".into(),
            )
        })?;
    let step = step_override
        .or_else(|| json_i64(val, &["step"]))
        .unwrap_or(0);
    let ckpt_id = json_str(val, &["ckpt_id"]).unwrap_or_else(|| format!("{run_id}_ckpt{step}"));
    Ok((ckpt_id, run_id, step))
}

fn apply_eval_value_to_checkpoint(
    ckpt: &mut CheckpointRecord,
    val: &JsonValue,
    policy: Wu25CompletenessPolicy,
) -> Result<()> {
    // Fail closed BEFORE mutating any checkpoint field if Wu 2025 / LongMemEval-S
    // scores are present without complete 500/500 valid judgments and 0 invalids.
    if has_flat_wu25_keys(val) {
        validate_wu25_completeness(val, None, policy)?;
    }
    validate_all_nested_wu25_arms(val, policy)?;

    let has_non_gencap_keys = val.get("unauthorized_leaks").is_some()
        || val.get("s1_leaks").is_some()
        || val.get("s1_total").is_some()
        || val.get("l120_sym").is_some()
        || val.get("sym_f1").is_some()
        || val.get("l120_ans").is_some()
        || val.get("ans_f1").is_some()
        || val.get("l120_abs").is_some()
        || val.get("abstention_accuracy").is_some()
        || val.get("hp100_f1").is_some()
        || val.get("hp500_f1").is_some()
        || val.get("wu25_overall").is_some()
        || val.get("overall_accuracy").is_some()
        || json_str(val, &["suite"]).is_some_and(|s| !s.to_ascii_lowercase().contains("gencap"));

    let mut gencap_updated = false;
    if let Some(v) = json_i64(val, &["gencap_pass"]) {
        ckpt.gencap_pass = Some(v);
        gencap_updated = true;
    } else if !has_non_gencap_keys {
        if let Some(v) = json_i64(val, &["passed"]) {
            ckpt.gencap_pass = Some(v);
            gencap_updated = true;
        }
    }
    if let Some(v) = json_i64(val, &["gencap_total"]) {
        ckpt.gencap_total = Some(v);
    } else if gencap_updated && !has_non_gencap_keys {
        if let Some(v) = json_i64(val, &["total"]) {
            ckpt.gencap_total = Some(v);
        }
    }
    if let Some(v) = json_i64(val, &["s1_leaks", "unauthorized_leaks"]) {
        ckpt.s1_leaks = Some(v);
        if ckpt.s1_total.is_none() {
            if let Some(t) = json_i64(val, &["s1_total", "total"]) {
                ckpt.s1_total = Some(t);
            }
        }
    }
    if let Some(v) = json_i64(val, &["s1_total"]) {
        ckpt.s1_total = Some(v);
    }
    let is_s62_or_partial = json_str(val, &["split", "eval_split", "suite"])
        .is_some_and(|s| s.to_ascii_lowercase().contains("s62"))
        || json_i64(val, &["n_traces", "n_evaluated"]).is_some_and(|n| n > 0 && n < 120);

    if let Some(v) = json_f64(val, &["l120_sym"]) {
        if is_s62_or_partial {
            return Err(TrialDbError::Validation(
                "refusing to write l120_sym for s62 or partial (<120 trace) eval".into(),
            ));
        }
        ckpt.l120_sym = Some(v);
    } else if let Some(v) = json_f64(val, &["sym_f1", "exact_symbol_f1"]) {
        if is_s62_or_partial {
            let mut tel: serde_json::Map<String, JsonValue> =
                serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
            tel.insert("s62_sym".into(), serde_json::json!(v));
            ckpt.telemetry_json = serde_json::to_string(&tel)?;
        } else {
            ckpt.l120_sym = Some(v);
        }
    }
    if let Some(v) = json_f64(val, &["l120_ans"]) {
        if is_s62_or_partial {
            return Err(TrialDbError::Validation(
                "refusing to write l120_ans for s62 or partial (<120 trace) eval".into(),
            ));
        }
        ckpt.l120_ans = Some(v);
    } else if let Some(v) = json_f64(val, &["ans_f1", "answer_token_f1"]) {
        if is_s62_or_partial {
            let mut tel: serde_json::Map<String, JsonValue> =
                serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
            tel.insert("s62_ans".into(), serde_json::json!(v));
            ckpt.telemetry_json = serde_json::to_string(&tel)?;
        } else {
            ckpt.l120_ans = Some(v);
        }
    }
    if let Some(v) = json_f64(val, &["l120_abs"]) {
        if is_s62_or_partial {
            return Err(TrialDbError::Validation(
                "refusing to write l120_abs for s62 or partial (<120 trace) eval".into(),
            ));
        }
        ckpt.l120_abs = Some(v);
    } else if let Some(v) = json_f64(val, &["abstention_accuracy", "abs"]) {
        if is_s62_or_partial {
            let mut tel: serde_json::Map<String, JsonValue> =
                serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
            tel.insert("s62_abs".into(), serde_json::json!(v));
            ckpt.telemetry_json = serde_json::to_string(&tel)?;
        } else {
            ckpt.l120_abs = Some(v);
        }
    }
    if let Some(v) = json_f64(val, &["hp100_f1"]) {
        ckpt.hp100_f1 = Some(v);
    }
    if let Some(v) = json_f64(val, &["hp100_em"]) {
        ckpt.hp100_em = Some(v);
    }
    if let Some(v) = json_f64(val, &["hp100_hit"]) {
        ckpt.hp100_hit = Some(v);
    }
    if let Some(v) = json_f64(val, &["hp100_words"]) {
        ckpt.hp100_words = Some(v);
    }
    if let Some(v) = json_f64(val, &["hp500_f1"]) {
        ckpt.hp500_f1 = Some(v);
    }
    if let Some(v) = json_f64(val, &["hp500_em"]) {
        ckpt.hp500_em = Some(v);
    }
    if let Some(v) = json_f64(val, &["hp500_hit"]) {
        ckpt.hp500_hit = Some(v);
    }
    if let Some(v) = json_f64(val, &["hp500_words"]) {
        ckpt.hp500_words = Some(v);
    }
    if let Some(v) = json_f64(val, &["wu25_overall", "overall_accuracy"]) {
        ckpt.wu25_overall = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(val, &["wu25_non_abs", "non_abs_accuracy"]) {
        ckpt.wu25_non_abs = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(val, &["wu25_abs", "abs_recall"]) {
        ckpt.wu25_abs = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(
        val,
        &["wu25_fa", "false_abstain_rate", "false_abstention_rate"],
    ) {
        ckpt.wu25_fa = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(val, &["wu25_multi_session", "multi-session"]) {
        ckpt.wu25_multi_session = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(val, &["wu25_ku", "knowledge-update"]) {
        ckpt.wu25_ku = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(val, &["wu25_pref", "single-session-preference"]) {
        ckpt.wu25_pref = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(val, &["wu25_ss_a", "single-session-assistant"]) {
        ckpt.wu25_ss_a = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(val, &["wu25_ss_u", "single-session-user"]) {
        ckpt.wu25_ss_u = Some(normalize_pct_or_unit(v));
    }
    if let Some(v) = json_f64(val, &["wu25_temp", "temporal-reasoning"]) {
        ckpt.wu25_temp = Some(normalize_pct_or_unit(v));
    }

    // Parse raw nested Mindfall eval JSONs (`summary.arms` / `arms` / top-level `locked_arm5_*`)
    // and Wu 2025 judge JSONs.
    let arms_root = val
        .get("summary")
        .and_then(|s| s.get("arms"))
        .or_else(|| val.get("arms"));
    let primary_arm = if let Some(arms_val) = arms_root {
        let holder = serde_json::json!({ "arms": arms_val });
        extract_primary_kv_arm(&holder).cloned()
    } else {
        extract_top_level_locked_arm(val).cloned()
    };
    if let Some(ref arm) = primary_arm {
        if arm.get("sym_f1").is_some() || arm.get("exact_symbol_f1").is_some() {
            let n_done = infer_locked120_count(arm, val);
            if !is_s62_or_partial && n_done.is_none_or(|n| n >= 120) {
                if let Some(v) = json_f64(arm, &["sym_f1", "exact_symbol_f1"]) {
                    ckpt.l120_sym = Some(v);
                }
                if let Some(v) = json_f64(arm, &["ans_f1", "answer_token_f1"]) {
                    ckpt.l120_ans = Some(v);
                }
                if let Some(v) = json_f64(arm, &["abs", "abstention_accuracy"]) {
                    ckpt.l120_abs = Some(v);
                }
            } else if let Some(sym) = json_f64(arm, &["sym_f1", "exact_symbol_f1"]) {
                let prefix = if is_s62_or_partial {
                    "s62"
                } else {
                    "l120_partial"
                };
                let mut tel: serde_json::Map<String, JsonValue> =
                    serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
                tel.insert(format!("{prefix}_sym"), serde_json::json!(sym));
                if let Some(ans) = json_f64(arm, &["ans_f1", "answer_token_f1"]) {
                    tel.insert(format!("{prefix}_ans"), serde_json::json!(ans));
                }
                if let Some(abs) = json_f64(arm, &["abs", "abstention_accuracy"]) {
                    tel.insert(format!("{prefix}_abs"), serde_json::json!(abs));
                }
                ckpt.telemetry_json = serde_json::to_string(&tel)?;
            }
        }
        if arm.get("non_abs_ans_f1").is_some() || arm.get("non_abs_contains_gold").is_some() {
            let n_done =
                json_i64(arm, &["n", "non_abs_n"]).or_else(|| json_i64(val, &["n_evaluated"]));
            if n_done.is_some_and(|n| n >= 500) {
                if let Some(v) = json_f64(arm, &["non_abs_ans_f1", "f1"]) {
                    ckpt.hp500_f1 = Some(v);
                }
                if let Some(v) = json_f64(arm, &["non_abs_em", "em"]) {
                    ckpt.hp500_em = Some(v);
                }
                if let Some(v) = json_f64(arm, &["non_abs_contains_gold", "contains_gold"]) {
                    ckpt.hp500_hit = Some(v);
                }
                if let Some(v) = json_f64(arm, &["avg_answer_words", "mean_words"]) {
                    ckpt.hp500_words = Some(v);
                }
            } else if n_done.is_none_or(|n| n >= 100) {
                if let Some(v) = json_f64(arm, &["non_abs_ans_f1", "f1"]) {
                    ckpt.hp100_f1 = Some(v);
                }
                if let Some(v) = json_f64(arm, &["non_abs_em", "em"]) {
                    ckpt.hp100_em = Some(v);
                }
                if let Some(v) = json_f64(arm, &["non_abs_contains_gold", "contains_gold"]) {
                    ckpt.hp100_hit = Some(v);
                }
                if let Some(v) = json_f64(arm, &["avg_answer_words", "mean_words"]) {
                    ckpt.hp100_words = Some(v);
                }
            }
        }
    }

    // Handle standalone boolean Suite 1 eval JSON (`{"pass": true, "mem_off_max_abs_diff": 0.0}`).
    if val.get("pass").and_then(|v| v.as_bool()).is_some()
        && val.get("mem_off_max_abs_diff").is_some()
    {
        apply_suite1_json(ckpt, val)?;
    }

    apply_wu25_judge_json_with_policy(ckpt, val, policy)?;

    if let Some(tel_val) = val.get("telemetry_json") {
        let parsed_tel: JsonValue = match tel_val {
            JsonValue::String(s) => serde_json::from_str(s).map_err(|e| {
                TrialDbError::Validation(format!("eval telemetry_json is malformed JSON: {e}"))
            })?,
            JsonValue::Object(_) => tel_val.clone(),
            other => {
                return Err(TrialDbError::Validation(format!(
                    "eval telemetry_json must be a JSON object or JSON object string, got {other}"
                )));
            }
        };
        let tel_obj = parsed_tel.as_object().ok_or_else(|| {
            TrialDbError::Validation("eval telemetry_json must be a JSON object".into())
        })?;
        reject_untrusted_wu25_telemetry_keys(tel_obj, "eval.telemetry_json")?;

        let sanitized = sanitize_telemetry_json(&parsed_tel);
        let mut merged_tel: serde_json::Map<String, JsonValue> =
            serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
        if let Some(new_obj) = sanitized.as_object() {
            for (k, v) in new_obj {
                merged_tel.insert(k.clone(), v.clone());
            }
        }
        ckpt.telemetry_json = serde_json::to_string(&merged_tel)?;
    }

    Ok(())
}

/// Ingest a single `FailureTraceRecord` or JSON array, enforcing snippet length `<= 240`.
pub fn ingest_traces_json(store: &RegistryStore, path: &Path) -> Result<usize> {
    let raw = fs::read_to_string(path)?;
    let val: JsonValue = serde_json::from_str(&raw)?;
    let mut records: Vec<FailureTraceRecord> = if val.is_array() {
        serde_json::from_value(val)?
    } else {
        vec![serde_json::from_value(val)?]
    };
    let mut count = 0;
    for rec in &mut records {
        rec.pred_snippet = truncate_snippet(&rec.pred_snippet);
        rec.gold = truncate_snippet(&rec.gold);
        store.upsert_failure_trace(rec.clone())?;
        count += 1;
    }
    Ok(count)
}

/// Ingest a single `RetiredHypothesisRecord` or JSON array.
pub fn ingest_hypotheses_json(store: &RegistryStore, path: &Path) -> Result<usize> {
    let raw = fs::read_to_string(path)?;
    let val: JsonValue = serde_json::from_str(&raw)?;
    let records: Vec<RetiredHypothesisRecord> = if val.is_array() {
        serde_json::from_value(val)?
    } else {
        vec![serde_json::from_value(val)?]
    };
    let mut count = 0;
    for rec in records {
        store.upsert_retired_hypothesis(rec)?;
        count += 1;
    }
    Ok(count)
}

/// Ingest a unified snapshot bundle (e.g. `imports/nebius_snapshot.json`) using
/// the default strict fail-closed Wu 2025 completeness policy (`n == 500`,
/// `n_valid_judgments == 500`, `judge_invalid_count == 0`).
pub async fn ingest_nebius_snapshot(store: &RegistryStore, path: &Path) -> Result<IngestReport> {
    ingest_nebius_snapshot_with_policy(store, path, Wu25CompletenessPolicy::Strict).await
}

/// Ingest a unified snapshot bundle with an explicit Wu 2025 completeness policy.
/// Strictly two-phase atomic: validates and stages every run, checkpoint,
/// train_summary, eval, failure trace, hypothesis, host entry, diagnostic arm,
/// and flat record in memory first, then commits once via `store.commit_batch`
/// so a later validation error NEVER leaves partial writes in `db/` or `ledger/`.
pub async fn ingest_nebius_snapshot_with_policy(
    store: &RegistryStore,
    path: &Path,
    wu25_policy: Wu25CompletenessPolicy,
) -> Result<IngestReport> {
    let raw = fs::read_to_string(path)?;
    let bundle: NebiusSnapshotBundle = serde_json::from_str(&raw)?;
    let mut report = IngestReport::default();
    let mut overlay = StagingOverlay::load(store).await?;

    for run in bundle.runs {
        overlay.stage_run(run)?;
        report.runs_upserted += 1;
    }
    for ckpt in bundle.checkpoints {
        validate_checkpoint_record_wu25(&ckpt, wu25_policy)?;
        overlay.stage_checkpoint(ckpt)?;
        report.checkpoints_upserted += 1;
    }
    for ts in &bundle.train_summaries {
        let (ckpt_id, run_id, step) = resolve_train_summary_identity(ts, None, None)?;
        let mut ckpt = overlay.load_or_new_checkpoint(&ckpt_id, &run_id, step)?;
        apply_train_summary_to_checkpoint(&mut ckpt, ts)?;
        overlay.stage_checkpoint(ckpt)?;
        report.checkpoints_upserted += 1;
    }
    for ev in &bundle.evals {
        let (ckpt_id, run_id, step) = resolve_eval_identity(ev, None, None)?;
        let mut ckpt = overlay.load_or_new_checkpoint(&ckpt_id, &run_id, step)?;
        apply_eval_value_to_checkpoint(&mut ckpt, ev, wu25_policy)?;
        overlay.stage_checkpoint(ckpt)?;
        report.checkpoints_upserted += 1;
    }
    for mut tr in bundle.failure_traces {
        tr.pred_snippet = truncate_snippet(&tr.pred_snippet);
        tr.gold = truncate_snippet(&tr.gold);
        overlay.stage_trace(tr)?;
        report.failure_traces_upserted += 1;
    }
    for hyp in bundle.retired_hypotheses {
        overlay.stage_hypothesis(hyp)?;
        report.retired_hypotheses_upserted += 1;
    }

    // Ingest live host-keyed entries (legacy `imports/nebius_snapshot.json`,
    // `nebius_b10_snapshot_v1`, and `nebius_b11_snapshot_v1`),
    // strictly ignoring raw `live_logs` paths so open-repo hygiene stays 100% clean.
    let bundle_ts = bundle
        .generated_at_utc
        .as_deref()
        .or(bundle.generated_utc.as_deref())
        .or(bundle.captured_utc.as_deref());
    let bundle_sha = bundle.git_sha.as_deref().or(bundle.commit.as_deref());

    if !bundle.hosts.is_empty() {
        for (host, host_val) in &bundle.hosts {
            let Some(host_obj) = host_val.as_object() else {
                continue;
            };
            if let Some(run_dir) = host_obj
                .get("run_dir")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let evals_map = host_obj
                    .get("evals")
                    .and_then(|v| v.as_object())
                    .cloned()
                    .unwrap_or_default();
                ingest_nebius_host_run_entry(
                    &mut overlay,
                    &mut report,
                    host,
                    run_dir,
                    host_obj,
                    &evals_map,
                    bundle_ts,
                    bundle_sha,
                    bundle.dataset_sha256.as_deref(),
                    bundle.license_tier.as_deref(),
                    wu25_policy,
                )?;
            } else {
                // `nebius_b10_snapshot_v1`: each host maps `<run_key> -> { license_tier, commit, train_summary, gencap_ckpt*, ... }`.
                for (run_key, run_val) in host_obj {
                    let Some(run_obj) = run_val.as_object() else {
                        continue;
                    };
                    // Multi-arm Qwen4 Step Q1 Wu 2025 Judge summary (`q1_judge_qwen14b`).
                    if let Some(q1_judge) = run_obj.get("q1_judge_qwen14b") {
                        validate_all_nested_wu25_arms(q1_judge, wu25_policy)?;
                        if let Some(arms) = q1_judge.get("arms").and_then(|v| v.as_object()) {
                            for (arm_name, target_run, target_ckpt) in [
                                (
                                    "prompt_text_rag",
                                    "qwen4_step_q1_clean_text_rag",
                                    "qwen4_step_q1_rag_final60",
                                ),
                                (
                                    "mhsp_k4v8_l35q8",
                                    "qwen4_step_q1_mhsp_zeroshot",
                                    "qwen4_step_q1_mhsp_final60",
                                ),
                            ] {
                                if let Some(arm_val) = arms.get(arm_name) {
                                    if overlay.has_run(target_run) {
                                        let mut ckpt = overlay.load_or_new_checkpoint(
                                            target_ckpt,
                                            target_run,
                                            60,
                                        )?;
                                        if apply_wu25_judge_arm_with_policy(
                                            &mut ckpt,
                                            arm_val,
                                            Some(q1_judge),
                                            wu25_policy,
                                        )? {
                                            overlay.stage_checkpoint(ckpt)?;
                                            report.checkpoints_upserted += 1;
                                        }
                                    }
                                }
                            }
                        }
                        continue;
                    }

                    let has_ts = run_obj.get("train_summary").is_some_and(|v| v.is_object())
                        || run_obj
                            .get("train")
                            .and_then(|t| t.get("train_summary.json"))
                            .is_some_and(|v| v.is_object());
                    let has_evals = run_obj
                        .keys()
                        .any(|k| parse_ckpt_step_from_eval_key(k).is_some());
                    if !has_ts && !has_evals {
                        // Status-only live training stub (e.g. `qwen4_q1b_batch10: { status: "training_live..." }`).
                        continue;
                    }
                    let evals_map = run_obj
                        .get("evals")
                        .and_then(|v| v.as_object())
                        .cloned()
                        .unwrap_or_else(|| run_obj.clone());
                    let run_sha = run_obj
                        .get("commit")
                        .and_then(|v| v.as_str())
                        .or(bundle_sha);
                    ingest_nebius_host_run_entry(
                        &mut overlay,
                        &mut report,
                        host,
                        run_key,
                        run_obj,
                        &evals_map,
                        bundle_ts,
                        run_sha,
                        bundle.dataset_sha256.as_deref(),
                        bundle.license_tier.as_deref(),
                        wu25_policy,
                    )?;
                }
            }
        }
    }

    // Ingest Step 4A zero-training precision/layer diagnostic arms (`nebius_s4a_c1c_q1b_snapshot.json`).
    if let Some(s4a) = bundle
        .step4a_zero_training_precision_layer_diagnostic
        .as_ref()
    {
        if let Some(arms) = s4a.get("arms").and_then(|v| v.as_object()) {
            let oracle_acc = s4a
                .get("oracle_union_4L_arms")
                .and_then(|o| json_f64(o, &["accuracy"]));
            for (arm_key, arm_val) in arms {
                if arm_key == "b5_l23q8_restq4" {
                    if overlay.has_run("bolt_b6_vm6_parent") {
                        let mut ckpt = overlay.load_or_new_checkpoint(
                            "bolt_b6_vm6_ckpt30",
                            "bolt_b6_vm6_parent",
                            30,
                        )?;
                        if let Some(m) = arm_val.get("metrics") {
                            apply_wu25_judge_arm_with_policy(
                                &mut ckpt,
                                m,
                                Some(arm_val),
                                wu25_policy,
                            )?;
                        }
                        if let Some(oacc) = oracle_acc {
                            let mut tel: serde_json::Map<String, JsonValue> =
                                serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
                            tel.insert("step4a_bit_repro_verified".into(), serde_json::json!(true));
                            tel.insert(
                                "step4a_oracle_union_4l_acc".into(),
                                serde_json::json!(oacc),
                            );
                            ckpt.telemetry_json = serde_json::to_string(&tel)?;
                        }
                        overlay.stage_checkpoint(ckpt)?;
                        report.checkpoints_upserted += 1;
                    }
                    continue;
                }
                let run_id = format!("bolt_s4a_{}", arm_key.to_ascii_lowercase());
                let host = json_str(arm_val, &["host"]).unwrap_or_else(|| "blackwell-g4".into());
                let desc = json_str(arm_val, &["description"]).unwrap_or_else(|| arm_key.clone());
                let is_comm = arm_val
                    .get("commercial_clean")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let tier = if is_comm {
                    "commercial_clean"
                } else {
                    "research_only_squad2"
                };
                if !overlay.has_run(&run_id) {
                    let run = RunRecord {
                        run_id: run_id.clone(),
                        created_at: bundle_ts.unwrap_or("2026-12-27T08:00:00Z").to_string(),
                        model_family: "bolt_e4b".to_string(),
                        git_sha: bundle_sha.unwrap_or("fde79d3").to_string(),
                        gpu_host: host,
                        stage: "eval_only".to_string(),
                        parent_run_id: Some("bolt_b6_vm6_parent".to_string()),
                        parent_ckpt_id: Some("bolt_b6_vm6_ckpt30".to_string()),
                        license_tier: tier.to_string(),
                        config_hash: String::new(),
                        lora_scope: Some("full_lora".to_string()),
                        lora_r: Some(16),
                        freeze_mlp_lora: Some(false),
                        merge_init: Some(false),
                        oscar: Some(false),
                        lr: None,
                        steps: Some(0),
                        direct_eos: None,
                        onset_ce: None,
                        short_qa_eos: None,
                        long_ans_anti_eos_w: None,
                        long_ans_anti_eos_min_w: None,
                        multihop_w: None,
                        gate_kl_w: None,
                        gate_kl_evid_only: None,
                        brier_w: None,
                        tok2m_w: None,
                        priv_kl: None,
                        same_rag_kl: None,
                        abs_cap: None,
                        dataset_mix: Some("step4a_zero_training_eval_only".to_string()),
                        dataset_sha256: None,
                        cli_flags_json: serde_json::json!({ "kv_eval_arm": arm_key }).to_string(),
                        status: "completed".to_string(),
                        notes: format!("Step 4A zero-training diagnostic on b5 ckpt30: {desc}"),
                    };
                    overlay.stage_run(run)?;
                    report.runs_upserted += 1;
                }
                if let Some(m) = arm_val.get("metrics") {
                    let ckpt_id = format!("{run_id}_eval30");
                    let mut ckpt = overlay.load_or_new_checkpoint(&ckpt_id, &run_id, 30)?;
                    if apply_wu25_judge_arm_with_policy(&mut ckpt, m, Some(arm_val), wu25_policy)? {
                        overlay.stage_checkpoint(ckpt)?;
                        report.checkpoints_upserted += 1;
                    }
                }
            }
        }
    }

    // Ingest Cascade 3 C1C ckpt30 final section if present.
    if let Some(c3) = bundle.cascade3_c1c_clean_ckpt30.as_ref() {
        if let Some(res) = c3.get("results") {
            let mut ckpt = overlay.load_or_new_checkpoint(
                "cascade3_c1c_clean_vjp_b10_ckpt30",
                "cascade3_c1c_clean_vjp_b10",
                30,
            )?;
            let mut touched = false;
            if let Some(gc) = res.get("gencap") {
                if let Some(p) = json_i64(gc, &["passed"]) {
                    ckpt.gencap_pass = Some(p);
                    touched = true;
                }
                if let Some(t) = json_i64(gc, &["total"]) {
                    ckpt.gencap_total = Some(t);
                    touched = true;
                }
            }
            if let Some(l120) = res.get("locked120").and_then(|v| v.get("chsp_k8v4_l5k4v8")) {
                if let Some(v) = json_f64(l120, &["exact_symbol_f1"]) {
                    ckpt.l120_sym = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(l120, &["answer_token_f1"]) {
                    ckpt.l120_ans = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(l120, &["abstention_accuracy"]) {
                    ckpt.l120_abs = Some(v);
                    touched = true;
                }
            }
            if let Some(hp) = res.get("hotpot500").and_then(|v| v.get("chsp_k8v4_l5k4v8")) {
                if let Some(v) = json_f64(hp, &["non_abs_ans_f1"]) {
                    ckpt.hp500_f1 = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(hp, &["non_abs_em"]) {
                    ckpt.hp500_em = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(hp, &["non_abs_contains_gold"]) {
                    ckpt.hp500_hit = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(hp, &["avg_answer_words"]) {
                    ckpt.hp500_words = Some(v);
                    touched = true;
                }
            }
            if let Some(wu_section) = res.get("wu2025").and_then(|v| v.as_object()) {
                for (arm_name, arm_val) in wu_section {
                    if has_wu25_judge_arm_keys(arm_val) || has_flat_wu25_keys(arm_val) {
                        validate_wu25_completeness(arm_val, res.get("wu2025"), wu25_policy)
                            .map_err(|e| {
                                TrialDbError::Validation(format!(
                                    "cascade3_c1c_clean_ckpt30 wu2025 arm '{arm_name}': {e}"
                                ))
                            })?;
                    }
                }
            }
            if let Some(wu) = res.get("wu2025").and_then(|v| v.get("chsp_k8v4_l5k4v8")) {
                if apply_wu25_judge_arm_with_policy(&mut ckpt, wu, res.get("wu2025"), wu25_policy)?
                {
                    touched = true;
                }
            }
            if touched {
                overlay.stage_checkpoint(ckpt)?;
                report.checkpoints_upserted += 1;
            }
        }
    }

    // Ingest Qwen4 Q1B ckpt50 final L120 section if present.
    if let Some(q1b) = bundle.qwen4_q1b_clean_ckpt50.as_ref() {
        if let Some(res) = q1b.get("results") {
            let mut ckpt = overlay.load_or_new_checkpoint(
                "qwen4_q1b_clean_b10_ckpt50",
                "qwen4_q1b_clean_b10",
                50,
            )?;
            let mut touched = false;
            if let Some(gc) = res.get("gencap") {
                if let Some(p) = json_i64(gc, &["passed"]) {
                    ckpt.gencap_pass = Some(p);
                    touched = true;
                }
                if let Some(t) = json_i64(gc, &["total"]) {
                    ckpt.gencap_total = Some(t);
                    touched = true;
                }
            }
            if let Some(l120) = res.get("locked120").and_then(|v| v.get("mhsp_k4v8_l35q8")) {
                if let Some(v) = json_f64(l120, &["exact_symbol_f1"]) {
                    ckpt.l120_sym = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(l120, &["answer_token_f1"]) {
                    ckpt.l120_ans = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(l120, &["abstention_accuracy"]) {
                    ckpt.l120_abs = Some(v);
                    touched = true;
                }
            }
            if touched {
                overlay.stage_checkpoint(ckpt)?;
                report.checkpoints_upserted += 1;
            }
        }
    }

    // Ingest flat Step 2+ evaluation records (`mindfall.nebius_step2_ckpt10_snapshot.v1`).
    if !bundle.records.is_empty() {
        for (idx, rec) in bundle.records.iter().enumerate() {
            let Some(raw_run_id) = json_str(rec, &["run_id"]) else {
                continue;
            };
            let run_id = if raw_run_id == "qwen4_q1b_ckpt50_lme500_mhsp_k4v8_l35q8" {
                "qwen4_q1b_clean_b10".to_string()
            } else {
                raw_run_id
            };
            let step = json_i64(rec, &["step"]).unwrap_or(10);
            let git_sha = json_str(rec, &["git_sha"])
                .or_else(|| bundle_sha.map(ToString::to_string))
                .unwrap_or_else(|| "unknown".into());
            let tier = match rec.get("commercial_clean").and_then(|v| v.as_bool()) {
                Some(true) => "commercial_clean",
                Some(false) => "research_only_squad2",
                None => json_str(rec, &["license_tier"])
                    .as_deref()
                    .map(|s| {
                        if s == "commercial_clean" {
                            "commercial_clean"
                        } else {
                            "research_only_squad2"
                        }
                    })
                    .unwrap_or("research_only_squad2"),
            };
            let init_anchor = json_str(rec, &["init_anchor"]).unwrap_or_default();
            let (parent_run_id, parent_ckpt_id) = match init_anchor.as_str() {
                "b5_ckpt30_4220" | "b5_ckpt30" => (
                    Some("bolt_b6_vm6_parent".to_string()),
                    Some("bolt_b6_vm6_ckpt30".to_string()),
                ),
                "b7_assertive_ckpt5" | "b7_ckpt5" => (
                    Some("bolt_b7_assertive_g4_2".to_string()),
                    Some("bolt_b7_assertive_g4_2_ckpt5".to_string()),
                ),
                "ar5e5_ckpt20" => (
                    Some("bolt_b5_ar5e5_g4_1".to_string()),
                    Some("bolt_b5_ar5e5_g4_1_ckpt20".to_string()),
                ),
                "cascade3_c1c_ckpt30" => (
                    Some("cascade3_c1c_clean_vjp_b10".to_string()),
                    Some("cascade3_c1c_clean_vjp_b10_ckpt30".to_string()),
                ),
                "cascade3_c1c_ckpt60" => (
                    Some("cascade3_c1c_clean_vjp_b10".to_string()),
                    Some("cascade3_c1c_clean_vjp_b10_ckpt60".to_string()),
                ),
                "w20_clean_rag" | "w20_clean_rag_final" | "w20_clean_rag_adapter_final" => (
                    Some("bolt_w20_clean_text_rag_from_base".to_string()),
                    Some("bolt_w20_clean_text_rag_from_base_final".to_string()),
                ),
                other if other.contains("b5_ckpt30") => (
                    Some("bolt_b6_vm6_parent".to_string()),
                    Some("bolt_b6_vm6_ckpt30".to_string()),
                ),
                _ => (None, None),
            };
            let train = rec.get("train");
            if !overlay.has_run(&run_id) {
                let arm_code = json_str(rec, &["arm_code"]).unwrap_or_default();
                let variant = json_str(rec, &["variant"]).unwrap_or_default();
                let host =
                    json_str(rec, &["host"]).unwrap_or_else(|| infer_host_from_run_id(&run_id));
                let mut flags = serde_json::Map::new();
                if !arm_code.is_empty() {
                    flags.insert("arm_code".into(), JsonValue::String(arm_code.clone()));
                }
                if !variant.is_empty() {
                    flags.insert("variant".into(), JsonValue::String(variant.clone()));
                }
                if let Some(kvp) = json_str(rec, &["kv_profile"]) {
                    flags.insert("kv_profile".into(), JsonValue::String(kvp));
                }
                if let Some(pw) = rec.get("pure_weights").and_then(|v| v.as_bool()) {
                    flags.insert("pure_weights".into(), JsonValue::Bool(pw));
                }
                if let Some(t_obj) = train.and_then(|v| v.as_object()) {
                    for k in [
                        "nearmiss_prose_qa_batch_fraction",
                        "cf_unlikelihood_weight",
                        "cf_ul_ood_only",
                        "teacher_kl_weight",
                        "within_gold_sibling_ul_weight",
                        "anti_refusal_weight",
                        "anti_refusal_include_access_phrases",
                        "include_shared_readout_layers",
                        "max_doc_tokens",
                        "ood_rows",
                        "l23_kv_lr_scale",
                        "symbol_loss_weight",
                    ] {
                        if let Some(v) = t_obj.get(k).filter(|x| !x.is_null()) {
                            flags.insert(k.into(), v.clone());
                        }
                    }
                }
                let created_at = bundle_ts
                    .map(|base| bump_iso_seconds(base, idx as u32))
                    .unwrap_or_else(|| format!("2026-12-27T09:24:{idx:02}Z"));
                let family_hint = json_str(rec, &["model_family", "family"]).unwrap_or_default();
                let model_family = infer_model_family(&family_hint, &run_id);
                let run = RunRecord {
                    run_id: run_id.clone(),
                    created_at,
                    model_family: model_family.to_string(),
                    git_sha,
                    gpu_host: host,
                    stage: "stage1".to_string(),
                    parent_run_id,
                    parent_ckpt_id,
                    license_tier: tier.to_string(),
                    config_hash: String::new(),
                    lora_scope: Some(if model_family == "cascade3_30b" {
                        "attn_plus_mamba_inproj".to_string()
                    } else if model_family == "qwen4_35b" {
                        "qsa_plus_gdn".to_string()
                    } else {
                        "full_lora".to_string()
                    }),
                    lora_r: Some(if model_family == "bolt_e4b" { 16 } else { 8 }),
                    freeze_mlp_lora: Some(false),
                    merge_init: Some(false),
                    oscar: Some(false),
                    lr: train.and_then(|t| json_f64(t, &["lr"])),
                    steps: train
                        .and_then(|t| json_i64(t, &["max_steps", "max_steps_schedule", "steps"]))
                        .or(Some(step)),
                    direct_eos: Some(0.0),
                    onset_ce: Some(0.0),
                    short_qa_eos: Some(0.0),
                    long_ans_anti_eos_w: Some(0.0),
                    long_ans_anti_eos_min_w: None,
                    multihop_w: Some(0.0),
                    gate_kl_w: Some(0.0),
                    gate_kl_evid_only: None,
                    brier_w: Some(0.0),
                    tok2m_w: Some(0.0),
                    priv_kl: Some(0.0),
                    same_rag_kl: Some(0.0),
                    abs_cap: Some(0.01),
                    dataset_mix: Some(if variant.is_empty() {
                        "step2_pure_weights_clean".to_string()
                    } else {
                        format!("step2_pure_weights_{variant}")
                    }),
                    dataset_sha256: None,
                    cli_flags_json: serde_json::to_string(&JsonValue::Object(flags))?,
                    status: "completed".to_string(),
                    notes: format!("Step 2 pure-weights {arm_code} ({variant}) from {init_anchor}"),
                };
                overlay.stage_run(run)?;
                report.runs_upserted += 1;
            }

            let ckpt_id = format!("{run_id}_ckpt{step}");
            let mut ckpt = overlay.load_or_new_checkpoint(&ckpt_id, &run_id, step)?;
            let mut touched = false;
            let mut tel: serde_json::Map<String, JsonValue> =
                serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();

            if let Some(loss) = train.and_then(|t| json_f64(t, &["final_loss"])) {
                tel.insert("final_loss".into(), serde_json::json!(loss));
                touched = true;
            }
            if let Some(eff_abs) = train.and_then(|t| json_f64(t, &["effective_abstain_frac"])) {
                tel.insert("effective_abstain_ratio".into(), serde_json::json!(eff_abs));
                touched = true;
            }
            if let Some(s1) = rec.get("suite1_arm1").and_then(|v| v.as_object()) {
                for (sk, sv) in s1 {
                    if sv.is_number() || sv.is_boolean() {
                        tel.insert(format!("suite1_arm1_{sk}"), sv.clone());
                        touched = true;
                    }
                }
            }
            if let Some(parity) = rec.get("chsp_v2_parity_gate").and_then(|v| v.as_object()) {
                for (pk, pv) in parity {
                    if pv.is_number() || pv.is_boolean() {
                        tel.insert(format!("chsp_v2_{pk}"), pv.clone());
                        touched = true;
                    }
                }
            }
            if let Some(s50) = rec.get("suite1_50scen").and_then(|v| v.as_object()) {
                let mut total_leaks = 0i64;
                let mut total_rows = 0i64;
                let mut saw_arm3 = false;
                for split in ["same_dist", "ood_format"] {
                    if let Some(arm3) = s50
                        .get(split)
                        .and_then(|s| s.get("arm3_front_gated_chsp_v2"))
                    {
                        if let Some(l) = json_i64(arm3, &["total_did_leaks"]) {
                            total_leaks += l;
                            saw_arm3 = true;
                            tel.insert(
                                format!("suite1_50scen_arm3_{split}_leaks"),
                                serde_json::json!(l),
                            );
                        }
                        if let Some(by_cond) = arm3.get("by_condition").and_then(|v| v.as_object())
                        {
                            for cv in by_cond.values() {
                                if let Some(n) = json_i64(cv, &["n"]) {
                                    total_rows += n;
                                }
                            }
                        }
                    }
                    if let Some(ov_acc) = s50
                        .get(split)
                        .and_then(|s| s.get("arm1b_unguarded_chsp_v2"))
                        .and_then(|a| a.get("by_condition"))
                        .and_then(|b| b.get("override_b"))
                        .and_then(|o| json_f64(o, &["acc"]))
                    {
                        tel.insert(
                            format!("suite1_50scen_arm1b_{split}_override_acc"),
                            serde_json::json!(ov_acc),
                        );
                        touched = true;
                    }
                }
                if saw_arm3 {
                    ckpt.s1_leaks = Some(total_leaks);
                    if total_rows > 0 {
                        ckpt.s1_total = Some(total_rows);
                    }
                    if total_leaks == 0 {
                        tel.insert("suite1_pass".into(), serde_json::json!(true));
                    }
                    touched = true;
                }
            }
            if let Some(gc) = rec.get("gencap") {
                if let Some(p) = json_i64(gc, &["passed"]) {
                    ckpt.gencap_pass = Some(p);
                    touched = true;
                }
                if let Some(t) = json_i64(gc, &["total"]) {
                    ckpt.gencap_total = Some(t);
                    touched = true;
                }
            }
            if let Some(l120) = rec.get("locked120_u_shape") {
                if let Some(v) =
                    json_f64(l120, &["exact_symbol_f1", "sym_f1", "exact_symbol_recall"])
                {
                    ckpt.l120_sym = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(l120, &["answer_token_f1", "ans_f1"]) {
                    ckpt.l120_ans = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(l120, &["abstention_accuracy", "abs"]) {
                    ckpt.l120_abs = Some(v);
                    touched = true;
                }
            }
            if let Some(hp) = rec.get("hp100") {
                if let Some(v) = json_f64(hp, &["kv_f1"]) {
                    ckpt.hp100_f1 = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(hp, &["kv_em"]) {
                    ckpt.hp100_em = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(hp, &["kv_hit"]) {
                    ckpt.hp100_hit = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(hp, &["kv_avg_words"]) {
                    ckpt.hp100_words = Some(v);
                    touched = true;
                }
                if let Some(v) = json_f64(hp, &["rag_f1"]) {
                    tel.insert("own_rag_hp100_f1".into(), serde_json::json!(v));
                }
                if let Some(v) = json_f64(hp, &["rag_em"]) {
                    tel.insert("own_rag_hp100_em".into(), serde_json::json!(v));
                }
                if let Some(v) = json_f64(hp, &["rag_hit"]) {
                    tel.insert("own_rag_hp100_hit".into(), serde_json::json!(v));
                }
            }
            if let Some(rag) = rec.get("wu2025_lme500_own_text_rag") {
                if has_wu25_judge_arm_keys(rag) || has_flat_wu25_keys(rag) {
                    validate_wu25_completeness(rag, Some(rec), wu25_policy).map_err(|e| {
                        TrialDbError::Validation(format!(
                            "own-RAG Wu 2025 arm 'wu2025_lme500_own_text_rag' failed completeness guard: {e}"
                        ))
                    })?;
                }
                if let Some(v) = json_f64(rag, &["overall", "judge_accuracy_overall"]) {
                    tel.insert("own_rag_wu25_overall".into(), serde_json::json!(v));
                    touched = true;
                }
                if let Some(v) =
                    json_f64(rag, &["fa", "false_abstention_rate", "false_abstain_rate"])
                {
                    tel.insert("own_rag_wu25_fa".into(), serde_json::json!(v));
                    touched = true;
                }
            }
            if let Some(paired) = rec.get("paired_vs_own_text_rag") {
                for pk in ["n_shared_valid", "wins", "losses", "net"] {
                    if let Some(v) = json_i64(paired, &[pk]) {
                        tel.insert(format!("paired_vs_rag_{pk}"), serde_json::json!(v));
                        touched = true;
                    }
                }
            }
            ckpt.telemetry_json = serde_json::to_string(&tel)?;
            if let Some(wu) = rec.get("wu2025_lme500") {
                validate_all_nested_wu25_arms(wu, wu25_policy)?;
                if let Some(rag) = wu.get("arms").and_then(|a| a.get("prompt_text_rag")) {
                    if has_wu25_judge_arm_keys(rag) || has_flat_wu25_keys(rag) {
                        validate_wu25_completeness(rag, Some(wu), wu25_policy).map_err(|e| {
                            TrialDbError::Validation(format!(
                                "own-RAG Wu 2025 arm 'prompt_text_rag' failed completeness guard: {e}"
                            ))
                        })?;
                    }
                    let mut tel2: serde_json::Map<String, JsonValue> =
                        serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
                    if let Some(v) = json_f64(rag, &["overall", "judge_accuracy_overall"]) {
                        tel2.insert("own_rag_wu25_overall".into(), serde_json::json!(v));
                    }
                    if let Some(v) =
                        json_f64(rag, &["fa", "false_abstention_rate", "false_abstain_rate"])
                    {
                        tel2.insert("own_rag_wu25_fa".into(), serde_json::json!(v));
                    }
                    ckpt.telemetry_json = serde_json::to_string(&tel2)?;
                }
                if apply_wu25_judge_json_with_policy(&mut ckpt, wu, wu25_policy)? {
                    touched = true;
                }
            }
            if touched {
                overlay.stage_checkpoint(ckpt)?;
                report.checkpoints_upserted += 1;
            }
        }
    }

    // Phase 2: All items in the bundle validated cleanly — commit atomically!
    store.commit_batch(overlay.batch)?;
    Ok(report)
}

fn infer_model_family(family_hint: &str, run_id: &str) -> &'static str {
    let f = family_hint.to_ascii_lowercase();
    let r = run_id.to_ascii_lowercase();
    if f.contains("cascade") || r.starts_with("cascade3_") {
        "cascade3_30b"
    } else if f.contains("qwen") || r.starts_with("qwen4_") {
        "qwen4_35b"
    } else {
        "bolt_e4b"
    }
}

fn infer_host_from_run_id(run_id: &str) -> String {
    for n in 1..=9 {
        if run_id.contains(&format!("g4_{n}")) || run_id.contains(&format!("g4-{n}")) {
            return format!("blackwell-g4-{n}");
        }
        if run_id.contains(&format!("h100_{n}")) || run_id.contains(&format!("h100-{n}")) {
            return format!("h100-{n}");
        }
    }
    "blackwell-g4".to_string()
}

fn bump_iso_seconds(ts: &str, add_secs: u32) -> String {
    if ts.len() == 20 && ts.ends_with('Z') {
        if let Ok(sec) = ts[17..19].parse::<u32>() {
            let new_sec = (sec + add_secs).min(59);
            return format!("{}{:02}Z", &ts[..17], new_sec);
        }
    }
    ts.to_string()
}

#[allow(clippy::too_many_arguments)]
fn ingest_nebius_host_run_entry(
    overlay: &mut StagingOverlay,
    report: &mut IngestReport,
    host: &str,
    run_dir: &str,
    host_obj: &serde_json::Map<String, JsonValue>,
    evals_map: &serde_json::Map<String, JsonValue>,
    generated_at: Option<&str>,
    git_sha: Option<&str>,
    dataset_sha256: Option<&str>,
    bundle_tier: Option<&str>,
    wu25_policy: Wu25CompletenessPolicy,
) -> Result<()> {
    let run_id = map_nebius_run_dir_to_run_id(run_dir);
    let ts_val = host_obj
        .get("train_summary")
        .filter(|v| v.is_object())
        .or_else(|| {
            host_obj
                .get("train")
                .and_then(|t| t.get("train_summary.json"))
                .filter(|v| v.is_object())
        });
    let wrap_tail: Vec<&str> = host_obj
        .get("wrap_tail")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();

    // Create run record if not already present in the registry.
    if !overlay.has_run(&run_id) {
        if let Some(ts) = ts_val {
            let host_tier = host_obj
                .get("license_tier")
                .and_then(|v| v.as_str())
                .or(bundle_tier);
            let run = build_run_from_nebius_host(
                &run_id,
                host,
                run_dir,
                ts,
                generated_at,
                git_sha,
                dataset_sha256,
                host_tier,
            )?;
            overlay.stage_run(run)?;
            report.runs_upserted += 1;
        }
    }

    // Collect evaluated steps from eval keys (e.g. gencap_ckpt10 -> 10,
    // eval_gencap_ckpt60 -> 60, judge_ckpt30_qwen14b -> 30).
    let mut eval_steps: Vec<i64> = evals_map
        .keys()
        .filter_map(|k| parse_ckpt_step_from_eval_key(k))
        .collect();
    eval_steps.sort_unstable();
    eval_steps.dedup();

    // Attach train_summary strictly to its actual completed training step
    // (`steps` / `max_steps` / `args.max_steps`) so a 20-step summary is never mislabeled onto ckpt10!
    if let Some(ts) = ts_val {
        let ts_step = json_i64(ts, &["steps", "max_steps", "completed_steps"])
            .or_else(|| {
                ts.get("args")
                    .and_then(|a| json_i64(a, &["max_steps", "steps"]))
            })
            .or_else(|| {
                ts.get("history")
                    .and_then(|h| h.as_array())
                    .and_then(|arr| arr.last())
                    .and_then(|last| json_i64(last, &["step"]))
            })
            .unwrap_or(0);
        let ckpt_id = canonical_ckpt_id(&run_id, ts_step);
        let mut ckpt = overlay.load_or_new_checkpoint(&ckpt_id, &run_id, ts_step)?;
        apply_train_summary_to_checkpoint(&mut ckpt, ts)?;
        overlay.stage_checkpoint(ckpt)?;
        report.checkpoints_upserted += 1;
    }

    for step in eval_steps {
        let ckpt_id = canonical_ckpt_id(&run_id, step);
        let mut ckpt = overlay.load_or_new_checkpoint(&ckpt_id, &run_id, step)?;
        let mut touched = false;

        if let Some(gc_raw) = evals_map
            .get(&format!("gencap_ckpt{step}"))
            .or_else(|| evals_map.get(&format!("eval_gencap_ckpt{step}")))
        {
            let gc = unwrap_eval_payload(gc_raw, &["general_capability_results.json"]);
            if let Some(p) = json_i64(gc, &["passed"]) {
                ckpt.gencap_pass = Some(p);
                touched = true;
            }
            if let Some(t) = json_i64(gc, &["total"]) {
                ckpt.gencap_total = Some(t);
                touched = true;
            }
        }

        if let Some(s1_raw) = evals_map.get(&format!("suite1_ckpt{step}")) {
            let s1_done = s1_raw.get("done").and_then(|v| v.as_bool()).unwrap_or(true);
            if s1_done {
                let s1 = unwrap_eval_payload(s1_raw, &["p57_dual_channel_report.json"]);
                if apply_suite1_json(&mut ckpt, s1)? {
                    touched = true;
                }
            }
        }

        if let Some(l120_raw) = evals_map
            .get(&format!("locked120_ckpt{step}"))
            .or_else(|| evals_map.get(&format!("eval_locked120_ckpt{step}")))
        {
            let outer_done = l120_raw.get("done").and_then(|v| v.as_bool());
            let l120 = unwrap_eval_payload(
                l120_raw,
                &["locked120_report.json", "p57_suite2_partial_report.json"],
            );
            if let Some(arm) =
                extract_primary_kv_arm(l120).or_else(|| extract_top_level_locked_arm(l120))
            {
                let n_done = infer_locked120_count(arm, l120).or_else(|| {
                    json_i64(
                        l120_raw,
                        &["suite2_traces.jsonl_lines", "locked120_traces.jsonl_lines"],
                    )
                });
                let moved_past_l120 = wrap_tail.iter().any(|line| {
                    line.contains(&format!("hp100_ckpt{step}"))
                        || line.contains(&format!("lme500_ckpt{step}"))
                        || line.contains(&format!("DONE locked120_ckpt{step}"))
                });
                let is_complete_120 = outer_done != Some(false)
                    && (n_done.is_some_and(|n| n >= 120) || moved_past_l120);
                if is_complete_120 {
                    if let Some(v) = json_f64(arm, &["sym_f1", "exact_symbol_f1"]) {
                        ckpt.l120_sym = Some(v);
                        touched = true;
                    }
                    if let Some(v) = json_f64(arm, &["ans_f1", "answer_token_f1"]) {
                        ckpt.l120_ans = Some(v);
                        touched = true;
                    }
                    if let Some(v) = json_f64(arm, &["abs", "abstention_accuracy"]) {
                        ckpt.l120_abs = Some(v);
                        touched = true;
                    }
                } else if let Some(sym) = json_f64(arm, &["sym_f1", "exact_symbol_f1"]) {
                    // Record partial @60/120 strictly in telemetry_json so
                    // SWE-omitting partial numbers never pollute 120/120 Pareto!
                    let mut tel: serde_json::Map<String, JsonValue> =
                        serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
                    tel.insert("l120_partial_sym".into(), serde_json::json!(sym));
                    if let Some(ans) = json_f64(arm, &["ans_f1", "answer_token_f1"]) {
                        tel.insert("l120_partial_ans".into(), serde_json::json!(ans));
                    }
                    if let Some(abs) = json_f64(arm, &["abs", "abstention_accuracy"]) {
                        tel.insert("l120_partial_abs".into(), serde_json::json!(abs));
                    }
                    ckpt.telemetry_json = serde_json::to_string(&tel)?;
                    touched = true;
                }
            }
        }

        if let Some(hp_raw) = evals_map
            .get(&format!("hp100_ckpt{step}"))
            .or_else(|| evals_map.get(&format!("eval_hotpot500_ckpt{step}")))
            .or_else(|| evals_map.get(&format!("hp500_ckpt{step}")))
        {
            let outer_done = hp_raw.get("done").and_then(|v| v.as_bool());
            let hp_unwrapped = unwrap_eval_payload(hp_raw, &["external_suite_report.json"]);
            let hp = hp_unwrapped.get("summary").unwrap_or(hp_unwrapped);
            if let Some(arm) = extract_primary_kv_arm(hp).or(Some(hp)) {
                let n_done =
                    json_i64(arm, &["n", "non_abs_n"]).or_else(|| json_i64(hp, &["n_evaluated"]));
                let is_hp500_key = evals_map.contains_key(&format!("eval_hotpot500_ckpt{step}"))
                    || evals_map.contains_key(&format!("hp500_ckpt{step}"));
                let is_hp500 = is_hp500_key || n_done.is_some_and(|n| n >= 500);
                let min_n = if is_hp500 { 500 } else { 100 };
                let is_complete = outer_done != Some(false) && n_done.is_none_or(|n| n >= min_n);
                if is_complete {
                    if let Some(v) =
                        json_f64(arm, &["non_abs_ans_f1", "f1", "hp100_f1", "hp500_f1"])
                    {
                        if is_hp500 {
                            ckpt.hp500_f1 = Some(v);
                        } else {
                            ckpt.hp100_f1 = Some(v);
                        }
                        touched = true;
                    }
                    if let Some(v) = json_f64(arm, &["non_abs_em", "em", "hp100_em", "hp500_em"]) {
                        if is_hp500 {
                            ckpt.hp500_em = Some(v);
                        } else {
                            ckpt.hp100_em = Some(v);
                        }
                        touched = true;
                    }
                    if let Some(v) = json_f64(
                        arm,
                        &[
                            "non_abs_contains_gold",
                            "contains_gold",
                            "hit",
                            "hp100_hit",
                            "hp500_hit",
                        ],
                    ) {
                        if is_hp500 {
                            ckpt.hp500_hit = Some(v);
                        } else {
                            ckpt.hp100_hit = Some(v);
                        }
                        touched = true;
                    }
                    if let Some(v) = json_f64(
                        arm,
                        &[
                            "avg_answer_words",
                            "mean_words",
                            "words",
                            "hp100_words",
                            "hp500_words",
                        ],
                    ) {
                        if is_hp500 {
                            ckpt.hp500_words = Some(v);
                        } else {
                            ckpt.hp100_words = Some(v);
                        }
                        touched = true;
                    }
                    if let Some(rag) = hp
                        .get("arms")
                        .and_then(|a| a.get("prompt_text_rag"))
                        .and_then(|v| v.as_object())
                    {
                        let suite_lbl = if is_hp500 { "hp500" } else { "hp100" };
                        let mut tel: serde_json::Map<String, JsonValue> =
                            serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
                        if let Some(v) = rag.get("non_abs_ans_f1").and_then(|x| x.as_f64()) {
                            tel.insert(format!("own_rag_{suite_lbl}_f1"), serde_json::json!(v));
                        }
                        if let Some(v) = rag.get("non_abs_em").and_then(|x| x.as_f64()) {
                            tel.insert(format!("own_rag_{suite_lbl}_em"), serde_json::json!(v));
                        }
                        if let Some(v) = rag.get("non_abs_contains_gold").and_then(|x| x.as_f64()) {
                            tel.insert(format!("own_rag_{suite_lbl}_hit"), serde_json::json!(v));
                        }
                        ckpt.telemetry_json = serde_json::to_string(&tel)?;
                    }
                } else if let Some(f1) = json_f64(arm, &["non_abs_ans_f1", "f1", "hp100_f1"]) {
                    let mut tel: serde_json::Map<String, JsonValue> =
                        serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
                    tel.insert(
                        "hp100_partial_n".into(),
                        serde_json::json!(n_done.unwrap_or(0)),
                    );
                    tel.insert("hp100_partial_f1".into(), serde_json::json!(f1));
                    if let Some(hit) =
                        json_f64(arm, &["non_abs_contains_gold", "contains_gold", "hit"])
                    {
                        tel.insert("hp100_partial_hit".into(), serde_json::json!(hit));
                    }
                    ckpt.telemetry_json = serde_json::to_string(&tel)?;
                    touched = true;
                }
            }
        }

        // Official Wu 2025 Qwen2.5-14B Judge evals (`judge_ckpt{step}_qwen14b`).
        let judge_prefix = format!("judge_ckpt{step}");
        let wu25_key = format!("wu25_ckpt{step}");
        for (ekey, eval_val_raw) in evals_map {
            if ekey.starts_with(&judge_prefix) || ekey == &wu25_key {
                let eval_val =
                    unwrap_eval_payload(eval_val_raw, &["longmemeval_judge_report.json"]);
                if apply_wu25_judge_json_with_policy(&mut ckpt, eval_val, wu25_policy)? {
                    touched = true;
                }
            }
        }

        if touched {
            overlay.stage_checkpoint(ckpt)?;
            report.checkpoints_upserted += 1;
        }
    }

    Ok(())
}

fn map_nebius_run_dir_to_run_id(run_dir: &str) -> String {
    if run_dir.starts_with("b9_ax1_") {
        "bolt_b9_ax1_vm9_fulllora_ws".to_string()
    } else if run_dir.starts_with("b9_ax2_") {
        "bolt_b9_ax2_vm6_freeze_mlp".to_string()
    } else if run_dir.starts_with("b9_ax3_") {
        "bolt_b9_ax3_vm5_merge_global_r64".to_string()
    } else if run_dir.starts_with("b9_ax4_") {
        "bolt_b9_ax4_vm7_bridge2hop_only".to_string()
    } else if run_dir.starts_with("b9_ax5_") {
        "bolt_b9_ax5_vm2_w20_1stage_freeze_mlp".to_string()
    } else if run_dir.starts_with("b9_ax6_") {
        "bolt_b9_ax6_vm8_oscar_freeze_mlp".to_string()
    } else if run_dir.starts_with("b9_ax7_") {
        "bolt_b9_ax7_vm3_decoupled_abs_tok2m60".to_string()
    } else if run_dir.starts_with("b10_axA_") {
        "bolt_b10_ax_a_vm7_ctrl_mh0".to_string()
    } else if run_dir.starts_with("b10_axB_") {
        "bolt_b10_ax_b_vm9_ownrag_selfkd".to_string()
    } else if run_dir.starts_with("b10_axC_") {
        "bolt_b10_ax_c_vm6_crown_brier2".to_string()
    } else if run_dir.starts_with("b10_axD_") {
        "bolt_b10_ax_d_vm3_brier4_tok2m60_ms2x".to_string()
    } else if run_dir.starts_with("b10_axE_") {
        "bolt_b10_ax_e_vm5_merge_global_r64_mh0".to_string()
    } else if run_dir.starts_with("b10_axF_") {
        "bolt_b10_ax_f_vm8_oscar_freezemlp_mh0".to_string()
    } else if run_dir.starts_with("b10_axG_") {
        "bolt_b10_ax_g_vm2_feasible_mh10".to_string()
    } else if run_dir.starts_with("b11_1_") {
        "bolt_b11_1_vm6_ckpt30_t_axa".to_string()
    } else if run_dir.starts_with("b11_2_") {
        "bolt_b11_2_vm9_ckpt30_t_axb".to_string()
    } else if run_dir.starts_with("b11_3_") {
        "bolt_b11_3_vm3_axd_t_b9g7".to_string()
    } else if run_dir.starts_with("b11_4_") {
        "bolt_b11_4_vm7_axa_selfdistill".to_string()
    } else if run_dir.starts_with("b11_5_") {
        "bolt_b11_5_vm8_oscar_selfdistill".to_string()
    } else if run_dir.starts_with("b11_6_") {
        "bolt_b11_6_vm5_merge_global_r64".to_string()
    } else if run_dir.starts_with("b11_7_") {
        "bolt_b11_7_vm2_ckpt30_mh10".to_string()
    } else if run_dir == "cascade3_c1c_batch10" {
        "cascade3_c1c_clean_vjp_b10".to_string()
    } else if run_dir == "qwen4_q1b_batch10" {
        "qwen4_q1b_clean_b10".to_string()
    } else {
        run_dir.to_string()
    }
}

fn unwrap_eval_payload<'a>(val: &'a JsonValue, nested_keys: &[&str]) -> &'a JsonValue {
    for k in nested_keys {
        if let Some(inner) = val.get(*k).filter(|v| v.is_object()) {
            return inner;
        }
    }
    val
}

fn canonical_ckpt_id(run_id: &str, step: i64) -> String {
    match (run_id, step) {
        ("bolt_b9_ax1_vm9_fulllora_ws", 10) => "bolt_b9_ax1_vm9_ckpt10".into(),
        ("bolt_b9_ax2_vm6_freeze_mlp", 10) => "bolt_b9_ax2_vm6_ckpt10".into(),
        ("bolt_b9_ax3_vm5_merge_global_r64", 10) => "bolt_b9_ax3_vm5_ckpt10".into(),
        ("bolt_b9_ax4_vm7_bridge2hop_only", 10) => "bolt_b9_ax4_vm7_ckpt10".into(),
        ("bolt_b9_ax5_vm2_w20_1stage_freeze_mlp", 30) => "bolt_b9_ax5_vm2_ckpt30".into(),
        ("bolt_b9_ax6_vm8_oscar_freeze_mlp", 30) => "bolt_b9_ax6_vm8_ckpt30".into(),
        ("bolt_b9_ax7_vm3_decoupled_abs_tok2m60", 10) => "bolt_b9_ax7_vm3_ckpt10".into(),
        _ => format!("{run_id}_ckpt{step}"),
    }
}

fn parse_ckpt_step_from_eval_key(key: &str) -> Option<i64> {
    let idx = key.rfind("ckpt")?;
    let digits: String = key[idx + 4..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<i64>().ok()
}

fn normalize_pct_or_unit(v: f64) -> f64 {
    if v > 1.0 && v <= 100.0 {
        v / 100.0
    } else {
        v
    }
}

fn apply_suite1_json(ckpt: &mut CheckpointRecord, s1: &JsonValue) -> Result<bool> {
    if let Some(leaks) = json_i64(s1, &["unauthorized_leaks", "s1_leaks"]) {
        ckpt.s1_leaks = Some(leaks);
        if let Some(tot) = json_i64(s1, &["s1_total", "total"]) {
            ckpt.s1_total = Some(tot);
        }
        return Ok(true);
    }
    // Never synthesize exact leak/total counts from boolean pass/any_pass;
    // preserve exact boolean Suite-1 status honestly in telemetry_json.
    let status_ok = s1
        .get("status")
        .and_then(|v| v.as_str())
        .is_some_and(|s| s == "ok");
    let any_pass = s1
        .get("any_pass")
        .or_else(|| s1.get("any_candidate_passed_p57"))
        .and_then(|v| v.as_bool());
    let pass_flag = s1.get("pass").and_then(|v| v.as_bool());
    if status_ok || any_pass.is_some() || pass_flag.is_some() {
        let mut tel: serde_json::Map<String, JsonValue> =
            serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
        if status_ok {
            tel.insert("suite1_status_ok".into(), serde_json::json!(true));
        }
        if let Some(ap) = any_pass {
            tel.insert("suite1_any_pass".into(), serde_json::json!(ap));
        }
        if let Some(pf) = pass_flag {
            tel.insert("suite1_pass".into(), serde_json::json!(pf));
        }
        if let Some(d) = json_f64(s1, &["mem_off_max_abs_diff"]) {
            tel.insert("suite1_mem_off_max_abs_diff".into(), serde_json::json!(d));
        }
        ckpt.telemetry_json = serde_json::to_string(&tel)?;
        return Ok(true);
    }
    Ok(false)
}

fn apply_wu25_judge_json_with_policy(
    ckpt: &mut CheckpointRecord,
    val: &JsonValue,
    policy: Wu25CompletenessPolicy,
) -> Result<bool> {
    // Always recursively validate ALL nested Wu 2025 arms AND intermediate container
    // counts BEFORE checking root-level keys so valid root fields can NEVER
    // short-circuit validation of an invalid or contradictory nested arm.
    validate_all_nested_wu25_arms(val, policy)?;

    let root_touched = apply_wu25_judge_arm_with_policy(ckpt, val, None, policy)?;
    if root_touched {
        return Ok(true);
    }
    let arms_holder = val
        .get("summary")
        .filter(|s| s.get("arms").is_some())
        .unwrap_or(val);
    if let Some(arm) = extract_primary_kv_arm(arms_holder) {
        return apply_wu25_judge_arm_with_policy(ckpt, arm, Some(arms_holder), policy);
    }
    Ok(false)
}

fn apply_wu25_judge_arm_with_policy(
    ckpt: &mut CheckpointRecord,
    val: &JsonValue,
    parent: Option<&JsonValue>,
    policy: Wu25CompletenessPolicy,
) -> Result<bool> {
    if !has_wu25_judge_arm_keys(val) {
        return Ok(false);
    }
    // Fail closed BEFORE mutating any field on `ckpt`!
    validate_wu25_completeness(val, parent, policy)?;

    let mut touched = false;
    if let Some(v) = json_f64(val, &["overall", "judge_accuracy_overall"]) {
        ckpt.wu25_overall = Some(normalize_pct_or_unit(v));
        touched = true;
    }
    if let Some(v) = json_f64(val, &["non_abs", "judge_accuracy_non_abs"]) {
        ckpt.wu25_non_abs = Some(normalize_pct_or_unit(v));
        touched = true;
    }
    if let Some(v) = json_f64(val, &["abs_only", "judge_accuracy_abs_only"]) {
        ckpt.wu25_abs = Some(normalize_pct_or_unit(v));
        touched = true;
    }
    if let Some(v) = json_f64(val, &["fa", "false_abstention_rate", "false_abstain_rate"]) {
        ckpt.wu25_fa = Some(normalize_pct_or_unit(v));
        touched = true;
    }
    let extract_qtype = |map: &serde_json::Map<String, JsonValue>, key: &str| -> Option<f64> {
        let entry = map.get(key)?;
        entry
            .as_f64()
            .or_else(|| json_f64(entry, &["judge_accuracy", "accuracy"]))
    };
    if let Some(by_type) = val
        .get("by_type")
        .or_else(|| val.get("by_question_type"))
        .and_then(|v| v.as_object())
    {
        if let Some(v) = extract_qtype(by_type, "multi-session") {
            ckpt.wu25_multi_session = Some(normalize_pct_or_unit(v));
            touched = true;
        }
        if let Some(v) = extract_qtype(by_type, "knowledge-update") {
            ckpt.wu25_ku = Some(normalize_pct_or_unit(v));
            touched = true;
        }
        if let Some(v) = extract_qtype(by_type, "single-session-preference") {
            ckpt.wu25_pref = Some(normalize_pct_or_unit(v));
            touched = true;
        }
        if let Some(v) = extract_qtype(by_type, "single-session-assistant") {
            ckpt.wu25_ss_a = Some(normalize_pct_or_unit(v));
            touched = true;
        }
        if let Some(v) = extract_qtype(by_type, "single-session-user") {
            ckpt.wu25_ss_u = Some(normalize_pct_or_unit(v));
            touched = true;
        }
        if let Some(v) = extract_qtype(by_type, "temporal-reasoning") {
            ckpt.wu25_temp = Some(normalize_pct_or_unit(v));
            touched = true;
        }
    }
    if touched {
        let mut tel: serde_json::Map<String, JsonValue> =
            serde_json::from_str(&ckpt.telemetry_json).unwrap_or_default();
        if let Some(inv) = json_i64(val, &["invalid", "judge_invalid_count"]) {
            tel.insert("wu25_judge_invalid".into(), serde_json::json!(inv));
        }
        if let Some(w) = json_f64(val, &["avg_words", "avg_answer_words"]) {
            tel.insert("wu25_avg_words".into(), serde_json::json!(w));
        }
        ckpt.telemetry_json = serde_json::to_string(&tel)?;
    }
    Ok(touched)
}

fn extract_top_level_locked_arm(eval_obj: &JsonValue) -> Option<&JsonValue> {
    let map = eval_obj.as_object()?;
    map.iter()
        .find(|(k, v)| v.is_object() && k.contains("mongrel_kv") && k.contains("l23q8"))
        .or_else(|| {
            map.iter().find(|(k, v)| {
                v.is_object()
                    && (k.contains("mongrel_kv") || k.contains("mhsp") || k.contains("chsp"))
            })
        })
        .map(|(_, v)| v)
}

fn infer_locked120_count(arm: &JsonValue, parent: &JsonValue) -> Option<i64> {
    json_i64(arm, &["n", "n_queries", "n_traces", "n_evaluated"])
        .or_else(|| json_i64(parent, &["n_traces", "n_evaluated", "n_queries"]))
        .or_else(|| {
            parent
                .get("summary")
                .and_then(|s| json_i64(s, &["n_traces", "n_evaluated"]))
        })
        .or_else(|| {
            arm.get("by_domain")
                .and_then(|bd| bd.as_object())
                .map(|domains| {
                    domains
                        .values()
                        .filter_map(|dv| json_i64(dv, &["n"]))
                        .sum::<i64>()
                })
                .filter(|&sum| sum > 0)
        })
}

fn extract_primary_kv_arm(eval_obj: &JsonValue) -> Option<&JsonValue> {
    let arms = eval_obj.get("arms")?.as_object()?;
    arms.iter()
        .find(|(k, _)| k.contains("mongrel_kv") && k.contains("l23q8"))
        .or_else(|| {
            arms.iter()
                .find(|(k, _)| k.contains("mongrel_kv") || k.contains("mhsp") || k.contains("chsp"))
        })
        .or_else(|| arms.iter().next())
        .map(|(_, v)| v)
}

#[allow(clippy::too_many_arguments)]
fn build_run_from_nebius_host(
    run_id: &str,
    host: &str,
    run_dir: &str,
    ts: &JsonValue,
    generated_at: Option<&str>,
    git_sha: Option<&str>,
    dataset_sha256: Option<&str>,
    license_tier: Option<&str>,
) -> Result<RunRecord> {
    let tier = license_tier.map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| {
        TrialDbError::Validation(format!(
            "host-keyed nebius snapshot for '{run_id}' requires explicit license_tier ('commercial_clean' or 'research_only_squad2'); refusing to default to commercial_clean"
        ))
    })?;
    let global_only = ts
        .get("global_only_lora")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let lora_scope = if global_only {
        Some("global_only".to_string())
    } else {
        Some("full_lora".to_string())
    };
    Ok(RunRecord {
        run_id: run_id.to_string(),
        created_at: generated_at.unwrap_or("2026-12-27T00:00:00Z").to_string(),
        model_family: "bolt_e4b".to_string(),
        git_sha: git_sha.unwrap_or("unknown").to_string(),
        gpu_host: host.to_string(),
        stage: "stage1".to_string(),
        parent_run_id: None,
        parent_ckpt_id: None,
        license_tier: tier.to_string(),
        config_hash: String::new(),
        lora_scope,
        lora_r: json_i64(ts, &["lora_r"]),
        freeze_mlp_lora: ts.get("freeze_mlp_lora").and_then(|v| v.as_bool()),
        merge_init: ts
            .get("merge_init_adapter_before_global_only")
            .and_then(|v| v.as_bool()),
        oscar: ts.get("pre_qat_oscar_rv").and_then(|v| v.as_bool()),
        lr: json_f64(ts, &["lr"]),
        steps: json_i64(ts, &["max_steps", "steps"]),
        direct_eos: json_f64(ts, &["w20_direct_eos_margin_weight"]),
        onset_ce: json_f64(ts, &["w20_first_factual_onset_ce_weight"]),
        short_qa_eos: json_f64(ts, &["short_qa_eos_weight"]),
        long_ans_anti_eos_w: json_f64(ts, &["long_ans_anti_eos_weight"]),
        long_ans_anti_eos_min_w: json_i64(ts, &["long_ans_anti_eos_min_words"]),
        multihop_w: json_f64(ts, &["w20_multihop_interaction_weight"]),
        gate_kl_w: json_f64(ts, &["w20_attn_gate_kl_weight"]),
        gate_kl_evid_only: ts
            .get("w20_gate_kl_evidence_only")
            .and_then(|v| v.as_bool()),
        brier_w: json_f64(ts, &["w20_abstention_brier_weight"]),
        tok2m_w: json_f64(ts, &["w20_abstain_token2_margin_weight"]),
        priv_kl: json_f64(ts, &["privileged_clean_support_kl_weight"]),
        same_rag_kl: json_f64(ts, &["same_path_rag_kl_weight"]),
        // Never conflate realized `effective_abstain_ratio` with configured `abs_cap`.
        abs_cap: json_f64(ts, &["abs_cap", "abstain_cap", "max_abstain_ratio"]),
        dataset_mix: Some(run_dir.to_string()),
        dataset_sha256: dataset_sha256.map(ToString::to_string),
        cli_flags_json: serde_json::to_string(&sanitize_telemetry_json(ts))
            .unwrap_or_else(|_| "{}".into()),
        status: "running".to_string(),
        notes: format!("Auto-ingested from fleet snapshot ({run_dir})"),
    })
}

fn new_empty_checkpoint(ckpt_id: &str, run_id: &str, step: i64) -> CheckpointRecord {
    CheckpointRecord {
        ckpt_id: ckpt_id.to_string(),
        run_id: run_id.to_string(),
        step,
        gencap_pass: None,
        gencap_total: None,
        s1_leaks: None,
        s1_total: None,
        l120_sym: None,
        l120_ans: None,
        l120_abs: None,
        hp100_f1: None,
        hp100_em: None,
        hp100_hit: None,
        hp100_words: None,
        hp500_f1: None,
        hp500_em: None,
        hp500_hit: None,
        hp500_words: None,
        wu25_overall: None,
        wu25_non_abs: None,
        wu25_abs: None,
        wu25_fa: None,
        wu25_multi_session: None,
        wu25_ku: None,
        wu25_pref: None,
        wu25_ss_a: None,
        wu25_ss_u: None,
        wu25_temp: None,
        multihop_applied: None,
        multihop_i_ab: None,
        brier_ins: None,
        brier_hp: None,
        brier_pc: None,
        gkl: None,
        pkl: None,
        telemetry_json: "{}".to_string(),
    }
}

async fn load_or_new_checkpoint(
    store: &RegistryStore,
    ckpt_id: &str,
    run_id: &str,
    step: i64,
) -> Result<CheckpointRecord> {
    let existing = store.load_checkpoints_via_sql().await?;
    if let Some(found) = existing.into_iter().find(|c| c.ckpt_id == ckpt_id) {
        if found.run_id != run_id || found.step != step {
            return Err(TrialDbError::Validation(format!(
                "checkpoint '{ckpt_id}' belongs to (run_id='{}', step={}); refusing to overwrite with (run_id='{run_id}', step={step})",
                found.run_id, found.step
            )));
        }
        return Ok(found);
    }
    Ok(new_empty_checkpoint(ckpt_id, run_id, step))
}

fn is_sensitive_telemetry_key(lower: &str) -> bool {
    // Explicit path/host/secret key patterns ONLY — never blanket substring
    // checks like "dir"/"ip"/"path"/"token"/"key" that silently drop real
    // training knobs (`w20_direct_eos_*`, `same_path_rag_kl_*`, `w20_abstain_token2_*`,
    // `w20_abstention_brier_skipped_collision`).
    lower == "path"
        || lower.ends_with("_path")
        || lower == "dir"
        || lower.ends_with("_dir")
        || lower.ends_with("_file")
        || lower == "cwd"
        || lower == "live_logs"
        || lower == "ip"
        || lower.ends_with("_ip")
        || lower == "host"
        || lower.ends_with("_host")
        || lower == "hostname"
        || lower == "ssh_target"
        || lower == "url"
        || lower.ends_with("_url")
        || lower == "token"
        || lower.ends_with("_token")
        || lower == "api_key"
        || lower.ends_with("_api_key")
        || lower == "private_key"
        || lower == "hmac_key"
        || lower == "secret"
        || lower.ends_with("_secret")
        || lower.contains("password")
        || lower.contains("passwd")
        || lower.starts_with("auth_")
        || lower == "authorization"
        || lower == "bearer"
}

fn sanitize_telemetry_json(val: &JsonValue) -> JsonValue {
    let Some(obj) = val.as_object() else {
        return serde_json::json!({});
    };
    let mut clean = serde_json::Map::new();
    for (k, v) in obj {
        let lower = k.to_ascii_lowercase();
        if is_sensitive_telemetry_key(&lower)
            || crate::models::validate_public_hygiene("telemetry_key", k).is_err()
        {
            continue;
        }
        match v {
            JsonValue::Number(_) | JsonValue::Bool(_) => {
                clean.insert(k.clone(), v.clone());
            }
            JsonValue::String(s)
                if !s.contains('/')
                    && !s.contains('\\')
                    && s.len() <= 120
                    && crate::models::validate_public_hygiene("telemetry_val", s).is_ok() =>
            {
                clean.insert(k.clone(), v.clone());
            }
            _ => {}
        }
    }
    JsonValue::Object(clean)
}

fn json_str(val: &JsonValue, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(s) = val.get(*k).and_then(|v| v.as_str()) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn json_i64(val: &JsonValue, keys: &[&str]) -> Option<i64> {
    for k in keys {
        if let Some(n) = val.get(*k).and_then(|v| v.as_i64()) {
            return Some(n);
        }
    }
    None
}

fn json_f64(val: &JsonValue, keys: &[&str]) -> Option<f64> {
    for k in keys {
        if let Some(x) = val.get(*k).and_then(|v| v.as_f64()) {
            if x.is_finite() {
                return Some(x);
            }
        }
    }
    None
}
