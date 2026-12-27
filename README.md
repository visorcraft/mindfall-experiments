# Mindfall Experiments (`trial-db`)

An open empirical experiment registry for **Mindfall** and **MongrelKV** (`MKKV` / `MHSP` / `CHSP`) training runs, checkpoint metrics, training telemetry, diagnostic failure traces, causal `parent -> child` knob deltas, and retired hypotheses — powered by an embedded **MongrelDB** database (`mongreldb-core` + `mongreldb-query` DataFusion SQL, WAL, Bε-tree memtable, `.sr` sorted runs, MVCC, Bitmap indexes, and FM-indexes).

> **Zero SQLite. Zero DuckDB.** Every query, causal effect table, Pareto frontier, failure cluster, and pre-launch guard runs directly against embedded MongrelDB via DataFusion SQL.

## Reusable Recipes (Per-Model)

All model families follow the standardized two-stage **Stage-1 Plain-Text Teacher → Forensic Audit → Versioned Recipe → Matched Stage-2 Compressed-State Student → Full Certification** workflow documented in [Standard Champion Training Process Flow](recipes/README.md#standard-champion-training-process-flow).

See the [recipe index](recipes/README.md) and per-model recipe directories (11 permanent recipes total):
- **Nemotron-3.5-Bolt-E4B (`recipes/bolt/`):**
  - [Stage-1 `r=64` plain-text RAG teacher (`v44_balanced_v3`)](recipes/bolt/stage1_r64_text_teacher_v44bal3.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal3.json))
  - [Stage-1 `r=64` plain-text RAG teacher v2 (`v44_balanced_v3`, 8-chunk distractor padding + `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal3_v2.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal3_v2.json))
  - [Stage-1 `r=64` plain-text RAG teacher v3 (`v44_balanced_v4` + `ood288`, 8-chunk distractor padding + `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v3.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v3.json))
  - [Stage-2 student from `r=64` teacher (`v44_balanced_v3`)](recipes/bolt/stage2_student_from_r64_v44bal3.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal3.json))
  - [Stage-2 student from `r=64` teacher v3 (`v44_balanced_v4` + `ood288`, `abs_cap=0.015`, 8-chunk distractor padding)](recipes/bolt/stage2_student_from_r64_v44bal4_v3.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v3.json))
  - [Zero-teacher direct 4-layer MongrelKV student (`r=32`, KV70/text30, `v44_balanced_v3`)](recipes/bolt/direct_r32_kv70_text30_v44bal3.md) ([JSON](recipes/bolt/direct_r32_kv70_text30_v44bal3.json))
  - [Zero-teacher direct 4-layer MongrelKV student (`r=32`, KV70/text30, `v44_balanced_v4` + `ood288`)](recipes/bolt/direct_r32_kv70_text30_v44bal4.md) ([JSON](recipes/bolt/direct_r32_kv70_text30_v44bal4.json))
  - [Zero-teacher direct 5-layer MongrelKV student (`fa_plus_22`, `r=32`, KV70/text30, `v44_balanced_v3`)](recipes/bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.md) ([JSON](recipes/bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.json))
- **Cascade 3-30B-A3B (`recipes/cascade3/`):**
  - [`C2A` `CHSP v2` anti-FA v2 provenance (`ckpt90` `47.20%`)](recipes/cascade3/c2a_w21_antifa_v2.md) ([JSON](recipes/cascade3/c2a_w21_antifa_v2.json))
  - [`C2B` `CHSP v2` on `v44_balanced_v4 + multidoc_conflict_sft_v2`](recipes/cascade3/c2b_v44bal4.md) ([JSON](recipes/cascade3/c2b_v44bal4.json))
- **Qwen4-35B-A3B (`recipes/qwen4/`):**
  - [`Q1B` `MHSP K4V8/L35Q8` champion provenance (`ckpt50` `57.52%`)](recipes/qwen4/q1b_mhsp_k4v8_l35q8.md) ([JSON](recipes/qwen4/q1b_mhsp_k4v8_l35q8.json))

## Per-Model MongrelDB Databases & Leaderboards

