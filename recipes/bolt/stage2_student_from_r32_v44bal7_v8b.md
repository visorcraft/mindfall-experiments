# Bolt E4B Stage 2 | stage2_student_from_r32_v44bal7_v8b (Codex-Audited Quantized MongrelKV Student off `Bolt v8 ckpt-180`)

Machine-readable recipe: [stage2_student_from_r32_v44bal7_v8b.json](stage2_student_from_r32_v44bal7_v8b.json)

## Parent Teacher & Codex Step-2 Audit Grounding
- **Parent Teacher:** `stage1_r32_text_teacher_v44bal7_v8/checkpoint-180` (`30300c07...`) — all-time Bolt record: **`54.40%` Wu 2025 (`272/500`, `non_abs 53.19%`, `_abs 22/30 [73.3%]`, `FA 10.85%`)**, **`Locked-120 RAG 0.3342/0.3304`**, **zero-shot `BF16 KV 0.3598/0.3308`**, **`GenCap 36/40`** (already passes `math_09`; failed set `['code_03','if_03','if_04','cs_10']`, so late `if_04` regression cannot drop it to 35), **`Suite 1 13/13`**, **`Unseen OOD 50/50`**.
- **Codex Historical Student Findings Applied:**
  1. **Foundation (`s2v6 ckpt-60` `50.00%, 36/40, FA 4.04%` + `s2v7a` compliant caps):** Warm rank-matched continuation (`--init-adapter` + `--teacher-adapter` = `v8/checkpoint-180`, `r=32/64`, uniform `--lr 4e-6`, `--privileged-clean-support-kl-weight 0.40`, `--teacher-kl-weight 0`, `--text-rag-mix-ratio 0.3125`).
  2. **Early-frontier schedule:** `--max-steps 60 --save-steps 10` (`10..60`, resolving the `20..60` sweet spot before historical `60..80` GenCap drift).
  3. **Retention & anti-refusal balance:** `--plain-anchor-teacher adapter --plain-anchor-weight 0.30 --plain-anchor-prob 0.45 --plain-anchor-max-new-tokens 96`, `--empty-anchor-base-teacher --empty-anchor-weight 0.25 --anchor-prob 0.35`, `--anti-refusal-weight 0.20 --anti-refusal-prob 0.80 --anti-refusal-include-access-phrases`.
  4. **Compliant caps & update-distractor supplement:** `--max-abstain-frac 0.010` (`90/9,068 = 0.9925%`), `--cf-mix-ratio 0.020 --cf-unlikelihood-weight 0` (`186` positive CF rows from `cf428.jsonl`), `1×` `student_update_distractor_supplement.jsonl` (`400` commercial-clean rows: `200 latest` + `200 as_of`, `0` abstain), `--extra-sft-jsonl multidoc_conflict_sft_v3.jsonl --extra-sft-upsample 2`, `--u-shape-pad-gold-rank0-prob 0.125`, `fa_5_11_17_23` QAT `23:8,5:4,11:4,17:4` (`prob=0.9`).
- **Verified Post-Pack Integrity:** `1,400/1,400` verbatim blocks (`max 232` tokens incl. EOS) + `400/400` supplement rows verified.
- **`trial-db check --model bolt`:** `PASS`, `config_hash=3f20a6c676e1928864edc967ff0ccb6d42807d54501551cfeb6259e5ad0a989c` | Worker: **`npG4-uk5`**.
