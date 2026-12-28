# Cascade 3 Stage 1 text teacher v9

[`cascade3_stage1_text_teacher_v44bal7_v9`](stage1_text_teacher_v44bal7_v9.json) synthesizes the causal lessons of [v5](stage1_text_teacher_v44bal5_v5.md) (`49.80%` Wu 2025, `15/30 _abs`), [v6](stage1_text_teacher_v44bal6_v6.md) (`39/40` GenCap, `0.3301/0.2725` Locked-120), and [v8](stage1_text_teacher_v44bal7_v8.md) (`100%` native `v44_balanced_v7`).

Causal diff established that v8's `-6.2pp` Wu regression vs v5 was an answer-quality regression at identical packed answer-session coverage (`452/470` at step 90), driven by slashing the four principal W21 reasoning sources by `62.9%` (`410 -> 152` per 45 steps) to make room for `215` standalone `personal_*` positives and dropping conflict rows (`40 -> 0`). Likewise, `61.6%` of v8's `-0.0582` Locked-120 symbol regression vs v6 came from Formal (`0.3241 -> 0.2237`) alongside `629` fewer symbol-weighted rows (`2,660` vs `3,289`), `gold_rank0_prob=0.125`, and raw instead of fenced code targets.

Training starts from fresh BF16 weights (`HYP-034`/`HYP-035` compliant). Attention uses rank 64, alpha 128 and peak LR `3.0e-5`. Mamba `in_proj` uses rank 16, alpha 32 and peak LR `1.2e-5`. AdamW warms up for 22 steps and decays to 10% by step 225 (`grad_accum=16`, `3,600` rows). Retention keeps v6's chat-matched 48-prompt plain anchor (`weight=0.50`, `prob=0.625`, `max_new_tokens=128`), empty-memory base KL (`0.20`, `prob=0.50`), forced bare-cite EOS UL (`0.50`, `prob=0.50`), token-2 abstention margin (`0.25`), `symbol_loss_weight=3.0`, and positive-only refusal-prefix UL (`0.25`, `1,770` total including `885` for "I cannot determine").

## Schedule

Each 45-step interval draws 720 rows without replacement (`3,495` from `p4_approach1_sft_v44_balanced_v7_docs_train.jsonl.gz` + `105` from `multidoc_conflict_sft_v3.jsonl`; zero standalone `personal_*`, and `v7_05994` excluded so `prefill=None`). Code targets use verbatim fenced blocks (`max_answer_with_eos=272`), `gold_rank0_prob=0.80`, and post-padding uniform 5-digit `[mem:<id>]` permutation (`HYP-018`).

| Group | Per interval | Total | Breakdown per interval |
|---|---:|---:|---|
| Fenced code blocks | 250 | 1,250 | 100 patches, 80 implementations, 70 declarations |
| W21 reasoning positives | 365 | 1,825 | 150 multi-session, 125 temporal, 45 preference, 45 knowledge update |
| Step 2 single-session | 60 | 300 | 40 user, 20 assistant |
| Matched near-miss twins | 24 | 120 | 12 positive twins, 12 negative twins (`60/3,600 = 1.67% <= 2.0%`) |
| Multi-doc conflict v3 | 21 | 105 | 7 latest, 7 temporal-session, 7 override-distractor |

## Verification

CPU replay (`V9_CPU_REPLAY_VERIFIED`) matched `expected_replay` with `60/3,600` abstentions (`1.67%`, strictly within `HYP-035`'s `2.0%` ceiling). The first citation had the minimum ID in `400/3,157` eight-document positives (`12.67%`, within `0.01` of `1/8`). All `1,250` fenced code blocks matched verbatim after packing and decoding (`1,218` multiline, `222` file heads, max `240/272` tokens incl. EOS, `0` truncated, `0` prefilled, `0` bare targets).

The ordered source-draw SHA-256 is `3beb5562caa4ec12a7dc9be2a65301d2630c944edec2bb6a5a350d57fee8fb7e` and the full packed schedule SHA-256 is `5f3a1515cf06c49d2d3756b53362313137da91f6214d249370ce7bc9f3f657df`. The trainer SHA-256 is `975f24e6a8e0b7dcb87c9520887c22da15259b8e3b328d53e5ba5d1a57e252c7`.

The registry guard (`trial-db check --model cascade3_30b`) passed with exit `0` and canonical config hash `2e78005c8622250bee0f48d29e9f7ff47983c4b8b175603713744e44a6738608` (`exact_dup=false`, `micro_sweep=false`).

Set `RUN` to the mirrored trainer directory, `DATA_DIR` to the `v44_balanced_v7` release directory, `MINDFALL_TRAIN` to the Mindfall train checkout and `CPU_PYTHON` to the CPU replay interpreter.

```bash
export PYTHONPATH="$MINDFALL_TRAIN"
python3 -m py_compile "$RUN/cascade3_s1_v9.py"
"$CPU_PYTHON" "$RUN/cascade3_s1_v9.py" --cpu-replay --train-data "$DATA_DIR"
./target/release/trial-db check --model cascade3_30b --knobs-json @recipes/cascade3/stage1_text_teacher_v44bal7_v9.json
```

## Promotion

Evaluate 45, 90, 135, 180 and 225 (`adapter_final`). Require all gates at one checkpoint.

- Wu 2025 with HF Qwen2.5-14B requires 500 valid judgments, zero invalid, at least 255 correct (`51.0%`), at least `12/30` correct abstentions and at most `23/470` false abstentions (`4.89%`). Prefer `260+` (`15+` abstentions, `<= 18` FA).
- GenCap at 128 tokens requires `>= 37/40` (prefer `39/40`).
- Locked-120 on `prompt_text_rag` requires symbol F1 `>= 0.280` (target `0.320`), answer F1 `>= 0.315` (target `0.320`), abstention accuracy `>= 0.950`, and zero invalid citations, bare citations, unclosed blocks, or nested blocks.
