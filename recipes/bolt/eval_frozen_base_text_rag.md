# Bolt E4B — Frozen Base + Text RAG Baseline

Machine manifest: [`eval_frozen_base_text_rag.json`](eval_frozen_base_text_rag.json)

## Purpose

Establishes the End-Game Matrix **Frozen Base + Text RAG (`0` adapter)** reference baseline for Nemotron-3.5-Bolt-E4B across `GenCap-192`, `Locked-120`, official `LongMemEval-S` (`500/500, inv=0`), and `HotpotQA-500` (alongside zero-shot untuned `l23q8_restq4` MongrelKV).

## Recorded Results (MongrelDB `ledger/bolt/`)

| Checkpoint | Arm | GenCap | Official Wu 2025 (`500/500`) | False Abstention | HotpotQA-500 |
|---|---|---:|---:|---:|---|
| `bolt_base_frozen_rag` | `prompt_text_rag` | `34/40` | **`41.40%`** | `32.55%` (over-refusal) | `F1 0.1616` / `hit 78.4%` |
| `bolt_base_frozen_l23q8` | `mongrel_kv_l23q8_restq4` (zero-shot) | `34/40` | `36.60%` | `38.51%` | — |

## Runbook

Set `$B` (Bolt BF16 model dir), `$T` (post-scrub scripts dir), `$D` (Locked-120 data dir), `$L` (`longmemeval_s_cleaned.json`), `$R` (`p2_retriever`), `$HP500` (`hotpotqa_500.jsonl`), and `$E` (output dir), then execute `bolt_argv.{gencap,locked120,predict,judge,hotpotqa}` from [`eval_frozen_base_text_rag.json`](eval_frozen_base_text_rag.json).
