# Cascade 3 C2A ckpt90 provenance

[Recipe index](../README.md) · [Machine recipe](c2a_w21_antifa_v2.json)

**cascade3_c2a_w21_antifa_v2, ckpt90.** The CHSP v2 arm scored 236/500 (47.20%, inv=0) on Wu 2025 versus 245/500 for text RAG. It got 20/30 on _abs and falsely abstained on 72/470 (15.32%). GenCap was 38/40. Locked-120 symbol F1 was 0.2021, answer F1 0.2023 and abstention accuracy 0.9583. False abstention and both F1 scores miss the [promotion gates](c2b_v44bal4.md#promotion-gates). Full Suite 1 and CHSP v2 parity have no confirmed pass.

## Lineage and scope

Use `nvidia/Nemotron-Labs-Cascade-3-30B-A3B` in BF16, thinking disabled, no reasoning-effort argument, EOS 11. Follow the C1C adapter config over the generic attention-only family preset. Train 47 LoRA modules (2,129,152 parameters, dropout 0, no bias). Attention q/k/v/o_proj at layers 5, 12, 19, 26, 33 and 42 use rank 8 and alpha 16. Only in_proj in each of 23 Mamba-2 blocks uses rank 4 and alpha 8. Freeze all base weights including experts, router, conv1d, out_proj, A_log and dt_bias.

Use hybrid-state VJP with cache-safe MoE and Mamba scan checkpointing. Quantize KV with probability 0.85 in symmetric groups of 32, K8V4 except K4V8 at layer 5. CHSP v2 also stores recurrent state as int8_g32, preserving convolution state. Stage the v2-aware hybrid_eval_suite.py from code_c2a. The older evaluator lacks the environment switch.

Use saved-answer CE, symbol weight 2.5, teacher KL = priv_kl = same-path KL = 0, both concise losses off. Keep Brier, token-two margin, anti-bare-citation EOS and long-answer protection as specified below. Use 48 plain anchors (192 tokens), stock empty teacher, anchor probability 0.35. The recorded defaults are 1,536 document and 768 QA tokens, required system prompt, normalized headers, u_shape probability 0.90, padding to eight with probability 0.80 and gold rank zero probability 0.80, weight decay 0.01 and gradient clipping 1.0.

## Actual restart history

The launcher scheduled 90 updates from C1C ckpt60. Preemption stopped that schedule after 60. Preserve the 90-step horizon for the first leg. The first command directs its output to the archival name used by the restart. Use its checkpoint-60, never its adapter_final, for the second command. Restart from adapter weights with a fresh 30-step schedule and seed 6245. The new checkpoint-15 is global step 75 and adapter_final is step 90.

The restart logged 15,446 SFT + 813 CF. After capping, the base pool held 317 abstentions in 15,897 and W21 held 48 in 2,448, eight draws each per update. The final 480 draws included 8 abstention events, 472 refusal and prefix UL events and zero privileged KL events. Final loss was 1.1494.

## Refusal penalties

The C2A log records these 12 multi-token entries. Preserve the pivot and penalize only the suffix, including its initial space where present. The JSON retains the exact strings.

| ul_k | Full prefix | Penalized suffix |
| ---: | --- | --- |
| 0 | `I do not have access to personal information` | ` do not have access to personal information` |
| 0 | `I don't have access to your personal information` | ` don't have access to your personal information` |
| 0 | `I cannot access your personal information` | ` cannot access your personal information` |
| 0 | `As an AI, I do not have access to personal information` | ` an AI, I do not have access to personal information` |
| 5 | `Based on the provided context, I cannot determine` | ` I cannot determine` |
| 2 | `The provided context does not contain` | ` does not contain` |
| 2 | `The provided context does not include` | ` does not include` |
| 1 | `The context does not contain` | ` does not contain` |
| 0 | `I'm sorry, but I don't have` | `'m sorry, but I don't have` |
| 0 | `I'm sorry, but I cannot` | `'m sorry, but I cannot` |
| 0 | `I'm unable to determine` | `'m unable to determine` |
| 0 | `I’m unable to determine` | `’m unable to determine` |

## Trainer requirement

`cascade3_c2a_pipeline.py` invokes `code_c2a/cascade3_c2a_s2.py`. The surviving launcher, command log and parsed summary establish the historical flags. The trainer source was missing from the backup. Neither `cascade3_clean_and_c1b.py` nor `cascade3_c1d_s2.py` implements this exact loss and cap combination. Stage the original trainer before replay.

## Worker setup

Export ROOT as an absolute worker root. Use fresh run directories, the pinned adapters and the original tokenizer. Verify stored bytes against the JSON hashes. In staged certification scripts, rebase both the fixed ROOT and sys.path insertion to this worker. Run the following blocks in one Bash shell.

```bash
set -euo pipefail
cd "${ROOT:?Set ROOT first}"
export PYTHONPATH="$ROOT/code_c2a"
sha256sum --check - <<'SHA'
de32db8ed9cfcbf94f0cb477741bcaac82ce7b9dcfef7f7cbc6f67835630f15b  data/v43_fixed/p4_approach1_sft_v4_train.jsonl.gz
5d9f4d943ba03b55969a2e6929599106ea1b6ab55d07d0513535bf333f8d2094  data/v5_data/v5_cf_train.jsonl
89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f  data/v5_data/v5_cf_bank.jsonl.gz
cbb850bd6d1eb3ec0db9426547694b71db722deadeba660d50b5b7cc95078700  data/w21/w21_reasoning_and_nearmiss_abs_2700.jsonl
87573653eb93bd2e949bcaff033367ceb25cc3508d710bdbd66aef117745689e  adapters/c1c_ckpt60/adapter_model.safetensors
SHA
```

## Training commands

```bash
python -u "$ROOT/code_c2a/cascade3_c2a_s2.py" \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --init-adapter "$ROOT/adapters/c1c_ckpt60" \
  --train-data "$ROOT/data/v43_fixed/p4_approach1_sft_v4_train.jsonl.gz" \
  --cf-train-data "$ROOT/data/v5_data/v5_cf_train.jsonl" \
  --cf-bank-data "$ROOT/data/v5_data/v5_cf_bank.jsonl.gz" \
  --nearmiss-prose-qa-jsonl "$ROOT/data/w21/w21_reasoning_and_nearmiss_abs_2700.jsonl" \
  --nearmiss-prose-qa-batch-fraction 0.50 \
  --cf-mix-ratio 0.05 \
  --max-abstain-frac 0.02 \
  --max-steps 90 \
  --save-steps 30 \
  --grad-accum-steps 16 \
  --attn-lr 1e-5 \
  --mamba-lr 4e-6 \
  --warmup-ratio 0.10 \
  --quantize-kv-prob 0.85 \
  --privileged-clean-support-kl-weight 0.0 \
  --same-path-rag-kl-weight 0.0 \
  --hard-pos-brier-weight 0.25 \
  --hard-pos-brier-post-cite-weight 0.35 \
  --hard-pos-anti-refusal-ul-weight 0.40 \
  --anti-refusal-include-access-phrases \
  --abstain-brier-weight 0.25 \
  --abstain-token2-margin-weight 0.30 \
  --anti-bare-cite-eos-weight 0.50 \
  --symbol-loss-weight 2.5 \
  --concise-prose-onset-weight 0.0 \
  --concise-prose-direct-eos-weight 0.0 \
  --long-ans-anti-eos-weight 0.20 \
  --long-ans-anti-eos-min-words 9 \
  --base-kl-anchor-weight 0.15 \
  --empty-anchor-base-teacher \
  --plain-anchor-weight 0.20 \
  --plain-anchor-max-new-tokens 192 \
  --seed 6244 \
  --output-dir "$ROOT/runs/cascade3_c2a_w21_antifa_v2/train_saved_preempt"

python -u "$ROOT/code_c2a/cascade3_c2a_s2.py" \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --init-adapter "$ROOT/runs/cascade3_c2a_w21_antifa_v2/train_saved_preempt/checkpoint-60" \
  --train-data "$ROOT/data/v43_fixed/p4_approach1_sft_v4_train.jsonl.gz" \
  --cf-train-data "$ROOT/data/v5_data/v5_cf_train.jsonl" \
  --cf-bank-data "$ROOT/data/v5_data/v5_cf_bank.jsonl.gz" \
  --nearmiss-prose-qa-jsonl "$ROOT/data/w21/w21_reasoning_and_nearmiss_abs_2700.jsonl" \
  --nearmiss-prose-qa-batch-fraction 0.50 \
  --cf-mix-ratio 0.05 \
  --max-abstain-frac 0.02 \
  --max-steps 30 \
  --save-steps 15 \
  --grad-accum-steps 16 \
  --attn-lr 3.72e-6 \
  --mamba-lr 1.49e-6 \
  --warmup-ratio 0.05 \
  --quantize-kv-prob 0.85 \
  --privileged-clean-support-kl-weight 0.0 \
  --same-path-rag-kl-weight 0.0 \
  --hard-pos-brier-weight 0.25 \
  --hard-pos-brier-post-cite-weight 0.35 \
  --hard-pos-anti-refusal-ul-weight 0.40 \
  --anti-refusal-include-access-phrases \
  --abstain-brier-weight 0.25 \
  --abstain-token2-margin-weight 0.30 \
  --anti-bare-cite-eos-weight 0.50 \
  --symbol-loss-weight 2.5 \
  --concise-prose-onset-weight 0.0 \
  --concise-prose-direct-eos-weight 0.0 \
  --long-ans-anti-eos-weight 0.20 \
  --long-ans-anti-eos-min-words 9 \
  --base-kl-anchor-weight 0.15 \
  --empty-anchor-base-teacher \
  --plain-anchor-weight 0.20 \
  --plain-anchor-max-new-tokens 192 \
  --seed 6245 \
  --output-dir "$ROOT/runs/cascade3_c2a_w21_antifa_v2/train"
```

## Evaluation

The original pipeline evaluates 90, 60, 30 in that order. Use a distinct directory per checkpoint. Run the HF judge against both arms and check the coverage fields directly. The wrapper can warn and still select an incomplete report. Run certification only on the selected candidate. Its label and output directory must match that adapter.

```bash
MINDFALL_CHSP_V2=1 python -u "$ROOT/code_c2a/hybrid_eval_suite.py" \
  --family cascade3 \
  --benchmark locked120 \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --adapter-path "$ROOT/runs/cascade3_c2a_w21_antifa_v2/train/adapter_final" \
  --arms prompt_text_rag,chsp_k8v4_l5k4v8 \
  --locked-eval "$ROOT/data/locked_120_chat.jsonl" \
  --retrieval-manifest "$ROOT/data/locked_120_rust_tiered_v1.jsonl" \
  --manifest "$ROOT/manifests/p2_locked_eval_v1_corpus.jsonl.gz" \
  --max-doc-tokens 2048 \
  --max-new-tokens 256 \
  --output-dir "$ROOT/runs/cascade3_c2a_w21_antifa_v2/eval/locked120_ckpt90_chspv2"

MINDFALL_CHSP_V2=1 python -u "$ROOT/code_c2a/hybrid_eval_suite.py" \
  --family cascade3 \
  --benchmark gencap \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --adapter-path "$ROOT/runs/cascade3_c2a_w21_antifa_v2/train/adapter_final" \
  --arms prompt_text_rag \
  --output-dir "$ROOT/runs/cascade3_c2a_w21_antifa_v2/eval/gencap_ckpt90"

MINDFALL_CHSP_V2=1 python -u "$ROOT/code_c2a/hybrid_eval_suite.py" \
  --family cascade3 \
  --benchmark longmemeval \
  --model-path "$ROOT/models/cascade3_30b_a3b" \
  --adapter-path "$ROOT/runs/cascade3_c2a_w21_antifa_v2/train/adapter_final" \
  --arms prompt_text_rag,chsp_k8v4_l5k4v8 \
  --retriever-dir "$ROOT/ckpts/p2_retriever" \
  --top-k 8 \
  --max-doc-tokens 2048 \
  --max-new-tokens 128 \
  --max-examples 500 \
  --output-dir "$ROOT/runs/cascade3_c2a_w21_antifa_v2/eval/lme500_ckpt90_chspv2"

python -u "$ROOT/code_c2a/eval_longmemeval_s.py" \
  --judge-predictions "$ROOT/runs/cascade3_c2a_w21_antifa_v2/eval/lme500_ckpt90_chspv2/longmemeval_s_traces.jsonl" \
  --judge-backend hf \
  --judge-model Qwen/Qwen2.5-14B-Instruct \
  --judge-arms prompt_text_rag,chsp_k8v4_l5k4v8 \
  --judge-baseline-arm prompt_text_rag \
  --bf16 \
  --output-dir "$ROOT/runs/cascade3_c2a_w21_antifa_v2/eval/judge_ckpt90_qwen14b"

python -u "$ROOT/runs/c2a_suite1_and_chsp_v2_parity.py" \
  --adapter-path "$ROOT/runs/cascade3_c2a_w21_antifa_v2/train/adapter_final" \
  --output-dir "$ROOT/runs/cascade3_c2a_w21_antifa_v2/eval/cert_suite1_chsp_v2_ckpt90" \
  --label c2a_ckpt90
```