Each model family lives in its own isolated embedded **MongrelDB** database and canonical ledger directory:

| Model Family | Database | Canonical Ledger | Leaderboard Exports | Live Counts |
|---|---|---|---|---|
| **Nemotron-3.5-Bolt-E4B** (`bolt_e4b`) | `db/bolt/` | `ledger/bolt/` | [Markdown](ledger/bolt/leaderboard.md) · [CSV](ledger/bolt/leaderboard.csv) · [JSONL](ledger/bolt/leaderboard.jsonl) | `113` runs (`3` running, `1` paused), `184` ckpts, `21` traces, `28` guards |
| **Qwen4-35B-A3B** (`qwen4_35b`) | `db/qwen4/` | `ledger/qwen4/` | [Markdown](ledger/qwen4/leaderboard.md) · [CSV](ledger/qwen4/leaderboard.csv) · [JSONL](ledger/qwen4/leaderboard.jsonl) | `10` runs (`0` running), `14` ckpts, `2` traces, `7` guards |
| **Cascade 3-30B-A3B** (`cascade3_30b`) | `db/cascade3/` | `ledger/cascade3/` | [Markdown](ledger/cascade3/leaderboard.md) · [CSV](ledger/cascade3/leaderboard.csv) · [JSONL](ledger/cascade3/leaderboard.jsonl) | `8` runs (`0` running), `10` ckpts, `14` traces, `6` guards |

## Current Registry Snapshot

