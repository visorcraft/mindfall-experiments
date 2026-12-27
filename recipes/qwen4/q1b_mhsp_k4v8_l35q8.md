# Qwen4 Q1B ckpt50 provenance

[Recipe index](../README.md) · [Machine recipe](q1b_mhsp_k4v8_l35q8.json)

**Batch 10, 50 updates.** The standard MHSP arm scored 287/499 (57.52%) on Wu 2025, with one invalid judgment out of 500. Counting it wrong gives 57.40%. Text RAG scored 277/500. MHSP got 25/30 on _abs but falsely abstained on 28.72% of answerable items. GenCap was 35/40 originally and 36/40 with the Markdown scoring fix. Preserve both scores.

Locked-120 returned symbol F1 0.1942, answer F1 0.1872 and abstention accuracy 0.6000, below the F1 floors of 0.3293 and 0.315. HotpotQA-500 returned 0.1078 answer F1, 0 EM and 84.6% contains-gold. The original benchmark arm establishes K4V8/L35Q8 performance. Only the certification runs explicitly test MHSP v2 recurrent compression.

## Lineage and scope

Use `Qwen/Qwen4-35B-A3B` revision `c93e56b88723044caa5fb44d752795e41f7a0cc8`, BF16, thinking disabled, reasoning effort off, EOS 248046. Start with Q1 clean text RAG from `qwen4_clean_and_q1b.py`. Load it unmerged as trainable default and frozen teacher. Its weights match the archived ckpt50 teacher byte for byte. Disabling adapters exposes the stock anchor model.

Train 1,720,320 parameters, QSA q/k/v/o_proj only, rank 8, alpha 16, dropout 0, no bias, layers 3, 7, 11, 15, 19, 23, 27, 31, 35, 39. Freeze GDN, experts, router, indexer and CPU-resident ple_embedding. Use the Batch 10 VJP helpers (aaeeadb), FLA and cache-safe MLP checkpointing. Quantize QSA snapshots with probability 0.85 in symmetric groups of 32, K4V8 except K8V8 at layer 35. MHSP v2 stores FP32 recurrent state as int8_g32 and restores it for use. Preserve convolution, indexer and token history.

## Training

Stage Batch 10 code in `code_b10`. Source the two commercial-clean B10 files by their exact names below. They were absent from the local data backup. The command spells out the effective train_summary.json values, including defaults. The loader logged 16,106 SFT + 848 CF. Its fixed 4% base cap retained 669 abstentions in 16,730 rows. Add 4 of 16 examples from the 936-row stratified crown pool per update. Use AdamW, five warmup steps and cosine decay to 10% of peak. Save checkpoint-25 and adapter_final at 50.

Keep clean-support KL at 0.35 against frozen Q1 for historical replay (740 applications). It can reinforce refusals. Teacher and same-path KL are zero. Empty KL uses stock weights. There are 48 plain anchors with up to 40 generated tokens. The final logged loss was 1.2974 with 19 abstention Brier and token-two events over the run.

## Worker setup

Export ROOT as an absolute worker root. Use fresh run directories, the pinned adapters and the original tokenizer. Verify stored bytes against the JSON hashes. In staged certification scripts, rebase both the fixed ROOT and sys.path insertion to this worker. Run the following blocks in one Bash shell.

```bash
set -euo pipefail
cd "${ROOT:?Set ROOT first}"
sha256sum --check - <<'SHA'
de32db8ed9cfcbf94f0cb477741bcaac82ce7b9dcfef7f7cbc6f67835630f15b  data/v43_fixed/p4_approach1_sft_v4_train.jsonl.gz
5d9f4d943ba03b55969a2e6929599106ea1b6ab55d07d0513535bf333f8d2094  data/v5_data/v5_cf_train.jsonl
89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f  data/v5_data/v5_cf_bank.jsonl.gz
SHA
```

## Training commands

