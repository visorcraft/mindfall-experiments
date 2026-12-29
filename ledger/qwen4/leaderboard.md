# Qwen4-35B-A3B (`qwen4_35b`) Leaderboard

- **Partition:** `db/qwen4/` + `ledger/qwen4/` (embedded MongrelDB + DataFusion SQL)
- **Counts:** `26` runs (`26` `commercial_clean`, `0` `research_only`), `78` checkpoints, `4` failure traces, `8` active retired-hypothesis guards

## Commercial-Clean Evaluated Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_stage1_text_teacher_v44bal4_v2_ckpt10` | `qwen4_stage1_text_teacher_v44bal4_v2` | 10 | `completed` | 57.92% | 56.08% | 86.67% | 28.72% | 36.84% | 46.62% | 32/40 | 0.2487 | 0.1955 | — | — |
| `qwen4_q1d_a_privfilter_antifa_ckpt10` | `qwen4_q1d_a_privfilter_antifa` | 10 | `completed` | 57.80% | 55.96% | 86.67% | 28.72% | 40.60% | 49.62% | 34/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v2_ckpt40` | `qwen4_stage1_text_teacher_v44bal4_v2` | 40 | `completed` | 57.52% | 55.86% | 83.33% | 28.09% | 37.59% | 50.38% | 34/40 | 0.2145 | 0.1887 | — | — |
| `qwen4_q1b_clean_b10_ckpt50` | `qwen4_q1b_clean_b10` | 50 | `completed` | 57.52% | 55.86% | 83.33% | 28.72% | 36.84% | 51.88% | 35/40 | 0.1942 | 0.1872 | — | 0/600 |
| `qwen4_stage2_mhsp_v2_student_v3_ckpt20` | `qwen4_stage2_mhsp_v2_student_v3` | 20 | `completed` | 57.20% | 57.66% | 50.00% | 5.32% | 38.35% | 50.38% | 37/40 | 0.2621 | 0.2909 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v2_ckpt30` | `qwen4_stage1_text_teacher_v44bal4_v2` | 30 | `completed` | 57.00% | 55.32% | 83.33% | 28.72% | 39.10% | 50.38% | 33/40 | 0.2298 | 0.1960 | — | — |
| `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6_ckpt20` | `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6` | 20 | `completed` | 56.91% | 55.44% | 80.00% | 28.09% | 36.84% | 47.37% | 32/40 | — | — | — | — |
| `qwen4_step_q1_rag_final60` | `qwen4_step_q1_clean_text_rag` | 60 | `baseline` | 56.80% | 54.89% | 86.67% | 30.85% | 35.34% | 50.38% | 35/40 | 0.2148 | — | 0.1085 | — |
| `qwen4_stage1_text_teacher_v44bal4_v2_ckpt50` | `qwen4_stage1_text_teacher_v44bal4_v2` | 50 | `completed` | 56.80% | 55.32% | 80.00% | 27.02% | 36.84% | 46.62% | 36/40 | 0.2108 | 0.1980 | — | — |
| `qwen4_base_frozen_text_rag` | `qwen4_base_frozen` | 0 | `baseline` | 56.80% | 55.32% | 80.00% | 30.00% | 36.09% | 48.87% | 34/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_v3_ckpt30` | `qwen4_stage2_mhsp_v2_student_v3` | 30 | `completed` | 56.60% | 56.81% | 53.33% | 5.32% | 42.86% | 45.86% | 37/40 | 0.2656 | 0.3007 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v3_ckpt30` | `qwen4_stage1_text_teacher_v44bal4_v3` | 30 | `completed` | 56.60% | 55.74% | 70.00% | 8.30% | 37.59% | 44.36% | 34/40 | 0.2561 | 0.1983 | — | — |
| `qwen4_q1c_b_pg4_3_q1_0abs_ar15_access_ckpt30` | `qwen4_q1c_b_pg4_3_q1_0abs_ar15_access` | 30 | `completed` | 56.60% | 55.11% | 80.00% | 28.72% | 36.84% | 46.62% | — | — | — | — | — |
| `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6_ckpt10` | `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6` | 10 | `completed` | 56.60% | 54.89% | 83.33% | 30.00% | 36.09% | 48.12% | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v3_ckpt120` | `qwen4_stage1_text_teacher_v44bal4_v3` | 120 | `completed` | 56.40% | 55.53% | 70.00% | 7.23% | 38.35% | 50.38% | 37/40 | 0.2770 | 0.2856 | 0.6532 | — |
| `qwen4_step_q1_mhsp_final60` | `qwen4_step_q1_mhsp_zeroshot` | 60 | `completed` | 56.31% | 54.16% | 90.00% | 30.21% | 36.09% | 45.11% | 35/40 | 0.2312 | — | 0.1068 | — |
| `qwen4_q1c_b_reful15_acc_2048_512_lr5e6_ckpt20` | `qwen4_q1c_b_reful15_acc_2048_512_lr5e6` | 20 | `completed` | 56.31% | 54.80% | 80.00% | 28.51% | 37.59% | 51.13% | 33/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v3_ckpt90` | `qwen4_stage1_text_teacher_v44bal4_v3` | 90 | `completed` | 56.20% | 55.74% | 63.33% | 7.02% | 40.60% | 46.62% | 38/40 | 0.2678 | 0.2860 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt50` | `qwen4_stage1_text_teacher_v44bal4` | 50 | `rejected_non_champion` | 56.20% | 54.26% | 86.67% | 30.64% | 35.34% | 46.62% | 34/40 | 0.2142 | 0.1896 | — | — |
| `qwen4_q1d_a_privfilter_antifa_ckpt20` | `qwen4_q1d_a_privfilter_antifa` | 20 | `completed` | 56.20% | 54.89% | 76.67% | 28.94% | 36.84% | 47.37% | 33/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_v3_ckpt10` | `qwen4_stage2_mhsp_v2_student_v3` | 10 | `completed` | 56.00% | 57.23% | 36.67% | 4.04% | 36.09% | 51.13% | 36/40 | 0.2983 | 0.3117 | — | — |
| `qwen4_q1d_b_noprivkl_purece_w21_ckpt20` | `qwen4_q1d_b_noprivkl_purece_w21` | 20 | `completed` | 55.91% | 54.37% | 80.00% | 30.43% | 33.08% | 48.12% | 34/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt40` | `qwen4_stage2_mhsp_v2_student_v2` | 40 | `completed` | 55.80% | 56.81% | 40.00% | 2.98% | 39.10% | 48.12% | 35/40 | 0.2918 | 0.3083 | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt60` | `qwen4_stage2_mhsp_v2_student_v2` | 60 | `completed` | 55.60% | 56.60% | 40.00% | 2.13% | 38.35% | 47.37% | 37/40 | 0.2686 | 0.2962 | — | — |
| `qwen4_q1c_b_reful15_acc_2048_512_lr5e6_ckpt10` | `qwen4_q1c_b_reful15_acc_2048_512_lr5e6` | 10 | `completed` | 55.60% | 54.04% | 80.00% | 28.72% | 35.34% | 47.37% | 33/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal5_v4_ckpt90` | `qwen4_stage1_text_teacher_v44bal5_v4` | 90 | `completed` | 55.20% | 56.60% | 33.33% | 5.74% | 36.84% | 47.37% | 38/40 | 0.1723 | 0.2216 | 0.6995 | — |
| `qwen4_q1d_b_noprivkl_purece_w21_ckpt10` | `qwen4_q1d_b_noprivkl_purece_w21` | 10 | `completed` | 55.20% | 53.40% | 83.33% | 31.28% | 36.84% | 46.62% | — | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt25` | `qwen4_stage1_text_teacher_v44bal4` | 25 | `rejected_non_champion` | 55.00% | 53.19% | 83.33% | 30.43% | 35.34% | 46.62% | 33/40 | 0.2053 | 0.1983 | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt50` | `qwen4_stage2_mhsp_v2_student_v2` | 50 | `completed` | 54.80% | 56.17% | 33.33% | 3.62% | 36.84% | 48.12% | 36/40 | 0.2566 | 0.3000 | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt20` | `qwen4_stage2_mhsp_v2_student_v2` | 20 | `completed` | 54.80% | 56.17% | 33.33% | 2.77% | 36.09% | 47.37% | 36/40 | 0.2511 | 0.3057 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt140` | `qwen4_stage1_text_teacher_v44bal7_v8` | 140 | `completed` | 54.40% | 56.81% | 16.67% | 1.06% | 36.84% | 49.62% | 37/40 | 0.2791 | 0.3104 | — | — |
| `qwen4_stage1_text_teacher_v44bal5_v4_ckpt60` | `qwen4_stage1_text_teacher_v44bal5_v4` | 60 | `completed` | 54.40% | 54.89% | 46.67% | 6.60% | 36.09% | 42.86% | 36/40 | 0.2451 | 0.2501 | 0.6815 | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt30` | `qwen4_stage2_mhsp_v2_student_v2` | 30 | `completed` | 54.00% | 55.74% | 26.67% | 1.70% | 36.84% | 46.62% | 36/40 | 0.2716 | 0.2922 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v3_ckpt60` | `qwen4_stage1_text_teacher_v44bal4_v3` | 60 | `completed` | 53.71% | 53.94% | 50.00% | 7.45% | 36.09% | 46.62% | 37/40 | 0.2816 | 0.2811 | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt10` | `qwen4_stage2_mhsp_v2_student_v2` | 10 | `completed` | 53.60% | 55.11% | 30.00% | 1.49% | 36.09% | 45.11% | 38/40 | 0.2598 | 0.3060 | — | — |
| `qwen4_stage1_text_teacher_v44bal5_v4_ckpt120` | `qwen4_stage1_text_teacher_v44bal5_v4` | 120 | `completed` | 53.60% | 54.89% | 33.33% | 5.53% | 36.84% | 43.61% | 38/40 | 0.1743 | 0.2285 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt75` | `qwen4_stage1_text_teacher_v44bal4` | 75 | `rejected_non_champion` | 50.70% | 48.83% | 80.00% | 28.72% | 34.59% | 38.35% | 35/40 | 0.2234 | 0.1916 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt100` | `qwen4_stage1_text_teacher_v44bal4` | 100 | `rejected_non_champion` | 46.29% | 43.71% | 86.67% | 27.45% | 27.82% | 39.10% | 34/40 | 0.2109 | 0.1863 | — | — |
| `qwen4_base_frozen_no_rag` | `qwen4_base_frozen` | 0 | `baseline` | 5.80% | 1.70% | 70.00% | 84.04% | 5.26% | 4.51% | — | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt15_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 15 | `completed` | — | — | — | — | — | — | 36/40 | 0.2913 | 0.3175 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt160` | `qwen4_stage1_text_teacher_v44bal7_v8` | 160 | `completed` | — | — | — | — | — | — | 36/40 | 0.2895 | 0.3007 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_ckpt30` | `qwen4_stage2_mhsp_v2_student_v4` | 30 | `completed` | — | — | — | — | — | — | 36/40 | 0.2788 | 0.3051 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_ckpt20` | `qwen4_stage2_mhsp_v2_student_v4` | 20 | `completed` | — | — | — | — | — | — | 36/40 | 0.2602 | 0.2772 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt120` | `qwen4_stage1_text_teacher_v44bal7_v8` | 120 | `completed` | — | — | — | — | — | — | 35/40 | 0.2598 | 0.3003 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_ckpt10` | `qwen4_stage2_mhsp_v2_student_v4` | 10 | `completed` | — | — | — | — | — | — | 37/40 | 0.2592 | 0.3047 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt40` | `qwen4_stage1_text_teacher_v44bal7_v8` | 40 | `completed` | — | — | — | — | — | — | 34/40 | 0.2529 | 0.2203 | — | — |
| `qwen4_stage1_text_teacher_v44bal6_v5_ckpt120` | `qwen4_stage1_text_teacher_v44bal6_v5` | 120 | `completed` | — | — | — | — | — | — | 38/40 | 0.2480 | 0.2473 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt60` | `qwen4_stage1_text_teacher_v44bal7_v6` | 60 | `completed` | — | — | — | — | — | — | 36/40 | 0.2464 | 0.2408 | — | — |
| `qwen4_stage1_text_teacher_v44bal6_v5_ckpt60` | `qwen4_stage1_text_teacher_v44bal6_v5` | 60 | `completed` | — | — | — | — | — | — | 33/40 | 0.2331 | 0.2231 | — | — |
| `qwen4_stage1_text_teacher_v44bal5_v4_ckpt30` | `qwen4_stage1_text_teacher_v44bal5_v4` | 30 | `completed` | — | — | — | — | — | — | 35/40 | 0.2319 | 0.2273 | — | — |
| `qwen4_base_frozen_mhsp` | `qwen4_base_frozen` | 0 | `baseline` | — | — | — | — | — | — | 34/40 | 0.2289 | 0.1973 | — | 0/50 |
| `qwen4_stage1_text_teacher_v44bal6_v5_ckpt80` | `qwen4_stage1_text_teacher_v44bal6_v5` | 80 | `completed` | — | — | — | — | — | — | 39/40 | 0.2255 | 0.2546 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_from_base_ckpt10` | `qwen4_stage2_mhsp_v2_student_v4_from_base` | 10 | `completed` | — | — | — | — | — | — | 37/40 | 0.2129 | 0.1951 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt40` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 40 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt25` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 25 | `completed` | — | — | — | — | — | — | 38/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt20` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 20 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_from_base_ckpt40` | `qwen4_stage2_mhsp_v2_student_v4_from_base` | 40 | `completed` | — | — | — | — | — | — | 34/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt100` | `qwen4_stage1_text_teacher_v44bal7_v8` | 100 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt80` | `qwen4_stage1_text_teacher_v44bal7_v8` | 80 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt160` | `qwen4_stage1_text_teacher_v44bal7_v6` | 160 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt140` | `qwen4_stage1_text_teacher_v44bal7_v6` | 140 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt120` | `qwen4_stage1_text_teacher_v44bal7_v6` | 120 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt100` | `qwen4_stage1_text_teacher_v44bal7_v6` | 100 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt80` | `qwen4_stage1_text_teacher_v44bal7_v6` | 80 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal6_v5_ckpt100` | `qwen4_stage1_text_teacher_v44bal6_v5` | 100 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_q1a_final80` | `qwen4_q1a_attn_r8` | 80 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | 0/50 |

## Active / Paused Runs

| Run | Status | Host | Scope | r | LR | Steps | Notes |
|---|---|---|---|---:|---:|---:|---|
| `qwen4_stage1_text_teacher_v44bal7_v9b` | `running` | `blackwell-npg4-uk17` | `qsa_10L_r64` | 64 | 1.8e-5 | 160 | Qwen4 Stage-1 Teacher B v9b — Cascade-Style Reasoning Curriculum (#2618/#2625, fresh Base QSA-10L r=64/128, non-preemptible 96GB npG4-uk17): 160 steps (2,560 draws, lr=1.8e-5, warmup=12, save/20), 47.5% MS (640) + TR (576), w21_conclusion disabled + fenced code blocks (384), exact 5.0% negs (128), 128 reversible update pairs (50% neutral), decoupled ref_ul=0.25@0.60 P13 (0 on pairs/code/negs), Brier 0.40 / tok2m 0.25 / hp 0.025, plain 0.60/0.85 + empty 0.15/0.25. |
| `qwen4_stage1_text_teacher_v44bal7_v9a` | `running` | `blackwell-npg4-uk15` | `qsa_10L_r64` | 64 | 1.5e-5 | 120 | Qwen4 Stage-1 Teacher A v9a — Evidence Discrimination (#2618/#2623, fresh Base QSA-10L r=64/128, non-preemptible 96GB npG4-uk15): 120 steps (1,920 draws, lr=1.5e-5, save/20), exact 6.25% negs (120 matched twins), 180 reversible update pairs (50% explicit + 50% neutral), selective w21_conclusion, decoupled ref_ul=0.20@0.50 P7 (0 on pairs/code/negs), Brier 0.50 / tok2m 0.35 / hp 0.03, plain 0.70/0.85 + empty 0.20/0.25. |

## Live Pareto Frontier (`model=qwen4_35b`, `commercial_only=true`)

**Reference Text-RAG Baseline (`qwen4_step_q1_clean_text_rag`):** `L120=0.2148`, `HP(hp500) F1=0.1085 / EM=— / hit=84.0%`, `Wu25=56.80% (non-abs=54.89%, _abs=86.7%, FA=30.85%)`

| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_q1b_clean_b10_ckpt50` | `commercial_clean` | 35/40, S1:0 | 0.1942 (-2.06pp) | — (—) | — (—) | 57.52% (+0.72pp) | 36.8% | 83.3% | 28.72% |