- **Combined Totals Across All 3 Per-Model MongrelDB Partitions:** **`131` runs** (`3` currently running, `1` paused), **`208` checkpoints**, **`37` forensic failure traces**, **`31` unique retired hypotheses / guards (`HYP-001..HYP-031`)** — `0` UTC lineage inversions, `100%` SHA-256 canonicalized, and `0` open-repository hygiene leaks.
- **Key Empirical Findings Across Model Families:**
  - **Bolt E4B (`MKKV` 4L `fa_5_11_17_23`, `l23q8_restq4` & `W21` Stage-1 Text Teacher):**
    - **`stage1_r64_text_teacher_v44bal3_v2` (`r=64`, Text-RAG, 8-chunk distractor padding + `abs_cap=0.015`):** **`ckpt90` NEW ALL-TIME BOLT E4B RECORD `52.00%` (`260/500`, `inv=0`)** + **`_abs 66.67% (20/30)`** + **`GenCap 37/40 (92.5%)`** (`non_abs 51.06% [240/470]`, `FA 7.87%`, `ss-a 80.36%`, `ss-u 80.00%`, `ku 51.28%`, `temp 44.36%`, `multi 36.84%`); `ckpt180 = 50.40% (252/500, inv=0, _abs 60.00% [18/30], FA 9.15%)`; `ckpt45/135` & `v44bal4_v3` live.
    - **`w21_v2_text_teacher_lowfa_r64_180` (`r=64`, Text-RAG, `4/4` complete):** `ckpt90 = 51.40%` (`257/500`, `inv=0`) + `GenCap 36/40` (`non_abs 53.83%`, `FA 2.34%`, `temp 48.87%`, `ss-u 80.00%`); `ckpt45 = 51.00% (255/500, _abs 7/30, GC 36/40)`; `ckpt180 = 49.20% (246/500, GC 35/40)`; `ckpt135 = 46.20% (231/500)`.
    - **`stage1_r64_text_teacher_v44bal3` (`v44_balanced_v3`, `abs_cap=0.036`, `4/4` complete):** `ckpt180 = 48.00% (240/500)` with `_abs 76.67% (23/30)` & `GenCap 37/40 (92.5%)`; `ckpt90 = 47.60% (238/500, _abs 19/30, FA 8.94%, GC 36/40)`; `ckpt135 = 46.80% (234/500, _abs 23/30, GC 36/40)`; `ckpt45 = 45.00% (225/500, _abs 22/30, GC 36/40)`.
    - **`direct_r32_kv70_text30_v44bal3` (zero-teacher direct 4L MongrelKV, `r=32`, uniform `lr=5e-5`, `v44_balanced_v3`, full `90/120/150` cert COMPLETE):** **`ckpt150` ALL-TIME PURE 4L MONGREL-KV RECORD `47.20%` (`236/500`, `inv=0`, `+25 Qs > b5`, `_abs 60.00% [18/30]`, `FA 12.34%`, `GC 35/40`, `L120 0.1192/0.2037/0.9667`, Suite 1 `0.86/0.92` `0/600` front-gated / `arm4 1.00`, `HP500 0.2483 / RAG 0.3267`, OOD `24/25`)**; `ckpt120 = 46.80% (234/500, HP500 0.2402, OOD 24/25)`; `ckpt90 = 45.20% (226/500, HP500 0.1977, OOD 25/25 & 24/25)`. 5-layer sibling **`direct_r32_fa5_plus22_kv70_text30_v44bal3`** (`ckpt150 = 44.60% [223/500]`, `-13 Qs` vs 4L, `GC 36/40`, `L120 0.1665/0.2081/0.9833`) gave the **3rd controlled proof `4L > 5L`**.
    - **`direct_r32_kv70_text30_v44bal4` (`v44_balanced_v4` + `ood288`, `completed`):** **`ckpt150 = 46.40% (232/500, inv=0)`**, `_abs 66.67% (20/30)`, `FA 10.43%`, `ku 47.44%`, `pref 46.67%`, `GC 35/40`, and canonical **`Locked-120 = 0.2057 sym / 0.2422 ans / 0.9750 abs`** (`+72.6% sym` recovery over `v44bal3_s150`, bottleneck isolated to `swe_locked_eval 0.0541/0.0921`).
    - **`w21_direct_mixed_kv75_text25_r16_s150` (zero-teacher 4L MongrelKV, `r=16`, full `90/120/150` cert COMPLETE):** **`ckpt90 = 46.40% (232/500, inv=0)`** + **`_abs 30.00% (9/30)`** + **`GenCap 36/40`** + `L120 0.2671/0.2611/0.9750` + `HP500 0.1695 > RAG 0.1602` + `Suite 1 0/600 front-gated (0.74/0.74, arm4 1.00)` + **`Unseen OOD 25/25 (100%, 0 leaks)`**; `ckpt120 = 45.60% (228/500, FA 3.83%, GC 36/40, L120 0.2814/0.2782/0.9917, HP500 0.1908 > RAG 0.1783, OOD 25/25)`; `ckpt150 = 44.40% (222/500, _abs 10/30, GC 36/40, L120 0.3089/0.2895/0.9833, HP500 0.1982 > RAG 0.1730 p=0.003, Suite 1 0/600 front-gated, OOD 25/25)`.
    - **`champion_base_r16_150_b_kv75_text25` (`b_kv150`, full cert complete):** `45.40%` (`227/500`), `FA 5.32%`, `GC 35/40`, 12-cond Suite 1 + DiD `0/600` front-gated leaks & `arm4 1.00`, Unseen OOD PASS, canonical `Locked-120 0.1957/0.2338/0.9833`, `HP500 0.1917`, `2Wiki-500 0.1437`, `LongBench-500 0.1373`, `LoCoMo-500 0.1997`, `locked_372 0.2127/0.2196/0.9919`. 1-var `pa025` clone (`222 / 213 / 217`, `GC 35/40`) and distilled `FA4_R16` (`224/500`), `FA5_R32` (`201/500`), and `v44bal3` (`205 / 196 / 198`) confirmed zero-teacher direct training outperforms `p10b` distillation.
  - **Qwen4-35B-A3B (`MHSP K4V8/L35Q8`):** **`qwen4_q1d_a_privfilter_antifa` (`ckpt10`)** set a **new all-time Qwen4 `MHSP` record `57.80%` (`289/500`, `inv=0`)** (`+2.40pp > own Text-RAG 55.40%`, `+13 Qs > Q1D-B ckpt10`, `non_abs 55.96%`, `_abs 86.67% [26/30]`, `FA 28.72%`, `multi 40.60%`, `temp 49.62%`, `GC 34/40`), while `qwen4_q1b_clean_b10` (`ckpt50`: `57.52% = 287/499`, `GC 35/40`, **Full 12-Cond Suite 1 + DiD `0/600` front-gated leaks** `same swap 0.98` / `ood swap 0.92`, patched `lg_nat` parity `fp_vs_native_split = 0.0` bit-exact) remains the `GenCap`-gated champion. Controlled `Q1D-A` (`57.80% / 56.20%`) vs `Q1D-B` (`55.20% / 55.91%`, `FA 31.28% / 30.43%`) proved refusal-filtered `priv_kl` outperforms zero-teacher-KL at both steps while `Q1B`'s FA sits in weights + abstain prior.
  - **Cascade 3-30B-A3B (`CHSP K8V4/L5K4V8`):** **`cascade3_c2a_w21_antifa_v2` (`completed`, shipped `CHSP v2`)** achieved a **`+12.4pp` (`+62 Qs`) breakthrough at `ckpt90` = `47.20%` (`236/500`, `inv=0`)** with **`GenCap 38/40 (95.0%)`**, slashing FA from `42.55% -> 15.32%`, beating own RAG on `Locked-120` (`0.2021/0.2023/0.9583` vs `0.1871/0.2021/0.9333`), and matching full-text own RAG (`49.00% = 245/500`, `p=0.1354`, `non_abs p=0.3170`) with `-1.28pp` lower FA; `ckpt60` scored `45.40% (227/500, inv=0, _abs 22/30, FA 18.72%, GenCap 38/40, L120 0.1606/0.1940)` vs RAG `46.80%`.

