use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use trial_db::analytics::{build_panel_export, compute_effects, compute_pareto};
use trial_db::dedup::{check_candidate, DEFAULT_MICROSWEEP_THRESHOLD};
use trial_db::error::{Result, TrialDbError};
use trial_db::ingest::{
    ingest_eval_json, ingest_hypotheses_json, ingest_nebius_snapshot, ingest_runs_json,
    ingest_traces_json, ingest_train_summary, IngestReport,
};
use trial_db::models::KnobsSpec;
use trial_db::store::{batches_to_json_rows, batches_to_markdown, RegistryStore};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Markdown,
    Json,
}

#[derive(Debug, Parser)]
#[command(
    name = "trial-db",
    about = "Embedded MongrelDB + DataFusion SQL experiment registry for Mindfall & MongrelKV"
)]
struct Cli {
    /// Path to the live MongrelDB database directory.
    #[arg(long, global = true, default_value = "db")]
    db_dir: PathBuf,

    /// Path to the canonical diffable JSONL seed ledger directory.
    #[arg(long, global = true, default_value = "ledger")]
    ledger_dir: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Initialize MongrelDB tables and Bitmap/FM secondary indexes in db/.
    Init,

    /// Idempotently sync ledger/*.jsonl into live MongrelDB db/ and flush .sr runs.
    Sync {
        /// Write canonical SHA-256 config_hash values back into ledger/runs.jsonl before syncing.
        #[arg(long, default_value_t = false)]
        write_hashes: bool,

        #[arg(long, value_enum, default_value = "markdown")]
        format: OutputFormat,
    },

    /// Rebuild db/ from scratch using ledger/*.jsonl and flush .sr sorted runs.
    Rebuild {
        #[arg(long, value_enum, default_value = "markdown")]
        format: OutputFormat,
    },

    /// Report live MongrelDB row counts, .sr sorted runs, WAL status, and secondary indexes.
    Stats {
        #[arg(long, value_enum, default_value = "markdown")]
        format: OutputFormat,
    },

    /// Ingest runs, training summaries, evals, failure traces, hypotheses, or snapshots.
    Ingest {
        #[arg(long)]
        run_json: Option<PathBuf>,

        #[arg(long)]
        train_summary: Option<PathBuf>,

        #[arg(long)]
        eval_json: Option<PathBuf>,

        #[arg(long)]
        trace_json: Option<PathBuf>,

        #[arg(long)]
        hypothesis_json: Option<PathBuf>,

        #[arg(long)]
        nebius_snapshot: Option<PathBuf>,

        /// Explicit run_id override for --train-summary / --eval-json.
        #[arg(long)]
        run_id: Option<String>,

        /// Explicit step override for --train-summary / --eval-json.
        #[arg(long)]
        step: Option<i64>,

        #[arg(long, value_enum, default_value = "json")]
        format: OutputFormat,
    },

    /// Mandatory pre-launch dedup, micro-sweep, and retired-hypothesis guard (fail-closed).
    Check {
        /// Model family (`bolt_e4b`, `qwen4_35b`, `cascade3_30b`).
        #[arg(long)]
        model: String,

        /// Inline JSON string or `@path/to/knobs.json`.
        #[arg(long)]
        knobs_json: String,

        /// Normalized knob-distance micro-sweep threshold (default 0.25).
        #[arg(long, default_value_t = DEFAULT_MICROSWEEP_THRESHOLD)]
        threshold: f64,

        /// Number of nearest prior runs to display.
        #[arg(long, default_value_t = 3)]
        top_k: usize,

        #[arg(long, value_enum, default_value = "markdown")]
        format: OutputFormat,
    },

    /// Compute parent -> child causal deltas grouped by changed knob(s) via DataFusion SQL.
    Effects {
        #[arg(long)]
        model: Option<String>,

        #[arg(long)]
        knob: Option<String>,

        #[arg(long, value_enum, default_value = "markdown")]
        format: OutputFormat,
    },

    /// Output the live Pareto frontier vs CleanTextRAG baseline via DataFusion SQL.
    Pareto {
        #[arg(long, default_value = "bolt_e4b")]
        model: String,

        #[arg(long, default_value_t = false)]
        commercial_only: bool,

        #[arg(long, default_value_t = false)]
        include_ungated: bool,

        #[arg(long, value_enum, default_value = "markdown")]
        format: OutputFormat,
    },

    /// Emit quantitative factor-effect, failure-cluster, anomaly & retired-rule brief for review panels.
    PanelExport {
        #[arg(long, default_value = "bolt_e4b")]
        model: String,

        #[arg(long, value_enum, default_value = "markdown")]
        format: OutputFormat,
    },

    /// Execute DataFusion SQL directly against the live MongrelDB store (read-only by default).
    Sql {
        sql: String,

        /// Allow mutating DML/DDL SQL statements (disabled by default to keep db/ in sync with ledger/*.jsonl).
        #[arg(long, default_value_t = false)]
        allow_write: bool,

        #[arg(long, value_enum, default_value = "markdown")]
        format: OutputFormat,
    },
}

