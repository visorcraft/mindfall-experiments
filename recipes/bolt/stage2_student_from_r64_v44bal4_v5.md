# Bolt E4B Stage-2 MongrelKV Student v5 (`stage2_student_from_r64_v44bal4_v5`)

**Parser and CPU replay verified, untrained.** The [machine recipe](stage2_student_from_r64_v44bal4_v5.json) pins every input SHA-256, derived-mix script, exact `bolt_argv` command, deterministic CPU replay, post-train audit, and single-checkpoint promotion gate. The [paired `s2v4` audit](s2v4_forensics.md) documents the causal evidence for each change.

## Fixed Experiment

| Setting | Value |
|---|---|
| Base & Revision | Unrotated BF16 `nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-BF16` (`vo_basis_sha256=48014588...`), Mindfall revision `a6156da69d6396ee77f87df83226d46f372b8b43` (`train_approach2_mongrel_kv_lora.py` `5f49feb4...`) |
| Init & Teacher | Warm continuation (`--init-adapter`) AND frozen clean-support teacher (`--teacher-adapter`) pinned to `stage1_r64_text_teacher_v44bal4_v3/adapter_final` (`268/500`, `weights_sha256=2dbafacb...`, `config_sha256=29a2d59e...`) |
| MongrelKV Scope & QAT | 4-layer `fa_5_11_17_23` (`[5, 11, 17, 23]`), `--quantize-kv-prob 0.9`, `--quantize-kv-layer-bits 23:8,5:4,11:4,17:4` (`1,481` mixed-quant + `169` BF16 KV microbatches) |
| LoRA & Optimizer | Full language attention + MLP, `r=64`, `alpha=128`, `dropout=0.05`; AdamW, uniform `lr=4e-6` (`global_attn_lr_mult=1`, `l23_kv_lr_scale=1`), `warmup_ratio=0.05` (`8` steps), cosine to `0.1×`, `weight_decay=0.01`, `grad_clip=1.0`, `150` steps (`save_steps=30`, `grad_accum=16`, `--fill-grad-accum`) |
| Routing & Packing | `11` KV / `5` text microbatches per step (`--text-rag-mix-ratio 0.3125`, text slots `[3, 6, 9, 12, 16]`), `2,048` doc / `1,024` QA tokens, `--use-eval-packer`, `u_shape` (`p=0.9`), 8-chunk distractor padding (`p=0.85`, `gold_rank0_prob=0.85`) |
| Derived Commercial-Clean Data | `mix.jsonl` (`7,931` rows = `7,453` `v44_balanced_v4` + `31` verified multi-word commercial-clean prose rows + `447` verbatim fenced code-excerpt training rows, random 5-digit `[mem:<id>]` remapped `seed=516`) + `ood288.jsonl` (`576` rows) + `conflict.jsonl` (`240 × 2 = 480` rows, remapped `seed=516`) + `cf428.jsonl` (`856` rows, `cf_mix_ratio=0.115`) |
| Losses & Anchors | `--privileged-clean-support-kl-weight 0.10` (`1,347` KV clean candidates), `--max-abstain-frac 0.01` (`21/2,400`), `--symbol-loss-weight 3.5`, `--cf-unlikelihood-weight 0.10` (`139` OOD rows), `--anti-refusal-weight 0.15 --anti-refusal-prob 0.75 --anti-refusal-include-access-phrases` (`1,777` events), `--anti-bare-cite-eos-weight 0.35 --anti-bare-cite-cf-prob 0.30`, `--plain-anchor-weight 0.18 --plain-anchor-prob 0.35 --plain-anchor-teacher adapter` (`846`), `--empty-anchor-weight 0.25 --empty-anchor-base-teacher --anchor-prob 0.35` (`719`). Zero `teacher_kl`, zero `p10b`, zero `brier`. |

## Verified CPU Calibration (`seed=216`, `cap_seed=409`, `aug_seed=233`)

