# Bolt E4B Stage 2 | s2_v8base_180_v1

Machine-readable recipe: [s2_v8base_180_v1.json](s2_v8base_180_v1.json)

## Configuration (Anti-Terse `#2192` Multi-Session Recovery Fixes)
- **Parent / Teacher (`r=32/64` rank-matched):** `stage1_r32_text_teacher_v44bal7_v8base/checkpoint-180` (`bb458b19da6b...`, `GenCap 37/40`, `Wu 258/500`, `_abs 22/30`, `RAG 0.3467/0.3241`, `BF16 KV 0.3584/0.3331`).
- **Anti-terse mix (`10,058` post-cap rows, `100` abs = `0.994%`):** `100% v44_balanced_v7` + **`+1× w21_multisession_agg` (+800) + `+1× w21_temporal_reasoning` (+800)** (`31.82%` long-form multi+temp share), **`0` `student_update_distractor_supplement`**, **`1×` `multidoc_conflict_sft_v3`**, `1× ood288_v7`, `cf428` (`0.020`, positive-only).
- **Schedule & KV QAT:** `--lr 4e-6`, `--max-steps 100 --save-steps 10`, `--u-shape-pad-gold-rank0-prob 0.50`, `--text-rag-mix-ratio 0.3125`, `--privileged-clean-support-kl-weight 0.40`, `--quantize-kv-prob 0.9 --quantize-kv-layer-bits 23:8,5:4,11:4,17:4`, `--plain-anchor-weight 0.30 --plain-anchor-prob 0.45 --plain-anchor-teacher adapter --plain-anchor-max-new-tokens 96`, `--empty-anchor-weight 0.25 --empty-anchor-base-teacher --anchor-prob 0.35`.
- **Anti-refusal:** `--anti-refusal-weight 0.22 --anti-refusal-prob 0.65` (no access-phrase penalty).
- **`trial-db check --model bolt`:** **`PASS (EXIT=0)`**, `config_hash=f4d31a605aeb9435e3ed0d5a45164cc79451f155a64c95ae7ce304e59ac57410` | Worker: **`npG4-uk6`**.
