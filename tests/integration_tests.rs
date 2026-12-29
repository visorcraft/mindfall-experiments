use std::path::PathBuf;

use tempfile::tempdir;
use trial_db::analytics::{
    build_panel_export, compute_effects, compute_pareto, export_model_leaderboard,
};
use trial_db::dedup::{check_candidate, DEFAULT_MICROSWEEP_THRESHOLD};
use trial_db::ingest::{
    ingest_eval_json, ingest_nebius_snapshot, ingest_nebius_snapshot_with_policy, ingest_runs_json,
    ingest_traces_json, ingest_train_summary, Wu25CompletenessPolicy,
};
use trial_db::models::{
    validate_public_hygiene, CheckpointRecord, FailureTraceRecord, KnobsSpec,
    RetiredHypothesisRecord, RunRecord, MAX_SNIPPET_CHARS, MODEL_PARTITIONS,
};
use trial_db::store::{
    batches_to_json_rows, read_jsonl, RegistryStore, CHECKPOINTS_LEDGER, FAILURE_TRACES_LEDGER,
    RETIRED_HYPOTHESES_LEDGER, RUNS_LEDGER,
};

fn repo_ledger_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ledger")
}

fn repo_partition_dir(slug: &str) -> PathBuf {
    repo_ledger_dir().join(slug)
}

/// Materialize a combined single-directory view of all 3 canonical per-model
/// ledgers (`ledger/{bolt,qwen4,cascade3}/`) into `base/combined_ledger` for
/// multi-family store tests that operate on a flat ledger directory.
fn combined_seed_ledger(base: &std::path::Path) -> PathBuf {
    let out = base.join("combined_ledger");
    std::fs::create_dir_all(&out).unwrap();
    let mut all_runs: Vec<RunRecord> = Vec::new();
    let mut all_ckpts: Vec<CheckpointRecord> = Vec::new();
    let mut all_traces: Vec<FailureTraceRecord> = Vec::new();
    let mut seen_hyps = std::collections::HashSet::new();
    let mut all_hyps: Vec<RetiredHypothesisRecord> = Vec::new();

    for (slug, _) in MODEL_PARTITIONS {
        let p = repo_partition_dir(slug);
        all_runs.extend(read_jsonl::<RunRecord>(&p.join(RUNS_LEDGER)).unwrap());
        all_ckpts.extend(read_jsonl::<CheckpointRecord>(&p.join(CHECKPOINTS_LEDGER)).unwrap());
        all_traces
            .extend(read_jsonl::<FailureTraceRecord>(&p.join(FAILURE_TRACES_LEDGER)).unwrap());
        for h in read_jsonl::<RetiredHypothesisRecord>(&p.join(RETIRED_HYPOTHESES_LEDGER)).unwrap()
        {
            if seen_hyps.insert(h.hyp_id.clone()) {
                all_hyps.push(h);
            }
        }
    }

    let write_lines = |fname: &str, lines: Vec<String>| {
        std::fs::write(out.join(fname), format!("{}\n", lines.join("\n"))).unwrap();
    };
    write_lines(
        RUNS_LEDGER,
        all_runs
            .iter()
            .map(|r| serde_json::to_string(r).unwrap())
            .collect(),
    );
    write_lines(
        CHECKPOINTS_LEDGER,
        all_ckpts
            .iter()
            .map(|c| serde_json::to_string(c).unwrap())
            .collect(),
    );
    write_lines(
        FAILURE_TRACES_LEDGER,
        all_traces
            .iter()
            .map(|t| serde_json::to_string(t).unwrap())
            .collect(),
    );
    write_lines(
        RETIRED_HYPOTHESES_LEDGER,
        all_hyps
            .iter()
            .map(|h| serde_json::to_string(h).unwrap())
            .collect(),
    );
    out
}

#[tokio::test]
async fn mongreldb_persistence_reopen_indexes_and_sql() {
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("db");
    let ledger_dir = combined_seed_ledger(dir.path());

    // 1. Rebuild MongrelDB from canonical seed ledger and verify .sr + indexes.
    {
        let (store, stats) = RegistryStore::rebuild(&db_dir, &ledger_dir).await.unwrap();
        assert!(stats.runs >= 35, "expected >=35 runs, got {}", stats.runs);
        assert!(
            stats.checkpoints >= 38,
            "expected >=38 checkpoints, got {}",
            stats.checkpoints
        );
        assert!(
            stats.failure_traces >= 24,
            "expected >=24 failure traces, got {}",
            stats.failure_traces
        );
        assert!(
            stats.retired_hypotheses >= 20,
            "expected >=20 retired hypotheses, got {}",
            stats.retired_hypotheses
        );
        assert!(
            stats.sorted_run_files >= 4,
            "expected flushed .sr sorted run files on disk, got {}",
            stats.sorted_run_files
        );
        assert!(
            stats.bitmap_indexes >= 8,
            "expected >=8 Bitmap indexes, got {}",
            stats.bitmap_indexes
        );
        assert!(
            stats.fm_indexes >= 4,
            "expected >=4 FM-indexes, got {}",
            stats.fm_indexes
        );

        let storage = store.storage_stats().await.unwrap();
        assert!(storage.wal_present, "WAL file must be present on disk");
        assert_eq!(storage.runs, stats.runs);
        assert_eq!(storage.checkpoints, stats.checkpoints);
        drop(store);
    }

    // 2. Reopen the SAME MongrelDB directory from disk (proving real WAL + .sr persistence).
    let reopened = RegistryStore::open_or_create(&db_dir, &ledger_dir)
        .await
        .unwrap();

    // Bitmap-indexed equality filter on model_family + license_tier.
    let comm_batches = reopened
        .query_sql(
            "SELECT run_id FROM runs \
             WHERE model_family = 'bolt_e4b' AND license_tier = 'commercial_clean'",
        )
        .await
        .unwrap();
    let comm_rows = batches_to_json_rows(&comm_batches).unwrap();
    assert!(
        comm_rows.len() >= 15,
        "expected >=15 commercial_clean Bolt runs after reopen, got {}",
        comm_rows.len()
    );

    // FM-indexed LIKE substring query over failure_traces.pred_snippet and runs.notes.
    let fm_batches = reopened
        .query_sql(
            "SELECT trace_id, failure_mode FROM failure_traces \
             WHERE pred_snippet LIKE '%25 new postcards%' OR pred_snippet LIKE '%[mem:%'",
        )
        .await
        .unwrap();
    let fm_rows = batches_to_json_rows(&fm_batches).unwrap();
    assert!(
        fm_rows.len() >= 10,
        "expected >=10 FM-index LIKE matches across reopen, got {}",
        fm_rows.len()
    );

    let notes_fm = reopened
        .query_sql("SELECT run_id FROM runs WHERE notes LIKE '%Zhouyi V3 NPU%'")
        .await
        .unwrap();
    let notes_fm_rows = batches_to_json_rows(&notes_fm).unwrap();
    assert!(
        notes_fm_rows.len() >= 2,
        "expected >=2 Zhouyi V3 NPU runs (W19F + Bolt Champion s2_v8_180_s2v6cf), got {}",
        notes_fm_rows.len()
    );

    // DataFusion SQL join across runs + checkpoints.
    let join_batches = reopened
        .query_sql(
            "SELECT r.run_id, c.l120_sym, c.wu25_overall \
             FROM runs r JOIN checkpoints c ON c.run_id = r.run_id \
             WHERE r.run_id = 'bolt_b8_gold_e_vm9'",
        )
        .await
        .unwrap();
    let join_rows = batches_to_json_rows(&join_batches).unwrap();
    assert_eq!(join_rows.len(), 1);
    assert!((join_rows[0]["l120_sym"].as_f64().unwrap() - 0.3454).abs() < 1e-6);
    assert!((join_rows[0]["wu25_overall"].as_f64().unwrap() - 0.41).abs() < 1e-6);
}

