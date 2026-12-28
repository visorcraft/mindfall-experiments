# Bolt E4B Stage 2 | KV student v8a

Run the [student recipe](stage2_student_from_r64_v44bal6_v8a.json) on non-preemptible `npG4-uk7` in parallel with the v6 teacher. Initialize and anchor from frozen v3/checkpoint-90 (263/500 Wu, 20/30 abstention, 36/40 GenCap). Reserve the v6 parent for v8b.

## Probe design

Use the native 8,575-row v6 main file plus 240 remapped conflict rows repeated three times. Preserve all 1,000 multi-session, 250 knowledge-update and 501 verified W20 prose rows. No v4 reconstruction, OOD sidecar or additional grounding mix enters SFT.

The ledger classifies KV SFT as `stage1`. HYP-023 rejects CF ratios at or above 0.05 in this class. Use 0.045 to test whether additional update examples recover knowledge-update and temporal performance over v7a (0.02), within the guard that rules out s2v6's 0.115. Filter to 428 positive current/override pairs before mixing. The trainer reads `cf428.jsonl` only through `--cf-train-data` and validates eligibility against the bank. It samples 438 rows from 856. The OOD-only unlikelihood gate leaves zero eligible rows, so the inherited 0.10 weight is inactive.

Keep the v7a 1% cap and 96-token adapter anchor (s2v6 used 1.2% and 48 tokens). Use rank 64, alpha 128, uniform LR 4e-6, clean-support KL 0.40 and 31.25% text RAG. Match `fa_5_11_17_23` QAT at probability 0.9 to `l23q8_restq4` evaluation.

## Preflight and screening

Run `preflight_bash` with `ROOT` set. Overlay the pinned trainer on the recorded Mindfall revision and verify SHA-256 `d7d3d361e6590ae0d975658373174444ac1e6eac84e5161a7f17a75ca8f48c45`. Local replay retained 94/9,488 abstentions (0.99073%) from 339/9,733. Check sampled exposure separately in the training summary. All 1,300 raw block targets survived packing and tokenization verbatim, with zero bare or truncated targets and a maximum of 189 tokens including EOS.

Train 100 steps and save every 20. Screen 60, 80, 40, then `adapter_final` (100). Keep 20 for diagnosis. Compare each checkpoint against s2v6 step 60 (250/500 Wu) and v7a final (Locked-120 0.2691 symbol, 0.2579 answer). Check GenCap-192, full Wu with HF `Qwen/Qwen2.5-14B-Instruct`, abstention, FA, contains-gold, knowledge update, temporal and multi-session scores. Inspect raw Locked-120 outputs for bare citations and unclosed fences.

The embedded `trial_db_knobs` passed `trial-db check --model bolt` with exit 0 and hash `6329bd8c16c22bbab4bcc826da33ee6c1129413f572b7313218a04836f46d8f4`.
