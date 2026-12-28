# Bolt Stage-2 Student v7 Arm A — Compliant Control (`stage2_student_from_r64_v44bal4_v7a_control`)

Machine-readable recipe: [stage2_student_from_r64_v44bal4_v7a_control.json](stage2_student_from_r64_v44bal4_v7a_control.json)

## Purpose

Codex's Arm A control from the 3-arm parallel `s2v7` campaign. Keeps the exact `s2v6` prepared data (`mix.jsonl` `dcadfc29...`, `conflict.jsonl` `78d03cae...`, `cf428.jsonl` `4ce664a1...`) and warm `r=64` continuation from `stage1_r64_text_teacher_v44bal4_v3/checkpoint-90` (`GenCap 36/40`, `Wu 263/500`), changing ONLY the compliant baseline knobs:

- `--max-abstain-frac 0.01` (from `0.012`, strictly within `<= 1.0%` abstention ceiling)
- `--cf-mix-ratio 0.02` (from `0.115`, with `--cf-unlikelihood-weight 0.10` strictly on raw OOD QA rows)
- `--plain-anchor-max-new-tokens 96` (from `48`, keeping `--plain-anchor-teacher adapter` per `HYP-009`)
- Cleared via `trial-db check --model bolt` (`PASS`, `config_hash=09d5bd7020821dbd...`)

## Screening Order

Evaluate `checkpoint-60 -> checkpoint-80 -> adapter_final` first (`GenCap 192`, `Locked-120` canonical + raw output audit, `Wu 2025` `500/500, inv=0` HF `Qwen2.5-14B`), then earlier checkpoints if warranted.
