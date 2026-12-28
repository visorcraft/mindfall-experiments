# Nemotron-3.5-Bolt-E4B (`bolt_e4b`) Leaderboard

- **Partition:** `db/bolt/` + `ledger/bolt/` (embedded MongrelDB + DataFusion SQL)
- **Counts:** `148` runs (`130` `commercial_clean`, `18` `research_only`), `333` checkpoints, `24` failure traces, `31` active retired-hypothesis guards

## Commercial-Clean Evaluated Checkpoints

| Checkpoint | Run | Step | Status | Wu25 | Non-Abs | _abs | FA | Multi | Temp | GenCap | L120 Sym | L120 Ans | HP500 F1 | Suite 1 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `stage1_r32_text_teacher_v44bal7_v8_ckpt180` | `stage1_r32_text_teacher_v44bal7_v8` | 180 | `completed` | 54.40% | 53.19% | 73.33% | 10.85% | 39.85% | 49.62% | 36/40 | 0.3342 | 0.3304 | — | 0/400 |
| `stage1_r64_text_teacher_v44bal4_v3_ckpt180` | `stage1_r64_text_teacher_v44bal4_v3` | 180 | `completed` | 53.60% | 52.55% | 70.00% | 7.02% | 37.59% | 44.36% | 35/40 | 0.2323 | 0.2379 | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_ckpt180` | `stage1_r64_text_teacher_v44bal7_v8_r64` | 180 | `completed` | 52.60% | 51.28% | 73.33% | 11.06% | 39.85% | 48.12% | 36/40 | 0.3203 | 0.3174 | — | — |
| `stage1_r64_text_teacher_v44bal4_v3_ckpt90` | `stage1_r64_text_teacher_v44bal4_v3` | 90 | `completed` | 52.60% | 50.64% | 83.33% | 10.21% | 36.09% | 42.86% | 36/40 | 0.2239 | 0.2336 | — | — |
| `stage1_r64_text_teacher_v44bal4_v3_ckpt135` | `stage1_r64_text_teacher_v44bal4_v3` | 135 | `completed` | 52.40% | 51.49% | 66.67% | 7.87% | 36.84% | 42.86% | 35/40 | 0.2229 | 0.2346 | — | — |
| `s2_v8base_180_v2_ckpt10` | `s2_v8base_180_v2` | 10 | `completed` | 52.00% | 51.06% | 66.67% | 11.06% | 37.59% | 48.87% | 37/40 | 0.3464 | 0.3272 | — | — |
| `stage1_r64_text_teacher_v44bal3_v2_ckpt90` | `stage1_r64_text_teacher_v44bal3_v2` | 90 | `completed` | 52.00% | 51.06% | 66.67% | 7.87% | 36.84% | 44.36% | 37/40 | 0.2005 | 0.2200 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_ckpt180` | `stage1_r32_text_teacher_v44bal7_v8base` | 180 | `completed` | 51.60% | 50.21% | 73.33% | 13.19% | 40.60% | 43.61% | 37/40 | 0.3467 | 0.3241 | 0.5154 | 0/1200 |
| `w21_v2_text_teacher_lowfa_r64_180_ckpt90` | `w21_v2_text_teacher_lowfa_r64_180` | 90 | `completed` | 51.40% | 53.83% | 13.33% | 2.34% | 36.09% | 48.87% | 36/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_ckpt225` | `stage1_r32_text_teacher_v44bal7_v8base` | 225 | `completed` | 51.20% | 49.79% | 73.33% | 12.13% | 36.84% | 45.86% | 37/40 | 0.3568 | 0.3314 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_ckpt135` | `stage1_r32_text_teacher_v44bal7_v8` | 135 | `completed` | 51.20% | 50.21% | 66.67% | 7.66% | 34.59% | 48.12% | 36/40 | 0.3229 | 0.3240 | — | 0/400 |
| `s2_v8base_135_v1b_ckpt45` | `s2_v8base_135_v1b` | 45 | `completed` | 51.20% | 50.64% | 60.00% | 9.79% | 36.09% | 48.12% | 37/40 | 0.3145 | 0.3015 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor_ckpt30` | `stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor` | 30 | `completed` | 51.20% | 49.57% | 76.67% | 6.60% | 36.09% | 48.87% | 37/40 | — | — | — | — |
| `s2_v8base_180_v2_ckpt20` | `s2_v8base_180_v2` | 20 | `completed` | 51.00% | 50.43% | 60.00% | 9.79% | 37.59% | 48.12% | 37/40 | 0.3619 | 0.3272 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_ckpt135` | `stage1_r32_text_teacher_v44bal7_v8base` | 135 | `completed` | 51.00% | 49.36% | 76.67% | 5.96% | 35.34% | 47.37% | 37/40 | 0.3286 | 0.3173 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_ckpt225` | `stage1_r32_text_teacher_v44bal7_v8` | 225 | `completed` | 51.00% | 49.79% | 70.00% | 11.49% | 37.59% | 43.61% | 36/40 | — | — | — | — |
| `w21_v2_text_teacher_lowfa_r64_180_ckpt45` | `w21_v2_text_teacher_lowfa_r64_180` | 45 | `completed` | 51.00% | 52.77% | 23.33% | 2.55% | 36.09% | 42.11% | 36/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_ckpt90` | `stage1_r32_text_teacher_v44bal7_v8` | 90 | `completed` | 50.60% | 50.43% | 53.33% | 5.74% | 33.83% | 48.12% | 36/40 | 0.2868 | 0.2886 | 0.5719 | — |
| `stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor_ckpt45` | `stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor` | 45 | `completed` | 50.40% | 49.15% | 70.00% | 7.02% | 33.83% | 48.12% | 37/40 | 0.3332 | 0.3167 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_anchor135_ckpt180` | `stage1_r32_text_teacher_v44bal7_v8_anchor135` | 180 | `running` | 50.40% | 48.94% | 73.33% | 12.77% | 40.60% | 43.61% | 37/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal3_v2_ckpt180` | `stage1_r64_text_teacher_v44bal3_v2` | 180 | `completed` | 50.40% | 49.79% | 60.00% | 9.15% | 36.09% | 42.86% | 37/40 | — | — | — | — |
| `s2_v8base_180_v2_ckpt30` | `s2_v8base_180_v2` | 30 | `completed` | 50.20% | 49.36% | 63.33% | 10.64% | 35.34% | 45.86% | 37/40 | 0.3601 | 0.3253 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_lowfa_ckpt135` | `stage1_r32_text_teacher_v44bal7_v8base_lowfa` | 135 | `running` | 50.00% | 49.15% | 63.33% | 10.43% | 37.59% | 41.35% | 37/40 | 0.3314 | 0.3106 | — | — |
| `stage2_student_from_r64_v44bal4_v6_ckpt60` | `stage2_student_from_r64_v44bal4_v6` | 60 | `completed` | 50.00% | 50.21% | 46.67% | 4.04% | 42.11% | 42.11% | 36/40 | 0.2656 | 0.2411 | 0.1830 | 0/400 |
| `stage1_r64_text_teacher_v44bal4_v3_ckpt45` | `stage1_r64_text_teacher_v44bal4_v3` | 45 | `completed` | 50.00% | 50.85% | 36.67% | 2.98% | 33.83% | 45.86% | 34/40 | 0.1963 | 0.2427 | — | — |
| `s2_v8_180_s2v6cf_ckpt80` | `s2_v8_180_s2v6cf` | 80 | `completed` | 49.80% | 50.43% | 40.00% | 4.26% | 34.59% | 47.37% | 36/40 | 0.3337 | 0.3144 | 0.2993 | 0/400 |
| `stage2_student_from_r64_v44bal4_v6_ckpt80` | `stage2_student_from_r64_v44bal4_v6` | 80 | `completed` | 49.60% | 49.79% | 46.67% | 4.04% | 41.35% | 40.60% | 35/40 | 0.2625 | 0.2475 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_anchor135_ckpt135` | `stage1_r32_text_teacher_v44bal7_v8_anchor135` | 135 | `running` | 49.40% | 48.94% | 56.67% | 3.83% | 30.83% | 44.36% | 37/40 | 0.3078 | 0.3073 | — | — |
| `stage2_student_from_r64_v44bal4_v6_ckpt40` | `stage2_student_from_r64_v44bal4_v6` | 40 | `completed` | 49.40% | 49.15% | 53.33% | 5.32% | 43.61% | 38.35% | 36/40 | 0.2569 | 0.2311 | 0.1923 | 0/400 |
| `stage1_r64_text_teacher_v44bal4_v5_ckpt180` | `stage1_r64_text_teacher_v44bal4_v5` | 180 | `completed` | 49.40% | 50.85% | 26.67% | 5.96% | 33.83% | 41.35% | 37/40 | 0.1728 | 0.2235 | 0.5467 | — |
| `s2_v8_180_s2v6cf_ckpt90` | `s2_v8_180_s2v6cf` | 90 | `completed` | 49.20% | 49.57% | 43.33% | 4.26% | 32.33% | 45.86% | 36/40 | 0.3057 | 0.3002 | — | — |
| `w21_v2_text_teacher_lowfa_r64_180_ckpt180` | `w21_v2_text_teacher_lowfa_r64_180` | 180 | `completed` | 49.20% | 51.91% | 6.67% | 3.40% | 34.59% | 42.86% | 35/40 | — | — | — | — |
| `s2_v8_180_v2_ckpt20` | `s2_v8_180_v2` | 20 | `completed` | 49.00% | 49.36% | 43.33% | 4.04% | 31.58% | 47.37% | 36/40 | 0.3492 | 0.3315 | — | — |
| `s2_v8_180_s2v6cf_ckpt40` | `s2_v8_180_s2v6cf` | 40 | `completed` | 49.00% | 49.36% | 43.33% | 3.83% | 34.59% | 47.37% | 36/40 | 0.3444 | 0.3174 | 0.2871 | 0/1200 |
| `stage1_r32_text_teacher_v44bal7_v8base_lowfa_ckpt180` | `stage1_r32_text_teacher_v44bal7_v8base_lowfa` | 180 | `running` | 49.00% | 48.30% | 60.00% | 5.74% | 38.35% | 43.61% | 37/40 | 0.3340 | 0.2988 | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_ckpt135` | `stage1_r64_text_teacher_v44bal7_v8_r64` | 135 | `completed` | 49.00% | 47.66% | 70.00% | 7.87% | 32.33% | 42.86% | 36/40 | 0.2991 | 0.2972 | — | — |
| `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding_ckpt80` | `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding` | 80 | `completed` | 49.00% | 49.15% | 46.67% | 5.11% | 39.85% | 39.10% | 35/40 | 0.2580 | 0.2459 | — | — |
| `s2_v8_180_s2v6cf_ckpt100` | `s2_v8_180_s2v6cf` | 100 | `completed` | 48.80% | 49.15% | 43.33% | 4.68% | 31.58% | 48.87% | 36/40 | 0.3371 | 0.3196 | — | — |
| `s2_v8_180_s2v6cf_ckpt70` | `s2_v8_180_s2v6cf` | 70 | `completed` | 48.80% | 50.00% | 30.00% | 4.04% | 30.08% | 47.37% | 36/40 | 0.3078 | 0.3102 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_ckpt90` | `stage1_r32_text_teacher_v44bal7_v8base` | 90 | `completed` | 48.80% | 47.45% | 70.00% | 8.94% | 32.33% | 42.11% | 36/40 | 0.2842 | 0.3011 | — | — |
| `stage2_student_from_r64_v44bal6_v8a_ckpt80` | `stage2_student_from_r64_v44bal6_v8a` | 80 | `completed` | 48.80% | 49.36% | 40.00% | 5.11% | 38.35% | 39.85% | 35/40 | 0.2415 | 0.2383 | 0.1989 | — |
| `stage2_student_from_r64_v44bal4_v7b_bounded_code_ckpt80` | `stage2_student_from_r64_v44bal4_v7b_bounded_code` | 80 | `completed` | 48.80% | 49.15% | 43.33% | 4.26% | 39.85% | 39.85% | 35/40 | 0.2189 | 0.2298 | — | 0/400 |
| `stage1_r64_text_teacher_v44bal4_v5_ckpt135` | `stage1_r64_text_teacher_v44bal4_v5` | 135 | `completed` | 48.80% | 51.28% | 10.00% | 3.62% | 31.58% | 39.85% | 36/40 | 0.1508 | 0.2099 | — | — |
| `stage2_student_from_r64_v44bal6_v8a_ckpt60` | `stage2_student_from_r64_v44bal6_v8a` | 60 | `completed` | 48.60% | 48.94% | 43.33% | 4.26% | 39.10% | 38.35% | 35/40 | 0.2411 | 0.2292 | — | 0/400 |
| `s2_v8_180_s2v6cf_swa_40_70_ckpt0` | `s2_v8_180_s2v6cf_swa_40_70` | 0 | `completed` | 48.40% | 48.94% | 40.00% | 4.89% | 30.08% | 46.62% | 36/40 | 0.3105 | 0.3164 | — | — |
| `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding_ckpt100` | `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding` | 100 | `completed` | 48.40% | 48.72% | 43.33% | 5.96% | 39.85% | 37.59% | 35/40 | 0.2505 | 0.2384 | — | 0/400 |
| `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding_ckpt60` | `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding` | 60 | `completed` | 48.40% | 48.72% | 43.33% | 4.68% | 38.35% | 39.85% | 35/40 | 0.2468 | 0.2441 | — | — |
| `stage1_r64_text_teacher_v44bal3_v2_ckpt45` | `stage1_r64_text_teacher_v44bal3_v2` | 45 | `completed` | 48.40% | 50.00% | 23.33% | 3.62% | 30.08% | 46.62% | 36/40 | — | — | — | — |
| `s2_v8base_180_v2_s2v6cf_ckpt60` | `s2_v8base_180_v2_s2v6cf` | 60 | `completed` | 48.20% | 49.36% | 30.00% | 2.34% | 28.57% | 46.62% | 37/40 | 0.3303 | 0.3113 | — | — |
| `stage1_r32_text_teacher_v44bal7_v7base_ckpt135` | `stage1_r32_text_teacher_v44bal7_v7base` | 135 | `completed` | 48.20% | 48.30% | 46.67% | 6.38% | 30.08% | 45.11% | 36/40 | 0.2613 | 0.2413 | — | — |
| `stage2_student_from_r64_v44bal4_v6_ckpt100` | `stage2_student_from_r64_v44bal4_v6` | 100 | `completed` | 48.20% | 48.30% | 46.67% | 4.26% | 41.35% | 38.35% | 35/40 | 0.2529 | 0.2449 | — | 0/400 |
| `stage2_student_from_r64_v44bal4_v7a_control_ckpt60` | `stage2_student_from_r64_v44bal4_v7a_control` | 60 | `completed` | 48.20% | 48.51% | 43.33% | 2.98% | 43.61% | 37.59% | 36/40 | 0.2501 | 0.2515 | — | — |
| `stage2_student_from_r64_v44bal4_v5_ckpt30` | `stage2_student_from_r64_v44bal4_v5` | 30 | `completed` | 48.10% | 48.61% | 40.00% | 3.83% | 36.09% | 41.35% | 35/40 | 0.2027 | 0.2200 | — | — |
| `s2_v8base_180_v2_s2v6cf_ckpt50` | `s2_v8base_180_v2_s2v6cf` | 50 | `completed` | 48.00% | 48.94% | 33.33% | 2.55% | 29.32% | 47.37% | 37/40 | 0.3485 | 0.3247 | — | — |
| `stage2_student_from_r64_v44bal4_v7b_bounded_code_ckpt100` | `stage2_student_from_r64_v44bal4_v7b_bounded_code` | 100 | `completed` | 48.00% | 48.72% | 36.67% | 3.62% | 36.09% | 40.60% | 35/40 | 0.2480 | 0.2344 | — | — |
| `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding_ckpt40` | `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding` | 40 | `completed` | 48.00% | 48.30% | 43.33% | 4.04% | 36.09% | 39.85% | 36/40 | 0.2292 | 0.2376 | — | — |
| `stage2_student_from_r64_v44bal4_v7b_bounded_code_ckpt60` | `stage2_student_from_r64_v44bal4_v7b_bounded_code` | 60 | `completed` | 48.00% | 47.87% | 50.00% | 4.68% | 40.60% | 37.59% | 35/40 | 0.2275 | 0.2325 | — | — |
| `stage1_r64_text_teacher_v44bal4_v5_ckpt90` | `stage1_r64_text_teacher_v44bal4_v5` | 90 | `completed` | 48.00% | 50.85% | 3.33% | 0.43% | 30.08% | 44.36% | 38/40 | 0.1465 | 0.1985 | 0.4913 | — |
| `stage1_r64_text_teacher_v44bal3_ckpt180` | `stage1_r64_text_teacher_v44bal3` | 180 | `completed` | 48.00% | 46.17% | 76.67% | 14.89% | 38.35% | 33.83% | 37/40 | — | — | — | — |
| `s2_v8base_180_v2_s2v6cf_ckpt70` | `s2_v8base_180_v2_s2v6cf` | 70 | `completed` | 47.80% | 49.36% | 23.33% | 2.98% | 31.58% | 42.86% | 37/40 | 0.3093 | 0.3084 | — | — |
| `stage2_student_from_r64_v44bal4_v7a_control_ckpt40` | `stage2_student_from_r64_v44bal4_v7a_control` | 40 | `completed` | 47.80% | 47.87% | 46.67% | 3.40% | 41.35% | 37.59% | 36/40 | 0.2865 | 0.2480 | — | — |
| `stage2_student_from_r64_v44bal4_v7a_control_ckpt80` | `stage2_student_from_r64_v44bal4_v7a_control` | 80 | `completed` | 47.80% | 47.87% | 46.67% | 3.40% | 39.10% | 39.10% | 35/40 | 0.2559 | 0.2510 | 0.1646 | 0/400 |
| `stage1_r64_text_teacher_v44bal6_v6_ckpt45` | `stage1_r64_text_teacher_v44bal6_v6` | 45 | `completed` | 47.80% | 48.09% | 43.33% | 3.62% | 34.59% | 36.84% | 35/40 | 0.2135 | 0.2345 | — | — |
| `s2_v8_180_soup_70v2_30cf_ckpt0` | `s2_v8_180_soup_70v2_30cf` | 0 | `completed` | 47.60% | 48.30% | 36.67% | 4.04% | 30.83% | 45.11% | 36/40 | 0.3604 | 0.3259 | — | — |
| `s2_v8_180_s2v6cf_ckpt30` | `s2_v8_180_s2v6cf` | 30 | `completed` | 47.60% | 48.30% | 36.67% | 5.11% | 31.58% | 47.37% | 36/40 | 0.3425 | 0.3286 | — | — |
| `s2_v8_180_s2v6cf_ckpt50` | `s2_v8_180_s2v6cf` | 50 | `completed` | 47.60% | 48.51% | 33.33% | 4.26% | 27.82% | 46.62% | 36/40 | 0.3380 | 0.3227 | — | — |
| `stage2_student_from_r64_v44bal4_v7a_control_ckpt100` | `stage2_student_from_r64_v44bal4_v7a_control` | 100 | `completed` | 47.60% | 48.09% | 40.00% | 4.26% | 39.85% | 40.60% | 35/40 | 0.2691 | 0.2579 | 0.1648 | 0/400 |
| `stage2_student_from_r64_v44bal6_v8a_ckpt40` | `stage2_student_from_r64_v44bal6_v8a` | 40 | `completed` | 47.60% | 48.30% | 36.67% | 3.62% | 38.35% | 36.84% | 36/40 | 0.2473 | 0.2296 | — | — |
| `stage2_student_from_r64_v44bal4_v6_ckpt20` | `stage2_student_from_r64_v44bal4_v6` | 20 | `completed` | 47.60% | 47.87% | 43.33% | 4.89% | 40.60% | 33.08% | 36/40 | 0.2460 | 0.2266 | — | — |
| `stage1_r64_text_teacher_v44bal3_ckpt90` | `stage1_r64_text_teacher_v44bal3` | 90 | `completed` | 47.60% | 46.60% | 63.33% | 8.94% | 33.83% | 38.35% | 36/40 | — | — | — | — |
| `s2_v8_180_v2_tkl075_ckpt20` | `s2_v8_180_v2_tkl075` | 20 | `completed` | 47.40% | 48.09% | 36.67% | 4.68% | 30.08% | 45.11% | 36/40 | 0.3793 | 0.3380 | — | — |
| `s2_v8_180_v2_ckpt40` | `s2_v8_180_v2` | 40 | `completed` | 47.40% | 48.09% | 36.67% | 4.68% | 29.32% | 47.37% | 36/40 | 0.3473 | 0.3198 | — | — |
| `s2_v8_180_v2_tkl075_ckpt40` | `s2_v8_180_v2_tkl075` | 40 | `completed` | 47.40% | 47.66% | 43.33% | 4.04% | 33.08% | 42.86% | 36/40 | 0.3343 | 0.3268 | — | — |
| `stage2_student_from_r64_v44bal4_v5_ckpt60` | `stage2_student_from_r64_v44bal4_v5` | 60 | `completed` | 47.40% | 47.45% | 46.67% | 4.47% | 35.34% | 41.35% | 35/40 | 0.2077 | 0.2209 | — | — |
| `stage2_student_from_r64_v44bal4_v5_ckpt150` | `stage2_student_from_r64_v44bal4_v5` | 150 | `completed` | 47.40% | 46.81% | 56.67% | 7.66% | 31.58% | 40.60% | 35/40 | 0.1794 | 0.2089 | 0.2236 | — |
| `s2_v8_180_v2_tkl075_ckpt30` | `s2_v8_180_v2_tkl075` | 30 | `completed` | 47.20% | 47.87% | 36.67% | 4.04% | 30.83% | 45.86% | 36/40 | 0.3838 | 0.3389 | — | — |
| `s2_v8_180_s2v6cf_ckpt20` | `s2_v8_180_s2v6cf` | 20 | `completed` | 47.20% | 47.45% | 43.33% | 4.68% | 30.83% | 42.11% | 36/40 | 0.3313 | 0.3168 | — | — |
| `s2_v8_180_s2v6cf_ckpt60` | `s2_v8_180_s2v6cf` | 60 | `completed` | 47.20% | 48.51% | 26.67% | 4.04% | 30.83% | 45.86% | 36/40 | 0.3296 | 0.3134 | — | — |
| `stage1_r32_text_teacher_v44bal7_v7_ckpt135` | `stage1_r32_text_teacher_v44bal7_v7` | 135 | `completed` | 47.20% | 47.45% | 43.33% | 6.60% | 30.08% | 45.86% | 36/40 | 0.2592 | 0.2504 | — | — |
| `direct_r32_kv70_text30_v44bal3_ckpt150` | `direct_r32_kv70_text30_v44bal3` | 150 | `completed` | 47.20% | 46.38% | 60.00% | 12.34% | 35.34% | 39.85% | 35/40 | 0.1192 | 0.2037 | 0.2483 | 0/600 |
| `s2_v8_180_v2_tkl075_ckpt50` | `s2_v8_180_v2_tkl075` | 50 | `completed` | 47.00% | 47.45% | 40.00% | 4.04% | 28.57% | 44.36% | 36/40 | 0.3466 | 0.3227 | — | — |
| `s2_v8_180_s2v6cf_swa_40_80_ckpt0` | `s2_v8_180_s2v6cf_swa_40_80` | 0 | `completed` | 47.00% | 47.45% | 40.00% | 3.62% | 31.58% | 45.11% | 36/40 | 0.3383 | 0.3088 | — | — |
| `stage1_r64_text_teacher_v44bal4_v5_ckpt45` | `stage1_r64_text_teacher_v44bal4_v5` | 45 | `completed` | 47.00% | 49.79% | 3.33% | 0.43% | 31.58% | 45.86% | 38/40 | 0.1883 | 0.2273 | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa_ckpt180` | `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa` | 180 | `completed` | 47.00% | 45.11% | 76.67% | 5.74% | 35.34% | 39.85% | 36/40 | — | — | — | — |
| `stage2_student_from_r32_v44bal7_v8b_ckpt20` | `stage2_student_from_r32_v44bal7_v8b` | 20 | `completed` | 46.80% | 47.23% | 40.00% | 4.04% | 29.32% | 42.86% | 36/40 | 0.3628 | 0.3338 | — | — |
| `stage2_student_from_r64_v44bal6_v8a_ckpt100` | `stage2_student_from_r64_v44bal6_v8a` | 100 | `completed` | 46.80% | 47.02% | 43.33% | 4.68% | 39.10% | 36.84% | 35/40 | 0.2407 | 0.2322 | — | — |
| `stage2_student_from_r64_v44bal4_v5_ckpt90` | `stage2_student_from_r64_v44bal4_v5` | 90 | `completed` | 46.80% | 47.23% | 40.00% | 7.02% | 30.08% | 43.61% | 35/40 | 0.1817 | 0.2198 | — | — |
| `direct_r32_kv70_text30_v44bal3_ckpt120` | `direct_r32_kv70_text30_v44bal3` | 120 | `completed` | 46.80% | 46.60% | 50.00% | 10.43% | 35.34% | 36.09% | 35/40 | 0.1377 | 0.1967 | 0.2402 | 0/600 |
| `stage1_r64_text_teacher_v44bal3_ckpt135` | `stage1_r64_text_teacher_v44bal3` | 135 | `completed` | 46.80% | 44.89% | 76.67% | 17.66% | 35.34% | 34.59% | 36/40 | — | — | — | — |
| `w21_v2_ctrl_abs015_r16_180_ckpt180` | `w21_v2_ctrl_abs015_r16_180` | 180 | `completed` | 46.80% | 48.30% | 23.33% | 2.98% | 29.32% | 44.36% | 35/40 | — | — | — | — |
| `s2_v8_180_v2_ckpt60` | `s2_v8_180_v2` | 60 | `completed` | 46.60% | 47.02% | 40.00% | 5.32% | 32.33% | 44.36% | 36/40 | 0.3258 | 0.3124 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_ckpt45` | `stage1_r32_text_teacher_v44bal7_v8` | 45 | `completed` | 46.60% | 46.17% | 53.33% | 7.87% | 30.83% | 42.11% | 36/40 | 0.2184 | 0.2505 | — | — |
| `stage2_student_from_r32_v44bal7_v8b_ckpt60` | `stage2_student_from_r32_v44bal7_v8b` | 60 | `completed` | 46.40% | 46.81% | 40.00% | 4.68% | 29.32% | 41.35% | 36/40 | 0.3472 | 0.3215 | — | — |
| `s2_v8_180_s2v6cf_ckpt10` | `s2_v8_180_s2v6cf` | 10 | `completed` | 46.40% | 46.60% | 43.33% | 4.26% | 31.58% | 40.60% | 36/40 | 0.3222 | 0.3047 | — | — |
| `s2_v8_r64_180_s2v6cf_ckpt80` | `s2_v8_r64_180_s2v6cf` | 80 | `completed` | 46.40% | 47.45% | 30.00% | 4.04% | 30.08% | 43.61% | 36/40 | 0.3183 | 0.3155 | — | — |
| `w21_direct_mixed_kv75_text25_r16_s150_ckpt90` | `w21_direct_mixed_kv75_text25_r16_s150` | 90 | `completed` | 46.40% | 47.45% | 30.00% | 7.87% | 32.33% | 38.35% | 36/40 | 0.2671 | 0.2611 | 0.1695 | 0/600 |
| `direct_r32_kv70_text30_v44bal4_ckpt150` | `direct_r32_kv70_text30_v44bal4` | 150 | `completed` | 46.40% | 45.11% | 66.67% | 10.43% | 34.59% | 33.83% | 35/40 | 0.2057 | 0.2422 | — | 0/1200 |
| `stage2_student_from_r32_v44bal7_v8b_ckpt40` | `stage2_student_from_r32_v44bal7_v8b` | 40 | `completed` | 46.20% | 46.38% | 43.33% | 4.68% | 29.32% | 41.35% | 36/40 | 0.3461 | 0.3176 | — | — |
| `s2_v8_180_v2_ckpt10` | `s2_v8_180_v2` | 10 | `completed` | 46.20% | 46.81% | 36.67% | 4.89% | 25.56% | 44.36% | 36/40 | 0.3375 | 0.3218 | — | — |
| `s2_v8_180_v2_tkl075_ckpt80` | `s2_v8_180_v2_tkl075` | 80 | `completed` | 46.20% | 46.60% | 40.00% | 4.89% | 30.83% | 44.36% | 36/40 | 0.3229 | 0.3164 | — | — |
| `stage2_student_from_r64_v44bal4_v4_ckpt120` | `stage2_student_from_r64_v44bal4_v4` | 120 | `rejected_non_champion` | 46.20% | 46.17% | 46.67% | 5.53% | 32.33% | 35.34% | 36/40 | 0.1635 | 0.2074 | 0.3785 | — |
| `w21_v2_text_teacher_lowfa_r64_180_ckpt135` | `w21_v2_text_teacher_lowfa_r64_180` | 135 | `completed` | 46.20% | 48.72% | 6.67% | 2.77% | 29.32% | 41.35% | 35/40 | — | — | — | — |
| `w21_text_teacher_r16_180_ckpt135` | `w21_text_teacher_r16_180` | 135 | `completed` | 46.20% | 44.89% | 66.67% | 23.40% | 27.82% | 40.60% | 35/40 | — | — | — | — |
| `s2_v8base_135_v1a_ckpt60` | `s2_v8base_135_v1a` | 60 | `completed` | 46.00% | 46.38% | 40.00% | 3.40% | 27.82% | 45.11% | 37/40 | 0.3192 | 0.2958 | — | — |
| `stage2_student_from_r64_v44bal4_v4_ckpt90` | `stage2_student_from_r64_v44bal4_v4` | 90 | `rejected_non_champion` | 46.00% | 45.96% | 46.67% | 5.74% | 35.34% | 34.59% | 36/40 | 0.1832 | 0.2257 | — | — |
| `s2_v8_180_v2_tkl075_ckpt100` | `s2_v8_180_v2_tkl075` | 100 | `completed` | 45.80% | 45.96% | 43.33% | 5.11% | 31.58% | 42.11% | 36/40 | 0.3383 | 0.3236 | — | — |
| `stage2_student_from_r32_v44bal7_v8d_ckpt20` | `stage2_student_from_r32_v44bal7_v8d` | 20 | `completed` | 45.80% | 45.96% | 43.33% | 4.47% | 28.57% | 42.86% | 36/40 | 0.3273 | 0.3136 | — | — |
| `s2_v8base_135_v1a_ckpt40` | `s2_v8base_135_v1a` | 40 | `completed` | 45.80% | 46.81% | 30.00% | 1.91% | 29.32% | 44.36% | 37/40 | 0.3146 | 0.2823 | — | — |
| `w21_direct_mixed_kv75_text25_r16_s150_ckpt120` | `w21_direct_mixed_kv75_text25_r16_s150` | 120 | `completed` | 45.60% | 47.45% | 16.67% | 3.83% | 32.33% | 36.84% | 36/40 | 0.2814 | 0.2782 | 0.1908 | — |
| `s2_v8_180_v2_ckpt30` | `s2_v8_180_v2` | 30 | `completed` | 45.40% | 46.38% | 30.00% | 4.04% | 27.07% | 41.35% | 36/40 | 0.3662 | 0.3225 | — | — |
| `stage2_student_from_r32_v44bal7_v8d_ckpt30` | `stage2_student_from_r32_v44bal7_v8d` | 30 | `completed` | 45.40% | 45.53% | 43.33% | 5.11% | 27.07% | 41.35% | 36/40 | 0.3573 | 0.3123 | — | — |
| `champion_base_r16_150_b_kv75_text25_ckpt150` | `champion_base_r16_150_b_kv75_text25` | 150 | `completed` | 45.40% | 46.38% | 30.00% | 5.32% | 33.08% | 33.08% | 35/40 | 0.1957 | 0.2338 | 0.1917 | 0/600 |
| `stage2_student_from_r64_v44bal4_v4_ckpt150` | `stage2_student_from_r64_v44bal4_v4` | 150 | `rejected_non_champion` | 45.20% | 44.26% | 60.00% | 8.72% | 34.59% | 34.59% | 36/40 | 0.1595 | 0.1994 | — | 0/1200 |
| `direct_r32_kv70_text30_v44bal3_ckpt90` | `direct_r32_kv70_text30_v44bal3` | 90 | `completed` | 45.20% | 44.04% | 63.33% | 13.19% | 35.34% | 35.34% | 35/40 | 0.1490 | 0.1876 | 0.1977 | 0/600 |
| `stage1_r64_text_teacher_v44bal3_ckpt45` | `stage1_r64_text_teacher_v44bal3` | 45 | `completed` | 45.00% | 43.19% | 73.33% | 18.72% | 31.58% | 42.11% | 36/40 | — | — | — | — |
| `w21_text_teacher_r16_180_ckpt180` | `w21_text_teacher_r16_180` | 180 | `completed` | 45.00% | 44.47% | 53.33% | 18.72% | 28.57% | 37.59% | 35/40 | — | — | — | — |
| `stage2_student_from_r32_v44bal7_v8d_ckpt40` | `stage2_student_from_r32_v44bal7_v8d` | 40 | `completed` | 44.80% | 45.11% | 40.00% | 4.89% | 30.08% | 38.35% | 36/40 | 0.3663 | 0.3168 | — | — |
| `champion_base_r16_fa4_150_kv75_text25_pa025_w21v2_ckpt150` | `champion_base_r16_fa4_150_kv75_text25_pa025_w21v2` | 150 | `completed` | 44.80% | 45.74% | 30.00% | 5.53% | 30.08% | 33.08% | 35/40 | — | — | — | — |
| `w21_v2_ctrl_abs015_r16_180_ckpt135` | `w21_v2_ctrl_abs015_r16_180` | 135 | `completed` | 44.80% | 46.81% | 13.33% | 2.34% | 25.56% | 42.11% | 35/40 | — | — | — | — |
| `direct_r32_fa5_plus22_kv70_text30_v44bal3_ckpt150` | `direct_r32_fa5_plus22_kv70_text30_v44bal3` | 150 | `completed` | 44.60% | 44.68% | 43.33% | 7.23% | 32.33% | 37.59% | 36/40 | 0.1665 | 0.2081 | — | — |
| `w21_direct_mixed_kv75_text25_r16_s150_ckpt150` | `w21_direct_mixed_kv75_text25_r16_s150` | 150 | `completed` | 44.40% | 45.11% | 33.33% | 8.30% | 35.34% | 38.35% | 36/40 | 0.3089 | 0.2895 | 0.1982 | 0/600 |
| `champion_base_r16_150_b_kv75_text25_pa025_ckpt100` | `champion_base_r16_150_b_kv75_text25_pa025` | 100 | `completed` | 44.40% | — | 26.67% | 5.32% | — | — | 35/40 | — | — | — | — |
| `champion_base_r16_150_a_kv100_ckpt150` | `champion_base_r16_150_a_kv100` | 150 | `completed` | 44.40% | 44.68% | 40.00% | 7.02% | 32.33% | 30.83% | 34/40 | — | — | — | — |
| `s2_v8base_180_v1_ckpt40` | `s2_v8base_180_v1` | 40 | `completed` | 44.20% | 44.47% | 40.00% | 4.47% | 30.83% | 39.85% | 37/40 | 0.3399 | 0.2986 | — | — |
| `champion_base_r16_fa5_plus22_kv75_text25_s100_ckpt100` | `champion_base_r16_fa5_plus22_kv75_text25_s100` | 100 | `completed` | 43.80% | 44.47% | 33.33% | 8.72% | 29.32% | 36.09% | 34/40 | — | — | 0.1802 | 0/600 |
| `champion_base_r16_150_b_kv75_text25_ckpt100` | `champion_base_r16_150_b_kv75_text25` | 100 | `completed` | 43.80% | 44.89% | 26.67% | 5.32% | 32.33% | 28.57% | 34/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v7base_ckpt90` | `stage1_r32_text_teacher_v44bal7_v7base` | 90 | `completed` | 43.60% | 45.32% | 16.67% | 1.91% | 22.56% | 36.09% | 36/40 | 0.2374 | 0.2153 | — | — |
| `direct_r32_fa5_plus22_kv70_text30_v44bal3_ckpt120` | `direct_r32_fa5_plus22_kv70_text30_v44bal3` | 120 | `completed` | 43.60% | 43.40% | 46.67% | 8.51% | 28.57% | 38.35% | 36/40 | — | — | — | — |
| `champion_base_r16_150_b_kv75_text25_pa025_ckpt150` | `champion_base_r16_150_b_kv75_text25_pa025` | 150 | `completed` | 43.40% | 44.68% | 23.33% | 5.11% | 32.33% | 28.57% | 35/40 | 0.2275 | 0.2516 | — | — |
| `champion_base_r16_fa5_plus22_kv75_text25_s100_ckpt75` | `champion_base_r16_fa5_plus22_kv75_text25_s100` | 75 | `completed` | 43.40% | — | 40.00% | 9.36% | — | — | 34/40 | — | — | — | — |
| `stage2_student_from_r32_v44bal7_v8c_ckpt20` | `stage2_student_from_r32_v44bal7_v8c` | 20 | `completed` | 43.20% | 42.98% | 46.67% | 7.02% | 25.56% | 35.34% | 36/40 | 0.3321 | 0.3071 | — | — |
| `stage1_r32_text_teacher_v44bal7_v7_ckpt90` | `stage1_r32_text_teacher_v44bal7_v7` | 90 | `completed` | 43.00% | 44.89% | 13.33% | 1.06% | 21.05% | 35.34% | 35/40 | 0.2863 | 0.2372 | — | — |
| `s2_v8base_180_v1_ckpt60` | `s2_v8base_180_v1` | 60 | `completed` | 42.80% | 42.55% | 46.67% | 4.89% | 27.82% | 38.35% | 37/40 | 0.3577 | 0.3096 | — | — |
| `s2_v8base_180_v2_s2v6cf_ckpt20` | `s2_v8base_180_v2_s2v6cf` | 20 | `completed` | 42.80% | 43.62% | 30.00% | 2.77% | 25.56% | 30.83% | 37/40 | 0.3313 | 0.3264 | — | — |
| `bolt_w20_clean_text_rag_from_base_final` | `bolt_w20_clean_text_rag_from_base` | 120 | `baseline` | 42.80% | 45.11% | 6.67% | 1.70% | 22.60% | 30.10% | 36/40 | 0.3289 | 0.3027 | 0.3551 | 0/1200 |
| `champion_base_r16_150_b_kv75_text25_pa025_ckpt125` | `champion_base_r16_150_b_kv75_text25_pa025` | 125 | `completed` | 42.60% | 43.83% | 23.33% | 6.17% | 33.08% | 25.56% | 35/40 | 0.2242 | 0.2525 | — | — |
| `bolt_b6_vm6_ckpt30` | `bolt_b6_vm6_parent` | 30 | `completed` | 42.20% | 44.68% | 3.33% | 0.21% | 26.32% | 27.07% | 36/40 | 0.3293 | 0.2889 | — | 0/50 |
| `bolt_b7_assertive_g4_2_ckpt5` | `bolt_b7_assertive_g4_2` | 5 | `completed` | 42.00% | 44.26% | 6.67% | 0.85% | 27.07% | 25.56% | 36/40 | 0.3319 | 0.2834 | — | 0/50 |
| `bolt_b5_oscar_r64_vm5_ckpt8` | `bolt_b5_oscar_r64_vm5` | 8 | `completed` | 42.00% | — | — | — | — | — | 36/40 | 0.3147 | — | — | 0/50 |
| `bolt_b5_ar5e5_g4_1_ckpt20` | `bolt_b5_ar5e5_g4_1` | 20 | `completed` | 42.00% | 44.47% | 3.33% | 0.64% | 24.80% | 27.80% | 36/40 | 0.2692 | 0.2550 | — | 0/50 |
| `bolt_b6_vm6_ckpt20` | `bolt_b6_vm6_parent` | 20 | `completed` | 41.80% | 44.47% | 0.00% | 0.21% | — | — | 36/40 | 0.3417 | 0.2892 | — | 0/50 |
| `champion_base_r16_150_a_kv100_ckpt50` | `champion_base_r16_150_a_kv100` | 50 | `completed` | 41.60% | 41.28% | 46.67% | 19.79% | 28.57% | 27.07% | — | — | — | — | — |
| `modal_champion_merge80_gentle8_ckpt8` | `modal_champion_merge80_gentle8` | 8 | `completed` | 41.60% | 44.26% | 0.00% | 0.64% | 22.56% | 25.56% | — | — | — | — | — |
| `bolt_base_frozen_rag` | `bolt_base_frozen` | 0 | `baseline` | 41.40% | 38.94% | 80.00% | 32.55% | — | — | 34/40 | 0.1803 | 0.1861 | 0.1616 | — |
| `champion_b5_mcodefix_nop10b_gentlelr_mstmp_s8_ckpt2` | `champion_b5_mcodefix_nop10b_gentlelr_mstmp_s8` | 2 | `completed` | 41.40% | 44.04% | 0.00% | 0.85% | 24.06% | 26.32% | — | — | — | — | — |
| `bolt_w20_clean_rag_zeroshot_kv_final` | `bolt_w20_clean_rag_zeroshot_kv` | 0 | `completed` | 41.20% | 42.98% | 13.33% | 3.19% | 26.30% | 24.10% | 36/40 | 0.2923 | 0.2564 | 0.2110 | 0/50 |
| `bolt_b5_cell_g_ckpt10` | `bolt_b5_cell_g_rpo_vjp` | 10 | `completed` | 41.20% | 42.98% | 13.33% | 3.40% | 29.32% | 22.60% | 36/40 | 0.2761 | 0.2470 | — | 0/50 |
| `b5_w20_merge_90_10_ckpt0` | `b5_w20_merge_90_10` | 0 | `completed` | 41.20% | 43.83% | 0.00% | 0.85% | 23.31% | 25.56% | — | — | — | — | — |
| `bolt_b5_ar2p5e5_g4_2_ckpt20` | `bolt_b5_ar2p5e5_g4_2` | 20 | `completed` | 41.00% | 43.19% | 6.67% | 2.34% | 25.60% | 25.60% | 36/40 | 0.3130 | 0.2644 | — | 0/50 |
| `champion_base_r16_fa4_150_kv75_text25_pa025_w21v2_v44bal3_ckpt100` | `champion_base_r16_fa4_150_kv75_text25_pa025_w21v2_v44bal3` | 100 | `completed` | 41.00% | 40.43% | 50.00% | 12.13% | 28.57% | 27.82% | 35/40 | — | — | — | — |
| `bolt_b7_r2_g4_1_ckpt5` | `bolt_b7_r2_g4_1` | 5 | `completed` | 40.80% | 43.19% | 3.33% | 1.06% | 24.80% | 24.10% | 36/40 | 0.3027 | 0.2646 | — | 0/50 |
| `champion_b5_mcodefix_nop10b_gentlelr_mstmp_s8_ckpt4` | `champion_b5_mcodefix_nop10b_gentlelr_mstmp_s8` | 4 | `completed` | 40.80% | 43.40% | 0.00% | 0.85% | 21.80% | 26.32% | — | — | — | — | — |
| `modal_champion_merge80_gentle8_ckpt2` | `modal_champion_merge80_gentle8` | 2 | `completed` | 40.80% | 43.40% | — | 0.85% | 25.56% | 24.81% | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_ckpt5` | `champion_w20_b5recipe_targeted25` | 5 | `completed` | 40.80% | 42.55% | 13.33% | 4.04% | 24.06% | 24.06% | — | — | — | — | — |
| `bolt_b7_assertive_g4_2_ckpt10` | `bolt_b7_assertive_g4_2` | 10 | `completed` | 40.60% | — | — | — | — | — | 36/40 | 0.3230 | — | — | 0/50 |
| `modal_champion_merge80_gentle8_ckpt0` | `modal_champion_merge80_gentle8` | 0 | `completed` | 40.60% | 42.98% | 3.33% | 1.06% | 24.06% | 24.06% | — | — | — | — | — |
| `s22_colab_g4_h100_3_ctrl_bal_v2_ckpt5` | `s22_colab_g4_h100_3_ctrl_bal_v2` | 5 | `completed` | 40.60% | 42.98% | 3.33% | 0.64% | 23.31% | 24.81% | — | — | — | — | — |
| `bolt_s4a_4l_k4v8_l23q8_eval30` | `bolt_s4a_4l_k4v8_l23q8` | 30 | `completed` | 40.60% | 43.19% | 0.00% | 0.43% | 24.06% | 25.56% | — | — | — | — | — |
| `bolt_b10_ax_d_vm3_brier4_tok2m60_ms2x_ckpt10` | `bolt_b10_ax_d_vm3_brier4_tok2m60_ms2x` | 10 | `completed` | 40.20% | 42.55% | 3.33% | 0.21% | 24.81% | 23.31% | 36/40 | 0.3258 | 0.2773 | — | — |
| `bolt_b9_ax6_vm8_ckpt30` | `bolt_b9_ax6_vm8_oscar_freeze_mlp` | 30 | `completed` | 40.20% | 41.70% | 16.67% | 4.04% | 26.30% | 22.60% | 36/40 | 0.2857 | 0.2540 | — | — |
| `champion_base_r32_fa5_plus22_150_kv50_text50_w21v2_ckpt150` | `champion_base_r32_fa5_plus22_150_kv50_text50_w21v2` | 150 | `completed` | 40.20% | 41.28% | 23.33% | 3.83% | 28.57% | 27.82% | — | — | — | — | — |
| `champion_base_r16_fa5_plus22_kv75_text25_s100_ckpt50` | `champion_base_r16_fa5_plus22_kv75_text25_s100` | 50 | `completed` | 40.20% | — | — | — | — | — | — | — | — | — | — |
| `champion_base_r16_kvfirst80_ckpt20` | `champion_base_r16_kvfirst80` | 20 | `completed` | 40.20% | 37.23% | 86.67% | 35.11% | 24.06% | 25.56% | — | — | — | — | — |
| `b5_w20_merge_85_15_ckpt0` | `b5_w20_merge_85_15` | 0 | `completed` | 40.20% | 42.77% | 0.00% | 0.64% | 21.80% | 23.31% | — | — | — | — | — |
| `bolt_b11_1_vm6_ckpt30_t_axa_ckpt10` | `bolt_b11_1_vm6_ckpt30_t_axa` | 10 | `completed` | 40.00% | 42.13% | 6.67% | 0.85% | 22.56% | 23.31% | 36/40 | 0.3274 | 0.2814 | — | — |
| `bolt_b9_ax7_vm3_ckpt10` | `bolt_b9_ax7_vm3_decoupled_abs_tok2m60` | 10 | `completed` | 40.00% | 42.13% | 6.67% | 0.43% | 21.80% | 24.10% | 36/40 | 0.3174 | 0.2691 | — | — |
| `champion_b5_mcodefix_nop10b_gentlelr_mstmp_s8_ckpt8` | `champion_b5_mcodefix_nop10b_gentlelr_mstmp_s8` | 8 | `completed` | 40.00% | 42.55% | 0.00% | 0.85% | 24.81% | 21.80% | — | — | — | — | — |
| `champion_base_r16_kvfirst80_ckpt30` | `champion_base_r16_kvfirst80` | 30 | `completed` | 40.00% | 37.23% | 83.33% | 33.19% | 24.81% | 24.81% | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_qa1024_ckpt20` | `champion_w20_b5recipe_targeted25_qa1024` | 20 | `completed` | 40.00% | 42.13% | 6.67% | 1.91% | 22.56% | 25.56% | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_ckpt30` | `champion_w20_b5recipe_targeted25` | 30 | `completed` | 40.00% | 42.34% | 3.33% | 2.34% | 21.05% | 26.32% | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_ckpt25` | `champion_w20_b5recipe_targeted25` | 25 | `completed` | 40.00% | 42.34% | 3.33% | 1.91% | 21.80% | 27.07% | — | — | — | — | — |
| `bolt_b9_ax3_vm5_ckpt10` | `bolt_b9_ax3_vm5_merge_global_r64` | 10 | `completed` | 39.80% | 42.13% | 3.33% | 0.43% | 23.30% | 24.10% | 36/40 | 0.3219 | 0.2701 | — | — |
| `champion_b5_mcodefix_nop10b_gentlelr_mstmp_s8_ckpt6` | `champion_b5_mcodefix_nop10b_gentlelr_mstmp_s8` | 6 | `completed` | 39.80% | 42.34% | 0.00% | 0.64% | 23.31% | 23.31% | — | — | — | — | — |
| `b5_w20_merge_70_30_ckpt0` | `b5_w20_merge_70_30` | 0 | `completed` | 39.80% | 42.34% | 0.00% | 0.85% | 23.31% | 23.31% | — | — | — | — | — |
| `modal_champion_merge80_gentle8_ckpt4` | `modal_champion_merge80_gentle8` | 4 | `completed` | 39.80% | 42.13% | 3.33% | 0.85% | 21.05% | 24.06% | — | — | — | — | — |
| `champion_b5_readout29_35_41_w20facts_s12_ckpt12` | `champion_b5_readout29_35_41_w20facts_s12` | 12 | `completed` | 39.80% | 42.34% | 0.00% | 0.85% | 24.06% | 21.05% | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_qa1024_ckpt30` | `champion_w20_b5recipe_targeted25_qa1024` | 30 | `completed` | 39.80% | 42.13% | 3.33% | 2.13% | 21.80% | 26.32% | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_ckpt15` | `champion_w20_b5recipe_targeted25` | 15 | `completed` | 39.80% | 41.91% | 6.67% | 2.34% | 22.56% | 26.32% | — | — | — | — | — |
| `bolt_b9_ax4_vm7_ckpt10` | `bolt_b9_ax4_vm7_bridge2hop_only` | 10 | `completed` | 39.60% | 41.70% | 6.67% | 0.85% | 21.80% | 23.30% | 36/40 | 0.3175 | 0.2772 | — | — |
| `bolt_b10_ax_c_vm6_crown_brier2_ckpt10` | `bolt_b10_ax_c_vm6_crown_brier2` | 10 | `completed` | 39.60% | 41.70% | 6.67% | 0.64% | 22.56% | 23.31% | 36/40 | 0.3118 | 0.2597 | — | — |
| `bolt_b6_dpo_g4_1_ckpt5` | `bolt_b6_dpo_g4_1` | 5 | `completed` | 39.60% | 41.91% | 3.33% | 0.64% | 24.10% | 24.10% | 36/40 | 0.3031 | 0.2654 | — | 0/50 |
| `bolt_b10_ax_e_vm5_merge_global_r64_mh0_ckpt10` | `bolt_b10_ax_e_vm5_merge_global_r64_mh0` | 10 | `completed` | 39.60% | 41.91% | 3.33% | 0.21% | 23.31% | 22.56% | 36/40 | 0.3006 | 0.2651 | — | — |
| `champion_base_r16_fa4_150_kv75_text25_pa025_w21v2_v44bal3_ckpt150` | `champion_base_r16_fa4_150_kv75_text25_pa025_w21v2_v44bal3` | 150 | `completed` | 39.60% | 38.94% | 50.00% | 11.91% | 27.07% | 25.56% | 35/40 | — | — | — | — |
| `champion_base_r16_fa5_plus22_kv75_text25_s100_ckpt25` | `champion_base_r16_fa5_plus22_kv75_text25_s100` | 25 | `completed` | 39.60% | 37.66% | 70.00% | 30.21% | — | — | — | — | — | — | — |
| `champion_base_r16_kvfirst80_ckpt80` | `champion_base_r16_kvfirst80` | 80 | `completed` | 39.60% | 38.09% | 63.33% | 29.36% | 26.32% | 25.56% | — | — | — | — | — |
| `bolt_b11_6_vm5_merge_global_r64_ckpt10` | `bolt_b11_6_vm5_merge_global_r64` | 10 | `completed` | 39.40% | 41.70% | 3.33% | 0.85% | 23.31% | 21.80% | 36/40 | 0.3023 | 0.2638 | — | — |
| `bolt_b11_7_vm2_ckpt30_mh10_ckpt10` | `bolt_b11_7_vm2_ckpt30_mh10` | 10 | `completed` | 39.40% | 41.49% | 6.67% | 0.43% | 22.56% | 23.31% | 36/40 | 0.2998 | 0.2674 | — | — |
| `bolt_b11_5_vm8_oscar_selfdistill_ckpt10` | `bolt_b11_5_vm8_oscar_selfdistill` | 10 | `completed` | 39.40% | 40.85% | 16.67% | 5.96% | 24.06% | 24.81% | 36/40 | 0.2792 | 0.2646 | — | — |
| `stage2_student_from_r64_v44bal4_v4_ckpt60` | `stage2_student_from_r64_v44bal4_v4` | 60 | `rejected_non_champion` | 39.40% | 39.57% | 36.67% | 9.57% | 27.82% | 34.59% | 36/40 | 0.1471 | 0.1993 | — | — |
| `champion_b5_readout29_35_41_w20facts_s12_ckpt8` | `champion_b5_readout29_35_41_w20facts_s12` | 8 | `completed` | 39.40% | 41.91% | 0.00% | 1.06% | 21.80% | 22.56% | — | — | — | — | — |
| `champion_b5_readout29_35_41_w20facts_s12_ckpt4` | `champion_b5_readout29_35_41_w20facts_s12` | 4 | `completed` | 39.40% | — | — | 0.64% | — | — | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_qa1024_ckpt25` | `champion_w20_b5recipe_targeted25_qa1024` | 25 | `completed` | 39.40% | 41.70% | 3.33% | 1.91% | 22.56% | 25.56% | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_qa1024_ckpt5` | `champion_w20_b5recipe_targeted25_qa1024` | 5 | `completed` | 39.40% | — | 13.33% | 4.04% | — | — | — | — | — | — | — |
| `champion_w20_b5recipe_targeted25_ckpt20` | `champion_w20_b5recipe_targeted25` | 20 | `completed` | 39.40% | 41.70% | 3.33% | 1.70% | 21.05% | 27.07% | — | — | — | — | — |
| `bolt_b11_2_vm9_ckpt30_t_axb_ckpt10` | `bolt_b11_2_vm9_ckpt30_t_axb` | 10 | `completed` | 39.20% | 41.49% | 3.33% | 0.64% | 21.80% | 23.31% | 36/40 | 0.3205 | 0.2609 | — | — |
| `bolt_b11_3_vm3_axd_t_b9g7_ckpt10` | `bolt_b11_3_vm3_axd_t_b9g7` | 10 | `completed` | 39.20% | 41.49% | 3.33% | 1.70% | 21.05% | 24.06% | 36/40 | 0.3103 | 0.2729 | — | — |
| `bolt_b10_ax_g_vm2_feasible_mh10_ckpt10` | `bolt_b10_ax_g_vm2_feasible_mh10` | 10 | `completed` | 39.20% | 41.28% | 6.67% | 0.43% | 21.80% | 24.81% | 36/40 | 0.3067 | 0.2621 | — | — |
| `bolt_b10_ax_h_colab_g4_1_1stage_crown_ckpt30` | `bolt_b10_ax_h_colab_g4_1_1stage_crown` | 30 | `completed` | 39.20% | 40.43% | 20.00% | 12.77% | — | — | 36/40 | 0.2756 | — | — | — |
| `champion_base_r16_fa4_150_kv75_text25_pa025_w21v2_v44bal3_ckpt125` | `champion_base_r16_fa4_150_kv75_text25_pa025_w21v2_v44bal3` | 125 | `completed` | 39.20% | 38.94% | 43.33% | 11.70% | 25.56% | 24.81% | 35/40 | — | — | — | — |
| `bolt_s4a_5l_fa22_bf16_eval30` | `bolt_s4a_5l_fa22_bf16` | 30 | `completed` | 39.20% | 41.70% | 0.00% | 0.21% | 24.06% | 25.56% | — | — | — | — | — |
| `bolt_b9_ax2_vm6_ckpt10` | `bolt_b9_ax2_vm6_freeze_mlp` | 10 | `completed` | 39.00% | 41.06% | 6.67% | 0.64% | 22.60% | 24.10% | 36/40 | 0.3168 | 0.2731 | — | — |
| `bolt_b10_ax_b_vm9_ownrag_selfkd_ckpt10` | `bolt_b10_ax_b_vm9_ownrag_selfkd` | 10 | `completed` | 39.00% | 41.06% | 6.67% | 1.06% | 21.80% | 19.55% | 36/40 | 0.3119 | 0.2764 | — | — |
| `bolt_b9_ax1_vm9_ckpt10` | `bolt_b9_ax1_vm9_fulllora_ws` | 10 | `completed` | 39.00% | 41.06% | 6.67% | 1.28% | 21.80% | 21.80% | 36/40 | 0.3045 | 0.2707 | — | — |
| `champion_base_r16_kvfirst80_ckpt40` | `champion_base_r16_kvfirst80` | 40 | `completed` | 39.00% | 37.23% | 66.67% | 30.64% | 23.31% | 23.31% | — | — | — | — | — |
| `s22_colab_g4_h100_3_ctrl_bal_v2_ckpt10` | `s22_colab_g4_h100_3_ctrl_bal_v2` | 10 | `completed` | 39.00% | 41.28% | 3.33% | 0.43% | 22.56% | 23.31% | — | — | — | — | — |
| `s21_colab_g4_b7c5_f35_tkl05_cful30_lr3e6_ckpt10` | `s21_colab_g4_b7c5_f35_tkl05_cful30_lr3e6` | 10 | `completed` | 38.80% | 40.85% | 6.67% | 1.49% | 21.80% | 22.56% | 36/40 | 0.3133 | 0.2731 | — | — |
| `bolt_b10_ax_i_colab_a100_2_zeroteacher_r64_ckpt10` | `bolt_b10_ax_i_colab_a100_2_zeroteacher_r64` | 10 | `completed` | 38.80% | 40.00% | 20.00% | 8.94% | 24.06% | 21.80% | 36/40 | 0.2979 | 0.2741 | — | — |
| `bolt_s4a_4l_bf16_eval30` | `bolt_s4a_4l_bf16` | 30 | `completed` | 38.80% | 41.28% | 0.00% | 0.21% | 21.05% | 26.32% | — | — | — | — | — |
| `bolt_s4a_4l_k8v4_all_eval30` | `bolt_s4a_4l_k8v4_all` | 30 | `completed` | 38.80% | 41.28% | 0.00% | 0.43% | 21.80% | 24.06% | — | — | — | — | — |
| `bolt_b10_ax_f_vm8_oscar_freezemlp_mh0_ckpt30` | `bolt_b10_ax_f_vm8_oscar_freezemlp_mh0` | 30 | `completed` | 38.60% | 40.21% | 13.33% | 5.53% | 24.06% | 22.56% | 36/40 | 0.2797 | 0.2473 | — | — |
| `s2b_g4_7_b5c30_w20_tkl10_ckpt10` | `s2b_g4_7_b5c30_w20_tkl10` | 10 | `completed` | 38.60% | 40.85% | 3.33% | 0.43% | 18.05% | 26.32% | 36/40 | 0.2507 | 0.2636 | — | — |
| `s21_abl4_pg4_4_b5c30_balanced_prose_tkl05_ckpt5` | `s21_abl4_pg4_4_b5c30_balanced_prose_tkl05` | 5 | `completed` | 38.60% | 41.06% | 0.00% | 0.64% | 20.30% | 22.56% | — | — | — | — | — |
| `s21_abl1_h100_2_b5c30_w20prose_only_ckpt10` | `s21_abl1_h100_2_b5c30_w20prose_only` | 10 | `completed` | 38.60% | 40.85% | 3.33% | 0.85% | 19.55% | 22.56% | — | — | — | — | — |
| `s2a_g4_6_b5c30_clean_tkl0_ckpt10` | `s2a_g4_6_b5c30_clean_tkl0` | 10 | `completed` | 38.40% | 40.64% | 3.33% | 0.43% | 15.79% | 27.07% | 36/40 | 0.2492 | 0.2699 | — | — |
| `s2_h_b7assert_tkl05_sib10_antiref10_lr1e5_ckpt10` | `s2_h_b7assert_tkl05_sib10_antiref10_lr1e5` | 10 | `completed` | 38.40% | 40.64% | 3.33% | 0.21% | 18.80% | 24.06% | 36/40 | 0.2408 | 0.2554 | — | — |
| `bolt_b10_ax_a_vm7_ctrl_mh0_ckpt10` | `bolt_b10_ax_a_vm7_ctrl_mh0` | 10 | `completed` | 38.20% | 40.64% | 0.00% | 0.21% | 21.05% | 23.31% | 36/40 | 0.3623 | 0.2865 | — | — |
| `bolt_b11_4_vm7_axa_selfdistill_ckpt10` | `bolt_b11_4_vm7_axa_selfdistill` | 10 | `completed` | 38.20% | 40.43% | 3.33% | 1.49% | 21.05% | 21.80% | 36/40 | 0.2713 | 0.2398 | — | — |
| `champion_w20_b5recipe_targeted25_qa1024_ckpt10` | `champion_w20_b5recipe_targeted25_qa1024` | 10 | `completed` | 38.20% | — | — | 2.77% | — | — | — | — | — | — | — |
| `s21_abl4_pg4_4_b5c30_balanced_prose_tkl05_ckpt10` | `s21_abl4_pg4_4_b5c30_balanced_prose_tkl05` | 10 | `completed` | 38.20% | 40.43% | 3.33% | 0.21% | 19.55% | 21.80% | — | — | — | — | — |
| `bolt_s4a_4l_q8_eval30` | `bolt_s4a_4l_q8` | 30 | `completed` | 38.20% | 40.64% | 0.00% | 0.43% | 20.30% | 24.81% | — | — | — | — | — |
| `s2_h_b7assert_tkl05_sib10_antiref10_lr1e5_ckpt5` | `s2_h_b7assert_tkl05_sib10_antiref10_lr1e5` | 5 | `completed` | 38.00% | 40.21% | 3.33% | 0.64% | 20.30% | 21.80% | 36/40 | 0.2748 | 0.2672 | — | — |
| `s2c_g4_5_b5c30_w20_tkl10_sibul10_ckpt10` | `s2c_g4_5_b5c30_w20_tkl10_sibul10` | 10 | `completed` | 38.00% | 40.21% | 3.33% | 0.43% | 15.79% | 24.06% | 36/40 | 0.2742 | 0.2769 | — | — |
| `s2e_g4_2_b5c30_w20_tkl10_sharedreadout_ckpt10` | `s2e_g4_2_b5c30_w20_tkl10_sharedreadout` | 10 | `completed` | 38.00% | 40.21% | 3.33% | 0.43% | 15.79% | 27.07% | 36/40 | 0.2435 | 0.2540 | — | — |
| `champion_w20_b5recipe_targeted25_ckpt10` | `champion_w20_b5recipe_targeted25` | 10 | `completed` | 38.00% | 39.57% | 13.33% | 2.98% | 18.80% | 24.06% | — | — | — | — | — |
| `s2f_g4_3_b5c30_w20_lr2e5_tkl20_ar10_ckpt10` | `s2f_g4_3_b5c30_w20_lr2e5_tkl20_ar10` | 10 | `completed` | 37.80% | 40.00% | 3.33% | 0.00% | 18.80% | 24.06% | 36/40 | 0.2396 | 0.2586 | — | — |
| `champion_base_r16_kvfirst80_ckpt60` | `champion_base_r16_kvfirst80` | 60 | `completed` | 37.80% | 36.17% | 63.33% | 32.55% | 24.81% | 26.32% | — | — | — | — | — |
| `s21_abl3_h100_4_b5c30_w20prose_tkl05_unseenood_cful0_ckpt10` | `s21_abl3_h100_4_b5c30_w20prose_tkl05_unseenood_cful0` | 10 | `completed` | 37.80% | 40.00% | 3.33% | 0.21% | 21.05% | 21.80% | — | — | — | — | — |
| `s21_abl2_h100_3_b5c30_w20prose_tkl05_ckpt10` | `s21_abl2_h100_3_b5c30_w20prose_tkl05` | 10 | `completed` | 37.80% | 40.00% | 3.33% | 0.85% | 20.30% | 21.05% | — | — | — | — | — |
| `bolt_b9_ax5_vm2_ckpt30` | `bolt_b9_ax5_vm2_w20_1stage_freeze_mlp` | 30 | `completed` | 37.60% | 39.36% | 10.00% | 7.87% | 21.80% | 21.80% | 36/40 | 0.2590 | 0.2588 | — | — |
| `bolt_w19f_pure_final` | `bolt_w19f_pure` | 120 | `completed` | 37.20% | 38.09% | 23.33% | 5.11% | — | — | 36/40 | 0.3439 | 0.3409 | 0.2756 | 0/1200 |
| `s2d_g4_9_b7c5_w20_tkl10_ckpt10` | `s2d_g4_9_b7c5_w20_tkl10` | 10 | `completed` | 37.20% | 39.36% | 3.33% | 0.64% | 16.54% | 26.32% | 36/40 | 0.2694 | 0.2666 | — | — |
| `champion_w20_b5recipe_targeted25_qa1024_ckpt15` | `champion_w20_b5recipe_targeted25_qa1024` | 15 | `completed` | 37.20% | 39.36% | 3.33% | 1.91% | 18.80% | 23.31% | — | — | — | — | — |
| `bolt_b11_8_colab_g4_1_1stage_w20_ckpt20` | `bolt_b11_8_colab_g4_1_1stage_w20` | 20 | `completed` | 37.00% | 37.66% | 26.67% | 12.77% | 19.55% | 21.80% | 36/40 | 0.2542 | 0.2739 | — | — |
| `bolt_base_frozen_l23q8` | `bolt_base_frozen` | 0 | `baseline` | 36.60% | 33.62% | 83.33% | 38.51% | — | — | 34/40 | 0.1689 | 0.1469 | — | — |
| `s21a_h100_1_b5c30_w20_tkl05_lr5e6_ckpt10` | `s21a_h100_1_b5c30_w20_tkl05_lr5e6` | 10 | `completed` | 36.40% | 38.72% | 0.00% | 0.43% | 18.05% | 19.55% | — | — | — | — | — |
| `stage2_student_from_r64_v44bal4_v4_ckpt30` | `stage2_student_from_r64_v44bal4_v4` | 30 | `rejected_non_champion` | 35.60% | 37.02% | 13.33% | 0.85% | 21.05% | 18.05% | 35/40 | 0.1492 | 0.1622 | — | — |
| `stage2_student_from_r64_v44bal4_v3_ckpt150` | `stage2_student_from_r64_v44bal4_v3` | 150 | `rejected_non_champion` | 35.20% | 36.38% | 16.67% | 2.13% | 21.80% | 19.55% | 34/40 | 0.2017 | 0.2449 | — | — |
| `bolt_s4a_24l_block_full_eval30` | `bolt_s4a_24l_block_full` | 30 | `completed` | 30.20% | 31.06% | 16.67% | 3.62% | 17.29% | 16.54% | — | — | — | — | — |
| `bolt_base_frozen_no_rag` | `bolt_base_frozen` | 0 | `baseline` | 4.20% | 0.64% | 60.00% | 39.15% | 7.52% | 2.26% | — | — | — | — | — |
| `stage2_student_from_r32_v44bal7_v8b_ckpt30` | `stage2_student_from_r32_v44bal7_v8b` | 30 | `completed` | — | — | — | — | — | — | 36/40 | 0.3472 | 0.3187 | — | — |
| `bolt_w20a_pure_final` | `bolt_w20a_pure` | 120 | `completed` | — | — | — | — | — | — | 36/40 | 0.3405 | 0.3234 | — | 0/50 |
| `s2_v8_180_v2_ckpt80` | `s2_v8_180_v2` | 80 | `completed` | — | — | — | — | — | — | 36/40 | 0.3348 | 0.3109 | — | — |
| `s2_v8_180_v2_ckpt100` | `s2_v8_180_v2` | 100 | `completed` | — | — | — | — | — | — | 36/40 | 0.3294 | 0.3115 | — | — |
| `s2_v8base_180_v2_s2v6cf_ckpt40` | `s2_v8base_180_v2_s2v6cf` | 40 | `completed` | — | — | — | — | — | — | 37/40 | 0.3215 | 0.3014 | — | — |
| `s2_v8_r64_180_s2v6cf_ckpt40` | `s2_v8_r64_180_s2v6cf` | 40 | `completed` | — | — | — | — | — | — | 36/40 | 0.3059 | 0.3293 | — | — |
| `bolt_b6_s1_vm9_ckpt20` | `bolt_b6_s1_vm9` | 20 | `completed` | — | — | — | — | — | — | 35/40 | 0.3045 | 0.2669 | — | 0/50 |
| `s2_v8base_180_v2_s2v6cf_ckpt80` | `s2_v8base_180_v2_s2v6cf` | 80 | `completed` | — | — | — | — | — | — | 36/40 | 0.3030 | 0.2988 | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_ckpt45` | `stage1_r64_text_teacher_v44bal7_v8_r64` | 45 | `completed` | — | — | — | — | — | — | 37/40 | 0.2796 | 0.2639 | — | — |
| `bolt_b11_5_vm8_oscar_selfdistill_ckpt20` | `bolt_b11_5_vm8_oscar_selfdistill` | 20 | `completed` | — | — | — | — | — | — | 35/40 | 0.2783 | 0.2642 | — | — |
| `s2g_g4_8_b5c30_w20verified_tkl05_ckpt10` | `s2g_g4_8_b5c30_w20verified_tkl05` | 10 | `completed` | — | — | — | — | — | — | 36/40 | 0.2500 | 0.2693 | — | — |
| `s2_h_b7assert_tkl05_sib10_antiref10_lr1e5_ckpt20` | `s2_h_b7assert_tkl05_sib10_antiref10_lr1e5` | 20 | `completed` | — | — | — | — | — | — | 36/40 | 0.2408 | 0.2511 | — | — |
| `s2_i_ar5e5c20_tkl05_sym30_sib10_antiref10_lr1p5e5_ckpt10` | `s2_i_ar5e5c20_tkl05_sym30_sib10_antiref10_lr1p5e5` | 10 | `completed` | — | — | — | — | — | — | 36/40 | 0.2260 | 0.2504 | — | — |
| `stage2_student_from_r64_v44bal6_v8a_ckpt20` | `stage2_student_from_r64_v44bal6_v8a` | 20 | `completed` | — | — | — | — | — | — | 36/40 | 0.2228 | 0.2357 | — | — |
| `stage1_r64_text_teacher_v44bal6_v6_ckpt90` | `stage1_r64_text_teacher_v44bal6_v6` | 90 | `completed` | — | — | — | — | — | — | 35/40 | 0.1970 | 0.2218 | — | — |
| `stage2_student_from_r64_v44bal4_v3_ckpt90` | `stage2_student_from_r64_v44bal4_v3` | 90 | `rejected_non_champion` | — | — | — | — | — | — | — | 0.1809 | 0.2478 | — | — |
| `stage1_r32_text_teacher_v44bal7_v7base_ckpt45` | `stage1_r32_text_teacher_v44bal7_v7base` | 45 | `completed` | — | — | — | — | — | — | 36/40 | 0.1762 | 0.2056 | — | — |
| `stage1_r32_text_teacher_v44bal7_v7_ckpt45` | `stage1_r32_text_teacher_v44bal7_v7` | 45 | `completed` | — | — | — | — | — | — | 35/40 | 0.1661 | 0.2011 | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_anchor135_ckpt225` | `stage1_r32_text_teacher_v44bal7_v8_anchor135` | 225 | `running` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_anchor135_ckpt90` | `stage1_r32_text_teacher_v44bal7_v8_anchor135` | 90 | `running` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8_anchor135_ckpt45` | `stage1_r32_text_teacher_v44bal7_v8_anchor135` | 45 | `running` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor_ckpt15` | `stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor` | 15 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_180_v2_s2v6cf_ckpt100` | `s2_v8base_180_v2_s2v6cf` | 100 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_180_v2_s2v6cf_ckpt30` | `s2_v8base_180_v2_s2v6cf` | 30 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_180_v2_s2v6cf_ckpt10` | `s2_v8base_180_v2_s2v6cf` | 10 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_135_v1b_ckpt30` | `s2_v8base_135_v1b` | 30 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_135_v1b_ckpt15` | `s2_v8base_135_v1b` | 15 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_180_v1_ckpt100` | `s2_v8base_180_v1` | 100 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_180_v1_ckpt80` | `s2_v8base_180_v1` | 80 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_135_v1a_ckpt100` | `s2_v8base_135_v1a` | 100 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `s2_v8base_135_v1a_ckpt80` | `s2_v8base_135_v1a` | 80 | `completed` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_ckpt45` | `stage1_r32_text_teacher_v44bal7_v8base` | 45 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_ckpt225` | `stage1_r64_text_teacher_v44bal7_v8_r64` | 225 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_ckpt90` | `stage1_r64_text_teacher_v44bal7_v8_r64` | 90 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa_ckpt225` | `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa` | 225 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa_ckpt135` | `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa` | 135 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa_ckpt90` | `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa` | 90 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa_ckpt45` | `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa` | 45 | `completed` | — | — | — | — | — | — | 34/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_lowfa_ckpt225` | `stage1_r32_text_teacher_v44bal7_v8base_lowfa` | 225 | `running` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_lowfa_ckpt90` | `stage1_r32_text_teacher_v44bal7_v8base_lowfa` | 90 | `running` | — | — | — | — | — | — | 37/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v8base_lowfa_ckpt45` | `stage1_r32_text_teacher_v44bal7_v8base_lowfa` | 45 | `running` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v7base_ckpt225` | `stage1_r32_text_teacher_v44bal7_v7base` | 225 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v7base_ckpt180` | `stage1_r32_text_teacher_v44bal7_v7base` | 180 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v7_ckpt225` | `stage1_r32_text_teacher_v44bal7_v7` | 225 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `stage1_r32_text_teacher_v44bal7_v7_ckpt180` | `stage1_r32_text_teacher_v44bal7_v7` | 180 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal6_v6_ckpt180` | `stage1_r64_text_teacher_v44bal6_v6` | 180 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `stage1_r64_text_teacher_v44bal6_v6_ckpt135` | `stage1_r64_text_teacher_v44bal6_v6` | 135 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `s21_colab_a100_ar5e5c20_f40_tkl05_sib10_ar10_cful30_lr5e6_ckpt10` | `s21_colab_a100_ar5e5c20_f40_tkl05_sib10_ar10_cful30_lr5e6` | 10 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `bolt_b11_7_vm2_ckpt30_mh10_ckpt20` | `bolt_b11_7_vm2_ckpt30_mh10` | 20 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `bolt_b11_6_vm5_merge_global_r64_ckpt20` | `bolt_b11_6_vm5_merge_global_r64` | 20 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `bolt_b11_4_vm7_axa_selfdistill_ckpt20` | `bolt_b11_4_vm7_axa_selfdistill` | 20 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `bolt_b11_3_vm3_axd_t_b9g7_ckpt20` | `bolt_b11_3_vm3_axd_t_b9g7` | 20 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `bolt_b11_2_vm9_ckpt30_t_axb_ckpt20` | `bolt_b11_2_vm9_ckpt30_t_axb` | 20 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `bolt_b11_1_vm6_ckpt30_t_axa_ckpt20` | `bolt_b11_1_vm6_ckpt30_t_axa` | 20 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | — |
| `bolt_b10_ax_g_vm2_feasible_mh10_ckpt20` | `bolt_b10_ax_g_vm2_feasible_mh10` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b10_ax_e_vm5_merge_global_r64_mh0_ckpt20` | `bolt_b10_ax_e_vm5_merge_global_r64_mh0` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b10_ax_d_vm3_brier4_tok2m60_ms2x_ckpt20` | `bolt_b10_ax_d_vm3_brier4_tok2m60_ms2x` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b10_ax_c_vm6_crown_brier2_ckpt20` | `bolt_b10_ax_c_vm6_crown_brier2` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b10_ax_b_vm9_ownrag_selfkd_ckpt20` | `bolt_b10_ax_b_vm9_ownrag_selfkd` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b10_ax_a_vm7_ctrl_mh0_ckpt20` | `bolt_b10_ax_a_vm7_ctrl_mh0` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b9_ax7_vm3_decoupled_abs_tok2m60_ckpt20` | `bolt_b9_ax7_vm3_decoupled_abs_tok2m60` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b9_ax6_vm8_oscar_freeze_mlp_ckpt20` | `bolt_b9_ax6_vm8_oscar_freeze_mlp` | 20 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `bolt_b9_ax6_vm8_oscar_freeze_mlp_ckpt10` | `bolt_b9_ax6_vm8_oscar_freeze_mlp` | 10 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `bolt_b9_ax5_vm2_w20_1stage_freeze_mlp_ckpt20` | `bolt_b9_ax5_vm2_w20_1stage_freeze_mlp` | 20 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `bolt_b9_ax5_vm2_ckpt17` | `bolt_b9_ax5_vm2_w20_1stage_freeze_mlp` | 17 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b9_ax5_vm2_w20_1stage_freeze_mlp_ckpt10` | `bolt_b9_ax5_vm2_w20_1stage_freeze_mlp` | 10 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | — |
| `bolt_b9_ax4_vm7_bridge2hop_only_ckpt20` | `bolt_b9_ax4_vm7_bridge2hop_only` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b9_ax3_vm5_merge_global_r64_ckpt20` | `bolt_b9_ax3_vm5_merge_global_r64` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b9_ax2_vm6_freeze_mlp_ckpt20` | `bolt_b9_ax2_vm6_freeze_mlp` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_b9_ax1_vm9_fulllora_ws_ckpt20` | `bolt_b9_ax1_vm9_fulllora_ws` | 20 | `completed` | — | — | — | — | — | — | — | — | — | — | — |
| `bolt_w20_omega_oscar_r32_final25` | `bolt_w20_omega_oscar_r32_dpo25` | 25 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | 0/50 |
| `bolt_w20_omega_v2_directeos_ckpt10` | `bolt_w20_omega_v2_privkl6_directeos` | 10 | `completed` | — | — | — | — | — | — | 35/40 | — | — | — | 0/50 |
| `bolt_w20_omega_v3_privkl6_ckpt240` | `bolt_w20_omega_v3_privkl6_240` | 240 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | 0/50 |
| `bolt_w20c_clean_self_distill_final` | `bolt_w20c_clean_self_distill` | 120 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | 0/50 |
| `bolt_w20b_ckpt90` | `bolt_w20b_qm10_brier25` | 90 | `completed` | — | — | — | — | — | — | 36/40 | — | — | — | 0/50 |

## Active / Paused Runs

| Run | Status | Host | Scope | r | LR | Steps | Notes |
|---|---|---|---|---:|---:|---:|---|
| `champion_base_r64_text240_kv60` | `paused` | `h100-new3` | `full_lora` | 64 | 5.0e-5 | 240 | Fresh rank-64 full-LoRA Stage 1 (--text-rag-only, lr=5e-5, seed=44) reached step 217/240 before eu-north1 drain/delete; ckpt60/120/180 safely backed up pending resume/Stage-2 on steady GPU. |
| `stage1_r32_text_teacher_v44bal7_v8_anchor135` | `running` | `blackwell-npg4-uk6` | `full_lora` | 32 | 5.0e-5 | 225 | User-ordered Bolt Stage-1 r=32/64 teacher (Recipe B, #2270): fresh from stock base Bolt (NO --init-adapter), exact clone of v8 EXCEPT plain-anchor teacher = v8base/checkpoint-135 (1a5149b3, 37/40 GC, 5.96% FA), teacher_kl_weight=0, 100% v44_balanced_v7 (8651/259, 1400/1400 verbatim), lr=5e-5, 225/225 train COMPLETE (3061.1s): 5/5 GenCap-192 COMPLETE (45:35/40 / 90:36/40 / 135:37/40 / 180:37/40 / final:37/40 — 3x 37/40 STRONG PASS!); ckpt135 Wu25 49.40% (247/500, inv=0, non_abs 48.94%, _abs 17/30 [56.67%], FA 3.83% PASS, 4-arm L120 RAG 0.3078/0.3073/0.9917 / BF16 KV 0.3067/0.3016/0.9833 / Q4 KV 0.3017/0.2976/0.9833); ckpt180 Wu25 50.40% (252/500, inv=0, non_abs 48.94%, _abs 22/30 [73.33%], FA 12.77%). |
| `stage1_r32_text_teacher_v44bal7_v8base_lowfa` | `running` | `blackwell-npg4-uk6` | `full_lora` | 32 | 5.0e-5 | 225 | Bolt Stage-1 r=32/64 pure stock-base low-FA variant of v8 (100% v44_balanced_v7, max_abstain_frac=0.015, post_cap=8519/127 abs, 225/225 train complete): GenCap-192 45:35/40 / 90:37/40 / 135:37/40 / 180:37/40 / final:37/40 (4x 37/40 STRONG PASS); ckpt135 L120 RAG 0.3314/0.3106/0.9750 (KV 0.2653/0.2622) + Wu25 50.00% (250/500, inv=0, non_abs 49.15%, _abs 19/30, FA 10.43%); ckpt180 L120 RAG 0.3340/0.2988/0.9750 (KV 0.2829/0.2837) + Wu25 49.00% (245/500, inv=0, non_abs 48.30%, _abs 18/30, FA 5.74%). Beaten across every metric by v8base (max_abstain_frac=0.030). |

## Live Pareto Frontier (`model=bolt_e4b`, `commercial_only=true`)

**Reference Text-RAG Baseline (`bolt_w20_clean_text_rag_from_base`):** `L120=0.3289`, `HP(hp500) F1=0.3551 / EM=16.2% / hit=66.6%`, `Wu25=42.80% (non-abs=45.11%, _abs=6.7%, FA=1.70%)`

| Checkpoint | Tier | Gate | L120 (ΔRAG) | HP F1 (ΔRAG) | HP hit (ΔRAG) | Wu25 (ΔRAG) | Multi | `_abs` | FA |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `stage1_r32_text_teacher_v44bal7_v8_ckpt180` | `commercial_clean` | 36/40, S1:0 | 0.3342 (+0.53pp) | — (—) | — (—) | 54.40% (+11.60pp) | 39.9% | 73.3% | 10.85% |
| `stage1_r32_text_teacher_v44bal7_v8base_ckpt180` | `commercial_clean` | 37/40, S1:0 | 0.3467 (+1.78pp) | 0.5154 (+16.03pp) | 66.8% (+0.20pp) | 51.60% (+8.80pp) | 40.6% | 73.3% | 13.19% |
| `stage1_r32_text_teacher_v44bal7_v8_ckpt135` | `commercial_clean` | 36/40, S1:0 | 0.3229 (-0.60pp) | — (—) | — (—) | 51.20% (+8.40pp) | 34.6% | 66.7% | 7.66% |
| `stage2_student_from_r64_v44bal4_v6_ckpt60` | `commercial_clean` | 36/40, S1:0 | 0.2656 (-6.33pp) | 0.1830 (-17.21pp) | 68.2% (+1.60pp) | 50.00% (+7.20pp) | 42.1% | 46.7% | 4.04% |
| `s2_v8_180_s2v6cf_ckpt80` | `commercial_clean` | 36/40, S1:0 | 0.3337 (+0.48pp) | 0.2993 (-5.58pp) | 64.4% (-2.20pp) | 49.80% (+7.00pp) | 34.6% | 40.0% | 4.26% |
| `stage2_student_from_r64_v44bal4_v6_ckpt40` | `commercial_clean` | 36/40, S1:0 | 0.2569 (-7.20pp) | 0.1923 (-16.28pp) | 68.9% (+2.29pp) | 49.40% (+6.60pp) | 43.6% | 53.3% | 5.32% |
| `s2_v8_180_s2v6cf_ckpt40` | `commercial_clean` | 36/40, S1:0 | 0.3444 (+1.55pp) | 0.2871 (-6.80pp) | 63.8% (-2.80pp) | 49.00% (+6.20pp) | 34.6% | 43.3% | 3.83% |
| `bolt_b6_vm6_ckpt30` | `commercial_clean` | 36/40, S1:0 | 0.3293 (+0.04pp) | 0.2127 (—) | 63.0% (—) | 42.20% (-0.60pp) | 26.3% | 3.3% | 0.21% |
| `bolt_b7_assertive_g4_2_ckpt5` | `commercial_clean` | 36/40, S1:0 | 0.3319 (+0.30pp) | 0.2320 (—) | 64.0% (—) | 42.00% (-0.80pp) | 27.1% | 6.7% | 0.85% |
| `bolt_b5_oscar_r64_vm5_ckpt8` | `commercial_clean` | 36/40, S1:0 | 0.3147 (-1.42pp) | — (—) | 65.0% (—) | 42.00% (-0.80pp) | — | — | — |
| `bolt_b5_ar5e5_g4_1_ckpt20` | `commercial_clean` | 36/40, S1:0 | 0.2692 (-5.97pp) | 0.2375 (—) | 65.0% (—) | 42.00% (-0.80pp) | 24.8% | 3.3% | 0.64% |
| `bolt_b6_vm6_ckpt20` | `commercial_clean` | 36/40, S1:0 | 0.3417 (+1.28pp) | 0.2128 (—) | 63.0% (—) | 41.80% (-1.00pp) | — | 0.0% | 0.21% |
| `bolt_w20_clean_rag_zeroshot_kv_final` | `commercial_clean` | 36/40, S1:0 | 0.2923 (-3.66pp) | 0.2110 (-14.41pp) | 63.4% (-3.20pp) | 41.20% (-1.60pp) | 26.3% | 13.3% | 3.19% |
| `bolt_b5_cell_g_ckpt10` | `commercial_clean` | 36/40, S1:0 | 0.2761 (-5.28pp) | — (—) | 62.0% (—) | 41.20% (-1.60pp) | 29.3% | 13.3% | 3.40% |
| `bolt_b7_r2_g4_1_ckpt5` | `commercial_clean` | 36/40, S1:0 | 0.3027 (-2.62pp) | 0.2345 (—) | 63.0% (—) | 40.80% (-2.00pp) | 24.8% | 3.3% | 1.06% |
| `bolt_b7_assertive_g4_2_ckpt10` | `commercial_clean` | 36/40, S1:0 | 0.3230 (-0.59pp) | 0.2543 (—) | 67.0% (—) | 40.60% (-2.20pp) | — | — | — |
| `bolt_b10_ax_d_vm3_brier4_tok2m60_ms2x_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3258 (-0.31pp) | 0.2383 (—) | 61.0% (—) | 40.20% (-2.60pp) | 24.8% | 3.3% | 0.21% |
| `bolt_b9_ax6_vm8_ckpt30` | `commercial_clean` | 36/40, S1:ok | 0.2857 (-4.32pp) | 0.3176 (—) | 60.0% (—) | 40.20% (-2.60pp) | 26.3% | 16.7% | 4.04% |
| `bolt_b11_1_vm6_ckpt30_t_axa_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3274 (-0.15pp) | 0.2924 (—) | 61.0% (—) | 40.00% (-2.80pp) | 22.6% | 6.7% | 0.85% |
| `bolt_b9_ax7_vm3_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3174 (-1.15pp) | 0.1958 (—) | 61.0% (—) | 40.00% (-2.80pp) | 21.8% | 6.7% | 0.43% |
| `bolt_b9_ax3_vm5_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3219 (-0.70pp) | 0.2410 (—) | 57.0% (—) | 39.80% (-3.00pp) | 23.3% | 3.3% | 0.43% |
| `bolt_b9_ax4_vm7_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3175 (-1.14pp) | 0.3135 (—) | 59.0% (—) | 39.60% (-3.20pp) | 21.8% | 6.7% | 0.85% |
| `bolt_b10_ax_c_vm6_crown_brier2_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3118 (-1.71pp) | 0.2326 (—) | 56.0% (—) | 39.60% (-3.20pp) | 22.6% | 6.7% | 0.64% |
| `bolt_b6_dpo_g4_1_ckpt5` | `commercial_clean` | 36/40, S1:0 | 0.3031 (-2.58pp) | 0.2300 (—) | 64.0% (—) | 39.60% (-3.20pp) | 24.1% | 3.3% | 0.64% |
| `bolt_b10_ax_e_vm5_merge_global_r64_mh0_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3006 (-2.83pp) | 0.2478 (—) | 58.0% (—) | 39.60% (-3.20pp) | 23.3% | 3.3% | 0.21% |
| `bolt_b11_7_vm2_ckpt30_mh10_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.2998 (-2.91pp) | 0.2637 (—) | 55.0% (—) | 39.40% (-3.40pp) | 22.6% | 6.7% | 0.43% |
| `bolt_b11_5_vm8_oscar_selfdistill_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.2792 (-4.97pp) | 0.3389 (—) | 56.0% (—) | 39.40% (-3.40pp) | 24.1% | 16.7% | 5.96% |
| `bolt_b11_2_vm9_ckpt30_t_axb_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3205 (-0.84pp) | 0.3014 (—) | 60.0% (—) | 39.20% (-3.60pp) | 21.8% | 3.3% | 0.64% |
| `bolt_b10_ax_g_vm2_feasible_mh10_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3067 (-2.22pp) | 0.2420 (—) | 57.0% (—) | 39.20% (-3.60pp) | 21.8% | 6.7% | 0.43% |
| `bolt_b10_ax_h_colab_g4_1_1stage_crown_ckpt30` | `commercial_clean` | 36/40, S1:ok | 0.2756 (-5.33pp) | 0.3351 (—) | 62.0% (—) | 39.20% (-3.60pp) | — | 20.0% | 12.77% |
| `bolt_b9_ax2_vm6_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3168 (-1.21pp) | 0.2508 (—) | 56.0% (—) | 39.00% (-3.80pp) | 22.6% | 6.7% | 0.64% |
| `bolt_b10_ax_b_vm9_ownrag_selfkd_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3119 (-1.70pp) | 0.3035 (—) | 62.0% (—) | 39.00% (-3.80pp) | 21.8% | 6.7% | 1.06% |
| `bolt_b10_ax_i_colab_a100_2_zeroteacher_r64_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.2979 (-3.10pp) | 0.3060 (—) | 58.0% (—) | 38.80% (-4.00pp) | 24.1% | 20.0% | 8.94% |
| `bolt_b10_ax_f_vm8_oscar_freezemlp_mh0_ckpt30` | `commercial_clean` | 36/40, S1:ok | 0.2797 (-4.92pp) | 0.3102 (—) | 64.0% (—) | 38.60% (-4.20pp) | 24.1% | 13.3% | 5.53% |
| `bolt_b10_ax_a_vm7_ctrl_mh0_ckpt10` | `commercial_clean` | 36/40, S1:ok | 0.3623 (+3.34pp) | 0.2464 (—) | 59.0% (—) | 38.20% (-4.60pp) | 21.1% | 0.0% | 0.21% |
| `bolt_b9_ax5_vm2_ckpt30` | `commercial_clean` | 36/40, S1:ok | 0.2590 (-6.99pp) | 0.3550 (—) | 59.0% (—) | 37.60% (-5.20pp) | 21.8% | 10.0% | 7.87% |
| `bolt_b11_8_colab_g4_1_1stage_w20_ckpt20` | `commercial_clean` | 36/40, S1:ok | 0.2542 (-7.47pp) | 0.3531 (—) | 56.0% (—) | 37.00% (-5.80pp) | 19.6% | 26.7% | 12.77% |
| `bolt_w20_omega_oscar_r32_final25` | `commercial_clean` | 36/40, S1:0 | — (—) | 0.4766 (—) | 53.0% (—) | — (—) | — | — | — |

## Quarantined Research-Only Checkpoints (`research_only`)

| Checkpoint | Run | Step | Wu25 | FA | GenCap | L120 Sym | HP100 F1 |
|---|---|---:|---:|---:|---:|---:|---:|
| `bolt_b8_gold_e_ckpt10` | `bolt_b8_gold_e_vm9` | 10 | 41.00% | 0.43% | 36/40 | 0.3454 | 0.3983 |
| `bolt_b8_pareto_crown2_ckpt10` | `bolt_b8_pareto_crown2_g4_2` | 10 | 39.00% | 3.62% | 36/40 | 0.2752 | 0.3654 |
| `bolt_b8_pareto_crown1_ckpt10` | `bolt_b8_pareto_crown1_g4_1` | 10 | 38.40% | 5.96% | 36/40 | 0.2846 | 0.3716 |
| `bolt_b8_gold_f_ckpt10` | `bolt_b8_gold_f_vm3` | 10 | 38.20% | 0.21% | 36/40 | 0.3035 | 0.3515 |
| `bolt_b8_gold_i_ckpt20` | `bolt_b8_gold_i_vm8` | 20 | 36.80% | 4.04% | 36/40 | 0.2817 | 0.4109 |
| `bolt_b8_s2_vm2_ckpt5` | `bolt_b8_s2_vm2_balanced` | 5 | — | — | 36/40 | 0.3323 | 0.2041 |
| `bolt_b8_s2_vm7_ckpt10` | `bolt_b8_s2_vm7_wu25first` | 10 | — | — | 36/40 | 0.3312 | 0.2158 |
| `bolt_b8_s2_vm3_ckpt5` | `bolt_b8_s2_vm3_strongbv4` | 5 | — | — | 36/40 | 0.3237 | 0.2184 |
| `bolt_b8_s2_vm5_ckpt5` | `bolt_b8_s2_vm5_oscar_r64` | 5 | — | — | 36/40 | 0.3220 | 0.2257 |
| `bolt_b8_pareto_d2_ckpt8` | `bolt_b8_pareto_d2_vm7` | 8 | — | — | 36/40 | 0.3136 | 0.2289 |
| `bolt_b8_gold_h_ckpt16` | `bolt_b8_gold_h_vm5` | 16 | — | — | 36/40 | 0.2986 | 0.2410 |
| `bolt_b8_pareto_c2_ckpt8` | `bolt_b8_pareto_c2_vm6` | 8 | — | — | 36/40 | 0.2811 | 0.2448 |
| `bolt_b8_gold_h_ckpt12` | `bolt_b8_gold_h_vm5` | 12 | — | — | 36/40 | 0.2809 | 0.2334 |
| `bolt_b8_gold_c_ckpt20` | `bolt_b8_gold_c_vm6` | 20 | — | 0.00% | 35/40 | 0.2371 | 0.4816 |
| `bolt_b8_gold_a_ckpt20` | `bolt_b8_gold_a_g4_1` | 20 | — | 0.00% | 35/40 | 0.2274 | 0.4989 |
| `bolt_b8_gold_g_ckpt20` | `bolt_b8_gold_g_vm2` | 20 | — | 0.00% | 35/40 | 0.2216 | 0.4716 |
| `bolt_b8_gold_d_ckpt20` | `bolt_b8_gold_d_vm7` | 20 | — | 0.00% | 35/40 | 0.1565 | 0.4848 |
| `bolt_b8_s1_g4_2_frac50_ckpt20` | `bolt_b8_s1_g4_2_frac50_highabs` | 20 | — | 24.60% | 36/40 | 0.1564 | 0.4872 |
| `bolt_b8_gold_b_ckpt20` | `bolt_b8_gold_b_g4_2` | 20 | — | 0.00% | 35/40 | 0.1424 | 0.4950 |

