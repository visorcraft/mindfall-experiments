# Bolt E4B — `W20_CleanTextRAG_FromBase` Reference Baseline

Machine manifest: [`w20_clean_text_rag_from_base.json`](w20_clean_text_rag_from_base.json)

## Purpose

Documents the provenance and exact knobs of the historical commercial-clean **`W20_CleanTextRAG_FromBase`** (`bolt_w20_clean_text_rag_from_base`) plain-text RAG reference baseline used as the Pareto frontier anchor in `trial-db pareto` and the End-Game Matrix (superseded as Stage-1 teacher by [`stage1_r32_text_teacher_v44bal7_v8`](stage1_r32_text_teacher_v44bal7_v8.md) at `54.40%`).

## Provenance & Knobs (`config_hash = ee7847dd67b493adb2aa535d5733ddcec1ee25ce77e404ff7e85c97a4747f8b9`)

- **Base model:** unrotated BF16 Nemotron-3.5-Bolt-E4B (fresh from base, zero `--init-adapter`).
- **Adapter:** `full_lora`, `r=16`, `lr=5e-5`, `120` steps, `text_rag_only=true`, `abs_cap=0.03`, `dataset_mix=v4_sft_text_rag_only`.
- **Weights SHA-256 prefix:** `5263bf3d210adbe7`.

## Recorded Results (MongrelDB `ledger/bolt/`)

- **GenCap-192:** `36/40`
- **Suite 1:** `0/1200` leaks
- **Locked-120 (`prompt_text_rag`):** `0.3289 sym / 0.3027 ans / 0.9833 abs`
- **HotpotQA-500 (`prompt_text_rag`):** `F1 0.3551 / EM 16.2% / contains_gold 66.6%`
- **Official Wu 2025 (`500/500, inv=0`):** **`42.80%`** (`FA 1.70%`)
