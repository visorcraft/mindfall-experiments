use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::{Result, TrialDbError};
use crate::models::{
    parse_model_family_alias, validate_commercial_provenance, validate_public_hygiene,
    CheckpointRecord, KnobDiff, KnobsSpec, RetiredHypothesisRecord, RunRecord, VALID_LICENSE_TIERS,
    VALID_STAGES,
};
use crate::store::RegistryStore;

pub const DEFAULT_MICROSWEEP_THRESHOLD: f64 = 0.25;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorOutcomeSummary {
    pub ckpt_id: String,
    pub step: i64,
    pub gencap: Option<String>,
    pub s1_leaks: Option<i64>,
    pub l120_sym: Option<f64>,
    pub hp100_f1: Option<f64>,
    pub hp100_hit: Option<f64>,
    pub hp500_f1: Option<f64>,
    pub hp500_hit: Option<f64>,
    pub wu25_overall: Option<f64>,
    pub wu25_abs: Option<f64>,
    pub wu25_fa: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NearestPriorRun {
    pub run_id: String,
    pub status: String,
    pub license_tier: String,
    pub exact_hash_match: bool,
    pub normalized_distance: f64,
    pub diffs: Vec<KnobDiff>,
    pub best_outcome: Option<PriorOutcomeSummary>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetiredRuleViolation {
    pub hyp_id: String,
    pub name: String,
    pub evidence_run_ids: String,
    pub do_not_repeat_rule: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DedupCheckReport {
    pub model_family: String,
    pub stage: String,
    pub candidate_config_hash: String,
    pub threshold: f64,
    pub passed: bool,
    pub exact_duplicate: bool,
    pub micro_sweep_blocked: bool,
    pub retired_violations: Vec<RetiredRuleViolation>,
    pub nearest_runs: Vec<NearestPriorRun>,
}

impl DedupCheckReport {
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        let verdict = if self.passed {
            "PASS (CLEARED TO LAUNCH)"
        } else {
            "BLOCKED (FAIL-CLOSED PRE-LAUNCH GUARD)"
        };
        out.push_str(&format!(
            "## Pre-Launch Dedup & Hypothesis Guard: {verdict}\n\n"
        ));
        out.push_str(&format!(
            "- **Model family:** `{}` | **Stage:** `{}`\n",
            self.model_family, self.stage
        ));
        out.push_str(&format!(
            "- **Canonical `config_hash`:** `{}`\n",
            self.candidate_config_hash
        ));
        out.push_str(&format!(
            "- **Micro-sweep threshold:** `{:.3}` | **Exact duplicate:** `{}` | **Micro-sweep blocked:** `{}`\n\n",
            self.threshold, self.exact_duplicate, self.micro_sweep_blocked
        ));

        if !self.retired_violations.is_empty() {
            out.push_str("### Retired Hypothesis / Hard-Law Violations\n\n");
            for v in &self.retired_violations {
                out.push_str(&format!(
                    "- **[{} — {}]** ({})\n  - Evidence runs: `{}`\n  - Rule: {}\n",
                    v.hyp_id, v.name, v.detail, v.evidence_run_ids, v.do_not_repeat_rule
                ));
            }
            out.push('\n');
        }

        if self.nearest_runs.is_empty() {
            out.push_str("_No prior runs registered for this model family._\n");
        } else {
            out.push_str("### Nearest Prior Runs\n\n");
            for near in &self.nearest_runs {
                out.push_str(&format!(
                    "- **`{}`** (`{}`, `{}`) — distance **`{:.3}`**{}\n",
                    near.run_id,
                    near.status,
                    near.license_tier,
                    near.normalized_distance,
                    if near.exact_hash_match {
                        " **[EXACT CONFIG_HASH DUPLICATE]**"
                    } else if near.normalized_distance <= self.threshold {
                        " **[MICRO-SWEEP <= THRESHOLD]**"
                    } else {
                        ""
                    }
                ));
                if let Some(o) = &near.best_outcome {
                    let mut metrics = Vec::new();
                    if let Some(g) = &o.gencap {
                        metrics.push(format!("gencap={g}"));
                    }
                    if let Some(s1) = o.s1_leaks {
                        metrics.push(format!("S1_leaks={s1}"));
                    }
                    if let Some(v) = o.l120_sym {
                        metrics.push(format!("L120={v:.4}"));
                    }
                    if let Some(v) = o.hp100_f1 {
                        metrics.push(format!("HP100_F1={v:.4}"));
                    }
                    if let Some(v) = o.hp100_hit {
                        metrics.push(format!("HP100_hit={:.1}%", v * 100.0));
                    }
                    if let Some(v) = o.hp500_hit {
                        metrics.push(format!("HP500_hit={:.1}%", v * 100.0));
                    }
                    if let Some(v) = o.wu25_overall {
                        metrics.push(format!("Wu25={:.2}%", v * 100.0));
                    }
                    if let Some(v) = o.wu25_abs {
                        metrics.push(format!("_abs={:.1}%", v * 100.0));
                    }
                    if let Some(v) = o.wu25_fa {
                        metrics.push(format!("FA={:.2}%", v * 100.0));
                    }
                    out.push_str(&format!(
                        "  - Prior outcome (`{}`, step {}): {}\n",
                        o.ckpt_id,
                        o.step,
                        if metrics.is_empty() {
                            "no evaluated metrics yet".to_string()
                        } else {
                            metrics.join(", ")
                        }
                    ));
                }
                if near.diffs.is_empty() {
                    out.push_str("  - Knob diffs: *(none — 100% identical)*\n");
                } else {
                    let diff_str: Vec<String> = near
                        .diffs
                        .iter()
                        .map(|d| {
                            format!(
                                "`{}`: `{}` -> `{}` (Δ={:.2})",
                                d.knob, d.prior, d.candidate, d.normalized_delta
                            )
                        })
                        .collect();
                    out.push_str(&format!("  - Knob diffs: {}\n", diff_str.join("; ")));
                }
            }
        }
        out
    }
}

/// Run the mandatory fail-closed pre-launch guard against the live MongrelDB registry.
pub async fn check_candidate(
    store: &RegistryStore,
    model_family: &str,
    knobs: &KnobsSpec,
    threshold: f64,
    top_k: usize,
) -> Result<DedupCheckReport> {
    let model_family = parse_model_family_alias(model_family)?;
    if !threshold.is_finite() || threshold < 0.0 {
        return Err(TrialDbError::Validation(format!(
            "invalid micro-sweep threshold '{threshold}' (must be finite and >= 0.0)"
        )));
    }
    let stage = knobs.stage.clone().unwrap_or_else(|| "stage1".to_string());
    if !VALID_STAGES.contains(&stage.as_str()) {
        return Err(TrialDbError::Validation(format!(
            "invalid stage '{stage}' (expected one of {VALID_STAGES:?})"
        )));
    }
    if let Some(tier) = knobs.license_tier.as_deref() {
        if !VALID_LICENSE_TIERS.contains(&tier) {
            return Err(TrialDbError::Validation(format!(
                "invalid license_tier '{tier}' (expected one of {VALID_LICENSE_TIERS:?})"
            )));
        }
    }
    if let Some(mix) = knobs.dataset_mix.as_deref() {
        validate_public_hygiene("candidate.dataset_mix", mix)?;
    }
    if let Some(parent) = knobs.parent_run_id.as_deref() {
        validate_public_hygiene("candidate.parent_run_id", parent)?;
    }
    if let Some(pck) = knobs.parent_ckpt_id.as_deref() {
        validate_public_hygiene("candidate.parent_ckpt_id", pck)?;
    }
    if let Some(scope) = knobs.lora_scope.as_deref() {
        validate_public_hygiene("candidate.lora_scope", scope)?;
    }
    if !knobs.extra_flags.is_empty() {
        let extra_json = serde_json::to_string(&knobs.extra_flags)?;
        validate_public_hygiene("candidate.extra_flags", &extra_json)?;
    }
    let candidate_hash =
        knobs.canonical_config_hash(model_family, &stage, knobs.parent_run_id.as_deref());

    let all_runs = store.load_runs_via_sql(None).await?;
    let prior_runs: Vec<&RunRecord> = all_runs
        .iter()
        .filter(|r| r.model_family == model_family)
        .collect();
    let run_index: HashMap<&str, &RunRecord> =
        all_runs.iter().map(|r| (r.run_id.as_str(), r)).collect();
    let all_ckpts = store.load_checkpoints_via_sql().await?;
    let hypotheses = store
        .load_retired_hypotheses_via_sql(Some(model_family))
        .await?;

    let best_ckpt_by_run = best_checkpoints_by_run(&all_ckpts);

    let mut normalized_cand = knobs.clone();
    normalized_cand.stage = Some(stage.clone());

    let mut scored: Vec<NearestPriorRun> = prior_runs
        .iter()
        .map(|run| score_against_prior(run, &normalized_cand, &candidate_hash, &best_ckpt_by_run))
        .collect();

    scored.sort_by(|a, b| {
        b.exact_hash_match
            .cmp(&a.exact_hash_match)
            .then_with(|| {
                a.normalized_distance
                    .partial_cmp(&b.normalized_distance)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.run_id.cmp(&b.run_id))
    });

    let exact_duplicate = scored.iter().any(|r| r.exact_hash_match);
    let micro_sweep_blocked = scored
        .iter()
        .any(|r| !r.exact_hash_match && r.normalized_distance <= threshold);
    let retired_violations = evaluate_retired_rules(
        model_family,
        &stage,
        &normalized_cand,
        &hypotheses,
        &run_index,
    );

    scored.truncate(top_k.max(1));

    let passed = !exact_duplicate && !micro_sweep_blocked && retired_violations.is_empty();

    Ok(DedupCheckReport {
        model_family: model_family.to_string(),
        stage,
        candidate_config_hash: candidate_hash,
        threshold,
        passed,
        exact_duplicate,
        micro_sweep_blocked,
        retired_violations,
        nearest_runs: scored,
    })
}

fn score_against_prior(
    prior: &RunRecord,
    candidate: &KnobsSpec,
    candidate_hash: &str,
    best_ckpts: &HashMap<String, &CheckpointRecord>,
) -> NearestPriorRun {
    let prior_knobs = prior.knobs();
    let (distance, diffs) = prior_knobs.normalized_distance(candidate);
    let exact_hash_match =
        prior.config_hash == candidate_hash || prior.compute_config_hash() == candidate_hash;

    let best_outcome = best_ckpts.get(&prior.run_id).map(|c| PriorOutcomeSummary {
        ckpt_id: c.ckpt_id.clone(),
        step: c.step,
        gencap: match (c.gencap_pass, c.gencap_total) {
            (Some(p), Some(t)) => Some(format!("{p}/{t}")),
            _ => None,
        },
        s1_leaks: c.s1_leaks,
        l120_sym: c.l120_sym,
        hp100_f1: c.hp100_f1,
        hp100_hit: c.hp100_hit,
        hp500_f1: c.hp500_f1,
        hp500_hit: c.hp500_hit,
        wu25_overall: c.wu25_overall,
        wu25_abs: c.wu25_abs,
        wu25_fa: c.wu25_fa,
    });

    NearestPriorRun {
        run_id: prior.run_id.clone(),
        status: prior.status.clone(),
        license_tier: prior.license_tier.clone(),
        exact_hash_match,
        normalized_distance: if exact_hash_match { 0.0 } else { distance },
        diffs,
        best_outcome,
        notes: prior.notes.clone(),
    }
}

pub fn best_checkpoints_by_run(ckpts: &[CheckpointRecord]) -> HashMap<String, &CheckpointRecord> {
    let mut map: HashMap<String, &CheckpointRecord> = HashMap::new();
    for ckpt in ckpts {
        let replace = match map.get(&ckpt.run_id) {
            None => true,
            Some(prev) => checkpoint_quality_key(ckpt) > checkpoint_quality_key(prev),
        };
        if replace {
            map.insert(ckpt.run_id.clone(), ckpt);
        }
    }
    map
}

fn checkpoint_quality_key(c: &CheckpointRecord) -> (u8, i64, i64) {
    let metric_count = [
        c.wu25_overall.is_some(),
        c.l120_sym.is_some(),
        c.hp100_f1.is_some() || c.hp500_f1.is_some(),
        c.gencap_pass.is_some(),
    ]
    .into_iter()
    .filter(|b| *b)
    .count() as u8;
    let wu_score = c.wu25_overall.map(|v| (v * 100_000.0) as i64).unwrap_or(-1);
    let l120_score = c.l120_sym.map(|v| (v * 100_000.0) as i64).unwrap_or(-1);
    (metric_count, wu_score.max(l120_score), c.step)
}

fn extra_bool(knobs: &KnobsSpec, key: &str) -> Option<bool> {
    knobs.extra_flags.get(key).and_then(|v| v.as_bool())
}

fn extra_f64(knobs: &KnobsSpec, key: &str) -> Option<f64> {
    knobs.extra_flags.get(key).and_then(|v| v.as_f64())
}

fn extra_str<'a>(knobs: &'a KnobsSpec, key: &str) -> Option<&'a str> {
    knobs.extra_flags.get(key).and_then(|v| v.as_str())
}

fn push_violation(
    violations: &mut Vec<RetiredRuleViolation>,
    hypotheses: &[RetiredHypothesisRecord],
    hyp_id: &str,
    fallback_name: &str,
    fallback_rule: &str,
    detail: String,
) {
    if let Some(h) = hypotheses.iter().find(|h| h.hyp_id == hyp_id) {
        violations.push(RetiredRuleViolation {
            hyp_id: h.hyp_id.clone(),
            name: h.name.clone(),
            evidence_run_ids: h.evidence_run_ids.clone(),
            do_not_repeat_rule: h.do_not_repeat_rule.clone(),
            detail,
        });
    } else {
        violations.push(RetiredRuleViolation {
            hyp_id: hyp_id.to_string(),
            name: fallback_name.to_string(),
            evidence_run_ids: "registry_guard".to_string(),
            do_not_repeat_rule: fallback_rule.to_string(),
            detail,
        });
    }
}

fn evaluate_retired_rules(
    model_family: &str,
    stage: &str,
    knobs: &KnobsSpec,
    hypotheses: &[RetiredHypothesisRecord],
    run_index: &HashMap<&str, &RunRecord>,
) -> Vec<RetiredRuleViolation> {
    let mut violations = Vec::new();
    let mix_lower = knobs
        .dataset_mix
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();
    let parent_lower = knobs
        .parent_run_id
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();
    let license_tier = knobs.license_tier.as_deref().unwrap_or("commercial_clean");

    // HYP-001: Single shared commercial-clean provenance validator (dataset_mix,
    // transitive parent_run_id ancestry including unknown ancestors, and teacher/init adapters).
    for detail in validate_commercial_provenance(
        None,
        license_tier,
        knobs.dataset_mix.as_deref(),
        knobs.parent_run_id.as_deref(),
        &knobs.extra_flags,
        run_index,
    ) {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-001",
            "Non-commercial / CC-BY-SA third-party dataset under commercial_clean",
            "Never include non-commercial / CC-BY-SA third-party datasets, unverified ancestors, or non-commercial parent/teacher adapters in commercial_clean runs.",
            detail,
        );
    }

    // HYP-002: syn_tms forbidden on bolt_e4b
    if model_family == "bolt_e4b" && mix_lower.contains("syn_tms") {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-002",
            "Synthetic syn_tms templates on Bolt E4B",
            "Never include syn_tms in Bolt E4B training or DPO mixes.",
            format!(
                "dataset_mix='{}' includes retired syn_tms on bolt_e4b",
                mix_lower
            ),
        );
    }

    // HYP-003: Stage-1 priv_kl >= 4.0 (e.g., 6.0)
    if model_family == "bolt_e4b" && stage == "stage1" && knobs.priv_kl.unwrap_or(0.0) >= 4.0 {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-003",
            "Stage-1 priv_kl >= 4.0 (PrivKL6 S62 ceiling)",
            "Keep Bolt Stage-1 priv_kl <= 1.5 (recommended 0.50 or 0.0).",
            format!(
                "priv_kl={} >= 4.0 in bolt_e4b stage1",
                knobs.priv_kl.unwrap_or(0.0)
            ),
        );
    }

    // HYP-004: Unscoped direct_eos > 0 in Bolt Stage 1
    if model_family == "bolt_e4b"
        && stage == "stage1"
        && knobs.direct_eos.unwrap_or(0.0) > 0.0
        && extra_bool(knobs, "concise_losses_prose_only") != Some(true)
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-004",
            "Unscoped Stage-1 direct_eos_margin",
            "Never set direct_eos > 0 in Stage 1 without concise_losses_prose_only=true.",
            format!(
                "direct_eos={} without extra_flags.concise_losses_prose_only=true",
                knobs.direct_eos.unwrap_or(0.0)
            ),
        );
    }

    // HYP-005: 21-199w anti-EOS hole when direct_eos > 0
    if model_family == "bolt_e4b"
        && stage == "stage1"
        && knobs.direct_eos.unwrap_or(0.0) > 0.0
        && (knobs.long_ans_anti_eos_w.unwrap_or(0.0) <= 0.0
            || knobs.long_ans_anti_eos_min_w.unwrap_or(200) > 21)
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-005",
            "Unprotected 21-199w anti-EOS hole",
            "Whenever direct_eos > 0 in Stage 1, set long_ans_anti_eos_w > 0 and long_ans_anti_eos_min_w <= 21 (recommended 9).",
            format!(
                "direct_eos={} with long_ans_anti_eos_w={:?}, long_ans_anti_eos_min_w={:?}",
                knobs.direct_eos.unwrap_or(0.0),
                knobs.long_ans_anti_eos_w,
                knobs.long_ans_anti_eos_min_w
            ),
        );
    }

    // HYP-006: gate_kl_w > 0 without gate_kl_evid_only=true (Law 5)
    if model_family == "bolt_e4b"
        && knobs.gate_kl_w.unwrap_or(0.0) > 0.0
        && knobs.gate_kl_evid_only != Some(true)
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-006",
            "Gate KL without evidence-only masking (Law 5)",
            "Always pair gate_kl_w > 0 with gate_kl_evid_only=true.",
            format!(
                "gate_kl_w={} with gate_kl_evid_only={:?}",
                knobs.gate_kl_w.unwrap_or(0.0),
                knobs.gate_kl_evid_only
            ),
        );
    }

    // HYP-007: Law 1 — never warm-start W20+ from W16B/W19F
    if model_family == "bolt_e4b"
        && stage != "eval_only"
        && (parent_lower.contains("w16b") || parent_lower.contains("w19f"))
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-007",
            "Warm-starting W20+ from W16B/W19F (Law 1)",
            "Initialize Bolt runs from frozen Base, W20_CleanTextRAG_FromBase, or CleanRAG-lineage checkpoints, never W16B/W19F.",
            format!("parent_run_id='{}' inherits W16B/W19F verbosity/FA drift", parent_lower),
        );
    }

    // HYP-008: Lever #3 quant_margin_w > 0.01
    if let Some(qm) = extra_f64(knobs, "quant_margin_w") {
        if qm > 0.01 {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-008",
                "Over-weighted Lever #3 quant_margin_w > 0.01",
                "Cap --w20-quant-margin-weight <= 0.01.",
                format!("extra_flags.quant_margin_w={qm} exceeds 0.01 guardrail"),
            );
        }
    }

    // HYP-009: --plain-anchor-teacher base fails code_01
    if model_family == "bolt_e4b" && extra_str(knobs, "plain_anchor_teacher") == Some("base") {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-009",
            "plain_anchor_teacher=base regresses code_01",
            "Never set --plain-anchor-teacher base on Bolt E4B (base fails code_01 by -4.75 logits).",
            "extra_flags.plain_anchor_teacher='base' pulls toward base code_01 failure".into(),
        );
    }

    // HYP-010: Qwen4 folded OSCAR R_V NO-GO
    if model_family == "qwen4_35b" && knobs.oscar == Some(true) {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-010",
            "OSCAR folded orthogonal R_V on Qwen4 35B",
            "Never fold orthogonal OSCAR R_V into Qwen4 35B weights (per-channel sigmoid gate breaks commutation, cos=0.9304).",
            "oscar=true on qwen4_35b violates per-channel sigmoid gate commutation".into(),
        );
    }

    // HYP-011: GlobalOnly Stage-2 DPO lr <= 6e-6 under-cooks
    if model_family == "bolt_e4b"
        && stage == "stage2_dpo"
        && knobs.lora_scope.as_deref() == Some("global_only")
        && knobs.lr.is_some_and(|lr| lr > 0.0 && lr <= 6e-6)
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-011",
            "Under-cooked GlobalOnly Stage-2 DPO LR <= 6e-6",
            "Use lr=1.5e-5..2.0e-5 for GlobalOnly Stage-2 DPO (5e-6 under-cooks 4x).",
            format!("global_only stage2_dpo with lr={:?} <= 6e-6", knobs.lr),
        );
    }

    // HYP-012: High-abstention (>=15%) Stage-1 pool causes 24% FA collapse
    if model_family == "bolt_e4b" && stage == "stage1" && knobs.abs_cap.unwrap_or(0.0) >= 0.15 {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-012",
            "High-abstention (>=15%) Stage-1 batch ratio",
            "Keep Stage-1 abstention batch ratio <= 0.06 (separate prose_pos_only from extra-sft abs rows).",
            format!("abs_cap={} >= 0.15 causes ~24% false-abstention collapse", knobs.abs_cap.unwrap_or(0.0)),
        );
    }

    // HYP-013: Pre-Batch-10 Lever #4 multihop inclusion-exclusion saturation (i_ab ≈ -2.1)
    if model_family == "bolt_e4b"
        && stage == "stage1"
        && knobs.multihop_w.unwrap_or(0.0) > 0.0
        && extra_bool(knobs, "multihop_v2_body_only") != Some(true)
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-013",
            "Legacy Lever #4 inclusion-exclusion saturation (i_ab ≈ -2.1)",
            "Never run multihop_w > 0 with legacy NO_MEMORY_SYSTEM_PROMPT inclusion-exclusion; require fixed answer-body multihop_v2_body_only=true.",
            format!(
                "multihop_w={} without extra_flags.multihop_v2_body_only=true triggers saturated i_ab=-2.1 single-doc penalty",
                knobs.multihop_w.unwrap_or(0.0)
            ),
        );
    }

    // HYP-014: Cascade 3 near-miss / VJP without anti-FA Brier & anti-bare-cite-eos
    if model_family == "cascade3_30b"
        && stage == "stage1"
        && (mix_lower.contains("nearmiss")
            || extra_f64(knobs, "vjp_terms").unwrap_or(0.0) > 0.0
            || knobs.priv_kl.unwrap_or(0.0) > 0.0)
    {
        let missing_brier = knobs.brier_w.unwrap_or(0.0) <= 0.0
            && extra_f64(knobs, "hard_pos_brier_w").unwrap_or(0.0) <= 0.0;
        let missing_anti_bare_cite = extra_f64(knobs, "anti_bare_cite_eos_w").unwrap_or(0.0) <= 0.0;
        if missing_brier || missing_anti_bare_cite {
            let mut missing = Vec::new();
            if missing_brier {
                missing.push("brier_w/hard_pos_brier_w");
            }
            if missing_anti_bare_cite {
                missing.push("anti_bare_cite_eos_w");
            }
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-014",
                "Cascade 3 near-miss VJP without anti-FA Brier & anti-bare-cite-eos",
                "Pair Cascade 3 near-miss/VJP runs with --anti-bare-cite-eos-weight 0.35 + class-balanced hard-positive Brier + abstain Brier + tightened T1 anti-refusal UL.",
                format!(
                    "cascade3_30b stage1 near-miss/VJP missing {} (caused L120 explicit refusals and 22.8% HP500 bare-cite EOS on C1B_clean)",
                    missing.join(" + ")
                ),
            );
        }
    }

    // HYP-019: Unweighted 1:17 Brier class pooling (p*=5.6% trap)
    if model_family == "bolt_e4b"
        && stage == "stage1"
        && knobs.brier_w.unwrap_or(0.0) > 0.0
        && knobs.abs_cap.is_some_and(|c| c > 0.0 && c <= 0.06)
        && extra_f64(knobs, "brier_ins_w").unwrap_or(1.0) <= 1.0
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-019",
            "Unweighted 1:17 Brier class pooling (p*=5.6% trap)",
            "Set extra_flags.brier_ins_w > 1.0 (e.g. staged 2.0..8.0) whenever brier_w > 0 with abs_cap <= 0.06.",
            format!(
                "brier_w={} with abs_cap={} and brier_ins_w={} <= 1.0 pins equilibrium _abs near ~5.6%",
                knobs.brier_w.unwrap_or(0.0),
                knobs.abs_cap.unwrap_or(0.0),
                extra_f64(knobs, "brier_ins_w").unwrap_or(1.0)
            ),
        );
    }

    // HYP-020: scale_mode='proj' on uniform int4_g32 KV quantization
    if extra_str(knobs, "scale_mode").is_some_and(|s| s.eq_ignore_ascii_case("proj")) {
        let kv_preset = extra_str(knobs, "kv_preset")
            .unwrap_or("int4_g32")
            .to_ascii_lowercase();
        if kv_preset.contains("4") || kv_preset.contains("q4") || kv_preset.contains("int4") {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-020",
                "scale_mode='proj' on uniform int4_g32 KV quantization",
                "Never use scale_mode='proj' on uniform int4_g32; restrict to 'amax' or 'l2_norm'.",
                format!("scale_mode='proj' with kv_preset='{kv_preset}' inflates peak quantization error 300x"),
            );
        }
    }

    // HYP-021: Zero eval-benchmark leakage into training dataset_mix
    let eval_leak_markers = [
        "hotpot",
        "longmemeval",
        "2wiki",
        "wikimultihop",
        "locomo",
        "longbench",
        "locked_120",
        "locked_372",
        "memoryagentbench",
        "musique",
    ];
    if stage != "eval_only" {
        if let Some(marker) = eval_leak_markers.iter().find(|m| mix_lower.contains(**m)) {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-021",
                "Held-out evaluation benchmark leaked into training dataset_mix",
                "Never train on held-out evaluation splits (HotpotQA, LongMemEval-S, 2Wiki, LoCoMo, LongBench, locked_120/372, MemoryAgentBench, MuSiQue).",
                format!("dataset_mix='{mix_lower}' references held-out benchmark marker '{marker}'"),
            );
        }
    }

    // HYP-022: Stacked Batch 10/11 auxiliary onset losses + high teacher_kl (>=0.35)
    if model_family == "bolt_e4b" && stage == "stage1" {
        let tkl = extra_f64(knobs, "teacher_kl_weight")
            .or_else(|| extra_f64(knobs, "tkl"))
            .unwrap_or(0.0);
        let stacked_onset_count = [
            knobs.brier_w.unwrap_or(0.0) > 0.0,
            extra_f64(knobs, "v_hidden_kd_w").unwrap_or(0.0) > 0.0
                || extra_f64(knobs, "w20_v_hidden_kd_weight").unwrap_or(0.0) > 0.0,
            extra_bool(knobs, "teacher_kl_eos_prose_only") == Some(true),
            knobs.direct_eos.unwrap_or(0.0) > 0.0,
            knobs.onset_ce.unwrap_or(0.0) > 0.0,
        ]
        .into_iter()
        .filter(|b| *b)
        .count();
        if tkl >= 0.35 && stacked_onset_count >= 3 {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-022",
                "Stacked Batch 10/11 auxiliary onset losses + high teacher_kl (0.40..0.50)",
                "Drop competing onset losses (brier, v_hidden_kd, eosprose, direct_eos, onset_ce) and keep teacher_kl <= 0.15 when distilling into Bolt KV readers.",
                format!(
                    "teacher_kl_weight={tkl} combined with {stacked_onset_count} stacked onset losses regresses multi-session/temporal Wu25 by -6..-14 Qs even at <1% FA"
                ),
            );
        }
    }

    // HYP-023: Uncapped cf_mix_ratio >= 0.05 (v5_cf_train.jsonl is 42.86% abstentions)
    if model_family == "bolt_e4b" && stage == "stage1" {
        let cf_mix = extra_f64(knobs, "cf_mix_ratio").unwrap_or(0.0);
        if cf_mix >= 0.05 {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-023",
                "Uncapped cf_mix_ratio >= 0.05 injects >=2.14% abstention floor from v5_cf_train",
                "Keep cf_mix_ratio <= 0.02 (or filter abstain rows out of CF pool) and enforce post-mix effective_abstain_ratio <= 0.01.",
                format!(
                    "cf_mix_ratio={cf_mix} >= 0.05 leaks v5_cf_train's 42.86% abstention rate into training (b11_8 reached 7.92% effective abstention and 12.77% FA)"
                ),
            );
        }
    }

    // HYP-024: b11_extra_1x.jsonl (23.57% abstentions)
    if stage != "eval_only" {
        let extra_sft = extra_str(knobs, "extra_sft")
            .or_else(|| extra_str(knobs, "extra_sft_jsonl"))
            .unwrap_or("")
            .to_ascii_lowercase();
        if mix_lower.contains("b11_extra_1x") || extra_sft.contains("b11_extra_1x") {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-024",
                "High-abstention b11_extra_1x.jsonl (23.57% abstentions)",
                "Never include b11_extra_1x.jsonl in Bolt Stage-1/Step-2 training mixes; enforce post-mix effective_abstain_ratio <= 0.01.",
                "dataset_mix / extra_sft references b11_extra_1x.jsonl (23.57% abstention rate)".to_string(),
            );
        }
    }

    // HYP-026: Unfiltered cf_ul across non-OOD rows or >=70% terse 1-liner Step 2 batch fraction
    if model_family == "bolt_e4b" && stage == "stage1" {
        let cf_ul = extra_f64(knobs, "cf_unlikelihood_weight")
            .or_else(|| extra_f64(knobs, "cf_ul"))
            .unwrap_or(0.0);
        let cf_ul_ood_only = extra_bool(knobs, "cf_ul_ood_only") == Some(true);
        let terse_frac = extra_f64(knobs, "nearmiss_prose_qa_batch_fraction")
            .or_else(|| extra_f64(knobs, "nearmiss_batch_fraction"))
            .unwrap_or(0.0);
        if (cf_ul > 0.0 && !cf_ul_ood_only) || terse_frac >= 0.70 {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-026",
                "Unfiltered cf_ul across non-OOD rows or >=70% terse 1-liner batch fraction",
                "Gate cf_unlikelihood_weight strictly to raw_qa_format OOD rows (cf_ul_ood_only=true) and keep Step 2 terse batch fraction <= 0.50 with natural W20 prose.",
                format!(
                    "cf_unlikelihood_weight={cf_ul} (cf_ul_ood_only={cf_ul_ood_only}), nearmiss_prose_qa_batch_fraction={terse_frac} collapses L120 (0.3293->0.24) and multi-session (26.3%->15.8-18.8%)"
                ),
            );
        }
    }

    // HYP-027: Fresh-optimizer continuation from b5 with 10x global-attn LR or p10b shift=0 against W20
    if model_family == "bolt_e4b"
        && stage == "stage1"
        && knobs.parent_run_id.as_deref() == Some("bolt_b6_vm6_parent")
    {
        let global_mult = extra_f64(knobs, "global_attn_lr_mult").unwrap_or(1.0);
        let p10b_shift_zero = extra_f64(knobs, "p10b_decode_pos_shift") == Some(0.0)
            && extra_f64(knobs, "p10b_distill_attn_weight").unwrap_or(0.0) > 0.0;
        if global_mult >= 10.0 || p10b_shift_zero {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-027",
                "Fresh-optimizer continuation from b5 with 10x global-attn LR or p10b shift=0",
                "Do not warm-start b5 with fresh AdamW global_attn_lr_mult >= 10 or p10b shift=0 against weaker W20 KV; keep global_lr <= 4e-6 and drop p10b_attn (or train fresh from base).",
                format!(
                    "parent=bolt_b6_vm6_parent with global_attn_lr_mult={global_mult}, p10b_shift_zero={p10b_shift_zero} drops -12..-29 Qs below 211/500"
                ),
            );
        }
    }

    // HYP-028: Linear QR-SVD LoRA weight merge of b5 + W20
    if model_family == "bolt_e4b" {
        let variant = extra_str(knobs, "variant")
            .unwrap_or("")
            .to_ascii_lowercase();
        if variant.contains("linear_lora_merge") || mix_lower.contains("linear_lora_merge") {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-028",
                "Linear QR-SVD LoRA weight merge of b5 + W20",
                "Do not rely on linear LoRA weight merges of b5 + W20 (90/10=206, 85/15=201, 80/20=203, 70/30=199 — all below b5 211/500).",
                format!("variant/mix requests linear LoRA merge ('{variant}' / '{mix_lower}')"),
            );
        }
    }

    // HYP-029: --include-shared-readout-layers on Bolt E4B (100% no-op)
    if model_family == "bolt_e4b"
        && extra_bool(knobs, "include_shared_readout_layers") == Some(true)
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-029",
            "--include-shared-readout-layers is a 100% no-op on Bolt E4B",
            "Remove --include-shared-readout-layers on Bolt E4B: resolve_global_attention_layers already includes [29,35,41] whenever layer 23 is in scope (0 new params).",
            "extra_flags.include_shared_readout_layers=true adds 0 trainable parameters on Bolt E4B"
                .to_string(),
        );
    }

    // HYP-031 (code_audit_bug_guard): Static code inspection of Qwen4 Stage-2 flagged
    // unfiltered t_priv_logits on frozen Q1 as a suspected refusal-re-injection bug
    // (shared by Q1C-A and Q1C-B, not yet experimentally isolated; controlled Q1D ablation in flight).
    // Applies broadly to ALL qwen4_35b stage1 runs with priv_kl > 0 (including descendants of
    // qwen4_step_q1*, qwen4_q1b_*, qwen4_q1c_*, qwen4_q1d_*, etc.) unless refusal filtering is enabled.
    let priv_kl_filtered = extra_bool(knobs, "priv_kl_refusal_filtered") == Some(true)
        || extra_bool(knobs, "priv_kl_filter_refusals") == Some(true);
    if model_family == "qwen4_35b"
        && stage == "stage1"
        && knobs.priv_kl.unwrap_or(0.0) > 0.0
        && !priv_kl_filtered
    {
        push_violation(
            &mut violations,
            hypotheses,
            "HYP-031",
            "Code-audit bug guard: unfiltered priv_kl on frozen Q1 teacher for Qwen4",
            "Filter refusal prefixes from t_priv_logits (priv_kl_refusal_filtered=true / priv_kl_filter_refusals=true) whenever running priv_kl > 0 on Qwen4 (code-audit bug guard; controlled Q1D ablation in flight).",
            format!(
                "code_audit_bug_guard: qwen4_35b stage1 priv_kl={} (parent={:?}) without priv_kl_refusal_filtered=true / priv_kl_filter_refusals=true runs unfiltered teacher refusal logits on answerable rows (controlled Q1D ablation in flight)",
                knobs.priv_kl.unwrap_or(0.0),
                knobs.parent_run_id
            ),
        );
    }

    // HYP-037: Retired 5-layer Bolt scope (`fa_plus_22`, adding 512-tok SWA layer 22 at Q4)
    if model_family == "bolt_e4b" && stage != "eval_only" {
        let scope_flag = extra_str(knobs, "scope").unwrap_or("");
        let layer_bits = extra_str(knobs, "quantize_kv_layer_bits").unwrap_or("");
        let is_fa_plus_22 = knobs
            .lora_scope
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case("fa_plus_22"))
            || scope_flag.eq_ignore_ascii_case("fa_plus_22")
            || layer_bits
                .split(',')
                .any(|part| part.trim().starts_with("22:"));
        if is_fa_plus_22 {
            push_violation(
                &mut violations,
                hypotheses,
                "HYP-037",
                "Retired 5-layer Bolt scope (fa_plus_22) — net worse on long-horizon memory for +28.6% KV size",
                "Keep 4-layer fa_5_11_17_23 (L23 Q8 + L5/11/17 Q4, 4,032 B/tok) as the Bolt champion scope; do not add 512-token SWA layer 22 (fa_plus_22, 5,184 B/tok).",
                format!(
                    "bolt_e4b {stage} requests fa_plus_22 (lora_scope={:?}, scope='{scope_flag}', quantize_kv_layer_bits='{layer_bits}'), which regressed -13..-16 Wu 2025 Qs for +28.6% larger KV pages",
                    knobs.lora_scope
                ),
            );
        }
    }

    violations
}
