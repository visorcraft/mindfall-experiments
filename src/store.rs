use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use arrow::array::{Array, BooleanArray, Float64Array, Int64Array, StringArray};
use arrow::datatypes::DataType;
use arrow::record_batch::RecordBatch;
use mongreldb_core::schema::IndexKind;
use mongreldb_core::{Database, UpsertAction, Value};
use mongreldb_query::MongrelSession;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{Result, TrialDbError};
use crate::models::{
    hex_encode, model_family_slug, parse_model_family_alias, validate_commercial_provenance,
    CheckpointRecord, FailureTraceRecord, RetiredHypothesisRecord, RunRecord, MODEL_PARTITIONS,
};
use crate::schema::{ensure_schema, ALL_TABLES};

pub const RUNS_LEDGER: &str = "runs.jsonl";
pub const CHECKPOINTS_LEDGER: &str = "checkpoints.jsonl";
pub const FAILURE_TRACES_LEDGER: &str = "failure_traces.jsonl";
pub const RETIRED_HYPOTHESES_LEDGER: &str = "retired_hypotheses.jsonl";
const LEDGER_SYNC_DIGEST_FILE: &str = ".ledger_sync_sha256";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStats {
    pub runs: usize,
    pub checkpoints: usize,
    pub failure_traces: usize,
    pub retired_hypotheses: usize,
    pub sorted_run_files: usize,
    pub bitmap_indexes: usize,
    pub fm_indexes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexInventoryItem {
    pub table: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageStats {
    pub db_dir: String,
    pub runs: usize,
    pub checkpoints: usize,
    pub failure_traces: usize,
    pub retired_hypotheses: usize,
    pub sorted_run_files: usize,
    pub wal_present: bool,
    pub indexes: Vec<IndexInventoryItem>,
}

/// Embedded MongrelDB + DataFusion SQL experiment registry backed by canonical
/// diffable JSONL ledgers (`ledger/*.jsonl`) and live MongrelDB storage (`db/`).
pub struct RegistryStore {
    db_dir: PathBuf,
    ledger_dir: PathBuf,
    db: Arc<Database>,
    session: MongrelSession,
}

#[derive(Debug, Clone, Default)]
pub struct StagedBatch {
    pub runs: Vec<RunRecord>,
    pub checkpoints: Vec<CheckpointRecord>,
    pub failure_traces: Vec<FailureTraceRecord>,
    pub retired_hypotheses: Vec<RetiredHypothesisRecord>,
}

impl RegistryStore {
    /// Open an existing MongrelDB directory or create a new one, ensuring all
    /// tables and secondary indexes (Bitmap + FM-index) exist.
    pub async fn open_or_create(
        db_dir: impl AsRef<Path>,
        ledger_dir: impl AsRef<Path>,
    ) -> Result<Self> {
        let db_dir = db_dir.as_ref().to_path_buf();
        let ledger_dir = ledger_dir.as_ref().to_path_buf();
        fs::create_dir_all(&ledger_dir)?;

        let db = if db_dir.join("_meta").exists() {
            Arc::new(Database::open(&db_dir)?)
        } else {
            fs::create_dir_all(&db_dir)?;
            Arc::new(Database::create(&db_dir)?)
        };
        let session = MongrelSession::open(Arc::clone(&db))?;
        ensure_schema(&db, &session).await?;

        Ok(Self {
            db_dir,
            ledger_dir,
            db,
            session,
        })
    }

    /// Open an existing MongrelDB directory ensuring it is synchronized with
    /// `ledger/*.jsonl`. On a fresh clone (where `db/` is absent) or whenever
    /// `ledger/*.jsonl` has changed since the last sync, automatically validates
    /// and syncs `ledger/*.jsonl` -> `db/` so read/guard commands (`check`,
    /// `effects`, `pareto`, `panel-export`, `sql`) NEVER fail open on an empty
    /// or stale database!
    pub async fn open_synced(
        db_dir: impl AsRef<Path>,
        ledger_dir: impl AsRef<Path>,
    ) -> Result<Self> {
        let db_dir = db_dir.as_ref().to_path_buf();
        let ledger_dir = ledger_dir.as_ref().to_path_buf();
        let db_exists = db_dir.join("_meta").is_dir();
        let all_ledgers_exist = all_required_ledgers_exist(&ledger_dir);
        let any_ledgers_exist = any_required_ledger_exists(&ledger_dir);

        if any_ledgers_exist && !all_ledgers_exist {
            return Err(TrialDbError::Validation(format!(
                "incomplete canonical ledger in '{}': one or more required ledger/*.jsonl files are missing (refusing to serve potentially stale or partial data)",
                ledger_dir.display()
            )));
        }
        if !db_exists && !all_ledgers_exist {
            return Err(TrialDbError::Validation(format!(
                "no initialized MongrelDB at '{}' and required ledger/*.jsonl files are missing in '{}'; run 'trial-db init' or provide canonical ledgers",
                db_dir.display(),
                ledger_dir.display()
            )));
        }

        let store = Self::open_or_create(&db_dir, &ledger_dir).await?;
        if all_ledgers_exist {
            let expected_digest = compute_ledger_digest(&ledger_dir)?;
            let recorded_digest = fs::read_to_string(db_dir.join(LEDGER_SYNC_DIGEST_FILE)).ok();
            let needs_sync = !db_exists
                || recorded_digest.as_deref().map(str::trim) != Some(expected_digest.as_str());
            if needs_sync {
                store.sync()?;
            }
        }
        Ok(store)
    }

    /// Open a MongrelDB store for write/ingest commands (`trial-db ingest`):
    /// - When all 4 canonical `ledger/*.jsonl` files exist, guarantees `db/` is
    ///   synced first (`open_synced`).
    /// - When only a partial subset of `ledger/*.jsonl` exists, ALWAYS fails closed
    ///   (regardless of whether `db/_meta` exists).
    /// - When `ledger_dir` is a brand-new empty directory (0 ledger files),
    ///   initializes all 4 empty ledger files + `db/` atomically.
    pub async fn open_for_write(
        db_dir: impl AsRef<Path>,
        ledger_dir: impl AsRef<Path>,
    ) -> Result<Self> {
        let db_dir = db_dir.as_ref();
        let ledger_dir = ledger_dir.as_ref();
        if all_required_ledgers_exist(ledger_dir) {
            return Self::open_synced(db_dir, ledger_dir).await;
        }
        if any_required_ledger_exists(ledger_dir) {
            return Err(TrialDbError::Validation(format!(
                "incomplete canonical ledger in '{}': one or more required ledger/*.jsonl files are missing",
                ledger_dir.display()
            )));
        }
        fs::create_dir_all(ledger_dir)?;
        for name in [
            RUNS_LEDGER,
            CHECKPOINTS_LEDGER,
            FAILURE_TRACES_LEDGER,
            RETIRED_HYPOTHESES_LEDGER,
        ] {
            let p = ledger_dir.join(name);
            if !p.exists() {
                fs::write(&p, "")?;
            }
        }
        let store = Self::open_or_create(db_dir, ledger_dir).await?;
        store.sync()?;
        Ok(store)
    }

    /// Destroy and cleanly rebuild the live MongrelDB `db/` from `ledger/*.jsonl`,
    /// validating the ENTIRE ledger BEFORE deleting `db/` so a malformed or
    /// missing ledger can never wipe a working database.
    pub async fn rebuild(
        db_dir: impl AsRef<Path>,
        ledger_dir: impl AsRef<Path>,
    ) -> Result<(Self, SyncStats)> {
        let db_dir = db_dir.as_ref().to_path_buf();
        let ledger_dir = ledger_dir.as_ref().to_path_buf();
        validate_safe_db_dir(&db_dir, &ledger_dir)?;
        let validated = load_and_validate_all_ledgers(&ledger_dir)?;
        if db_dir.exists() {
            fs::remove_dir_all(&db_dir)?;
        }
        fs::create_dir_all(&db_dir)?;
        let store = Self::open_or_create(&db_dir, &ledger_dir).await?;
        let stats = store.apply_validated_ledgers(&validated)?;
        Ok((store, stats))
    }

    pub fn db(&self) -> &Arc<Database> {
        &self.db
    }

    pub fn session(&self) -> &MongrelSession {
        &self.session
    }

    pub fn db_dir(&self) -> &Path {
        &self.db_dir
    }

    pub fn ledger_dir(&self) -> &Path {
        &self.ledger_dir
    }

    /// Execute arbitrary DataFusion SQL directly against the live MongrelDB store.
    pub async fn query_sql(&self, sql: &str) -> Result<Vec<RecordBatch>> {
        let batches = self.session.run(sql).await?;
        Ok(batches)
    }

    /// Idempotently synchronize `ledger/*.jsonl` into the live MongrelDB store
    /// inside an atomic transaction, then flush all 4 tables to `.sr` sorted runs.
    /// Fails closed if any of the 4 required ledger files is missing or invalid.
    pub fn sync(&self) -> Result<SyncStats> {
        let validated = load_and_validate_all_ledgers(&self.ledger_dir)?;
        self.apply_validated_ledgers(&validated)
    }

    fn apply_validated_ledgers(&self, validated: &ValidatedLedgers) -> Result<SyncStats> {
        let run_rows: Vec<Vec<(u16, Value)>> = validated.runs.iter().map(run_to_cells).collect();
        let ckpt_rows: Vec<Vec<(u16, Value)>> = validated
            .checkpoints
            .iter()
            .map(checkpoint_to_cells)
            .collect();
        let trace_rows: Vec<Vec<(u16, Value)>> = validated
            .failure_traces
            .iter()
            .map(failure_trace_to_cells)
            .collect();
        let hyp_rows: Vec<Vec<(u16, Value)>> = validated
            .retired_hypotheses
            .iter()
            .map(retired_hypothesis_to_cells)
            .collect();

        self.invalidate_ledger_sync_digest();
        self.db.transaction(|txn| {
            txn.truncate("runs")?;
            txn.truncate("checkpoints")?;
            txn.truncate("failure_traces")?;
            txn.truncate("retired_hypotheses")?;
            if !run_rows.is_empty() {
                txn.put_batch("runs", run_rows.clone())?;
            }
            if !ckpt_rows.is_empty() {
                txn.put_batch("checkpoints", ckpt_rows.clone())?;
            }
            if !trace_rows.is_empty() {
                txn.put_batch("failure_traces", trace_rows.clone())?;
            }
            if !hyp_rows.is_empty() {
                txn.put_batch("retired_hypotheses", hyp_rows.clone())?;
            }
            Ok(())
        })?;

        self.flush_all_tables()?;
        // Stamp the exact digest of the validated bytes applied above (zero post-apply TOCTOU).
        fs::write(
            self.db_dir.join(LEDGER_SYNC_DIGEST_FILE),
            format!("{}\n", validated.ledger_digest),
        )?;

        let inv = self.index_inventory()?;
        let bitmap_indexes = inv.iter().filter(|i| i.kind == "Bitmap").count();
        let fm_indexes = inv.iter().filter(|i| i.kind == "FmIndex").count();
        let sorted_run_files = count_sorted_run_files(&self.db_dir);

        Ok(SyncStats {
            runs: validated.runs.len(),
            checkpoints: validated.checkpoints.len(),
            failure_traces: validated.failure_traces.len(),
            retired_hypotheses: validated.retired_hypotheses.len(),
            sorted_run_files,
            bitmap_indexes,
            fm_indexes,
        })
    }

    fn is_db_synced_with_ledgers(&self) -> Result<bool> {
        if !all_required_ledgers_exist(&self.ledger_dir) {
            return Ok(false);
        }
        let expected = compute_ledger_digest(&self.ledger_dir)?;
        let recorded = fs::read_to_string(self.db_dir.join(LEDGER_SYNC_DIGEST_FILE)).ok();
        Ok(recorded.as_deref().map(str::trim) == Some(expected.as_str()))
    }

    fn write_ledger_sync_digest(&self) -> Result<()> {
        if all_required_ledgers_exist(&self.ledger_dir) {
            let digest = compute_ledger_digest(&self.ledger_dir)?;
            fs::write(
                self.db_dir.join(LEDGER_SYNC_DIGEST_FILE),
                format!("{digest}\n"),
            )?;
        }
        Ok(())
    }

    /// Remove `db/.ledger_sync_sha256` so the next `open_synced` will re-verify
    /// and re-sync from canonical `ledger/*.jsonl`. Called before mutations and
    /// whenever `trial-db sql --allow-write` executes.
    pub fn invalidate_ledger_sync_digest(&self) {
        let digest_path = self.db_dir.join(LEDGER_SYNC_DIGEST_FILE);
        if digest_path.exists() {
            let _ = fs::remove_file(digest_path);
        }
    }

    fn update_ledger_sync_digest_if_synced(&self, was_in_sync: bool) -> Result<()> {
        if was_in_sync {
            self.write_ledger_sync_digest()?;
        } else {
            self.invalidate_ledger_sync_digest();
        }
        Ok(())
    }

    /// Recompute and write canonical SHA-256 `config_hash` values back to
    /// `ledger/runs.jsonl` atomically. Returns the number of rows updated.
    pub fn canonicalize_run_ledger_hashes(&self) -> Result<usize> {
        let path = self.ledger_dir.join(RUNS_LEDGER);
        let mut runs: Vec<RunRecord> = read_jsonl(&path)?;
        let mut updated = 0usize;
        for r in &mut runs {
            let expected = r.compute_config_hash();
            if r.config_hash != expected {
                r.config_hash = expected;
                updated += 1;
            }
            r.validate()?;
        }
        if updated > 0 {
            write_jsonl_atomic(&path, &runs)?;
        }
        Ok(updated)
    }

    /// Flush all 4 tables from the Bε-tree memtable into immutable `.sr` sorted runs.
    pub fn flush_all_tables(&self) -> Result<()> {
        for (table, _) in ALL_TABLES {
            let _ = self.db.flush_table(table)?;
        }
        Ok(())
    }

    /// Atomically validate and commit an entire staged batch into MongrelDB and
    /// canonical `ledger/*.jsonl`.
    ///
    /// Durability & rollback invariant:
    /// - All staged `.tmp` ledger files are written and `sync_all()`ed, then renamed
    ///   BEFORE `self.db.transaction()` commits.
    /// - If validation, staging, any `fs::rename`, or a confirmed-abort failure from
    ///   `self.db.transaction()` occurs (0 WAL-committed DB writes), all renamed
    ///   ledgers are restored from pre-commit snapshots (propagating any rollback or
    ///   temp-cleanup error).
    /// - If `self.db.transaction()` returns `Ok(())`, `MongrelError::DurableCommit`,
    ///   or `MongrelError::CommitOutcomeUnknown`, the WAL publication already succeeded
    ///   or has indeterminate durability — canonical ledgers are NEVER rolled back
    ///   (preventing split-brain), `.ledger_sync_sha256` stays invalidated, and any
    ///   post-commit `flush_table()` or durable/indeterminate error is returned directly.
    pub fn commit_batch(&self, batch: StagedBatch) -> Result<()> {
        self.commit_batch_with_hooks(
            batch,
            |src, dst| fs::rename(src, dst),
            |db, table| {
                let _ = db.flush_table(table)?;
                Ok(())
            },
        )
    }

    fn commit_batch_with_hooks<FR, FF>(
        &self,
        mut batch: StagedBatch,
        mut rename_fn: FR,
        mut flush_fn: FF,
    ) -> Result<()>
    where
        FR: FnMut(&Path, &Path) -> std::io::Result<()>,
        FF: FnMut(&Database, &str) -> Result<()>,
    {
        if batch.runs.is_empty()
            && batch.checkpoints.is_empty()
            && batch.failure_traces.is_empty()
            && batch.retired_hypotheses.is_empty()
        {
            return Ok(());
        }

        // Phase 1: Validate every staged record and overlay onto current ledgers in memory.
        for r in &mut batch.runs {
            r.validate()?;
            r.ensure_config_hash();
            r.validate()?;
        }
        for c in &batch.checkpoints {
            c.validate()?;
        }
        for t in &batch.failure_traces {
            t.validate()?;
        }
        for h in &batch.retired_hypotheses {
            h.validate()?;
        }

        let was_in_sync = self.is_db_synced_with_ledgers()?;
        let runs_path = self.ledger_dir.join(RUNS_LEDGER);
        let ckpts_path = self.ledger_dir.join(CHECKPOINTS_LEDGER);
        let traces_path = self.ledger_dir.join(FAILURE_TRACES_LEDGER);
        let hyps_path = self.ledger_dir.join(RETIRED_HYPOTHESES_LEDGER);

        let mut candidate_runs: Vec<RunRecord> = read_jsonl(&runs_path)?;
        let mut candidate_ckpts: Vec<CheckpointRecord> = read_jsonl(&ckpts_path)?;
        let mut candidate_traces: Vec<FailureTraceRecord> = read_jsonl(&traces_path)?;
        let mut candidate_hyps: Vec<RetiredHypothesisRecord> = read_jsonl(&hyps_path)?;

        for r in &batch.runs {
            upsert_vec_by_key(&mut candidate_runs, r.clone(), |x| x.run_id.as_str());
        }
        for c in &batch.checkpoints {
            if let Some(existing) = candidate_ckpts.iter().find(|x| x.ckpt_id == c.ckpt_id) {
                if existing.run_id != c.run_id || existing.step != c.step {
                    return Err(TrialDbError::Validation(format!(
                        "checkpoint '{}' belongs to (run_id='{}', step={}); refusing to overwrite with (run_id='{}', step={})",
                        c.ckpt_id, existing.run_id, existing.step, c.run_id, c.step
                    )));
                }
            }
            upsert_vec_by_key(&mut candidate_ckpts, c.clone(), |x| x.ckpt_id.as_str());
        }
        for t in &batch.failure_traces {
            upsert_vec_by_key(&mut candidate_traces, t.clone(), |x| x.trace_id.as_str());
        }
        for h in &batch.retired_hypotheses {
            upsert_vec_by_key(&mut candidate_hyps, h.clone(), |x| x.hyp_id.as_str());
        }

        validate_cross_record_integrity(&candidate_runs, &candidate_ckpts, &candidate_traces)?;

        // Phase 2: Stage and fsync ALL temporary ledger files BEFORE modifying live DB or ledgers,
        // and snapshot pre-commit ledger contents in memory so any rename/DB error rolls back cleanly.
        fs::create_dir_all(&self.ledger_dir)?;
        let mut staged_files: Vec<(PathBuf, PathBuf, Option<Vec<u8>>)> = Vec::new();
        let stage_res: Result<()> = (|| {
            if !batch.runs.is_empty() {
                staged_files.push(stage_jsonl_tmp(&runs_path, &candidate_runs)?);
            }
            if !batch.checkpoints.is_empty() {
                staged_files.push(stage_jsonl_tmp(&ckpts_path, &candidate_ckpts)?);
            }
            if !batch.failure_traces.is_empty() {
                staged_files.push(stage_jsonl_tmp(&traces_path, &candidate_traces)?);
            }
            if !batch.retired_hypotheses.is_empty() {
                staged_files.push(stage_jsonl_tmp(&hyps_path, &candidate_hyps)?);
            }
            Ok(())
        })();
        if let Err(e) = stage_res {
            let mut cleanup_errs = Vec::new();
            for (_, tmp_path, _) in &staged_files {
                if let Err(ce) = remove_tmp_strict(tmp_path) {
                    cleanup_errs.push(ce);
                }
            }
            if cleanup_errs.is_empty() {
                return Err(e);
            }
            return Err(TrialDbError::Validation(format!(
                "staging temp ledgers failed ({e}); additionally temp cleanup failed: {}",
                cleanup_errs.join("; ")
            )));
        }

        // Phase 3: Rename all staged ledger files BEFORE committing the DB transaction.
        // If ANY rename fails, roll back already-renamed ledger files and clean up
        // remaining temp files (propagating all errors), aborting with ZERO DB writes!
        self.invalidate_ledger_sync_digest();
        for (renamed_count, (final_path, tmp_path, _)) in staged_files.iter().enumerate() {
            if let Err(e) = rename_fn(tmp_path, final_path) {
                let mut secondary_errs = restore_ledger_snapshots(&staged_files, renamed_count);
                for (_, rem_tmp, _) in staged_files.iter().skip(renamed_count) {
                    if let Err(ce) = remove_tmp_strict(rem_tmp) {
                        secondary_errs.push(ce);
                    }
                }
                self.invalidate_ledger_sync_digest();
                if secondary_errs.is_empty() {
                    return Err(TrialDbError::Validation(format!(
                        "failed to rename ledger {} -> {}: {e}",
                        tmp_path.display(),
                        final_path.display()
                    )));
                }
                return Err(TrialDbError::Validation(format!(
                    "failed to rename ledger {} -> {} ({e}); additionally rollback/cleanup encountered errors: {}",
                    tmp_path.display(),
                    final_path.display(),
                    secondary_errs.join("; ")
                )));
            }
        }

        // Phase 4: Commit into a single MongrelDB WAL transaction.
        // Roll back renamed ledgers ONLY on confirmed-abort errors; NEVER roll back on
        // `MongrelError::DurableCommit` or `MongrelError::CommitOutcomeUnknown` where
        // WAL publication already succeeded or has indeterminate durability!
        let run_cells: Vec<_> = batch.runs.iter().map(run_to_cells).collect();
        let ckpt_cells: Vec<_> = batch.checkpoints.iter().map(checkpoint_to_cells).collect();
        let trace_cells: Vec<_> = batch
            .failure_traces
            .iter()
            .map(failure_trace_to_cells)
            .collect();
        let hyp_cells: Vec<_> = batch
            .retired_hypotheses
            .iter()
            .map(retired_hypothesis_to_cells)
            .collect();

        let txn_res: Result<()> = self
            .db
            .transaction(|txn| {
                for cells in &run_cells {
                    txn.upsert("runs", cells.clone(), UpsertAction::DoUpdate(cells.clone()))?;
                }
                for cells in &ckpt_cells {
                    txn.upsert(
                        "checkpoints",
                        cells.clone(),
                        UpsertAction::DoUpdate(cells.clone()),
                    )?;
                }
                for cells in &trace_cells {
                    txn.upsert(
                        "failure_traces",
                        cells.clone(),
                        UpsertAction::DoUpdate(cells.clone()),
                    )?;
                }
                for cells in &hyp_cells {
                    txn.upsert(
                        "retired_hypotheses",
                        cells.clone(),
                        UpsertAction::DoUpdate(cells.clone()),
                    )?;
                }
                Ok(())
            })
            .map_err(Into::into);
        if let Err(e) = txn_res {
            self.invalidate_ledger_sync_digest();
            if !should_rollback_ledgers_on_db_error(&e) {
                return Err(e);
            }
            let rollback_errs = restore_ledger_snapshots(&staged_files, staged_files.len());
            if rollback_errs.is_empty() {
                return Err(e);
            }
            return Err(TrialDbError::Validation(format!(
                "database transaction failed ({e}); additionally ledger rollback encountered errors: {}",
                rollback_errs.join("; ")
            )));
        }

        // Phase 5: WAL commit succeeded — BOTH ledgers AND MongrelDB WAL are durably committed.
        // Flush affected tables into `.sr` sorted runs; if a post-commit flush fails, return Err
        // directly WITHOUT rolling back ledgers so DB and ledgers stay 100% consistent.
        if !batch.runs.is_empty() {
            flush_fn(&self.db, "runs")?;
        }
        if !batch.checkpoints.is_empty() {
            flush_fn(&self.db, "checkpoints")?;
        }
        if !batch.failure_traces.is_empty() {
            flush_fn(&self.db, "failure_traces")?;
        }
        if !batch.retired_hypotheses.is_empty() {
            flush_fn(&self.db, "retired_hypotheses")?;
        }

        self.update_ledger_sync_digest_if_synced(was_in_sync)?;
        Ok(())
    }

    /// Upsert a run record into live MongrelDB `runs` first, then `ledger/runs.jsonl`,
    /// enforcing full cross-record FK, cycle, and transitive `commercial_clean` lineage
    /// integrity BEFORE mutating either `db/` or `ledger/runs.jsonl`.
    pub fn upsert_run(&self, mut record: RunRecord) -> Result<RunRecord> {
        // Validate supplied config_hash (if non-empty) and cli_flags_json BEFORE computing!
        record.validate()?;
        record.ensure_config_hash();
        record.validate()?;
        let was_in_sync = self.is_db_synced_with_ledgers()?;

        let runs_path = self.ledger_dir.join(RUNS_LEDGER);
        let mut candidate_runs: Vec<RunRecord> = read_jsonl(&runs_path)?;
        let existing_ckpts: Vec<CheckpointRecord> =
            read_jsonl(&self.ledger_dir.join(CHECKPOINTS_LEDGER))?;
        let existing_traces: Vec<FailureTraceRecord> =
            read_jsonl(&self.ledger_dir.join(FAILURE_TRACES_LEDGER))?;
        upsert_vec_by_key(&mut candidate_runs, record.clone(), |r| r.run_id.as_str());
        validate_cross_record_integrity(&candidate_runs, &existing_ckpts, &existing_traces)?;

        self.invalidate_ledger_sync_digest();
        let cells = run_to_cells(&record);
        self.db.transaction(|txn| {
            txn.upsert("runs", cells.clone(), UpsertAction::DoUpdate(cells.clone()))?;
            Ok(())
        })?;
        let _ = self.db.flush_table("runs")?;

        write_jsonl_atomic(&runs_path, &candidate_runs)?;
        self.update_ledger_sync_digest_if_synced(was_in_sync)?;
        Ok(record)
    }

    /// Upsert a checkpoint record into live MongrelDB first, then `ledger/checkpoints.jsonl`,
    /// enforcing immutable `(ckpt_id, run_id, step)` ownership and FK integrity BEFORE
    /// mutating `db/` or ledger.
    pub fn upsert_checkpoint(&self, record: CheckpointRecord) -> Result<CheckpointRecord> {
        record.validate()?;
        let was_in_sync = self.is_db_synced_with_ledgers()?;

        let existing_runs: Vec<RunRecord> = read_jsonl(&self.ledger_dir.join(RUNS_LEDGER))?;
        let ckpts_path = self.ledger_dir.join(CHECKPOINTS_LEDGER);
        let mut candidate_ckpts: Vec<CheckpointRecord> = read_jsonl(&ckpts_path)?;
        if let Some(existing) = candidate_ckpts.iter().find(|c| c.ckpt_id == record.ckpt_id) {
            if existing.run_id != record.run_id || existing.step != record.step {
                return Err(TrialDbError::Validation(format!(
                    "checkpoint '{}' belongs to (run_id='{}', step={}); refusing to overwrite with (run_id='{}', step={})",
                    record.ckpt_id, existing.run_id, existing.step, record.run_id, record.step
                )));
            }
        }
        upsert_vec_by_key(&mut candidate_ckpts, record.clone(), |c| c.ckpt_id.as_str());
        validate_cross_record_integrity(&existing_runs, &candidate_ckpts, &[])?;

        self.invalidate_ledger_sync_digest();
        let cells = checkpoint_to_cells(&record);
        self.db.transaction(|txn| {
            txn.upsert(
                "checkpoints",
                cells.clone(),
                UpsertAction::DoUpdate(cells.clone()),
            )?;
            Ok(())
        })?;
        let _ = self.db.flush_table("checkpoints")?;

        write_jsonl_atomic(&ckpts_path, &candidate_ckpts)?;
        self.update_ledger_sync_digest_if_synced(was_in_sync)?;
        Ok(record)
    }

    /// Upsert a failure trace into live MongrelDB first, then `ledger/failure_traces.jsonl`.
    pub fn upsert_failure_trace(&self, record: FailureTraceRecord) -> Result<FailureTraceRecord> {
        record.validate()?;
        let was_in_sync = self.is_db_synced_with_ledgers()?;

        let existing_runs: Vec<RunRecord> = read_jsonl(&self.ledger_dir.join(RUNS_LEDGER))?;
        let traces_path = self.ledger_dir.join(FAILURE_TRACES_LEDGER);
        let mut candidate_traces: Vec<FailureTraceRecord> = read_jsonl(&traces_path)?;
        upsert_vec_by_key(&mut candidate_traces, record.clone(), |t| {
            t.trace_id.as_str()
        });
        if !existing_runs.iter().any(|r| r.run_id == record.run_id) {
            return Err(TrialDbError::Validation(format!(
                "failure_trace '{}' references unknown run_id '{}' (ingest the run first)",
                record.trace_id, record.run_id
            )));
        }

        self.invalidate_ledger_sync_digest();
        let cells = failure_trace_to_cells(&record);
        self.db.transaction(|txn| {
            txn.upsert(
                "failure_traces",
                cells.clone(),
                UpsertAction::DoUpdate(cells.clone()),
            )?;
            Ok(())
        })?;
        let _ = self.db.flush_table("failure_traces")?;

        write_jsonl_atomic(&traces_path, &candidate_traces)?;
        self.update_ledger_sync_digest_if_synced(was_in_sync)?;
        Ok(record)
    }

    /// Upsert a retired hypothesis into live MongrelDB first, then `ledger/retired_hypotheses.jsonl`.
    pub fn upsert_retired_hypothesis(
        &self,
        record: RetiredHypothesisRecord,
    ) -> Result<RetiredHypothesisRecord> {
        record.validate()?;
        let was_in_sync = self.is_db_synced_with_ledgers()?;

        self.invalidate_ledger_sync_digest();
        let cells = retired_hypothesis_to_cells(&record);
        self.db.transaction(|txn| {
            txn.upsert(
                "retired_hypotheses",
                cells.clone(),
                UpsertAction::DoUpdate(cells.clone()),
            )?;
            Ok(())
        })?;
        let _ = self.db.flush_table("retired_hypotheses")?;

        let path = self.ledger_dir.join(RETIRED_HYPOTHESES_LEDGER);
        let mut records: Vec<RetiredHypothesisRecord> = read_jsonl(&path)?;
        upsert_vec_by_key(&mut records, record.clone(), |h| h.hyp_id.as_str());
        write_jsonl_atomic(&path, &records)?;
        self.update_ledger_sync_digest_if_synced(was_in_sync)?;
        Ok(record)
    }

    /// Query all runs (optionally filtered by model_family via Bitmap index) through DataFusion SQL.
    pub async fn load_runs_via_sql(&self, model_family: Option<&str>) -> Result<Vec<RunRecord>> {
        let sql = match model_family {
            Some(fam) => format!(
                "SELECT run_id, created_at, model_family, git_sha, gpu_host, stage, \
                 parent_run_id, parent_ckpt_id, license_tier, config_hash, lora_scope, lora_r, \
                 freeze_mlp_lora, merge_init, oscar, lr, steps, direct_eos, onset_ce, \
                 short_qa_eos, long_ans_anti_eos_w, long_ans_anti_eos_min_w, multihop_w, \
                 gate_kl_w, gate_kl_evid_only, brier_w, tok2m_w, priv_kl, same_rag_kl, \
                 abs_cap, dataset_mix, dataset_sha256, cli_flags_json, status, notes \
                 FROM runs WHERE model_family = '{}' ORDER BY created_at, run_id",
                sql_escape(fam)
            ),
            None => "SELECT run_id, created_at, model_family, git_sha, gpu_host, stage, \
                 parent_run_id, parent_ckpt_id, license_tier, config_hash, lora_scope, lora_r, \
                 freeze_mlp_lora, merge_init, oscar, lr, steps, direct_eos, onset_ce, \
                 short_qa_eos, long_ans_anti_eos_w, long_ans_anti_eos_min_w, multihop_w, \
                 gate_kl_w, gate_kl_evid_only, brier_w, tok2m_w, priv_kl, same_rag_kl, \
                 abs_cap, dataset_mix, dataset_sha256, cli_flags_json, status, notes \
                 FROM runs ORDER BY created_at, run_id"
                .to_string(),
        };
        let batches = self.query_sql(&sql).await?;
        let mut out = Vec::new();
        for batch in &batches {
            for row in 0..batch.num_rows() {
                out.push(RunRecord {
                    run_id: col_req_str(batch, 0, row)?,
                    created_at: col_req_str(batch, 1, row)?,
                    model_family: col_req_str(batch, 2, row)?,
                    git_sha: col_req_str(batch, 3, row)?,
                    gpu_host: col_req_str(batch, 4, row)?,
                    stage: col_req_str(batch, 5, row)?,
                    parent_run_id: col_opt_str(batch, 6, row)?,
                    parent_ckpt_id: col_opt_str(batch, 7, row)?,
                    license_tier: col_req_str(batch, 8, row)?,
                    config_hash: col_req_str(batch, 9, row)?,
                    lora_scope: col_opt_str(batch, 10, row)?,
                    lora_r: col_opt_i64(batch, 11, row)?,
                    freeze_mlp_lora: col_opt_bool(batch, 12, row)?,
                    merge_init: col_opt_bool(batch, 13, row)?,
                    oscar: col_opt_bool(batch, 14, row)?,
                    lr: col_opt_f64(batch, 15, row)?,
                    steps: col_opt_i64(batch, 16, row)?,
                    direct_eos: col_opt_f64(batch, 17, row)?,
                    onset_ce: col_opt_f64(batch, 18, row)?,
                    short_qa_eos: col_opt_f64(batch, 19, row)?,
                    long_ans_anti_eos_w: col_opt_f64(batch, 20, row)?,
                    long_ans_anti_eos_min_w: col_opt_i64(batch, 21, row)?,
                    multihop_w: col_opt_f64(batch, 22, row)?,
                    gate_kl_w: col_opt_f64(batch, 23, row)?,
                    gate_kl_evid_only: col_opt_bool(batch, 24, row)?,
                    brier_w: col_opt_f64(batch, 25, row)?,
                    tok2m_w: col_opt_f64(batch, 26, row)?,
                    priv_kl: col_opt_f64(batch, 27, row)?,
                    same_rag_kl: col_opt_f64(batch, 28, row)?,
                    abs_cap: col_opt_f64(batch, 29, row)?,
                    dataset_mix: col_opt_str(batch, 30, row)?,
                    dataset_sha256: col_opt_str(batch, 31, row)?,
                    cli_flags_json: col_opt_str(batch, 32, row)?.unwrap_or_else(|| "{}".into()),
                    status: col_opt_str(batch, 33, row)?.unwrap_or_else(|| "completed".into()),
                    notes: col_opt_str(batch, 34, row)?.unwrap_or_default(),
                });
            }
        }
        Ok(out)
    }

    /// Query all checkpoints through DataFusion SQL.
    pub async fn load_checkpoints_via_sql(&self) -> Result<Vec<CheckpointRecord>> {
        let sql = "SELECT ckpt_id, run_id, step, gencap_pass, gencap_total, s1_leaks, s1_total, \
            l120_sym, l120_ans, l120_abs, hp100_f1, hp100_em, hp100_hit, hp100_words, \
            hp500_f1, hp500_em, hp500_hit, hp500_words, wu25_overall, wu25_non_abs, \
            wu25_abs, wu25_fa, wu25_multi_session, wu25_ku, wu25_pref, wu25_ss_a, \
            wu25_ss_u, wu25_temp, multihop_applied, multihop_i_ab, brier_ins, brier_hp, \
            brier_pc, gkl, pkl, telemetry_json \
            FROM checkpoints ORDER BY run_id, step, ckpt_id";
        let batches = self.query_sql(sql).await?;
        let mut out = Vec::new();
        for batch in &batches {
            for row in 0..batch.num_rows() {
                out.push(CheckpointRecord {
                    ckpt_id: col_req_str(batch, 0, row)?,
                    run_id: col_req_str(batch, 1, row)?,
                    step: col_opt_i64(batch, 2, row)?.unwrap_or(0),
                    gencap_pass: col_opt_i64(batch, 3, row)?,
                    gencap_total: col_opt_i64(batch, 4, row)?,
                    s1_leaks: col_opt_i64(batch, 5, row)?,
                    s1_total: col_opt_i64(batch, 6, row)?,
                    l120_sym: col_opt_f64(batch, 7, row)?,
                    l120_ans: col_opt_f64(batch, 8, row)?,
                    l120_abs: col_opt_f64(batch, 9, row)?,
                    hp100_f1: col_opt_f64(batch, 10, row)?,
                    hp100_em: col_opt_f64(batch, 11, row)?,
                    hp100_hit: col_opt_f64(batch, 12, row)?,
                    hp100_words: col_opt_f64(batch, 13, row)?,
                    hp500_f1: col_opt_f64(batch, 14, row)?,
                    hp500_em: col_opt_f64(batch, 15, row)?,
                    hp500_hit: col_opt_f64(batch, 16, row)?,
                    hp500_words: col_opt_f64(batch, 17, row)?,
                    wu25_overall: col_opt_f64(batch, 18, row)?,
                    wu25_non_abs: col_opt_f64(batch, 19, row)?,
                    wu25_abs: col_opt_f64(batch, 20, row)?,
                    wu25_fa: col_opt_f64(batch, 21, row)?,
                    wu25_multi_session: col_opt_f64(batch, 22, row)?,
                    wu25_ku: col_opt_f64(batch, 23, row)?,
                    wu25_pref: col_opt_f64(batch, 24, row)?,
                    wu25_ss_a: col_opt_f64(batch, 25, row)?,
                    wu25_ss_u: col_opt_f64(batch, 26, row)?,
                    wu25_temp: col_opt_f64(batch, 27, row)?,
                    multihop_applied: col_opt_i64(batch, 28, row)?,
                    multihop_i_ab: col_opt_f64(batch, 29, row)?,
                    brier_ins: col_opt_i64(batch, 30, row)?,
                    brier_hp: col_opt_i64(batch, 31, row)?,
                    brier_pc: col_opt_i64(batch, 32, row)?,
                    gkl: col_opt_f64(batch, 33, row)?,
                    pkl: col_opt_f64(batch, 34, row)?,
                    telemetry_json: col_opt_str(batch, 35, row)?.unwrap_or_else(|| "{}".into()),
                });
            }
        }
        Ok(out)
    }

    /// Query retired hypotheses applicable to a model family (including `"all"`) via DataFusion SQL.
    pub async fn load_retired_hypotheses_via_sql(
        &self,
        model_family: Option<&str>,
    ) -> Result<Vec<RetiredHypothesisRecord>> {
        let sql = match model_family {
            Some(fam) => format!(
                "SELECT hyp_id, name, model_family, evidence_run_ids, reason, do_not_repeat_rule \
                 FROM retired_hypotheses \
                 WHERE model_family = '{}' OR model_family = 'all' \
                 ORDER BY hyp_id",
                sql_escape(fam)
            ),
            None => {
                "SELECT hyp_id, name, model_family, evidence_run_ids, reason, do_not_repeat_rule \
                 FROM retired_hypotheses ORDER BY hyp_id"
                    .to_string()
            }
        };
        let batches = self.query_sql(&sql).await?;
        let mut out = Vec::new();
        for batch in &batches {
            for row in 0..batch.num_rows() {
                out.push(RetiredHypothesisRecord {
                    hyp_id: col_req_str(batch, 0, row)?,
                    name: col_req_str(batch, 1, row)?,
                    model_family: col_req_str(batch, 2, row)?,
                    evidence_run_ids: col_opt_str(batch, 3, row)?.unwrap_or_default(),
                    reason: col_opt_str(batch, 4, row)?.unwrap_or_default(),
                    do_not_repeat_rule: col_opt_str(batch, 5, row)?.unwrap_or_default(),
                });
            }
        }
        Ok(out)
    }

    /// Inspect live MongrelDB storage stats (row counts via SQL + `.sr` sorted run count + index catalog).
    pub async fn storage_stats(&self) -> Result<StorageStats> {
        let runs = self.count_table_via_sql("runs").await?;
        let checkpoints = self.count_table_via_sql("checkpoints").await?;
        let failure_traces = self.count_table_via_sql("failure_traces").await?;
        let retired_hypotheses = self.count_table_via_sql("retired_hypotheses").await?;
        let indexes = self.index_inventory()?;
        let sorted_run_files = count_sorted_run_files(&self.db_dir);
        let wal_present = has_wal_files(&self.db_dir);

        Ok(StorageStats {
            db_dir: self
                .db_dir
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "db".into()),
            runs,
            checkpoints,
            failure_traces,
            retired_hypotheses,
            sorted_run_files,
            wal_present,
            indexes,
        })
    }

    async fn count_table_via_sql(&self, table: &str) -> Result<usize> {
        let batches = self
            .query_sql(&format!("SELECT COUNT(*) AS cnt FROM {table}"))
            .await?;
        for batch in &batches {
            if batch.num_rows() > 0 {
                return Ok(col_opt_i64(batch, 0, 0)?.unwrap_or(0) as usize);
            }
        }
        Ok(0)
    }

    pub fn index_inventory(&self) -> Result<Vec<IndexInventoryItem>> {
        let mut items = Vec::new();
        for (table, _) in ALL_TABLES {
            let handle = self.db.table(table)?;
            let guard = handle.lock();
            for idx in &guard.schema().indexes {
                let kind = match idx.kind {
                    IndexKind::Bitmap => "Bitmap",
                    IndexKind::FmIndex => "FmIndex",
                    IndexKind::LearnedRange => "LearnedRange",
                    IndexKind::Ann => "Ann",
                    IndexKind::Sparse => "Sparse",
                    IndexKind::MinHash => "MinHash",
                    IndexKind::Bm25 => "Bm25",
                };
                items.push(IndexInventoryItem {
                    table: (*table).to_string(),
                    name: idx.name.clone(),
                    kind: kind.to_string(),
                });
            }
        }
        Ok(items)
    }
}

pub fn sql_escape(s: &str) -> String {
    s.replace('\'', "''")
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let mut out = PathBuf::new();
    for comp in abs.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

fn validate_safe_db_dir(db_dir: &Path, ledger_dir: &Path) -> Result<()> {
    if db_dir.as_os_str().is_empty()
        || db_dir == Path::new("/")
        || db_dir == Path::new(".")
        || db_dir == Path::new("..")
    {
        return Err(TrialDbError::Validation(
            "refusing to rebuild unsafe root, current, parent, or empty database path".into(),
        ));
    }

    let db_norm = db_dir
        .canonicalize()
        .unwrap_or_else(|_| normalize_lexical(db_dir));
    let ledger_norm = ledger_dir
        .canonicalize()
        .unwrap_or_else(|_| normalize_lexical(ledger_dir));

    if db_norm == Path::new("/") {
        return Err(TrialDbError::Validation(
            "refusing to rebuild filesystem root".into(),
        ));
    }
    if db_norm == ledger_norm
        || ledger_norm.starts_with(&db_norm)
        || db_norm.starts_with(&ledger_norm)
    {
        return Err(TrialDbError::Validation(
            "refusing to rebuild db_dir that equals or overlaps ledger_dir".into(),
        ));
    }

    if db_dir.exists() {
        if !db_dir.is_dir() {
            return Err(TrialDbError::Validation(
                "refusing to rebuild non-directory db_dir path".into(),
            ));
        }
        if db_dir.join(".git").exists() || db_dir.join("Cargo.toml").exists() {
            return Err(TrialDbError::Validation(
                "refusing to wipe repository or crate root directory".into(),
            ));
        }
        let is_non_empty = fs::read_dir(db_dir)?.next().is_some();
        if is_non_empty && !db_dir.join("_meta").is_dir() {
            return Err(TrialDbError::Validation(
                "refusing to wipe existing non-empty directory without MongrelDB '_meta/' marker"
                    .into(),
            ));
        }
    }
    Ok(())
}

fn stage_jsonl_tmp<T: Serialize>(
    final_path: &Path,
    records: &[T],
) -> Result<(PathBuf, PathBuf, Option<Vec<u8>>)> {
    let pre_commit_snapshot = if final_path.is_file() {
        Some(fs::read(final_path)?)
    } else {
        None
    };
    let mut buf = String::new();
    for rec in records {
        buf.push_str(&serde_json::to_string(rec)?);
        buf.push('\n');
    }
    let tmp_name = format!(
        ".{}.batch.{}.tmp",
        final_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("ledger"),
        std::process::id()
    );
    let tmp_path = final_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(tmp_name);
    let write_res: std::io::Result<()> = (|| {
        use std::io::Write;
        let mut f = fs::File::create(&tmp_path)?;
        f.write_all(buf.as_bytes())?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_res {
        if let Err(rm_err) = remove_tmp_strict(&tmp_path) {
            return Err(TrialDbError::Validation(format!(
                "failed to write/sync temp ledger {} ({e}); additionally {rm_err}",
                tmp_path.display()
            )));
        }
        return Err(e.into());
    }
    Ok((final_path.to_path_buf(), tmp_path, pre_commit_snapshot))
}

/// Remove a staged `.tmp` ledger file directly (without racy `exists()` check),
/// ignoring ONLY `ErrorKind::NotFound` and propagating any other IO error.
fn remove_tmp_strict(path: &Path) -> std::result::Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!("remove temp {}: {err}", path.display())),
    }
}

/// Returns `true` ONLY when a `self.db.transaction()` error represents a confirmed
/// abort (0 WAL-committed writes). Returns `false` for `MongrelError::DurableCommit`
/// and `MongrelError::CommitOutcomeUnknown` so canonical ledgers are NEVER rolled back
/// when WAL publication already succeeded or has indeterminate durability.
fn should_rollback_ledgers_on_db_error(err: &TrialDbError) -> bool {
    !matches!(
        err,
        TrialDbError::Core(
            mongreldb_core::MongrelError::DurableCommit { .. }
                | mongreldb_core::MongrelError::CommitOutcomeUnknown { .. }
        )
    )
}

fn restore_ledger_snapshots(
    staged_files: &[(PathBuf, PathBuf, Option<Vec<u8>>)],
    count: usize,
) -> Vec<String> {
    let mut errs = Vec::new();
    for (prev_final, _, prev_bytes) in staged_files.iter().take(count) {
        match prev_bytes {
            Some(bytes) => {
                if let Err(err) = fs::write(prev_final, bytes) {
                    errs.push(format!("restore {}: {err}", prev_final.display()));
                }
            }
            None => {
                if prev_final.exists() {
                    if let Err(err) = fs::remove_file(prev_final) {
                        errs.push(format!("remove {}: {err}", prev_final.display()));
                    }
                }
            }
        }
    }
    errs
}

fn validate_unique_keys<'a>(table: &str, keys: impl Iterator<Item = &'a str>) -> Result<()> {
    let mut seen = HashSet::new();
    for k in keys {
        if !seen.insert(k) {
            return Err(TrialDbError::Validation(format!(
                "duplicate primary key '{k}' in {table} ledger"
            )));
        }
    }
    Ok(())
}