```bash
python -u "$ROOT/code_b10/qwen4_q1b_batch10.py" \
  --model-path "$ROOT/models/qwen4_35b_a3b" \
  --init-adapter "$ROOT/runs/qwen4_b6_clean_and_q1b/q1_clean_text_rag_from_base/adapter_final" \
  --train-data "$ROOT/data/v43_fixed/p4_approach1_sft_v4_train.jsonl.gz" \
  --cf-train-data "$ROOT/data/v5_data/v5_cf_train.jsonl" \
  --cf-bank-data "$ROOT/data/v5_data/v5_cf_bank.jsonl.gz" \
  --extra-sft-jsonl "$ROOT/data/b10/b10_extra_1x.jsonl" \
  --extra-sft-upsample 1 \
  --nearmiss-prose-qa-jsonl "$ROOT/data/b10/b10_commercial_crown_mix.jsonl" \
  --nearmiss-prose-qa-batch-fraction 0.25 \
  --cf-mix-ratio 0.05 \
  --max-doc-tokens 1280 \
  --max-qa-tokens 768 \
  --doc-pack-order u_shape \
  --doc-pack-order-prob 0.9 \
  --normalize-train-mem-headers \
  --u-shape-pad-distractors-to 8 \
  --u-shape-pad-prob 0.8 \
  --u-shape-pad-gold-rank0-prob 0.8 \
  --require-system-prompt \
  --symbol-loss-weight 2.5 \
  --teacher-kl-weight 0.0 \
  --privileged-clean-support-kl-weight 0.35 \
  --same-path-rag-kl-weight 0.0 \
  --same-path-rag-kl-prob 0.0 \
  --base-kl-anchor-weight 0.2 \
  --empty-anchor-base-teacher \
  --plain-anchor-weight 0.2 \
  --anchor-prob 0.3 \
  --quantize-qsa-prob 0.85 \
  --quantize-qsa-k-bits 4 \
  --quantize-qsa-v-bits 8 \
  --quantize-qsa-l35-bits 8 \
  --anti-bare-cite-eos-weight 0.35 \
  --hard-pos-brier-weight 0.05 \
  --hard-pos-brier-post-cite-weight 0.05 \
  --abstain-brier-weight 0.4 \
  --abstain-token2-margin-weight 0.4 \
  --concise-prose-onset-weight 0.35 \
  --concise-prose-onset-max-body-words 4 \
  --concise-prose-direct-eos-weight 0.2 \
  --concise-prose-direct-eos-max-body-words 8 \
  --long-ans-anti-eos-weight 0.25 \
  --long-ans-anti-eos-min-words 9 \
  --lr 2e-06 \
  --weight-decay 0.01 \
  --max-grad-norm 1.0 \
  --max-steps 50 \
  --save-steps 25 \
  --grad-accum-steps 16 \
  --warmup-ratio 0.1 \
  --log-steps 1 \
  --use-fla-kernels \
  --seed 1042 \
  --device cuda:0 \
  --output-dir "$ROOT/runs/qwen4_q1b_batch10/train"
```

## Evaluation

Stage the final default adapter as `adapters/q1b_ckpt50`. GenCap, Locked and Hotpot commands reconstruct the Batch 10 evaluation from its reports and parser. The original shell invocation was unavailable. LongMemEval and the HF judge follow `q4_q1b_eval_pipeline.py` with code_s21. The two certification scripts take no flags and share a fixed output directory. Start clean and retain the separate lg_nat report.

