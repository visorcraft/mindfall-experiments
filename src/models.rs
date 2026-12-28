use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{Result, TrialDbError};

pub const MAX_SNIPPET_CHARS: usize = 240;

pub const VALID_MODEL_FAMILIES: &[&str] = &["bolt_e4b", "qwen4_35b", "cascade3_30b"];
pub const VALID_STAGES: &[&str] = &["stage1", "stage2_dpo", "eval_only"];
pub const VALID_LICENSE_TIERS: &[&str] = &["commercial_clean", "research_only"];

/// Canonical per-model partitions `(slug, canonical_model_family)`.
pub const MODEL_PARTITIONS: &[(&str, &str)] = &[
    ("bolt", "bolt_e4b"),
    ("qwen4", "qwen4_35b"),
    ("cascade3", "cascade3_30b"),
];

/// Resolve a short model slug (`bolt`, `qwen4`, `cascade3`) or canonical
/// `model_family` (`bolt_e4b`, `qwen4_35b`, `cascade3_30b`) into its canonical
/// `model_family` identifier.
pub fn parse_model_family_alias(input: &str) -> Result<&'static str> {
    match input.trim().to_ascii_lowercase().as_str() {
        "bolt" | "bolt_e4b" => Ok("bolt_e4b"),
        "qwen4" | "qwen4_35b" => Ok("qwen4_35b"),
        "cascade3" | "cascade3_30b" => Ok("cascade3_30b"),
        other => Err(TrialDbError::Validation(format!(
            "invalid model_family '{other}' (expected one of {VALID_MODEL_FAMILIES:?} or slugs [\"bolt\", \"qwen4\", \"cascade3\"])"
        ))),
    }
}

/// Map a model family (or slug) to its directory slug (`bolt`, `qwen4`, `cascade3`).
pub fn model_family_slug(input: &str) -> Result<&'static str> {
    let canonical = parse_model_family_alias(input)?;
    for (slug, fam) in MODEL_PARTITIONS {
        if *fam == canonical {
            return Ok(slug);
        }
    }
    unreachable!("all canonical model families have a partition slug")
}

/// Human-readable display title for each model family.
pub fn model_family_display_name(input: &str) -> &'static str {
    match parse_model_family_alias(input).unwrap_or("bolt_e4b") {
        "bolt_e4b" => "Nemotron-3.5-Bolt-E4B",
        "qwen4_35b" => "Qwen4-35B-A3B",
        "cascade3_30b" => "Cascade 3-30B-A3B",
        _ => "Unknown",
    }
}

/// Typed hyperparameter configuration used for canonical `config_hash`
/// generation, causal knob diffing, and pre-launch dedup / micro-sweep checks.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct KnobsSpec {
    #[serde(default)]
    pub stage: Option<String>,
    #[serde(default)]
    pub parent_run_id: Option<String>,
    #[serde(default)]
    pub parent_ckpt_id: Option<String>,
    #[serde(default)]
    pub license_tier: Option<String>,
    #[serde(default)]
    pub lora_scope: Option<String>,
    #[serde(default)]
    pub lora_r: Option<i64>,
    #[serde(default)]
    pub freeze_mlp_lora: Option<bool>,
    #[serde(default)]
    pub merge_init: Option<bool>,
    #[serde(default)]
    pub oscar: Option<bool>,
    #[serde(default)]
    pub lr: Option<f64>,
    #[serde(default)]
    pub steps: Option<i64>,
    #[serde(default)]
    pub direct_eos: Option<f64>,
    #[serde(default)]
    pub onset_ce: Option<f64>,
    #[serde(default)]
    pub short_qa_eos: Option<f64>,
    #[serde(default)]
    pub long_ans_anti_eos_w: Option<f64>,
    #[serde(default)]
    pub long_ans_anti_eos_min_w: Option<i64>,
    #[serde(default)]
    pub multihop_w: Option<f64>,
    #[serde(default)]
    pub gate_kl_w: Option<f64>,
    #[serde(default)]
    pub gate_kl_evid_only: Option<bool>,
    #[serde(default)]
    pub brier_w: Option<f64>,
    #[serde(default)]
    pub tok2m_w: Option<f64>,
    #[serde(default)]
    pub priv_kl: Option<f64>,
    #[serde(default)]
    pub same_rag_kl: Option<f64>,
    #[serde(default)]
    pub abs_cap: Option<f64>,
    #[serde(default)]
    pub dataset_mix: Option<String>,
    #[serde(default)]
    pub dataset_sha256: Option<String>,
    /// Optional extra flags (e.g. `concise_losses_prose_only`, `quant_margin_w`,
    /// `plain_anchor_teacher`, `global_attn_lr_mult`, `brier_ins_w`) checked by
    /// retired-hypothesis guards.
    #[serde(default)]
    pub extra_flags: serde_json::Map<String, serde_json::Value>,
}

/// Known top-level JSON keys on [`KnobsSpec`]; any other top-level keys passed
/// to `--knobs-json` are automatically captured into `extra_flags` so users can
/// pass either flat CLI-style JSON or nested `"extra_flags": {...}`.
const KNOBS_KNOWN_FIELDS: &[&str] = &[
    "stage",
    "parent_run_id",
    "parent_ckpt_id",
    "license_tier",
    "lora_scope",
    "lora_r",
    "freeze_mlp_lora",
    "merge_init",
    "oscar",
    "lr",
    "steps",
    "direct_eos",
    "onset_ce",
    "short_qa_eos",
    "long_ans_anti_eos_w",
    "long_ans_anti_eos_min_w",
    "multihop_w",
    "gate_kl_w",
    "gate_kl_evid_only",
    "brier_w",
    "tok2m_w",
    "priv_kl",
    "same_rag_kl",
    "abs_cap",
    "dataset_mix",
    "dataset_sha256",
    "extra_flags",
    "cli_flags_json",
];

/// Record-envelope metadata keys on `RunRecord` that are ignored when a full
/// ledger-shaped run JSON object is passed directly to `trial-db check --knobs-json`.
const RUN_ENVELOPE_METADATA_FIELDS: &[&str] = &[
    "run_id",
    "created_at",
    "model_family",
    "git_sha",
    "gpu_host",
    "config_hash",
    "status",
    "notes",
];