fn upsert_vec_by_key<T>(items: &mut Vec<T>, item: T, key_fn: impl Fn(&T) -> &str) {
    let key = key_fn(&item).to_string();
    if let Some(pos) = items.iter().position(|existing| key_fn(existing) == key) {
        items[pos] = item;
    } else {
        items.push(item);
    }
}

struct ValidatedLedgers {
    runs: Vec<RunRecord>,
    checkpoints: Vec<CheckpointRecord>,
    failure_traces: Vec<FailureTraceRecord>,
    retired_hypotheses: Vec<RetiredHypothesisRecord>,
    ledger_digest: String,
}

fn all_required_ledgers_exist(ledger_dir: &Path) -> bool {
    [
        RUNS_LEDGER,
        CHECKPOINTS_LEDGER,
        FAILURE_TRACES_LEDGER,
        RETIRED_HYPOTHESES_LEDGER,
    ]
    .iter()
    .all(|name| ledger_dir.join(name).is_file())
}

fn any_required_ledger_exists(ledger_dir: &Path) -> bool {
    [
        RUNS_LEDGER,
        CHECKPOINTS_LEDGER,
        FAILURE_TRACES_LEDGER,
        RETIRED_HYPOTHESES_LEDGER,
    ]
    .iter()
    .any(|name| ledger_dir.join(name).is_file())
}

