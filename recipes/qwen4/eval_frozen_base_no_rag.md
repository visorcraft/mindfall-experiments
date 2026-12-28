# Qwen4-35B-A3B — Frozen Base No-RAG (`mem_off`) Baseline

Machine manifest: [`eval_frozen_base_no_rag.json`](eval_frozen_base_no_rag.json)

## Purpose

Establishes the End-Game Matrix **Frozen Base No-RAG (`mem_off`, `0` adapter, `0` memory tokens)** baseline for `Qwen/Qwen4-35B-A3B` on official LongMemEval-S (`500/500`, `inv=0`, HF `Qwen/Qwen2.5-14B-Instruct` judge).

## Pinned Inputs & Protocol

- **Base model:** `Qwen/Qwen4-35B-A3B` (`bfloat16`, `enable_thinking=false`, `reasoning_effort=none`, `fla_gdn_enabled=true`).
- **Adapter:** none (`0` LoRA parameters).
- **Arm:** `mem_off`.
- **Scripts:** `suite.py` (`57733d67...`), `eval_longmemeval_s.py` (`2b8c5f25...`), `memory_protocol.py` (`61d8b09e...`).

## Runbook

Set `$MODEL`, `$RUN`, `$MINDFALL_TRAIN`, `$RETRIEVER`, `$LME_JSON`, and `$EVAL`, then run `python -u` on `commands.longmemeval` followed by `commands.judge` from [`eval_frozen_base_no_rag.json`](eval_frozen_base_no_rag.json).

## Registry Link

- **Partition:** `ledger/qwen4/` (`db/qwen4/`)
- **Run / Checkpoint:** `qwen4_base_frozen` / `qwen4_base_frozen_no_rag`
- **Verified Official Wu 2025 (`500/500, inv=0`):** **`5.80%`** (`29/500`) | `non_abs 1.70%` (`8/470`) | `_abs 70.00%` (`21/30`) | `FA 84.04%` (`395/470`) | `avg_w 65.05`
