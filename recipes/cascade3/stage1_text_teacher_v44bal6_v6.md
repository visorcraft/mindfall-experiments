# Cascade 3 Stage 1 plain-text teacher v6

[Machine-readable recipe](stage1_text_teacher_v44bal6_v6.json) for `cascade3_stage1_text_teacher_v44bal6_v6`. The CPU replay and registry check passed. Qualification requires fresh GPU results from one checkpoint.

## Evidence from v5

| Step | v3 GenCap misses | v5 GenCap misses | v5 Locked false abstentions / missed abstentions | Git / SWE symbol F1 |
|---|---|---|---|---|
| 45 | code_03, code_04, if_04 | code_03, if_04, if_05, if_09 | 0 / 2 | .1338 / .0899 |
| 90 | code_03, if_04 | code_03, if_03, if_04, if_05 | 6 / 1 | .1222 / .0769 |
| 135 | if_04 | code_01, code_03, if_04, if_05 | 9 / 1 | .1280 / .0676 |
| 180 | code_03, if_04 | 36/40 reported, items unavailable | unavailable | unavailable |

At steps 45 through 135, v5 repeatedly gave three words for the four-word minimum in `if_05` (“GOOD BOY DOG”). All v3 checkpoints passed it. The fourth miss rotated between a final period after the required suffix, four words instead of six, and a truncated explanation that already identified the right values. The reverse Python slice and constrained greeting also troubled v3. The v5 run used 1,440 plain anchors, but its empty-memory helper instructed the model to abstain when uncertain and added a question label. All 48 v6 disjoint anchors now match the GenCap chat rendering token for token, using only the built-in training prompts. The rank change and curriculum changed together. These observations cannot isolate an LR effect.

The v5 training summary records 576 fenced examples and zero Git evolution or SWE resolution examples. The Locked decline tracks excess refusals. At 135 the nine false refusals comprised four LongMemEval, two Git, two MemoryAgentBench and one formal example. SWE symbol F1 fell even with zero SWE false refusals at 135. The raw evidence and domain mix target this separate copying problem.

The generation scorer flagged 10, 18 and 31 false abstentions at 45, 90 and 135. At 135, 26 began with “I cannot determine”, including 24 with the canonical opening. Temporal questions contributed 16 and multi-session questions 13. Of 242 valid answerable errors, 31 were refusals, 17 other errors lacked a packed answer-session hit and 194 other errors had a hit. A hit does not establish complete support. One knowledge-update judgment was invalid. At 90 the same three counts were 18, 17 and 206. Reducing false refusals alone is unlikely to deliver the full gain.

The supplied Wu results rose from 241/500 to 243/499 to 249/500. The reported multi-session gain from 32.33% to 39.85% motivates another interval. Step 180 had 24 false abstentions and 15 correct abstention judgments according to the run owner. Its local GenCap directory was empty and Locked, generation and judge traces were absent during review. No item-level attribution is inferred for it.

## Training decision

Keep CHSP v2 geometry across 24 attention projections at rank 64 and alpha 128 and 23 Mamba in_proj modules at rank 16 and alpha 32. A meta-device build verified 12,252,160 trainable parameters. The v5 recipe's older adapter summary disagrees with its actual trainer and log.

Train 225 steps with 16 examples per step. Peak attention LR is 2.1e-5, approximately the old 3e-5 divided by the square root of two. Peak Mamba LR is 1e-5. The longer cosine schedule partially offsets these reductions. Plain KL uses weight .50, probability .625 and 128 generated tokens. Empty-context KL remains .20 at .50 probability. These are experimental retention settings.

Each 45-step interval uses 100 patches, 90 implementations, 70 declarations, 35 Git, 35 SWE, 200 multi-session, 87 temporal, 25 preference, 30 knowledge-update, 20 user and 12 assistant questions plus eight matched answerable and eight missing-evidence twins. This spends 3,600 of 8,575 rows. All 1,000 multi-session examples include 200 shorter retrieval variants. The 40 canonical negatives are paired with the same questions under sufficient evidence. Evaluate the risk of reducing true abstention recall.

Half of positives receive prefix unlikelihood. Half of those target “I cannot determine” after “I”. The remaining 22 templates rotate evenly. V5 reserved a quarter for “Based on the provided context, I cannot determine”. The forced citation-only EOS penalty remains .50 at .50 probability. No evaluation examples enter the schedule.

## Reproduction

Set `RUN` to the trainer directory, `DATA_DIR` to the v44_balanced_v6 directory and `MINDFALL_TRAIN` to the Mindfall train directory. Use the packer digest in the JSON. The local Mindfall checkout includes a modification beyond the recorded HEAD. Place the native tokenizer files and chat template at the pinned revision in `$RUN/tokenizer` or supply a local model directory. Replay used Python 3.12, torch 2.16.0+cpu, Transformers 5.27.1 and tokenizers 0.23.3. CUDA training also needs PEFT and the Cascade training environment.

```bash
export PYTHONPATH="$MINDFALL_TRAIN:${PYTHONPATH:-}"
python3 -m py_compile "$RUN/cascade3_s1_v6.py"
python3 "$RUN/cascade3_s1_v6.py" --cpu-replay --train-data "$DATA_DIR/p4_approach1_sft_v44_balanced_v6_docs_train.jsonl.gz"
target/release/trial-db check --model cascade3_30b --knobs-json @recipes/cascade3/stage1_text_teacher_v44bal6_v6.json
python3 "$RUN/cascade3_s1_v6.py" --model-path models/cascade3_30b_a3b --train-data "$DATA_DIR/p4_approach1_sft_v44_balanced_v6_docs_train.jsonl.gz"
```

Replay checks the actual packed training schedule, including remapping, distractors, reordering, citation retention and token budgets. All 1,300 raw bodies matched their original bytes after citation movement and token decoding, including 1,268 multiline targets and 180 import prefixes. The builder removes exactly one separator after the citation. It adds no fences. There were zero bare targets, 387 first citations to the minimum ID among 3,028 eight-document positives, and 1,780 prefix assignments across all 23 templates. The JSON records the exact counts and schedule digest. The dataset manifest supplies the 14-suite overlap audit.

## Promotion

Evaluate steps 45, 90, 135, 180 and 225 (adapter_final). Require all gates on the same checkpoint.

- Wu 2025 with HF Qwen2.5-14B requires 500 valid judgments, zero invalid, at least 255 correct, at least 9/30 abstention wins and at most 23/470 false abstentions. Aim for 260, stretch 265, with at least 15 abstention wins and at most 18 false abstentions.
- GenCap-128 requires 37/40, preferably 38/40.
- Locked-120 on `prompt_text_rag` requires symbol F1 at least .280, answer F1 at least .315, abstention accuracy at least .950 and zero invalid citations, bare citations or unclosed blocks.
