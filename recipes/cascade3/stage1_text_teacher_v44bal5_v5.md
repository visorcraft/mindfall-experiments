# Cascade 3 Stage-1 Plain-Text Teacher v5 (`stage1_text_teacher_v44bal5_v5`)

Machine-readable recipe: [stage1_text_teacher_v44bal5_v5.json](stage1_text_teacher_v44bal5_v5.json)

## Key Upgrades Over `v4`
- **Native `v44_balanced_v5` zero-repetition code curriculum (`576/576` unique verbatim fenced blocks, `0` repeated patches!):** `192` Git-verified unified diffs (`block_patch`) + `192` complete Rust/Python implementations (`block_implementation`: `138` Rust + `54` Python) + `192` `rustc`-compiled Rust declarations (`block_declaration`, incl. `50` algebraic/math interfaces), `144` per 45-step interval.
- **User-approved `attn r=64 / alpha=128` attention rank bump** across all 6 attention layers (`[5, 12, 19, 26, 33, 42]`, `q/k/v/o`), retaining `23` Mamba-2 `in_proj` at `r=16 / alpha=32` (`alpha/r = 2.0`, uniform `r=64/128` attention teachers across Bolt/Cascade3/Qwen4).
- **Retains `ckpt90` `38/40` GenCap & `0.43-0.64%` FA machinery:** `lr=3e-5/1.2e-5`, `180` steps, `save=45`, `seed=6245`, frozen-base anchors (`plain=0.35, base_kl=0.20`), `forced_bare_cite_eos=0.50x0.50`, `prefix_ul=0.25x0.50` with curly-apostrophe `('I’m', ' sorry, but')`, `tok2m=0.25`, `abs_cap=0.02`, `cf_mix_ratio=0`, `40` genuine incomplete-evidence abstentions (`10`/45 steps; zero `w21_nearmiss_*` or `personal_missing`).
- **Audits:** `schedule.jsonl` SHA-256 `8f3e501d4ce9f557cbcb883712da1a79f80d805383edc97342c7b77123e265dc` | `cascade3_s1_v5.py` SHA-256 `e4d9fc878ccb9946e57789c6aff7d80510e0297ed382be6dfa2d77f812c9e40d` | `0` collisions across `14/14` eval suites | `11.85%` 8-doc min-ID (`HYP-018` PASS) | verbatim fenced preservation verified (`check_body` enforced fail-closed).