fn hash_ledger_file_bytes(hasher: &mut Sha256, name: &str, bytes: &[u8]) {
    hasher.update(name.as_bytes());
    hasher.update([0u8]);
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

pub fn is_partitioned_ledger_root(ledger_root: &Path) -> bool {
    if any_required_ledger_exists(ledger_root) {
        return false;
    }
    MODEL_PARTITIONS
        .iter()
        .any(|(slug, _)| all_required_ledgers_exist(&ledger_root.join(slug)))
}

#[derive(Debug, Clone)]
pub struct PartitionTarget {
    pub model_family: Option<&'static str>,
    pub slug: Option<&'static str>,
    pub db_dir: PathBuf,
    pub ledger_dir: PathBuf,
}

fn path_tail_slug(path: &Path) -> Option<(&'static str, &'static str)> {
    let tail = path.file_name()?.to_str()?;
    for (slug, fam) in MODEL_PARTITIONS {
        if tail.eq_ignore_ascii_case(slug) {
            return Some((*slug, *fam));
        }
    }
    None
}

/// Resolve one or more `(db_dir, ledger_dir)` targets from `--db-dir`, `--ledger-dir`,
/// and optional `--model bolt|qwen4|cascade3` (or canonical family names).
///
/// Supports both:
/// - Per-model partitioned repositories (`db/{bolt,qwen4,cascade3}/` + `ledger/{bolt,qwen4,cascade3}/`)
/// - Flat single-ledger directories (used by standalone stores and unit tests).
pub fn resolve_partition_targets(
    db_root: &Path,
    ledger_root: &Path,
    model_opt: Option<&str>,
) -> Result<Vec<PartitionTarget>> {
    if let Some(m) = model_opt {
        let canonical = parse_model_family_alias(m)?;
        let slug = model_family_slug(canonical)?;
        let ledger_already_scoped = path_tail_slug(ledger_root).map(|(s, _)| s) == Some(slug);
        let db_already_scoped = path_tail_slug(db_root).map(|(s, _)| s) == Some(slug);
        let use_subdir = !ledger_already_scoped
            && (all_required_ledgers_exist(&ledger_root.join(slug))
                || is_partitioned_ledger_root(ledger_root));
        let ledger_dir = if use_subdir {
            ledger_root.join(slug)
        } else {
            ledger_root.to_path_buf()
        };
        let db_dir = if use_subdir && !db_already_scoped {
            db_root.join(slug)
        } else {
            db_root.to_path_buf()
        };
        return Ok(vec![PartitionTarget {
            model_family: Some(canonical),
            slug: Some(slug),
            db_dir,
            ledger_dir,
        }]);
    }

    if let Some((slug, canonical)) = path_tail_slug(db_root) {
        let ledger_dir = if path_tail_slug(ledger_root).map(|(s, _)| s) == Some(slug) {
            ledger_root.to_path_buf()
        } else if all_required_ledgers_exist(&ledger_root.join(slug))
            || is_partitioned_ledger_root(ledger_root)
        {
            ledger_root.join(slug)
        } else {
            ledger_root.to_path_buf()
        };
        return Ok(vec![PartitionTarget {
            model_family: Some(canonical),
            slug: Some(slug),
            db_dir: db_root.to_path_buf(),
            ledger_dir,
        }]);
    }

    if let Some((slug, canonical)) = path_tail_slug(ledger_root) {
        let db_dir = if path_tail_slug(db_root).map(|(s, _)| s) == Some(slug) {
            db_root.to_path_buf()
        } else {
            db_root.join(slug)
        };
        return Ok(vec![PartitionTarget {
            model_family: Some(canonical),
            slug: Some(slug),
            db_dir,
            ledger_dir: ledger_root.to_path_buf(),
        }]);
    }

    if is_partitioned_ledger_root(ledger_root) {
        let mut targets = Vec::new();
        for (slug, canonical) in MODEL_PARTITIONS {
            if all_required_ledgers_exist(&ledger_root.join(slug)) {
                targets.push(PartitionTarget {
                    model_family: Some(*canonical),
                    slug: Some(*slug),
                    db_dir: db_root.join(slug),
                    ledger_dir: ledger_root.join(slug),
                });
            }
        }
        return Ok(targets);
    }

    Ok(vec![PartitionTarget {
        model_family: None,
        slug: None,
        db_dir: db_root.to_path_buf(),
        ledger_dir: ledger_root.to_path_buf(),
    }])
}

fn compute_ledger_digest(ledger_dir: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    for name in [
        RUNS_LEDGER,
        CHECKPOINTS_LEDGER,
        FAILURE_TRACES_LEDGER,
        RETIRED_HYPOTHESES_LEDGER,
    ] {
        let path = ledger_dir.join(name);
        let bytes = fs::read(&path)?;
        hash_ledger_file_bytes(&mut hasher, name, &bytes);
    }
    Ok(hex_encode(&hasher.finalize()))
}

fn parse_jsonl_bytes<T: DeserializeOwned>(name: &str, bytes: &[u8]) -> Result<Vec<T>> {
    let text = std::str::from_utf8(bytes)
        .map_err(|e| TrialDbError::Validation(format!("{name} is not valid UTF-8: {e}")))?;
    let mut out = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let val: T = serde_json::from_str(trimmed).map_err(|err| {
            TrialDbError::Validation(format!("failed to parse {name} line {}: {err}", idx + 1))
        })?;
        out.push(val);
    }
    Ok(out)
}