impl KnobsSpec {
    /// Parse a candidate `--knobs-json` payload, accepting:
    /// 1. nested `"extra_flags": {...}`,
    /// 2. ledger-shaped `"cli_flags_json": "{...}"` (unpacked identically to `RunRecord::knobs()`), AND
    /// 3. flat top-level extra flags (such as `"concise_losses_prose_only": true`).
    pub fn parse_json(raw: &str) -> Result<Self> {
        let val: serde_json::Value = serde_json::from_str(raw)?;
        let mut knobs: Self = serde_json::from_value(val.clone())?;
        if let Some(obj) = val.as_object() {
            if let Some(cli_val) = obj.get("cli_flags_json") {
                let parsed_cli: Option<serde_json::Value> = match cli_val {
                    serde_json::Value::String(s) if !s.trim().is_empty() => {
                        Some(serde_json::from_str(s)?)
                    }
                    serde_json::Value::Object(_) => Some(cli_val.clone()),
                    _ => None,
                };
                if let Some(cli_obj) = parsed_cli.and_then(|v| v.as_object().cloned()) {
                    for (k, v) in cli_obj {
                        knobs.extra_flags.entry(k).or_insert(v);
                    }
                }
            }
            for (k, v) in obj {
                if !KNOBS_KNOWN_FIELDS.contains(&k.as_str())
                    && !RUN_ENVELOPE_METADATA_FIELDS.contains(&k.as_str())
                {
                    knobs.extra_flags.entry(k.clone()).or_insert(v.clone());
                }
            }
        }
        Ok(knobs)
    }
}

/// Difference on a single knob between two runs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct KnobDiff {
    pub knob: String,
    pub prior: String,
    pub candidate: String,
    pub normalized_delta: f64,
}

fn fmt_opt_str(v: &Option<String>) -> String {
    match v {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => "null".to_string(),
    }
}

fn fmt_opt_i64(v: Option<i64>) -> String {
    v.map(|n| n.to_string()).unwrap_or_else(|| "null".into())
}

fn fmt_opt_bool(v: Option<bool>) -> String {
    v.map(|b| b.to_string()).unwrap_or_else(|| "null".into())
}

fn fmt_opt_f64_canonical(v: Option<f64>) -> String {
    match v {
        Some(x) if x.is_finite() => {
            let norm = if x == 0.0 { 0.0 } else { x };
            format!("{norm:.12e}")
        }
        _ => "null".to_string(),
    }
}

fn fmt_opt_f64_human(v: Option<f64>) -> String {
    match v {
        Some(x) if x.is_finite() => {
            if x == 0.0 {
                "0".to_string()
            } else if x.abs() < 1e-3 || x.abs() >= 1e5 {
                format!("{x:.3e}")
            } else {
                let s = format!("{x:.6}");
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            }
        }
        _ => "null".to_string(),
    }
}

fn norm_opt_str(v: &Option<String>) -> Option<&str> {
    v.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

fn diff_f64_linear(
    knob: &str,
    prior: Option<f64>,
    cand: Option<f64>,
    scale: f64,
    diffs: &mut Vec<KnobDiff>,
) {
    let a = prior.unwrap_or(0.0);
    let b = cand.unwrap_or(0.0);
    if (a - b).abs() > 1e-12 || (prior.is_some() != cand.is_some() && (a - b).abs() > 1e-12) {
        let delta = ((a - b).abs() / scale.max(1e-12)).min(1.0);
        diffs.push(KnobDiff {
            knob: knob.to_string(),
            prior: fmt_opt_f64_human(prior),
            candidate: fmt_opt_f64_human(cand),
            normalized_delta: delta,
        });
    }
}

fn diff_f64_log10(knob: &str, prior: Option<f64>, cand: Option<f64>, diffs: &mut Vec<KnobDiff>) {
    match (prior, cand) {
        (Some(a), Some(b)) if a > 0.0 && b > 0.0 => {
            if (a - b).abs() > 1e-15 {
                let delta = (a.log10() - b.log10()).abs().min(1.0);
                diffs.push(KnobDiff {
                    knob: knob.to_string(),
                    prior: fmt_opt_f64_human(prior),
                    candidate: fmt_opt_f64_human(cand),
                    normalized_delta: delta,
                });
            }
        }
        (None, None) => {}
        _ => {
            let a = prior.unwrap_or(0.0);
            let b = cand.unwrap_or(0.0);
            if (a - b).abs() > 1e-15 {
                diffs.push(KnobDiff {
                    knob: knob.to_string(),
                    prior: fmt_opt_f64_human(prior),
                    candidate: fmt_opt_f64_human(cand),
                    normalized_delta: 1.0,
                });
            }
        }
    }
}

fn diff_bool(knob: &str, prior: Option<bool>, cand: Option<bool>, diffs: &mut Vec<KnobDiff>) {
    if prior.unwrap_or(false) != cand.unwrap_or(false) {
        diffs.push(KnobDiff {
            knob: knob.to_string(),
            prior: fmt_opt_bool(prior),
            candidate: fmt_opt_bool(cand),
            normalized_delta: 1.0,
        });
    }
}

fn diff_str(
    knob: &str,
    prior: &Option<String>,
    cand: &Option<String>,
    weight: f64,
    diffs: &mut Vec<KnobDiff>,
) {
    if norm_opt_str(prior) != norm_opt_str(cand) {
        diffs.push(KnobDiff {
            knob: knob.to_string(),
            prior: fmt_opt_str(prior),
            candidate: fmt_opt_str(cand),
            normalized_delta: weight,
        });
    }
}

fn extra_opt_f64(map: &serde_json::Map<String, serde_json::Value>, key: &str) -> Option<f64> {
    map.get(key)
        .and_then(|v| v.as_f64())
        .filter(|x| x.is_finite())
}

fn extra_opt_bool(map: &serde_json::Map<String, serde_json::Value>, key: &str) -> Option<bool> {
    map.get(key).and_then(|v| v.as_bool())
}

fn extra_opt_str<'a>(
    map: &'a serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<&'a str> {
    map.get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn canonical_json_string(val: &serde_json::Value) -> String {
    match val {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                fmt_opt_f64_canonical(Some(f))
            } else {
                n.to_string()
            }
        }
        serde_json::Value::String(s) => serde_json::to_string(s.trim()).unwrap_or_default(),
        serde_json::Value::Array(arr) => {
            let items: Vec<String> = arr.iter().map(canonical_json_string).collect();
            format!("[{}]", items.join(","))
        }
        serde_json::Value::Object(map) => {
            let sorted: BTreeMap<&str, &serde_json::Value> =
                map.iter().map(|(k, v)| (k.as_str(), v)).collect();
            let items: Vec<String> = sorted
                .into_iter()
                .map(|(k, v)| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(k).unwrap_or_default(),
                        canonical_json_string(v)
                    )
                })
                .collect();
            format!("{{{}}}", items.join(","))
        }
    }
}