#[tokio::test]
async fn prelaunch_dedup_microsweep_and_retired_hypothesis_guards() {
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("db");
    let (store, _) = RegistryStore::rebuild(&db_dir, combined_seed_ledger(dir.path()))
        .await
        .unwrap();

    // 1. Exact duplicate of Batch 9 Axis 1 must fail closed.
    let prior_runs = store.load_runs_via_sql(Some("bolt_e4b")).await.unwrap();
    let ax1 = prior_runs
        .iter()
        .find(|r| r.run_id == "bolt_b9_ax1_vm9_fulllora_ws")
        .unwrap();
    let exact_report = check_candidate(
        &store,
        "bolt_e4b",
        &ax1.knobs(),
        DEFAULT_MICROSWEEP_THRESHOLD,
        3,
    )
    .await
    .unwrap();
    assert!(!exact_report.passed);
    assert!(exact_report.exact_duplicate);
    assert_eq!(
        exact_report.nearest_runs[0].run_id,
        "bolt_b9_ax1_vm9_fulllora_ws"
    );

    // 2. Micro-sweep (tiny tweak to onset_ce 0.35 -> 0.37 on same parent/dataset) must fail closed.
    let mut micro = ax1.knobs();
    micro.onset_ce = Some(0.37);
    let micro_report = check_candidate(&store, "bolt_e4b", &micro, DEFAULT_MICROSWEEP_THRESHOLD, 3)
        .await
        .unwrap();
    assert!(!micro_report.passed);
    assert!(!micro_report.exact_duplicate);
    assert!(micro_report.micro_sweep_blocked);
    assert!(micro_report.nearest_runs[0].normalized_distance <= DEFAULT_MICROSWEEP_THRESHOLD);
    assert!(micro_report.nearest_runs[0]
        .diffs
        .iter()
        .any(|d| d.knob == "onset_ce"));

    // Turning on an algorithmic fix flag (multihop_v2_body_only=true) is NOT a micro-sweep.
    let mut algo_change = ax1.knobs();
    algo_change
        .extra_flags
        .insert("multihop_v2_body_only".into(), serde_json::json!(true));
    let algo_report = check_candidate(
        &store,
        "bolt_e4b",
        &algo_change,
        DEFAULT_MICROSWEEP_THRESHOLD,
        3,
    )
    .await
    .unwrap();
    assert!(!algo_report.micro_sweep_blocked);
    assert!(algo_report.nearest_runs[0].normalized_distance > DEFAULT_MICROSWEEP_THRESHOLD);

    // 3. Retired hypotheses must fail closed even on a novel config!
    let mut bad_knobs = KnobsSpec {
        stage: Some("stage1".into()),
        parent_run_id: Some("bolt_w19f_pure".into()),
        parent_ckpt_id: None,
        license_tier: Some("commercial_clean".into()),
        lora_scope: Some("full_lora".into()),
        lora_r: Some(32),
        freeze_mlp_lora: Some(false),
        merge_init: Some(false),
        oscar: Some(false),
        lr: Some(2.5e-6),
        steps: Some(20),
        direct_eos: Some(0.25),
        onset_ce: Some(0.35),
        short_qa_eos: Some(0.0),
        long_ans_anti_eos_w: Some(0.20),
        long_ans_anti_eos_min_w: Some(200),
        multihop_w: Some(0.15),
        gate_kl_w: Some(2.0),
        gate_kl_evid_only: Some(false),
        brier_w: Some(0.05),
        tok2m_w: Some(0.40),
        priv_kl: Some(6.0),
        same_rag_kl: Some(0.50),
        abs_cap: Some(0.20),
        dataset_mix: Some("v4_sft+syn_tms+cc_by_sa_dataset".into()),
        dataset_sha256: Some("deadbeef".into()),
        extra_flags: serde_json::Map::new(),
    };
    bad_knobs
        .extra_flags
        .insert("quant_margin_w".into(), serde_json::json!(0.10));
    bad_knobs
        .extra_flags
        .insert("plain_anchor_teacher".into(), serde_json::json!("base"));

    let retired_report = check_candidate(
        &store,
        "bolt_e4b",
        &bad_knobs,
        DEFAULT_MICROSWEEP_THRESHOLD,
        3,
    )
    .await
    .unwrap();
    assert!(!retired_report.passed);
    let ids: Vec<&str> = retired_report
        .retired_violations
        .iter()
        .map(|v| v.hyp_id.as_str())
        .collect();
    for expected in [
        "HYP-001", "HYP-002", "HYP-003", "HYP-004", "HYP-005", "HYP-006", "HYP-007", "HYP-008",
        "HYP-009", "HYP-012", "HYP-013",
    ] {
        assert!(
            ids.contains(&expected),
            "expected {expected} to trigger, got {:?}",
            ids
        );
    }

    // 4. Qwen4 OSCAR and Cascade 3 near-miss without Brier also trigger cleanly.
    let qwen_oscar = KnobsSpec {
        stage: Some("stage1".into()),
        oscar: Some(true),
        dataset_mix: Some("b10_commercial_qwen".into()),
        ..Default::default()
    };
    let qwen_rep = check_candidate(&store, "qwen4_35b", &qwen_oscar, 0.25, 3)
        .await
        .unwrap();
    assert!(!qwen_rep.passed);
    assert!(qwen_rep
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-010"));

    let casc_no_brier = KnobsSpec {
        stage: Some("stage1".into()),
        parent_run_id: Some("cascade3_c1_clean_chsp".into()),
        brier_w: Some(0.0),
        dataset_mix: Some("b10_commercial_nearmiss".into()),
        ..Default::default()
    };
    let casc_rep = check_candidate(&store, "cascade3_30b", &casc_no_brier, 0.25, 3)
        .await
        .unwrap();
    assert!(!casc_rep.passed);
    assert!(casc_rep
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-014"));

    // 5. Genuinely novel, clean Batch-10 commercial-clean candidate PASSES!
    let mut novel = KnobsSpec {
        stage: Some("stage1".into()),
        parent_run_id: Some("bolt_b6_vm6_parent".into()),
        parent_ckpt_id: Some("bolt_b6_vm6_ckpt30".into()),
        license_tier: Some("commercial_clean".into()),
        lora_scope: Some("global_only".into()),
        lora_r: Some(64),
        freeze_mlp_lora: Some(true),
        merge_init: Some(true),
        oscar: Some(false),
        lr: Some(2.5e-5),
        steps: Some(20),
        direct_eos: Some(0.15),
        onset_ce: Some(0.35),
        short_qa_eos: Some(0.0),
        long_ans_anti_eos_w: Some(0.25),
        long_ans_anti_eos_min_w: Some(9),
        multihop_w: Some(0.25),
        gate_kl_w: Some(2.0),
        gate_kl_evid_only: Some(true),
        brier_w: Some(0.05),
        tok2m_w: Some(0.40),
        priv_kl: Some(0.50),
        same_rag_kl: Some(0.35),
        abs_cap: Some(0.04),
        dataset_mix: Some("b10_commercial_clean_dated_2session_arith+pos_mix".into()),
        dataset_sha256: Some("b10clean0001".into()),
        extra_flags: serde_json::Map::new(),
    };
    novel
        .extra_flags
        .insert("concise_losses_prose_only".into(), serde_json::json!(true));
    novel
        .extra_flags
        .insert("multihop_v2_body_only".into(), serde_json::json!(true));
    novel
        .extra_flags
        .insert("brier_ins_w".into(), serde_json::json!(8.0));

    let pass_report = check_candidate(&store, "bolt_e4b", &novel, DEFAULT_MICROSWEEP_THRESHOLD, 3)
        .await
        .unwrap();
    assert!(
        pass_report.passed,
        "clean novel Batch 10 candidate should pass: {}",
        pass_report.render_markdown()
    );
    assert!(pass_report.retired_violations.is_empty());

    // 6. HYP-021 eval-benchmark leakage guard must fail closed.
    let mut leak_cand = novel.clone();
    leak_cand.dataset_mix = Some("b10_clean+hotpotqa_dev_mix".into());
    let leak_report = check_candidate(
        &store,
        "bolt_e4b",
        &leak_cand,
        DEFAULT_MICROSWEEP_THRESHOLD,
        3,
    )
    .await
    .unwrap();
    assert!(!leak_report.passed);
    assert!(leak_report
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-021"));

    // 7. Canonical extra_flags (e.g., brier_ins_w) must alter config_hash and surface diffs.
    let mut novel_brier_alt = novel.clone();
    novel_brier_alt
        .extra_flags
        .insert("brier_ins_w".into(), serde_json::json!(16.0));
    assert_ne!(
        novel.canonical_config_hash("bolt_e4b", "stage1", novel.parent_run_id.as_deref()),
        novel_brier_alt.canonical_config_hash(
            "bolt_e4b",
            "stage1",
            novel_brier_alt.parent_run_id.as_deref()
        )
    );
    let (extra_dist, extra_diffs) = novel.normalized_distance(&novel_brier_alt);
    assert!(extra_dist > 0.0);
    assert!(extra_diffs.iter().any(|d| d.knob == "brier_ins_w"));

    // 8. Invalid model_family, stage, or negative threshold must fail closed with Validation error.
    assert!(
        check_candidate(&store, "nonexistent_model", &novel, 0.25, 3)
            .await
            .is_err()
    );
    assert!(check_candidate(&store, "bolt_e4b", &novel, -0.05, 3)
        .await
        .is_err());
    assert!(check_candidate(&store, "bolt_e4b", &novel, f64::NAN, 3)
        .await
        .is_err());
    let mut bad_stage = novel.clone();
    bad_stage.stage = Some("bogus_stage".into());
    assert!(check_candidate(&store, "bolt_e4b", &bad_stage, 0.25, 3)
        .await
        .is_err());
}

#[tokio::test]
async fn causal_effects_pareto_and_panel_export_work_on_live_backfill() {
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("db");
    let (store, _) = RegistryStore::rebuild(&db_dir, combined_seed_ledger(dir.path()))
        .await
        .unwrap();

    // 1. Causal parent -> child effects via DataFusion SQL.
    let effects = compute_effects(&store, Some("bolt_e4b"), None)
        .await
        .unwrap();
    assert!(
        effects.edges.len() >= 10,
        "expected >=10 evaluated Bolt parent->child edges, got {}",
        effects.edges.len()
    );
    let gold_e_edge = effects
        .edges
        .iter()
        .find(|e| e.parent_run_id == "bolt_b6_vm6_parent" && e.child_run_id == "bolt_b8_gold_e_vm9")
        .expect("expected #6 ckpt-30 -> #9 Gold E causal edge");
    assert!((gold_e_edge.delta_l120_sym.unwrap() - (0.3454 - 0.3293)).abs() < 1e-4);
    assert!((gold_e_edge.delta_wu25_multi_session.unwrap() - (0.203 - 0.2632)).abs() < 1e-4);
    assert!(effects.render_markdown().contains("bolt_b8_gold_e_vm9"));

    // Filtered by a single knob (`onset_ce`).
    let onset_effects = compute_effects(&store, Some("bolt_e4b"), Some("onset_ce"))
        .await
        .unwrap();
    assert!(!onset_effects.edges.is_empty());
    assert!(onset_effects
        .edges
        .iter()
        .all(|e| e.changed_knobs.iter().any(|k| k == "onset_ce")));

    // 2. Pareto frontier vs W20_CleanTextRAG_FromBase (all vs commercial-only).
    let pareto_comm = compute_pareto(&store, "bolt_e4b", true, false)
        .await
        .unwrap();
    assert_eq!(
        pareto_comm.baseline_run_id.as_deref(),
        Some("bolt_w20_clean_text_rag_from_base")
    );
    assert!(!pareto_comm.frontier.is_empty());
    assert!(pareto_comm
        .all_candidates
        .iter()
        .all(|p| p.license_tier == "commercial_clean"));
    assert!(pareto_comm
        .frontier
        .iter()
        .any(|p| p.ckpt_id == "bolt_b6_vm6_ckpt30" || p.ckpt_id == "bolt_w19f_pure_final"));

    let pareto_all = compute_pareto(&store, "bolt_e4b", false, false)
        .await
        .unwrap();
    assert!(pareto_all
        .frontier
        .iter()
        .any(|p| p.ckpt_id == "bolt_b8_gold_e_ckpt10"));

    // 3. Panel export brief is strictly scoped to the requested model_family!
    let brief = build_panel_export(&store, "bolt_e4b").await.unwrap();
    assert!(!brief.failure_clusters.is_empty());
    assert!(brief
        .failure_clusters
        .iter()
        .any(|c| c.failure_mode == "premature_eos_arith" && c.count >= 6));
    assert!(
        !brief
            .failure_clusters
            .iter()
            .any(|c| c.failure_mode == "bare_cite_eos"),
        "bolt_e4b panel-export must NOT leak cascade3_30b bare_cite_eos clusters"
    );
    assert!(brief
        .telemetry_anomalies
        .iter()
        .any(|a| a.kind == "multihop_negative_i_ab"));
    assert!(brief
        .telemetry_anomalies
        .iter()
        .any(|a| a.kind == "brier_class_imbalance"));
    let md = brief.render_markdown();
    assert!(md.contains("Top Failure Clusters"));
    assert!(md.contains("Live Training Telemetry Anomalies"));
    assert!(md.contains("Active Do-Not-Repeat Retired Hypotheses"));

    let c3_brief = build_panel_export(&store, "cascade3_30b").await.unwrap();
    assert!(c3_brief
        .failure_clusters
        .iter()
        .any(|c| c.failure_mode == "bare_cite_eos" && c.count >= 6));
    assert!(
        !c3_brief
            .failure_clusters
            .iter()
            .any(|c| c.failure_mode == "premature_eos_arith"),
        "cascade3_30b panel-export must NOT leak bolt_e4b premature_eos_arith clusters"
    );
}

#[tokio::test]
async fn ingest_roundtrip_and_public_hygiene_enforcement() {
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("db");
    let ledger_dir = dir.path().join("ledger");
    let store = RegistryStore::open_or_create(&db_dir, &ledger_dir)
        .await
        .unwrap();

    // 1. Ingest run, train_summary, eval_json, trace, and snapshot bundle.
    let run_path = dir.path().join("run.json");
    std::fs::write(
        &run_path,
        r#"{
            "run_id": "bolt_b10_test_run",
            "created_at": "2026-12-27T11:00:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "abc1234",
            "gpu_host": "blackwell-g4-1",
            "stage": "stage1",
            "parent_run_id": null,
            "license_tier": "commercial_clean",
            "lora_scope": "global_only",
            "lora_r": 64,
            "freeze_mlp_lora": true,
            "merge_init": true,
            "oscar": false,
            "lr": 2.5e-5,
            "steps": 20,
            "direct_eos": 0.15,
            "onset_ce": 0.35,
            "long_ans_anti_eos_w": 0.25,
            "long_ans_anti_eos_min_w": 9,
            "multihop_w": 0.25,
            "gate_kl_w": 2.0,
            "gate_kl_evid_only": true,
            "brier_w": 0.05,
            "tok2m_w": 0.40,
            "priv_kl": 0.50,
            "same_rag_kl": 0.35,
            "abs_cap": 0.04,
            "dataset_mix": "b10_commercial_dated_2session",
            "dataset_sha256": "face1234",
            "cli_flags_json": "{\"multihop_v2_body_only\":true}",
            "status": "completed",
            "notes": "Synthetic ingest test run"
        }"#,
    )
    .unwrap();
    assert_eq!(ingest_runs_json(&store, &run_path).unwrap(), 1);

    let ts_path = dir.path().join("train_summary.json");
    std::fs::write(
        &ts_path,
        r#"{
            "run_id": "bolt_b10_test_run",
            "step": 10,
            "multihop_applied": 40,
            "multihop_i_ab": 0.72,
            "brier_ins": 18,
            "brier_hp": 302,
            "brier_pc": 90,
            "gkl": 0.011,
            "pkl": 0.048,
            "local_dir": "/tmp/should_be_stripped"
        }"#,
    )
    .unwrap();
    let ckpt = ingest_train_summary(&store, &ts_path, None, None)
        .await
        .unwrap();
    assert_eq!(ckpt.multihop_applied, Some(40));
    assert!((ckpt.multihop_i_ab.unwrap() - 0.72).abs() < 1e-6);

    let eval_path = dir.path().join("eval.json");
    std::fs::write(
        &eval_path,
        r#"{
            "run_id": "bolt_b10_test_run",
            "step": 10,
            "gencap_pass": 36,
            "gencap_total": 40,
            "s1_leaks": 0,
            "s1_total": 50,
            "l120_sym": 0.3510,
            "l120_ans": 0.3120,
            "l120_abs": 0.9833,
            "hp100_f1": 0.4250,
            "hp100_em": 0.27,
            "hp100_hit": 0.65,
            "n": 500,
            "n_valid_judgments": 500,
            "judge_invalid_count": 0,
            "wu25_overall": 0.4380
        }"#,
    )
    .unwrap();
    let merged = ingest_eval_json(&store, &eval_path, None, None)
        .await
        .unwrap();
    // Telemetry from train_summary must be preserved after eval merge!
    assert_eq!(merged.multihop_applied, Some(40));
    assert!((merged.l120_sym.unwrap() - 0.3510).abs() < 1e-6);
    assert!((merged.wu25_overall.unwrap() - 0.4380).abs() < 1e-6);

    // Trace with >240 chars is cleanly truncated on ingest.
    let long_snippet = "x".repeat(300);
    let trace_path = dir.path().join("trace.json");
    std::fs::write(
        &trace_path,
        serde_json::json!({
            "trace_id": "tr_test_long",
            "run_id": "bolt_b10_test_run",
            "step": 10,
            "suite": "lme500",
            "question_id": "q1",
            "failure_mode": "preamble_bloat",
            "pred_snippet": long_snippet,
            "gold": "42",
            "root_cause": "verbose test"
        })
        .to_string(),
    )
    .unwrap();
    assert_eq!(ingest_traces_json(&store, &trace_path).unwrap(), 1);
    let traces: Vec<FailureTraceRecord> =
        read_jsonl(&ledger_dir.join(FAILURE_TRACES_LEDGER)).unwrap();
    assert_eq!(traces.len(), 1);
    assert!(traces[0].pred_snippet.chars().count() <= MAX_SNIPPET_CHARS);

    // Snapshot bundle ingest works cleanly too.
    let snap_path = dir.path().join("snapshot.json");
    std::fs::write(
        &snap_path,
        r#"{
            "runs": [],
            "checkpoints": [],
            "train_summaries": [],
            "evals": [{"run_id": "bolt_b10_test_run", "step": 20, "l120_sym": 0.3550}],
            "failure_traces": [],
            "retired_hypotheses": []
        }"#,
    )
    .unwrap();
    let snap_rep = ingest_nebius_snapshot(&store, &snap_path).await.unwrap();
    assert_eq!(snap_rep.checkpoints_upserted, 1);

    // Reverse order: eval_json first, then train_summary must preserve eval + existing telemetry!
    let eval2_path = dir.path().join("eval_step15.json");
    std::fs::write(
        &eval2_path,
        r#"{
            "run_id": "bolt_b10_test_run",
            "step": 15,
            "l120_sym": 0.3600,
            "telemetry_json": "{\"existing_eval_note\":\"kept\"}"
        }"#,
    )
    .unwrap();
    let _ = ingest_eval_json(&store, &eval2_path, None, None)
        .await
        .unwrap();
    let ts2_path = dir.path().join("train_summary_step15.json");
    std::fs::write(
        &ts2_path,
        r#"{
            "run_id": "bolt_b10_test_run",
            "step": 15,
            "multihop_applied": 42,
            "multihop_i_ab": 0.85,
            "gkl": 0.009
        }"#,
    )
    .unwrap();
    let merged2 = ingest_train_summary(&store, &ts2_path, None, None)
        .await
        .unwrap();
    assert!((merged2.l120_sym.unwrap() - 0.3600).abs() < 1e-6);
    assert_eq!(merged2.multihop_applied, Some(42));
    assert!(merged2.telemetry_json.contains("existing_eval_note"));

    // 2. Public-repo hygiene guard fails closed on IPv4, local paths, tokens, and SSH commands.
    assert!(validate_public_hygiene("test", "192.168.1.42").is_err());
    assert!(validate_public_hygiene("test", "/home/alice/secret").is_err());
    assert!(validate_public_hygiene("test", "/work/repos/private").is_err());
    assert!(validate_public_hygiene("test", "ghp_1234567890").is_err());
    assert!(validate_public_hygiene("test", "token=hf_AbCdEf12345").is_err());
    assert!(validate_public_hygiene("test", "ssh root@example").is_err());
    // Semver, decimal metrics, and normal words containing 'hf_'/'ssh' mid-word are cleanly allowed!
    assert!(validate_public_hygiene(
        "test",
        "mongreldb 0.70.4 L120=0.3454 chief_notes flash_attn"
    )
    .is_ok());
}

#[test]
fn canonical_seed_ledgers_pass_strict_open_repo_hygiene() {
    let mut total_runs = 0usize;
    let mut total_ckpts = 0usize;
    let mut total_traces = 0usize;
    let mut unique_hyps = std::collections::HashSet::new();

    for (slug, expected_family) in MODEL_PARTITIONS {
        let ledger_dir = repo_partition_dir(slug);
        let runs: Vec<RunRecord> = read_jsonl(&ledger_dir.join(RUNS_LEDGER)).unwrap();
        let ckpts: Vec<CheckpointRecord> =
            read_jsonl(&ledger_dir.join(CHECKPOINTS_LEDGER)).unwrap();
        let traces: Vec<FailureTraceRecord> =
            read_jsonl(&ledger_dir.join(FAILURE_TRACES_LEDGER)).unwrap();
        let hyps: Vec<RetiredHypothesisRecord> =
            read_jsonl(&ledger_dir.join(RETIRED_HYPOTHESES_LEDGER)).unwrap();

        assert!(!runs.is_empty(), "partition {slug} must have runs");
        assert!(!ckpts.is_empty(), "partition {slug} must have checkpoints");
        assert!(!hyps.is_empty(), "partition {slug} must have hypotheses");

        let by_id: std::collections::HashMap<&str, &RunRecord> =
            runs.iter().map(|r| (r.run_id.as_str(), r)).collect();

        for r in &runs {
            assert_eq!(
                r.model_family, *expected_family,
                "partition {slug} must contain only {expected_family}, found {} on {}",
                r.model_family, r.run_id
            );
            r.validate()
                .unwrap_or_else(|e| panic!("run {}: {e}", r.run_id));
            assert_eq!(
                r.config_hash.len(),
                64,
                "run {} must carry a 64-hex canonical config_hash in ledger/{slug}/runs.jsonl",
                r.run_id
            );
            assert_eq!(
                r.config_hash,
                r.compute_config_hash(),
                "run {} config_hash in ledger/{slug}/runs.jsonl drifted from canonical SHA-256",
                r.run_id
            );
            if let Some(pid) = r.parent_run_id.as_deref() {
                let parent = by_id.get(pid).unwrap_or_else(|| {
                    panic!(
                        "parent {pid} of {} must exist inside partition {slug}",
                        r.run_id
                    )
                });
                assert!(
                    parent.created_at <= r.created_at,
                    "parent {pid} ({}) must not post-date child {} ({})",
                    parent.created_at,
                    r.run_id,
                    r.created_at
                );
            }
        }
        for c in &ckpts {
            assert!(
                by_id.contains_key(c.run_id.as_str()),
                "ckpt {} references missing run {} in partition {slug}",
                c.ckpt_id,
                c.run_id
            );
            c.validate()
                .unwrap_or_else(|e| panic!("ckpt {}: {e}", c.ckpt_id));
        }
        for t in &traces {
            assert!(
                by_id.contains_key(t.run_id.as_str()),
                "trace {} references missing run {} in partition {slug}",
                t.trace_id,
                t.run_id
            );
            t.validate()
                .unwrap_or_else(|e| panic!("trace {}: {e}", t.trace_id));
        }
        for h in &hyps {
            assert!(
                h.model_family == *expected_family || h.model_family == "all",
                "partition {slug} hyp {} has unexpected model_family {}",
                h.hyp_id,
                h.model_family
            );
            h.validate()
                .unwrap_or_else(|e| panic!("hyp {}: {e}", h.hyp_id));
            unique_hyps.insert(h.hyp_id.clone());
        }

        total_runs += runs.len();
        total_ckpts += ckpts.len();
        total_traces += traces.len();
    }

    assert!(total_runs >= 120);
    assert!(total_ckpts >= 190);
    assert!(total_traces >= 37);
    assert!(unique_hyps.len() >= 31);
}

