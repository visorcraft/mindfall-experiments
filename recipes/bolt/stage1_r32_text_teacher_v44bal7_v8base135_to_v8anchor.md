# Bolt E4B Stage 1, recipe A on npG4-uk7

[stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor](stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor.json) runs on a non-preemptible GPU. Output goes to `$ROOT/runs/stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor`.

Warm-start the trainable default adapter from v8base/135 (5.96% false abstention, 37/40 GenCap). Use frozen v8/180 (54.4% LongMemEval) for both plain anchoring and document-conditioned KL. These are parent scores. The continuation has no measured score yet.

## How teacher KL works

The parser accepts `--text-rag-only --init-adapter "$INIT_ADAPTER" --teacher-adapter "$TEACHER" --teacher-kl-weight 0.30`. The text route rejects KV-only auxiliary losses and same-path RAG KL. Ordinary teacher KL passes validation. A distinct teacher would fail with merge-before-global-only enabled. Both merging and global-only LoRA are off here.

The explicit teacher takes precedence over the init fallback. With document memory required, the frozen teacher sees the same packed document and QA tokens under no-grad. The trainer restores the default adapter for the student and slices both outputs to the QA suffix. It adds 0.30 times symbol-weighted KL from teacher to student at temperature 1 to cross-entropy on supervised answer positions, including EOS and abstention rows. The separate plain anchor uses the same frozen adapter on general prompts. LongMemEval is evaluation only.

The CPU data simulation filled 45 windows of 16 text rows, including 15 abstentions across 720 rows. It checks packing, token budgets and accumulation without model forwards or optimizer updates.

## Launch and checks

Stage the pinned trainer from the working tree. The recorded Git revision alone lacks the scrub changes. Set `ROOT`, run `preflight_bash` and expand the JSON variables for `bolt_argv.train` in the same environment. Use a new output directory.

Train BF16 text RAG with scope `fa_5_11_17_23`, LoRA rank 32, alpha 64 and dropout 0.05. Use seed 57, AdamW at `5e-6` and cosine decay with 2 warmup steps. Run 45 steps of 16 examples. Save every 15 steps before the final step, which writes `adapter_final`.

The v7 mix combines docs, OOD and twice the conflict data. With cap seed 250 and a 3% cap, CPU calibration went from 8,731 rows (339 abstentions) to 8,651 (259 abstentions). All 1400/1400 verbatim blocks survived packing and round-trip decoding. The longest answer used 232 tokens including EOS. CLI parsing, text-route and anchor validation, and a synthetic CPU loss check passed.

Plain anchor weight and probability are both 0.60 with a 96-token limit. Anti-refusal weight is 0.22 at probability 0.65. Bare-citation EOS weight is 0.35 and symbol weight is 3.5. U-shaped packing uses a 0.125 probability for rank-zero gold placement when padding.

## Live trial-db guard

The check used the live Bolt ledger and an isolated database with `stage1` in `trial_db_knobs`. It exited 0.

```
config_hash=28f3a621240a454f96ad980233e7e4cbbc7e8403e7f22e6cb0b498a218ac17ec
passed=true
exact_duplicate=false
micro_sweep_blocked=false
retired_violations=[]
```

## SHA-256 pins

| Input | SHA-256 |
| --- | --- |
| `train_approach2_mongrel_kv_lora.py` | `97db863318284c5dbf6a937a922ff11952f6b33a80128f7288bd4b35c011571a` |
| `memory_protocol.py` | `61d8b09eb6d4dfd4ab3f11be4b82f5e8caeddd4433e3140e92c1f6d653bf5f97` |
| `v44_balanced_v7_manifest.json` | `3af12fcf4756f4f1208e3fa6b870d4f72ae8a679393946c20983a4883f0809c2` |
| `$INIT_ADAPTER/adapter_model.safetensors` | `1a5149b3c07243218146bf8ad2f60eb0b848d8361133e6c129ec1c4ddc9b3409` |
| `$INIT_ADAPTER/adapter_config.json` | `779bf6b09dcea4e2451dc8cb219daf16796b6340191cf7b4ecc2db4a55620edb` |
| `$INIT_ADAPTER/tokenizer.json` | `cc8d3a0ce36466ccc1278bf987df5f71db1719b9ca6b4118264f45cb627bfe0f` |
| `$TEACHER/adapter_model.safetensors` | `30300c07222f3e6866ff177b7b2dd839f0b7f9a7603295cc9a40373f2c8b605f` |
| `$TEACHER/adapter_config.json` | `779bf6b09dcea4e2451dc8cb219daf16796b6340191cf7b4ecc2db4a55620edb` |
| `$TEACHER/tokenizer.json` | `cc8d3a0ce36466ccc1278bf987df5f71db1719b9ca6b4118264f45cb627bfe0f` |