---

## Architecture

- **`ledger/<model>/*.jsonl`** — Canonical, git-diffable per-model JSONL ledgers (`ledger/{bolt,qwen4,cascade3}/{runs,checkpoints,failure_traces,retired_hypotheses}.jsonl`) plus exported `leaderboard.{md,csv,jsonl}` validated by a fail-closed open-repository hygiene checker (no host IPs, no local machine paths, no tokens, failure snippets `<= 240` chars).
- **`db/<model>/`** — Isolated live embedded MongrelDB storage per model family (`db/{bolt,qwen4,cascade3}/`) materialized deterministically from `ledger/<model>/*.jsonl` via `trial-db rebuild` or `trial-db sync` (flushed into immutable `.sr` sorted runs with WAL durability). Pass `--model bolt|qwen4|cascade3` or `--db db/<model>` to target a specific partition, or omit `--model` on `rebuild`/`sync`/`stats`/`export` to operate across all 3 partitions.
- **Secondary Indexes (MongrelDB native):**
  - **Bitmap indexes (`USING bitmap`):** `runs.model_family`, `runs.license_tier`, `runs.stage`, `runs.parent_run_id`, `checkpoints.run_id`, `failure_traces.run_id`, `failure_traces.failure_mode`, `retired_hypotheses.model_family`.
  - **FM-indexes (`USING fm`):** `runs.notes`, `failure_traces.pred_snippet`, `failure_traces.root_cause`, `retired_hypotheses.reason`.

### License Tier Separation (`commercial_clean` vs `research_only_squad2`)

Every run carries an explicit `license_tier`:
- **`commercial_clean`**: 100% commercially shippable training lineage (first-party/MIT/Apache-2.0/synthetic commercial-clean packs, zero `squad_v2` / zero `CC-BY-SA-4.0`).
- **`research_only_squad2`**: Quarantined empirical ablations (e.g., Batch 8 Goldilocks & Pareto Crown sweeps) that included `rajpurkar/squad_v2` (`CC-BY-SA-4.0`). Useful for causal diagnosis and never promoted to commercial releases. Use `--commercial-only` on `trial-db pareto` or `WHERE license_tier = 'commercial_clean'` in SQL.

---

## Quickstart & Runnable Examples

Requires **Rust `>= 1.95`** (pulls published `mongreldb-core` and `mongreldb-query` `0.70.4` directly from crates.io — builds standalone with no sibling repositories required).

### 1. Build, Rebuild All 3 Per-Model MongrelDB Databases, & Export Leaderboards