fn human_json_value(val: Option<&serde_json::Value>) -> String {
    match val {
        None | Some(serde_json::Value::Null) => "null".to_string(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(serde_json::Value::Number(n)) => {
            if let Some(f) = n.as_f64() {
                fmt_opt_f64_human(Some(f))
            } else {
                n.to_string()
            }
        }
        Some(serde_json::Value::String(s)) => s.trim().to_string(),
        Some(other) => canonical_json_string(other),
    }
}

/// Canonical training-behavior keys inside `extra_flags` that carry calibrated
/// distance weights in `normalized_distance`. ALL `extra_flags` entries (even
/// future/custom ones) participate deterministically in both `canonical_config_hash`
/// and `normalized_distance`.
const CANONICAL_BOOL_EXTRA_KNOBS: &[&str] = &[
    "concise_losses_prose_only",
    "multihop_v2_body_only",
    "rpo_only",
    "dpo_two_pass_doc_vjp",
    "direct_eos_skip_compound",
    "empty_anchor_base_teacher",
    "require_system_prompt",
    "text_rag_only",
];

const CANONICAL_F64_EXTRA_KNOBS: &[(&str, f64)] = &[
    ("nearmiss_batch_fraction", 0.25),
    ("brier_ins_w", 6.0),
    ("global_attn_lr_mult", 20.0),
    ("teacher_kl", 0.50),
    ("ref_kl", 0.25),
    ("quant_margin_w", 0.05),
    ("anti_bare_cite_eos_w", 0.35),
    ("hard_pos_brier_w", 0.20),
    ("hard_pos_brier_post_cite_w", 0.50),
    ("abstain_brier_w", 0.20),
    ("anti_refusal_ul_w", 0.15),
    ("base_kl_anchor_w", 0.25),
    ("symbol_loss_weight", 2.0),
    ("onset_max_body_words", 4.0),
    ("direct_eos_max_body_words", 8.0),
    ("v_hidden_kd_w", 0.25),
    ("extra_sft_upsample", 1.0),
];

const CANONICAL_STR_EXTRA_KNOBS: &[(&str, f64)] = &[
    ("teacher_adapter", 0.80),
    ("plain_anchor_teacher", 0.80),
    ("scale_mode", 0.90),
    ("kv_preset", 0.90),
    ("system_prompt", 0.80),
    ("eval_arm", 0.90),
];

impl KnobsSpec {
    /// Deterministic SHA-256 hex digest over model family, stage, parent, typed
    /// hyperparameter knobs, dataset hash, and canonical training-behavior extra flags.
    pub fn canonical_config_hash(
        &self,
        model_family: &str,
        stage: &str,
        parent_run_id: Option<&str>,
    ) -> String {
        let mut parts = Vec::with_capacity(42);
        parts.push(format!("model_family={}", model_family.trim()));
        parts.push(format!("stage={}", stage.trim()));
        parts.push(format!(
            "parent_run_id={}",
            parent_run_id
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("null")
        ));
        if let Some(pck) = norm_opt_str(&self.parent_ckpt_id) {
            parts.push(format!("parent_ckpt_id={pck}"));
        }
        parts.push(format!("lora_scope={}", fmt_opt_str(&self.lora_scope)));
        parts.push(format!("lora_r={}", fmt_opt_i64(self.lora_r)));
        parts.push(format!(
            "freeze_mlp_lora={}",
            fmt_opt_bool(self.freeze_mlp_lora)
        ));
        parts.push(format!("merge_init={}", fmt_opt_bool(self.merge_init)));
        parts.push(format!("oscar={}", fmt_opt_bool(self.oscar)));
        parts.push(format!("lr={}", fmt_opt_f64_canonical(self.lr)));
        parts.push(format!("steps={}", fmt_opt_i64(self.steps)));
        parts.push(format!(
            "direct_eos={}",
            fmt_opt_f64_canonical(self.direct_eos)
        ));
        parts.push(format!("onset_ce={}", fmt_opt_f64_canonical(self.onset_ce)));
        parts.push(format!(
            "short_qa_eos={}",
            fmt_opt_f64_canonical(self.short_qa_eos)
        ));
        parts.push(format!(
            "long_ans_anti_eos_w={}",
            fmt_opt_f64_canonical(self.long_ans_anti_eos_w)
        ));
        parts.push(format!(
            "long_ans_anti_eos_min_w={}",
            fmt_opt_i64(self.long_ans_anti_eos_min_w)
        ));
        parts.push(format!(
            "multihop_w={}",
            fmt_opt_f64_canonical(self.multihop_w)
        ));
        parts.push(format!(
            "gate_kl_w={}",
            fmt_opt_f64_canonical(self.gate_kl_w)
        ));
        parts.push(format!(
            "gate_kl_evid_only={}",
            fmt_opt_bool(self.gate_kl_evid_only)
        ));
        parts.push(format!("brier_w={}", fmt_opt_f64_canonical(self.brier_w)));
        parts.push(format!("tok2m_w={}", fmt_opt_f64_canonical(self.tok2m_w)));
        parts.push(format!("priv_kl={}", fmt_opt_f64_canonical(self.priv_kl)));
        parts.push(format!(
            "same_rag_kl={}",
            fmt_opt_f64_canonical(self.same_rag_kl)
        ));
        parts.push(format!("abs_cap={}", fmt_opt_f64_canonical(self.abs_cap)));
        parts.push(format!("dataset_mix={}", fmt_opt_str(&self.dataset_mix)));
        parts.push(format!(
            "dataset_sha256={}",
            fmt_opt_str(&self.dataset_sha256)
        ));
        let sorted_extra: BTreeMap<&str, &serde_json::Value> = self
            .extra_flags
            .iter()
            .filter(|(_, v)| !v.is_null())
            .map(|(k, v)| (k.as_str(), v))
            .collect();
        for (key, val) in sorted_extra {
            parts.push(format!("extra.{key}={}", canonical_json_string(val)));
        }

        let payload = parts.join("\n");
        let digest = Sha256::digest(payload.as_bytes());
        hex_encode(&digest)
    }

    /// Compute calibrated Euclidean distance in normalized knob space plus the
    /// exact list of differing knobs between `prior` (`self`) and `candidate`.
    pub fn normalized_distance(&self, candidate: &KnobsSpec) -> (f64, Vec<KnobDiff>) {
        let mut diffs = Vec::new();

        diff_str("stage", &self.stage, &candidate.stage, 1.0, &mut diffs);
        diff_str(
            "parent_run_id",
            &self.parent_run_id,
            &candidate.parent_run_id,
            0.55,
            &mut diffs,
        );
        if norm_opt_str(&self.parent_ckpt_id).is_some()
            || norm_opt_str(&candidate.parent_ckpt_id).is_some()
        {
            diff_str(
                "parent_ckpt_id",
                &self.parent_ckpt_id,
                &candidate.parent_ckpt_id,
                0.35,
                &mut diffs,
            );
        }
        diff_str(
            "lora_scope",
            &self.lora_scope,
            &candidate.lora_scope,
            1.0,
            &mut diffs,
        );

        if self.lora_r != candidate.lora_r {
            let delta = match (self.lora_r, candidate.lora_r) {
                (Some(a), Some(b)) if a > 0 && b > 0 => {
                    (((a as f64).log2() - (b as f64).log2()).abs() * 0.5).min(1.0)
                }
                _ => 0.5,
            };
            diffs.push(KnobDiff {
                knob: "lora_r".to_string(),
                prior: fmt_opt_i64(self.lora_r),
                candidate: fmt_opt_i64(candidate.lora_r),
                normalized_delta: delta,
            });
        }

        diff_bool(
            "freeze_mlp_lora",
            self.freeze_mlp_lora,
            candidate.freeze_mlp_lora,
            &mut diffs,
        );
        diff_bool(
            "merge_init",
            self.merge_init,
            candidate.merge_init,
            &mut diffs,
        );
        diff_bool("oscar", self.oscar, candidate.oscar, &mut diffs);
        diff_f64_log10("lr", self.lr, candidate.lr, &mut diffs);

        if self.steps != candidate.steps {
            let a = self.steps.unwrap_or(0) as f64;
            let b = candidate.steps.unwrap_or(0) as f64;
            let denom = a.abs().max(b.abs()).max(20.0);
            let delta = ((a - b).abs() / denom).min(1.0);
            if delta > 0.0 {
                diffs.push(KnobDiff {
                    knob: "steps".to_string(),
                    prior: fmt_opt_i64(self.steps),
                    candidate: fmt_opt_i64(candidate.steps),
                    normalized_delta: delta,
                });
            }
        }

        diff_f64_linear(
            "direct_eos",
            self.direct_eos,
            candidate.direct_eos,
            0.35,
            &mut diffs,
        );
        diff_f64_linear(
            "onset_ce",
            self.onset_ce,
            candidate.onset_ce,
            0.50,
            &mut diffs,
        );
        diff_f64_linear(
            "short_qa_eos",
            self.short_qa_eos,
            candidate.short_qa_eos,
            0.30,
            &mut diffs,
        );
        diff_f64_linear(
            "long_ans_anti_eos_w",
            self.long_ans_anti_eos_w,
            candidate.long_ans_anti_eos_w,
            0.25,
            &mut diffs,
        );

        if self.long_ans_anti_eos_min_w != candidate.long_ans_anti_eos_min_w {
            let delta = match (
                self.long_ans_anti_eos_min_w,
                candidate.long_ans_anti_eos_min_w,
            ) {
                (Some(a), Some(b)) => {
                    let crossed_band = (a >= 100) != (b >= 100);
                    if crossed_band {
                        0.85
                    } else {
                        (((a - b).abs() as f64) / 50.0).min(1.0)
                    }
                }
                _ => 0.5,
            };
            diffs.push(KnobDiff {
                knob: "long_ans_anti_eos_min_w".to_string(),
                prior: fmt_opt_i64(self.long_ans_anti_eos_min_w),
                candidate: fmt_opt_i64(candidate.long_ans_anti_eos_min_w),
                normalized_delta: delta,
            });
        }

        diff_f64_linear(
            "multihop_w",
            self.multihop_w,
            candidate.multihop_w,
            0.25,
            &mut diffs,
        );
        diff_f64_linear(
            "gate_kl_w",
            self.gate_kl_w,
            candidate.gate_kl_w,
            2.0,
            &mut diffs,
        );
        diff_bool(
            "gate_kl_evid_only",
            self.gate_kl_evid_only,
            candidate.gate_kl_evid_only,
            &mut diffs,
        );
        diff_f64_linear("brier_w", self.brier_w, candidate.brier_w, 0.20, &mut diffs);
        diff_f64_linear("tok2m_w", self.tok2m_w, candidate.tok2m_w, 0.40, &mut diffs);
        diff_f64_linear("priv_kl", self.priv_kl, candidate.priv_kl, 1.0, &mut diffs);
        diff_f64_linear(
            "same_rag_kl",
            self.same_rag_kl,
            candidate.same_rag_kl,
            0.50,
            &mut diffs,
        );
        diff_f64_linear("abs_cap", self.abs_cap, candidate.abs_cap, 0.05, &mut diffs);

        let mix_changed = norm_opt_str(&self.dataset_mix) != norm_opt_str(&candidate.dataset_mix);
        let sha_changed =
            norm_opt_str(&self.dataset_sha256) != norm_opt_str(&candidate.dataset_sha256);
        if mix_changed {
            diffs.push(KnobDiff {
                knob: "dataset_mix".to_string(),
                prior: fmt_opt_str(&self.dataset_mix),
                candidate: fmt_opt_str(&candidate.dataset_mix),
                normalized_delta: 1.0,
            });
        }
        if sha_changed {
            diffs.push(KnobDiff {
                knob: "dataset_sha256".to_string(),
                prior: fmt_opt_str(&self.dataset_sha256),
                candidate: fmt_opt_str(&candidate.dataset_sha256),
                normalized_delta: if mix_changed { 0.0 } else { 0.65 },
            });
        }

        let mut handled_extra: BTreeSet<&str> = BTreeSet::new();
        for key in CANONICAL_BOOL_EXTRA_KNOBS {
            handled_extra.insert(*key);
            let a = extra_opt_bool(&self.extra_flags, key);
            let b = extra_opt_bool(&candidate.extra_flags, key);
            if a.is_some() || b.is_some() {
                diff_bool(key, a, b, &mut diffs);
            }
        }
        for (key, scale) in CANONICAL_F64_EXTRA_KNOBS {
            handled_extra.insert(*key);
            let a = extra_opt_f64(&self.extra_flags, key);
            let b = extra_opt_f64(&candidate.extra_flags, key);
            if a.is_some() || b.is_some() {
                diff_f64_linear(key, a, b, *scale, &mut diffs);
            }
        }
        for (key, weight) in CANONICAL_STR_EXTRA_KNOBS {
            handled_extra.insert(*key);
            let a = extra_opt_str(&self.extra_flags, key).map(ToString::to_string);
            let b = extra_opt_str(&candidate.extra_flags, key).map(ToString::to_string);
            if a.is_some() || b.is_some() {
                diff_str(key, &a, &b, *weight, &mut diffs);
            }
        }

        // Deterministic fallback for ANY remaining/future extra_flags keys so
        // novel knobs can never be silently dropped as distance=0.0 duplicates.
        let mut remaining_keys: BTreeSet<&str> = BTreeSet::new();
        for k in self.extra_flags.keys() {
            if !handled_extra.contains(k.as_str()) {
                remaining_keys.insert(k.as_str());
            }
        }
        for k in candidate.extra_flags.keys() {
            if !handled_extra.contains(k.as_str()) {
                remaining_keys.insert(k.as_str());
            }
        }
        for key in remaining_keys {
            let a = self.extra_flags.get(key).filter(|v| !v.is_null());
            let b = candidate.extra_flags.get(key).filter(|v| !v.is_null());
            let ca = a.map(canonical_json_string);
            let cb = b.map(canonical_json_string);
            if ca != cb {
                let delta = match (
                    a.and_then(|v| v.as_f64()).filter(|x| x.is_finite()),
                    b.and_then(|v| v.as_f64()).filter(|x| x.is_finite()),
                ) {
                    (Some(x), Some(y)) => {
                        let denom = x.abs().max(y.abs()).max(1.0);
                        ((x - y).abs() / denom).clamp(0.10, 0.85)
                    }
                    _ => 0.80,
                };
                diffs.push(KnobDiff {
                    knob: key.to_string(),
                    prior: human_json_value(a),
                    candidate: human_json_value(b),
                    normalized_delta: delta,
                });
            }
        }

        let sq_sum: f64 = diffs
            .iter()
            .map(|d| d.normalized_delta * d.normalized_delta)
            .sum();
        (sq_sum.sqrt(), diffs)
    }

    /// Return names of knobs that changed between `self` (parent) and `child`,
    /// ignoring `parent_run_id` and `stage` metadata unless only those changed.
    pub fn changed_knob_names(&self, child: &KnobsSpec) -> Vec<String> {
        let (_, diffs) = self.normalized_distance(child);
        diffs
            .into_iter()
            .filter(|d| d.knob != "parent_run_id" && d.knob != "dataset_sha256")
            .map(|d| d.knob)
            .collect()
    }
}

/// Row in the `runs` MongrelDB table.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RunRecord {
    pub run_id: String,
    pub created_at: String,
    pub model_family: String,
    pub git_sha: String,
    pub gpu_host: String,
    pub stage: String,
    #[serde(default)]
    pub parent_run_id: Option<String>,
    #[serde(default)]
    pub parent_ckpt_id: Option<String>,
    pub license_tier: String,
    #[serde(default)]
    pub config_hash: String,
    #[serde(default)]
    pub lora_scope: Option<String>,
    #[serde(default)]
    pub lora_r: Option<i64>,
    #[serde(default)]
    pub freeze_mlp_lora: Option<bool>,
    #[serde(default)]
    pub merge_init: Option<bool>,
    #[serde(default)]
    pub oscar: Option<bool>,
    #[serde(default)]
    pub lr: Option<f64>,
    #[serde(default)]
    pub steps: Option<i64>,
    #[serde(default)]
    pub direct_eos: Option<f64>,
    #[serde(default)]
    pub onset_ce: Option<f64>,
    #[serde(default)]
    pub short_qa_eos: Option<f64>,
    #[serde(default)]
    pub long_ans_anti_eos_w: Option<f64>,
    #[serde(default)]
    pub long_ans_anti_eos_min_w: Option<i64>,
    #[serde(default)]
    pub multihop_w: Option<f64>,
    #[serde(default)]
    pub gate_kl_w: Option<f64>,
    #[serde(default)]
    pub gate_kl_evid_only: Option<bool>,
    #[serde(default)]
    pub brier_w: Option<f64>,
    #[serde(default)]
    pub tok2m_w: Option<f64>,
    #[serde(default)]
    pub priv_kl: Option<f64>,
    #[serde(default)]
    pub same_rag_kl: Option<f64>,
    #[serde(default)]
    pub abs_cap: Option<f64>,
    #[serde(default)]
    pub dataset_mix: Option<String>,
    #[serde(default)]
    pub dataset_sha256: Option<String>,
    #[serde(default = "default_empty_json_obj")]
    pub cli_flags_json: String,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub notes: String,
}