#[tokio::test]
async fn ingest_host_keyed_nebius_snapshot_separates_partial_and_scrubs_logs() {
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("db");
    let ledger_dir = dir.path().join("ledger");
    let store = RegistryStore::open_or_create(&db_dir, &ledger_dir)
        .await
        .unwrap();

    let snap_path = dir.path().join("nebius_host_snap.json");
    std::fs::write(
        &snap_path,
        r#"{
            "generated_at_utc": "2026-12-27T04:05:00Z",
            "git_sha": "07d582e",
            "dataset_sha256": "ec9c0c5ed262",
            "license_tier": "commercial_clean",
            "hosts": {
                "blackwell-g4-7": {
                    "run_dir": "b9_ax4_g4_7_bridge2hop_only_freezemlp_ckpt30_20step",
                    "wrap_tail": ["[START] hp100_ckpt10"],
                    "train_summary": {
                        "steps": 20,
                        "max_steps": 20,
                        "lr": 2.5e-6,
                        "lora_r": 16,
                        "freeze_mlp_lora": true,
                        "w20_multihop_interaction_weight": 0.1,
                        "w20_multihop_interaction_applied": 55,
                        "mean_w20_multihop_interaction_i_ab": -2.125,
                        "w20_abstention_brier_insufficient_applied": 19,
                        "w20_abstention_brier_hard_pos_applied": 301,
                        "w20_abstention_brier_post_cite_applied": 110,
                        "mean_w20_attn_gate_kl": 0.0104,
                        "mean_privileged_clean_support_kl": 0.0313
                    },
                    "evals": {
                        "gencap_ckpt10": {"passed": 36, "total": 40},
                        "suite1_ckpt10": {"status": "ok", "any_pass": true},
                        "locked120_ckpt10": {
                            "n_traces": 120,
                            "arms": {
                                "locked_arm5_mongrel_kv_fa_5_11_17_23_l23q8_restq4": {
                                    "sym_f1": 0.3175,
                                    "ans_f1": 0.2772,
                                    "abs": 0.9833
                                }
                            }
                        },
                        "hp100_ckpt10": {
                            "arms": {
                                "prompt_text_rag": {
                                    "n": 100,
                                    "non_abs_ans_f1": 0.4829,
                                    "non_abs_em": 0.30,
                                    "non_abs_contains_gold": 0.65
                                },
                                "mongrel_kv_l23q8_restq4": {
                                    "n": 100,
                                    "non_abs_ans_f1": 0.3135,
                                    "non_abs_em": 0.13,
                                    "non_abs_contains_gold": 0.59,
                                    "avg_answer_words": 16.77
                                }
                            }
                        }
                    },
                    "live_logs": {
                        "locked120.log": "/home/user/private/should_be_ignored"
                    }
                },
                "blackwell-g4-8": {
                    "run_dir": "b9_ax6_g4_8_oscar_rv_freezemlp_5e5_30step",
                    "wrap_tail": [],
                    "train_summary": {
                        "steps": 30,
                        "max_steps": 30,
                        "lr": 5e-6,
                        "lora_r": 16,
                        "freeze_mlp_lora": true,
                        "pre_qat_oscar_rv": true
                    },
                    "evals": {
                        "gencap_ckpt30": {"passed": 36, "total": 40},
                        "locked120_ckpt30": {
                            "n_traces": 60,
                            "arms": {
                                "locked_arm5_mongrel_kv_fa_5_11_17_23_l23q8_restq4": {
                                    "sym_f1": 0.4156,
                                    "ans_f1": 0.2927,
                                    "abs": 0.9667
                                }
                            }
                        },
                        "hp100_ckpt30": {
                            "arms": {
                                "mongrel_kv_l23q8_restq4": {
                                    "n": 50,
                                    "non_abs_ans_f1": 0.3182,
                                    "non_abs_contains_gold": 0.54
                                }
                            }
                        }
                    }
                }
            }
        }"#,
    )
    .unwrap();

    let rep = ingest_nebius_snapshot(&store, &snap_path).await.unwrap();
    assert_eq!(rep.runs_upserted, 2);
    let ckpts = store.load_checkpoints_via_sql().await.unwrap();

    // Complete 120/120 & 100/100 metrics populate typed columns cleanly at step 10,
    // while boolean suite1 any_pass stays honest in telemetry_json (never synthesizing s1_leaks=0/50).
    let ax4_10 = ckpts
        .iter()
        .find(|c| c.ckpt_id == "bolt_b9_ax4_vm7_ckpt10")
        .unwrap();
    assert!((ax4_10.l120_sym.unwrap() - 0.3175).abs() < 1e-6);
    assert!((ax4_10.hp100_f1.unwrap() - 0.3135).abs() < 1e-6);
    assert!((ax4_10.hp100_hit.unwrap() - 0.59).abs() < 1e-6);
    assert!((ax4_10.hp100_words.unwrap() - 16.77).abs() < 1e-6);
    assert!(ax4_10.s1_leaks.is_none());
    assert!(ax4_10.telemetry_json.contains("\"suite1_any_pass\":true"));
    assert!(!ax4_10.telemetry_json.contains("/home/"));

    // 20-step train_summary lands honestly on step 20 (NOT mislabeled onto ckpt10!).
    let ax4_20 = ckpts
        .iter()
        .find(|c| c.run_id == "bolt_b9_ax4_vm7_bridge2hop_only" && c.step == 20)
        .unwrap();
    assert_eq!(ax4_20.multihop_applied, Some(55));
    assert!(!ax4_20.telemetry_json.contains("/home/"));

    // Partial @60/120 and @50/100 MUST stay out of headline l120_sym/hp100_f1 columns!
    let ax6 = ckpts
        .iter()
        .find(|c| c.ckpt_id == "bolt_b9_ax6_vm8_ckpt30")
        .unwrap();
    assert!(ax6.l120_sym.is_none());
    assert!(ax6.hp100_f1.is_none());
    assert!(ax6.telemetry_json.contains("l120_partial_sym"));
    assert!(ax6.telemetry_json.contains("hp100_partial_f1"));
}

#[test]
fn cli_binary_enforces_fail_closed_exit_codes_and_runs_sql() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_trial-db");
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("db");
    let ledger_dir = repo_ledger_dir();

    // 1. Rebuild MongrelDB via CLI binary.
    let rebuild = Command::new(bin)
        .args([
            "--db-dir",
            db_dir.to_str().unwrap(),
            "--ledger-dir",
            ledger_dir.to_str().unwrap(),
            "rebuild",
        ])
        .output()
        .unwrap();
    assert!(
        rebuild.status.success(),
        "rebuild failed: {}",
        String::from_utf8_lossy(&rebuild.stderr)
    );

    // 2. Retired hypothesis candidate MUST exit with code 2 (fail-closed).
    let blocked = Command::new(bin)
        .args([
            "--db-dir",
            db_dir.to_str().unwrap(),
            "--ledger-dir",
            ledger_dir.to_str().unwrap(),
            "check",
            "--model",
            "bolt_e4b",
            "--knobs-json",
            r#"{"stage":"stage1","license_tier":"commercial_clean","dataset_mix":"v4_sft+cc_by_sa_dataset","lr":2.5e-5,"steps":20}"#,
        ])
        .output()
        .unwrap();
    assert_eq!(
        blocked.status.code(),
        Some(2),
        "expected exit code 2 for blocked check, got {:?}\nstdout={}\nstderr={}",
        blocked.status.code(),
        String::from_utf8_lossy(&blocked.stdout),
        String::from_utf8_lossy(&blocked.stderr)
    );
    assert!(String::from_utf8_lossy(&blocked.stdout).contains("HYP-001"));

    // 3. Clean novel candidate exits 0.
    let passed = Command::new(bin)
        .args([
            "--db-dir",
            db_dir.to_str().unwrap(),
            "--ledger-dir",
            ledger_dir.to_str().unwrap(),
            "check",
            "--model",
            "bolt_e4b",
            "--knobs-json",
            r#"{"stage":"stage1","parent_run_id":"bolt_b6_vm6_parent","license_tier":"commercial_clean","lora_scope":"global_only","lora_r":64,"freeze_mlp_lora":true,"merge_init":true,"oscar":false,"lr":2.5e-5,"steps":20,"direct_eos":0.15,"onset_ce":0.35,"short_qa_eos":0.0,"long_ans_anti_eos_w":0.25,"long_ans_anti_eos_min_w":9,"multihop_w":0.25,"gate_kl_w":2.0,"gate_kl_evid_only":true,"brier_w":0.05,"tok2m_w":0.40,"priv_kl":0.50,"same_rag_kl":0.35,"abs_cap":0.04,"dataset_mix":"b10_commercial_dated_2session_arith","dataset_sha256":"b10clean9999","concise_losses_prose_only":true,"multihop_v2_body_only":true,"brier_ins_w":8.0}"#,
        ])
        .output()
        .unwrap();
    assert!(
        passed.status.success(),
        "expected exit 0 for clean novel candidate, got {:?}\nstdout={}\nstderr={}",
        passed.status.code(),
        String::from_utf8_lossy(&passed.stdout),
        String::from_utf8_lossy(&passed.stderr)
    );

    // 4. Direct DataFusion SQL subcommand exits 0 and returns JSON rows (targeting bolt partition).
    let sql = Command::new(bin)
        .args([
            "--db-dir",
            db_dir.to_str().unwrap(),
            "--ledger-dir",
            ledger_dir.to_str().unwrap(),
            "--model",
            "bolt",
            "sql",
            "SELECT COUNT(*) AS n FROM runs",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(sql.status.success());
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&sql.stdout).unwrap();
    assert!(rows[0]["n"].as_i64().unwrap() >= 50);

    // 5. Invalid --model on pareto/effects/panel-export MUST fail closed (non-zero exit).
    for sub in ["pareto", "effects", "panel-export"] {
        let bad = Command::new(bin)
            .args([
                "--db-dir",
                db_dir.to_str().unwrap(),
                "--ledger-dir",
                ledger_dir.to_str().unwrap(),
                sub,
                "--model",
                "bogus_typo",
            ])
            .output()
            .unwrap();
        assert!(
            !bad.status.success(),
            "expected non-zero exit for '{sub} --model bogus_typo'"
        );
    }
}