- Pre-cap pool: `8,987` SFT + `1,168` CF = `10,155` rows (`339` abstentions); post-cap (`max_abstain_frac=0.01`): `9,915` rows (`99` abstentions, `240` dropped).
- Committed trajectory across `150` steps (`2,400` kept, `2,407` draws, `skip_reasons={'doc_unfit': 3, 'abstain_cap_exceeded': 4}`):

| Step | Kept | KV / Text | QAT | Abstain (`KV`) | Code (`fenced`) | OOD (`UL`) | CF (`A/B`) | Padded | Anti-Ref | Clean KL Cand |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 30 | 480 | 330 / 150 | 297 | 4 (`3`) | 105 (`19`) | 25 (`25`) | 75 (`31/44`) | 219 | 365 | 262 |
| 60 | 960 | 660 / 300 | 591 | 8 (`6`) | 217 (`42`) | 55 (`55`) | 142 (`62/80`) | 450 | 734 | 522 |
| 90 | 1,440 | 990 / 450 | 889 | 11 (`7`) | 320 (`73`) | 83 (`83`) | 186 (`89/97`) | 677 | 1,079 | 801 |
| 120 | 1,920 | 1,320 / 600 | 1,180 | 16 (`9`) | 424 (`99`) | 113 (`113`) | 237 (`116/121`) | 919 | 1,425 | 1,074 |
| 150 | 2,400 | 1,650 / 750 | 1,481 | 21 (`13`) | 525 (`123`) | 139 (`139`) | 289 (`144/145`) | 1,165 | 1,777 | 1,347 |

- Random `[mem:<id>]` remapping check on 8-chunk single-citation packs: `94/818 (11.49%)` minimum-ID rate (within `3σ` of uniform `12.5%`).

## Runbook (Preflight, Train, Audit, Certify)

Set `ROOT` to an absolute worker directory containing `mindfall/`, `data/`, `models/bolt_e4b_bf16/`, `ckpts/`, `code_s21/`, and `runs/stage1_r64_text_teacher_v44bal4_v3/adapter_final/`.

```bash
export ROOT=/abs/path/to/worker_root
RECIPE=/abs/path/to/stage2_student_from_r64_v44bal4_v5.json

# 1. Verify hashes, materialize cf428.jsonl / mix.jsonl / conflict.jsonl, and run exact CPU replay
python3 -c 'import json,sys; exec(json.load(open(sys.argv[1]))["run_python"])' "$RECIPE" prepare

# 2. Train 150 steps (saves checkpoint-30/60/90/120 + adapter_final) and run CPU-exact post-train audit
python3 -c 'import json,sys; exec(json.load(open(sys.argv[1]))["run_python"])' "$RECIPE" train

# 3. Full single-checkpoint certification (adapter_final -> 120 -> 90 -> 60 -> 30)
python3 -c 'import json,sys; exec(json.load(open(sys.argv[1]))["run_python"])' "$RECIPE" certify
```

## Single-Checkpoint Promotion Gates

All gates must pass on the **same checkpoint** with matching `adapter_sha256` and `retriever_sha256=a483def1...`:
- **Official Wu 2025 (`500/500, inv=0`, local HF `Qwen/Qwen2.5-14B-Instruct`):** `>= 247/500 (49.40%)`, `_abs >= 9/30 (30.0%)`, `FA <= 23/470 (5.0%)`, `contains_gold >= 172/470`.
- **`GenCap` (`192` tokens):** `>= 36/40`.
- **Canonical `--suite2-chat-template` `Locked-120` (`120/120, inv=0`):** `ansF1 >= 0.3150`, `symF1 >= 0.3293`, `invalid_citation_rate == 0`.
- **Full 12-Condition `Suite 1` (`same_dist` + `ood_format`, `arm2` & `arm3`):** `passed_p57=True`, `>= 0.85` same / `>= 0.90` OOD paired swap, `>= 0.90` `current_a` & `override_b`, `0` front-gated leaks (`boundary`, `did`, `did_forged`).
- **`Unseen OOD` (`25/25` strict both BF16 & `l23q8_restq4`)** and **`HotpotQA-500` (`500/500` both arms)** plus `>= 2` independent SHA-256 backups beyond the worker.