fn default_empty_json_obj() -> String {
    "{}".to_string()
}

fn default_status() -> String {
    "completed".to_string()
}

impl RunRecord {
    pub fn knobs(&self) -> KnobsSpec {
        let extra_flags = serde_json::from_str::<serde_json::Value>(&self.cli_flags_json)
            .ok()
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        KnobsSpec {
            stage: Some(self.stage.clone()),
            parent_run_id: self.parent_run_id.clone(),
            parent_ckpt_id: self.parent_ckpt_id.clone(),
            license_tier: Some(self.license_tier.clone()),
            lora_scope: self.lora_scope.clone(),
            lora_r: self.lora_r,
            freeze_mlp_lora: self.freeze_mlp_lora,
            merge_init: self.merge_init,
            oscar: self.oscar,
            lr: self.lr,
            steps: self.steps,
            direct_eos: self.direct_eos,
            onset_ce: self.onset_ce,
            short_qa_eos: self.short_qa_eos,
            long_ans_anti_eos_w: self.long_ans_anti_eos_w,
            long_ans_anti_eos_min_w: self.long_ans_anti_eos_min_w,
            multihop_w: self.multihop_w,
            gate_kl_w: self.gate_kl_w,
            gate_kl_evid_only: self.gate_kl_evid_only,
            brier_w: self.brier_w,
            tok2m_w: self.tok2m_w,
            priv_kl: self.priv_kl,
            same_rag_kl: self.same_rag_kl,
            abs_cap: self.abs_cap,
            dataset_mix: self.dataset_mix.clone(),
            dataset_sha256: self.dataset_sha256.clone(),
            extra_flags,
        }
    }

