# Bolt E4B — Frozen Base No-RAG (`mem_off`) Baseline

Machine manifest: [`eval_frozen_base_no_rag.json`](eval_frozen_base_no_rag.json)

## Purpose

Establishes the End-Game Matrix **Frozen Base No-RAG (`mem_off`, `0` adapter, `0` memory tokens)** baseline for Nemotron-3.5-Bolt-E4B on official LongMemEval-S (`500/500`, `inv=0`, Wu et al. ICLR 2025 HF `Qwen/Qwen2.5-14B-Instruct` judge).

## Pinned Inputs & Protocol

- **Base model:** unrotated BF16 Nemotron-3.5-Bolt-E4B (`vo_basis_sha256` prefix `48014588`).
- **Adapter:** none (`0` LoRA parameters).
- **Arm:** `mem_off` (no retrieved context or KV memory pages injected).
- **Scripts:** `eval_longmemeval_s.py` (`2b8c5f25...`), `memory_protocol.py` (`61d8b09e...`).
- **Judge:** local HF `Qwen/Qwen2.5-14B-Instruct` (`--judge-backend hf`, strict `n=500, n_valid=500, inv=0`).

## Runbook

Set `$B` (Bolt BF16 model dir), `$T` (post-scrub trainer/eval dir), `$L` (`longmemeval_s_cleaned.json`), `$R` (`p2_retriever` dir), and `$E` (output dir), then execute `bolt_argv.predict` followed by `bolt_argv.judge` from [`eval_frozen_base_no_rag.json`](eval_frozen_base_no_rag.json).

## Registry Link

- **Partition:** `ledger/bolt/` (`db/bolt/`)
- **Run / Checkpoint:** `bolt_base_frozen` / `bolt_base_frozen_no_rag`
- **Verified Official Wu 2025 (`500/500, inv=0`):** **`4.20%`** (`21/500`) | `non_abs 0.64%` (`3/470`) | `_abs 60.00%` (`18/30`) | `FA 39.15%` (`184/470`) | `avg_w 79.60`