fn read_ledger_bytes_and_parse<T: DeserializeOwned>(
    ledger_dir: &Path,
    name: &str,
    hasher: &mut Sha256,
) -> Result<Vec<T>> {
    let path = ledger_dir.join(name);
    if !path.is_file() {
        return Err(TrialDbError::Validation(format!(
            "required ledger file '{}' is missing",
            path.display()
        )));
    }
    let bytes = fs::read(&path)?;
    hash_ledger_file_bytes(hasher, name, &bytes);
    parse_jsonl_bytes(name, &bytes)
}

fn validate_cross_record_integrity(
    runs: &[RunRecord],
    checkpoints: &[CheckpointRecord],
    failure_traces: &[FailureTraceRecord],
) -> Result<()> {
    let run_map: HashMap<&str, &RunRecord> = runs.iter().map(|r| (r.run_id.as_str(), r)).collect();
    let ckpt_run_map: HashMap<&str, &str> = checkpoints
        .iter()
        .map(|c| (c.ckpt_id.as_str(), c.run_id.as_str()))
        .collect();

    for r in runs {
        if let Some(parent) = r.parent_run_id.as_deref() {
            if !run_map.contains_key(parent) {
                return Err(TrialDbError::Validation(format!(
                    "run '{}' references unknown parent_run_id '{parent}'",
                    r.run_id
                )));
            }
        }
        if let Some(pck) = r.parent_ckpt_id.as_deref() {
            match ckpt_run_map.get(pck) {
                None => {
                    return Err(TrialDbError::Validation(format!(
                        "run '{}' references unknown parent_ckpt_id '{pck}'",
                        r.run_id
                    )));
                }
                Some(owner_run) if Some(*owner_run) != r.parent_run_id.as_deref() => {
                    return Err(TrialDbError::Validation(format!(
                        "run '{}' parent_ckpt_id '{pck}' belongs to '{owner_run}', not parent_run_id '{:?}'",
                        r.run_id, r.parent_run_id
                    )));
                }
                Some(_) => {}
            }
        }

        // Cycle check for ALL runs!
        let mut visited = HashSet::new();
        visited.insert(r.run_id.as_str());
        let mut cur = r.parent_run_id.as_deref();
        while let Some(pid) = cur {
            if !visited.insert(pid) {
                return Err(TrialDbError::Validation(format!(
                    "cycle detected in parent_run_id ancestry for run '{}'",
                    r.run_id
                )));
            }
            if let Some(anc) = run_map.get(pid) {
                cur = anc.parent_run_id.as_deref();
            } else {
                break;
            }
        }

        // Single shared commercial-clean provenance validator (dataset_mix + transitive
        // parent_run_id ancestry + teacher/init adapters — 100% aligned with `trial-db check`!).
        let extra_flags = r.knobs().extra_flags;
        let comm_violations = validate_commercial_provenance(
            Some(&r.run_id),
            &r.license_tier,
            r.dataset_mix.as_deref(),
            r.parent_run_id.as_deref(),
            &extra_flags,
            &run_map,
        );
        if let Some(first) = comm_violations.into_iter().next() {
            return Err(TrialDbError::Validation(format!(
                "run '{}' violates commercial_clean provenance: {first}",
                r.run_id
            )));
        }
    }

    for c in checkpoints {
        if !run_map.contains_key(c.run_id.as_str()) {
            return Err(TrialDbError::Validation(format!(
                "checkpoint '{}' references unknown run_id '{}'",
                c.ckpt_id, c.run_id
            )));
        }
    }
    for t in failure_traces {
        if !run_map.contains_key(t.run_id.as_str()) {
            return Err(TrialDbError::Validation(format!(
                "failure trace '{}' references unknown run_id '{}'",
                t.trace_id, t.run_id
            )));
        }
    }
    Ok(())
}

