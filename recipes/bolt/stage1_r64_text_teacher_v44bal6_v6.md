# Bolt E4B Stage 1 | Text teacher v6

Run the [teacher recipe](stage1_r64_text_teacher_v44bal6_v6.json) on non-preemptible `npG4-uk6` alongside v8a. Start from BF16 base with full LoRA (rank 64, alpha 128), `fa_5_11_17_23`, text RAG only, LR 5e-5, 180 steps and saves every 45. Only the student uses KV quantization.

## Calibration

Keep the v5 frozen v2/checkpoint-90 plain anchor (weight 0.45, probability 0.50, 96 tokens). At step 90, v5 scored 38/40 GenCap but answered just 1/30 abstention questions correctly. Reduce anti-refusal weight from 0.25 to 0.15 and probability from 0.75 to 0.50. Exclude access phrases. Keep the 1% joint cap under HYP-023/024. Returning to v3's 1.5% cap would exceed that budget, and v3 reached 6.17% FA.

The native v6 main file contributes 8,575 rows. Add 576 OOD rows and 240 conflict rows remapped with seed 53 and repeated twice. No CF rows enter training. The trainer retained 93/9,385 abstentions (0.99094%) from 339/9,631. These are pool counts. Check actual exposure in the training summary.

## Verification and selection

Run `preflight_bash` with `ROOT` set before training. The recorded Mindfall revision needs the updated trainer overlay. Verify SHA-256 `d7d3d361e6590ae0d975658373174444ac1e6eac84e5161a7f17a75ca8f48c45`. The local replay preserved 1,300/1,300 raw block answers through packing and tokenization, including 500 patches, 450 implementations and 350 declarations. The longest answer took 189 tokens including EOS. Zero answers were bare or truncated.

Screen steps 90, 135, 180 (`adapter_final`) and 45. Aim for 270/500 Wu and 38/40 GenCap. Require every gate on one checkpoint before using it for v8b.

- GenCap-192 must reach 37/40.
- Use HF `Qwen/Qwen2.5-14B-Instruct` for 500 valid Wu judgments with zero invalid. Require at least 268 correct, 15/30 on `_abs`, at most 23/470 false abstentions (5% ceiling) and at least 191/470 containing gold.
- Score `prompt_text_rag` on all 120 Locked cases at 256 tokens. Require symbol and answer F1 each at least 0.320, abstention at least 0.950, and zero bare citations, invalid citations or unclosed fences. Fast arms would skip this arm.

The embedded `trial_db_knobs` passed `trial-db check --model bolt` with exit 0 and hash `8db41c15beb6ddbacf2f598511c17946aee5f8ccddfdded575d5698d18230680`.