```bash
python -u "$ROOT/code_b10/hybrid_eval_suite.py" \
  --family qwen4 \
  --benchmark gencap \
  --model-path "$ROOT/models/qwen4_35b_a3b" \
  --adapter-path "$ROOT/runs/qwen4_q1b_batch10/train/adapter_final" \
  --arms prompt_text_rag \
  --output-dir "$ROOT/runs/qwen4_q1b_batch10/eval_gencap_ckpt50"

python -u "$ROOT/code_b10/hybrid_eval_suite.py" \
  --family qwen4 \
  --benchmark locked120 \
  --model-path "$ROOT/models/qwen4_35b_a3b" \
  --adapter-path "$ROOT/runs/qwen4_q1b_batch10/train/adapter_final" \
  --arms prompt_text_rag,mhsp_k4v8_l35q8 \
  --locked-eval "$ROOT/data/locked_120_chat.jsonl" \
  --retrieval-manifest "$ROOT/data/locked_120_rust_tiered_v1.jsonl" \
  --manifest "$ROOT/manifests/p2_locked_eval_v1_corpus.jsonl.gz" \
  --max-doc-tokens 2048 \
  --max-new-tokens 256 \
  --output-dir "$ROOT/runs/qwen4_q1b_batch10/eval_locked120_ckpt50"

python -u "$ROOT/code_b10/hybrid_eval_suite.py" \
  --family qwen4 \
  --benchmark hotpotqa \
  --model-path "$ROOT/models/qwen4_35b_a3b" \
  --adapter-path "$ROOT/runs/qwen4_q1b_batch10/train/adapter_final" \
  --arms prompt_text_rag,mhsp_k4v8_l35q8 \
  --manifest "$ROOT/data/hotpotqa_500.jsonl" \
  --retriever-dir "$ROOT/ckpts/p2_retriever" \
  --top-k 8 \
  --max-doc-tokens 2048 \
  --max-new-tokens 128 \
  --max-examples 500 \
  --output-dir "$ROOT/runs/qwen4_q1b_batch10/eval_hotpot500_ckpt50"

python -u "$ROOT/code_s21/hybrid_eval_suite.py" \
  --family qwen4 \
  --benchmark longmemeval \
  --model-path "$ROOT/models/qwen4_35b_a3b" \
  --adapter-path "$ROOT/adapters/q1b_ckpt50" \
  --arms prompt_text_rag,mhsp_k4v8_l35q8 \
  --retriever-dir "$ROOT/ckpts/p2_retriever" \
  --top-k 8 \
  --max-doc-tokens 2048 \
  --max-new-tokens 128 \
  --max-examples 500 \
  --output-dir "$ROOT/runs/qwen4_q1b_eval_pre2/eval_lme500_q1b_ckpt50"

python -u "$ROOT/code_s21/eval_longmemeval_s.py" \
  --judge-predictions "$ROOT/runs/qwen4_q1b_eval_pre2/eval_lme500_q1b_ckpt50/longmemeval_s_traces.jsonl" \
  --judge-backend hf \
  --judge-model Qwen/Qwen2.5-14B-Instruct \
  --judge-arms prompt_text_rag,mhsp_k4v8_l35q8 \
  --judge-baseline-arm prompt_text_rag \
  --bf16 \
  --output-dir "$ROOT/runs/qwen4_q1b_eval_pre2/judge_q1b_ckpt50_qwen14b"

python -u "$ROOT/runs/q1b_suite1_and_mhsp_v2_parity.py"

python -u "$ROOT/runs/q1b_mhsp_v2_lg_nat_parity_only.py"
```

## Certification findings

Suite 1 used 50 scenarios × 12 conditions on each of same_dist and ood_format, with memory off, unguarded v1, unguarded v2 and front-gated v2. On each split the front gate leaked **0/100** on adversarial probes and **0/100** on forged headers. This describes those probes only. Unguarded v2 leaked 39/100 and 32/100 respectively on adversarial probes, and 42/100 and 27/100 on forged headers.

Both parity verdicts failed. On eight distinct documents the M-matched native split check had zero FP logit difference, bit-exact codec and identical reused/fresh v2. V2 versus v1 had minimum cosine 0.950144, mean 0.962032 and top-1 agreement 6/8. V2 versus native reached minimum cosine 0.936072 and top-1 agreement 7/8. The corrected gate requires ≥0.995 and 8/8. Keep the front gate mandatory. Full parity, invalid judgment, false abstention, Locked-120 and unguarded leaks remain open.
