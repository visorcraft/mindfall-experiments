# Bolt E4B Stage 1 | stage1_r32_text_teacher_v44bal7_v8base (`100% v44_balanced_v7`, Pure Stock Base Bolt, `r=32/64`, `abs_cap=0.030`)

Machine-readable recipe: [stage1_r32_text_teacher_v44bal7_v8base.json](stage1_r32_text_teacher_v44bal7_v8base.json)

## Motivation & 1-Variable Change vs `Bolt v8` (`stage1_r32_text_teacher_v44bal7_v8`)
- Exact copy of `stage1_r32_text_teacher_v44bal7_v8` (`100% v44_balanced_v7`, `r=32/64`, `225` steps = `3,600` examples, `lr=5e-5`, `--max-abstain-frac 0.03`, `u_shape rank0=0.125`, `plain_anchor=0.60/0.60/96`), changing **only** the plain-text anchor from legacy `v2/ckpt-90` (`--plain-anchor-teacher adapter`) to pure stock base Bolt (`--plain-anchor-teacher base`, removing `--teacher-adapter`).
- Isolates the pure-base plain anchor effect directly against `Bolt v8` (`ckpt-180`: `54.40%` Wu, `L120 0.3342/0.3304 RAG`, `0.3598/0.3308 BF16 KV`, `GC 36/40`), motivated by `Bolt v7base` beating `v2/ckpt-90`-anchored `Bolt v7` on `GenCap` (`5/5 36/40` vs `35/35/36/36/35`) and `Wu 2025` (`+0.60pp` ckpt-90, `+1.00pp` ckpt-135).
- **Exact Runtime Post-Cap Mix (`8,651` rows, `cap_seed=250`):** `100.0% v44_balanced_v7` (`docs_train + ood288_v7 + multidoc_conflict_sft_v3 × 2`); `259/8,651 = 2.9939%` abstain (`w21_nearmiss_abs_twin: 226`, `personal_missing: 33`); `1,400/1,400` post-pack verbatim blocks (`max 232` tokens incl. EOS).
- **Pinned Scripts:** `train_approach2_mongrel_kv_lora.py` `0d060eaa8aa4cb55...`, `memory_protocol.py` `61d8b09eb6d4dfd4...`.
- **`trial-db check --model bolt`:** `config_hash=952a2309ff3216a81967cb8ee4aed4743c441d3efe59b057346fc745fa00dd59` (exact dup=`false`, micro-sweep=`false`; only `HYP-009` triggered for `--plain-anchor-teacher base` — explicitly user-authorized override). Worker: **`pG4-uk1`**.
