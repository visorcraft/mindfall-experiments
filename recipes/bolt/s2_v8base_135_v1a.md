# Bolt E4B Stage 2 | s2_v8base_135_v1a

Machine-readable recipe: [s2_v8base_135_v1a.json](s2_v8base_135_v1a.json)

## Configuration (Anti-Terse `#2192` Multi-Session Recovery Fixes)
- **Parent / Teacher (`r=32/64` rank-matched):** `stage1_r32_text_teacher_v44bal7_v8base/checkpoint-135` (`1a5149b3c072...`, `GenCap 37/40`, `Wu 255/500`, `_abs 23/30`, `RAG 0.3286/0.3173`, `BF16 KV 0.3387/0.3137`).
- **Anti-terse mix (`10,058` post-cap rows, `100` abs = `0.994%`):** `100% v44_balanced_v7` + **`+1× w21_multisession_agg` (+800) + `+1× w21_temporal_reasoning` (+800)** (`31.82%` long-form multi+temp share), **`0` `student_update_distractor_supplement`**, **`1×` `multidoc_conflict_sft_v3`**, `1× ood288_v7`, `cf428` (`0.020`, positive-only).
- **Schedule & KV QAT:** `--lr 4e-6`, `--max-steps 100 --save-steps 10`, `--u-shape-pad-gold-rank0-prob 0.50`, `--text-rag-mix-ratio 0.3125`, `--privileged-clean-support-kl-weight 0.40`, `--quantize-kv-prob 0.9 --quantize-kv-layer-bits 23:8,5:4,11:4,17:4`, `--plain-anchor-weight 0.30 --plain-anchor-prob 0.45 --plain-anchor-teacher adapter --plain-anchor-max-new-tokens 96`, `--empty-anchor-weight 0.25 --empty-anchor-base-teacher --anchor-prob 0.35`.
- **Anti-refusal:** `--anti-refusal-weight 0.22 --anti-refusal-prob 0.65` (no access-phrase penalty).
- **`trial-db check --model bolt`:** **`PASS (EXIT=0)`**, `config_hash=8672326dc1d001f2fc8eb41aca56cbb73fe34d301224493935644285607b00ae` | Worker: **`npG4-uk5`**.