    pub fn compute_config_hash(&self) -> String {
        self.knobs().canonical_config_hash(
            &self.model_family,
            &self.stage,
            self.parent_run_id.as_deref(),
        )
    }

    pub fn ensure_config_hash(&mut self) {
        self.config_hash = self.compute_config_hash();
    }

    pub fn validate(&self) -> Result<()> {
        if self.run_id.trim().is_empty() {
            return Err(TrialDbError::Validation("run_id cannot be empty".into()));
        }
        if !VALID_MODEL_FAMILIES.contains(&self.model_family.as_str()) {
            return Err(TrialDbError::Validation(format!(
                "invalid model_family '{}' for run '{}'; expected one of {:?}",
                self.model_family, self.run_id, VALID_MODEL_FAMILIES
            )));
        }
        if !VALID_STAGES.contains(&self.stage.as_str()) {
            return Err(TrialDbError::Validation(format!(
                "invalid stage '{}' for run '{}'; expected one of {:?}",
                self.stage, self.run_id, VALID_STAGES
            )));
        }
        if !VALID_LICENSE_TIERS.contains(&self.license_tier.as_str()) {
            return Err(TrialDbError::Validation(format!(
                "invalid license_tier '{}' for run '{}'; expected one of {:?}",
                self.license_tier, self.run_id, VALID_LICENSE_TIERS
            )));
        }
        if !self.config_hash.trim().is_empty() {
            let expected = self.compute_config_hash();
            if self.config_hash != expected {
                return Err(TrialDbError::Validation(format!(
                    "run '{}' supplied config_hash '{}' does not match canonical SHA-256 '{expected}'",
                    self.run_id, self.config_hash
                )));
            }
        }
        let parsed_cli: serde_json::Value =
            serde_json::from_str(&self.cli_flags_json).map_err(|e| {
                TrialDbError::Validation(format!(
                    "run '{}' has malformed cli_flags_json: {e}",
                    self.run_id
                ))
            })?;
        if !parsed_cli.is_object() {
            return Err(TrialDbError::Validation(format!(
                "run '{}' cli_flags_json must be a JSON object",
                self.run_id
            )));
        }
        let ctx = format!("run:{}", self.run_id);
        validate_public_hygiene(&ctx, &self.run_id)?;
        validate_public_hygiene(&ctx, &self.created_at)?;
        validate_public_hygiene(&ctx, &self.git_sha)?;
        validate_public_hygiene(&ctx, &self.gpu_host)?;
        validate_public_hygiene(&ctx, &self.cli_flags_json)?;
        validate_public_hygiene(&ctx, &self.status)?;
        validate_public_hygiene(&ctx, &self.notes)?;
        if let Some(parent) = &self.parent_run_id {
            validate_public_hygiene(&ctx, parent)?;
        }
        if let Some(pck) = &self.parent_ckpt_id {
            validate_public_hygiene(&ctx, pck)?;
            if self.parent_run_id.is_none() {
                return Err(TrialDbError::Validation(format!(
                    "{ctx}: parent_ckpt_id '{pck}' requires parent_run_id to be set"
                )));
            }
        }
        if let Some(scope) = &self.lora_scope {
            validate_public_hygiene(&ctx, scope)?;
        }
        if let Some(mix) = &self.dataset_mix {
            validate_public_hygiene(&ctx, mix)?;
        }
        if let Some(sha) = &self.dataset_sha256 {
            validate_public_hygiene(&ctx, sha)?;
        }
        validate_opt_non_neg_i64(&ctx, "lora_r", self.lora_r)?;
        validate_opt_non_neg_i64(&ctx, "steps", self.steps)?;
        validate_opt_non_neg_i64(
            &ctx,
            "long_ans_anti_eos_min_w",
            self.long_ans_anti_eos_min_w,
        )?;
        for (name, val) in [
            ("lr", self.lr),
            ("direct_eos", self.direct_eos),
            ("onset_ce", self.onset_ce),
            ("short_qa_eos", self.short_qa_eos),
            ("long_ans_anti_eos_w", self.long_ans_anti_eos_w),
            ("multihop_w", self.multihop_w),
            ("gate_kl_w", self.gate_kl_w),
            ("brier_w", self.brier_w),
            ("tok2m_w", self.tok2m_w),
            ("priv_kl", self.priv_kl),
            ("same_rag_kl", self.same_rag_kl),
        ] {
            validate_opt_non_neg_f64(&ctx, name, val)?;
        }
        validate_opt_unit_f64(&ctx, "abs_cap", self.abs_cap)?;
        Ok(())
    }
}