fn validate_readonly_sql(sql: &str) -> Result<()> {
    // Strip single-quoted string literals and SQL comments before inspecting tokens.
    let mut cleaned = String::with_capacity(sql.len());
    let chars: Vec<char> = sql.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\'' {
            cleaned.push(' ');
            i += 1;
            while i < chars.len() {
                if chars[i] == '\'' {
                    i += 1;
                    if i < chars.len() && chars[i] == '\'' {
                        i += 1;
                        continue;
                    }
                    break;
                }
                i += 1;
            }
        } else if chars[i] == '-' && i + 1 < chars.len() && chars[i + 1] == '-' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            cleaned.push(' ');
        } else if chars[i] == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            cleaned.push(' ');
        } else {
            cleaned.push(chars[i]);
            i += 1;
        }
    }

    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        return Err(TrialDbError::Validation("SQL query cannot be empty".into()));
    }
    if trimmed.trim_end_matches(';').contains(';') {
        return Err(TrialDbError::Validation(
            "multiple SQL statements are not allowed in read-only mode (pass --allow-write if intentional)".into(),
        ));
    }

    let tokens: Vec<String> = trimmed
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|t| !t.is_empty())
        .map(|t| t.to_ascii_uppercase())
        .collect();
    let Some(first) = tokens.first().map(String::as_str) else {
        return Err(TrialDbError::Validation("SQL query cannot be empty".into()));
    };
    const ALLOWED_LEADING: &[&str] = &["SELECT", "WITH", "EXPLAIN", "SHOW", "DESCRIBE", "VALUES"];
    if !ALLOWED_LEADING.contains(&first) {
        return Err(TrialDbError::Validation(format!(
            "SQL statement starting with '{first}' is blocked in read-only mode (pass --allow-write to permit mutations)"
        )));
    }
    // Note: "REPLACE" is intentionally omitted from FORBIDDEN_MUTATING so benign
    // scalar functions like `SELECT replace(notes, 'x', 'y') FROM runs` work, while
    // `REPLACE INTO ...` is still blocked by ALLOWED_LEADING above.
    const FORBIDDEN_MUTATING: &[&str] = &[
        "INSERT", "UPDATE", "DELETE", "DROP", "ALTER", "CREATE", "TRUNCATE", "COPY", "ATTACH",
        "DETACH", "GRANT", "REVOKE", "MERGE",
    ];
    for tok in &tokens {
        if FORBIDDEN_MUTATING.contains(&tok.as_str()) {
            return Err(TrialDbError::Validation(format!(
                "mutating SQL keyword '{tok}' is blocked in read-only mode (pass --allow-write to permit mutations)"
            )));
        }
    }
    Ok(())
}

fn load_knobs_arg(arg: &str) -> Result<KnobsSpec> {
    let raw = if let Some(path) = arg.strip_prefix('@') {
        fs::read_to_string(path)?
    } else {
        arg.to_string()
    };
    KnobsSpec::parse_json(&raw)
}

