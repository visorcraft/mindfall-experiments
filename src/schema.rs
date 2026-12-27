use mongreldb_core::Database;
use mongreldb_query::MongrelSession;

use crate::error::{Result, TrialDbError};

/// Canonical SQL DDL for all 4 MongrelDB tables in the experiment registry.
pub const CREATE_RUNS_SQL: &str = r#"
CREATE TABLE runs (
    run_id TEXT PRIMARY KEY,
    created_at TEXT,
    model_family TEXT,
    git_sha TEXT,
    gpu_host TEXT,
    stage TEXT,
    parent_run_id TEXT,
    parent_ckpt_id TEXT,
    license_tier TEXT,
    config_hash TEXT,
    lora_scope TEXT,
    lora_r BIGINT,
    freeze_mlp_lora BOOLEAN,
    merge_init BOOLEAN,
    oscar BOOLEAN,
    lr DOUBLE,
    steps BIGINT,
    direct_eos DOUBLE,
    onset_ce DOUBLE,
    short_qa_eos DOUBLE,
    long_ans_anti_eos_w DOUBLE,
    long_ans_anti_eos_min_w BIGINT,
    multihop_w DOUBLE,
    gate_kl_w DOUBLE,
    gate_kl_evid_only BOOLEAN,
    brier_w DOUBLE,
    tok2m_w DOUBLE,
    priv_kl DOUBLE,
    same_rag_kl DOUBLE,
    abs_cap DOUBLE,
    dataset_mix TEXT,
    dataset_sha256 TEXT,
    cli_flags_json TEXT,
    status TEXT,
    notes TEXT
)
"#;

pub const CREATE_CHECKPOINTS_SQL: &str = r#"
CREATE TABLE checkpoints (
    ckpt_id TEXT PRIMARY KEY,
    run_id TEXT,
    step BIGINT,
    gencap_pass BIGINT,
    gencap_total BIGINT,
    s1_leaks BIGINT,
    s1_total BIGINT,
    l120_sym DOUBLE,
    l120_ans DOUBLE,
    l120_abs DOUBLE,
    hp100_f1 DOUBLE,
    hp100_em DOUBLE,
    hp100_hit DOUBLE,
    hp100_words DOUBLE,
    hp500_f1 DOUBLE,
    hp500_em DOUBLE,
    hp500_hit DOUBLE,
    hp500_words DOUBLE,
    wu25_overall DOUBLE,
    wu25_non_abs DOUBLE,
    wu25_abs DOUBLE,
    wu25_fa DOUBLE,
    wu25_multi_session DOUBLE,
    wu25_ku DOUBLE,
    wu25_pref DOUBLE,
    wu25_ss_a DOUBLE,
    wu25_ss_u DOUBLE,
    wu25_temp DOUBLE,
    multihop_applied BIGINT,
    multihop_i_ab DOUBLE,
    brier_ins BIGINT,
    brier_hp BIGINT,
    brier_pc BIGINT,
    gkl DOUBLE,
    pkl DOUBLE,
    telemetry_json TEXT
)
"#;

pub const CREATE_FAILURE_TRACES_SQL: &str = r#"
CREATE TABLE failure_traces (
    trace_id TEXT PRIMARY KEY,
    run_id TEXT,
    step BIGINT,
    suite TEXT,
    question_id TEXT,
    failure_mode TEXT,
    pred_snippet TEXT,
    gold TEXT,
    root_cause TEXT
)
"#;

pub const CREATE_RETIRED_HYPOTHESES_SQL: &str = r#"
CREATE TABLE retired_hypotheses (
    hyp_id TEXT PRIMARY KEY,
    name TEXT,
    model_family TEXT,
    evidence_run_ids TEXT,
    reason TEXT,
    do_not_repeat_rule TEXT
)
"#;

