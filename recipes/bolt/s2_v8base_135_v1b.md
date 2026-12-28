# Bolt E4B Stage 2 | s2_v8base_135_v1b

The [recipe](s2_v8base_135_v1b.json) initializes rank 32, alpha 64 LoRA from `stage1_r32_text_teacher_v44bal7_v8base/checkpoint-135`. The parent weights have SHA-256 `1a5149b3c07243218146bf8ad2f60eb0b848d8361133e6c129ec1c4ddc9b3409`. The parent scored 37/40 GC, 255/500 Wu (51.00%), 23/30 on `_abs`, 5.96% FA, 0.3286/0.3173 RAG and 0.3387/0.3137 BF16 KV.

## Training and evaluation

Run `preflight_bash` with `ROOT` set to the worker root and a fresh output directory. It verifies the pinned inputs and creates `$OUT/v1b_mix.jsonl`. Use the exported variables with `bolt_argv.train`. The text-only run uses dropout 0.05, learning rate 5e-6, seed 217 and 45 steps of 16 microbatches. The base model supplies the plain anchor with weight and probability 0.60 and a 96-token limit. Anti-refusal weight is 0.22 at probability 0.65.

Evaluate `checkpoint-15`, `checkpoint-30` and `adapter_final` with the parent's prediction, judging, general capability and locked-120 commands. Prediction and judging use `prompt_text_rag`.

## Mix and CPU verification

| Component | Rows | Selection |
| --- | ---: | --- |
| Synthetic positives | 600 | 200 aggregation, 200 updates, 70 date calculations, 65 ordering, 65 recommendations |
| Replay positives | 1,728 | Source quotas use largest remainders and sampling without replacement. |
| Replay abstentions | 72 | 64 near-miss twins and 8 personal missing examples |

For #2192, aggregation and temporal reasoning each receive twice their original sampling weight and contribute 284 rows apiece. Other sources retain unit weight, including 102 OOD rows and 42 conflict rows. The mix excludes the terse supplement, retired external mixes, and counterfactual pairs. All 249 code answers survived packing and decoding verbatim, with a maximum of 232 tokens including EOS.

Sampling uses seed 217. The file shuffle uses seed 2639 to respect the trainer's cumulative abstention gate. The 3% pool cap retained all 2,400 rows. Across 45 simulated batches the trainer selected 180 synthetic rows and 540 replay rows, including 21 abstentions (2.92%). All 720 IDs were distinct.

| Artifact | SHA-256 |
| --- | --- |
| `student_v8base_synth600_v1.jsonl` | `7f149b257b351691dfa73c36b3094c924e994521005c0a79deb08d861f49226f` |
| `v1b_mix.jsonl` | `58be2061789a61669449665da4b997f0c9c72bb4eb80eeec9104a8b25febe5b6` |

## Launch guard

The canonical `config_hash` is `abb88c70eff51dad2d7925d7dc5e079df85602bb9ef56567f61a63be8603a76a`. The Bolt check returned exit 2 with `exact_dup=false` and `micro_sweep=false`. The sole guard was `HYP-009` for `--plain-anchor-teacher base`. The user authorized this specific override. The risk is regression on `code_01`.