#[tokio::test]
async fn verifier_round1_regressions_p0_and_p1() {
    let dir = tempdir().unwrap();

    // [P0-1] rebuild MUST refuse non-empty non-MongrelDB directories and overlapping ledger_dir.
    let innocent = dir.path().join("innocent_dir");
    std::fs::create_dir_all(&innocent).unwrap();
    let important = innocent.join("important.txt");
    std::fs::write(&important, "do not delete me").unwrap();
    let empty_ledger = dir.path().join("ledger");
    std::fs::create_dir_all(&empty_ledger).unwrap();

    assert!(RegistryStore::rebuild(&innocent, &empty_ledger)
        .await
        .is_err());
    assert!(
        important.exists(),
        "rebuild must never wipe an innocent non-MongrelDB directory"
    );
    assert!(RegistryStore::rebuild(&empty_ledger, &empty_ledger)
        .await
        .is_err());
    assert!(
        RegistryStore::rebuild(std::path::Path::new("."), &empty_ledger)
            .await
            .is_err()
    );

    // [P1-1] Suite 1 bare passed/total must NOT corrupt gencap_pass/gencap_total,
    // and newer gencap eval MUST update both gencap_pass and gencap_total.
    let db_dir = dir.path().join("db");
    let store = RegistryStore::open_or_create(&db_dir, &empty_ledger)
        .await
        .unwrap();
    let run_path = dir.path().join("r1.json");
    std::fs::write(
        &run_path,
        r#"{
            "run_id": "bolt_b10_eval_iso",
            "created_at": "2026-12-27T11:30:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "aaeeadb",
            "gpu_host": "blackwell-g4-1",
            "stage": "stage1",
            "parent_run_id": null,
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_clean_mix",
            "cli_flags_json": "{}",
            "status": "completed",
            "notes": "Eval isolation test"
        }"#,
    )
    .unwrap();
    ingest_runs_json(&store, &run_path).unwrap();

    // [P2-1] Orphan checkpoint referencing unknown run_id must fail closed.
    let orphan_ckpt = CheckpointRecord {
        ckpt_id: "orphan_ckpt10".into(),
        run_id: "does_not_exist".into(),
        step: 10,
        gencap_pass: None,
        gencap_total: None,
        s1_leaks: None,
        s1_total: None,
        l120_sym: Some(0.30),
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
        telemetry_json: "{}".into(),
    };
    assert!(store.upsert_checkpoint(orphan_ckpt).is_err());

    let gc_path = dir.path().join("gencap.json");
    std::fs::write(
        &gc_path,
        r#"{"run_id": "bolt_b10_eval_iso", "step": 20, "passed": 35, "total": 40}"#,
    )
    .unwrap();
    let ck = ingest_eval_json(&store, &gc_path, None, None)
        .await
        .unwrap();
    assert_eq!(ck.gencap_pass, Some(35));
    assert_eq!(ck.gencap_total, Some(40));

    let s1_path = dir.path().join("suite1.json");
    std::fs::write(
        &s1_path,
        r#"{"run_id": "bolt_b10_eval_iso", "step": 20, "passed": 50, "total": 50, "unauthorized_leaks": 0}"#,
    )
    .unwrap();
    let ck = ingest_eval_json(&store, &s1_path, None, None)
        .await
        .unwrap();
    assert_eq!(ck.gencap_pass, Some(35));
    assert_eq!(ck.gencap_total, Some(40));
    assert_eq!(ck.s1_leaks, Some(0));
    assert_eq!(ck.s1_total, Some(50));

    let gc2_path = dir.path().join("gencap2.json");
    std::fs::write(
        &gc2_path,
        r#"{"run_id": "bolt_b10_eval_iso", "step": 20, "gencap_pass": 38, "gencap_total": 42}"#,
    )
    .unwrap();
    let ck = ingest_eval_json(&store, &gc2_path, None, None)
        .await
        .unwrap();
    assert_eq!(ck.gencap_pass, Some(38));
    assert_eq!(ck.gencap_total, Some(42));

    // [P1-2] Hardened open-repo hygiene + sanitize_telemetry_json scrubbing.
    for bad in [
        "/content/drive/MyDrive/secret",
        "/HOME/alice/key",
        "C:/Users/bob/file",
        "ubuntu@my-gpu",
        "ssh://gpu-box/repo",
        "gho_secret123456",
        "xai-secret123456",
        "sk-live-secret123",
        "AKIA1234567890ABCDEF",
        "scp file.bin remote:/tmp",
    ] {
        assert!(
            validate_public_hygiene("p1_2", bad).is_err(),
            "expected hygiene violation for '{bad}'"
        );
    }
    assert!(validate_public_hygiene("p1_2", "lme500@50 hit@47.2w semver 0.70.4").is_ok());

    let dirty_ts = dir.path().join("dirty_ts.json");
    std::fs::write(
        &dirty_ts,
        r#"{
            "run_id": "bolt_b10_eval_iso",
            "step": 20,
            "gkl": 0.012,
            "server_note": "192.168.1.42",
            "auth_hdr": "Bearer secret123456",
            "ssh_target": "ubuntu@my-gpu",
            "colab_file": "/content/drive/MyDrive/out"
        }"#,
    )
    .unwrap();
    let clean_ck = ingest_train_summary(&store, &dirty_ts, None, None)
        .await
        .unwrap();
    assert!(!clean_ck.telemetry_json.contains("192.168.1.42"));
    assert!(!clean_ck.telemetry_json.contains("Bearer"));
    assert!(!clean_ck.telemetry_json.contains("ubuntu@my-gpu"));
    assert!(!clean_ck.telemetry_json.contains("/content/"));

    // [P1-3] Pareto prefers hp500 over hp100, never evicts hp500 via hp100-only,
    // and excludes collapsed cascade3_c1b_clean_final60 from Cascade 3 frontier.
    let run_hp500 = dir.path().join("r_hp500.json");
    std::fs::write(
        &run_hp500,
        r#"[
            {
                "run_id": "bolt_hp500_cert",
                "created_at": "2026-12-27T11:31:00Z",
                "model_family": "bolt_e4b",
                "git_sha": "aaeeadb",
                "gpu_host": "blackwell-g4-2",
                "stage": "stage1",
                "parent_run_id": null,
                "license_tier": "commercial_clean",
                "dataset_mix": "b10_mix_a",
                "cli_flags_json": "{}",
                "status": "completed",
                "notes": "Both hp100 and hp500"
            },
            {
                "run_id": "bolt_hp100_only",
                "created_at": "2026-12-27T11:32:00Z",
                "model_family": "bolt_e4b",
                "git_sha": "aaeeadb",
                "gpu_host": "blackwell-g4-3",
                "stage": "stage1",
                "parent_run_id": null,
                "license_tier": "commercial_clean",
                "dataset_mix": "b10_mix_b",
                "cli_flags_json": "{}",
                "status": "completed",
                "notes": "Only hp100"
            }
        ]"#,
    )
    .unwrap();
    ingest_runs_json(&store, &run_hp500).unwrap();
    let e_hp500 = dir.path().join("e_hp500.json");
    std::fs::write(
        &e_hp500,
        r#"{"run_id":"bolt_hp500_cert","step":10,"l120_sym":0.30,"hp100_f1":0.3135,"hp100_hit":0.59,"hp500_f1":0.4200,"hp500_hit":0.70}"#,
    )
    .unwrap();
    ingest_eval_json(&store, &e_hp500, None, None)
        .await
        .unwrap();
    let e_hp100 = dir.path().join("e_hp100.json");
    std::fs::write(
        &e_hp100,
        r#"{"run_id":"bolt_hp100_only","step":10,"l120_sym":0.35,"hp100_f1":0.50,"hp100_hit":0.80}"#,
    )
    .unwrap();
    ingest_eval_json(&store, &e_hp100, None, None)
        .await
        .unwrap();

    // Strict gate_pass excludes incomplete-gate checkpoints by default (`include_ungated=false`)
    // and marks them `incomplete_gate` when `include_ungated=true`!
    let p_iso_strict = compute_pareto(&store, "bolt_e4b", true, false)
        .await
        .unwrap();
    assert!(
        !p_iso_strict
            .frontier
            .iter()
            .any(|p| p.run_id == "bolt_hp500_cert"),
        "ungated checkpoint (missing gencap & Suite 1) must NOT pass strict gate_pass"
    );

    let p_iso = compute_pareto(&store, "bolt_e4b", true, true)
        .await
        .unwrap();
    let cert_pt = p_iso
        .frontier
        .iter()
        .find(|p| p.run_id == "bolt_hp500_cert")
        .expect("certified hp500 checkpoint must NOT be evicted by an hp100-only checkpoint");
    assert_eq!(cert_pt.hp_suite, "hp500");
    assert!((cert_pt.hp_f1.unwrap() - 0.42).abs() < 1e-6);
    assert_eq!(cert_pt.gate_status, "incomplete_gate");

    // Live seed backfill checks for [P1-3] + [P1-4] + [P1-5].
    let seed_db = dir.path().join("seed_db");
    let (seed_store, _) = RegistryStore::rebuild(&seed_db, combined_seed_ledger(dir.path()))
        .await
        .unwrap();

    let bolt_pareto = compute_pareto(&seed_store, "bolt_e4b", true, false)
        .await
        .unwrap();
    assert_eq!(bolt_pareto.baseline.as_ref().unwrap().hp_suite, "hp500");

    let casc_pareto = compute_pareto(&seed_store, "cascade3_30b", false, true)
        .await
        .unwrap();
    assert!(casc_pareto
        .frontier
        .iter()
        .any(|p| p.ckpt_id == "cascade3_c1_clean_chsp_final60"));
    assert!(
        !casc_pareto
            .frontier
            .iter()
            .any(|p| p.ckpt_id == "cascade3_c1b_clean_final60"),
        "collapsed C1B_clean must NOT appear on Cascade 3 Pareto frontier"
    );

    // [P1-4] Non-hardcoded & Batch-10 extra_flags MUST alter config_hash and distance.
    let c3_a = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "cascade3_c1_clean_chsp",
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_c3_clean",
            "anti_refusal_ul_w": 0.15,
            "base_kl_anchor_w": 0.20,
            "empty_anchor_base_teacher": true,
            "custom_b11_gate_tau": 0.4
        }"#,
    )
    .unwrap();
    let c3_b = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "cascade3_c1_clean_chsp",
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_c3_clean",
            "anti_refusal_ul_w": 0.0,
            "base_kl_anchor_w": 0.0,
            "empty_anchor_base_teacher": false,
            "teacher_adapter": "custom_teacher_v2",
            "custom_b11_gate_tau": 0.9
        }"#,
    )
    .unwrap();
    assert_ne!(
        c3_a.canonical_config_hash("cascade3_30b", "stage1", c3_a.parent_run_id.as_deref()),
        c3_b.canonical_config_hash("cascade3_30b", "stage1", c3_b.parent_run_id.as_deref())
    );
    let (c3_dist, c3_diffs) = c3_a.normalized_distance(&c3_b);
    assert!(c3_dist > 0.5, "expected distinct distance, got {c3_dist}");
    for k in [
        "anti_refusal_ul_w",
        "base_kl_anchor_w",
        "empty_anchor_base_teacher",
        "teacher_adapter",
        "custom_b11_gate_tau",
    ] {
        assert!(
            c3_diffs.iter().any(|d| d.knob == k),
            "expected diff on extra_flag '{k}', got {:?}",
            c3_diffs
        );
    }

    // [P1-5] Enforce HYP-014 (anti_bare_cite_eos_w), HYP-019 (brier_ins_w <= 1), HYP-020 (scale_mode=proj),
    // and fail-closed invalid model_family in effects/pareto/panel-export.
    let c3_missing_abc = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "cascade3_c1_clean_chsp",
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_commercial_nearmiss",
            "hard_pos_brier_w": 0.15,
            "anti_bare_cite_eos_w": 0.0
        }"#,
    )
    .unwrap();
    let r_h14 = check_candidate(&seed_store, "cascade3_30b", &c3_missing_abc, 0.25, 3)
        .await
        .unwrap();
    assert!(!r_h14.passed);
    assert!(r_h14
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-014"));

    let bolt_unweighted_brier = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "bolt_b6_vm6_parent",
            "license_tier": "commercial_clean",
            "brier_w": 0.05,
            "abs_cap": 0.04,
            "dataset_mix": "b10_commercial_clean_mix_new",
            "scale_mode": "proj"
        }"#,
    )
    .unwrap();
    let r_h19_20 = check_candidate(&seed_store, "bolt_e4b", &bolt_unweighted_brier, 0.25, 3)
        .await
        .unwrap();
    assert!(!r_h19_20.passed);
    assert!(r_h19_20
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-019"));
    assert!(r_h19_20
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-020"));

    assert!(compute_effects(&seed_store, Some("bogus_typo"), None)
        .await
        .is_err());
    assert!(compute_pareto(&seed_store, "bogus_typo", false, false)
        .await
        .is_err());
    assert!(build_panel_export(&seed_store, "bogus_typo").await.is_err());
}

#[tokio::test]
async fn audit_r2_p0_and_p1_regressions() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_trial-db");
    let dir = tempdir().unwrap();

    // [P0-2] Fresh clone (no db/ yet): `trial-db check` MUST auto-sync ledger/bolt/ and block duplicates!
    let fresh_db = dir.path().join("fresh_clone_db");
    assert!(!fresh_db.exists());
    let runs_seed: Vec<RunRecord> =
        read_jsonl(&repo_partition_dir("bolt").join(RUNS_LEDGER)).unwrap();
    let ax1_seed = runs_seed
        .iter()
        .find(|r| r.run_id == "bolt_b9_ax1_vm9_fulllora_ws")
        .unwrap();
    let ax1_json = serde_json::to_string(ax1_seed).unwrap();

    // [P0-3] Passing a full ledger-shaped run JSON (with embedded `cli_flags_json` string)
    // directly into `trial-db check` on a FRESH db/ MUST unpack cli_flags_json identically,
    // auto-sync db/, match exact config_hash, and exit 2!
    let fresh_check = Command::new(bin)
        .args([
            "--db-dir",
            fresh_db.to_str().unwrap(),
            "--ledger-dir",
            repo_ledger_dir().to_str().unwrap(),
            "check",
            "--model",
            "bolt_e4b",
            "--knobs-json",
            &ax1_json,
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert_eq!(
        fresh_check.status.code(),
        Some(2),
        "fresh clone check must auto-sync and block exact duplicate!\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&fresh_check.stdout),
        String::from_utf8_lossy(&fresh_check.stderr)
    );
    let fresh_rep: serde_json::Value = serde_json::from_slice(&fresh_check.stdout).unwrap();
    assert_eq!(fresh_rep["exact_duplicate"], serde_json::json!(true));
    assert_eq!(
        fresh_rep["candidate_config_hash"].as_str(),
        Some(ax1_seed.config_hash.as_str())
    );

    // [P0-2] Missing required ledger files MUST fail closed on `sync` and `rebuild`
    // WITHOUT wiping an existing valid MongrelDB!
    let bolt_fresh_db = fresh_db.join("bolt");
    let partial_ledger = dir.path().join("partial_ledger");
    std::fs::create_dir_all(&partial_ledger).unwrap();
    std::fs::write(partial_ledger.join(RUNS_LEDGER), "{invalid json\n").unwrap();
    assert!(RegistryStore::rebuild(&bolt_fresh_db, &partial_ledger)
        .await
        .is_err());
    // Original valid db/bolt MUST remain intact after failed rebuild!
    let intact = RegistryStore::open_or_create(&bolt_fresh_db, repo_partition_dir("bolt"))
        .await
        .unwrap();
    assert!(intact.load_runs_via_sql(None).await.unwrap().len() >= 60);

    // [P0-3] None vs Some(0.0) with distinct canonical hashes MUST NOT set exact_hash_match=true!
    let mut zero_vs_none = ax1_seed.knobs();
    zero_vs_none.short_qa_eos = None; // stored ax1 has Some(0.0)
    assert_ne!(
        zero_vs_none.canonical_config_hash(
            "bolt_e4b",
            "stage1",
            zero_vs_none.parent_run_id.as_deref()
        ),
        ax1_seed.config_hash
    );
    let zvn_rep = check_candidate(&intact, "bolt_e4b", &zero_vs_none, 0.25, 3)
        .await
        .unwrap();
    assert!(!zvn_rep.exact_duplicate);
    assert!(zvn_rep.micro_sweep_blocked);

    // [P0-4] Transitive commercial_clean lineage guard (parent + teacher_adapter) + missing license_tier!
    let sq2_child = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "bolt_b8_gold_e_vm9",
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_pure_clean_no_noncomm_text",
            "lr": 2.5e-5,
            "steps": 20
        }"#,
    )
    .unwrap();
    let sq2_rep = check_candidate(&intact, "bolt_e4b", &sq2_child, 0.25, 3)
        .await
        .unwrap();
    assert!(!sq2_rep.passed);
    assert!(sq2_rep
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-001" && v.detail.contains("bolt_b8_gold_e_vm9")));

    let sq2_teacher = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "bolt_b6_vm6_parent",
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_pure_clean_teacher_test",
            "teacher_adapter": "bolt_b8_gold_e_vm9"
        }"#,
    )
    .unwrap();
    let sq2_t_rep = check_candidate(&intact, "bolt_e4b", &sq2_teacher, 0.25, 3)
        .await
        .unwrap();
    assert!(sq2_t_rep
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-001" && v.detail.contains("teacher_adapter")));

    let no_tier_snap = dir.path().join("no_tier_snap.json");
    std::fs::write(
        &no_tier_snap,
        r#"{
            "generated_at_utc": "2026-12-27T04:40:00Z",
            "git_sha": "aaeeadb",
            "hosts": {
                "blackwell-g4-7": {
                    "run_dir": "brand_new_unlabeled_run",
                    "train_summary": {"steps": 10, "lr": 1e-5}
                }
            }
        }"#,
    )
    .unwrap();
    let tmp_db = dir.path().join("no_tier_db");
    let tmp_led = dir.path().join("no_tier_led");
    let tmp_store = RegistryStore::open_or_create(&tmp_db, &tmp_led)
        .await
        .unwrap();
    assert!(ingest_nebius_snapshot(&tmp_store, &no_tier_snap)
        .await
        .is_err());

    // [P0-5] sanitize_telemetry_json preserves real training knobs (direct_eos, same_path, token2, skipped)
    // AND load_or_new_checkpoint fails closed on ckpt_id ownership collision + numeric bounds!
    let r_a = dir.path().join("ra.json");
    std::fs::write(
        &r_a,
        r#"[
            {"run_id":"run_owner_a","created_at":"2026-12-27T04:40:00Z","model_family":"bolt_e4b","git_sha":"aaeeadb","gpu_host":"blackwell-g4-1","stage":"stage1","license_tier":"commercial_clean","cli_flags_json":"{}","status":"completed","notes":"A"},
            {"run_id":"run_owner_b","created_at":"2026-12-27T04:40:01Z","model_family":"bolt_e4b","git_sha":"aaeeadb","gpu_host":"blackwell-g4-2","stage":"stage1","license_tier":"commercial_clean","cli_flags_json":"{}","status":"completed","notes":"B"}
        ]"#,
    )
    .unwrap();
    ingest_runs_json(&tmp_store, &r_a).unwrap();

    let ts_keep = dir.path().join("ts_keep.json");
    std::fs::write(
        &ts_keep,
        r#"{
            "run_id": "run_owner_a",
            "ckpt_id": "shared_ckpt_collision",
            "step": 20,
            "w20_direct_eos_margin_weight": 0.15,
            "w20_direct_eos_skip_compound": true,
            "same_path_rag_kl_weight": 0.50,
            "w20_abstain_token2_margin_weight": 0.40,
            "w20_abstention_brier_skipped_collision": 0,
            "local_dir": "/home/alice/secret",
            "auth_token": "ghp_123456"
        }"#,
    )
    .unwrap();
    let ck_a = ingest_train_summary(&tmp_store, &ts_keep, None, None)
        .await
        .unwrap();
    for expected_key in [
        "w20_direct_eos_margin_weight",
        "w20_direct_eos_skip_compound",
        "same_path_rag_kl_weight",
        "w20_abstain_token2_margin_weight",
        "w20_abstention_brier_skipped_collision",
    ] {
        assert!(
            ck_a.telemetry_json.contains(expected_key),
            "sanitize_telemetry_json must NOT strip real training knob '{expected_key}'"
        );
    }
    assert!(!ck_a.telemetry_json.contains("local_dir"));
    assert!(!ck_a.telemetry_json.contains("auth_token"));

    // Ownership collision: run_owner_b attempting to write into run_owner_a's ckpt_id MUST fail closed!
    let ev_collide = dir.path().join("ev_collide.json");
    std::fs::write(
        &ev_collide,
        r#"{"run_id":"run_owner_b","ckpt_id":"shared_ckpt_collision","step":20,"l120_sym":0.30}"#,
    )
    .unwrap();
    assert!(ingest_eval_json(&tmp_store, &ev_collide, None, None)
        .await
        .is_err());

    // Numeric domain bounds & lora_scope hygiene fail closed!
    let mut bad_ck = ck_a.clone();
    bad_ck.l120_sym = Some(1.5);
    assert!(bad_ck.validate().is_err());
    let mut bad_ck2 = ck_a.clone();
    bad_ck2.step = -5;
    assert!(bad_ck2.validate().is_err());
    let mut bad_ck3 = ck_a.clone();
    bad_ck3.gencap_pass = Some(41);
    bad_ck3.gencap_total = Some(40);
    assert!(bad_ck3.validate().is_err());
    let mut bad_run = ax1_seed.clone();
    bad_run.lora_scope = Some("/home/leak".into());
    assert!(bad_run.validate().is_err());

    // [P1-1] Explicit parent_ckpt_id causal delta on bolt_b8_gold_f_vm3 -> bolt_b6_vm6_ckpt20!
    let eff = compute_effects(&intact, Some("bolt_e4b"), None)
        .await
        .unwrap();
    let gold_f = eff
        .edges
        .iter()
        .find(|e| e.child_run_id == "bolt_b8_gold_f_vm3")
        .expect("expected bolt_b8_gold_f_vm3 edge");
    assert_eq!(gold_f.parent_ckpt_id, "bolt_b6_vm6_ckpt20");
    assert!(
        (gold_f.delta_l120_sym.unwrap() - (0.3035 - 0.3417)).abs() < 1e-5,
        "expected -3.82pp L120 vs vm6_ckpt20, got {:?}",
        gold_f.delta_l120_sym
    );
    assert!(
        (gold_f.delta_wu25_overall.unwrap() - (0.3820 - 0.4180)).abs() < 1e-5,
        "expected -3.60pp Wu25 vs vm6_ckpt20, got {:?}",
        gold_f.delta_wu25_overall
    );

    // [P1-2] Historical s62 separation + HP500 non-duplication + final Batch 9 Wu25 Judges!
    let seed_ckpts = intact.load_checkpoints_via_sql().await.unwrap();
    for s62_id in ["bolt_w20b_ckpt90", "bolt_w20c_clean_self_distill_final"] {
        let c = seed_ckpts.iter().find(|x| x.ckpt_id == s62_id).unwrap();
        assert!(
            c.l120_sym.is_none(),
            "{s62_id} s62 metric must NOT pollute l120_sym"
        );
        assert!(c.telemetry_json.contains("s62_sym"));
    }
    for (slug, s62_id) in [
        ("qwen4", "qwen4_q1a_final80"),
        ("cascade3", "cascade3_c1a_final80"),
    ] {
        let p_ckpts: Vec<CheckpointRecord> =
            read_jsonl(&repo_partition_dir(slug).join(CHECKPOINTS_LEDGER)).unwrap();
        let c = p_ckpts.iter().find(|x| x.ckpt_id == s62_id).unwrap();
        assert!(
            c.l120_sym.is_none(),
            "{s62_id} s62 metric must NOT pollute l120_sym"
        );
        assert!(c.telemetry_json.contains("s62_sym"));
    }
    let w20_base = seed_ckpts
        .iter()
        .find(|x| x.ckpt_id == "bolt_w20_clean_text_rag_from_base_final")
        .unwrap();
    assert!(w20_base.hp100_f1.is_none());
    assert!((w20_base.hp500_f1.unwrap() - 0.3551).abs() < 1e-6);

    // [P1-4] Raw nested Mindfall eval JSON (`summary.arms`) + Wu25 Judge JSON ingest cleanly,
    // AND `trial-db sql` blocks mutating DML/DDL by default unless `--allow-write` is set!
    let raw_eval = dir.path().join("raw_nested_eval.json");
    std::fs::write(
        &raw_eval,
        r#"{
            "summary": {
                "n_traces": 120,
                "arms": {
                    "locked_arm5_mongrel_kv_l23q8_restq4": {
                        "sym_f1": 0.3612,
                        "ans_f1": 0.3210,
                        "abs": 0.9833
                    }
                }
            }
        }"#,
    )
    .unwrap();
    let raw_ck = ingest_eval_json(&tmp_store, &raw_eval, Some("run_owner_a"), Some(30))
        .await
        .unwrap();
    assert!((raw_ck.l120_sym.unwrap() - 0.3612).abs() < 1e-6);

    let judge_eval = dir.path().join("raw_judge.json");
    std::fs::write(
        &judge_eval,
        r#"{
            "n": 500,
            "n_valid_judgments": 500,
            "judge_invalid_count": 0,
            "overall": 0.436,
            "non_abs": 0.4596,
            "abs_only": 0.1667,
            "fa": 0.012,
            "invalid": 0,
            "avg_words": 14.2,
            "by_type": {
                "multi-session": 27.8,
                "knowledge-update": 48.7,
                "temporal-reasoning": 26.3
            }
        }"#,
    )
    .unwrap();
    let j_ck = ingest_eval_json(&tmp_store, &judge_eval, Some("run_owner_a"), Some(30))
        .await
        .unwrap();
    assert!((j_ck.wu25_overall.unwrap() - 0.436).abs() < 1e-6);
    assert!((j_ck.wu25_multi_session.unwrap() - 0.278).abs() < 1e-6);
    assert!((j_ck.wu25_ku.unwrap() - 0.487).abs() < 1e-6);

    let blocked_sql = Command::new(bin)
        .args([
            "--db-dir",
            fresh_db.to_str().unwrap(),
            "--ledger-dir",
            repo_ledger_dir().to_str().unwrap(),
            "--model",
            "bolt",
            "sql",
            "DELETE FROM runs WHERE run_id = 'bolt_base_frozen'",
        ])
        .output()
        .unwrap();
    assert!(
        !blocked_sql.status.success(),
        "default read-only `trial-db sql` must block DELETE statements"
    );
}

