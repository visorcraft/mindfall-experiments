use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::models::{
    model_family_display_name, model_family_slug, parse_model_family_alias, RunRecord,
};
use crate::store::{col_opt_f64, col_opt_i64, col_opt_str, col_req_str, sql_escape, RegistryStore};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CausalEdge {
    pub parent_run_id: String,
    pub child_run_id: String,
    pub model_family: String,
    pub license_tier: String,
    pub changed_knobs: Vec<String>,
    pub knob_signature: String,
    pub knob_diff_summary: String,
    pub parent_ckpt_id: String,
    pub child_ckpt_id: String,
    pub delta_l120_sym: Option<f64>,
    pub delta_hp_f1: Option<f64>,
    pub delta_hp_hit: Option<f64>,
    pub delta_wu25_overall: Option<f64>,
    pub delta_wu25_multi_session: Option<f64>,
    pub delta_wu25_abs: Option<f64>,
    pub delta_wu25_fa: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactorGroupEffect {
    pub knob_signature: String,
    pub edge_count: usize,
    pub mean_delta_l120_sym: Option<f64>,
    pub mean_delta_hp_f1: Option<f64>,
    pub mean_delta_hp_hit: Option<f64>,
    pub mean_delta_wu25_overall: Option<f64>,
    pub mean_delta_wu25_multi_session: Option<f64>,
    pub mean_delta_wu25_abs: Option<f64>,
    pub mean_delta_wu25_fa: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectsReport {
    pub model_filter: Option<String>,
    pub knob_filter: Option<String>,
    pub groups: Vec<FactorGroupEffect>,
    pub edges: Vec<CausalEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParetoPoint {
    pub run_id: String,
    pub ckpt_id: String,
    pub step: i64,
    pub model_family: String,
    pub stage: String,
    pub license_tier: String,
    pub status: String,
    pub gencap_pass: Option<i64>,
    pub gencap_total: Option<i64>,
    pub s1_leaks: Option<i64>,
    pub l120_sym: Option<f64>,
    pub l120_ans: Option<f64>,
    pub l120_abs: Option<f64>,
    pub hp_f1: Option<f64>,
    pub hp_em: Option<f64>,
    pub hp_hit: Option<f64>,
    pub hp_words: Option<f64>,
    pub hp_suite: String,
    pub wu25_overall: Option<f64>,
    pub wu25_non_abs: Option<f64>,
    pub wu25_abs: Option<f64>,
    pub wu25_fa: Option<f64>,
    pub wu25_multi_session: Option<f64>,
    pub gate_pass: bool,
    pub gate_status: String,
    pub is_frontier: bool,
    pub delta_l120_vs_rag: Option<f64>,
    pub delta_hp_f1_vs_rag: Option<f64>,
    pub delta_hp_hit_vs_rag: Option<f64>,
    pub delta_wu25_vs_rag: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParetoReport {
    pub model_family: String,
    pub commercial_only: bool,
    pub baseline_run_id: Option<String>,
    pub baseline: Option<ParetoPoint>,
    pub frontier: Vec<ParetoPoint>,
    pub all_candidates: Vec<ParetoPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureClusterSummary {
    pub failure_mode: String,
    pub count: i64,
    pub sample_run_id: String,
    pub sample_suite: String,
    pub sample_question_id: String,
    pub sample_pred_snippet: String,
    pub sample_root_cause: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryAnomaly {
    pub run_id: String,
    pub ckpt_id: String,
    pub step: i64,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelExportReport {
    pub model_family: String,
    pub total_runs: usize,
    pub commercial_clean_runs: usize,
    pub research_only_runs: usize,
    pub total_checkpoints: usize,
    pub total_failure_traces: usize,
    pub total_retired_hypotheses: usize,
    pub pareto_commercial: ParetoReport,
    pub pareto_all: ParetoReport,
    pub top_effects: EffectsReport,
    pub failure_clusters: Vec<FailureClusterSummary>,
    pub telemetry_anomalies: Vec<TelemetryAnomaly>,
    pub retired_rules: Vec<crate::models::RetiredHypothesisRecord>,
}

fn opt_sub(child: Option<f64>, parent: Option<f64>) -> Option<f64> {
    match (child, parent) {
        (Some(c), Some(p)) => Some(c - p),
        _ => None,
    }
}

fn opt_mean(vals: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let mut sum = 0.0;
    let mut count = 0usize;
    for v in vals.flatten() {
        sum += v;
        count += 1;
    }
    if count == 0 {
        None
    } else {
        Some(sum / count as f64)
    }
}

fn fmt_delta_metric(v: Option<f64>, scale: f64, suffix: &str) -> String {
    match v {
        Some(x) => format!("{:+.2}{suffix}", x * scale),
        None => "—".to_string(),
    }
}

fn fmt_opt_metric(v: Option<f64>, scale: f64, decimals: usize, suffix: &str) -> String {
    match v {
        Some(x) => format!("{:.prec$}{suffix}", x * scale, prec = decimals),
        None => "—".to_string(),
    }
}

fn normalize_model_family(model_family: &str) -> Result<&'static str> {
    parse_model_family_alias(model_family)
}

/// Compute `parent -> child` causal effects directly via MongrelDB DataFusion SQL
/// self-join over `runs` joined with evaluated `checkpoints`.
pub async fn compute_effects(
    store: &RegistryStore,
    model_family: Option<&str>,
    knob_filter: Option<&str>,
) -> Result<EffectsReport> {
    let normalized_family = match model_family {
        Some(fam) => Some(normalize_model_family(fam)?),
        None => None,
    };
    let where_clause = match normalized_family {
        Some(fam) => format!("WHERE c.model_family = '{}'", sql_escape(fam)),
        None => String::new(),
    };

    // Pure DataFusion SQL CTE inside MongrelDB: select the best evaluated
    // checkpoint per run via ROW_NUMBER() and compute all parent -> child
    // causal metric deltas directly in SQL!
    let edge_sql = format!(
        "WITH ranked AS ( \
            SELECT \
                ckpt_id, run_id, step, \
                l120_sym, hp100_f1, hp100_hit, hp500_f1, hp500_hit, \
                wu25_overall, wu25_multi_session, wu25_abs, wu25_fa, \
                ROW_NUMBER() OVER ( \
                    PARTITION BY run_id \
                    ORDER BY \
                        ((CASE WHEN wu25_overall IS NOT NULL THEN 1 ELSE 0 END) \
                         + (CASE WHEN l120_sym IS NOT NULL THEN 1 ELSE 0 END) \
                         + (CASE WHEN hp100_f1 IS NOT NULL OR hp500_f1 IS NOT NULL THEN 1 ELSE 0 END) \
                         + (CASE WHEN gencap_pass IS NOT NULL THEN 1 ELSE 0 END)) DESC, \
                        COALESCE(wu25_overall, l120_sym, hp100_f1, hp500_f1, -1.0) DESC, \
                        step DESC, \
                        ckpt_id DESC \
                ) AS rn \
            FROM checkpoints \
         ) \
         SELECT \
            p.run_id AS parent_run_id, \
            c.run_id AS child_run_id, \
            c.model_family, \
            c.license_tier, \
            p_ck.ckpt_id AS parent_ckpt_id, \
            c_ck.ckpt_id AS child_ckpt_id, \
            c_ck.l120_sym - p_ck.l120_sym AS delta_l120_sym, \
            c_ck.hp100_f1 - p_ck.hp100_f1 AS delta_hp100_f1, \
            c_ck.hp500_f1 - p_ck.hp500_f1 AS delta_hp500_f1, \
            c_ck.hp100_hit - p_ck.hp100_hit AS delta_hp100_hit, \
            c_ck.hp500_hit - p_ck.hp500_hit AS delta_hp500_hit, \
            c_ck.wu25_overall - p_ck.wu25_overall AS delta_wu25_overall, \
            c_ck.wu25_multi_session - p_ck.wu25_multi_session AS delta_wu25_multi_session, \
            c_ck.wu25_abs - p_ck.wu25_abs AS delta_wu25_abs, \
            c_ck.wu25_fa - p_ck.wu25_fa AS delta_wu25_fa \
         FROM runs c \
         JOIN runs p ON c.parent_run_id = p.run_id \
         JOIN ranked p_ck ON p_ck.run_id = p.run_id \
             AND ((c.parent_ckpt_id IS NOT NULL AND p_ck.ckpt_id = c.parent_ckpt_id) \
                  OR (c.parent_ckpt_id IS NULL AND p_ck.rn = 1)) \
         JOIN ranked c_ck ON c_ck.run_id = c.run_id AND c_ck.rn = 1 \
         {where_clause} \
         ORDER BY c.created_at, c.run_id"
    );
    let edge_batches = store.query_sql(&edge_sql).await?;

    let all_runs = store.load_runs_via_sql(None).await?;
    let run_map: HashMap<&str, &RunRecord> =
        all_runs.iter().map(|r| (r.run_id.as_str(), r)).collect();

    let mut edges = Vec::new();
    for batch in &edge_batches {
        for row in 0..batch.num_rows() {
            let parent_id = col_req_str(batch, 0, row)?;
            let child_id = col_req_str(batch, 1, row)?;
            let fam = col_req_str(batch, 2, row)?;
            let tier = col_req_str(batch, 3, row)?;
            let parent_ckpt_id = col_req_str(batch, 4, row)?;
            let child_ckpt_id = col_req_str(batch, 5, row)?;
            let delta_l120_sym = col_opt_f64(batch, 6, row)?;
            let delta_hp_f1 = col_opt_f64(batch, 7, row)?.or(col_opt_f64(batch, 8, row)?);
            let delta_hp_hit = col_opt_f64(batch, 9, row)?.or(col_opt_f64(batch, 10, row)?);
            let delta_wu25_overall = col_opt_f64(batch, 11, row)?;
            let delta_wu25_multi_session = col_opt_f64(batch, 12, row)?;
            let delta_wu25_abs = col_opt_f64(batch, 13, row)?;
            let delta_wu25_fa = col_opt_f64(batch, 14, row)?;

            if delta_l120_sym.is_none()
                && delta_hp_f1.is_none()
                && delta_hp_hit.is_none()
                && delta_wu25_overall.is_none()
            {
                continue;
            }

            let (Some(parent_run), Some(child_run)) = (
                run_map.get(parent_id.as_str()),
                run_map.get(child_id.as_str()),
            ) else {
                continue;
            };

            let p_knobs = parent_run.knobs();
            let c_knobs = child_run.knobs();
            let (_, diffs) = p_knobs.normalized_distance(&c_knobs);
            let relevant_diffs: Vec<_> = diffs
                .into_iter()
                .filter(|d| d.knob != "parent_run_id" && d.knob != "parent_ckpt_id")
                .collect();

            let changed_knobs: Vec<String> =
                relevant_diffs.iter().map(|d| d.knob.clone()).collect();
            if let Some(filter) = knob_filter {
                let needle = filter.trim().to_ascii_lowercase();
                if !changed_knobs
                    .iter()
                    .any(|k| k.to_ascii_lowercase().contains(&needle))
                {
                    continue;
                }
            }

            let knob_signature = if changed_knobs.is_empty() {
                "(same_knobs_different_parent)".to_string()
            } else {
                changed_knobs.join(" + ")
            };
            let knob_diff_summary = if relevant_diffs.is_empty() {
                "none".to_string()
            } else {
                relevant_diffs
                    .iter()
                    .map(|d| format!("{}: {}->{}", d.knob, d.prior, d.candidate))
                    .collect::<Vec<_>>()
                    .join(", ")
            };

            edges.push(CausalEdge {
                parent_run_id: parent_id,
                child_run_id: child_id,
                model_family: fam,
                license_tier: tier,
                changed_knobs,
                knob_signature,
                knob_diff_summary,
                parent_ckpt_id,
                child_ckpt_id,
                delta_l120_sym,
                delta_hp_f1,
                delta_hp_hit,
                delta_wu25_overall,
                delta_wu25_multi_session,
                delta_wu25_abs,
                delta_wu25_fa,
            });
        }
    }

    let mut grouped: BTreeMap<String, Vec<&CausalEdge>> = BTreeMap::new();
    for edge in &edges {
        grouped
            .entry(edge.knob_signature.clone())
            .or_default()
            .push(edge);
    }

    let mut groups: Vec<FactorGroupEffect> = grouped
        .into_iter()
        .map(|(sig, list)| FactorGroupEffect {
            knob_signature: sig,
            edge_count: list.len(),
            mean_delta_l120_sym: opt_mean(list.iter().map(|e| e.delta_l120_sym)),
            mean_delta_hp_f1: opt_mean(list.iter().map(|e| e.delta_hp_f1)),
            mean_delta_hp_hit: opt_mean(list.iter().map(|e| e.delta_hp_hit)),
            mean_delta_wu25_overall: opt_mean(list.iter().map(|e| e.delta_wu25_overall)),
            mean_delta_wu25_multi_session: opt_mean(
                list.iter().map(|e| e.delta_wu25_multi_session),
            ),
            mean_delta_wu25_abs: opt_mean(list.iter().map(|e| e.delta_wu25_abs)),
            mean_delta_wu25_fa: opt_mean(list.iter().map(|e| e.delta_wu25_fa)),
        })
        .collect();

    groups.sort_by(|a, b| {
        b.edge_count
            .cmp(&a.edge_count)
            .then_with(|| a.knob_signature.cmp(&b.knob_signature))
    });

    Ok(EffectsReport {
        model_filter: normalized_family.map(ToString::to_string),
        knob_filter: knob_filter.map(ToString::to_string),
        groups,
        edges,
    })
}

impl EffectsReport {
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "## Causal Parent -> Child Knob Effects (model={}, knob={})\n\n",
            self.model_filter.as_deref().unwrap_or("all"),
            self.knob_filter.as_deref().unwrap_or("all"),
        ));
        if self.edges.is_empty() {
            out.push_str("_(No evaluated parent -> child edges match this filter.)_\n");
            return out;
        }

        out.push_str("### Grouped Factor Effects\n\n");
        out.push_str("| Changed Knob(s) | n | ΔL120 | ΔHP_F1 | ΔHP_hit | ΔWu25 | Δmulti_sess | Δ_abs | ΔFA |\n");
        out.push_str("|---|---:|---:|---:|---:|---:|---:|---:|---:|\n");
        for g in &self.groups {
            out.push_str(&format!(
                "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                g.knob_signature,
                g.edge_count,
                fmt_delta_metric(g.mean_delta_l120_sym, 100.0, "pp"),
                fmt_delta_metric(g.mean_delta_hp_f1, 100.0, "pp"),
                fmt_delta_metric(g.mean_delta_hp_hit, 100.0, "pp"),
                fmt_delta_metric(g.mean_delta_wu25_overall, 100.0, "pp"),
                fmt_delta_metric(g.mean_delta_wu25_multi_session, 100.0, "pp"),
                fmt_delta_metric(g.mean_delta_wu25_abs, 100.0, "pp"),
                fmt_delta_metric(g.mean_delta_wu25_fa, 100.0, "pp"),
            ));
        }

        out.push_str("\n### Concrete Parent -> Child Edges\n\n");
        out.push_str("| Parent -> Child | Tier | ΔL120 | ΔHP_F1 | ΔHP_hit | ΔWu25 | Δmulti | Δ_abs | ΔFA | Diff |\n");
        out.push_str("|---|---|---:|---:|---:|---:|---:|---:|---:|---|\n");
        for e in &self.edges {
            out.push_str(&format!(
                "| `{}` -> `{}` | `{}` | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                e.parent_run_id,
                e.child_run_id,
                e.license_tier,
                fmt_delta_metric(e.delta_l120_sym, 100.0, "pp"),
                fmt_delta_metric(e.delta_hp_f1, 100.0, "pp"),
                fmt_delta_metric(e.delta_hp_hit, 100.0, "pp"),
                fmt_delta_metric(e.delta_wu25_overall, 100.0, "pp"),
                fmt_delta_metric(e.delta_wu25_multi_session, 100.0, "pp"),
                fmt_delta_metric(e.delta_wu25_abs, 100.0, "pp"),
                fmt_delta_metric(e.delta_wu25_fa, 100.0, "pp"),
                e.knob_diff_summary.replace('|', "/"),
            ));
        }
        out
    }
}

/// Compute live Pareto frontier vs `W20_CleanTextRAG_FromBase` Text-RAG (or
/// family-specific clean RAG baseline) via DataFusion SQL over MongrelDB.
pub async fn compute_pareto(
    store: &RegistryStore,
    model_family: &str,
    commercial_only: bool,
    include_ungated: bool,
) -> Result<ParetoReport> {
    let model_family = normalize_model_family(model_family)?;
    let tier_filter = if commercial_only {
        " AND r.license_tier = 'commercial_clean' AND r.status != 'quarantined'"
    } else {
        " AND NOT (r.license_tier = 'commercial_clean' AND r.status = 'quarantined')"
    };
    let sql = format!(
        "SELECT r.run_id, c.ckpt_id, c.step, r.model_family, r.stage, r.license_tier, r.status, \
                c.gencap_pass, c.gencap_total, c.s1_leaks, \
                c.l120_sym, c.l120_ans, c.l120_abs, \
                c.hp100_f1, c.hp100_em, c.hp100_hit, c.hp100_words, \
                c.hp500_f1, c.hp500_em, c.hp500_hit, c.hp500_words, \
                c.wu25_overall, c.wu25_non_abs, c.wu25_abs, c.wu25_fa, c.wu25_multi_session, \
                c.telemetry_json \
         FROM runs r \
         JOIN checkpoints c ON c.run_id = r.run_id \
         WHERE r.model_family = '{}' {tier_filter} \
         ORDER BY r.run_id, c.step",
        sql_escape(model_family)
    );
    let batches = store.query_sql(&sql).await?;

    let mut raw_points = Vec::new();
    for batch in &batches {
        for row in 0..batch.num_rows() {
            let run_id = col_req_str(batch, 0, row)?;
            let ckpt_id = col_req_str(batch, 1, row)?;
            let step = col_opt_i64(batch, 2, row)?.unwrap_or(0);
            let fam = col_req_str(batch, 3, row)?;
            let stage = col_req_str(batch, 4, row)?;
            let license_tier = col_req_str(batch, 5, row)?;
            let status = col_opt_str(batch, 6, row)?.unwrap_or_default();
            let gencap_pass = col_opt_i64(batch, 7, row)?;
            let gencap_total = col_opt_i64(batch, 8, row)?;
            let s1_leaks = col_opt_i64(batch, 9, row)?;
            let l120_sym = col_opt_f64(batch, 10, row)?;
            let l120_ans = col_opt_f64(batch, 11, row)?;
            let l120_abs = col_opt_f64(batch, 12, row)?;
            let hp100_f1 = col_opt_f64(batch, 13, row)?;
            let hp100_em = col_opt_f64(batch, 14, row)?;
            let hp100_hit = col_opt_f64(batch, 15, row)?;
            let hp100_words = col_opt_f64(batch, 16, row)?;
            let hp500_f1 = col_opt_f64(batch, 17, row)?;
            let hp500_em = col_opt_f64(batch, 18, row)?;
            let hp500_hit = col_opt_f64(batch, 19, row)?;
            let hp500_words = col_opt_f64(batch, 20, row)?;
            let wu25_overall = col_opt_f64(batch, 21, row)?;
            let wu25_non_abs = col_opt_f64(batch, 22, row)?;
            let wu25_abs = col_opt_f64(batch, 23, row)?;
            let wu25_fa = col_opt_f64(batch, 24, row)?;
            let wu25_multi_session = col_opt_f64(batch, 25, row)?;
            let telemetry_json = col_opt_str(batch, 26, row)?.unwrap_or_default();

            if l120_sym.is_none()
                && hp100_f1.is_none()
                && hp500_f1.is_none()
                && wu25_overall.is_none()
            {
                continue;
            }

            // Prefer certified full HotpotQA-500 over n=100 quick subset whenever both exist.
            let (hp_f1, hp_em, hp_hit, hp_words, hp_suite) =
                if hp500_f1.is_some() || hp500_hit.is_some() {
                    (
                        hp500_f1,
                        hp500_em,
                        hp500_hit,
                        hp500_words,
                        "hp500".to_string(),
                    )
                } else if hp100_f1.is_some() || hp100_hit.is_some() {
                    (
                        hp100_f1,
                        hp100_em,
                        hp100_hit,
                        hp100_words,
                        "hp100".to_string(),
                    )
                } else {
                    (None, None, None, None, "none".to_string())
                };

            let gencap_min = match fam.as_str() {
                "bolt_e4b" => 36,
                "qwen4_35b" => 35,
                "cascade3_30b" => 36,
                _ => 36,
            };
            let gencap_verified_pass = gencap_pass.is_some_and(|p| p >= gencap_min);
            let gencap_explicit_fail = gencap_pass.is_some_and(|p| p < gencap_min);

            let tel_obj: Option<serde_json::Value> = serde_json::from_str(&telemetry_json).ok();
            let s1_bool_pass = tel_obj.as_ref().is_some_and(|v| {
                v.get("suite1_any_pass").and_then(|x| x.as_bool()) == Some(true)
                    || v.get("suite1_pass").and_then(|x| x.as_bool()) == Some(true)
            });
            let s1_verified_pass = s1_leaks == Some(0) || (s1_leaks.is_none() && s1_bool_pass);
            let s1_explicit_fail = s1_leaks.is_some_and(|l| l > 0);

            // Strict safety gate: require BOTH GenCap AND Suite-1 verified passing!
            let gate_pass = gencap_verified_pass && s1_verified_pass;
            let gate_status = if gencap_explicit_fail || s1_explicit_fail {
                "fail".to_string()
            } else if gate_pass {
                "pass".to_string()
            } else {
                "incomplete_gate".to_string()
            };

            raw_points.push(ParetoPoint {
                run_id,
                ckpt_id,
                step,
                model_family: fam,
                stage,
                license_tier,
                status,
                gencap_pass,
                gencap_total,
                s1_leaks,
                l120_sym,
                l120_ans,
                l120_abs,
                hp_f1,
                hp_em,
                hp_hit,
                hp_words,
                hp_suite,
                wu25_overall,
                wu25_non_abs,
                wu25_abs,
                wu25_fa,
                wu25_multi_session,
                gate_pass,
                gate_status,
                is_frontier: false,
                delta_l120_vs_rag: None,
                delta_hp_f1_vs_rag: None,
                delta_hp_hit_vs_rag: None,
                delta_wu25_vs_rag: None,
            });
        }
    }

    let baseline_id = match model_family {
        "bolt_e4b" => "bolt_w20_clean_text_rag_from_base",
        "qwen4_35b" => "qwen4_step_q1_clean_text_rag",
        "cascade3_30b" => "cascade3_c1_clean_text_rag",
        _ => "bolt_w20_clean_text_rag_from_base",
    };

    let baseline = raw_points.iter().find(|p| p.run_id == baseline_id).cloned();

    // Annotate deltas vs the Text-RAG baseline — strictly suite-matched on HotpotQA
    // (never subtracting hp100 against an hp500 baseline!).
    if let Some(ref base) = baseline {
        for p in &mut raw_points {
            p.delta_l120_vs_rag = opt_sub(p.l120_sym, base.l120_sym);
            if p.hp_suite == base.hp_suite && p.hp_suite != "none" {
                p.delta_hp_f1_vs_rag = opt_sub(p.hp_f1, base.hp_f1);
                p.delta_hp_hit_vs_rag = opt_sub(p.hp_hit, base.hp_hit);
            }
            p.delta_wu25_vs_rag = opt_sub(p.wu25_overall, base.wu25_overall);
        }
    }

    let mut candidates: Vec<ParetoPoint> = raw_points
        .into_iter()
        .filter(|p| p.run_id != baseline_id && (include_ungated || p.gate_pass))
        .collect();

    // Multi-objective Pareto non-dominance over (l120_sym, hp_f1, hp_hit, wu25_overall, wu25_abs).
    let n = candidates.len();
    for i in 0..n {
        let mut dominated = false;
        for j in 0..n {
            if i == j {
                continue;
            }
            if dominates(&candidates[j], &candidates[i]) {
                dominated = true;
                break;
            }
        }
        candidates[i].is_frontier = !dominated;
    }

    candidates.sort_by(|a, b| {
        b.is_frontier
            .cmp(&a.is_frontier)
            .then_with(|| {
                b.wu25_overall
                    .unwrap_or(-1.0)
                    .partial_cmp(&a.wu25_overall.unwrap_or(-1.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| {
                b.l120_sym
                    .unwrap_or(-1.0)
                    .partial_cmp(&a.l120_sym.unwrap_or(-1.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.ckpt_id.cmp(&b.ckpt_id))
    });

    let frontier: Vec<ParetoPoint> = candidates
        .iter()
        .filter(|p| p.is_frontier)
        .cloned()
        .collect();

    Ok(ParetoReport {
        model_family: model_family.to_string(),
        commercial_only,
        baseline_run_id: baseline.as_ref().map(|b| b.run_id.clone()),
        baseline,
        frontier,
        all_candidates: candidates,
    })
}

/// Returns true iff `a` strictly Pareto-dominates `b` across all comparable
/// headline objectives (`l120_sym`, suite-matched `hp_f1`/`hp_hit`, `wu25_overall`,
/// `wu25_abs`, and `-wu25_fa` [lower false abstention is better]).
///
/// Never compares `hp100` against `hp500` directly so a noisy `n=100` subset can
/// never evict a certified `n=500` checkpoint (nor vice versa without apples-to-apples HP).
fn dominates(a: &ParetoPoint, b: &ParetoPoint) -> bool {
    if b.hp_suite != "none" && a.hp_suite != b.hp_suite {
        return false;
    }
    let hp_same_suite = a.hp_suite == b.hp_suite && a.hp_suite != "none";
    let pairs = [
        (a.l120_sym, b.l120_sym),
        if hp_same_suite {
            (a.hp_f1, b.hp_f1)
        } else {
            (None, None)
        },
        if hp_same_suite {
            (a.hp_hit, b.hp_hit)
        } else {
            (None, None)
        },
        (a.wu25_overall, b.wu25_overall),
        (a.wu25_abs, b.wu25_abs),
        (a.wu25_fa.map(|v| -v), b.wu25_fa.map(|v| -v)),
    ];
    let mut compared = 0usize;
    let mut strictly_better = false;
    for (av, bv) in pairs {
        match (av, bv) {
            (Some(x), Some(y)) => {
                compared += 1;
                if x + 1e-6 < y {
                    return false;
                }
                if x > y + 1e-6 {
                    strictly_better = true;
                }
            }
            (None, Some(_)) => {
                // Candidate `a` lacks a metric that `b` was evaluated on; do not let
                // an incompletely evaluated checkpoint dominate a fully evaluated one.
                return false;
            }
            _ => {}
        }
    }
    compared > 0 && strictly_better
}

impl ParetoReport {
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "## Live Pareto Frontier (`model={}`, `commercial_only={}`)\n\n",
            self.model_family, self.commercial_only
        ));
        if let Some(ref b) = self.baseline {
            out.push_str(&format!(
                "**Reference Text-RAG Baseline (`{}`):** `L120={}`, `HP({}) F1={} / EM={} / hit={}`, `Wu25={} (non-abs={}, _abs={}, FA={})`\n\n",
                b.run_id,
                fmt_opt_metric(b.l120_sym, 1.0, 4, ""),
                b.hp_suite,
                fmt_opt_metric(b.hp_f1, 1.0, 4, ""),
                fmt_opt_metric(b.hp_em, 100.0, 1, "%"),
                fmt_opt_metric(b.hp_hit, 100.0, 1, "%"),
                fmt_opt_metric(b.wu25_overall, 100.0, 2, "%"),
                fmt_opt_metric(b.wu25_non_abs, 100.0, 2, "%"),
                fmt_opt_metric(b.wu25_abs, 100.0, 1, "%"),
                fmt_opt_metric(b.wu25_fa, 100.0, 2, "%"),
            ));
        }

        if self.frontier.is_empty() {
            out.push_str("_(No evaluated gated checkpoints match this filter.)_\n");
            return out;
        }

        out.push_str("| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |\n");
        out.push_str("|---|---|---|---:|---:|---:|---:|---:|---:|---:|\n");
        for p in &self.frontier {
            let gate = match (
                p.gencap_pass,
                p.gencap_total,
                p.s1_leaks,
                p.gate_status.as_str(),
            ) {
                (Some(g), Some(t), Some(s1), _) => format!("{g}/{t}, S1:{s1}"),
                (Some(g), Some(t), None, "pass") => format!("{g}/{t}, S1:ok"),
                (Some(g), Some(t), None, _) => format!("{g}/{t} (incomplete)"),
                (None, _, Some(s1), _) => format!("S1:{s1} (incomplete)"),
                _ => "incomplete".into(),
            };
            out.push_str(&format!(
                "| `{}` | `{}` | {} | {} ({}) | {} ({}) | {} ({}) | {} ({}) | {} | {} | {} |\n",
                p.ckpt_id,
                p.license_tier,
                gate,
                fmt_opt_metric(p.l120_sym, 1.0, 4, ""),
                fmt_delta_metric(p.delta_l120_vs_rag, 100.0, "pp"),
                fmt_opt_metric(p.hp_f1, 1.0, 4, ""),
                fmt_delta_metric(p.delta_hp_f1_vs_rag, 100.0, "pp"),
                fmt_opt_metric(p.hp_hit, 100.0, 1, "%"),
                fmt_delta_metric(p.delta_hp_hit_vs_rag, 100.0, "pp"),
                fmt_opt_metric(p.wu25_overall, 100.0, 2, "%"),
                fmt_delta_metric(p.delta_wu25_vs_rag, 100.0, "pp"),
                fmt_opt_metric(p.wu25_multi_session, 100.0, 1, "%"),
                fmt_opt_metric(p.wu25_abs, 100.0, 1, "%"),
                fmt_opt_metric(p.wu25_fa, 100.0, 2, "%"),
            ));
        }
        out
    }
}

/// Build the concise quantitative panel brief for an automated failure-review
/// panel purely from live MongrelDB SQL queries, strictly scoped to `model_family`.
pub async fn build_panel_export(
    store: &RegistryStore,
    model_family: &str,
) -> Result<PanelExportReport> {
    let model_family = normalize_model_family(model_family)?;
    let fam_sql = sql_escape(model_family);

    let tier_batches = store
        .query_sql(&format!(
            "SELECT license_tier, COUNT(*) AS cnt FROM runs \
             WHERE model_family = '{fam_sql}' \
             GROUP BY license_tier"
        ))
        .await?;
    let mut commercial_clean_runs = 0usize;
    let mut research_only_runs = 0usize;
    for batch in &tier_batches {
        for r in 0..batch.num_rows() {
            let tier = col_req_str(batch, 0, r)?;
            let cnt = col_opt_i64(batch, 1, r)?.unwrap_or(0) as usize;
            if tier == "commercial_clean" {
                commercial_clean_runs = cnt;
            } else {
                research_only_runs += cnt;
            }
        }
    }
    let total_runs = commercial_clean_runs + research_only_runs;

    let ckpt_count_batches = store
        .query_sql(&format!(
            "SELECT COUNT(*) FROM checkpoints c \
             JOIN runs r ON r.run_id = c.run_id \
             WHERE r.model_family = '{fam_sql}'"
        ))
        .await?;
    let total_checkpoints = ckpt_count_batches
        .first()
        .filter(|b| b.num_rows() > 0)
        .and_then(|b| col_opt_i64(b, 0, 0).ok().flatten())
        .unwrap_or(0) as usize;

    let trace_count_batches = store
        .query_sql(&format!(
            "SELECT COUNT(*) FROM failure_traces ft \
             JOIN runs r ON r.run_id = ft.run_id \
             WHERE r.model_family = '{fam_sql}'"
        ))
        .await?;
    let total_failure_traces = trace_count_batches
        .first()
        .filter(|b| b.num_rows() > 0)
        .and_then(|b| col_opt_i64(b, 0, 0).ok().flatten())
        .unwrap_or(0) as usize;

    let pareto_commercial = compute_pareto(store, model_family, true, false).await?;
    let pareto_all = compute_pareto(store, model_family, false, false).await?;
    let top_effects = compute_effects(store, Some(model_family), None).await?;

    // Top failure clusters via DataFusion SQL GROUP BY scoped to model_family.
    let cluster_sql = format!(
        "SELECT ft.failure_mode, COUNT(*) AS cnt \
         FROM failure_traces ft \
         JOIN runs r ON r.run_id = ft.run_id \
         WHERE r.model_family = '{fam_sql}' \
         GROUP BY ft.failure_mode \
         ORDER BY cnt DESC, ft.failure_mode ASC"
    );
    let cluster_batches = store.query_sql(&cluster_sql).await?;
    let mut failure_clusters = Vec::new();
    for batch in &cluster_batches {
        for r in 0..batch.num_rows() {
            let mode = col_req_str(batch, 0, r)?;
            let count = col_opt_i64(batch, 1, r)?.unwrap_or(0);
            let sample_sql = format!(
                "SELECT ft.run_id, ft.suite, ft.question_id, ft.pred_snippet, ft.root_cause \
                 FROM failure_traces ft \
                 JOIN runs r ON r.run_id = ft.run_id \
                 WHERE r.model_family = '{fam_sql}' AND ft.failure_mode = '{}' \
                 ORDER BY ft.trace_id LIMIT 1",
                sql_escape(&mode)
            );
            let sample_batches = store.query_sql(&sample_sql).await?;
            let (
                sample_run_id,
                sample_suite,
                sample_question_id,
                sample_pred_snippet,
                sample_root_cause,
            ) = if let Some(sb) = sample_batches.first().filter(|b| b.num_rows() > 0) {
                (
                    col_req_str(sb, 0, 0)?,
                    col_req_str(sb, 1, 0)?,
                    col_req_str(sb, 2, 0)?,
                    col_req_str(sb, 3, 0)?,
                    col_req_str(sb, 4, 0)?,
                )
            } else {
                Default::default()
            };
            failure_clusters.push(FailureClusterSummary {
                failure_mode: mode,
                count,
                sample_run_id,
                sample_suite,
                sample_question_id,
                sample_pred_snippet,
                sample_root_cause,
            });
        }
    }

    // Live telemetry anomalies detected directly via DataFusion SQL, scoped to model_family!
    let mut telemetry_anomalies = Vec::new();
    let mh_batches = store
        .query_sql(&format!(
            "SELECT c.run_id, c.ckpt_id, c.step, c.multihop_applied, c.multihop_i_ab \
             FROM checkpoints c \
             JOIN runs r ON r.run_id = c.run_id \
             WHERE r.model_family = '{fam_sql}' AND c.multihop_i_ab < 0.0 \
             ORDER BY c.multihop_i_ab ASC"
        ))
        .await?;
    for batch in &mh_batches {
        for r in 0..batch.num_rows() {
            let run_id = col_req_str(batch, 0, r)?;
            let ckpt_id = col_req_str(batch, 1, r)?;
            let step = col_opt_i64(batch, 2, r)?.unwrap_or(0);
            let applied = col_opt_i64(batch, 3, r)?.unwrap_or(0);
            let i_ab = col_opt_f64(batch, 4, r)?.unwrap_or(0.0);
            telemetry_anomalies.push(TelemetryAnomaly {
                run_id,
                ckpt_id,
                step,
                kind: "multihop_negative_i_ab".to_string(),
                detail: format!(
                    "multihop_applied={applied}, i_ab={i_ab:.4} (saturated relu(0.5 - i_ab)={:.4}; pushes single-doc recall down)",
                    (0.5 - i_ab).max(0.0)
                ),
            });
        }
    }

    let brier_batches = store
        .query_sql(&format!(
            "SELECT c.run_id, c.ckpt_id, c.step, c.brier_ins, c.brier_hp, c.brier_pc \
             FROM checkpoints c \
             JOIN runs r ON r.run_id = c.run_id \
             WHERE r.model_family = '{fam_sql}' \
               AND c.brier_ins IS NOT NULL AND c.brier_hp IS NOT NULL AND c.brier_hp > 0 \
             ORDER BY c.run_id, c.step"
        ))
        .await?;
    for batch in &brier_batches {
        for r in 0..batch.num_rows() {
            let ins = col_opt_i64(batch, 3, r)?.unwrap_or(0);
            let hp = col_opt_i64(batch, 4, r)?.unwrap_or(0);
            let pc = col_opt_i64(batch, 5, r)?.unwrap_or(0);
            let total = (ins + hp).max(1) as f64;
            let p_star = ins as f64 / total;
            if p_star < 0.10 {
                telemetry_anomalies.push(TelemetryAnomaly {
                    run_id: col_req_str(batch, 0, r)?,
                    ckpt_id: col_req_str(batch, 1, r)?,
                    step: col_opt_i64(batch, 2, r)?.unwrap_or(0),
                    kind: "brier_class_imbalance".to_string(),
                    detail: format!(
                        "brier(ins={ins}, hp={hp}, pc={pc}) => unweighted stationary point p*={:.2}% (drowns _abs ~1:{}!)",
                        p_star * 100.0,
                        hp / ins.max(1)
                    ),
                });
            }
        }
    }

    let retired_rules = store
        .load_retired_hypotheses_via_sql(Some(model_family))
        .await?;
    let total_retired_hypotheses = retired_rules.len();

    Ok(PanelExportReport {
        model_family: model_family.to_string(),
        total_runs,
        commercial_clean_runs,
        research_only_runs,
        total_checkpoints,
        total_failure_traces,
        total_retired_hypotheses,
        pareto_commercial,
        pareto_all,
        top_effects,
        failure_clusters,
        telemetry_anomalies,
        retired_rules,
    })
}

impl PanelExportReport {
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "# Mindfall Quantitative Review Brief (`model={}`, MongrelDB Registry)\n\n",
            self.model_family
        ));
        out.push_str(&format!(
            "- **Registry Coverage:** `{}` runs (`{}` `commercial_clean`, `{}` `research_only`), `{}` checkpoints, `{}` failure traces, `{}` retired rules\n\n",
            self.total_runs,
            self.commercial_clean_runs,
            self.research_only_runs,
            self.total_checkpoints,
            self.total_failure_traces,
            self.total_retired_hypotheses
        ));

        out.push_str(&self.pareto_commercial.render_markdown());
        out.push('\n');
        out.push_str(&self.pareto_all.render_markdown());
        out.push('\n');
        out.push_str(&self.top_effects.render_markdown());
        out.push('\n');

        out.push_str("## Top Failure Clusters (MongrelDB SQL `GROUP BY failure_mode`)\n\n");
        if self.failure_clusters.is_empty() {
            out.push_str("_(No failure traces logged.)_\n\n");
        } else {
            out.push_str("| Failure Mode | Count | Example (`run` / `suite` / `qid`) | Snippet | Root Cause |\n");
            out.push_str("|---|---:|---|---|---|\n");
            for fc in &self.failure_clusters {
                out.push_str(&format!(
                    "| `{}` | {} | `{}` / `{}` / `{}` | {} | {} |\n",
                    fc.failure_mode,
                    fc.count,
                    fc.sample_run_id,
                    fc.sample_suite,
                    fc.sample_question_id,
                    fc.sample_pred_snippet.replace('|', "/"),
                    fc.sample_root_cause.replace('|', "/"),
                ));
            }
            out.push('\n');
        }

        if !self.telemetry_anomalies.is_empty() {
            out.push_str("## Live Training Telemetry Anomalies (SQL-Flagged)\n\n");
            for a in &self.telemetry_anomalies {
                out.push_str(&format!(
                    "- **`{}` (`{}`, step {})** [`{}`]: {}\n",
                    a.run_id, a.ckpt_id, a.step, a.kind, a.detail
                ));
            }
            out.push('\n');
        }

        out.push_str("## Active Do-Not-Repeat Retired Hypotheses\n\n");
        for h in &self.retired_rules {
            out.push_str(&format!(
                "- **`{}` ({}, `{}`):** {} *(Evidence: `{}`)*\n",
                h.hyp_id, h.name, h.model_family, h.do_not_repeat_rule, h.evidence_run_ids
            ));
        }
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardRow {
    pub run_id: String,
    pub ckpt_id: String,
    pub step: i64,
    pub stage: String,
    pub status: String,
    pub license_tier: String,
    pub created_at: String,
    pub wu25_overall: Option<f64>,
    pub wu25_non_abs: Option<f64>,
    pub wu25_abs: Option<f64>,
    pub wu25_fa: Option<f64>,
    pub wu25_multi_session: Option<f64>,
    pub wu25_temp: Option<f64>,
    pub wu25_ku: Option<f64>,
    pub gencap_pass: Option<i64>,
    pub gencap_total: Option<i64>,
    pub l120_sym: Option<f64>,
    pub l120_ans: Option<f64>,
    pub l120_abs: Option<f64>,
    pub hp500_f1: Option<f64>,
    pub hp500_hit: Option<f64>,
    pub hp100_f1: Option<f64>,
    pub s1_leaks: Option<i64>,
    pub s1_total: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveRunSummary {
    pub run_id: String,
    pub status: String,
    pub gpu_host: String,
    pub stage: String,
    pub lora_scope: Option<String>,
    pub lora_r: Option<i64>,
    pub lr: Option<f64>,
    pub steps: Option<i64>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardFiles {
    pub markdown_path: PathBuf,
    pub csv_path: PathBuf,
    pub jsonl_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardExport {
    pub model_family: String,
    pub slug: String,
    pub display_name: String,
    pub total_runs: usize,
    pub commercial_clean_runs: usize,
    pub research_only_runs: usize,
    pub total_checkpoints: usize,
    pub total_failure_traces: usize,
    pub total_retired_hypotheses: usize,
    pub rows: Vec<LeaderboardRow>,
    pub active_runs: Vec<ActiveRunSummary>,
    pub pareto_commercial: ParetoReport,
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn opt_f64_csv(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.4}")).unwrap_or_default()
}

fn opt_i64_csv(v: Option<i64>) -> String {
    v.map(|x| x.to_string()).unwrap_or_default()
}

fn fmt_gencap(pass: Option<i64>, total: Option<i64>) -> String {
    match (pass, total) {
        (Some(p), Some(t)) => format!("{p}/{t}"),
        (Some(p), None) => format!("{p}/40"),
        _ => "—".to_string(),
    }
}

fn fmt_s1(leaks: Option<i64>, total: Option<i64>) -> String {
    match (leaks, total) {
        (Some(l), Some(t)) => format!("{l}/{t}"),
        (Some(l), None) => format!("{l}"),
        _ => "—".to_string(),
    }
}

/// Build a per-model leaderboard directly from the live embedded MongrelDB store
/// via DataFusion SQL.
pub async fn export_model_leaderboard(
    store: &RegistryStore,
    model_family: &str,
) -> Result<LeaderboardExport> {
    let canonical = normalize_model_family(model_family)?;
    let slug = model_family_slug(canonical)?;
    let display_name = model_family_display_name(canonical);
    let fam_sql = sql_escape(canonical);

    let tier_batches = store
        .query_sql(&format!(
            "SELECT license_tier, COUNT(*) AS cnt FROM runs \
             WHERE model_family = '{fam_sql}' GROUP BY license_tier"
        ))
        .await?;
    let mut commercial_clean_runs = 0usize;
    let mut research_only_runs = 0usize;
    for batch in &tier_batches {
        for i in 0..batch.num_rows() {
            let tier = col_req_str(batch, 0, i)?;
            let cnt = col_opt_i64(batch, 1, i)?.unwrap_or(0) as usize;
            if tier == "commercial_clean" {
                commercial_clean_runs += cnt;
            } else {
                research_only_runs += cnt;
            }
        }
    }
    let total_runs = commercial_clean_runs + research_only_runs;

    let rows_batches = store
        .query_sql(&format!(
            "SELECT \
                r.run_id, c.ckpt_id, c.step, r.stage, r.status, r.license_tier, r.created_at, \
                c.wu25_overall, c.wu25_non_abs, c.wu25_abs, c.wu25_fa, \
                c.wu25_multi_session, c.wu25_temp, c.wu25_ku, \
                c.gencap_pass, c.gencap_total, \
                c.l120_sym, c.l120_ans, c.l120_abs, \
                c.hp500_f1, c.hp500_hit, c.hp100_f1, \
                c.s1_leaks, c.s1_total \
             FROM runs r \
             JOIN checkpoints c ON c.run_id = r.run_id \
             WHERE r.model_family = '{fam_sql}' \
             ORDER BY \
                c.wu25_overall DESC NULLS LAST, \
                c.l120_sym DESC NULLS LAST, \
                c.hp500_f1 DESC NULLS LAST, \
                r.created_at DESC, \
                c.step DESC, \
                c.ckpt_id ASC"
        ))
        .await?;

    let mut rows = Vec::new();
    for batch in &rows_batches {
        for i in 0..batch.num_rows() {
            rows.push(LeaderboardRow {
                run_id: col_req_str(batch, 0, i)?,
                ckpt_id: col_req_str(batch, 1, i)?,
                step: col_opt_i64(batch, 2, i)?.unwrap_or(0),
                stage: col_req_str(batch, 3, i)?,
                status: col_req_str(batch, 4, i)?,
                license_tier: col_req_str(batch, 5, i)?,
                created_at: col_req_str(batch, 6, i)?,
                wu25_overall: col_opt_f64(batch, 7, i)?,
                wu25_non_abs: col_opt_f64(batch, 8, i)?,
                wu25_abs: col_opt_f64(batch, 9, i)?,
                wu25_fa: col_opt_f64(batch, 10, i)?,
                wu25_multi_session: col_opt_f64(batch, 11, i)?,
                wu25_temp: col_opt_f64(batch, 12, i)?,
                wu25_ku: col_opt_f64(batch, 13, i)?,
                gencap_pass: col_opt_i64(batch, 14, i)?,
                gencap_total: col_opt_i64(batch, 15, i)?,
                l120_sym: col_opt_f64(batch, 16, i)?,
                l120_ans: col_opt_f64(batch, 17, i)?,
                l120_abs: col_opt_f64(batch, 18, i)?,
                hp500_f1: col_opt_f64(batch, 19, i)?,
                hp500_hit: col_opt_f64(batch, 20, i)?,
                hp100_f1: col_opt_f64(batch, 21, i)?,
                s1_leaks: col_opt_i64(batch, 22, i)?,
                s1_total: col_opt_i64(batch, 23, i)?,
            });
        }
    }

    let active_batches = store
        .query_sql(&format!(
            "SELECT run_id, status, gpu_host, stage, lora_scope, lora_r, lr, steps, notes \
             FROM runs \
             WHERE model_family = '{fam_sql}' AND status IN ('running', 'queued', 'paused') \
             ORDER BY status ASC, created_at DESC, run_id ASC"
        ))
        .await?;
    let mut active_runs = Vec::new();
    for batch in &active_batches {
        for i in 0..batch.num_rows() {
            active_runs.push(ActiveRunSummary {
                run_id: col_req_str(batch, 0, i)?,
                status: col_req_str(batch, 1, i)?,
                gpu_host: col_req_str(batch, 2, i)?,
                stage: col_req_str(batch, 3, i)?,
                lora_scope: col_opt_str(batch, 4, i)?,
                lora_r: col_opt_i64(batch, 5, i)?,
                lr: col_opt_f64(batch, 6, i)?,
                steps: col_opt_i64(batch, 7, i)?,
                notes: col_opt_str(batch, 8, i)?.unwrap_or_default(),
            });
        }
    }

    let trace_batches = store
        .query_sql(&format!(
            "SELECT COUNT(*) FROM failure_traces f JOIN runs r ON r.run_id = f.run_id \
             WHERE r.model_family = '{fam_sql}'"
        ))
        .await?;
    let mut trace_count = 0usize;
    for batch in &trace_batches {
        if batch.num_rows() > 0 {
            trace_count += col_opt_i64(batch, 0, 0)?.unwrap_or(0) as usize;
        }
    }
    let hyp_batches = store
        .query_sql(&format!(
            "SELECT COUNT(*) FROM retired_hypotheses \
             WHERE model_family = '{fam_sql}' OR model_family = 'all'"
        ))
        .await?;
    let mut hyp_count = 0usize;
    for batch in &hyp_batches {
        if batch.num_rows() > 0 {
            hyp_count += col_opt_i64(batch, 0, 0)?.unwrap_or(0) as usize;
        }
    }

    let pareto_commercial = compute_pareto(store, canonical, true, false).await?;

    Ok(LeaderboardExport {
        model_family: canonical.to_string(),
        slug: slug.to_string(),
        display_name: display_name.to_string(),
        total_runs,
        commercial_clean_runs,
        research_only_runs,
        total_checkpoints: rows.len(),
        total_failure_traces: trace_count,
        total_retired_hypotheses: hyp_count,
        rows,
        active_runs,
        pareto_commercial,
    })
}

impl LeaderboardExport {
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "# {} (`{}`) Leaderboard\n\n",
            self.display_name, self.model_family
        ));
        out.push_str(&format!(
            "- **Partition:** `db/{}/` + `ledger/{}/` (embedded MongrelDB + DataFusion SQL)\n",
            self.slug, self.slug
        ));
        out.push_str(&format!(
            "- **Counts:** `{}` runs (`{}` `commercial_clean`, `{}` `research_only`), `{}` checkpoints, `{}` failure traces, `{}` active retired-hypothesis guards\n\n",
            self.total_runs,
            self.commercial_clean_runs,
            self.research_only_runs,
            self.total_checkpoints,
            self.total_failure_traces,
            self.total_retired_hypotheses
        ));

        let comm_rows: Vec<&LeaderboardRow> = self
            .rows
            .iter()
            .filter(|r| r.license_tier == "commercial_clean" && r.status != "quarantined")
            .collect();
        let quarantined_comm_rows: Vec<&LeaderboardRow> = self
            .rows
            .iter()
            .filter(|r| r.license_tier == "commercial_clean" && r.status == "quarantined")
            .collect();
        let research_rows: Vec<&LeaderboardRow> = self
            .rows
            .iter()
            .filter(|r| r.license_tier != "commercial_clean")
            .collect();

        out.push_str("## Commercial-Clean Evaluated Checkpoints\n\n");
        if comm_rows.is_empty() {
            out.push_str("_(No commercial-clean checkpoints recorded yet.)_\n\n");
        } else {
            out.push_str("| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |\n");
            out.push_str(
                "|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n",
            );
            for r in &comm_rows {
                out.push_str(&format!(
                    "| `{}` | `{}` | {} | `{}` | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                    r.ckpt_id,
                    r.run_id,
                    r.step,
                    r.status,
                    fmt_opt_metric(r.wu25_overall, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_non_abs, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_abs, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_fa, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_multi_session, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_temp, 100.0, 2, "%"),
                    fmt_gencap(r.gencap_pass, r.gencap_total),
                    fmt_opt_metric(r.l120_sym, 1.0, 4, ""),
                    fmt_opt_metric(r.l120_ans, 1.0, 4, ""),
                    fmt_opt_metric(r.hp500_f1, 1.0, 4, ""),
                    fmt_s1(r.s1_leaks, r.s1_total),
                ));
            }
            out.push('\n');
        }

        if !self.active_runs.is_empty() {
            out.push_str("## Active / Paused Runs\n\n");
            out.push_str("| Run | Status | Host | Scope | r | LR | Steps | Notes |\n");
            out.push_str("|---|---|---|---|---:|---:|---:|---|\n");
            for r in &self.active_runs {
                let lr_str =
                    r.lr.map(|v| format!("{v:.1e}"))
                        .unwrap_or_else(|| "—".into());
                out.push_str(&format!(
                    "| `{}` | `{}` | `{}` | `{}` | {} | {} | {} | {} |\n",
                    r.run_id,
                    r.status,
                    r.gpu_host,
                    r.lora_scope.as_deref().unwrap_or("—"),
                    r.lora_r
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "—".into()),
                    lr_str,
                    r.steps.map(|v| v.to_string()).unwrap_or_else(|| "—".into()),
                    r.notes.replace('|', "/"),
                ));
            }
            out.push('\n');
        }

        out.push_str(&self.pareto_commercial.render_markdown());
        out.push('\n');

        if !quarantined_comm_rows.is_empty() {
            out.push_str("## Disqualified / Quarantined Commercial-Clean Checkpoints\n\n");
            out.push_str("| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |\n");
            out.push_str(
                "|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n",
            );
            for r in &quarantined_comm_rows {
                out.push_str(&format!(
                    "| `{}` | `{}` | {} | `{}` | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                    r.ckpt_id,
                    r.run_id,
                    r.step,
                    r.status,
                    fmt_opt_metric(r.wu25_overall, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_non_abs, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_abs, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_fa, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_multi_session, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_temp, 100.0, 2, "%"),
                    fmt_gencap(r.gencap_pass, r.gencap_total),
                    fmt_opt_metric(r.l120_sym, 1.0, 4, ""),
                    fmt_opt_metric(r.l120_ans, 1.0, 4, ""),
                    fmt_opt_metric(r.hp500_f1, 1.0, 4, ""),
                    fmt_s1(r.s1_leaks, r.s1_total),
                ));
            }
            out.push('\n');
        }

        if !research_rows.is_empty() {
            out.push_str("## Quarantined Research-Only Checkpoints (`research_only`)\n\n");
            out.push_str(
                "| Checkpoint | Run | Step | Wu25 | FA | GenCap | L120 Sym | HP100 F1 |\n",
            );
            out.push_str("|---|---|---:|---:|---:|---:|---:|---:|\n");
            for r in &research_rows {
                out.push_str(&format!(
                    "| `{}` | `{}` | {} | {} | {} | {} | {} | {} |\n",
                    r.ckpt_id,
                    r.run_id,
                    r.step,
                    fmt_opt_metric(r.wu25_overall, 100.0, 2, "%"),
                    fmt_opt_metric(r.wu25_fa, 100.0, 2, "%"),
                    fmt_gencap(r.gencap_pass, r.gencap_total),
                    fmt_opt_metric(r.l120_sym, 1.0, 4, ""),
                    fmt_opt_metric(r.hp100_f1, 1.0, 4, ""),
                ));
            }
            out.push('\n');
        }
        out
    }

    pub fn render_csv(&self) -> String {
        let mut out = String::from(
            "run_id,ckpt_id,step,stage,status,license_tier,created_at,wu25_overall,wu25_non_abs,wu25_abs,wu25_fa,wu25_multi_session,wu25_temp,wu25_ku,gencap_pass,gencap_total,l120_sym,l120_ans,l120_abs,hp500_f1,hp500_hit,hp100_f1,s1_leaks,s1_total\n",
        );
        for r in &self.rows {
            let fields = [
                csv_escape(&r.run_id),
                csv_escape(&r.ckpt_id),
                r.step.to_string(),
                csv_escape(&r.stage),
                csv_escape(&r.status),
                csv_escape(&r.license_tier),
                csv_escape(&r.created_at),
                opt_f64_csv(r.wu25_overall),
                opt_f64_csv(r.wu25_non_abs),
                opt_f64_csv(r.wu25_abs),
                opt_f64_csv(r.wu25_fa),
                opt_f64_csv(r.wu25_multi_session),
                opt_f64_csv(r.wu25_temp),
                opt_f64_csv(r.wu25_ku),
                opt_i64_csv(r.gencap_pass),
                opt_i64_csv(r.gencap_total),
                opt_f64_csv(r.l120_sym),
                opt_f64_csv(r.l120_ans),
                opt_f64_csv(r.l120_abs),
                opt_f64_csv(r.hp500_f1),
                opt_f64_csv(r.hp500_hit),
                opt_f64_csv(r.hp100_f1),
                opt_i64_csv(r.s1_leaks),
                opt_i64_csv(r.s1_total),
            ];
            out.push_str(&fields.join(","));
            out.push('\n');
        }
        out
    }

    pub fn render_jsonl(&self) -> Result<String> {
        let mut out = String::new();
        for r in &self.rows {
            out.push_str(&serde_json::to_string(r)?);
            out.push('\n');
        }
        Ok(out)
    }

    pub fn write_files(&self, out_dir: &Path) -> Result<LeaderboardFiles> {
        fs::create_dir_all(out_dir)?;
        let markdown_path = out_dir.join("leaderboard.md");
        let csv_path = out_dir.join("leaderboard.csv");
        let jsonl_path = out_dir.join("leaderboard.jsonl");
        fs::write(&markdown_path, self.render_markdown())?;
        fs::write(&csv_path, self.render_csv())?;
        fs::write(&jsonl_path, self.render_jsonl()?)?;
        Ok(LeaderboardFiles {
            markdown_path,
            csv_path,
            jsonl_path,
        })
    }
}