fn load_and_validate_all_ledgers(ledger_dir: &Path) -> Result<ValidatedLedgers> {
    let mut hasher = Sha256::new();
    let runs: Vec<RunRecord> = read_ledger_bytes_and_parse(ledger_dir, RUNS_LEDGER, &mut hasher)?;
    let checkpoints: Vec<CheckpointRecord> =
        read_ledger_bytes_and_parse(ledger_dir, CHECKPOINTS_LEDGER, &mut hasher)?;
    let failure_traces: Vec<FailureTraceRecord> =
        read_ledger_bytes_and_parse(ledger_dir, FAILURE_TRACES_LEDGER, &mut hasher)?;
    let retired_hypotheses: Vec<RetiredHypothesisRecord> =
        read_ledger_bytes_and_parse(ledger_dir, RETIRED_HYPOTHESES_LEDGER, &mut hasher)?;
    let ledger_digest = hex_encode(&hasher.finalize());

    validate_unique_keys("runs", runs.iter().map(|r| r.run_id.as_str()))?;
    validate_unique_keys(
        "checkpoints",
        checkpoints.iter().map(|c| c.ckpt_id.as_str()),
    )?;
    validate_unique_keys(
        "failure_traces",
        failure_traces.iter().map(|t| t.trace_id.as_str()),
    )?;
    validate_unique_keys(
        "retired_hypotheses",
        retired_hypotheses.iter().map(|h| h.hyp_id.as_str()),
    )?;

    for r in &runs {
        if r.config_hash.trim().is_empty() {
            return Err(TrialDbError::Validation(format!(
                "run '{}' in ledger/runs.jsonl is missing canonical config_hash (run 'trial-db sync --write-hashes' to populate)",
                r.run_id
            )));
        }
        r.validate()?;
    }
    for c in &checkpoints {
        c.validate()?;
    }
    for t in &failure_traces {
        t.validate()?;
    }
    for h in &retired_hypotheses {
        h.validate()?;
    }
    validate_cross_record_integrity(&runs, &checkpoints, &failure_traces)?;

    Ok(ValidatedLedgers {
        runs,
        checkpoints,
        failure_traces,
        retired_hypotheses,
        ledger_digest,
    })
}