#[tokio::test]
async fn verifier_round3_write_path_sync_and_lineage_regressions() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_trial-db");
    let dir = tempdir().unwrap();

    // Copy canonical ledgers into a scratch directory so we can test write-path CLI mutations safely.
    let led_copy = combined_seed_ledger(dir.path());

    // [P0-1] Fresh clone (no db/ yet): running `trial-db ingest --eval-json` patching a single field
    // on an existing checkpoint MUST sync db/ first, preserve all prior metrics (gencap/L120/Wu25),
    // AND keep subsequent `trial-db check` 100% synced (blocking duplicates & HYP-001)!
    let fresh_db = dir.path().join("fresh_ingest_db");
    let patch_path = dir.path().join("patch_ax4.json");
    std::fs::write(
        &patch_path,
        r#"{"ckpt_id":"bolt_b9_ax4_vm7_ckpt10","run_id":"bolt_b9_ax4_vm7_bridge2hop_only","step":10,"hp100_words":12.3}"#,
    )
    .unwrap();
    let ing = Command::new(bin)
        .args([
            "--db-dir",
            fresh_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "ingest",
            "--eval-json",
            patch_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        ing.status.success(),
        "ingest on fresh clone should sync and merge cleanly: {}",
        String::from_utf8_lossy(&ing.stderr)
    );

    let ckpts_after: Vec<CheckpointRecord> =
        read_jsonl(&led_copy.join(CHECKPOINTS_LEDGER)).unwrap();
    let ax4 = ckpts_after
        .iter()
        .find(|c| c.ckpt_id == "bolt_b9_ax4_vm7_ckpt10")
        .unwrap();
    assert_eq!(ax4.gencap_pass, Some(36));
    assert!((ax4.l120_sym.unwrap() - 0.3175).abs() < 1e-6);
    assert!((ax4.wu25_overall.unwrap() - 0.396).abs() < 1e-6);
    assert!((ax4.hp100_words.unwrap() - 12.3).abs() < 1e-6);

    // Subsequent `trial-db check` MUST still block commercial_clean child of research_only!
    let chk = Command::new(bin)
        .args([
            "--db-dir",
            fresh_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "check",
            "--model",
            "bolt_e4b",
            "--knobs-json",
            r#"{"stage":"stage1","parent_run_id":"bolt_b8_gold_e_vm9","license_tier":"commercial_clean","dataset_mix":"b10_clean_test","lr":2.5e-5,"steps":20}"#,
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert_eq!(
        chk.status.code(),
        Some(2),
        "check after fresh-clone ingest must NOT fail open!\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&chk.stdout),
        String::from_utf8_lossy(&chk.stderr)
    );
    let chk_rep: serde_json::Value = serde_json::from_slice(&chk.stdout).unwrap();
    assert!(!chk_rep["retired_violations"].as_array().unwrap().is_empty());

    // Library caller manually opening an UNSYNCED db with `open_or_create` + calling `upsert_checkpoint`
    // MUST NOT stamp a lying `.ledger_sync_sha256`!
    let unsynced_db = dir.path().join("unsynced_lib_db");
    {
        let raw_store = RegistryStore::open_or_create(&unsynced_db, &led_copy)
            .await
            .unwrap();
        let mut new_ck = ax4.clone();
        new_ck.ckpt_id = "bolt_b9_ax4_vm7_ckpt15_probe".into();
        new_ck.step = 15;
        raw_store.upsert_checkpoint(new_ck).unwrap();
        assert!(
            !unsynced_db.join(".ledger_sync_sha256").exists(),
            "upsert on an unsynced DB must never stamp .ledger_sync_sha256"
        );
    }
    let synced_after = RegistryStore::open_synced(&unsynced_db, &led_copy)
        .await
        .unwrap();
    assert!(synced_after.load_runs_via_sql(None).await.unwrap().len() >= 60);

    // [P0-2] `upsert_run` / `ingest --run-json` MUST enforce FK, cycle, and transitive
    // commercial_clean lineage BEFORE mutating db/ or ledger/runs.jsonl!
    let poison_child = dir.path().join("poison_child.json");
    std::fs::write(
        &poison_child,
        r#"{
            "run_id": "poison_commercial_from_research_only",
            "created_at": "2026-12-27T05:00:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "aaeeadb",
            "gpu_host": "blackwell-g4-1",
            "stage": "stage1",
            "parent_run_id": "bolt_b8_gold_e_vm9",
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_clean_mix",
            "cli_flags_json": "{}",
            "status": "completed",
            "notes": "Should be rejected by transitive lineage guard"
        }"#,
    )
    .unwrap();
    let bad_child = Command::new(bin)
        .args([
            "--db-dir",
            fresh_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "ingest",
            "--run-json",
            poison_child.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        !bad_child.status.success(),
        "ingest --run-json MUST reject commercial_clean child of research_only parent"
    );

    // Downgrading bolt_b6_vm6_parent (which has commercial_clean descendants!) to research_only MUST fail closed!
    let runs_before: Vec<RunRecord> = read_jsonl(&led_copy.join(RUNS_LEDGER)).unwrap();
    let mut downgraded_parent = runs_before
        .iter()
        .find(|r| r.run_id == "bolt_b6_vm6_parent")
        .unwrap()
        .clone();
    downgraded_parent.license_tier = "research_only".into();
    let downgrade_path = dir.path().join("downgrade_parent.json");
    std::fs::write(
        &downgrade_path,
        serde_json::to_string(&downgraded_parent).unwrap(),
    )
    .unwrap();
    let bad_downgrade = Command::new(bin)
        .args([
            "--db-dir",
            fresh_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "ingest",
            "--run-json",
            downgrade_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        !bad_downgrade.status.success(),
        "ingest --run-json MUST reject downgrading an ancestor with commercial_clean descendants"
    );

    // Self-cycle & unknown parent_run_id MUST also fail closed!
    let cycle_path = dir.path().join("cycle_run.json");
    std::fs::write(
        &cycle_path,
        r#"{
            "run_id": "self_cycle_run",
            "created_at": "2026-12-27T05:00:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "aaeeadb",
            "gpu_host": "blackwell-g4-1",
            "stage": "stage1",
            "parent_run_id": "self_cycle_run",
            "license_tier": "research_only",
            "cli_flags_json": "{}",
            "status": "completed",
            "notes": "Self cycle"
        }"#,
    )
    .unwrap();
    assert!(!Command::new(bin)
        .args([
            "--db-dir",
            fresh_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "ingest",
            "--run-json",
            cycle_path.to_str().unwrap(),
        ])
        .output()
        .unwrap()
        .status
        .success());

    // Confirm neither ledger nor db was poisoned — `trial-db sync` STILL passes 100%!
    assert!(Command::new(bin)
        .args([
            "--db-dir",
            fresh_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "sync",
        ])
        .output()
        .unwrap()
        .status
        .success());
}

#[tokio::test]
async fn audit_r3_p0_and_p1_regressions() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_trial-db");
    let dir = tempdir().unwrap();

    // [P0-A] Partial ledger (1..3 files) MUST fail closed even when db/_meta ALREADY exists!
    let existing_db = dir.path().join("existing_db");
    let combined_led = combined_seed_ledger(dir.path());
    let (store_ok, _) = RegistryStore::rebuild(&existing_db, &combined_led)
        .await
        .unwrap();
    drop(store_ok);
    let partial_led = dir.path().join("partial_led_3_files");
    std::fs::create_dir_all(&partial_led).unwrap();
    for fname in [RUNS_LEDGER, CHECKPOINTS_LEDGER, FAILURE_TRACES_LEDGER] {
        std::fs::copy(combined_led.join(fname), partial_led.join(fname)).unwrap();
    }
    assert!(
        RegistryStore::open_synced(&existing_db, &partial_led)
            .await
            .is_err(),
        "open_synced MUST fail closed on partial ledger even when db/_meta exists"
    );
    assert!(
        RegistryStore::open_for_write(&existing_db, &partial_led)
            .await
            .is_err(),
        "open_for_write MUST fail closed on partial ledger even when db/_meta exists"
    );

    // [P0-B] `trial-db sql --allow-write` MUST invalidate `.ledger_sync_sha256` so the next
    // read/check auto-resyncs from canonical ledger/*.jsonl instead of reading poisoned rows!
    let led_copy = dir.path().join("ledger_copy");
    std::fs::create_dir_all(&led_copy).unwrap();
    for fname in [
        RUNS_LEDGER,
        CHECKPOINTS_LEDGER,
        FAILURE_TRACES_LEDGER,
        RETIRED_HYPOTHESES_LEDGER,
    ] {
        std::fs::copy(combined_led.join(fname), led_copy.join(fname)).unwrap();
    }
    let write_sql_db = dir.path().join("write_sql_db");
    let _ = RegistryStore::rebuild(&write_sql_db, &led_copy)
        .await
        .unwrap();
    assert!(write_sql_db.join(".ledger_sync_sha256").exists());

    let del_out = Command::new(bin)
        .args([
            "--db-dir",
            write_sql_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "sql",
            "--allow-write",
            "DELETE FROM runs WHERE run_id = 'bolt_b8_gold_e_vm9'",
        ])
        .output()
        .unwrap();
    assert!(
        del_out.status.success(),
        "sql --allow-write failed: {}",
        String::from_utf8_lossy(&del_out.stderr)
    );
    assert!(
        !write_sql_db.join(".ledger_sync_sha256").exists(),
        "sql --allow-write MUST invalidate .ledger_sync_sha256"
    );
    // Next `trial-db sql` (read-only) MUST auto-sync and see bolt_b8_gold_e_vm9 restored!
    let verify_sql = Command::new(bin)
        .args([
            "--db-dir",
            write_sql_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "sql",
            "SELECT run_id FROM runs WHERE run_id = 'bolt_b8_gold_e_vm9'",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(verify_sql.status.success());
    let restored: Vec<serde_json::Value> = serde_json::from_slice(&verify_sql.stdout).unwrap();
    assert_eq!(restored.len(), 1);

    // [P2-A] Benign SQL string function `SELECT replace(...)` MUST succeed in default read-only mode!
    let replace_fn_sql = Command::new(bin)
        .args([
            "--db-dir",
            write_sql_db.to_str().unwrap(),
            "--ledger-dir",
            led_copy.to_str().unwrap(),
            "sql",
            "SELECT replace(model_family, 'bolt', 'g4') AS fam FROM runs LIMIT 1",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(
        replace_fn_sql.status.success(),
        "SELECT replace(...) must be allowed in read-only sql: {}",
        String::from_utf8_lossy(&replace_fn_sql.stderr)
    );

    // [P0-C] Shared commercial provenance guard:
    //   1) `upsert_run` rejects `cc_by_sa` dataset_mix AND `teacher_adapter` pointing to research_only
    //   2) `check_candidate` rejects UNKNOWN `parent_run_id` under `commercial_clean`!
    let store = RegistryStore::open_for_write(&write_sql_db, &led_copy)
        .await
        .unwrap();
    let noncomm_run_path = dir.path().join("noncomm_run.json");
    std::fs::write(
        &noncomm_run_path,
        r#"{
            "run_id": "poison_cc_by_sa_dataset_mix",
            "created_at": "2026-12-27T06:00:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "aaeeadb",
            "gpu_host": "blackwell-g4-1",
            "stage": "stage1",
            "parent_run_id": "bolt_b6_vm6_parent",
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_clean+cc_by_sa_dataset",
            "cli_flags_json": "{}",
            "status": "completed",
            "notes": "Should fail HYP-001 on upsert_run"
        }"#,
    )
    .unwrap();
    assert!(
        ingest_runs_json(&store, &noncomm_run_path).is_err(),
        "upsert_run MUST fail closed on cc_by_sa dataset_mix under commercial_clean"
    );

    let unknown_parent_cand = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "unregistered_mystery_parent",
            "license_tier": "commercial_clean",
            "dataset_mix": "b10_clean_brand_new",
            "lr": 2.5e-5,
            "steps": 20
        }"#,
    )
    .unwrap();
    let unk_rep = check_candidate(&store, "bolt_e4b", &unknown_parent_cand, 0.25, 3)
        .await
        .unwrap();
    assert!(!unk_rep.passed);
    assert!(
        unk_rep
            .retired_violations
            .iter()
            .any(|v| v.hyp_id == "HYP-001" && v.detail.contains("unregistered_mystery_parent")),
        "check_candidate MUST fail closed on unknown parent_run_id under commercial_clean"
    );

    // [P0-D] Direct `bundle.checkpoints` collision (re-pointing an existing ckpt_id to a different run_id/step)
    // MUST fail closed in `upsert_checkpoint`!
    let collide_bundle = dir.path().join("collide_bundle.json");
    std::fs::write(
        &collide_bundle,
        r#"{
            "checkpoints": [
                {
                    "ckpt_id": "bolt_b9_ax4_vm7_ckpt10",
                    "run_id": "bolt_b9_ax1_vm9_fulllora_ws",
                    "step": 10,
                    "l120_sym": 0.99,
                    "telemetry_json": "{}"
                }
            ]
        }"#,
    )
    .unwrap();
    assert!(
        ingest_nebius_snapshot(&store, &collide_bundle)
            .await
            .is_err(),
        "direct bundle.checkpoints MUST NOT overwrite ckpt_id ownership"
    );

    // [P0-E] Malformed `cli_flags_json` and tampered supplied `config_hash` MUST fail closed!
    let bad_flags_path = dir.path().join("bad_flags.json");
    std::fs::write(
        &bad_flags_path,
        r#"{
            "run_id": "bad_flags_run",
            "created_at": "2026-12-27T06:00:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "aaeeadb",
            "gpu_host": "blackwell-g4-1",
            "stage": "stage1",
            "license_tier": "commercial_clean",
            "cli_flags_json": "{not valid json",
            "status": "completed",
            "notes": "Malformed cli_flags_json"
        }"#,
    )
    .unwrap();
    assert!(ingest_runs_json(&store, &bad_flags_path).is_err());

    let bad_hash_path = dir.path().join("bad_hash.json");
    std::fs::write(
        &bad_hash_path,
        r#"{
            "run_id": "bad_hash_run",
            "created_at": "2026-12-27T06:00:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "aaeeadb",
            "gpu_host": "blackwell-g4-1",
            "stage": "stage1",
            "license_tier": "commercial_clean",
            "config_hash": "0000000000000000000000000000000000000000000000000000000000000000",
            "cli_flags_json": "{}",
            "status": "completed",
            "notes": "Tampered config_hash"
        }"#,
    )
    .unwrap();
    assert!(ingest_runs_json(&store, &bad_hash_path).is_err());

    // [P1-B] Zero parent-after-child UTC timestamp inversions across all 3 canonical partitions
    // AND Cascade 3 C1C_clean carries same_rag_kl=0.35 + nearmiss_batch_fraction=0.3125!
    let runs_all: Vec<RunRecord> = read_jsonl(&led_copy.join(RUNS_LEDGER)).unwrap();
    let by_id: std::collections::HashMap<&str, &RunRecord> =
        runs_all.iter().map(|r| (r.run_id.as_str(), r)).collect();
    for r in &runs_all {
        if let Some(pid) = r.parent_run_id.as_deref() {
            let parent = by_id.get(pid).expect("parent must exist");
            assert!(
                parent.created_at <= r.created_at,
                "parent {} ({}) must not post-date child {} ({})",
                pid,
                parent.created_at,
                r.run_id,
                r.created_at
            );
        }
    }
    let c1c = by_id.get("cascade3_c1c_clean_vjp_b10").unwrap();
    assert!((c1c.same_rag_kl.unwrap() - 0.35).abs() < 1e-6);
    assert!(c1c
        .cli_flags_json
        .contains("\"nearmiss_batch_fraction\":0.3125"));

    // [P1-C] s62 eval JSON MUST NOT write into l120_* AND baseline delta MUST NOT mix hp100 vs hp500!
    let s62_eval = dir.path().join("s62_eval.json");
    std::fs::write(
        &s62_eval,
        r#"{"run_id":"bolt_b9_ax4_vm7_bridge2hop_only","ckpt_id":"bolt_b9_ax4_s62_test","step":25,"split":"s62","sym_f1":0.44,"ans_f1":0.35,"abs":0.95}"#,
    )
    .unwrap();
    let s62_ck = ingest_eval_json(&store, &s62_eval, None, None)
        .await
        .unwrap();
    assert!(s62_ck.l120_sym.is_none());
    assert!(s62_ck.telemetry_json.contains("\"s62_sym\":0.44"));

    let bolt_p = compute_pareto(&store, "bolt_e4b", true, false)
        .await
        .unwrap();
    for pt in &bolt_p.all_candidates {
        if pt.hp_suite == "hp100" {
            assert!(
                pt.delta_hp_f1_vs_rag.is_none() && pt.delta_hp_hit_vs_rag.is_none(),
                "hp100 checkpoint '{}' MUST NOT compute baseline delta against hp500 RAG!",
                pt.ckpt_id
            );
        }
    }

    // [P1-A] Live `nebius_b10_snapshot_v1` ingest populates Batch 10 Bolt Judges (6/7),
    // Qwen4 Step Q1 Judges (56.80% RAG / 56.31% MHSP), and Cascade 3 C1C gencap 37/40!
    let b10_snap = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("imports")
        .join("nebius_b10_snapshot.json");
    if b10_snap.exists() {
        // Default strict ingest MUST reject historical q1_judge_qwen14b mhsp_k4v8_l35q8 (499/500, inv=1).
        assert!(
            ingest_nebius_snapshot(&store, &b10_snap).await.is_err(),
            "strict default ingest must fail closed on inv=1 / n_valid=499"
        );
        let rep = ingest_nebius_snapshot_with_policy(
            &store,
            &b10_snap,
            Wu25CompletenessPolicy::AllowSingleHistoricalInvalid,
        )
        .await
        .unwrap();
        assert!(rep.checkpoints_upserted >= 10);
        let ckpts = store.load_checkpoints_via_sql().await.unwrap();
        let axd = ckpts
            .iter()
            .find(|c| c.ckpt_id == "bolt_b10_ax_d_vm3_brier4_tok2m60_ms2x_ckpt10")
            .expect("Batch 10 Ax-D ckpt10 must be ingested");
        assert_eq!(axd.gencap_pass, Some(36));
        assert!((axd.l120_sym.unwrap() - 0.3258).abs() < 1e-4);
        assert!((axd.wu25_overall.unwrap() - 0.402).abs() < 1e-4);
        assert!(axd.telemetry_json.contains("\"suite1_pass\":true"));

        let q1_mhsp = ckpts
            .iter()
            .find(|c| c.ckpt_id == "qwen4_step_q1_mhsp_final60")
            .unwrap();
        assert!((q1_mhsp.wu25_overall.unwrap() - 0.5631).abs() < 1e-4);

        let c1c_ck = ckpts
            .iter()
            .find(|c| c.ckpt_id == "cascade3_c1c_clean_vjp_b10_ckpt60")
            .expect("Cascade 3 C1C ckpt60 must be ingested");
        assert_eq!(c1c_ck.gencap_pass, Some(37));
        assert_eq!(c1c_ck.brier_ins, Some(31));
        assert_eq!(c1c_ck.brier_hp, Some(928));
    }
}

