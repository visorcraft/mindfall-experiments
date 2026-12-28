# Bolt E4B Stage 1, recipe B on npG4-uk6

[stage1_r32_text_teacher_v44bal7_v8_anchor135](stage1_r32_text_teacher_v44bal7_v8_anchor135.json) runs on a non-preemptible GPU. Output goes to `$ROOT/runs/stage1_r32_text_teacher_v44bal7_v8_anchor135`.

Start a fresh LoRA on stock Bolt E4B. The frozen v8base/135 adapter supplies only the plain anchor. With `--teacher-kl-weight 0`, the trainer skips the document teacher forward and its KL loss. The training arguments match v8, with `$TEACHER` redirected to checkpoint 135.

## Launch and checks

Stage the pinned trainer from the working tree. The recorded Git revision alone lacks the scrub changes. Set `ROOT`, run `preflight_bash` and expand the JSON variables for `bolt_argv.train` in the same environment. Use a new output directory.

Train BF16 text RAG with scope `fa_5_11_17_23`, LoRA rank 32, alpha 64 and dropout 0.05. Use seed 57, AdamW at `5e-5` and cosine decay with 11 warmup steps. Run 225 steps of 16 examples. Save every 45 steps before the final step, which writes `adapter_final`.

The v7 mix combines docs, OOD and twice the conflict data. With cap seed 250 and a 3% cap, CPU calibration went from 8,731 rows (339 abstentions) to 8,651 (259 abstentions). All 1400/1400 verbatim blocks survived packing and round-trip decoding. The longest answer used 232 tokens including EOS. CLI parsing, text-route and anchor validation, and a synthetic CPU loss check passed.

Plain anchor weight and probability are both 0.60 with a 96-token limit. Anti-refusal weight is 0.22 at probability 0.65. Bare-citation EOS weight is 0.35 and symbol weight is 3.5. U-shaped packing uses a 0.125 probability for rank-zero gold placement when padding.

## Live trial-db guard

The check used the live Bolt ledger and an isolated database with `stage1` in `trial_db_knobs`. It exited 0.

```
config_hash=ab44b1296a75cf6deda105a3ab599d69d74ff5a72f2e9b56638c8c5c2ba89115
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
| `$TEACHER/adapter_model.safetensors` | `1a5149b3c07243218146bf8ad2f60eb0b848d8361133e6c129ec1c4ddc9b3409` |
| `$TEACHER/adapter_config.json` | `779bf6b09dcea4e2451dc8cb219daf16796b6340191cf7b4ecc2db4a55620edb` |
| `$TEACHER/tokenizer.json` | `cc8d3a0ce36466ccc1278bf987df5f71db1719b9ca6b4118264f45cb627bfe0f` |
