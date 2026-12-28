# Bolt E4B Stage 2 | stage2_student_from_r32_v44bal7_v8c (75% Compressed KV / 25% Text RAG, `abs_cap=0.015`, `v8` Anti-Refusal)

Machine-readable recipe: [stage2_student_from_r32_v44bal7_v8c.json](stage2_student_from_r32_v44bal7_v8c.json)

## Design & Controlled Differences vs `v8b` (`stage2_student_from_r32_v44bal7_v8b`)
- **Parent / Teacher:** Warm rank-matched continuation (`r=32/64`) off **`stage1_r32_text_teacher_v44bal7_v8/checkpoint-180`** (`30300c07...`, `54.40%` Wu `[272/500]`, `22/30` `_abs`, `L120 RAG 0.3342/0.3304`, `BF16 KV 0.3598/0.3308`, `GC 36/40`, `S1 13/13`, `OOD 50/50`).
- **KV / Text Mix & Schedule:** **75% compressed MongrelKV / 25% text RAG** (`--text-rag-mix-ratio 0.25`, `12 KV + 4 text` per `grad_accum=16` step; QAT `23:8,5:4,11:4,17:4`, `prob=0.9`), uniform `--lr 4e-6`, **`--max-steps 100 --save-steps 20`**, `--privileged-clean-support-kl-weight 0.40 --teacher-kl-weight 0`.
- **Abstention Preservation (User-Overridden `1.5%` Cap + `v8` Anti-Refusal):**
  - `--max-abstain-frac 0.015` (**`136/9114 = 1.492%`**, breakdown `{'personal_missing': 17, 'w21_nearmiss_abs_twin': 119}`, `cap_seed=410`) — halfway between `v8b`'s `1.0%` and `v8`'s `3.0%`.
  - Keeps `v8`'s gentler anti-refusal settings: `--anti-refusal-weight 0.22 --anti-refusal-prob 0.65` (without `--anti-refusal-include-access-phrases`).
- **Data:** `100% v44_balanced_v7` (`docs_train + ood288_v7 + multidoc_conflict_sft_v3 × 2`) + `1×` `student_update_distractor_supplement.jsonl` (`400` rows, `0` abstain) + positive `cf428.jsonl` (`--cf-mix-ratio 0.020 --cf-unlikelihood-weight 0`), `u_shape rank0=0.125`.
- **Evaluation & Early-Stop Policy:** Evaluate compressed MongrelKV (`l23q8_restq4`) at steps **`20`, `40`, and `60`**; select the checkpoint with the highest overall score retaining **`>= 20/30`** correct abstentions while aiming for **`<= 23/470`** false abstentions (`<= 4.89%`). If correct abstentions start dropping, stop and keep the earlier checkpoint.
- **`trial-db check --model bolt`:** `PASS`, `config_hash=adb2d9d4b79c42d4f6059b2352851f282342de792f01575e014ca275f03b623b` (exact dup=`false`, micro-sweep=`false`; guards: `[]`). Worker: **`pG4-uk2`**.