#[tokio::test]
async fn batch11_snapshot_ingest_and_hyps_022_024() {
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("b11_db");
    let led_copy = combined_seed_ledger(dir.path());

    let (store, _) = RegistryStore::rebuild(&db_dir, &led_copy).await.unwrap();

    // 1. Ingest live nebius_b11_snapshot_v1 if present and verify all 7 Bolt B11 Judges,
    //    Cascade 3 C1C 4-for-4 win (34.20% Wu25, 0.1714 L120, 0.2585 HP500) + ckpt30 (39/40),
    //    Qwen4 Q1B ckpt50 (35/40), and partial locked120_ckpt20 separation!
    let b11_snap = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("imports")
        .join("nebius_b11_snapshot.json");
    if b11_snap.exists() {
        let rep = ingest_nebius_snapshot(&store, &b11_snap).await.unwrap();
        assert!(rep.checkpoints_upserted >= 15);
        let ckpts = store.load_checkpoints_via_sql().await.unwrap();

        let b11_1 = ckpts
            .iter()
            .find(|c| c.ckpt_id == "bolt_b11_1_vm6_ckpt30_t_axa_ckpt10")
            .expect("B11-1 ckpt10 must be ingested");
        assert_eq!(b11_1.gencap_pass, Some(36));
        assert!((b11_1.l120_sym.unwrap() - 0.3274).abs() < 1e-4);
        assert!((b11_1.hp100_f1.unwrap() - 0.2924).abs() < 1e-4);
        assert!((b11_1.wu25_overall.unwrap() - 0.4000).abs() < 1e-4);
        assert!(b11_1.telemetry_json.contains("\"suite1_any_pass\":true"));

        let b11_5 = ckpts
            .iter()
            .find(|c| c.ckpt_id == "bolt_b11_5_vm8_oscar_selfdistill_ckpt10")
            .expect("B11-5 ckpt10 must be ingested");
        assert!((b11_5.hp100_f1.unwrap() - 0.3389).abs() < 1e-4);
        assert!((b11_5.hp100_em.unwrap() - 0.17).abs() < 1e-4);
        assert!((b11_5.wu25_overall.unwrap() - 0.3940).abs() < 1e-4);

        // Partial locked120_ckpt20 on B11-2 (done=false, 60/120) MUST NOT populate l120_sym!
        let b11_2_c20 = ckpts
            .iter()
            .find(|c| c.ckpt_id == "bolt_b11_2_vm9_ckpt30_t_axb_ckpt20")
            .expect("B11-2 ckpt20 must be ingested");
        assert!(
            b11_2_c20.l120_sym.is_none(),
            "partial locked120_ckpt20 must not pollute l120_sym"
        );
        assert!(b11_2_c20.telemetry_json.contains("l120_partial_sym"));

        // Cascade 3 C1C 4-for-4 commercial-clean CHSP win!
        let c1c_60 = ckpts
            .iter()
            .find(|c| c.ckpt_id == "cascade3_c1c_clean_vjp_b10_ckpt60")
            .unwrap();
        assert_eq!(c1c_60.gencap_pass, Some(37));
        assert!((c1c_60.l120_sym.unwrap() - 0.1714).abs() < 1e-4);
        assert!((c1c_60.hp500_f1.unwrap() - 0.2585).abs() < 1e-4);
        assert!((c1c_60.wu25_overall.unwrap() - 0.3420).abs() < 1e-4);

        let c1c_30 = ckpts
            .iter()
            .find(|c| c.ckpt_id == "cascade3_c1c_clean_vjp_b10_ckpt30")
            .expect("Cascade 3 C1C ckpt30 must be ingested");
        assert_eq!(c1c_30.gencap_pass, Some(39));

        // Qwen4 Q1B ckpt50
        let q1b_50 = ckpts
            .iter()
            .find(|c| c.ckpt_id == "qwen4_q1b_clean_b10_ckpt50")
            .expect("Qwen4 Q1B ckpt50 must be ingested");
        assert_eq!(q1b_50.gencap_pass, Some(35));
    }

    // 2. Verify commercial-clean anchors carry full 6-category Wu 2025 breakdowns.
    let ckpts = store.load_checkpoints_via_sql().await.unwrap();
    let b6 = ckpts
        .iter()
        .find(|c| c.ckpt_id == "bolt_b6_vm6_ckpt30")
        .unwrap();
    assert!((b6.wu25_overall.unwrap() - 0.4220).abs() < 1e-4);
    assert!((b6.wu25_ku.unwrap() - 0.4744).abs() < 1e-4);
    assert!((b6.wu25_temp.unwrap() - 0.2707).abs() < 1e-4);

    let b7 = ckpts
        .iter()
        .find(|c| c.ckpt_id == "bolt_b7_assertive_g4_2_ckpt5")
        .unwrap();
    assert!((b7.wu25_overall.unwrap() - 0.4200).abs() < 1e-4);
    assert!((b7.wu25_ku.unwrap() - 0.4872).abs() < 1e-4);
    assert!((b7.wu25_ss_u.unwrap() - 0.7286).abs() < 1e-4);

    // 3. Verify HYP-022, HYP-023, HYP-024 fail closed in check_candidate!
    let bad_b11_stack = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "bolt_b7_assertive_g4_2",
            "license_tier": "commercial_clean",
            "brier_w": 0.05,
            "direct_eos": 0.15,
            "onset_ce": 0.35,
            "dataset_mix": "step2_clean_pilot+b11_extra_1x",
            "teacher_kl_weight": 0.45,
            "v_hidden_kd_w": 0.20,
            "teacher_kl_eos_prose_only": true,
            "cf_mix_ratio": 0.05
        }"#,
    )
    .unwrap();
    let rep = check_candidate(&store, "bolt_e4b", &bad_b11_stack, 0.25, 3)
        .await
        .unwrap();
    assert!(!rep.passed);
    let ids: Vec<&str> = rep
        .retired_violations
        .iter()
        .map(|v| v.hyp_id.as_str())
        .collect();
    for expected in ["HYP-022", "HYP-023", "HYP-024"] {
        assert!(
            ids.contains(&expected),
            "expected {expected} to trigger, got {ids:?}"
        );
    }

    // 4. Verify forensic failure traces are live and FM-index searchable!
    let ood_rows = batches_to_json_rows(
        &store
            .query_sql(
                "SELECT trace_id, question_id, pred_snippet, gold FROM failure_traces \
                 WHERE pred_snippet LIKE '%27017%' OR pred_snippet LIKE '%personal information%' \
                 OR pred_snippet LIKE '%TD Garden%'",
            )
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(ood_rows.len(), 3);

    // 5. Verify Step 2 ckpt10 snapshot (`mindfall.nebius_step2_ckpt10_snapshot.v1`) ingests cleanly!
    let s2_snap = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("imports")
        .join("nebius_step2_ckpt10_snapshot.json");
    if s2_snap.exists() {
        let rep = ingest_nebius_snapshot(&store, &s2_snap).await.unwrap();
        assert_eq!(rep.checkpoints_upserted, 7);
        let ckpts2 = store.load_checkpoints_via_sql().await.unwrap();
        let s2g = ckpts2
            .iter()
            .find(|c| c.ckpt_id == "s2g_g4_8_b5c30_w20verified_tkl05_ckpt10")
            .expect("S2-G ckpt10 must be ingested");
        assert_eq!(s2g.gencap_pass, Some(36));
        assert!((s2g.hp100_f1.unwrap() - 0.3624).abs() < 1e-4);
        assert!((s2g.hp100_em.unwrap() - 0.19).abs() < 1e-4);

        let s2b = ckpts2
            .iter()
            .find(|c| c.ckpt_id == "s2b_g4_7_b5c30_w20_tkl10_ckpt10")
            .expect("S2-B ckpt10 must be ingested");
        assert!((s2b.wu25_overall.unwrap() - 0.386).abs() < 1e-4);
        assert!((s2b.wu25_multi_session.unwrap() - 0.1805).abs() < 1e-4);
    }

    // 6. Verify Colab Step 2 snapshot (`colab_step2_snapshot.json` — S2-H ckpt5/10/20 + S2-I ckpt10) & HYP-026 guard!
    let colab_s2_snap = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("imports")
        .join("colab_step2_snapshot.json");
    if colab_s2_snap.exists() {
        let rep = ingest_nebius_snapshot(&store, &colab_s2_snap)
            .await
            .unwrap();
        assert_eq!(rep.checkpoints_upserted, 4);
    }
    let ckpts_all = store.load_checkpoints_via_sql().await.unwrap();
    let s2h = ckpts_all
        .iter()
        .find(|c| c.ckpt_id == "s2_h_b7assert_tkl05_sib10_antiref10_lr1e5_ckpt10")
        .expect("Colab g4_1 S2-H ckpt10 must be present");
    assert!((s2h.wu25_overall.unwrap() - 0.3840).abs() < 1e-4);
    assert!((s2h.wu25_ss_a.unwrap() - 0.7857).abs() < 1e-4);
    assert!((s2h.wu25_multi_session.unwrap() - 0.1880).abs() < 1e-4);

    let s2h_5 = ckpts_all
        .iter()
        .find(|c| c.ckpt_id == "s2_h_b7assert_tkl05_sib10_antiref10_lr1e5_ckpt5")
        .expect("Colab g4_1 S2-H ckpt5 must be present");
    assert!((s2h_5.wu25_overall.unwrap() - 0.3800).abs() < 1e-4);

    let s2i_10 = ckpts_all
        .iter()
        .find(|c| c.ckpt_id == "s2_i_ar5e5c20_tkl05_sym30_sib10_antiref10_lr1p5e5_ckpt10")
        .expect("Colab a100_2 S2-I ckpt10 must be present");
    assert!((s2i_10.l120_sym.unwrap() - 0.2260).abs() < 1e-4);

    let bad_s2_terse = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "bolt_b6_vm6_parent",
            "license_tier": "commercial_clean",
            "dataset_mix": "step2_terse_75pct_test",
            "nearmiss_prose_qa_batch_fraction": 0.75,
            "cf_unlikelihood_weight": 0.10
        }"#,
    )
    .unwrap();
    let rep26 = check_candidate(&store, "bolt_e4b", &bad_s2_terse, 0.25, 3)
        .await
        .unwrap();
    assert!(!rep26.passed);
    assert!(rep26
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-026"));

    // 7. Verify Step 2.1 5-arm ladder + Cascade 3 C1D snapshot ingests with exact model_family!
    let s21_c1d_snap = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("imports")
        .join("nebius_step2_1_and_c1d_wu25_snapshot.json");
    if s21_c1d_snap.exists() {
        let rep = ingest_nebius_snapshot(&store, &s21_c1d_snap).await.unwrap();
        assert_eq!(rep.checkpoints_upserted, 7);
        let c3_runs = store.load_runs_via_sql(Some("cascade3_30b")).await.unwrap();
        assert!(
            c3_runs.iter().any(|r| r.run_id == "cascade3_c1d_s2_facut"),
            "cascade3_c1d_s2_facut must be classified under cascade3_30b"
        );
        let ckpts_final = store.load_checkpoints_via_sql().await.unwrap();
        let c1d = ckpts_final
            .iter()
            .find(|c| c.ckpt_id == "cascade3_c1d_s2_facut_ckpt30")
            .expect("C1D ckpt30 must be ingested");
        assert!((c1d.wu25_overall.unwrap() - 0.348).abs() < 1e-4);
        assert!((c1d.wu25_fa.unwrap() - 0.4255).abs() < 1e-4);
    }

    // 8. Verify HYP-027, HYP-028, HYP-029, HYP-031 guards & final registry counts!
    let bad_b5_cont = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "bolt_b6_vm6_parent",
            "license_tier": "commercial_clean",
            "dataset_mix": "b5_warmstart_test_linear_lora_merge",
            "global_attn_lr_mult": 10.0,
            "include_shared_readout_layers": true
        }"#,
    )
    .unwrap();
    let rep27 = check_candidate(&store, "bolt_e4b", &bad_b5_cont, 0.25, 3)
        .await
        .unwrap();
    assert!(!rep27.passed);
    let ids27: Vec<&str> = rep27
        .retired_violations
        .iter()
        .map(|v| v.hyp_id.as_str())
        .collect();
    for expected in ["HYP-027", "HYP-028", "HYP-029"] {
        assert!(
            ids27.contains(&expected),
            "expected {expected} to trigger, got {ids27:?}"
        );
    }

    let bad_qwen_priv = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "qwen4_step_q1_mhsp_zeroshot",
            "license_tier": "commercial_clean",
            "priv_kl": 0.35,
            "dataset_mix": "qwen4_antifa_test_mix"
        }"#,
    )
    .unwrap();
    let rep31 = check_candidate(&store, "qwen4_35b", &bad_qwen_priv, 0.25, 3)
        .await
        .unwrap();
    assert!(!rep31.passed);
    assert!(rep31
        .retired_violations
        .iter()
        .any(|v| v.hyp_id == "HYP-031"));
}