## Disqualified / Quarantined Commercial-Clean Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_stage2_mhsp_v2_student_v1_ckpt50` | `qwen4_stage2_mhsp_v2_student_v1` | 50 | `quarantined` | 55.60% | 56.38% | 43.33% | 5.74% | 40.60% | 48.12% | 36/40 | 0.2703 | 0.2456 | 0.6478 | — |
| `qwen4_stage2_mhsp_v2_student_v1_ckpt60` | `qwen4_stage2_mhsp_v2_student_v1` | 60 | `quarantined` | 55.00% | 54.89% | 56.67% | 5.74% | 36.84% | 49.62% | 37/40 | 0.2888 | 0.2683 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v7_ckpt140` | `qwen4_stage1_text_teacher_v44bal7_v7` | 140 | `quarantined` | 55.00% | 54.68% | 60.00% | 8.09% | 35.34% | 49.62% | 37/40 | 0.2628 | 0.2487 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v7_ckpt80` | `qwen4_stage1_text_teacher_v44bal7_v7` | 80 | `quarantined` | 54.80% | 54.04% | 66.67% | 9.15% | 36.09% | 48.12% | 37/40 | 0.2250 | 0.2592 | — | — |
| `qwen4_stage2_mhsp_v2_student_v1_ckpt10` | `qwen4_stage2_mhsp_v2_student_v1` | 10 | `quarantined` | 54.60% | 54.68% | 53.33% | 8.30% | 35.34% | 48.87% | 38/40 | 0.2976 | 0.2721 | — | — |
| `qwen4_stage2_mhsp_v2_student_v1_ckpt40` | `qwen4_stage2_mhsp_v2_student_v1` | 40 | `quarantined` | 54.60% | 55.11% | 46.67% | 7.23% | 39.10% | 45.86% | 36/40 | 0.2591 | 0.2457 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v7_ckpt160` | `qwen4_stage1_text_teacher_v44bal7_v7` | 160 | `quarantined` | 54.40% | 54.04% | 60.00% | 9.36% | 37.59% | 45.86% | 37/40 | 0.2412 | 0.2512 | — | — |
| `qwen4_stage2_mhsp_v2_student_v1_ckpt30` | `qwen4_stage2_mhsp_v2_student_v1` | 30 | `quarantined` | 54.20% | 54.68% | 46.67% | 7.02% | 36.84% | 48.12% | 36/40 | 0.2682 | 0.2544 | — | — |
| `qwen4_stage2_mhsp_v2_student_v1_ckpt20` | `qwen4_stage2_mhsp_v2_student_v1` | 20 | `quarantined` | 53.20% | 53.19% | 53.33% | 6.60% | 34.59% | 44.36% | 37/40 | 0.2712 | 0.2544 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v7_ckpt100` | `qwen4_stage1_text_teacher_v44bal7_v7` | 100 | `quarantined` | 52.20% | 51.91% | 56.67% | 10.00% | 34.59% | 44.36% | 38/40 | 0.2668 | 0.2614 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v7_ckpt120` | `qwen4_stage1_text_teacher_v44bal7_v7` | 120 | `quarantined` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v7_ckpt60` | `qwen4_stage1_text_teacher_v44bal7_v7` | 60 | `quarantined` | — | — | — | — | — | — | 37/40 | — | — | — | — |