async fn run_cli(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Commands::Init => {
            let store = RegistryStore::open_or_create(&cli.db_dir, &cli.ledger_dir).await?;
            let stats = store.storage_stats().await?;
            println!(
                "Initialized MongrelDB registry (tables=4, bitmap_indexes={}, fm_indexes={})",
                stats.indexes.iter().filter(|i| i.kind == "Bitmap").count(),
                stats.indexes.iter().filter(|i| i.kind == "FmIndex").count()
            );
            Ok(ExitCode::SUCCESS)
        }
        Commands::Sync {
            write_hashes,
            format,
        } => {
            let store = RegistryStore::open_or_create(&cli.db_dir, &cli.ledger_dir).await?;
            if write_hashes {
                let _ = store.canonicalize_run_ledger_hashes()?;
            }
            let stats = store.sync()?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&stats)?),
                OutputFormat::Markdown => println!(
                    "Synced MongrelDB: runs={}, checkpoints={}, failure_traces={}, retired_hypotheses={}, .sr_files={}, bitmap_idx={}, fm_idx={}",
                    stats.runs,
                    stats.checkpoints,
                    stats.failure_traces,
                    stats.retired_hypotheses,
                    stats.sorted_run_files,
                    stats.bitmap_indexes,
                    stats.fm_indexes
                ),
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Rebuild { format } => {
            let (_store, stats) = RegistryStore::rebuild(&cli.db_dir, &cli.ledger_dir).await?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&stats)?),
                OutputFormat::Markdown => println!(
                    "Rebuilt MongrelDB cleanly: runs={}, checkpoints={}, failure_traces={}, retired_hypotheses={}, .sr_files={}, bitmap_idx={}, fm_idx={}",
                    stats.runs,
                    stats.checkpoints,
                    stats.failure_traces,
                    stats.retired_hypotheses,
                    stats.sorted_run_files,
                    stats.bitmap_indexes,
                    stats.fm_indexes
                ),
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Stats { format } => {
            let store = RegistryStore::open_synced(&cli.db_dir, &cli.ledger_dir).await?;
            let stats = store.storage_stats().await?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&stats)?),
                OutputFormat::Markdown => {
                    println!("## MongrelDB Registry Storage Stats\n");
                    println!(
                        "- **Tables:** `runs={}`, `checkpoints={}`, `failure_traces={}`, `retired_hypotheses={}`",
                        stats.runs, stats.checkpoints, stats.failure_traces, stats.retired_hypotheses
                    );
                    println!(
                        "- **Engine artifacts:** `.sr` sorted run files=`{}`, WAL present=`{}`",
                        stats.sorted_run_files, stats.wal_present
                    );
                    println!("\n| Table | Index Name | Kind |\n|---|---|---|");
                    for idx in &stats.indexes {
                        println!("| `{}` | `{}` | `{}` |", idx.table, idx.name, idx.kind);
                    }
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Ingest {
            run_json,
            train_summary,
            eval_json,
            trace_json,
            hypothesis_json,
            nebius_snapshot,
            run_id,
            step,
            format,
        } => {
            if run_json.is_none()
                && train_summary.is_none()
                && eval_json.is_none()
                && trace_json.is_none()
                && hypothesis_json.is_none()
                && nebius_snapshot.is_none()
            {
                return Err(TrialDbError::Validation(
                    "ingest requires at least one of --run-json, --train-summary, --eval-json, --trace-json, --hypothesis-json, or --nebius-snapshot".into(),
                ));
            }
            let store = RegistryStore::open_for_write(&cli.db_dir, &cli.ledger_dir).await?;
            let mut report = IngestReport::default();

            if let Some(path) = run_json {
                report.runs_upserted += ingest_runs_json(&store, &path)?;
            }
            if let Some(path) = train_summary {
                ingest_train_summary(&store, &path, run_id.as_deref(), step).await?;
                report.checkpoints_upserted += 1;
            }
            if let Some(path) = eval_json {
                ingest_eval_json(&store, &path, run_id.as_deref(), step).await?;
                report.checkpoints_upserted += 1;
            }
            if let Some(path) = trace_json {
                report.failure_traces_upserted += ingest_traces_json(&store, &path)?;
            }
            if let Some(path) = hypothesis_json {
                report.retired_hypotheses_upserted += ingest_hypotheses_json(&store, &path)?;
            }
            if let Some(path) = nebius_snapshot {
                let sub = ingest_nebius_snapshot(&store, &path).await?;
                report.runs_upserted += sub.runs_upserted;
                report.checkpoints_upserted += sub.checkpoints_upserted;
                report.failure_traces_upserted += sub.failure_traces_upserted;
                report.retired_hypotheses_upserted += sub.retired_hypotheses_upserted;
            }

            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&report)?),
                OutputFormat::Markdown => println!(
                    "Ingested: runs={}, checkpoints={}, failure_traces={}, retired_hypotheses={}",
                    report.runs_upserted,
                    report.checkpoints_upserted,
                    report.failure_traces_upserted,
                    report.retired_hypotheses_upserted
                ),
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Check {
            model,
            knobs_json,
            threshold,
            top_k,
            format,
        } => {
            let store = RegistryStore::open_synced(&cli.db_dir, &cli.ledger_dir).await?;
            let knobs = load_knobs_arg(&knobs_json)?;
            let report = check_candidate(&store, &model, &knobs, threshold, top_k).await?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&report)?),
                OutputFormat::Markdown => print!("{}", report.render_markdown()),
            }
            if report.passed {
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::from(2))
            }
        }
        Commands::Effects {
            model,
            knob,
            format,
        } => {
            let store = RegistryStore::open_synced(&cli.db_dir, &cli.ledger_dir).await?;
            let report = compute_effects(&store, model.as_deref(), knob.as_deref()).await?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&report)?),
                OutputFormat::Markdown => print!("{}", report.render_markdown()),
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Pareto {
            model,
            commercial_only,
            include_ungated,
            format,
        } => {
            let store = RegistryStore::open_synced(&cli.db_dir, &cli.ledger_dir).await?;
            let report = compute_pareto(&store, &model, commercial_only, include_ungated).await?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&report)?),
                OutputFormat::Markdown => print!("{}", report.render_markdown()),
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::PanelExport { model, format } => {
            let store = RegistryStore::open_synced(&cli.db_dir, &cli.ledger_dir).await?;
            let report = build_panel_export(&store, &model).await?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&report)?),
                OutputFormat::Markdown => print!("{}", report.render_markdown()),
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Sql {
            sql,
            allow_write,
            format,
        } => {
            if !allow_write {
                validate_readonly_sql(&sql)?;
            }
            let store = RegistryStore::open_synced(&cli.db_dir, &cli.ledger_dir).await?;
            if allow_write {
                store.invalidate_ledger_sync_digest();
            }
            let batches = store.query_sql(&sql).await?;
            match format {
                OutputFormat::Json => {
                    let rows = batches_to_json_rows(&batches)?;
                    println!("{}", serde_json::to_string_pretty(&rows)?);
                }
                OutputFormat::Markdown => print!("{}", batches_to_markdown(&batches)),
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match run_cli(cli).await {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