pub fn read_jsonl_required<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    if !path.is_file() {
        return Err(TrialDbError::Validation(format!(
            "required ledger file '{}' is missing",
            path.display()
        )));
    }
    read_jsonl(path)
}

pub fn read_jsonl<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut out = Vec::new();
    for (idx, line) in reader.lines().enumerate() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let val: T = serde_json::from_str(trimmed).map_err(|err| {
            TrialDbError::Validation(format!(
                "failed to parse {} line {}: {err}",
                path.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                idx + 1
            ))
        })?;
        out.push(val);
    }
    Ok(out)
}

static TMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn write_jsonl_atomic<T: Serialize>(path: &Path, rows: &[T]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let pid = std::process::id();
    let seq = TMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("ledger.jsonl");
    let tmp_path = path.with_file_name(format!(".{file_name}.tmp.{pid}.{seq}"));
    {
        let mut file = File::create(&tmp_path)?;
        for row in rows {
            let line = serde_json::to_string(row)?;
            writeln!(file, "{line}")?;
        }
        file.sync_all()?;
    }
    fs::rename(&tmp_path, path)?;
    Ok(())
}

fn count_sorted_run_files(dir: &Path) -> usize {
    fn walk(path: &Path, count: &mut usize) {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    walk(&p, count);
                } else if p.extension().is_some_and(|e| e == "sr") {
                    *count += 1;
                }
            }
        }
    }
    let mut count = 0;
    walk(dir, &mut count);
    count
}

fn has_wal_files(dir: &Path) -> bool {
    fn walk(path: &Path) -> bool {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if walk(&p) {
                        return true;
                    }
                } else if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    if name.contains("wal") {
                        return true;
                    }
                }
            }
        }
        false
    }
    walk(dir)
}

fn v_str(s: &str) -> Value {
    Value::Bytes(s.as_bytes().to_vec())
}

fn v_opt_str(s: &Option<String>) -> Value {
    match s {
        Some(v) => Value::Bytes(v.as_bytes().to_vec()),
        None => Value::Null,
    }
}

fn v_opt_i64(n: Option<i64>) -> Value {
    n.map(Value::Int64).unwrap_or(Value::Null)
}

fn v_opt_f64(x: Option<f64>) -> Value {
    x.map(Value::Float64).unwrap_or(Value::Null)
}

fn v_opt_bool(b: Option<bool>) -> Value {
    b.map(Value::Bool).unwrap_or(Value::Null)
}

fn run_to_cells(r: &RunRecord) -> Vec<(u16, Value)> {
    vec![
        (1, v_str(&r.run_id)),
        (2, v_str(&r.created_at)),
        (3, v_str(&r.model_family)),
        (4, v_str(&r.git_sha)),
        (5, v_str(&r.gpu_host)),
        (6, v_str(&r.stage)),
        (7, v_opt_str(&r.parent_run_id)),
        (8, v_opt_str(&r.parent_ckpt_id)),
        (9, v_str(&r.license_tier)),
        (10, v_str(&r.config_hash)),
        (11, v_opt_str(&r.lora_scope)),
        (12, v_opt_i64(r.lora_r)),
        (13, v_opt_bool(r.freeze_mlp_lora)),
        (14, v_opt_bool(r.merge_init)),
        (15, v_opt_bool(r.oscar)),
        (16, v_opt_f64(r.lr)),
        (17, v_opt_i64(r.steps)),
        (18, v_opt_f64(r.direct_eos)),
        (19, v_opt_f64(r.onset_ce)),
        (20, v_opt_f64(r.short_qa_eos)),
        (21, v_opt_f64(r.long_ans_anti_eos_w)),
        (22, v_opt_i64(r.long_ans_anti_eos_min_w)),
        (23, v_opt_f64(r.multihop_w)),
        (24, v_opt_f64(r.gate_kl_w)),
        (25, v_opt_bool(r.gate_kl_evid_only)),
        (26, v_opt_f64(r.brier_w)),
        (27, v_opt_f64(r.tok2m_w)),
        (28, v_opt_f64(r.priv_kl)),
        (29, v_opt_f64(r.same_rag_kl)),
        (30, v_opt_f64(r.abs_cap)),
        (31, v_opt_str(&r.dataset_mix)),
        (32, v_opt_str(&r.dataset_sha256)),
        (33, v_str(&r.cli_flags_json)),
        (34, v_str(&r.status)),
        (35, v_str(&r.notes)),
    ]
}

