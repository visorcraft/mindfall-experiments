# Fresh Bolt rank 32 on v44 balanced v4

Use the original unrotated `nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-BF16` at Mindfall revision `70fc3fb090145755c9c881dc0f1d63a71aac046c`. The [JSON recipe](direct_r32_kv70_text30_v44bal4.json) pins the training arguments and CPU counts. Start without an adapter or distillation teacher. The frozen base supplies both retention anchors. All adapter layers use the same learning rate.

## Run

Set `ROOT` to the worker root and activate the training environment. Stage the model, trainer and five data files as shown below. The main archive contains 7,453 rows. The OOD file contains 288 pairs (576 rows). The trainer samples the 240 conflict examples twice.

```bash
set -euo pipefail
: "${ROOT:?Set ROOT to the worker root}"
T="$ROOT/mindfall/train"
D="$ROOT/data"
V="$D/v44_balanced_v4"
B="$ROOT/models/bolt_e4b_bf16"
OUT="$ROOT/runs/direct_r32_kv70_text30_v44bal4"
(cd "$D" && sha256sum --check - <<'SHA'
1df78ad39bec9a91b44852113d6bb801c292f16cedf797659cb977fe5d048e8e  v44_balanced_v4/multidoc_conflict_sft_v2.jsonl
93602fa8d581d29189d74442e04f249304f5773fdcf3fccfb7dd467bf4c32605  v44_balanced_v4/ood288.jsonl
af971c0f1effac90e8ccb7dc20d655784ac1889e7a3a011e7ac27836b5af369c  v44_balanced_v4/p4_approach1_sft_v44_balanced_v4_docs_train.jsonl.gz
2dcab8ff90b19d060cbff59c5efbd49c08da454e21a8f83ffda2839d2995ced5  v5_data/v5_cf_docs_train.jsonl
89b7d962e6895dd16b6d13f55a83cc9227b6b97f5105c347face22b4b239c76f  v5_data/v5_cf_bank.jsonl.gz
SHA
)
test ! -e "$OUT"
mkdir -p "$OUT"
python -u "$T/train_approach2_mongrel_kv_lora.py" \
  --model "$B" \
  --scope fa_5_11_17_23 \
  --bf16 \
  --seed 260 \
  --train-data "$V/p4_approach1_sft_v44_balanced_v4_docs_train.jsonl.gz" "$V/ood288.jsonl" \
  --extra-sft-jsonl "$V/multidoc_conflict_sft_v2.jsonl" \
  --extra-sft-upsample 2 \
  --cf-train-data "$D/v5_data/v5_cf_docs_train.jsonl" \
  --cf-bank-data "$D/v5_data/v5_cf_bank.jsonl.gz" \
  --cf-mix-ratio 0.115 \
  --cf-unlikelihood-weight 0.10 \
  --text-rag-mix-ratio 0.3125 \
  --require-document-memory \
  --max-abstain-frac 0.030 \
  --quantize-kv-prob 1.0 \
  --quantize-kv-layer-bits 23:8,5:4,11:4,17:4 \
  --max-doc-tokens 2048 \
  --max-qa-tokens 1024 \
  --use-eval-packer \
  --doc-pack-order u_shape \
  --doc-pack-order-prob 0.9 \
  --u-shape-pad-distractors-to 8 \
  --u-shape-pad-prob 0.85 \
  --u-shape-pad-gold-rank0-prob 0.85 \
  --lora-r 32 \
  --lora-alpha 64 \
  --lora-dropout 0.05 \
  --teacher-kl-weight 0 \
  --max-steps 150 \
  --save-steps 30 \
  --grad-accum-steps 16 \
  --fill-grad-accum \
  --lr 5e-5 \
  --warmup-ratio 0.05 \
  --weight-decay 0.01 \
  --grad-clip 1.0 \
  --global-attn-lr-mult 1 \
  --plain-anchor-weight 0.18 \
  --plain-anchor-prob 0.35 \
  --plain-anchor-teacher base \
  --empty-anchor-weight 0.25 \
  --empty-anchor-base-teacher \
  --anchor-prob 0.35 \
  --symbol-loss-weight 3.5 \
  --anti-bare-cite-eos-weight 0.35 \
  --anti-bare-cite-cf-prob 0.30 \
  --anti-refusal-weight 0.15 \
  --anti-refusal-prob 0.75 \
  --anti-refusal-include-access-phrases \
  --output-dir "$OUT"
```

## CPU replay

Seed 260 produced 2,400 committed microbatches from 2,410 attempts. The abstention cap skipped 10. Packing and length checks skipped zero. Each update used 11 KV and 5 text slots, totaling 1,650 KV and 750 text (68.75% and 31.25%).

| Step | Cumulative abstentions |
| ---: | ---: |
| 30 | 10 |
| 60 | 26 |
| 90 | 42 |
| 120 | 55 |
| 150 | 69 |

Across 22 code templates, 451 draws covered 147 git, 162 SWE and 142 exact-symbol tasks. The 283 v5 draws included 71 current A and 72 override B examples with 7 complete A/B scenarios. 145 OOD draws resolved forbidden-token targets for unlikelihood.

The replay assumes finite optimizer windows and a complete plain-anchor cache. Evaluate each checkpoint separately on LongMemEval-S. Require at least 9 correct abstentions out of 30 and at most 5% false abstentions across 470 answerable items at the same checkpoint. GPU training and these quality gates remain pending.
