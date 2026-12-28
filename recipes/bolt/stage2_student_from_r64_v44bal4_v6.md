# Bolt E4B Stage-2 MongrelKV Student v6 (`stage2_student_from_r64_v44bal4_v6`)

**Parser, `trial-db check` (`HYP-009` compliant), and CPU replay verified, untrained.** The [machine recipe](stage2_student_from_r64_v44bal4_v6.json) pins every input digest, in-place natural-question code-excerpt enrichment, exact `bolt_argv`, deterministic CPU replay, post-train audit, and single-checkpoint promotion gate. The [paired `s2v5` audit](s2v5_forensics.md) documents the causal evidence for each change.

## Fixed Experiment (`v6` Upgrades Over `v5`)

| Setting | `s2v5` | `s2v6` |
|---|---|---|
| Init & Teacher Adapter (`r=64/128`) | `stage1_v3/adapter_final` (`268/500`, `GenCap 35/40`) | **`stage1_v3/checkpoint-90`** (`e9ed4eef...`, `263/500`, **`GenCap 36/40` PASS**, `_abs 25/30`, `L120 0.2239/0.2336`) |
| Plain Anchor (`HYP-009` compliant) | `0.18 × 0.35`, `teacher=adapter` (`35/40`) | **`0.22 × 0.35`, `teacher=adapter` (`36/40` PASS)** |
| Clean-Support KL (`fa_5_11_17_23` KV) | `0.10` (`3.2%` of KV loss) | **`0.40` (`4×` stronger, `912` KV clean candidates)** |
| Code Grounding (`Locked-120`) | `+447` appended rows with synthetic prompt trigger (`0/20` formal, `2/20` git) | **`1,262` pure code/diff/symbol rows enriched IN-PLACE on natural questions (zero synthetic prompt triggers, `209` fenced draws across 100 steps)** + `31` long commercial-clean prose rows + random `[mem:<id>]` remapping (`seed=516`) |
| Knowledge-Update & Refusal Calibration | `conflict × 2`, `abs_cap=0.01`, `anti_ref=0.15×0.75` | **`conflict × 3` (`126` draws)**, **`abs_cap=0.012` (`17/1,600`)**, **`anti_ref=0.20×0.80` (`1,280` events)** |
| Schedule (`lr=4e-6`, `seed=217`) | `150` steps, `save=30` (`30/60/90/120/150`) | **`100` steps, `save=20` (`20/40/60/80/100`, `~15 min` on Blackwell G4)** |

## Verified CPU Calibration (`seed=217`, `cap_seed=410`, `aug_seed=234`)

- Pre-cap pool: `8,780` SFT + `1,141` CF = `9,921` (`339` abstentions); post-cap (`max_abstain_frac=0.012`): `9,698` (`116` abstentions, `223` dropped).
- Committed trajectory (`1,600` kept, `1,607` draws, `skip_reasons={'doc_unfit': 2, 'abstain_cap_exceeded': 5}`, `min_id=64/527=12.14%` uniform):

| Step | Kept | KV / Text | QAT | Fenced | Abstain (`KV`) | `git` / `swe` / `sym` | OOD (`UL`) | Conflict | Anti-Ref | Clean KL Cand |
|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|
| 20 | 320 | 220 / 100 | 203 | 34 | 3 (`3`) | `15 / 21 / 12` | 22 | 21 | 272 | 183 |
| 40 | 640 | 440 / 200 | 401 | 71 | 6 (`5`) | `33 / 37 / 26` | 33 | 47 | 529 | 366 |
| 60 | 960 | 660 / 300 | 597 | 118 | 8 (`6`) | `52 / 64 / 40` | 51 | 71 | 781 | 550 |
| 80 | 1,280 | 880 / 400 | 796 | 161 | 11 (`8`) | `62 / 86 / 60` | 70 | 96 | 1,035 | 729 |
| 100 | 1,600 | 1,100 / 500 | 996 | 209 | 17 (`10`) | `79 / 107 / 82` | 88 | 126 | 1,280 | 912 |

## Runbook (Preflight, Train, Audit, Certify)

```bash
export ROOT=/abs/path/to/worker_root
RECIPE=/abs/path/to/stage2_student_from_r64_v44bal4_v6.json
python3 -c 'import json,sys; exec(json.load(open(sys.argv[1]))["run_python"])' "$RECIPE" prepare
python3 -c 'import json,sys; exec(json.load(open(sys.argv[1]))["run_python"])' "$RECIPE" train
python3 -c 'import json,sys; exec(json.load(open(sys.argv[1]))["run_python"])' "$RECIPE" certify
```