fn checkpoint_to_cells(c: &CheckpointRecord) -> Vec<(u16, Value)> {
    vec![
        (1, v_str(&c.ckpt_id)),
        (2, v_str(&c.run_id)),
        (3, Value::Int64(c.step)),
        (4, v_opt_i64(c.gencap_pass)),
        (5, v_opt_i64(c.gencap_total)),
        (6, v_opt_i64(c.s1_leaks)),
        (7, v_opt_i64(c.s1_total)),
        (8, v_opt_f64(c.l120_sym)),
        (9, v_opt_f64(c.l120_ans)),
        (10, v_opt_f64(c.l120_abs)),
        (11, v_opt_f64(c.hp100_f1)),
        (12, v_opt_f64(c.hp100_em)),
        (13, v_opt_f64(c.hp100_hit)),
        (14, v_opt_f64(c.hp100_words)),
        (15, v_opt_f64(c.hp500_f1)),
        (16, v_opt_f64(c.hp500_em)),
        (17, v_opt_f64(c.hp500_hit)),
        (18, v_opt_f64(c.hp500_words)),
        (19, v_opt_f64(c.wu25_overall)),
        (20, v_opt_f64(c.wu25_non_abs)),
        (21, v_opt_f64(c.wu25_abs)),
        (22, v_opt_f64(c.wu25_fa)),
        (23, v_opt_f64(c.wu25_multi_session)),
        (24, v_opt_f64(c.wu25_ku)),
        (25, v_opt_f64(c.wu25_pref)),
        (26, v_opt_f64(c.wu25_ss_a)),
        (27, v_opt_f64(c.wu25_ss_u)),
        (28, v_opt_f64(c.wu25_temp)),
        (29, v_opt_i64(c.multihop_applied)),
        (30, v_opt_f64(c.multihop_i_ab)),
        (31, v_opt_i64(c.brier_ins)),
        (32, v_opt_i64(c.brier_hp)),
        (33, v_opt_i64(c.brier_pc)),
        (34, v_opt_f64(c.gkl)),
        (35, v_opt_f64(c.pkl)),
        (36, v_str(&c.telemetry_json)),
    ]
}

fn failure_trace_to_cells(t: &FailureTraceRecord) -> Vec<(u16, Value)> {
    vec![
        (1, v_str(&t.trace_id)),
        (2, v_str(&t.run_id)),
        (3, Value::Int64(t.step)),
        (4, v_str(&t.suite)),
        (5, v_str(&t.question_id)),
        (6, v_str(&t.failure_mode)),
        (7, v_str(&t.pred_snippet)),
        (8, v_str(&t.gold)),
        (9, v_str(&t.root_cause)),
    ]
}

fn retired_hypothesis_to_cells(h: &RetiredHypothesisRecord) -> Vec<(u16, Value)> {
    vec![
        (1, v_str(&h.hyp_id)),
        (2, v_str(&h.name)),
        (3, v_str(&h.model_family)),
        (4, v_str(&h.evidence_run_ids)),
        (5, v_str(&h.reason)),
        (6, v_str(&h.do_not_repeat_rule)),
    ]
}

pub fn col_req_str(batch: &RecordBatch, col: usize, row: usize) -> Result<String> {
    col_opt_str(batch, col, row)?.ok_or_else(|| {
        TrialDbError::Arrow(format!("unexpected null string at col {col} row {row}"))
    })
}

pub fn col_opt_str(batch: &RecordBatch, col: usize, row: usize) -> Result<Option<String>> {
    let arr = batch.column(col);
    if arr.is_null(row) {
        return Ok(None);
    }
    if let Some(s) = arr.as_any().downcast_ref::<StringArray>() {
        return Ok(Some(s.value(row).to_string()));
    }
    if let Some(b) = arr.as_any().downcast_ref::<arrow::array::BinaryArray>() {
        return Ok(Some(String::from_utf8_lossy(b.value(row)).to_string()));
    }
    if let Some(s) = arr
        .as_any()
        .downcast_ref::<arrow::array::LargeStringArray>()
    {
        return Ok(Some(s.value(row).to_string()));
    }
    Err(TrialDbError::Arrow(format!(
        "col {col} has unsupported string type {:?}",
        arr.data_type()
    )))
}

pub fn col_opt_i64(batch: &RecordBatch, col: usize, row: usize) -> Result<Option<i64>> {
    let arr = batch.column(col);
    if arr.is_null(row) {
        return Ok(None);
    }
    if let Some(a) = arr.as_any().downcast_ref::<Int64Array>() {
        return Ok(Some(a.value(row)));
    }
    if let Some(a) = arr.as_any().downcast_ref::<arrow::array::UInt64Array>() {
        return Ok(Some(a.value(row) as i64));
    }
    if let Some(a) = arr.as_any().downcast_ref::<arrow::array::Int32Array>() {
        return Ok(Some(i64::from(a.value(row))));
    }
    Err(TrialDbError::Arrow(format!(
        "col {col} has unsupported int type {:?}",
        arr.data_type()
    )))
}

pub fn col_opt_f64(batch: &RecordBatch, col: usize, row: usize) -> Result<Option<f64>> {
    let arr = batch.column(col);
    if arr.is_null(row) {
        return Ok(None);
    }
    if let Some(a) = arr.as_any().downcast_ref::<Float64Array>() {
        return Ok(Some(a.value(row)));
    }
    if let Some(a) = arr.as_any().downcast_ref::<arrow::array::Float32Array>() {
        return Ok(Some(f64::from(a.value(row))));
    }
    if let Some(a) = arr.as_any().downcast_ref::<Int64Array>() {
        return Ok(Some(a.value(row) as f64));
    }
    Err(TrialDbError::Arrow(format!(
        "col {col} has unsupported float type {:?}",
        arr.data_type()
    )))
}

pub fn col_opt_bool(batch: &RecordBatch, col: usize, row: usize) -> Result<Option<bool>> {
    let arr = batch.column(col);
    if arr.is_null(row) {
        return Ok(None);
    }
    if let Some(a) = arr.as_any().downcast_ref::<BooleanArray>() {
        return Ok(Some(a.value(row)));
    }
    Err(TrialDbError::Arrow(format!(
        "col {col} has unsupported bool type {:?}",
        arr.data_type()
    )))
}

/// Convert Arrow `RecordBatch`es into JSON objects for `--format json`.
pub fn batches_to_json_rows(batches: &[RecordBatch]) -> Result<Vec<serde_json::Value>> {
    let mut rows = Vec::new();
    for batch in batches {
        let schema = batch.schema();
        for r in 0..batch.num_rows() {
            let mut map = serde_json::Map::new();
            for (c, field) in schema.fields().iter().enumerate() {
                map.insert(
                    field.name().clone(),
                    arrow_cell_to_json(batch.column(c).as_ref(), r),
                );
            }
            rows.push(serde_json::Value::Object(map));
        }
    }
    Ok(rows)
}

/// Format Arrow `RecordBatch`es as a crisp GitHub-flavored Markdown table.
pub fn batches_to_markdown(batches: &[RecordBatch]) -> String {
    let Some(first) = batches.first() else {
        return "(0 rows)\n".to_string();
    };
    let schema = first.schema();
    if schema.fields().is_empty() {
        return "(empty result)\n".to_string();
    }
    let headers: Vec<String> = schema.fields().iter().map(|f| f.name().clone()).collect();
    let mut out = String::new();
    out.push_str("| ");
    out.push_str(&headers.join(" | "));
    out.push_str(" |\n|");
    for _ in &headers {
        out.push_str("---|");
    }
    out.push('\n');

    let mut total_rows = 0usize;
    for batch in batches {
        for r in 0..batch.num_rows() {
            total_rows += 1;
            let cells: Vec<String> = (0..batch.num_columns())
                .map(|c| {
                    arrow_cell_to_display(batch.column(c).as_ref(), r)
                        .replace('|', "\\|")
                        .replace('\n', " ")
                })
                .collect();
            out.push_str("| ");
            out.push_str(&cells.join(" | "));
            out.push_str(" |\n");
        }
    }
    if total_rows == 0 {
        out.push_str("_(0 rows)_\n");
    }
    out
}

fn arrow_cell_to_json(arr: &dyn Array, row: usize) -> serde_json::Value {
    if arr.is_null(row) {
        return serde_json::Value::Null;
    }
    match arr.data_type() {
        DataType::Boolean => arr
            .as_any()
            .downcast_ref::<BooleanArray>()
            .map(|a| serde_json::Value::Bool(a.value(row)))
            .unwrap_or(serde_json::Value::Null),
        DataType::Int64 => arr
            .as_any()
            .downcast_ref::<Int64Array>()
            .map(|a| serde_json::Value::from(a.value(row)))
            .unwrap_or(serde_json::Value::Null),
        DataType::UInt64 => arr
            .as_any()
            .downcast_ref::<arrow::array::UInt64Array>()
            .map(|a| serde_json::Value::from(a.value(row)))
            .unwrap_or(serde_json::Value::Null),
        DataType::Int32 => arr
            .as_any()
            .downcast_ref::<arrow::array::Int32Array>()
            .map(|a| serde_json::Value::from(a.value(row)))
            .unwrap_or(serde_json::Value::Null),
        DataType::Float64 => arr
            .as_any()
            .downcast_ref::<Float64Array>()
            .and_then(|a| serde_json::Number::from_f64(a.value(row)).map(serde_json::Value::Number))
            .unwrap_or(serde_json::Value::Null),
        DataType::Float32 => arr
            .as_any()
            .downcast_ref::<arrow::array::Float32Array>()
            .and_then(|a| {
                serde_json::Number::from_f64(f64::from(a.value(row))).map(serde_json::Value::Number)
            })
            .unwrap_or(serde_json::Value::Null),
        DataType::Utf8 => arr
            .as_any()
            .downcast_ref::<StringArray>()
            .map(|a| serde_json::Value::String(a.value(row).to_string()))
            .unwrap_or(serde_json::Value::Null),
        DataType::LargeUtf8 => arr
            .as_any()
            .downcast_ref::<arrow::array::LargeStringArray>()
            .map(|a| serde_json::Value::String(a.value(row).to_string()))
            .unwrap_or(serde_json::Value::Null),
        DataType::Binary => arr
            .as_any()
            .downcast_ref::<arrow::array::BinaryArray>()
            .map(|a| serde_json::Value::String(String::from_utf8_lossy(a.value(row)).to_string()))
            .unwrap_or(serde_json::Value::Null),
        _ => serde_json::Value::String(arrow_cell_to_display(arr, row)),
    }
}