/// Row in the `checkpoints` MongrelDB table.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CheckpointRecord {
    pub ckpt_id: String,
    pub run_id: String,
    pub step: i64,
    #[serde(default)]
    pub gencap_pass: Option<i64>,
    #[serde(default)]
    pub gencap_total: Option<i64>,
    #[serde(default)]
    pub s1_leaks: Option<i64>,
    #[serde(default)]
    pub s1_total: Option<i64>,
    #[serde(default)]
    pub l120_sym: Option<f64>,
    #[serde(default)]
    pub l120_ans: Option<f64>,
    #[serde(default)]
    pub l120_abs: Option<f64>,
    #[serde(default)]
    pub hp100_f1: Option<f64>,
    #[serde(default)]
    pub hp100_em: Option<f64>,
    #[serde(default)]
    pub hp100_hit: Option<f64>,
    #[serde(default)]
    pub hp100_words: Option<f64>,
    #[serde(default)]
    pub hp500_f1: Option<f64>,
    #[serde(default)]
    pub hp500_em: Option<f64>,
    #[serde(default)]
    pub hp500_hit: Option<f64>,
    #[serde(default)]
    pub hp500_words: Option<f64>,
    #[serde(default)]
    pub wu25_overall: Option<f64>,
    #[serde(default)]
    pub wu25_non_abs: Option<f64>,
    #[serde(default)]
    pub wu25_abs: Option<f64>,
    #[serde(default)]
    pub wu25_fa: Option<f64>,
    #[serde(default)]
    pub wu25_multi_session: Option<f64>,
    #[serde(default)]
    pub wu25_ku: Option<f64>,
    #[serde(default)]
    pub wu25_pref: Option<f64>,
    #[serde(default)]
    pub wu25_ss_a: Option<f64>,
    #[serde(default)]
    pub wu25_ss_u: Option<f64>,
    #[serde(default)]
    pub wu25_temp: Option<f64>,
    #[serde(default)]
    pub multihop_applied: Option<i64>,
    #[serde(default)]
    pub multihop_i_ab: Option<f64>,
    #[serde(default)]
    pub brier_ins: Option<i64>,
    #[serde(default)]
    pub brier_hp: Option<i64>,
    #[serde(default)]
    pub brier_pc: Option<i64>,
    #[serde(default)]
    pub gkl: Option<f64>,
    #[serde(default)]
    pub pkl: Option<f64>,
    #[serde(default = "default_empty_json_obj")]
    pub telemetry_json: String,
}

impl CheckpointRecord {
    pub fn validate(&self) -> Result<()> {
        if self.ckpt_id.trim().is_empty() {
            return Err(TrialDbError::Validation("ckpt_id cannot be empty".into()));
        }
        if self.run_id.trim().is_empty() {
            return Err(TrialDbError::Validation(format!(
                "checkpoint '{}' missing run_id",
                self.ckpt_id
            )));
        }
        let ctx = format!("ckpt:{}", self.ckpt_id);
        validate_public_hygiene(&ctx, &self.ckpt_id)?;
        validate_public_hygiene(&ctx, &self.run_id)?;
        validate_public_hygiene(&ctx, &self.telemetry_json)?;
        if self.step < 0 {
            return Err(TrialDbError::Validation(format!(
                "{ctx}: step must be >= 0 (got {})",
                self.step
            )));
        }
        validate_opt_non_neg_i64(&ctx, "gencap_pass", self.gencap_pass)?;
        validate_opt_non_neg_i64(&ctx, "gencap_total", self.gencap_total)?;
        if let (Some(p), Some(t)) = (self.gencap_pass, self.gencap_total) {
            if p > t {
                return Err(TrialDbError::Validation(format!(
                    "{ctx}: gencap_pass ({p}) exceeds gencap_total ({t})"
                )));
            }
        }
        validate_opt_non_neg_i64(&ctx, "s1_leaks", self.s1_leaks)?;
        validate_opt_non_neg_i64(&ctx, "s1_total", self.s1_total)?;
        if let (Some(l), Some(t)) = (self.s1_leaks, self.s1_total) {
            if l > t {
                return Err(TrialDbError::Validation(format!(
                    "{ctx}: s1_leaks ({l}) exceeds s1_total ({t})"
                )));
            }
        }
        validate_opt_non_neg_i64(&ctx, "multihop_applied", self.multihop_applied)?;
        validate_opt_non_neg_i64(&ctx, "brier_ins", self.brier_ins)?;
        validate_opt_non_neg_i64(&ctx, "brier_hp", self.brier_hp)?;
        validate_opt_non_neg_i64(&ctx, "brier_pc", self.brier_pc)?;
        for (name, val) in [
            ("l120_sym", self.l120_sym),
            ("l120_ans", self.l120_ans),
            ("l120_abs", self.l120_abs),
            ("hp100_f1", self.hp100_f1),
            ("hp100_em", self.hp100_em),
            ("hp100_hit", self.hp100_hit),
            ("hp500_f1", self.hp500_f1),
            ("hp500_em", self.hp500_em),
            ("hp500_hit", self.hp500_hit),
            ("wu25_overall", self.wu25_overall),
            ("wu25_non_abs", self.wu25_non_abs),
            ("wu25_abs", self.wu25_abs),
            ("wu25_fa", self.wu25_fa),
            ("wu25_multi_session", self.wu25_multi_session),
            ("wu25_ku", self.wu25_ku),
            ("wu25_pref", self.wu25_pref),
            ("wu25_ss_a", self.wu25_ss_a),
            ("wu25_ss_u", self.wu25_ss_u),
            ("wu25_temp", self.wu25_temp),
        ] {
            validate_opt_unit_f64(&ctx, name, val)?;
        }
        validate_opt_non_neg_f64(&ctx, "hp100_words", self.hp100_words)?;
        validate_opt_non_neg_f64(&ctx, "hp500_words", self.hp500_words)?;
        validate_opt_non_neg_f64(&ctx, "gkl", self.gkl)?;
        validate_opt_non_neg_f64(&ctx, "pkl", self.pkl)?;
        if let Some(i_ab) = self.multihop_i_ab {
            if !i_ab.is_finite() {
                return Err(TrialDbError::Validation(format!(
                    "{ctx}: multihop_i_ab must be finite"
                )));
            }
        }
        Ok(())
    }
}