#[tokio::test]
async fn wu25_incomplete_eval_fails_closed() {
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("wu25_guard_db");
    let ledger_dir = dir.path().join("wu25_guard_ledger");
    let store = RegistryStore::open_or_create(&db_dir, &ledger_dir)
        .await
        .unwrap();

    let run_path = dir.path().join("run.json");
    std::fs::write(
        &run_path,
        r#"{
            "run_id": "bolt_wu25_guard_test",
            "created_at": "2026-12-27T13:00:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "5f49feb4",
            "gpu_host": "h100-test",
            "stage": "stage1",
            "parent_run_id": null,
            "license_tier": "commercial_clean",
            "dataset_mix": "wu25_guard_test_mix",
            "cli_flags_json": "{}",
            "status": "completed",
            "notes": "Strict Wu 2025 completeness guard test run"
        }"#,
    )
    .unwrap();
    ingest_runs_json(&store, &run_path).unwrap();

    // 1. Partial n=50 report (exact H100-4 Abl3 ckpt5 failure mode: n=50, n_valid=50, overall_accuracy=0.72)
    //    MUST be HARD-REJECTED and write 0 fields / 0 checkpoints!
    let partial_50 = dir.path().join("partial_50.json");
    std::fs::write(
        &partial_50,
        r#"{
            "run_id": "bolt_wu25_guard_test",
            "step": 5,
            "gencap_pass": 36,
            "gencap_total": 40,
            "n": 50,
            "n_valid_judgments": 50,
            "judge_invalid_count": 0,
            "overall_accuracy": 0.72
        }"#,
    )
    .unwrap();
    let err_50 = ingest_eval_json(&store, &partial_50, None, None)
        .await
        .expect_err("partial n=50 Wu 2025 eval MUST be hard-rejected");
    assert!(
        err_50.to_string().contains("500"),
        "expected completeness error mentioning 500, got: {err_50}"
    );
    assert!(
        store.load_checkpoints_via_sql().await.unwrap().is_empty(),
        "rejected n=50 eval MUST write 0 fields / 0 checkpoints"
    );

    // 2. Partial n=50 nested judge arms payload MUST also be hard-rejected with 0 writes!
    let partial_50_nested = dir.path().join("partial_50_nested.json");
    std::fs::write(
        &partial_50_nested,
        r#"{
            "arms": {
                "mongrel_kv_l23q8_restq4": {
                    "n": 50,
                    "n_valid_judgments": 50,
                    "judge_invalid_count": 0,
                    "judge_accuracy_overall": 0.72
                }
            }
        }"#,
    )
    .unwrap();
    assert!(ingest_eval_json(
        &store,
        &partial_50_nested,
        Some("bolt_wu25_guard_test"),
        Some(5)
    )
    .await
    .is_err());
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 3. n=500 with n_valid_judgments=495, judge_invalid_count=5 MUST be HARD-REJECTED!
    let inv_5 = dir.path().join("inv_5.json");
    std::fs::write(
        &inv_5,
        r#"{
            "n": 500,
            "n_valid_judgments": 495,
            "judge_invalid_count": 5,
            "overall": 0.412
        }"#,
    )
    .unwrap();
    let err_inv5 = ingest_eval_json(&store, &inv_5, Some("bolt_wu25_guard_test"), Some(10))
        .await
        .expect_err("n_valid=495, inv=5 Wu 2025 eval MUST be hard-rejected");
    assert!(
        err_inv5.to_string().contains("495") || err_inv5.to_string().contains("invalid"),
        "unexpected error: {err_inv5}"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 4. Missing count fields on a Wu 2025 payload MUST be HARD-REJECTED!
    let missing_n = dir.path().join("missing_n.json");
    std::fs::write(&missing_n, r#"{"overall": 0.440, "invalid": 0}"#).unwrap();
    assert!(
        ingest_eval_json(&store, &missing_n, Some("bolt_wu25_guard_test"), Some(10))
            .await
            .is_err()
    );
    let missing_valid = dir.path().join("missing_valid.json");
    std::fs::write(&missing_valid, r#"{"n": 500, "wu25_overall": 0.440}"#).unwrap();
    assert!(ingest_eval_json(
        &store,
        &missing_valid,
        Some("bolt_wu25_guard_test"),
        Some(10)
    )
    .await
    .is_err());
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 5. Complete n=500, n_valid_judgments=500, judge_invalid_count=0 PASSES cleanly!
    let complete_500 = dir.path().join("complete_500.json");
    std::fs::write(
        &complete_500,
        r#"{
            "arms": {
                "mongrel_kv_l23q8_restq4": {
                    "n": 500,
                    "n_valid_judgments": 500,
                    "judge_invalid_count": 0,
                    "judge_accuracy_overall": 0.408,
                    "judge_accuracy_non_abs": 0.434,
                    "judge_accuracy_abs_only": 0.0,
                    "false_abstention_rate": 0.0085,
                    "by_question_type": {
                        "multi-session": 0.218,
                        "knowledge-update": 0.4615,
                        "temporal-reasoning": 0.2632
                    }
                }
            }
        }"#,
    )
    .unwrap();
    let ok_ck = ingest_eval_json(&store, &complete_500, Some("bolt_wu25_guard_test"), Some(4))
        .await
        .expect("complete 500/500 inv=0 Wu 2025 eval MUST pass");
    assert!((ok_ck.wu25_overall.unwrap() - 0.408).abs() < 1e-6);
    assert!((ok_ck.wu25_multi_session.unwrap() - 0.218).abs() < 1e-6);
    assert!((ok_ck.wu25_temp.unwrap() - 0.2632).abs() < 1e-6);
}

#[tokio::test]
async fn wu25_all_six_bypasses_and_atomic_snapshot_fail_closed() {
    let dir = tempdir().unwrap();
    let db_dir = dir.path().join("wu25_bypass_db");
    let ledger_dir = dir.path().join("wu25_bypass_ledger");
    let store = RegistryStore::open_or_create(&db_dir, &ledger_dir)
        .await
        .unwrap();

    let run_path = dir.path().join("base_run.json");
    std::fs::write(
        &run_path,
        r#"{
            "run_id": "bolt_wu25_bypass_test",
            "created_at": "2026-12-27T13:05:00Z",
            "model_family": "bolt_e4b",
            "git_sha": "5f49feb4",
            "gpu_host": "h100-test",
            "stage": "stage1",
            "parent_run_id": null,
            "license_tier": "commercial_clean",
            "dataset_mix": "wu25_bypass_mix",
            "cli_flags_json": "{}",
            "status": "completed",
            "notes": "Wu 2025 6-bypass regression test run"
        }"#,
    )
    .unwrap();
    ingest_runs_json(&store, &run_path).unwrap();

    // 1. snapshot_checkpoints_wu25_without_counts_rejected
    let ckpt_snap = dir.path().join("ckpt_no_counts.json");
    std::fs::write(
        &ckpt_snap,
        r#"{
            "checkpoints": [
                {
                    "ckpt_id": "bolt_wu25_bypass_test_ckpt5",
                    "run_id": "bolt_wu25_bypass_test",
                    "step": 5,
                    "wu25_overall": 0.72,
                    "telemetry_json": "{}"
                }
            ]
        }"#,
    )
    .unwrap();
    assert!(
        ingest_nebius_snapshot(&store, &ckpt_snap).await.is_err(),
        "bundle.checkpoints[] with wu25_overall and no verified counts MUST fail closed"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 2. flat_false_abstain_rate_without_counts_rejected
    let flat_fa = dir.path().join("flat_false_abstain_rate.json");
    std::fs::write(
        &flat_fa,
        r#"{
            "run_id": "bolt_wu25_bypass_test",
            "step": 6,
            "false_abstain_rate": 0.25
        }"#,
    )
    .unwrap();
    assert!(
        ingest_eval_json(&store, &flat_fa, None, None)
            .await
            .is_err(),
        "flat false_abstain_rate without verified 500/500 counts MUST fail closed"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 3. malformed_string_invalid_count_rejected (plus conflicting alias n=500 vs total=50)
    let malformed_str = dir.path().join("malformed_str_inv.json");
    std::fs::write(
        &malformed_str,
        r#"{
            "run_id": "bolt_wu25_bypass_test",
            "step": 7,
            "wu25_overall": 0.72,
            "n": 500,
            "n_valid": 500,
            "judge_invalid_count": "5"
        }"#,
    )
    .unwrap();
    let err_str = ingest_eval_json(&store, &malformed_str, None, None)
        .await
        .expect_err("malformed string judge_invalid_count='5' MUST be hard-rejected");
    assert!(
        err_str.to_string().contains("non-integer")
            || err_str.to_string().contains("judge_invalid_count"),
        "unexpected error: {err_str}"
    );
    let alias_conflict = dir.path().join("alias_conflict.json");
    std::fs::write(
        &alias_conflict,
        r#"{
            "run_id": "bolt_wu25_bypass_test",
            "step": 7,
            "wu25_overall": 0.72,
            "n": 500,
            "total": 50,
            "n_valid": 500,
            "judge_invalid_count": 0
        }"#,
    )
    .unwrap();
    assert!(
        ingest_eval_json(&store, &alias_conflict, None, None)
            .await
            .is_err(),
        "conflicting aliases n=500 vs total=50 MUST be hard-rejected"
    );
    let prefixed_alias_conflict = dir.path().join("prefixed_alias_conflict.json");
    std::fs::write(
        &prefixed_alias_conflict,
        r#"{
            "run_id": "bolt_wu25_bypass_test",
            "step": 7,
            "wu25_overall": 0.72,
            "n": 500,
            "n_valid": 500,
            "judge_invalid_count": 0,
            "wu25_n": 450,
            "wu25_n_valid": 440,
            "wu25_n_invalid": 10
        }"#,
    )
    .unwrap();
    assert!(
        ingest_eval_json(&store, &prefixed_alias_conflict, None, None)
            .await
            .is_err(),
        "conflicting wu25_n/wu25_n_valid/wu25_n_invalid aliases MUST be hard-rejected"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 4. own_rag_prompt_text_rag_partial_arm_rejected
    let own_rag_partial = dir.path().join("own_rag_partial.json");
    std::fs::write(
        &own_rag_partial,
        r#"{
            "records": [
                {
                    "run_id": "bolt_wu25_bypass_test",
                    "step": 8,
                    "commercial_clean": true,
                    "wu2025_lme500_own_text_rag": {
                        "n": 50,
                        "n_valid_judgments": 50,
                        "judge_invalid_count": 0,
                        "overall": 0.72
                    },
                    "wu2025_lme500": {
                        "n": 500,
                        "n_valid_judgments": 500,
                        "judge_invalid_count": 0,
                        "overall": 0.41
                    }
                }
            ]
        }"#,
    )
    .unwrap();
    assert!(
        ingest_nebius_snapshot(&store, &own_rag_partial)
            .await
            .is_err(),
        "partial n=50 own-RAG arm in wu2025_lme500_own_text_rag MUST fail closed"
    );
    let nested_rag_partial = dir.path().join("nested_rag_partial.json");
    std::fs::write(
        &nested_rag_partial,
        r#"{
            "records": [
                {
                    "run_id": "bolt_wu25_bypass_test",
                    "step": 8,
                    "commercial_clean": true,
                    "wu2025_lme500": {
                        "arms": {
                            "prompt_text_rag": {
                                "n": 50,
                                "n_valid_judgments": 50,
                                "judge_invalid_count": 0,
                                "judge_accuracy_overall": 0.72
                            },
                            "mongrel_kv_l23q8_restq4": {
                                "n": 500,
                                "n_valid_judgments": 500,
                                "judge_invalid_count": 0,
                                "judge_accuracy_overall": 0.41
                            }
                        }
                    }
                }
            ]
        }"#,
    )
    .unwrap();
    assert!(
        ingest_nebius_snapshot(&store, &nested_rag_partial)
            .await
            .is_err(),
        "partial n=50 prompt_text_rag nested arm MUST fail closed"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 5. snapshot_bundle_atomic_no_partial_writes_on_later_invalid_eval
    let atomic_fail = dir.path().join("atomic_fail_bundle.json");
    std::fs::write(
        &atomic_fail,
        r#"{
            "runs": [
                {
                    "run_id": "bolt_atomic_staged_should_rollback",
                    "created_at": "2026-12-27T13:06:00Z",
                    "model_family": "bolt_e4b",
                    "git_sha": "5f49feb4",
                    "gpu_host": "h100-test",
                    "stage": "stage1",
                    "parent_run_id": null,
                    "license_tier": "commercial_clean",
                    "dataset_mix": "atomic_test_mix",
                    "cli_flags_json": "{}",
                    "status": "completed",
                    "notes": "Should NOT be committed when later eval fails"
                }
            ],
            "checkpoints": [
                {
                    "ckpt_id": "bolt_atomic_staged_should_rollback_ckpt10",
                    "run_id": "bolt_atomic_staged_should_rollback",
                    "step": 10,
                    "l120_sym": 0.35,
                    "telemetry_json": "{}"
                }
            ],
            "evals": [
                {
                    "run_id": "bolt_atomic_staged_should_rollback",
                    "step": 20,
                    "n": 50,
                    "n_valid_judgments": 50,
                    "judge_invalid_count": 0,
                    "overall_accuracy": 0.72
                }
            ]
        }"#,
    )
    .unwrap();
    assert!(
        ingest_nebius_snapshot(&store, &atomic_fail).await.is_err(),
        "snapshot bundle with later n=50 invalid eval MUST return Err"
    );
    let runs_after = store.load_runs_via_sql(None).await.unwrap();
    assert!(
        !runs_after
            .iter()
            .any(|r| r.run_id == "bolt_atomic_staged_should_rollback"),
        "atomic snapshot rollback: earlier valid run MUST NOT be written on later failure"
    );
    let ckpts_after = store.load_checkpoints_via_sql().await.unwrap();
    assert!(
        ckpts_after.is_empty(),
        "atomic snapshot rollback: earlier valid checkpoint MUST NOT be written on later failure"
    );

    // 6. root_plus_nested_invalid_arm_rejected
    let root_plus_nested = dir.path().join("root_plus_nested_bad_arm.json");
    std::fs::write(
        &root_plus_nested,
        r#"{
            "n": 500,
            "n_valid_judgments": 500,
            "judge_invalid_count": 0,
            "overall": 0.42,
            "arms": {
                "mongrel_kv_l23q8_restq4": {
                    "n": 500,
                    "n_valid_judgments": 500,
                    "judge_invalid_count": 0,
                    "judge_accuracy_overall": 0.42
                },
                "prompt_text_rag": {
                    "n": 50,
                    "n_valid_judgments": 50,
                    "judge_invalid_count": 0,
                    "judge_accuracy_overall": 0.72
                }
            }
        }"#,
    )
    .unwrap();
    assert!(
        ingest_eval_json(
            &store,
            &root_plus_nested,
            Some("bolt_wu25_bypass_test"),
            Some(9)
        )
        .await
        .is_err(),
        "valid root-level Wu 25 fields MUST NOT short-circuit validation of invalid nested arms"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 7. Broadened HYP-031 guard covers qwen4_q1b_clean_b10 (not only qwen4_step_q1*)
    let seed_db = dir.path().join("seed_hyp31_db");
    let (seed_store, _) = RegistryStore::rebuild(&seed_db, repo_partition_dir("qwen4"))
        .await
        .unwrap();
    let q1b_unfiltered = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "qwen4_q1b_clean_b10",
            "license_tier": "commercial_clean",
            "priv_kl": 0.35,
            "dataset_mix": "qwen4_q1d_unfiltered_test"
        }"#,
    )
    .unwrap();
    let rep_q1b = check_candidate(&seed_store, "qwen4_35b", &q1b_unfiltered, 0.25, 3)
        .await
        .unwrap();
    assert!(!rep_q1b.passed);
    assert!(
        rep_q1b
            .retired_violations
            .iter()
            .any(|v| v.hyp_id == "HYP-031"),
        "HYP-031 MUST trigger on qwen4_q1b_clean_b10 child with priv_kl=0.35 and no refusal filter"
    );
    let mut q1b_filtered = q1b_unfiltered.clone();
    q1b_filtered
        .extra_flags
        .insert("priv_kl_refusal_filtered".into(), serde_json::json!(true));
    let rep_q1b_ok = check_candidate(&seed_store, "qwen4_35b", &q1b_filtered, 0.25, 3)
        .await
        .unwrap();
    assert!(
        !rep_q1b_ok
            .retired_violations
            .iter()
            .any(|v| v.hyp_id == "HYP-031"),
        "priv_kl_refusal_filtered=true must clear HYP-031"
    );
    // Second HYP-031 flag spelling (`priv_kl_filter_refusals: true`) also clears HYP-031 cleanly!
    let mut q1b_filtered_alt = q1b_unfiltered.clone();
    q1b_filtered_alt
        .extra_flags
        .insert("priv_kl_filter_refusals".into(), serde_json::json!(true));
    let rep_q1b_alt_ok = check_candidate(&seed_store, "qwen4_35b", &q1b_filtered_alt, 0.25, 3)
        .await
        .unwrap();
    assert!(
        !rep_q1b_alt_ok
            .retired_violations
            .iter()
            .any(|v| v.hyp_id == "HYP-031"),
        "priv_kl_filter_refusals=true must also clear HYP-031"
    );

    // 8. Generic telemetry_json Wu 25 / count injection & overwrite MUST fail closed!
    let tel_inject = dir.path().join("tel_wu25_inject.json");
    std::fs::write(
        &tel_inject,
        r#"{
            "n": 500,
            "n_valid": 500,
            "judge_invalid_count": 0,
            "overall": 0.42,
            "telemetry_json": {
                "n": 50,
                "n_valid": 50,
                "wu25_judge_invalid": 5,
                "own_rag_wu25_overall": 0.99
            }
        }"#,
    )
    .unwrap();
    assert!(
        ingest_eval_json(&store, &tel_inject, Some("bolt_wu25_bypass_test"), Some(11))
            .await
            .is_err(),
        "generic telemetry_json containing Wu 25 score or count keys MUST fail closed"
    );
    let ts_inject = dir.path().join("ts_wu25_inject.json");
    std::fs::write(
        &ts_inject,
        r#"{
            "run_id": "bolt_wu25_bypass_test",
            "step": 11,
            "own_rag_wu25_overall": 0.99
        }"#,
    )
    .unwrap();
    assert!(
        ingest_train_summary(&store, &ts_inject, None, None)
            .await
            .is_err(),
        "train_summary attempting to inject own_rag_wu25_overall MUST fail closed"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 9. bundle.checkpoints[] telemetry-only own_rag_wu25_overall without valid counts MUST fail closed!
    let tel_only_ckpt = dir.path().join("bundle_ckpt_tel_only_wu25.json");
    std::fs::write(
        &tel_only_ckpt,
        r#"{
            "checkpoints": [
                {
                    "ckpt_id": "bolt_wu25_bypass_test_ckpt12",
                    "run_id": "bolt_wu25_bypass_test",
                    "step": 12,
                    "telemetry_json": "{\"own_rag_wu25_overall\":0.99}"
                }
            ]
        }"#,
    )
    .unwrap();
    assert!(
        ingest_nebius_snapshot(&store, &tel_only_ckpt)
            .await
            .is_err(),
        "bundle.checkpoints[] with telemetry-only own_rag_wu25_overall and no valid counts MUST fail closed"
    );
    // wu25_non_abs is a Wu 25 SCORE key (NOT a count key!) and MUST also be hard-rejected!
    let tel_wu25_non_abs = dir.path().join("bundle_ckpt_tel_wu25_non_abs.json");
    std::fs::write(
        &tel_wu25_non_abs,
        r#"{
            "checkpoints": [
                {
                    "ckpt_id": "bolt_wu25_bypass_test_ckpt12b",
                    "run_id": "bolt_wu25_bypass_test",
                    "step": 12,
                    "telemetry_json": "{\"wu25_non_abs\":0.99}"
                }
            ]
        }"#,
    )
    .unwrap();
    assert!(
        ingest_nebius_snapshot(&store, &tel_wu25_non_abs)
            .await
            .is_err(),
        "bundle.checkpoints[] with telemetry-only wu25_non_abs=0.99 and no valid counts MUST fail closed"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 10. Contradictory intermediate `summary` counts (outer n=500 vs summary.n=50) + deeper nested arms MUST fail closed!
    let summary_contradict = dir.path().join("summary_contradict.json");
    std::fs::write(
        &summary_contradict,
        r#"{
            "n": 500,
            "n_valid": 500,
            "judge_invalid_count": 0,
            "summary": {
                "n": 50,
                "n_valid": 50,
                "arms": {
                    "mongrel_kv_l23q8_restq4": {
                        "overall": 0.98
                    }
                }
            }
        }"#,
    )
    .unwrap();
    assert!(
        ingest_eval_json(
            &store,
            &summary_contradict,
            Some("bolt_wu25_bypass_test"),
            Some(13)
        )
        .await
        .is_err(),
        "contradictory outer n=500 vs summary.n=50 MUST fail closed"
    );
    let deep_nested = dir.path().join("deep_nested_bad_arm.json");
    std::fs::write(
        &deep_nested,
        r#"{
            "payload": {
                "summary": {
                    "arms": {
                        "alt_arm": {
                            "n": 50,
                            "n_valid": 50,
                            "judge_invalid_count": 0,
                            "overall": 0.98
                        }
                    }
                }
            }
        }"#,
    )
    .unwrap();
    assert!(
        ingest_eval_json(
            &store,
            &deep_nested,
            Some("bolt_wu25_bypass_test"),
            Some(13)
        )
        .await
        .is_err(),
        "deeply nested invalid Wu 25 arm MUST fail closed"
    );
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 11. Explicit null, bool (true), and float (500.5) count fixtures MUST all fail closed!
    for (label, payload) in [
        (
            "null_inv",
            r#"{"run_id":"bolt_wu25_bypass_test","step":14,"wu25_overall":0.42,"n":500,"n_valid":500,"judge_invalid_count":null}"#,
        ),
        (
            "bool_valid",
            r#"{"run_id":"bolt_wu25_bypass_test","step":14,"wu25_overall":0.42,"n":500,"n_valid":true,"judge_invalid_count":0}"#,
        ),
        (
            "float_n",
            r#"{"run_id":"bolt_wu25_bypass_test","step":14,"wu25_overall":0.42,"n":500.5,"n_valid":500,"judge_invalid_count":0}"#,
        ),
    ] {
        let p = dir.path().join(format!("malformed_{label}.json"));
        std::fs::write(&p, payload).unwrap();
        assert!(
            ingest_eval_json(&store, &p, None, None).await.is_err(),
            "malformed count fixture '{label}' MUST fail closed"
        );
    }
    assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());

    // 12. Verify ledger JSONL files on disk are byte-for-byte unchanged after a failed snapshot bundle!
    let runs_before_bytes = std::fs::read(ledger_dir.join(RUNS_LEDGER)).unwrap();
    let ckpts_before_exists = ledger_dir.join(CHECKPOINTS_LEDGER).exists();
    assert!(ingest_nebius_snapshot(&store, &atomic_fail).await.is_err());
    assert_eq!(
        std::fs::read(ledger_dir.join(RUNS_LEDGER)).unwrap(),
        runs_before_bytes,
        "ledger/runs.jsonl on disk MUST remain byte-for-byte unchanged after failed snapshot bundle"
    );
    assert_eq!(
        ledger_dir.join(CHECKPOINTS_LEDGER).exists(),
        ckpts_before_exists,
        "ledger/checkpoints.jsonl on disk MUST NOT be created/modified after failed snapshot bundle"
    );
}