```bash
cargo build --release
./target/release/trial-db rebuild            # rebuilds db/bolt/, db/qwen4/, db/cascade3/
./target/release/trial-db export             # writes ledger/{bolt,qwen4,cascade3}/leaderboard.{md,csv,jsonl}
./target/release/trial-db stats              # per-model table, .sr, WAL, and index inventory

# Target a single model family via `--model` or `--db`
./target/release/trial-db --model bolt stats
./target/release/trial-db --db db/qwen4 sql "SELECT run_id, status FROM runs ORDER BY created_at DESC"
./target/release/trial-db --model cascade3 pareto --commercial-only
```

> **Fail-closed auto-sync:** Read and guard commands (`check`, `effects`, `pareto`, `panel-export`, `sql`, `stats`) verify `db/.ledger_sync_sha256` against `ledger/*.jsonl` and automatically sync whenever `db/` is missing or stale, so a fresh clone can never fail open on an empty database.

### 2. Mandatory Pre-Launch Dedup, Micro-Sweep & Retired-Hypothesis Guard (`check`)

Fails closed (exit code `2`) if a proposed run matches an existing `config_hash`, sits within normalized knob distance `<= 0.25` of a prior run (blocking wasteful micro-sweeps), or violates any active rule in `retired_hypotheses`:

```bash
# Blocked: violates HYP-001 (squad_v2 under commercial_clean), HYP-002 (syn_tms), HYP-003 (priv_kl=6.0), HYP-004 (unscoped direct_eos)
./target/release/trial-db check --model bolt_e4b --knobs-json '{
  "stage": "stage1",
  "parent_run_id": "bolt_b6_vm6_parent",
  "license_tier": "commercial_clean",
  "priv_kl": 6.0,
  "direct_eos": 0.25,
  "dataset_mix": "v4_sft+syn_tms+squad_v2"
}'

# Cleared: genuinely novel, commercial-clean Batch 10 candidate
./target/release/trial-db check --model bolt_e4b --knobs-json '{
  "stage": "stage1",
  "parent_run_id": "bolt_b6_vm6_parent",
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
  "dataset_mix": "b10_commercial_clean_dated_2session_arith+pos_mix",
  "extra_flags": {
    "concise_losses_prose_only": true,
    "multihop_v2_body_only": true,
    "brier_ins_w": 8.0
  }
}'
```

### 3. Causal `parent -> child` Knob Effects (`effects`)

```bash
./target/release/trial-db effects --model bolt_e4b
./target/release/trial-db effects --model bolt_e4b --knob onset_ce
```

### 4. Live Pareto Frontier vs `W20_CleanTextRAG_FromBase` (`pareto`)

```bash
# Strictly commercial-clean Pareto frontier
./target/release/trial-db pareto --model bolt_e4b --commercial-only

# Full empirical frontier (including quarantined research_only_squad2 ablations)
./target/release/trial-db pareto --model bolt_e4b
./target/release/trial-db pareto --model cascade3_30b --include-ungated
```

### 5. Quantitative Review Panel Brief (`panel-export`)

```bash
./target/release/trial-db panel-export --model bolt_e4b --format markdown
./target/release/trial-db panel-export --model bolt_e4b --format json
```

### 6. Direct MongrelDB DataFusion SQL (`sql`)

`trial-db sql` is **read-only by default** (`SELECT`, `WITH`, `EXPLAIN`, `SHOW`, `DESCRIBE`, `VALUES`) so ad-hoc queries cannot desynchronize `db/` from `ledger/*.jsonl`; pass `--allow-write` explicitly if you intentionally want to run mutating SQL against a scratch `db/`.

