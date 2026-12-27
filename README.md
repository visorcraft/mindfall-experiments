# Mindfall Experiments (`trial-db`)

An open empirical experiment registry for **Mindfall** and **MongrelKV** (`MKKV` / `MHSP` / `CHSP`) training runs, checkpoint metrics, training telemetry, diagnostic failure traces, causal `parent -> child` knob deltas, and retired hypotheses — powered by an embedded **MongrelDB** database (`mongreldb-core` + `mongreldb-query` DataFusion SQL, WAL, Bε-tree memtable, `.sr` sorted runs, MVCC, Bitmap indexes, and FM-indexes).

> **Zero SQLite. Zero DuckDB.** Every query, causal effect table, Pareto frontier, failure cluster, and pre-launch guard runs directly against embedded MongrelDB via DataFusion SQL.

## Current Registry Snapshot

- **Live Ledger Totals:** **`122` runs** (`9` currently running, `1` paused), **`174` checkpoints**, **`37` forensic failure traces**, **`31` retired hypotheses / guards (`HYP-001..HYP-031`)** — `0` UTC lineage inversions, `100%` SHA-256 canonicalized, and `0` open-repository hygiene leaks.
- **Key Empirical Findings Across Model Families:**
  - **Bolt E4B (`MKKV` 4L `fa_5_11_17_23`, `l23q8_restq4` & `W21` Stage-1 Text Teacher):**
    - **`w21_v2_text_teacher_lowfa_r64_180` (`ckpt180`, Text-RAG, `r=64`, `abs_cap=0.015`, `anti_refusal=0.25/0.65`, `plain_anchor=0.35/0.45`):** **All-time Bolt E4B record `49.20%` (`246/500`, `inv=0`)** (`+30 Qs > W20 Text-RAG`, `+12 Qs > r=16 w21v2ctrl`, **`non_abs 51.91% [244/470]`** >50% on a 4B-active model, `FA 3.40% [16/470]`, `ss-u 80.00%`, `ku 50.00%`, `temp 42.86%`, `multi 34.59%`, `GenCap 35/40`; `ckpt135` eval live).
    - **`w21_v2_ctrl_abs015_r16_180` (`ckpt180`, Text-RAG, 1-var `--max-abstain-frac 0.06 -> 0.015` control):** **`46.80%` (`234/500`, `inv=0`)** (`+18 Qs > W20 Text-RAG`, `+9 Qs > w21_s180`, `non_abs 48.30% [227/470]`, `_abs 23.33% [7/30]`, **`FA 2.98% [14/470]`** down `6.3×` from `18.72%`, **`temp 44.36% [+18.8pp]`**, `GenCap 35/40`; `ckpt135` eval live).
    - **`champion_base_r16_150_b_kv75_text25` (`b_kv150`, pure-weights 4L MongrelKV):** **`45.40%` (`227/500`, `inv=0`)** (`+11 Qs > W20 Text-RAG`, `+16 Qs > b5`, `non_abs 46.38%`, `FA 5.32%`, `ku 50.00%`, `multi 33.08%`, `temp 33.08%`, `GenCap 35/40`; **Full 12-Condition Suite 1 + DiD PASS**: `0/600` front-gated leaks, `arm4 1.00` `passed_p57=True`, unguarded-without-DB-gate control confirms mandatory DB pre-filter; `HP500` KV `F1 0.1917 / hit 63.8% / FA 1.2%` vs own RAG `0.2440`; `b_kv100 = 43.80% [219/500]`, `GenCap 34/40`; `pa025` clone live).
    - **`w21_direct_mixed_kv75_text25_r16_s150` (`ckpt150`, 4L, ZERO `W20` teacher):** **`44.40%` (`222/500`, `inv=0`)** AND **`GenCap 36/40 PASS`** (`temp 38.35%`, `multi 35.34%`, `pref 40.00%`, `FA 8.30%`; **`HP500` KV `F1 0.1982` BEATS own RAG `0.1730` [`+0.0252, p=0.003`]**; **Full 12-Condition Suite 1 + DiD `0/600` front-gated leaks**, `arm2/arm3 v6 0.74/0.74`, `arm4 1.00/1.00`).
    - **`champion_base_r16_150_a_kv100` (`a_kv150`, 4L):** **`44.40%` (`222/500`, `inv=0`)**, `FA 7.02%`, `GenCap 34/40`; **`champion_base_r16_fa5_plus22_kv75_text25_s100` (`ckpt100`, 5L):** **`43.80%` (`219/500`, `inv=0`)**, `temp 36.09%`, `GenCap 34/40`, `HP500` KV `0.1802 / hit 67.4% / FA 1.4%`, Full 12-Cond Suite 1 `0/600` front-gated leaks (`arm2 v6 0.78/0.82`); **`champion_base_r16_kvfirst80` (`5/5` complete):** `201 / 200 / 195 / 189 / 198` (`37.80%–40.20%`).
    - **`W21` Stage-1 Text Teacher (`w21_text_teacher_r16_180`):** **`ckpt135 = 46.20%` (`231/500`, `+15 Qs > W20`, `temp 40.60%`, `GenCap 35/40`)** and `ckpt180 = 45.00%` (`225/500`), before `w21_v2_ctrl_abs015` isolated `max_abstain_frac=0.06 -> 0.015`.
  - **Qwen4-35B-A3B (`MHSP K4V8/L35Q8`):** `qwen4_q1b_clean_b10` (`ckpt50`) reached **`57.52%` (`287/499`, `inv=1` transparent; worst-case `57.40%`)** on Official Wu 2025, beating its own Text-RAG (`55.40% = 277/500`) by **`+2.12pp` (`+22/-11`)**. On `Q1C-A`/`Q1C-B` (`56.60%` / `55.60%`, `FA 28.7%–30.0%`), static code audit flagged unfiltered `t_priv_logits` on frozen `Q1` as a suspected refusal-re-injection bug (shared by both `Q1C` arms, not experimentally isolated by them; code-audit bug guard `HYP-031`); controlled `Q1D-A` (refusal-filtered `priv_kl`) vs `Q1D-B` (zero-`priv_kl` pure CE) ablation is in flight to test causality experimentally.
  - **Cascade 3-30B-A3B (`CHSP K8V4/L5K4V8`):** `C1C_clean` (`34.20% > 33.80%` RAG) and `C1D` (`34.80% = 34.80%` RAG, `locked_372 0.1749 > 0.1689`) proved pure-weights `CHSP` parity with own Text-RAG, but `C1D` is explicitly recorded as `rejected_non_champion` due to high `42.55%` FA, below-threshold `Locked-120`, weaker HotpotQA F1 (`p=0.016`), incomplete 4/12 Suite 1 coverage, and `CHSP v2` `3/8` greedy32 parity.

---

## Architecture

- **`ledger/*.jsonl`** — Canonical, git-diffable JSONL ledgers (`runs.jsonl`, `checkpoints.jsonl`, `failure_traces.jsonl`, `retired_hypotheses.jsonl`) validated by a fail-closed open-repository hygiene checker (no host IPs, no local machine paths, no tokens, failure snippets `<= 240` chars).
- **`db/`** — Live embedded MongrelDB storage materialized deterministically from `ledger/*.jsonl` via `trial-db rebuild` or `trial-db sync` (flushed into immutable `.sr` sorted runs with WAL durability).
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

### 1. Build & Rebuild Live MongrelDB from Canonical Ledgers

```bash
cargo build --release
./target/release/trial-db rebuild
./target/release/trial-db stats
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