/// Row in the `failure_traces` MongrelDB table.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FailureTraceRecord {
    pub trace_id: String,
    pub run_id: String,
    pub step: i64,
    pub suite: String,
    pub question_id: String,
    pub failure_mode: String,
    pub pred_snippet: String,
    pub gold: String,
    pub root_cause: String,
}

impl FailureTraceRecord {
    pub fn validate(&self) -> Result<()> {
        if self.trace_id.trim().is_empty() || self.run_id.trim().is_empty() {
            return Err(TrialDbError::Validation(
                "trace_id and run_id cannot be empty".into(),
            ));
        }
        if self.step < 0 {
            return Err(TrialDbError::Validation(format!(
                "trace '{}' step must be >= 0 (got {})",
                self.trace_id, self.step
            )));
        }
        if self.pred_snippet.chars().count() > MAX_SNIPPET_CHARS {
            return Err(TrialDbError::HygieneViolation(format!(
                "trace '{}' pred_snippet exceeds {MAX_SNIPPET_CHARS} chars ({})",
                self.trace_id,
                self.pred_snippet.chars().count()
            )));
        }
        if self.gold.chars().count() > MAX_SNIPPET_CHARS {
            return Err(TrialDbError::HygieneViolation(format!(
                "trace '{}' gold exceeds {MAX_SNIPPET_CHARS} chars ({})",
                self.trace_id,
                self.gold.chars().count()
            )));
        }
        let ctx = format!("trace:{}", self.trace_id);
        validate_public_hygiene(&ctx, &self.trace_id)?;
        validate_public_hygiene(&ctx, &self.run_id)?;
        validate_public_hygiene(&ctx, &self.suite)?;
        validate_public_hygiene(&ctx, &self.question_id)?;
        validate_public_hygiene(&ctx, &self.failure_mode)?;
        validate_public_hygiene(&ctx, &self.pred_snippet)?;
        validate_public_hygiene(&ctx, &self.gold)?;
        validate_public_hygiene(&ctx, &self.root_cause)?;
        Ok(())
    }
}

/// Row in the `retired_hypotheses` MongrelDB table.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RetiredHypothesisRecord {
    pub hyp_id: String,
    pub name: String,
    pub model_family: String,
    pub evidence_run_ids: String,
    pub reason: String,
    pub do_not_repeat_rule: String,
}

impl RetiredHypothesisRecord {
    pub fn validate(&self) -> Result<()> {
        if self.hyp_id.trim().is_empty() || self.name.trim().is_empty() {
            return Err(TrialDbError::Validation(
                "hyp_id and name cannot be empty".into(),
            ));
        }
        if self.model_family != "all" && !VALID_MODEL_FAMILIES.contains(&self.model_family.as_str())
        {
            return Err(TrialDbError::Validation(format!(
                "invalid model_family '{}' on hypothesis '{}'",
                self.model_family, self.hyp_id
            )));
        }
        let ctx = format!("hypothesis:{}", self.hyp_id);
        validate_public_hygiene(&ctx, &self.hyp_id)?;
        validate_public_hygiene(&ctx, &self.name)?;
        validate_public_hygiene(&ctx, &self.evidence_run_ids)?;
        validate_public_hygiene(&ctx, &self.reason)?;
        validate_public_hygiene(&ctx, &self.do_not_repeat_rule)?;
        Ok(())
    }
}

/// Truncate diagnostic text cleanly to at most `MAX_SNIPPET_CHARS` characters.
pub fn truncate_snippet(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= MAX_SNIPPET_CHARS {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(MAX_SNIPPET_CHARS - 3).collect();
    out.push_str("...");
    out
}

/// Fail-closed open-repository hygiene checker blocking IPv4 addresses, local
/// machine paths, SSH strings, and secret token prefixes from entering ledger
/// files or MongrelDB tables.
pub fn validate_public_hygiene(context: &str, text: &str) -> Result<()> {
    let lower = text.to_ascii_lowercase();
    let forbidden_ci_substrings = [
        "/home/",
        "/work/",
        "/root/",
        "/users/",
        "/content/",
        "c:\\users\\",
        "c:/users/",
        "ssh://",
        "-----begin ",
    ];
    for needle in forbidden_ci_substrings {
        if lower.contains(needle) {
            return Err(TrialDbError::HygieneViolation(format!(
                "{context}: forbidden local path, ssh URL, or private key marker '{needle}'"
            )));
        }
    }
    let forbidden_token_substrings = [
        "ghp_",
        "gho_",
        "ghu_",
        "ghs_",
        "ghr_",
        "github_pat_",
        "sk-proj-",
        "sk-ant-",
        "sk-live-",
        "sk_live_",
        "xai-",
    ];
    for needle in forbidden_token_substrings {
        if text.contains(needle) || lower.contains(needle) {
            return Err(TrialDbError::HygieneViolation(format!(
                "{context}: forbidden secret token prefix '{needle}'"
            )));
        }
    }
    if contains_word_prefix(text, "hf_")
        || contains_word_prefix(&lower, "hf_")
        || contains_word_prefix(text, "AKIA")
    {
        return Err(TrialDbError::HygieneViolation(format!(
            "{context}: forbidden HuggingFace or cloud access key token prefix"
        )));
    }
    if contains_word_prefix(&lower, "ssh ")
        || contains_word_prefix(&lower, "scp ")
        || contains_word_prefix(&lower, "rsync ")
        || contains_word_prefix(&lower, "bearer ")
    {
        return Err(TrialDbError::HygieneViolation(format!(
            "{context}: forbidden credential or remote shell command text"
        )));
    }
    if let Some(target) = find_user_at_host(text) {
        return Err(TrialDbError::HygieneViolation(format!(
            "{context}: forbidden user@host target '{target}'"
        )));
    }
    if let Some(ip) = find_ipv4_literal(text) {
        return Err(TrialDbError::HygieneViolation(format!(
            "{context}: forbidden IPv4 address '{ip}'"
        )));
    }
    Ok(())
}

/// Detects SSH-style `user@host` targets (where the right side starts with an
/// ASCII letter, ignoring metric shorthand like `lme500@50` or `hit@47.2w`).
fn find_user_at_host(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b != b'@' || idx == 0 || idx + 2 >= bytes.len() {
            continue;
        }
        let mut left = idx;
        while left > 0
            && (bytes[left - 1].is_ascii_alphanumeric()
                || matches!(bytes[left - 1], b'.' | b'_' | b'-'))
        {
            left -= 1;
        }
        if idx - left < 2 || !bytes[left].is_ascii_alphabetic() {
            continue;
        }
        if !bytes[idx + 1].is_ascii_alphabetic() {
            continue;
        }
        let mut right = idx + 1;
        while right < bytes.len()
            && (bytes[right].is_ascii_alphanumeric() || matches!(bytes[right], b'.' | b'-'))
        {
            right += 1;
        }
        if right - (idx + 1) >= 2 {
            return Some(text[left..right].to_string());
        }
    }
    None
}