/// Secondary index definitions: Bitmap indexes for low-cardinality categorical
/// and foreign-key filters + FM-indexes for substring search over `notes`,
/// `pred_snippet`, `root_cause`, and `reason`.
pub const SECONDARY_INDEXES: &[(&str, &str, &str)] = &[
    (
        "runs",
        "idx_runs_model_family",
        "CREATE INDEX idx_runs_model_family ON runs USING bitmap (model_family)",
    ),
    (
        "runs",
        "idx_runs_license_tier",
        "CREATE INDEX idx_runs_license_tier ON runs USING bitmap (license_tier)",
    ),
    (
        "runs",
        "idx_runs_stage",
        "CREATE INDEX idx_runs_stage ON runs USING bitmap (stage)",
    ),
    (
        "runs",
        "idx_runs_parent",
        "CREATE INDEX idx_runs_parent ON runs USING bitmap (parent_run_id)",
    ),
    (
        "runs",
        "idx_runs_notes_fm",
        "CREATE INDEX idx_runs_notes_fm ON runs USING fm (notes)",
    ),
    (
        "checkpoints",
        "idx_checkpoints_run_id",
        "CREATE INDEX idx_checkpoints_run_id ON checkpoints USING bitmap (run_id)",
    ),
    (
        "failure_traces",
        "idx_failure_traces_run_id",
        "CREATE INDEX idx_failure_traces_run_id ON failure_traces USING bitmap (run_id)",
    ),
    (
        "failure_traces",
        "idx_failure_traces_mode",
        "CREATE INDEX idx_failure_traces_mode ON failure_traces USING bitmap (failure_mode)",
    ),
    (
        "failure_traces",
        "idx_failure_traces_pred_fm",
        "CREATE INDEX idx_failure_traces_pred_fm ON failure_traces USING fm (pred_snippet)",
    ),
    (
        "failure_traces",
        "idx_failure_traces_root_fm",
        "CREATE INDEX idx_failure_traces_root_fm ON failure_traces USING fm (root_cause)",
    ),
    (
        "retired_hypotheses",
        "idx_retired_hyp_family",
        "CREATE INDEX idx_retired_hyp_family ON retired_hypotheses USING bitmap (model_family)",
    ),
    (
        "retired_hypotheses",
        "idx_retired_hyp_reason_fm",
        "CREATE INDEX idx_retired_hyp_reason_fm ON retired_hypotheses USING fm (reason)",
    ),
];

pub const ALL_TABLES: &[(&str, &str)] = &[
    ("runs", CREATE_RUNS_SQL),
    ("checkpoints", CREATE_CHECKPOINTS_SQL),
    ("failure_traces", CREATE_FAILURE_TRACES_SQL),
    ("retired_hypotheses", CREATE_RETIRED_HYPOTHESES_SQL),
];

/// Ensure all 4 MongrelDB tables and all 12 secondary indexes (Bitmap + FM-index)
/// exist idempotently.
pub async fn ensure_schema(db: &Database, session: &MongrelSession) -> Result<()> {
    let existing = db.table_names();
    for (table, ddl) in ALL_TABLES {
        if !existing.iter().any(|name| name == table) {
            session.run(ddl).await?;
        }
    }
    // Verify expected schema version (v2 adds `parent_ckpt_id` to `runs`).
    {
        let runs_handle = db.table("runs")?;
        let guard = runs_handle.lock();
        if !guard
            .schema()
            .columns
            .iter()
            .any(|c| c.name == "parent_ckpt_id")
        {
            return Err(TrialDbError::Validation(
                "outdated MongrelDB schema on table 'runs' (missing 'parent_ckpt_id'); run 'trial-db rebuild' to migrate cleanly from ledger/*.jsonl".into(),
            ));
        }
    }
    for (table, index_name, ddl) in SECONDARY_INDEXES {
        let handle = db.table(table)?;
        let has_index = {
            let guard = handle.lock();
            guard
                .schema()
                .indexes
                .iter()
                .any(|idx| idx.name == *index_name)
        };
        if !has_index {
            session.run(ddl).await?;
        }
    }
    Ok(())
}