fn arrow_cell_to_display(arr: &dyn Array, row: usize) -> String {
    if arr.is_null(row) {
        return "NULL".to_string();
    }
    match arr.data_type() {
        DataType::Boolean => arr
            .as_any()
            .downcast_ref::<BooleanArray>()
            .map(|a| a.value(row).to_string())
            .unwrap_or_else(|| "NULL".into()),
        DataType::Int64 => arr
            .as_any()
            .downcast_ref::<Int64Array>()
            .map(|a| a.value(row).to_string())
            .unwrap_or_else(|| "NULL".into()),
        DataType::UInt64 => arr
            .as_any()
            .downcast_ref::<arrow::array::UInt64Array>()
            .map(|a| a.value(row).to_string())
            .unwrap_or_else(|| "NULL".into()),
        DataType::Float64 => arr
            .as_any()
            .downcast_ref::<Float64Array>()
            .map(|a| {
                let x = a.value(row);
                if x == 0.0 {
                    "0".to_string()
                } else if x.abs() < 1e-3 || x.abs() >= 1e5 {
                    format!("{x:.3e}")
                } else {
                    format!("{x:.4}")
                }
            })
            .unwrap_or_else(|| "NULL".into()),
        DataType::Utf8 => arr
            .as_any()
            .downcast_ref::<StringArray>()
            .map(|a| a.value(row).to_string())
            .unwrap_or_else(|| "NULL".into()),
        DataType::LargeUtf8 => arr
            .as_any()
            .downcast_ref::<arrow::array::LargeStringArray>()
            .map(|a| a.value(row).to_string())
            .unwrap_or_else(|| "NULL".into()),
        DataType::Binary => arr
            .as_any()
            .downcast_ref::<arrow::array::BinaryArray>()
            .map(|a| String::from_utf8_lossy(a.value(row)).to_string())
            .unwrap_or_else(|| "NULL".into()),
        _ => format!("{:?}", arr.data_type()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn commit_batch_rename_failure_rolls_back_ledger_and_leaves_zero_db_writes() {
        let dir = tempdir().unwrap();
        let db_dir = dir.path().join("db");
        let ledger_dir = dir.path().join("ledger");
        let store = RegistryStore::open_or_create(&db_dir, &ledger_dir)
            .await
            .unwrap();

        // Seed one initial committed run so runs.jsonl exists with known pre-commit bytes.
        let initial_run = RunRecord {
            run_id: "initial_committed_run".into(),
            created_at: "2026-12-27T13:00:00Z".into(),
            model_family: "bolt_e4b".into(),
            git_sha: "5f49feb4".into(),
            gpu_host: "h100-test".into(),
            stage: "stage1".into(),
            parent_run_id: None,
            parent_ckpt_id: None,
            license_tier: "commercial_clean".into(),
            config_hash: String::new(),
            lora_scope: None,
            lora_r: None,
            freeze_mlp_lora: None,
            merge_init: None,
            oscar: None,
            lr: Some(5e-6),
            steps: Some(10),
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
            dataset_mix: Some("initial_mix".into()),
            dataset_sha256: None,
            cli_flags_json: "{}".into(),
            status: "completed".into(),
            notes: "Pre-commit seed run".into(),
        };
        store.upsert_run(initial_run).unwrap();
        let runs_before = fs::read(ledger_dir.join(RUNS_LEDGER)).unwrap();

        // Prepare a 2-table batch (new run + new checkpoint). Let the FIRST rename
        // (runs.jsonl) genuinely succeed on disk, then fail the SECOND rename (checkpoints.jsonl)
        // by creating a real non-empty directory obstacle at checkpoints.jsonl!
        let mut failed_run = store.load_runs_via_sql(None).await.unwrap()[0].clone();
        failed_run.run_id = "should_never_commit_run".into();
        failed_run.config_hash = String::new();
        let failed_ckpt = CheckpointRecord {
            ckpt_id: "should_never_commit_run_ckpt10".into(),
            run_id: "should_never_commit_run".into(),
            step: 10,
            gencap_pass: Some(36),
            gencap_total: Some(40),
            s1_leaks: None,
            s1_total: None,
            l120_sym: Some(0.35),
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
        let batch = StagedBatch {
            runs: vec![failed_run],
            checkpoints: vec![failed_ckpt],
            failure_traces: Vec::new(),
            retired_hypotheses: Vec::new(),
        };

        let mut call_idx = 0usize;
        let err = store
            .commit_batch_with_hooks(
                batch,
                |src, dst| {
                    call_idx += 1;
                    if call_idx == 2 {
                        // Create a real non-empty directory at dst so real OS fs::rename fails!
                        fs::create_dir_all(dst)?;
                        fs::write(dst.join("blocker"), b"nonempty")?;
                    }
                    fs::rename(src, dst)
                },
                |db, table| {
                    let _ = db.flush_table(table)?;
                    Ok(())
                },
            )
            .expect_err("second rename against non-empty directory MUST fail");
        assert_eq!(
            call_idx, 2,
            "first rename (runs.jsonl) must succeed before second rename fails"
        );
        assert!(
            err.to_string().contains("checkpoints.jsonl"),
            "expected error to reference failing checkpoints.jsonl rename, got: {err}"
        );

        // 1. runs.jsonl MUST be rolled back byte-for-byte to pre-commit bytes!
        assert_eq!(
            fs::read(ledger_dir.join(RUNS_LEDGER)).unwrap(),
            runs_before,
            "runs.jsonl must be restored byte-for-byte after second rename failure"
        );
        // 2. MongrelDB MUST contain ZERO rows from the failed batch!
        let db_runs = store.load_runs_via_sql(None).await.unwrap();
        assert_eq!(db_runs.len(), 1);
        assert_eq!(db_runs[0].run_id, "initial_committed_run");
        assert!(store.load_checkpoints_via_sql().await.unwrap().is_empty());
        // 3. Zero leftover .tmp files in ledger_dir!
        let leftover_tmps: Vec<_> = fs::read_dir(&ledger_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(
            leftover_tmps.is_empty(),
            "no leftover .tmp files allowed after failed commit_batch"
        );
    }

    #[tokio::test]
    async fn commit_batch_post_commit_flush_failure_preserves_committed_db_and_ledgers() {
        let dir = tempdir().unwrap();
        let db_dir = dir.path().join("db");
        let ledger_dir = dir.path().join("ledger");
        let store = RegistryStore::open_or_create(&db_dir, &ledger_dir)
            .await
            .unwrap();

        let committed_run = RunRecord {
            run_id: "wal_committed_run".into(),
            created_at: "2026-12-27T13:10:00Z".into(),
            model_family: "bolt_e4b".into(),
            git_sha: "5f49feb4".into(),
            gpu_host: "h100-test".into(),
            stage: "stage1".into(),
            parent_run_id: None,
            parent_ckpt_id: None,
            license_tier: "commercial_clean".into(),
            config_hash: String::new(),
            lora_scope: None,
            lora_r: None,
            freeze_mlp_lora: None,
            merge_init: None,
            oscar: None,
            lr: Some(5e-6),
            steps: Some(10),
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
            dataset_mix: Some("post_commit_flush_test".into()),
            dataset_sha256: None,
            cli_flags_json: "{}".into(),
            status: "completed".into(),
            notes: "Post-commit flush error must NOT roll back committed ledgers".into(),
        };
        let batch = StagedBatch {
            runs: vec![committed_run],
            checkpoints: Vec::new(),
            failure_traces: Vec::new(),
            retired_hypotheses: Vec::new(),
        };

        let err = store
            .commit_batch_with_hooks(
                batch,
                |src, dst| fs::rename(src, dst),
                |_db, table| {
                    Err(TrialDbError::Validation(format!(
                        "simulated post-commit flush failure on {table}"
                    )))
                },
            )
            .expect_err("simulated post-commit flush failure must return Err");
        assert!(err
            .to_string()
            .contains("simulated post-commit flush failure"));

        // BOTH MongrelDB WAL and ledger/runs.jsonl MUST retain the committed run (ZERO split-brain!).
        let db_runs = store.load_runs_via_sql(None).await.unwrap();
        assert_eq!(db_runs.len(), 1);
        assert_eq!(db_runs[0].run_id, "wal_committed_run");
        let ledger_runs: Vec<RunRecord> = read_jsonl(&ledger_dir.join(RUNS_LEDGER)).unwrap();
        assert_eq!(ledger_runs.len(), 1);
        assert_eq!(ledger_runs[0].run_id, "wal_committed_run");
        assert!(
            !db_dir.join(LEDGER_SYNC_DIGEST_FILE).exists(),
            "sync marker must remain un-updated until a clean flush/sync"
        );
    }

    #[test]
    fn should_rollback_ledgers_respects_durable_and_indeterminate_mongrel_errors() {
        let durable = TrialDbError::Core(mongreldb_core::MongrelError::DurableCommit {
            epoch: 42,
            message: "post-wal callback failed".into(),
        });
        assert!(
            !should_rollback_ledgers_on_db_error(&durable),
            "DurableCommit MUST NOT trigger ledger rollback"
        );

        let unknown = TrialDbError::Core(mongreldb_core::MongrelError::CommitOutcomeUnknown {
            epoch: 43,
            message: "wal sync outcome unknown".into(),
        });
        assert!(
            !should_rollback_ledgers_on_db_error(&unknown),
            "CommitOutcomeUnknown MUST NOT trigger ledger rollback"
        );

        let confirmed_abort = TrialDbError::Core(mongreldb_core::MongrelError::Conflict(
            "write conflict".into(),
        ));
        assert!(
            should_rollback_ledgers_on_db_error(&confirmed_abort),
            "confirmed-abort MongrelError MUST trigger ledger rollback"
        );

        let validation_abort = TrialDbError::Validation("confirmed pre-commit abort".into());
        assert!(should_rollback_ledgers_on_db_error(&validation_abort));
    }
}
