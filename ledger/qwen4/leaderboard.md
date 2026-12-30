# Qwen4-35B-A3B (`qwen4_35b`) Leaderboard

- **Partition:** `db/qwen4/` + `ledger/qwen4/` (embedded MongrelDB + DataFusion SQL)
- **Counts:** `33` runs (`33` `commercial_clean`, `0` `research_only`), `151` checkpoints, `4` failure traces, `8` active retired-hypothesis guards

## Commercial-Clean Evaluated Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_stage2_mhsp_v2_student_b1r_ckpt40` | `qwen4_stage2_mhsp_v2_student_b1r` | 40 | `completed` | 59.00% | 58.51% | 66.67% | 13.83% | 42.11% | 54.89% | 37/40 | 0.2800 | 0.2972 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1_ckpt40` | `qwen4_stage2_mhsp_v2_student_b1` | 40 | `completed` | 58.20% | 56.81% | 80.00% | 20.85% | 40.60% | 54.89% | 36/40 | 0.2898 | 0.2756 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt25` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 25 | `completed` | 58.00% | 59.15% | 40.00% | 1.91% | 36.84% | 51.88% | 38/40 | 0.3000 | 0.3144 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v2_ckpt10` | `qwen4_stage1_text_teacher_v44bal4_v2` | 10 | `completed` | 57.92% | 56.08% | 86.67% | 28.72% | 36.84% | 46.62% | 32/40 | 0.2487 | 0.1955 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1_ckpt35` | `qwen4_stage2_mhsp_v2_student_b1` | 35 | `completed` | 57.80% | 56.60% | 76.67% | 19.15% | 42.11% | 53.38% | 36/40 | 0.2670 | 0.2738 | — | — |
| `qwen4_q1d_a_privfilter_antifa_ckpt10` | `qwen4_q1d_a_privfilter_antifa` | 10 | `completed` | 57.80% | 55.96% | 86.67% | 28.72% | 40.60% | 49.62% | 34/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v2_ckpt40` | `qwen4_stage1_text_teacher_v44bal4_v2` | 40 | `completed` | 57.52% | 55.86% | 83.33% | 28.09% | 37.59% | 50.38% | 34/40 | 0.2145 | 0.1887 | — | — |
| `qwen4_q1b_clean_b10_ckpt50` | `qwen4_q1b_clean_b10` | 50 | `completed` | 57.52% | 55.86% | 83.33% | 28.72% | 36.84% | 51.88% | 35/40 | 0.1942 | 0.1872 | — | 0/600 |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt40` | `qwen4_stage2_mhsp_v2_student_c2` | 40 | `completed` | 57.20% | 58.30% | 40.00% | 5.32% | 40.60% | 49.62% | 36/40 | 0.2813 | 0.3040 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt40` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 40 | `completed` | 57.20% | 57.45% | 53.33% | 2.98% | 39.10% | 50.38% | 36/40 | 0.2667 | 0.3122 | — | — |
| `qwen4_stage2_mhsp_v2_student_v3_ckpt20` | `qwen4_stage2_mhsp_v2_student_v3` | 20 | `completed` | 57.20% | 57.66% | 50.00% | 5.32% | 38.35% | 50.38% | 37/40 | 0.2621 | 0.2909 | 0.7344 | — |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt35` | `qwen4_stage2_mhsp_v2_student_c2` | 35 | `completed` | 57.00% | 58.09% | 40.00% | 2.77% | 36.09% | 51.13% | 36/40 | 0.2754 | 0.2977 | 0.7052 | 0/400 |
| `qwen4_stage2_mhsp_v2_student_b1_ckpt5` | `qwen4_stage2_mhsp_v2_student_b1` | 5 | `completed` | 57.00% | 55.32% | 83.33% | 17.02% | 41.35% | 50.38% | 36/40 | 0.2675 | 0.2837 | — | — |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt20` | `qwen4_stage2_mhsp_v2_student_c2` | 20 | `completed` | 57.00% | 57.66% | 46.67% | 2.34% | 39.10% | 48.87% | 37/40 | 0.2605 | 0.2899 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v2_ckpt30` | `qwen4_stage1_text_teacher_v44bal4_v2` | 30 | `completed` | 57.00% | 55.32% | 83.33% | 28.72% | 39.10% | 50.38% | 33/40 | 0.2298 | 0.1960 | — | — |
| `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6_ckpt20` | `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6` | 20 | `completed` | 56.91% | 55.44% | 80.00% | 28.09% | 36.84% | 47.37% | 32/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c1_ckpt10` | `qwen4_stage2_mhsp_v2_student_c1` | 10 | `completed` | 56.80% | 58.09% | 36.67% | 2.77% | 38.35% | 51.13% | 36/40 | 0.2975 | 0.3024 | — | — |
| `qwen4_step_q1_rag_final60` | `qwen4_step_q1_clean_text_rag` | 60 | `baseline` | 56.80% | 54.89% | 86.67% | 30.85% | 35.34% | 50.38% | 35/40 | 0.2148 | — | 0.1085 | — |
| `qwen4_stage1_text_teacher_v44bal4_v2_ckpt50` | `qwen4_stage1_text_teacher_v44bal4_v2` | 50 | `completed` | 56.80% | 55.32% | 80.00% | 27.02% | 36.84% | 46.62% | 36/40 | 0.2108 | 0.1980 | — | — |
| `qwen4_base_frozen_text_rag` | `qwen4_base_frozen` | 0 | `baseline` | 56.80% | 55.11% | 83.33% | 29.15% | 36.09% | 48.87% | 34/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt140_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 140 | `completed` | 56.60% | 55.32% | 76.67% | 20.43% | 41.35% | 47.37% | 38/40 | 0.2911 | 0.2733 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt160` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 160 | `completed` | 56.60% | 55.11% | 80.00% | 19.36% | 42.86% | 48.12% | 37/40 | 0.2793 | 0.2895 | — | — |
| `qwen4_stage2_mhsp_v2_student_v3_ckpt30` | `qwen4_stage2_mhsp_v2_student_v3` | 30 | `completed` | 56.60% | 56.81% | 53.33% | 5.32% | 42.86% | 45.86% | 37/40 | 0.2656 | 0.3007 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v3_ckpt30` | `qwen4_stage1_text_teacher_v44bal4_v3` | 30 | `completed` | 56.60% | 55.74% | 70.00% | 8.30% | 37.59% | 44.36% | 34/40 | 0.2561 | 0.1983 | — | — |
| `qwen4_q1c_b_pg4_3_q1_0abs_ar15_access_ckpt30` | `qwen4_q1c_b_pg4_3_q1_0abs_ar15_access` | 30 | `completed` | 56.60% | 55.11% | 80.00% | 28.72% | 36.84% | 46.62% | — | — | — | — | — |
| `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6_ckpt10` | `qwen4_q1c_a_ctrl_reful0_2048_512_lr5e6` | 10 | `completed` | 56.60% | 54.89% | 83.33% | 30.00% | 36.09% | 48.12% | 36/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt25` | `qwen4_stage2_mhsp_v2_student_c2` | 25 | `completed` | 56.40% | 57.45% | 40.00% | 3.83% | 39.85% | 45.86% | 37/40 | 0.3004 | 0.3183 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v3_ckpt120` | `qwen4_stage1_text_teacher_v44bal4_v3` | 120 | `completed` | 56.40% | 55.53% | 70.00% | 7.23% | 38.35% | 50.38% | 37/40 | 0.2770 | 0.2856 | 0.6532 | — |
| `qwen4_stage2_mhsp_v2_student_b2_ckpt5` | `qwen4_stage2_mhsp_v2_student_b2` | 5 | `completed` | 56.40% | 55.32% | 73.33% | 17.66% | 39.10% | 50.38% | 36/40 | 0.2700 | 0.2859 | — | — |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt5` | `qwen4_stage2_mhsp_v2_student_c2` | 5 | `completed` | 56.40% | 57.23% | 43.33% | 2.55% | 40.60% | 44.36% | 37/40 | 0.2650 | 0.2858 | — | — |
| `qwen4_step_q1_mhsp_final60` | `qwen4_step_q1_mhsp_zeroshot` | 60 | `completed` | 56.31% | 54.16% | 90.00% | 30.21% | 36.09% | 45.11% | 35/40 | 0.2312 | — | 0.1068 | — |
| `qwen4_q1c_b_reful15_acc_2048_512_lr5e6_ckpt20` | `qwen4_q1c_b_reful15_acc_2048_512_lr5e6` | 20 | `completed` | 56.31% | 54.80% | 80.00% | 28.51% | 37.59% | 51.13% | 33/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt10` | `qwen4_stage2_mhsp_v2_student_c2` | 10 | `completed` | 56.20% | 57.23% | 40.00% | 2.13% | 38.35% | 49.62% | 36/40 | 0.3086 | 0.3287 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt15` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 15 | `completed` | 56.20% | 57.45% | 36.67% | 1.91% | 37.59% | 50.38% | 36/40 | 0.3028 | 0.3059 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt30` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 30 | `completed` | 56.20% | 56.81% | 46.67% | 2.34% | 37.59% | 50.38% | 35/40 | 0.2900 | 0.2946 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt20` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 20 | `completed` | 56.20% | 57.45% | 36.67% | 2.34% | 37.59% | 48.12% | 36/40 | 0.2844 | 0.2945 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v3_ckpt90` | `qwen4_stage1_text_teacher_v44bal4_v3` | 90 | `completed` | 56.20% | 55.74% | 63.33% | 7.02% | 40.60% | 46.62% | 38/40 | 0.2678 | 0.2860 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt50` | `qwen4_stage1_text_teacher_v44bal4` | 50 | `rejected_non_champion` | 56.20% | 54.26% | 86.67% | 30.64% | 35.34% | 46.62% | 34/40 | 0.2142 | 0.1896 | — | — |
| `qwen4_q1d_a_privfilter_antifa_ckpt20` | `qwen4_q1d_a_privfilter_antifa` | 20 | `completed` | 56.20% | 54.89% | 76.67% | 28.94% | 36.84% | 47.37% | 33/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_v3_ckpt10` | `qwen4_stage2_mhsp_v2_student_v3` | 10 | `completed` | 56.00% | 57.23% | 36.67% | 4.04% | 36.09% | 51.13% | 36/40 | 0.2983 | 0.3117 | — | — |
| `qwen4_stage2_mhsp_v2_student_c1_ckpt20` | `qwen4_stage2_mhsp_v2_student_c1` | 20 | `completed` | 56.00% | 56.38% | 50.00% | 3.62% | 36.84% | 48.87% | 36/40 | 0.2888 | 0.3076 | — | — |
| `qwen4_q1d_b_noprivkl_purece_w21_ckpt20` | `qwen4_q1d_b_noprivkl_purece_w21` | 20 | `completed` | 55.91% | 54.37% | 80.00% | 30.43% | 33.08% | 48.12% | 34/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt40` | `qwen4_stage2_mhsp_v2_student_v2` | 40 | `completed` | 55.80% | 56.81% | 40.00% | 2.98% | 39.10% | 48.12% | 35/40 | 0.2918 | 0.3083 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt25_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 25 | `completed` | 55.80% | 56.81% | 40.00% | 1.91% | 39.10% | 43.61% | 38/40 | 0.2841 | 0.3030 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1_ckpt30` | `qwen4_stage2_mhsp_v2_student_b1` | 30 | `completed` | 55.80% | 54.68% | 73.33% | 20.21% | 38.35% | 51.88% | 37/40 | 0.2720 | 0.2797 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt20_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 20 | `completed` | 55.60% | 56.60% | 40.00% | 2.77% | 38.35% | 48.87% | 36/40 | 0.2920 | 0.2966 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt140` | `qwen4_stage1_text_teacher_v44bal7_v8` | 140 | `completed` | 55.60% | 58.30% | 13.33% | 0.64% | 39.10% | 47.37% | 37/40 | 0.2791 | 0.3104 | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt60` | `qwen4_stage2_mhsp_v2_student_v2` | 60 | `completed` | 55.60% | 56.60% | 40.00% | 2.13% | 38.35% | 47.37% | 37/40 | 0.2686 | 0.2962 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_ckpt10` | `qwen4_stage2_mhsp_v2_student_v4` | 10 | `completed` | 55.60% | 56.38% | 43.33% | 2.98% | 37.59% | 49.62% | 37/40 | 0.2592 | 0.3047 | — | — |
| `qwen4_q1c_b_reful15_acc_2048_512_lr5e6_ckpt10` | `qwen4_q1c_b_reful15_acc_2048_512_lr5e6` | 10 | `completed` | 55.60% | 54.04% | 80.00% | 28.72% | 35.34% | 47.37% | 33/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt30_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 30 | `completed` | 55.40% | 56.81% | 33.33% | 2.34% | 36.84% | 44.36% | 35/40 | 0.3180 | 0.3049 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt15_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 15 | `completed` | 55.40% | 56.81% | 33.33% | 2.13% | 39.10% | 47.37% | 36/40 | 0.2913 | 0.3175 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt120_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 120 | `completed` | 55.40% | 54.04% | 76.67% | 19.79% | 38.35% | 48.12% | 37/40 | 0.2708 | 0.2648 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9c_ckpt40_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9c` | 40 | `completed` | 55.40% | 56.17% | 43.33% | 3.19% | 38.35% | 44.36% | 36/40 | 0.2681 | 0.3052 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt160_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 160 | `completed` | 55.20% | 54.04% | 73.33% | 17.45% | 35.34% | 49.62% | 37/40 | 0.2851 | 0.2873 | — | — |
| `qwen4_stage2_mhsp_v2_student_c1_ckpt25` | `qwen4_stage2_mhsp_v2_student_c1` | 25 | `completed` | 55.20% | 55.53% | 50.00% | 3.83% | 38.35% | 45.11% | 37/40 | 0.2844 | 0.3000 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt120` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 120 | `completed` | 55.20% | 53.62% | 80.00% | 17.45% | 39.85% | 47.37% | 37/40 | 0.2433 | 0.2871 | — | — |
| `qwen4_stage1_text_teacher_v44bal5_v4_ckpt90` | `qwen4_stage1_text_teacher_v44bal5_v4` | 90 | `completed` | 55.20% | 56.60% | 33.33% | 5.74% | 36.84% | 47.37% | 38/40 | 0.1723 | 0.2216 | 0.6995 | — |
| `qwen4_q1d_b_noprivkl_purece_w21_ckpt10` | `qwen4_q1d_b_noprivkl_purece_w21` | 10 | `completed` | 55.20% | 53.40% | 83.33% | 31.28% | 36.84% | 46.62% | — | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt140` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 140 | `completed` | 55.00% | 54.26% | 66.67% | 17.87% | 38.35% | 46.62% | 38/40 | 0.2626 | 0.2729 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt25` | `qwen4_stage1_text_teacher_v44bal4` | 25 | `rejected_non_champion` | 55.00% | 53.19% | 83.33% | 30.43% | 35.34% | 46.62% | 33/40 | 0.2053 | 0.1983 | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt50` | `qwen4_stage2_mhsp_v2_student_v2` | 50 | `completed` | 54.80% | 56.17% | 33.33% | 3.62% | 36.84% | 48.12% | 36/40 | 0.2566 | 0.3000 | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt20` | `qwen4_stage2_mhsp_v2_student_v2` | 20 | `completed` | 54.80% | 56.17% | 33.33% | 2.77% | 36.09% | 47.37% | 36/40 | 0.2511 | 0.3057 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_ckpt30` | `qwen4_stage2_mhsp_v2_student_v4` | 30 | `completed` | 54.60% | 55.53% | 40.00% | 4.68% | 39.85% | 45.11% | 36/40 | 0.2788 | 0.3051 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_ckpt20` | `qwen4_stage2_mhsp_v2_student_v4` | 20 | `completed` | 54.60% | 55.32% | 43.33% | 4.26% | 39.10% | 45.86% | 36/40 | 0.2602 | 0.2772 | — | — |
| `qwen4_stage1_text_teacher_v44bal5_v4_ckpt60` | `qwen4_stage1_text_teacher_v44bal5_v4` | 60 | `completed` | 54.40% | 54.89% | 46.67% | 6.60% | 36.09% | 42.86% | 36/40 | 0.2451 | 0.2501 | 0.6815 | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt30` | `qwen4_stage2_mhsp_v2_student_v2` | 30 | `completed` | 54.00% | 55.74% | 26.67% | 1.70% | 36.84% | 46.62% | 36/40 | 0.2716 | 0.2922 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_v3_ckpt60` | `qwen4_stage1_text_teacher_v44bal4_v3` | 60 | `completed` | 53.71% | 53.94% | 50.00% | 7.45% | 36.09% | 46.62% | 37/40 | 0.2816 | 0.2811 | — | — |
| `qwen4_stage2_mhsp_v2_student_b2_ckpt25` | `qwen4_stage2_mhsp_v2_student_b2` | 25 | `completed` | 53.60% | 52.13% | 76.67% | 19.15% | 34.59% | 46.62% | 36/40 | 0.2705 | 0.3052 | — | — |
| `qwen4_stage2_mhsp_v2_student_b2_ckpt35` | `qwen4_stage2_mhsp_v2_student_b2` | 35 | `completed` | 53.60% | 52.34% | 73.33% | 21.91% | 35.34% | 46.62% | 36/40 | 0.2701 | 0.2843 | — | — |
| `qwen4_stage2_mhsp_v2_student_v2_ckpt10` | `qwen4_stage2_mhsp_v2_student_v2` | 10 | `completed` | 53.60% | 55.11% | 30.00% | 1.49% | 36.09% | 45.11% | 38/40 | 0.2598 | 0.3060 | — | — |
| `qwen4_stage1_text_teacher_v44bal5_v4_ckpt120` | `qwen4_stage1_text_teacher_v44bal5_v4` | 120 | `completed` | 53.60% | 54.89% | 33.33% | 5.53% | 36.84% | 43.61% | 38/40 | 0.1743 | 0.2285 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9a_ckpt120` | `qwen4_stage1_text_teacher_v44bal7_v9a` | 120 | `completed` | 52.20% | 50.43% | 80.00% | 25.96% | 34.59% | 39.10% | 35/40 | 0.2555 | 0.2480 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9a_ckpt120_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9a` | 120 | `completed` | 51.80% | 49.79% | 83.33% | 25.32% | 32.33% | 40.60% | 35/40 | 0.2188 | 0.2503 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt75` | `qwen4_stage1_text_teacher_v44bal4` | 75 | `rejected_non_champion` | 50.70% | 48.83% | 80.00% | 28.72% | 34.59% | 38.35% | 35/40 | 0.2234 | 0.1916 | — | — |
| `qwen4_stage1_text_teacher_v44bal4_ckpt100` | `qwen4_stage1_text_teacher_v44bal4` | 100 | `rejected_non_champion` | 46.29% | 43.71% | 86.67% | 27.45% | 27.82% | 39.10% | 34/40 | 0.2109 | 0.1863 | — | — |
| `qwen4_base_frozen_no_rag` | `qwen4_base_frozen` | 0 | `baseline` | 5.80% | 1.70% | 70.00% | 84.04% | 5.26% | 4.51% | — | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_b1r_ckpt5` | `qwen4_stage2_mhsp_v2_student_b1r` | 5 | `completed` | — | — | — | — | — | — | 36/40 | 0.2969 | 0.2974 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt160` | `qwen4_stage1_text_teacher_v44bal7_v8` | 160 | `completed` | — | — | — | — | — | — | 36/40 | 0.2895 | 0.3007 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1r_ckpt30` | `qwen4_stage2_mhsp_v2_student_b1r` | 30 | `completed` | — | — | — | — | — | — | 36/40 | 0.2880 | 0.2905 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1_ckpt10` | `qwen4_stage2_mhsp_v2_student_b1` | 10 | `completed` | — | — | — | — | — | — | 36/40 | 0.2880 | 0.2805 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1r_ckpt15` | `qwen4_stage2_mhsp_v2_student_b1r` | 15 | `completed` | — | — | — | — | — | — | 36/40 | 0.2821 | 0.2846 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1r_ckpt25` | `qwen4_stage2_mhsp_v2_student_b1r` | 25 | `completed` | — | — | — | — | — | — | 36/40 | 0.2800 | 0.2941 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1r_ckpt35` | `qwen4_stage2_mhsp_v2_student_b1r` | 35 | `completed` | — | — | — | — | — | — | 37/40 | 0.2795 | 0.2881 | — | — |
| `qwen4_stage2_mhsp_v2_student_b2_ckpt40` | `qwen4_stage2_mhsp_v2_student_b2` | 40 | `completed` | — | — | — | — | — | — | 36/40 | 0.2714 | 0.2931 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1_ckpt15` | `qwen4_stage2_mhsp_v2_student_b1` | 15 | `completed` | — | — | — | — | — | — | 37/40 | 0.2699 | 0.2707 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt100` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 100 | `completed` | — | — | — | — | — | — | 35/40 | 0.2681 | 0.2896 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1_ckpt20` | `qwen4_stage2_mhsp_v2_student_b1` | 20 | `completed` | — | — | — | — | — | — | 36/40 | 0.2671 | 0.2862 | — | — |
| `qwen4_stage2_mhsp_v2_student_b2_ckpt15` | `qwen4_stage2_mhsp_v2_student_b2` | 15 | `completed` | — | — | — | — | — | — | 38/40 | 0.2668 | 0.2832 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt120` | `qwen4_stage1_text_teacher_v44bal7_v8` | 120 | `completed` | — | — | — | — | — | — | 35/40 | 0.2598 | 0.3003 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt80_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 80 | `completed` | — | — | — | — | — | — | 37/40 | 0.2593 | 0.2775 | — | — |
| `qwen4_stage2_mhsp_v2_student_a1_ckpt40` | `qwen4_stage2_mhsp_v2_student_a1` | 40 | `completed` | — | — | — | — | — | — | 37/40 | 0.2574 | 0.2529 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt80` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 80 | `completed` | — | — | — | — | — | — | 37/40 | 0.2566 | 0.2696 | — | — |
| `qwen4_stage2_mhsp_v2_student_b2_ckpt10` | `qwen4_stage2_mhsp_v2_student_b2` | 10 | `completed` | — | — | — | — | — | — | 37/40 | 0.2557 | 0.2766 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt100_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 100 | `completed` | — | — | — | — | — | — | 35/40 | 0.2546 | 0.2662 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt40` | `qwen4_stage1_text_teacher_v44bal7_v8` | 40 | `completed` | — | — | — | — | — | — | 34/40 | 0.2529 | 0.2203 | — | — |
| `qwen4_stage1_text_teacher_v44bal6_v5_ckpt120` | `qwen4_stage1_text_teacher_v44bal6_v5` | 120 | `completed` | — | — | — | — | — | — | 38/40 | 0.2480 | 0.2473 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt60` | `qwen4_stage1_text_teacher_v44bal7_v6` | 60 | `completed` | — | — | — | — | — | — | 36/40 | 0.2464 | 0.2408 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9a_ckpt100_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9a` | 100 | `completed` | — | — | — | — | — | — | 37/40 | 0.2457 | 0.2349 | — | — |
| `qwen4_stage2_mhsp_v2_student_a2_ckpt30` | `qwen4_stage2_mhsp_v2_student_a2` | 30 | `completed` | — | — | — | — | — | — | 36/40 | 0.2423 | 0.2565 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9a_ckpt80` | `qwen4_stage1_text_teacher_v44bal7_v9a` | 80 | `completed` | — | — | — | — | — | — | 35/40 | 0.2407 | 0.2223 | — | — |
| `qwen4_stage2_mhsp_v2_student_a1_ckpt20` | `qwen4_stage2_mhsp_v2_student_a1` | 20 | `completed` | — | — | — | — | — | — | 37/40 | 0.2385 | 0.2493 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9a_ckpt80_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9a` | 80 | `completed` | — | — | — | — | — | — | 35/40 | 0.2381 | 0.2310 | — | — |
| `qwen4_stage1_text_teacher_v44bal6_v5_ckpt60` | `qwen4_stage1_text_teacher_v44bal6_v5` | 60 | `completed` | — | — | — | — | — | — | 33/40 | 0.2331 | 0.2231 | — | — |
| `qwen4_stage1_text_teacher_v44bal5_v4_ckpt30` | `qwen4_stage1_text_teacher_v44bal5_v4` | 30 | `completed` | — | — | — | — | — | — | 35/40 | 0.2319 | 0.2273 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_from_base_ckpt40` | `qwen4_stage2_mhsp_v2_student_v4_from_base` | 40 | `completed` | — | — | — | — | — | — | 34/40 | 0.2317 | 0.1945 | — | — |
| `qwen4_stage2_mhsp_v2_student_a1_ckpt10` | `qwen4_stage2_mhsp_v2_student_a1` | 10 | `completed` | — | — | — | — | — | — | 36/40 | 0.2294 | 0.2669 | — | — |
| `qwen4_base_frozen_mhsp` | `qwen4_base_frozen` | 0 | `baseline` | — | — | — | — | — | — | 34/40 | 0.2289 | 0.1973 | — | 0/50 |
| `qwen4_stage1_text_teacher_v44bal7_v9a_ckpt60_mhsp_v2` | `qwen4_stage1_text_teacher_v44bal7_v9a` | 60 | `completed` | — | — | — | — | — | — | 36/40 | 0.2269 | 0.2101 | — | — |
| `qwen4_stage1_text_teacher_v44bal6_v5_ckpt80` | `qwen4_stage1_text_teacher_v44bal6_v5` | 80 | `completed` | — | — | — | — | — | — | 39/40 | 0.2255 | 0.2546 | — | — |
| `qwen4_stage2_mhsp_v2_student_a2_ckpt20` | `qwen4_stage2_mhsp_v2_student_a2` | 20 | `completed` | — | — | — | — | — | — | 37/40 | 0.2254 | 0.2552 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9a_ckpt100` | `qwen4_stage1_text_teacher_v44bal7_v9a` | 100 | `completed` | — | — | — | — | — | — | 37/40 | 0.2222 | 0.2420 | — | — |
| `qwen4_stage2_mhsp_v2_student_a2_ckpt40` | `qwen4_stage2_mhsp_v2_student_a2` | 40 | `completed` | — | — | — | — | — | — | 37/40 | 0.2205 | 0.2631 | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9a_ckpt60` | `qwen4_stage1_text_teacher_v44bal7_v9a` | 60 | `completed` | — | — | — | — | — | — | 36/40 | 0.2177 | 0.2011 | — | — |
| `qwen4_stage2_mhsp_v2_student_v4_from_base_ckpt10` | `qwen4_stage2_mhsp_v2_student_v4_from_base` | 10 | `completed` | — | — | — | — | — | — | 37/40 | 0.2129 | 0.1951 | — | — |
| `qwen4_stage2_mhsp_v2_student_b1r_ckpt20` | `qwen4_stage2_mhsp_v2_student_b1r` | 20 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_b1r_ckpt10` | `qwen4_stage2_mhsp_v2_student_b1r` | 10 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_b2_ckpt30` | `qwen4_stage2_mhsp_v2_student_b2` | 30 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_b2_ckpt20` | `qwen4_stage2_mhsp_v2_student_b2` | 20 | `completed` | — | — | — | — | — | — | 34/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_b1_ckpt25` | `qwen4_stage2_mhsp_v2_student_b1` | 25 | `completed` | — | — | — | — | — | — | 34/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_a2_ckpt10` | `qwen4_stage2_mhsp_v2_student_a2` | 10 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_a1_ckpt30` | `qwen4_stage2_mhsp_v2_student_a1` | 30 | `completed` | — | — | — | — | — | — | 34/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt30` | `qwen4_stage2_mhsp_v2_student_c2` | 30 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt15` | `qwen4_stage2_mhsp_v2_student_c2` | 15 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c1_ckpt40` | `qwen4_stage2_mhsp_v2_student_c1` | 40 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c1_ckpt35` | `qwen4_stage2_mhsp_v2_student_c1` | 35 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c1_ckpt30` | `qwen4_stage2_mhsp_v2_student_c1` | 30 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c1_ckpt15` | `qwen4_stage2_mhsp_v2_student_c1` | 15 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage2_mhsp_v2_student_c1_ckpt5` | `qwen4_stage2_mhsp_v2_student_c1` | 5 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v9b_ckpt60` | `qwen4_stage1_text_teacher_v44bal7_v9b` | 60 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt100` | `qwen4_stage1_text_teacher_v44bal7_v8` | 100 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v8_ckpt80` | `qwen4_stage1_text_teacher_v44bal7_v8` | 80 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt160` | `qwen4_stage1_text_teacher_v44bal7_v6` | 160 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt140` | `qwen4_stage1_text_teacher_v44bal7_v6` | 140 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt120` | `qwen4_stage1_text_teacher_v44bal7_v6` | 120 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt100` | `qwen4_stage1_text_teacher_v44bal7_v6` | 100 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal7_v6_ckpt80` | `qwen4_stage1_text_teacher_v44bal7_v6` | 80 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_stage1_text_teacher_v44bal6_v5_ckpt100` | `qwen4_stage1_text_teacher_v44bal6_v5` | 100 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `qwen4_q1a_final80` | `qwen4_q1a_attn_r8` | 80 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | 0/50 |

## Live Pareto Frontier (`model=qwen4_35b`, `commercial_only=true`)

**Reference Text-RAG Baseline (`qwen4_step_q1_clean_text_rag`):** `L120=0.2148`, `HP(hp500) F1=0.1085 / EM=— / hit=84.0%`, `Wu25=56.80% (non-abs=54.89%, _abs=86.7%, FA=30.85%)`

| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `qwen4_q1b_clean_b10_ckpt50` | `commercial_clean` | 35/40, S1:0 | 0.1942 (-2.06pp) | — (—) | — (—) | 57.52% (+0.72pp) | 36.8% | 83.3% | 28.72% |
| `qwen4_stage2_mhsp_v2_student_c2_ckpt35` | `commercial_clean` | 36/40, S1:0 | 0.2754 (+6.06pp) | 0.7052 (+59.67pp) | 73.6% (-10.40pp) | 57.00% (+0.20pp) | 36.1% | 40.0% | 2.77% |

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

