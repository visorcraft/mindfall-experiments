# Bolt Stage-2 Student v7 Arm C — Bounded Code + Wu Evidence-Selection Grounding (`stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding`)

Machine-readable recipe: [stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding.json](stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding.json)

## Purpose

Codex's Arm C from the 3-arm parallel `s2v7` campaign. Starts from `s2v7b_bounded_code` (`892` exact-Bolt-tokenizer-bounded complete source blocks, preserving all multi-session & temporal rows) and appends **`705` verified commercial-clean Wu evidence-selection rows** (`~8%` batch share, `0` added abstentions, `0` eval overlap, independent 5-digit ID remapping with `seed=720`, far below `HYP-026` terse-fraction thresholds):

- **`305` `step2_ss_user_qa`** (from audited `step2_1_w20_prose_only.jsonl`; `s2v6` used only `1/306`)
- **`250` `w21_knowledge_update`** (competing prior vs latest updates)
- **`120` preference** (`12` `step2_ss_preference_qa` + `108` `w21_personal_preference`)
- **`30` `step2_retention_temporal_qa`** (concise temporal value selection)
- Cleared via `trial-db check --model bolt` (`PASS`, `config_hash=12ac03f685d46ece...`)
- `mix.jsonl` SHA-256: `ea61f5bfe6b18d5292c24de2c593fffe9ecb79d50624e6b14feedd8d249099ba` (`8,189` rows)