fn contains_word_prefix(text: &str, prefix: &str) -> bool {
    let bytes = text.as_bytes();
    let mut offset = 0;
    while let Some(pos) = text[offset..].find(prefix) {
        let abs = offset + pos;
        let boundary_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        if boundary_ok {
            return true;
        }
        offset = abs + 1;
    }
    false
}

/// Detects standalone dotted-quad IPv4 addresses (`a.b.c.d` where each octet is
/// 0..=255) while ignoring 3-part semver strings (`0.70.4`) and decimal metrics.
pub fn find_ipv4_literal(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let prev_ok = start == 0
                || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
            let next_ok =
                i == bytes.len() || !(bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_');
            if prev_ok && next_ok {
                let token = &text[start..i];
                let parts: Vec<&str> = token.split('.').collect();
                if parts.len() == 4
                    && parts
                        .iter()
                        .all(|p| !p.is_empty() && p.len() <= 3 && p.parse::<u8>().is_ok())
                {
                    return Some(token.to_string());
                }
            }
        } else {
            i += 1;
        }
    }
    None
}

fn validate_opt_non_neg_i64(ctx: &str, field: &str, val: Option<i64>) -> Result<()> {
    if let Some(v) = val {
        if v < 0 {
            return Err(TrialDbError::Validation(format!(
                "{ctx}: {field} must be >= 0 (got {v})"
            )));
        }
    }
    Ok(())
}

fn validate_opt_non_neg_f64(ctx: &str, field: &str, val: Option<f64>) -> Result<()> {
    if let Some(v) = val {
        if !v.is_finite() || v < 0.0 {
            return Err(TrialDbError::Validation(format!(
                "{ctx}: {field} must be finite and >= 0.0 (got {v})"
            )));
        }
    }
    Ok(())
}

fn validate_opt_unit_f64(ctx: &str, field: &str, val: Option<f64>) -> Result<()> {
    if let Some(v) = val {
        if !v.is_finite() || !(0.0..=1.0).contains(&v) {
            return Err(TrialDbError::Validation(format!(
                "{ctx}: {field} must be in [0.0, 1.0] (got {v})"
            )));
        }
    }
    Ok(())
}

/// Single shared commercial-clean provenance validator enforced identically across
/// `trial-db check`, `sync`, `rebuild`, and `ingest` (`upsert_run`).
///
/// When `license_tier == "commercial_clean"`, returns a non-empty list of violation
/// descriptions if:
/// 1. `dataset_mix` references a `cc_by_sa` / `sharealike` / `non_commercial` dataset,
/// 2. `parent_run_id` (or any transitive ancestor) is missing/unknown OR has
///    `license_tier != "commercial_clean"`, OR
/// 3. `extra_flags.{teacher_adapter,init_adapter}` references a non-commercial run
///    or a `cc_by_sa` / `sharealike` / `non_commercial` artifact.
pub fn validate_commercial_provenance(
    self_run_id: Option<&str>,
    license_tier: &str,
    dataset_mix: Option<&str>,
    parent_run_id: Option<&str>,
    extra_flags: &serde_json::Map<String, serde_json::Value>,
    run_map: &HashMap<&str, &RunRecord>,
) -> Vec<String> {
    if license_tier != "commercial_clean" {
        return Vec::new();
    }
    let mut violations = Vec::new();

    let mix_lower = dataset_mix.unwrap_or("").to_ascii_lowercase();
    if mix_lower.contains("cc_by_sa")
        || mix_lower.contains("cc-by-sa")
        || mix_lower.contains("sharealike")
        || mix_lower.contains("non_commercial")
    {
        violations.push(format!(
            "dataset_mix='{mix_lower}' contains non-commercial / CC-BY-SA third-party dataset under license_tier='commercial_clean'"
        ));
    }

    let mut visited: HashSet<&str> = HashSet::new();
    if let Some(self_id) = self_run_id {
        visited.insert(self_id);
    }
    let mut cur = parent_run_id.map(str::trim).filter(|s| !s.is_empty());
    while let Some(pid) = cur {
        if !visited.insert(pid) {
            break;
        }
        match run_map.get(pid) {
            Some(anc) => {
                if anc.license_tier != "commercial_clean" {
                    violations.push(format!(
                        "commercial_clean run transitively descends from non-commercial ancestor '{}' (license_tier='{}')",
                        anc.run_id, anc.license_tier
                    ));
                    break;
                }
                cur = anc
                    .parent_run_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
            }
            None => {
                violations.push(format!(
                    "commercial_clean run references unknown ancestor '{pid}' whose commercial lineage cannot be verified"
                ));
                break;
            }
        }
    }

    for adapter_key in ["teacher_adapter", "init_adapter"] {
        if let Some(adapter_ref) = extra_opt_str(extra_flags, adapter_key) {
            let lower = adapter_ref.to_ascii_lowercase();
            if lower.contains("cc_by_sa")
                || lower.contains("cc-by-sa")
                || lower.contains("sharealike")
                || lower.contains("non_commercial")
            {
                violations.push(format!(
                    "commercial_clean run references non-commercial {adapter_key}='{adapter_ref}'"
                ));
            } else if let Some(anc) = run_map.get(adapter_ref) {
                if anc.license_tier != "commercial_clean" {
                    violations.push(format!(
                        "commercial_clean run references non-commercial {adapter_key}='{}' (license_tier='{}')",
                        anc.run_id, anc.license_tier
                    ));
                }
            }
        }
    }

    violations
}

pub fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}