```bash
# Bitmap-indexed filter + checkpoint join
./target/release/trial-db sql "
  SELECT r.run_id, r.license_tier, c.ckpt_id, c.l120_sym, c.hp100_f1, c.wu25_overall
  FROM runs r
  JOIN checkpoints c ON c.run_id = r.run_id
  WHERE r.model_family = 'bolt_e4b' AND r.license_tier = 'commercial_clean'
  ORDER BY c.wu25_overall DESC NULLS LAST
"

# FM-indexed substring search across diagnostic failure traces
./target/release/trial-db sql "
  SELECT trace_id, run_id, failure_mode, pred_snippet
  FROM failure_traces
  WHERE pred_snippet LIKE '%[mem:%'
  ORDER BY failure_mode, trace_id
"

# Failure mode aggregation
./target/release/trial-db sql "
  SELECT failure_mode, COUNT(*) AS n
  FROM failure_traces
  GROUP BY failure_mode
  ORDER BY n DESC
"

# Live training telemetry anomalies (negative multihop i_ab or 1:17 Brier imbalance)
./target/release/trial-db sql "
  SELECT run_id, ckpt_id, multihop_applied, multihop_i_ab, brier_ins, brier_hp
  FROM checkpoints
  WHERE multihop_i_ab < 0 OR (brier_ins IS NOT NULL AND brier_hp > 10 * brier_ins)
"
```

### 7. Ingesting New Runs, Summaries, Evals, or Snapshots (`ingest`)

```bash
./target/release/trial-db ingest --run-json run.json
./target/release/trial-db ingest --train-summary train_summary.json --run-id my_run --step 20
./target/release/trial-db ingest --eval-json eval_l120.json --run-id my_run --step 20
./target/release/trial-db ingest --nebius-snapshot imports/nebius_snapshot.json
```

---

## Lessons for New Model Families

Empirical cross-architecture laws distilled directly from our MongrelDB trial ledger when porting **MongrelKV** to new model families:

