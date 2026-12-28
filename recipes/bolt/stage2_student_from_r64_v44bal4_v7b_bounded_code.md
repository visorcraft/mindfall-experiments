# Bolt Stage-2 Student v7 Arm B — Bounded Complete Source-Block Reconstruction (`stage2_student_from_r64_v44bal4_v7b_bounded_code`)

Machine-readable recipe: [stage2_student_from_r64_v44bal4_v7b_bounded_code.json](stage2_student_from_r64_v44bal4_v7b_bounded_code.json)

## Purpose

Codex's Arm B from the 3-arm parallel `s2v7` campaign. Identical optimizer, KL, anchor, and compliance knobs to `s2v7a_control`, replacing `892` redundant short non-diff 1-liner code rows in `mix.jsonl` with **`892` commercial-clean, exact-Bolt-tokenizer-bounded complete source blocks** (`bounded_source_blocks_v1.jsonl`, SHA-256 `81cb7dc2eb0d...`, `0` eval overlap across `2,420` eval Qs / `15,241` 8-grams / `54,908` locked corpus docs / `40` GenCap prompts, `0` prohibited markers, `0` nested/unclosed fences):

- **`252` `unified_patch`:** complete single-hunk `diff --git ... @@ ...` unified diffs (`143` `<= 192` tok, `109` `193-224` tok, max `224` Bolt tokens) from `v44_balanced_v4`, `v44_clean`, and `visorcraft/MongrelDB` (MIT/Apache-2.0)
- **`380` `impl_block`:** complete balanced-brace Rust/Python implementations (`357` `<= 192` tok, `23` `193-224` tok, max `223` Bolt tokens)
- **`260` `exact_decl`:** complete Rust `struct`/`enum`/`trait` declarations with exact types/fields (`249` `<= 192` tok, `11` `193-224` tok, max `222` Bolt tokens)
- Cleared via `trial-db check --model bolt` (`PASS`, `config_hash=4d4c23c98527b763...`)
- `mix.jsonl` SHA-256: `172a1fa8e15069552aad4bc9f5b91f7348c07d8aeeffc6b558b4ad600aa5e3ba` (`7,484` rows, preserving all `w21_multisession_agg`, `w21_temporal_reasoning`, `conflict`, and `ood288` draw rates!)
