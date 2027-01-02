# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.185563 | 0.569890 | 0.578341 | 0.001706 | 0.001652 | 0.001394 |
| mat_traits_array_test.test | RUN | 0.149137 | 0.569900 | 0.455085 | 0.001027 | 0.001220 | 0.000924 |
| mat_traits_std_array_test.test | RUN | 0.150199 | 0.434586 | 0.454278 | 0.000970 | 0.001259 | 0.001120 |
| vec_traits_array_test.test | RUN | 0.127005 | 0.432757 | 0.382800 | 0.001244 | 0.001383 | 0.000784 |
| vec_traits_gnuc_test.test | RUN | 0.237220 | 0.521630 | 0.728334 | 0.001096 | 0.001436 | 0.001010 |
| vec_traits_std_array_test.test | RUN | 0.125832 | 0.336825 | 0.381762 | 0.001307 | 0.001419 | 0.001092 |
| quat_traits_array_test.test | RUN | 0.123956 | 0.456513 | 0.376644 | 0.001173 | 0.001257 | 0.001155 |
| quat_traits_std_array_test.test | RUN | 0.125263 | 0.340469 | 0.370257 | 0.001230 | 0.001274 | 0.001071 |
| access_m_test.test | RUN | 0.201385 | 0.817857 | 0.854618 | 0.001203 | 0.001368 | 0.000988 |
| access_m_fail1.test | COMPILE_FAIL | 0.019146 | 0.033955 | 0.054111 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.018537 | 0.034326 | 0.053354 | — | — | — |
| access_q_test.test | RUN | 0.169452 | 0.422389 | 0.505360 | 0.001139 | 0.001122 | 0.001170 |
| access_q_fail.test | COMPILE_FAIL | 0.013658 | 0.027651 | 0.044133 | — | — | — |
| access_v_test.test | RUN | 0.167958 | 0.429283 | 0.498109 | 0.001054 | 0.001332 | 0.001010 |
| access_v_fail1.test | COMPILE_FAIL | 0.012649 | 0.024319 | 0.038455 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013091 | 0.026123 | 0.039011 | — | — | — |
| assign_test.test | RUN | 0.257607 | 0.699164 | 0.938396 | 0.001195 | 0.001388 | 0.001114 |
| to_string_test.test | RUN | 0.330562 | 1.173438 | 5.467408 | 0.001076 | 0.001378 | 0.001096 |
| cmp_vv_test.test | RUN | 0.209602 | 0.561235 | 0.622268 | 0.001182 | 0.001201 | 0.001088 |
| cross_test.test | RUN | 0.204836 | 0.516188 | 0.611370 | 0.000945 | 0.001290 | 0.001025 |
| div_eq_vs_test.test | RUN | 0.192570 | 0.473699 | 0.600495 | 0.001198 | 0.001273 | 0.001079 |
| div_vs_test.test | RUN | 0.207888 | 0.581609 | 0.627725 | 0.001082 | 0.001420 | 0.001056 |
| dot_vv_test.test | RUN | 0.196238 | 0.521328 | 0.592339 | 0.001240 | 0.001278 | 0.001028 |
| eq_vv_test.test | RUN | 0.217275 | 0.587750 | 0.665089 | 0.001090 | 0.001327 | 0.001017 |
| mag_v_test.test | RUN | 0.192771 | 0.474833 | 0.547159 | 0.001242 | 0.001281 | 0.001067 |
| mag_sqr_v_test.test | RUN | 0.190470 | 0.469845 | 0.572539 | 0.001211 | 0.001467 | 0.001013 |
| minus_v_test.test | RUN | 0.197750 | 0.550287 | 0.630322 | 0.001067 | 0.001170 | 0.001073 |
| minus_eq_vv_test.test | RUN | 0.196506 | 0.536215 | 0.609160 | 0.001094 | 0.001385 | 0.000913 |
| minus_vv_test.test | RUN | 0.205426 | 0.584646 | 0.617584 | 0.001032 | 0.001238 | 0.001026 |
| mul_eq_vs_test.test | RUN | 0.189661 | 0.471047 | 0.608218 | 0.000992 | 0.001260 | 0.001081 |
| mul_vs_test.test | RUN | 0.206262 | 0.576646 | 0.642641 | 0.001021 | 0.001455 | 0.000929 |
| mul_sv_test.test | RUN | 0.211427 | 0.590099 | 0.619641 | 0.001096 | 0.001405 | 0.001094 |
| mul_vm_test.test | RUN | 0.284181 | 1.040917 | 1.015623 | 0.001026 | 0.001376 | 0.001319 |
| normalize_v_test.test | RUN | 0.211027 | 0.710953 | 0.667974 | 0.001178 | 0.001352 | 0.001022 |
| plus_eq_vv_test.test | RUN | 0.200099 | 0.541751 | 0.559045 | 0.001121 | 0.001115 | 0.001142 |
| plus_vv_test.test | RUN | 0.211457 | 0.577131 | 0.625295 | 0.001082 | 0.001310 | 0.000973 |
| scalar_cast_v_test.test | RUN | 0.189702 | 0.426521 | 0.552265 | 0.001065 | 0.001173 | 0.001013 |
| vec_index_test.test | RUN | 0.167814 | 0.445590 | 0.513391 | 0.001186 | 0.001224 | 0.001031 |
| vec_register_test.test | RUN | 0.111842 | 0.400690 | 0.363341 | 0.001326 | 0.001262 | 0.001092 |
| cmp_mm_test.test | RUN | 0.347261 | 1.276601 | 1.330174 | 0.000907 | 0.001474 | 0.001085 |
| determinant_test.test | RUN | 0.229939 | 0.652089 | 0.712761 | 0.001177 | 0.001284 | 0.001136 |
| div_eq_ms_test.test | RUN | 0.232733 | 0.597055 | 0.806594 | 0.001178 | 0.001261 | 0.001228 |
| div_ms_test.test | RUN | 0.275129 | 0.968184 | 0.987618 | 0.001083 | 0.001217 | 0.001073 |
| eq_mm_test.test | RUN | 0.321988 | 1.188420 | 1.251688 | 0.001495 | 0.001335 | 0.001250 |
| minus_m_test.test | RUN | 0.272363 | 0.943748 | 0.925490 | 0.001148 | 0.001447 | 0.001135 |
| minus_eq_mm_test.test | RUN | 0.255502 | 0.883485 | 0.884721 | 0.001132 | 0.001306 | 0.001053 |
| minus_mm_test.test | RUN | 0.286470 | 1.122940 | 1.027895 | 0.001133 | 0.001210 | 0.001039 |
| mul_eq_mm_test.test | RUN | 0.230611 | 0.808175 | 0.784908 | 0.001148 | 0.001402 | 0.001267 |
| mul_eq_ms_test.test | RUN | 0.235149 | 0.597213 | 0.809355 | 0.001151 | 0.001246 | 0.001040 |
| mul_mm_test.test | RUN | 0.367663 | 1.848760 | 1.299706 | 0.001163 | 0.001482 | 0.001047 |
| mul_ms_test.test | RUN | 0.277097 | 0.963886 | 1.001245 | 0.001287 | 0.001322 | 0.001136 |
| mul_sm_test.test | RUN | 0.278443 | 0.962948 | 1.005944 | 0.001282 | 0.001416 | 0.001229 |
| mul_mv_test.test | RUN | 0.282689 | 1.033306 | 1.012714 | 0.001232 | 0.001368 | 0.001066 |
| inverse_m_test.test | RUN | 0.398773 | 1.911321 | 1.424318 | 0.001196 | 0.001283 | 0.001058 |
| plus_eq_mm_test.test | RUN | 0.256425 | 0.883231 | 0.894244 | 0.001191 | 0.001309 | 0.001082 |
| plus_mm_test.test | RUN | 0.282142 | 1.125697 | 1.030049 | 0.001154 | 0.001263 | 0.001043 |
| scalar_cast_m_test.test | RUN | 0.209450 | 0.492656 | 0.641424 | 0.001176 | 0.001241 | 0.001029 |
| mat_index_test.test | RUN | 0.177072 | 0.474016 | 0.549223 | 0.001176 | 0.001406 | 0.001045 |
| cmp_qq_test.test | RUN | 0.181217 | 0.438921 | 0.528197 | 0.001286 | 0.001272 | 0.001120 |
| conjugate_test.test | RUN | 0.189572 | 0.456706 | 0.555609 | 0.001236 | 0.001389 | 0.001097 |
| normalize_q_test.test | RUN | 0.193248 | 0.509020 | 0.574466 | 0.001066 | 0.001329 | 0.001166 |
| div_eq_qs_test.test | RUN | 0.183431 | 0.428366 | 0.542887 | 0.001085 | 0.001239 | 0.001076 |
| div_qs_test.test | RUN | 0.190042 | 0.464703 | 0.557340 | 0.001225 | 0.001317 | 0.001070 |
| dot_qq_test.test | RUN | 0.191355 | 0.445447 | 0.566654 | 0.001170 | 0.001296 | 0.001166 |
| eq_qq_test.test | RUN | 0.189668 | 0.469589 | 0.567496 | 0.001194 | 0.001340 | 0.001071 |
| inverse_q_test.test | RUN | 0.229200 | 0.612613 | 0.716206 | 0.001148 | 0.001226 | 0.001170 |
| mag_q_test.test | RUN | 0.183570 | 0.446561 | 0.559687 | 0.001219 | 0.001254 | 0.001062 |
| mag_sqr_q_test.test | RUN | 0.188639 | 0.449239 | 0.550426 | 0.001138 | 0.001312 | 0.001131 |
| minus_q_test.test | RUN | 0.185613 | 0.456350 | 0.557293 | 0.001049 | 0.001248 | 0.001111 |
| minus_eq_qq_test.test | RUN | 0.190198 | 0.447093 | 0.564196 | 0.001199 | 0.001230 | 0.001135 |
| minus_qq_test.test | RUN | 0.186485 | 0.463503 | 0.567617 | 0.001226 | 0.001236 | 0.001021 |
| mul_eq_qs_test.test | RUN | 0.181470 | 0.427127 | 0.545904 | 0.001245 | 0.001354 | 0.001004 |
| mul_qs_test.test | RUN | 0.188902 | 0.458909 | 0.556965 | 0.001157 | 0.001360 | 0.001224 |
| mul_qv_test.test | RUN | 0.231551 | 0.621155 | 0.729482 | 0.001205 | 0.001356 | 0.001116 |
| mul_qq_test.test | RUN | 0.218085 | 0.627135 | 0.702484 | 0.001118 | 0.001330 | 0.001010 |
| mul_eq_qq_test.test | RUN | 0.223688 | 0.627863 | 0.695593 | 0.001239 | 0.001234 | 0.001046 |
| plus_eq_qq_test.test | RUN | 0.193174 | 0.448570 | 0.557685 | 0.001065 | 0.001374 | 0.000944 |
| plus_qq_test.test | RUN | 0.188505 | 0.460955 | 0.562103 | 0.001094 | 0.001266 | 0.001110 |
| scalar_cast_q_test.test | RUN | 0.183150 | 0.425185 | 0.546046 | 0.001176 | 0.001233 | 0.001063 |
| slerp_test.test | RUN | 0.201372 | 0.892978 | 0.673751 | 0.015191 | 0.013001 | 0.013143 |
| convert_to_test.test | RUN | 0.282638 | 0.809581 | 1.037426 | 0.001186 | 0.001237 | 0.001290 |
| rot_mat_test.test | RUN | 0.465907 | 3.742347 | 3.258089 | 0.031296 | 0.032072 | 0.033647 |
| rot_quat_test.test | RUN | 0.233223 | 0.749039 | 0.733861 | 0.001146 | 0.001399 | 0.001167 |
| rotx_mat_test.test | RUN | 0.251902 | 0.961764 | 0.967437 | 0.001128 | 0.001244 | 0.001178 |
| rotx_quat_test.test | RUN | 0.226648 | 0.632730 | 0.684952 | 0.001167 | 0.001312 | 0.001100 |
| roty_mat_test.test | RUN | 0.251566 | 0.983450 | 0.916759 | 0.001267 | 0.001318 | 0.001042 |
| roty_quat_test.test | RUN | 0.227256 | 0.624853 | 0.694419 | 0.001477 | 0.001309 | 0.001139 |
| rotz_mat_test.test | RUN | 0.265669 | 1.081874 | 1.022249 | 0.001200 | 0.001236 | 0.001193 |
| rotz_quat_test.test | RUN | 0.224459 | 0.626340 | 0.653596 | 0.001122 | 0.001338 | 0.001110 |
| zero_vec_test.test | RUN | 0.196202 | 0.544921 | 0.576815 | 0.001187 | 0.001299 | 0.001070 |
| zero_mat_test.test | RUN | 0.234340 | 0.894675 | 0.816810 | 0.001005 | 0.001297 | 0.001091 |
| zero_quat_test.test | RUN | 0.186309 | 0.450841 | 0.532850 | 0.001221 | 0.001261 | 0.001094 |
| identity_mat_test.test | RUN | 0.216404 | 0.644406 | 0.715155 | 0.001142 | 0.001354 | 0.001160 |
| identity_quat_test.test | RUN | 0.188810 | 0.438157 | 0.540444 | 0.001039 | 0.001294 | 0.001008 |
| col_test.test | RUN | 0.365403 | 1.407069 | 1.594877 | 0.001074 | 0.001184 | 0.001108 |
| col_mat_test.test | RUN | 0.239676 | 0.623702 | 0.740712 | 0.001322 | 0.001305 | 0.001178 |
| neg_col_test.test | RUN | 0.262825 | 0.876378 | 0.959463 | 0.001190 | 0.001206 | 0.001067 |
| neg_row_test.test | RUN | 0.271199 | 0.879299 | 0.943218 | 0.001152 | 0.001241 | 0.001076 |
| del_col_test.test | RUN | 0.279944 | 0.967644 | 1.016939 | 0.001375 | 0.001242 | 0.001093 |
| del_row_test.test | RUN | 0.274797 | 0.961727 | 0.981466 | 0.001174 | 0.001387 | 0.001105 |
| del_row_col_test.test | RUN | 0.395485 | 1.806471 | 1.801914 | 0.001128 | 0.001360 | 0.001215 |
| swap_cols_test.test | RUN | 0.487136 | 2.405007 | 2.225955 | 0.001192 | 0.001261 | 0.001185 |
| swap_rows_test.test | RUN | 0.524126 | 2.532274 | 2.263083 | 0.001192 | 0.001390 | 0.001126 |
| diag_test.test | RUN | 0.237075 | 0.639637 | 0.867274 | 0.001109 | 0.001434 | 0.001154 |
| diag_mat_test.test | RUN | 0.238899 | 0.637478 | 0.753549 | 0.001296 | 0.001394 | 0.001142 |
| row_test.test | RUN | 0.356469 | 1.404725 | 1.571382 | 0.001232 | 0.001306 | 0.001108 |
| row_mat_test.test | RUN | 0.234003 | 0.628827 | 0.744160 | 0.001193 | 0.001285 | 0.001174 |
| transpose_test.test | RUN | 0.288697 | 0.940665 | 1.014140 | 0.001101 | 0.001225 | 0.001025 |
| translation_test.test | RUN | 0.210346 | 0.597076 | 0.753174 | 0.001224 | 0.001261 | 0.001033 |
| translation_mat_test.test | RUN | 0.240117 | 0.594550 | 0.811176 | 0.001111 | 0.001196 | 0.001044 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.081423 | 0.171119 | 0.210751 | — | — | — |
| swizzle2_test2.test | RUN | 0.095926 | 0.257753 | 0.295149 | 0.001162 | 0.001176 | 0.001106 |
| swizzle2_test3.test | RUN | 0.096598 | 0.257600 | 0.303307 | 0.001057 | 0.001160 | 0.001071 |
| swizzle2_test4.test | RUN | 0.098014 | 0.258288 | 0.302202 | 0.001034 | 0.001386 | 0.001072 |
| swizzle2_test.test | RUN | 0.313482 | 0.705871 | 0.950211 | 0.001111 | 0.001245 | 0.001101 |
| swizzle3_test2.test | RUN | 0.108901 | 0.275525 | 0.335604 | 0.001284 | 0.001216 | 0.001031 |
| swizzle3_test3.test | RUN | 0.107259 | 0.273546 | 0.334473 | 0.001186 | 0.001173 | 0.001111 |
| swizzle3_test4.test | RUN | 0.109920 | 0.270919 | 0.335370 | 0.001096 | 0.001228 | 0.001067 |
| swizzle3_test.test | RUN | 0.307037 | 0.719610 | 0.956576 | 0.001069 | 0.001164 | 0.001051 |
| swizzle4_test2.test | RUN | 0.180062 | 0.382859 | 0.538070 | 0.001011 | 0.001276 | 0.001058 |
| swizzle4_test3.test | RUN | 0.184234 | 0.393264 | 0.543382 | 0.001134 | 0.001295 | 0.001188 |
| swizzle4_test4.test | RUN | 0.181789 | 0.393803 | 0.531611 | 0.001124 | 0.001142 | 0.001033 |
| swizzle4_test.test | RUN | 0.313387 | 0.784136 | 0.980557 | 0.001164 | 0.001158 | 0.001124 |
| deduce_scalar_test.test | COMPILE | 0.015949 | 0.037172 | 0.051640 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.118818 | 0.300882 | 0.355309 | 0.001163 | 0.001263 | 0.001068 |
| deduce_scalar_mv_test.test | RUN | 0.141828 | 0.347292 | 0.431405 | 0.001248 | 0.001251 | 0.001050 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.012594 | 0.024692 | 0.039171 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.013647 | 0.033626 | 0.043847 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.014001 | 0.032164 | 0.042720 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.013500 | 0.032233 | 0.045371 | — | — | — |
| interop_test.test | RUN | 0.145025 | 0.412890 | 0.606630 | 0.000482 | 0.000382 | 0.001107 |
| transform_test.test | RUN | 0.278424 | 0.652258 | 0.803265 | 0.000822 | 0.000894 | 0.000776 |
| projection_test.test | RUN | 0.175375 | 0.488122 | 0.537692 | 0.000901 | 0.000887 | 0.000800 |
| scalar_traits_test.test | COMPILE | 0.014435 | 0.034167 | 0.048016 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.987×, 0.984× | 1.004× |
| clang | 1.024× | 1.023×, 1.026× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000796s | 0.000788s | 0.000788s | byte equality observed |
| access_q_test.test | 10 | 0.000816s | 0.000785s | 0.000806s | byte equality observed |
| access_v_test.test | 10 | 0.000791s | 0.000777s | 0.000795s | byte equality observed |
| assign_test.test | 10 | 0.000771s | 0.000779s | 0.000807s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000819s | 0.000801s | 0.000812s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000758s | 0.000753s | 0.000808s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000796s | 0.000792s | 0.000797s | byte equality observed |
| col_mat_test.test | 10 | 0.000781s | 0.000794s | 0.000799s | byte equality observed |
| col_test.test | 10 | 0.000779s | 0.000800s | 0.000813s | byte equality observed |
| conjugate_test.test | 10 | 0.000790s | 0.000798s | 0.000797s | byte equality observed |
| convert_to_test.test | 10 | 0.000795s | 0.000797s | 0.000799s | byte equality observed |
| cross_test.test | 10 | 0.000793s | 0.000797s | 0.000800s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000799s | 0.000808s | 0.000794s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000827s | 0.000804s | 0.000817s | byte equality observed |
| del_col_test.test | 10 | 0.000807s | 0.000800s | 0.000815s | byte equality observed |
| del_row_col_test.test | 10 | 0.000794s | 0.000785s | 0.000790s | byte equality observed |
| del_row_test.test | 10 | 0.000778s | 0.000797s | 0.000801s | byte equality observed |
| determinant_test.test | 10 | 0.000798s | 0.000789s | 0.000815s | byte equality observed |
| diag_mat_test.test | 10 | 0.000801s | 0.000786s | 0.000799s | byte equality observed |
| diag_test.test | 10 | 0.000779s | 0.000788s | 0.000776s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000796s | 0.000802s | 0.000772s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000814s | 0.000774s | 0.000782s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000811s | 0.000803s | 0.000775s | byte equality observed |
| div_ms_test.test | 10 | 0.000798s | 0.000816s | 0.000776s | byte equality observed |
| div_qs_test.test | 10 | 0.000786s | 0.000791s | 0.000783s | byte equality observed |
| div_vs_test.test | 10 | 0.000801s | 0.000779s | 0.000800s | byte equality observed |
| dot_qq_test.test | 10 | 0.000799s | 0.000780s | 0.000804s | byte equality observed |
| dot_vv_test.test | 10 | 0.000808s | 0.000787s | 0.000792s | byte equality observed |
| eq_mm_test.test | 10 | 0.000805s | 0.000802s | 0.000792s | byte equality observed |
| eq_qq_test.test | 10 | 0.000788s | 0.000806s | 0.000778s | byte equality observed |
| eq_vv_test.test | 10 | 0.000790s | 0.000769s | 0.000763s | byte equality observed |
| identity_mat_test.test | 10 | 0.000794s | 0.000805s | 0.000790s | byte equality observed |
| identity_quat_test.test | 10 | 0.000801s | 0.000790s | 0.000777s | byte equality observed |
| interop_test.test | 10 | 0.000363s | 0.000368s | 0.000783s | byte equality observed |
| inverse_m_test.test | 10 | 0.000821s | 0.000807s | 0.000817s | byte equality observed |
| inverse_q_test.test | 10 | 0.000788s | 0.000776s | 0.000786s | byte equality observed |
| mag_q_test.test | 10 | 0.000781s | 0.000792s | 0.000779s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000794s | 0.000794s | 0.000782s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000797s | 0.000801s | 0.000793s | byte equality observed |
| mag_v_test.test | 10 | 0.000791s | 0.000799s | 0.000811s | byte equality observed |
| mat_index_test.test | 10 | 0.000796s | 0.000782s | 0.000801s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000785s | 0.000759s | 0.000779s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000768s | 0.000783s | 0.000776s | byte equality observed |
| math_test.test | 10 | 0.001169s | 0.001141s | 0.001047s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000773s | 0.000759s | 0.000773s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000789s | 0.000782s | 0.000778s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000773s | 0.000778s | 0.000774s | byte equality observed |
| minus_m_test.test | 10 | 0.000788s | 0.000802s | 0.000779s | byte equality observed |
| minus_mm_test.test | 10 | 0.000779s | 0.000795s | 0.000792s | byte equality observed |
| minus_q_test.test | 10 | 0.000789s | 0.000809s | 0.000789s | byte equality observed |
| minus_qq_test.test | 10 | 0.000782s | 0.000785s | 0.000809s | byte equality observed |
| minus_v_test.test | 10 | 0.000782s | 0.000787s | 0.000803s | byte equality observed |
| minus_vv_test.test | 10 | 0.000772s | 0.000795s | 0.000796s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000768s | 0.000808s | 0.000784s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000790s | 0.000764s | 0.000804s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000794s | 0.000800s | 0.000793s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000778s | 0.000790s | 0.000803s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000798s | 0.000783s | 0.000783s | byte equality observed |
| mul_mm_test.test | 10 | 0.000800s | 0.000786s | 0.000797s | byte equality observed |
| mul_ms_test.test | 10 | 0.000808s | 0.000784s | 0.000793s | byte equality observed |
| mul_mv_test.test | 10 | 0.000790s | 0.000764s | 0.000793s | byte equality observed |
| mul_qq_test.test | 10 | 0.000815s | 0.000768s | 0.000787s | byte equality observed |
| mul_qs_test.test | 10 | 0.000796s | 0.000788s | 0.000808s | byte equality observed |
| mul_qv_test.test | 10 | 0.000783s | 0.000784s | 0.000786s | byte equality observed |
| mul_sm_test.test | 10 | 0.000787s | 0.000794s | 0.000787s | byte equality observed |
| mul_sv_test.test | 10 | 0.000790s | 0.000780s | 0.000808s | byte equality observed |
| mul_vm_test.test | 10 | 0.000805s | 0.000796s | 0.000758s | byte equality observed |
| mul_vs_test.test | 10 | 0.000787s | 0.000814s | 0.000778s | byte equality observed |
| neg_col_test.test | 10 | 0.000815s | 0.000814s | 0.000798s | byte equality observed |
| neg_row_test.test | 10 | 0.000777s | 0.000775s | 0.000799s | byte equality observed |
| normalize_q_test.test | 10 | 0.000795s | 0.000783s | 0.000817s | byte equality observed |
| normalize_v_test.test | 10 | 0.000831s | 0.000761s | 0.000784s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000806s | 0.000775s | 0.000786s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000806s | 0.000768s | 0.000809s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000762s | 0.000758s | 0.000808s | byte equality observed |
| plus_mm_test.test | 10 | 0.000800s | 0.000794s | 0.000796s | byte equality observed |
| plus_qq_test.test | 10 | 0.000792s | 0.000794s | 0.000814s | byte equality observed |
| plus_vv_test.test | 10 | 0.000790s | 0.000796s | 0.000814s | byte equality observed |
| projection_test.test | 10 | 0.000808s | 0.000802s | 0.000804s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000778s | 0.000781s | 0.000817s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000750s | 0.000769s | 0.000731s | byte equality observed |
| rot_mat_test.test | 1 | 0.022431s | 0.021669s | 0.026665s | byte equality observed |
| rot_quat_test.test | 10 | 0.000712s | 0.000739s | 0.000739s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000725s | 0.000743s | 0.000733s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000806s | 0.000826s | 0.000780s | byte equality observed |
| roty_mat_test.test | 10 | 0.000832s | 0.000805s | 0.000805s | byte equality observed |
| roty_quat_test.test | 10 | 0.000827s | 0.000794s | 0.000812s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000813s | 0.000788s | 0.000806s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000794s | 0.000783s | 0.000783s | byte equality observed |
| row_mat_test.test | 10 | 0.000784s | 0.000795s | 0.000774s | byte equality observed |
| row_test.test | 10 | 0.000789s | 0.000758s | 0.000813s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000788s | 0.000764s | 0.000768s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000791s | 0.000768s | 0.000783s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000804s | 0.000769s | 0.000780s | byte equality observed |
| slerp_test.test | 2 | 0.010828s | 0.009510s | 0.009876s | byte equality observed |
| swap_cols_test.test | 10 | 0.000733s | 0.000732s | 0.000709s | byte equality observed |
| swap_rows_test.test | 10 | 0.000728s | 0.000730s | 0.000732s | byte equality observed |
| swizzle2_test.test | 10 | 0.000776s | 0.000758s | 0.000790s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000783s | 0.000760s | 0.000805s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000794s | 0.000786s | 0.000794s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000774s | 0.000784s | 0.000792s | byte equality observed |
| swizzle3_test.test | 10 | 0.000801s | 0.000774s | 0.000771s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000803s | 0.000779s | 0.000775s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000797s | 0.000779s | 0.000762s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000787s | 0.000786s | 0.000771s | byte equality observed |
| swizzle4_test.test | 10 | 0.000785s | 0.000786s | 0.000813s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000794s | 0.000811s | 0.000795s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000775s | 0.000782s | 0.000786s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000799s | 0.000813s | 0.000785s | byte equality observed |
| to_string_test.test | 10 | 0.000823s | 0.000823s | 0.000823s | byte equality observed |
| transform_test.test | 10 | 0.000791s | 0.000769s | 0.000817s | byte equality observed |
| translation_mat_test.test | 10 | 0.000775s | 0.000780s | 0.000771s | byte equality observed |
| translation_test.test | 10 | 0.000764s | 0.000771s | 0.000808s | byte equality observed |
| transpose_test.test | 10 | 0.000783s | 0.000760s | 0.000762s | byte equality observed |
| vec_index_test.test | 10 | 0.000774s | 0.000776s | 0.000784s | byte equality observed |
| vec_register_test.test | 10 | 0.000817s | 0.000779s | 0.000770s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000810s | 0.000772s | 0.000801s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000766s | 0.000823s | 0.000820s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000790s | 0.000805s | 0.000810s | byte equality observed |
| zero_mat_test.test | 10 | 0.000773s | 0.000773s | 0.000792s | byte equality observed |
| zero_quat_test.test | 10 | 0.000805s | 0.000782s | 0.000793s | byte equality observed |
| zero_vec_test.test | 10 | 0.000770s | 0.000770s | 0.000775s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
