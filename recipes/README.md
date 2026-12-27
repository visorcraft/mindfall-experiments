# Reusable recipes

## [Bolt](bolt/)

| Recipe | Files | Qualification |
| --- | --- | --- |
| Stage-1 plain-text RAG teacher, rank 64, v44 balanced v3 | [Runbook](bolt/stage1_r64_text_teacher_v44bal3.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal3.json) | Bolt sampling replayed and arguments parsed. GPU results pending. |
| Stage-1 plain-text RAG teacher v2, rank 64, v44 balanced v3 | [Runbook](bolt/stage1_r64_text_teacher_v44bal3_v2.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal3_v2.json) | Bolt CPU replay and parsers verified. GPU results pending. |
| Zero-teacher direct MongrelKV student, rank 32, v44 balanced v4 | [Runbook](bolt/direct_r32_kv70_text30_v44bal4.md) · [JSON](bolt/direct_r32_kv70_text30_v44bal4.json) | Bolt CPU replay and parser verified. Each update uses 11 KV and 5 text slots. GPU results pending. |
| Zero-teacher direct MongrelKV student (4 layers), rank 32, v44 balanced v3 | [Runbook](bolt/direct_r32_kv70_text30_v44bal3.md) · [JSON](bolt/direct_r32_kv70_text30_v44bal3.json) | Bolt CPU replay and parsers verified. The nearest supported KV70/text30 split is 11 KV and 5 text per update. GPU results pending. |
| Zero-teacher direct MongrelKV student (5 layers, adding L22 Q4), rank 32, v44 balanced v3 | [Runbook](bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.md) · [JSON](bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.json) | Bolt CPU replay and parsers verified. The nearest supported KV70/text30 split is 11 KV and 5 text per update. GPU results pending. |
| Stage-2 MongrelKV student, rank 16, from the v44 balanced v3 rank-64 teacher | [Runbook](bolt/stage2_student_from_r64_v44bal3.md) · [JSON](bolt/stage2_student_from_r64_v44bal3.json) | Frozen checkpoint-90, 12 KV and 4 text per update. CPU replay and parsers verified. Student GPU results pending. |

## [Cascade 3](cascade3/)

| Recipe | Files | Qualification |
| --- | --- | --- |
| C2A W21 anti-refusal v2 | [Runbook](cascade3/c2a_w21_antifa_v2.md) · [JSON](cascade3/c2a_w21_antifa_v2.json) | Historical ckpt90, 236/500. Includes the restart from step 60. |
| C2B v44 balanced v3 | [Runbook](cascade3/c2b_v44bal3.md) · [JSON](cascade3/c2b_v44bal3.json) | Proposed 90-step run. Shared loader replayed on CPU. Verify the original C2A trainer before launch. |

## [Qwen4](qwen4/)

| Recipe | Files | Qualification |
| --- | --- | --- |
| Q1B Batch 10 MHSP K4V8/L35Q8 | [Runbook](qwen4/q1b_mhsp_k4v8_l35q8.md) · [JSON](qwen4/q1b_mhsp_k4v8_l35q8.json) | Historical ckpt50, 287/499 valid, one invalid. Full parity failed. |

## Adapting the recipe

Use the matching runbook and JSON together. Stage the specified code, tokenizer, models and data under a fresh worker root. Check input hashes and preserve the seed, saved answers and evaluation protocol. Keep machine paths, credentials and run artifacts outside the repository. Historical scores do not imply promotion.

Bolt uses full commands in `bolt_argv`. Run the preparation blocks first, including `$OOD` for MongrelKV students and `$PAIRS` for Stage-2. Start fresh on unrotated BF16 weights. Full language LoRA covers attention and MLP projections. The scope selects controller layers.

Cascade and Qwen use ordered script and argument arrays in `commands`. Expand variables within each element and prepend `python -u`. Follow the runbook for environment, restart boundaries and certification. Use the named warm-start adapters. The specialized worker scripts are separate from the generic family presets in `train_approach1_lora.py`.

| Family | Adapter and runtime |
| --- | --- |
| Cascade 3 | The generic preset trains attention only. C2A and C2B also train Mamba-2 in_proj LoRA. Disable thinking and omit reasoning effort. |
| Qwen4 | Train QSA Q/K/V/O only. Freeze experts, router, indexer, GDN and CPU-offloaded PLE embeddings. Force reasoning effort off. |
