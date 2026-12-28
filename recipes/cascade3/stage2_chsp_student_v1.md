# Cascade 3 Stage 2 CHSP Student v1

[Machine recipe](stage2_chsp_student_v1.json) for #2454. Use one non-preemptible 96 GB RTX PRO 6000 Blackwell on `npG4-uk7` or `npG4-uk10`.

## Inputs

Set `$RUN` to the mirrored directory containing `student.py`, `suite.py` and `tokenizer`. Dereference the relative vocabulary link when mirroring. Set `$MODEL` to the local BF16 snapshot of `nvidia/Nemotron-Labs-Cascade-3-30B-A3B`, `$MINDFALL_TRAIN` to the pinned training sources, `$DATA_DIR` to the commercial-clean v44_balanced_v7 release with its manifest and conflict sidecar, and `$CPU_PYTHON` to the replay interpreter. Use the v11 GPU environment with PEFT 0.22 and the same Transformers build.

Set `$INIT_ADAPTER` to the winning clean Stage 1 adapter directory. Candidates are v11 at 135, 180 or 225 and v9 at 225. Use the directory containing `adapter_config.json` and `adapter_model.safetensors`, including `adapter_final` for a final save. Record the selected checkpoint and its weights digest with the run. The frozen teacher defaults to this same adapter. Supply `--teacher-adapter` only for a separate compatible clean teacher. Both copies share the unmerged base. The evaluator loads only the student.

## Preflight and launch

Run in Bash with a fresh training output directory. The CPU replay checks data and code digests, the packed evidence, all branches and the default token schedule.

```bash
set -euo pipefail
export PYTHONPATH="$MINDFALL_TRAIN"
"$CPU_PYTHON" "$RUN/student.py" --cpu-replay --train-data "$DATA_DIR"
"$CPU_PYTHON" "$RUN/student.py" --cpu-vjp-test
train=(python3 "$RUN/student.py" --model-path "$MODEL" --init-adapter "$INIT_ADAPTER"
       --train-data "$DATA_DIR" --max-doc-tokens 1280 --max-qa-tokens 512
       --output-dir "$RUN/train")
"${train[@]}"
```

The trainer first probes 512/256, 1024/384 and 1280/512 document/QA tokens on both paths. Append `--vram-probe` to the launch for a probe-only run. Inspect peak allocated and reserved GiB. The 63.18 GB base leaves about 32 GB for all other allocations. The ramp runs backward without updating weights. Leave room for AdamW moments and CUDA workspaces. Actual fit requires a device run.

## Training contract

Each of 60 updates draws 11 state and 5 text examples. The 960 draws include 932 main rows and 28 conflict rows. The 19 negatives comprise 11 matched near misses, four incomplete temporal examples and four incomplete personal aggregates. Temporal negatives share no source IDs or questions with positives. The 80 short-answer rows split 53 user and 27 assistant. Code targets retain the exact body and a trailing citation. Over-budget patches are replaced within source. Padding uses a 0.80 probability of gold at rank zero, followed by independent ID permutation.

The CHSP arm uses symmetric group-32 amax rounding with K4/V8 on layer 5 and K8/V4 on layers 12, 19, 26, 33 and 42. The named arm leaves SSM and convolution state unchanged. The training-only option `--quantize-rec-prob` enables int8_g32 on SSM state. The default is zero. All 58 state gradients accumulate before one identity-STE writer replay from layer zero.

Weighted CE uses symbol weight 3. The clean-support teacher contributes body-only KL at 0.35 on positives. Skip rows with a refusal argmax or refusal mass above 0.15 at either opening. Prefix UL uses 0.15 on 30% of positives and forced bare-citation EOS UL uses 0.50 with probability 0.50. Negatives receive token-two margin weight 0.25. Plain and empty-memory KL use the frozen base at weights 0.50 and 0.20 with probabilities 0.625 and 0.50. Empty-memory anchors exclude negatives.

AdamW peaks at 4e-6 for attention and 2e-6 for Mamba after four warmup steps, then decays by cosine to 10%. Clip at 1.0. Checkpoints appear every ten updates, ending with `adapter_final` at 60.

## Certification

Use one student checkpoint for all four runs. Set `$LOCKED_EVAL`, `$LOCKED_MANIFEST`, `$HOTPOT_MANIFEST` and `$RETRIEVER` to the evaluation files and dense retriever. The HotpotQA manifest must contain at least 500 unique eligible questions. Keep these inputs separate from training. LongMemEval uses the standard cleaned S split from the evaluation environment.

```bash
set -euo pipefail
export PYTHONPATH="$MINDFALL_TRAIN"
student="$RUN/train/adapter_final"
suite=(python3 "$RUN/suite.py" --family cascade3 --model-path "$MODEL" --adapter-path "$student")
arms=prompt_text_rag,chsp_k8v4_l5k4v8
"${suite[@]}" --benchmark gencap --arms prompt_text_rag --max-new-tokens 128 --output-dir "$RUN/eval/gencap"
"${suite[@]}" --benchmark locked120 --arms "$arms" --locked-eval "$LOCKED_EVAL" \
  --retrieval-manifest "$LOCKED_MANIFEST" --output-dir "$RUN/eval/locked120"
"${suite[@]}" --benchmark longmemeval --arms "$arms" --retriever-dir "$RETRIEVER" \
  --max-examples 500 --output-dir "$RUN/eval/longmemeval"
"${suite[@]}" --benchmark hotpotqa --arms "$arms" --retriever-dir "$RETRIEVER" \
  --manifest "$HOTPOT_MANIFEST" --max-examples 500 --output-dir "$RUN/eval/hotpotqa"
```

Submit both LongMemEval trace arms to the established Wu 2025 judge. For #2454, require `external_suite_report.json` with 500 evaluated HotpotQA questions and both arms before a stop decision. Compare hit rate, EM and F1 alongside the other gates. A CLI dry run or a partial trace cannot certify a checkpoint.