| Dimension | Gemma 4 / Bolt E4B (`MKKV`) | Qwen 4 35B-A3B (`MHSP`) | Cascade 3 30B-A3B / NemotronH (`CHSP`) |
|---|---|---|---|
| **Hybrid / Sparse Topology** | `42L`: `28` SWA + `4` sparse global KV donor layers `[5,11,17,23]` (`L23` shared by `[23,29,35,41]`) | `40L`: `30` GDN linear-attention + `10` QSA global attention `[3,7,...,39]` + Layer-1 PLE (`ple_layer_ids=[2]` 1-indexed config!) | `52L`: `23` Mamba-2 SSM + `6` pure-NoPE global attention `[5,12,19,26,33,42]` + `23` MoE |
| **RoPE Geometry** | Split-half proportional partial RoPE (`head_dim=512`, `rope_dim=128`) | Contiguous prefix partial RoPE (`head_dim=256`, `rope_dim=64`, dense->sparse QSA jump at `n_pos > 2051`) | Pure NoPE (`rope_dim=0`, `partial_rotary_factor=0.0`) |
| **KV Quantization Sensitivity (`K` vs `V`)** | **Value-dominated (`V > K`)** due to `K-norm`; QAT-matched `l23q8_restq4` recovers `99.7%` of BF16 (never swap unmatched K/V onto QAT!) | **Value-dominated (`V > K`)** across `10/10` QSA layers, peaking at penultimate `L35` (`k4v8_l35q8` beats own RAG on S62) | **Key-dominated (`K >> V`)** on `5/6` Attn layers (no `K-norm`: `L12 11.6×`, `L19 10.4×`, `L42 4.5×`, `L33 4.1×`), flipping `V > K` on `L5` (`chsp_k8v4_l5k4v8`) |
| **OSCAR Weight Folding (`R_V` / `S`)** | **GO for pure orthogonal `R_V` ONLY** across all 4 `L23` consumers (`min_cos=0.99965`, `-19%..-29%` `V_Q4` MSE; NO `S` across `RMSNorm`) | **NO-GO for folded `R_V`** (per-channel `sigmoid(gate)` breaks commutation, `cos=0.9304`); use offline `MHSP v2` `INT8_g32` (`3.22×` disk compression) | **GO for pure orthogonal `R_V`** (full `S+R_V` cuts `V_Q4` MSE up to `-50.3%` on `L19`, but `S` BF16 rounding perturbs MoE routing); `CHSP v2` `3.42×` disk compression |
| **Recurrent State Precision & Composition** | Pure KV pages compose independently via RoPE rebasing; SWA stays unpolluted | Keep GDN/PLE FP32 in compute (`INT8_g32` disk-only); ordered-prefix capture + `S_main_pre` bookmarking (`2×2` causal proof `p < 0.05` on BOTH channels) | Keep Mamba-2 SSM/conv FP32 in compute (`INT8_g32` disk-only); ordered-prefix capture (`2×2` causal proof confirms BOTH Mamba-2 & Attn required) |
| **Training VJP & LoRA Scope Traps** | Protect `L23` (`l23_kv_lr_scale=0.25`); use `--global-only-lora` or `--freeze-mlp-lora` to lock `gencap 36/40`; keep `priv_kl <= 1.5`, `gate_kl_evid_only=true`, `long_ans_anti_eos_min_w <= 9` | Offload `41 GB` `layers.1.ple.ple_embedding` to CPU; use cache-safe `layer.mlp`-only GC (`transformers 5.27` layer GC nulls cache!); skip `lm_head` on Pass 0/2; compare BF16 parity vs `M`-matched `DynamicCache` | PEFT blocks Mamba `out_proj`/`conv1d`; target `6` Attn `r=8` + `23` Mamba-2 `in_proj` `r=4` (`58/58` VJP) + checkpoint `mamba2_chunk_scan` (`-74.3%` VRAM) |
| **Dominant Failure Mode & Candidate Fix** | **Measured:** Stacked onset losses (`HYP-022`), uncapped `cf_mix_ratio >= 0.05` (`HYP-023`), `b11_extra_1x` (`HYP-024`), zero-shot KV precision swap (`HYP-025`), unfiltered `cf_ul` + `75%` terse rows (`HYP-026`), fresh-AdamW `b5` continuations (`HYP-027`), linear `b5+W20` LoRA merges (`HYP-028`), no-op `--include-shared-readout-layers` (`HYP-029`), and `W20` `216/500` teacher ceiling (`HYP-030`). **Active path:** Upgrade Stage-1 text teacher (`W21`, 2,700 reasoning + paired near-miss `_abs` rows) + Modal `150`-step `KV100` vs `75/25` + `r64` `text240->kv60` + fresh-from-base `fa_plus_22` (`5L`) structural test | **Measured:** `Q1B ckpt50` hit `57.52%` (`+2.12pp >` own Text-RAG `55.40%`); `Q1C-A/B` (`56.60%`/`55.60%`, `28.7%–30.0%` FA) shared an unfiltered `t_priv_logits` code path flagged by static code audit as a candidate refusal-leak bug (`HYP-031` code-audit bug guard, not yet experimentally isolated). **Active path:** Controlled `Q1D-A` (refusal-filtered `priv_kl`) vs `Q1D-B` (zero-`priv_kl` pure CE) ablation + `MHSP v2` (`3.22×`) + full 12-condition Suite 1 | **Measured:** `C1C`/`C1D` cured `bare_cite_eos` (`0%`) and matched/beat own Text-RAG (`34.20%`–`34.80%`), but `C1D` was rejected (`rejected_non_champion`) on `42.55%` FA, below-threshold `Locked-120`, weaker HP500 F1, 4/12 Suite 1, and `CHSP v2` `3/8` greedy32 parity. **Active path:** Break `42.5%` dialogue refusal prior + fix `CHSP v2` parity before promotion |

---

## License & Evidence Scope

- **Code (`src/`, `tests/`, `Cargo.toml`):** Dual-licensed under [LICENSE-MIT](LICENSE-MIT) or [LICENSE-APACHE](LICENSE-APACHE) at your option.
- **Empirical Registry Metadata (`ledger/*.jsonl`, `README.md` tables):** Licensed under **CC-BY-4.0**. No raw third-party benchmark splits or verbatim dataset dumps are included; diagnostic `failure_traces.jsonl` snippets are capped at `<= 240` characters for error analysis.
- **Commercial Lineage Boundary:** Runs tagged `research_only_squad2` record historical ablations that used `rajpurkar/squad_v2` (`CC-BY-SA-4.0`) and are quarantined from `commercial_clean` lineage via transitive `HYP-001` enforcement in `trial-db check` and `trial-db sync`.