#[tokio::test]
async fn per_model_partition_db_cli_and_leaderboard_export() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_trial-db");
    let dir = tempdir().unwrap();
    let db_root = dir.path().join("db");
    let ledger_root = dir.path().join("ledger");

    // Copy all 3 canonical per-model partitions into a scratch ledger root.
    for (slug, _) in MODEL_PARTITIONS {
        let src = repo_partition_dir(slug);
        let dst = ledger_root.join(slug);
        std::fs::create_dir_all(&dst).unwrap();
        for fname in [
            RUNS_LEDGER,
            CHECKPOINTS_LEDGER,
            FAILURE_TRACES_LEDGER,
            RETIRED_HYPOTHESES_LEDGER,
        ] {
            std::fs::copy(src.join(fname), dst.join(fname)).unwrap();
        }
    }

    // 1. `trial-db rebuild` materializes all 3 isolated per-model MongrelDB databases.
    let rebuild = Command::new(bin)
        .args([
            "--db-dir",
            db_root.to_str().unwrap(),
            "--ledger-dir",
            ledger_root.to_str().unwrap(),
            "rebuild",
        ])
        .output()
        .unwrap();
    assert!(
        rebuild.status.success(),
        "partitioned rebuild failed: {}",
        String::from_utf8_lossy(&rebuild.stderr)
    );
    for (slug, _) in MODEL_PARTITIONS {
        assert!(
            db_root.join(slug).join("_meta").is_dir(),
            "missing MongrelDB _meta for partition {slug}"
        );
    }

    // 2. `--model bolt|qwen4|cascade3` AND `--db db/<slug>` isolate SQL queries strictly by family.
    for (slug, fam) in MODEL_PARTITIONS {
        let sql_by_model = Command::new(bin)
            .args([
                "--db-dir",
                db_root.to_str().unwrap(),
                "--ledger-dir",
                ledger_root.to_str().unwrap(),
                "--model",
                slug,
                "sql",
                "SELECT DISTINCT model_family FROM runs",
                "--format",
                "json",
            ])
            .output()
            .unwrap();
        assert!(
            sql_by_model.status.success(),
            "sql --model {slug} failed: {}",
            String::from_utf8_lossy(&sql_by_model.stderr)
        );
        let rows: Vec<serde_json::Value> = serde_json::from_slice(&sql_by_model.stdout).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["model_family"].as_str(), Some(*fam));

        let sql_by_db = Command::new(bin)
            .args([
                "--db",
                db_root.join(slug).to_str().unwrap(),
                "--ledger-dir",
                ledger_root.to_str().unwrap(),
                "sql",
                "SELECT COUNT(*) AS n FROM checkpoints",
                "--format",
                "json",
            ])
            .output()
            .unwrap();
        assert!(
            sql_by_db.status.success(),
            "sql --db db/{slug} failed: {}",
            String::from_utf8_lossy(&sql_by_db.stderr)
        );
        let cnt_rows: Vec<serde_json::Value> = serde_json::from_slice(&sql_by_db.stdout).unwrap();
        assert!(cnt_rows[0]["n"].as_i64().unwrap() >= 8);
    }

    // 3. `trial-db sql` without `--model` or `--db db/<slug>` fails closed on partitioned root.
    let ambig = Command::new(bin)
        .args([
            "--db-dir",
            db_root.to_str().unwrap(),
            "--ledger-dir",
            ledger_root.to_str().unwrap(),
            "sql",
            "SELECT COUNT(*) FROM runs",
        ])
        .output()
        .unwrap();
    assert!(!ambig.status.success());

    // 4. `trial-db export` generates leaderboard.{md,csv,jsonl} inside every model ledger directory.
    let exp = Command::new(bin)
        .args([
            "--db-dir",
            db_root.to_str().unwrap(),
            "--ledger-dir",
            ledger_root.to_str().unwrap(),
            "export",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(
        exp.status.success(),
        "export failed: {}",
        String::from_utf8_lossy(&exp.stderr)
    );
    let bolt_md = std::fs::read_to_string(ledger_root.join("bolt").join("leaderboard.md")).unwrap();
    assert!(bolt_md.contains("w21_v2_text_teacher_lowfa_r64_180_ckpt90"));
    assert!(bolt_md.contains("w21_direct_mixed_kv75_text25_r16_s150_ckpt90"));
    let casc_md =
        std::fs::read_to_string(ledger_root.join("cascade3").join("leaderboard.md")).unwrap();
    assert!(casc_md.contains("cascade3_c2a_w21_antifa_v2_ckpt90"));
    let qwen_md =
        std::fs::read_to_string(ledger_root.join("qwen4").join("leaderboard.md")).unwrap();
    assert!(qwen_md.contains("qwen4_q1d_a_privfilter_antifa_ckpt20"));
    assert!(qwen_md.contains("qwen4_q1d_b_noprivkl_purece_w21_ckpt10"));
    for (slug, _) in MODEL_PARTITIONS {
        assert!(ledger_root.join(slug).join("leaderboard.csv").is_file());
        assert!(ledger_root.join(slug).join("leaderboard.jsonl").is_file());
    }
}

#[tokio::test]
async fn hyp037_blocks_fa_plus_22_and_allows_fa_5_11_17_23() {
    let dir = tempfile::tempdir().unwrap();
    let store =
        RegistryStore::open_or_create(dir.path().join("db_bolt"), repo_ledger_dir().join("bolt"))
            .await
            .unwrap();
    store.sync().unwrap();

    // 1. 5-layer `fa_plus_22` training candidate MUST be blocked by HYP-037.
    let cand_5l = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "bolt_base_frozen",
            "license_tier": "commercial_clean",
            "lora_scope": "fa_plus_22",
            "lora_r": 64,
            "lr": 4e-6,
            "steps": 100,
            "abs_cap": 0.01,
            "dataset_mix": "novel_hyp037_5l_test_mix",
            "extra_flags": {
                "scope": "fa_plus_22",
                "quantize_kv_layer_bits": "23:8,5:4,11:4,17:4,22:4"
            }
        }"#,
    )
    .unwrap();
    let rep_5l = check_candidate(&store, "bolt_e4b", &cand_5l, 0.25, 3)
        .await
        .unwrap();
    assert!(!rep_5l.passed);
    assert!(
        rep_5l
            .retired_violations
            .iter()
            .any(|v| v.hyp_id == "HYP-037"),
        "expected HYP-037 violation for fa_plus_22, got: {:?}",
        rep_5l.retired_violations
    );

    // 2. 4-layer `fa_5_11_17_23` training candidate MUST NOT trigger HYP-037.
    let cand_4l = KnobsSpec::parse_json(
        r#"{
            "stage": "stage1",
            "parent_run_id": "bolt_base_frozen",
            "license_tier": "commercial_clean",
            "lora_scope": "full_lora",
            "lora_r": 64,
            "lr": 4e-6,
            "steps": 100,
            "abs_cap": 0.01,
            "dataset_mix": "novel_hyp037_4l_champion_scope_test_mix",
            "extra_flags": {
                "scope": "fa_5_11_17_23",
                "quantize_kv_layer_bits": "23:8,5:4,11:4,17:4"
            }
        }"#,
    )
    .unwrap();
    let rep_4l = check_candidate(&store, "bolt_e4b", &cand_4l, 0.25, 3)
        .await
        .unwrap();
    assert!(
        !rep_4l
            .retired_violations
            .iter()
            .any(|v| v.hyp_id == "HYP-037"),
        "4-layer fa_5_11_17_23 must never trigger HYP-037: {:?}",
        rep_4l.retired_violations
    );
    assert!(
        rep_4l.passed,
        "novel 4-layer fa_5_11_17_23 candidate should pass check: {:?}",
        rep_4l.retired_violations
    );
}

#[tokio::test]
async fn quarantined_commercial_clean_runs_excluded_from_active_leaderboard_and_pareto() {
    let dir = tempdir().unwrap();

    // 1. Qwen4 partition: disqualified v7 & v7-parented student_v1 MUST have status="quarantined",
    //    MUST NOT appear in `## Commercial-Clean Evaluated Checkpoints` or active Pareto winners,
    //    and MUST appear ONLY under `## Disqualified / Quarantined Commercial-Clean Checkpoints`.
    let q4_db = dir.path().join("db_qwen4");
    let (q4_store, _) = RegistryStore::rebuild(&q4_db, repo_partition_dir("qwen4"))
        .await
        .unwrap();
    let lb = export_model_leaderboard(&q4_store, "qwen4_35b")
        .await
        .unwrap();
    let md = lb.render_markdown();

    let active_hdr = "## Commercial-Clean Evaluated Checkpoints";
    let disq_hdr = "## Disqualified / Quarantined Commercial-Clean Checkpoints";
    let active_start = md
        .find(active_hdr)
        .expect("active commercial-clean table present");
    let disq_start = md
        .find(disq_hdr)
        .expect("disqualified/quarantined commercial-clean table present");
    let active_section = &md[active_start..disq_start];
    let disq_section = &md[disq_start..];

    for bad_run in [
        "qwen4_stage1_text_teacher_v44bal7_v7",
        "qwen4_stage2_mhsp_v2_student_v1",
    ] {
        assert!(
            !active_section.contains(bad_run),
            "disqualified run {bad_run} must not appear in active comparison table"
        );
        assert!(
            disq_section.contains(bad_run),
            "disqualified run {bad_run} must appear in historical quarantined table"
        );
    }

    for commercial_only in [true, false] {
        let pareto = compute_pareto(&q4_store, "qwen4_35b", commercial_only, true)
            .await
            .unwrap();
        for p in &pareto.all_candidates {
            assert!(
                p.run_id != "qwen4_stage1_text_teacher_v44bal7_v7"
                    && p.run_id != "qwen4_stage2_mhsp_v2_student_v1",
                "disqualified commercial_clean run {} leaked into Pareto (commercial_only={commercial_only})",
                p.run_id
            );
        }
    }

    // 2. Cascade 3 partition: Text-RAG ckpt225 and zero-shot CHSP ckpt225_chsp MUST carry
    //    their own respective arm HP500 metrics without duplicating CHSP onto Text-RAG.
    let c3_db = dir.path().join("db_cascade3");
    let (c3_store, _) = RegistryStore::rebuild(&c3_db, repo_partition_dir("cascade3"))
        .await
        .unwrap();
    let c3_batches = c3_store
        .query_sql(
            "SELECT ckpt_id, hp500_f1, hp500_em, hp500_hit, hp500_words \
             FROM checkpoints \
             WHERE ckpt_id IN ('cascade3_stage1_text_teacher_v44bal7_v9_ckpt225', \
                               'cascade3_stage1_text_teacher_v44bal7_v9_ckpt225_chsp') \
             ORDER BY ckpt_id",
        )
        .await
        .unwrap();
    let c3_rows = batches_to_json_rows(&c3_batches).unwrap();
    assert_eq!(c3_rows.len(), 2);
    let rag = &c3_rows[0];
    let chsp = &c3_rows[1];
    assert_eq!(
        rag["ckpt_id"].as_str().unwrap(),
        "cascade3_stage1_text_teacher_v44bal7_v9_ckpt225"
    );
    assert!((rag["hp500_f1"].as_f64().unwrap() - 0.4382).abs() < 1e-4);
    assert!((rag["hp500_em"].as_f64().unwrap() - 0.292).abs() < 1e-4);
    assert!((rag["hp500_hit"].as_f64().unwrap() - 0.658).abs() < 1e-4);

    assert_eq!(
        chsp["ckpt_id"].as_str().unwrap(),
        "cascade3_stage1_text_teacher_v44bal7_v9_ckpt225_chsp"
    );
    assert!((chsp["hp500_f1"].as_f64().unwrap() - 0.4374).abs() < 1e-4);
    assert!((chsp["hp500_em"].as_f64().unwrap() - 0.290).abs() < 1e-4);
    assert!((chsp["hp500_hit"].as_f64().unwrap() - 0.668).abs() < 1e-4);
}
