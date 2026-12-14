# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.192351 | 0.563239 | 0.598563 | 0.001590 | 0.001491 | 0.001506 |
| mat_traits_array_test.test | RUN | 0.152073 | 0.560438 | 0.465543 | 0.001369 | 0.001085 | 0.001230 |
| mat_traits_std_array_test.test | RUN | 0.148781 | 0.423741 | 0.466709 | 0.001381 | 0.001523 | 0.001011 |
| vec_traits_array_test.test | RUN | 0.133612 | 0.429857 | 0.392027 | 0.001108 | 0.001458 | 0.001263 |
| vec_traits_gnuc_test.test | RUN | 0.240110 | 0.514779 | 0.753011 | 0.001174 | 0.001384 | 0.001306 |
| vec_traits_std_array_test.test | RUN | 0.128588 | 0.331804 | 0.394822 | 0.001232 | 0.001371 | 0.001010 |
| quat_traits_array_test.test | RUN | 0.127125 | 0.456850 | 0.389995 | 0.001114 | 0.001147 | 0.001173 |
| quat_traits_std_array_test.test | RUN | 0.129445 | 0.340648 | 0.396197 | 0.001162 | 0.000962 | 0.001063 |
| access_m_test.test | RUN | 0.206676 | 0.792057 | 0.875249 | 0.001222 | 0.001212 | 0.001322 |
| access_m_fail1.test | COMPILE_FAIL | 0.019555 | 0.034126 | 0.057243 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020160 | 0.034995 | 0.057770 | — | — | — |
| access_q_test.test | RUN | 0.171908 | 0.413215 | 0.527127 | 0.001237 | 0.001364 | 0.001219 |
| access_q_fail.test | COMPILE_FAIL | 0.013930 | 0.026689 | 0.051026 | — | — | — |
| access_v_test.test | RUN | 0.172049 | 0.426157 | 0.522756 | 0.001108 | 0.001399 | 0.001098 |
| access_v_fail1.test | COMPILE_FAIL | 0.013089 | 0.024765 | 0.043025 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.012480 | 0.025015 | 0.044985 | — | — | — |
| assign_test.test | RUN | 0.265518 | 0.685089 | 0.944950 | 0.001207 | 0.001238 | 0.001291 |
| to_string_test.test | RUN | 0.314355 | 1.155095 | 5.640031 | 0.001146 | 0.001148 | 0.001280 |
| cmp_vv_test.test | RUN | 0.211188 | 0.561089 | 0.643458 | 0.001302 | 0.001327 | 0.001235 |
| cross_test.test | RUN | 0.214444 | 0.508521 | 0.624997 | 0.001192 | 0.001292 | 0.001201 |
| div_eq_vs_test.test | RUN | 0.199639 | 0.463287 | 0.628913 | 0.001406 | 0.001277 | 0.001314 |
| div_vs_test.test | RUN | 0.205023 | 0.578791 | 0.655458 | 0.001219 | 0.001406 | 0.001248 |
| dot_vv_test.test | RUN | 0.199763 | 0.509788 | 0.623251 | 0.001105 | 0.001301 | 0.001275 |
| eq_vv_test.test | RUN | 0.230237 | 0.573709 | 0.700722 | 0.001116 | 0.001139 | 0.001442 |
| mag_v_test.test | RUN | 0.201496 | 0.475412 | 0.607179 | 0.001166 | 0.001313 | 0.001143 |
| mag_sqr_v_test.test | RUN | 0.197447 | 0.468242 | 0.573046 | 0.001234 | 0.001208 | 0.001087 |
| minus_v_test.test | RUN | 0.204501 | 0.548254 | 0.630636 | 0.001097 | 0.001309 | 0.001328 |
| minus_eq_vv_test.test | RUN | 0.209215 | 0.530140 | 0.652266 | 0.001173 | 0.001198 | 0.001184 |
| minus_vv_test.test | RUN | 0.212445 | 0.575843 | 0.681577 | 0.001204 | 0.001278 | 0.001280 |
| mul_eq_vs_test.test | RUN | 0.203616 | 0.468554 | 0.640591 | 0.001235 | 0.001404 | 0.001130 |
| mul_vs_test.test | RUN | 0.209443 | 0.575699 | 0.683505 | 0.001120 | 0.001341 | 0.001279 |
| mul_sv_test.test | RUN | 0.216627 | 0.583985 | 0.657069 | 0.001163 | 0.001246 | 0.001079 |
| mul_vm_test.test | RUN | 0.296264 | 1.028266 | 1.062362 | 0.001338 | 0.001196 | 0.001300 |
| normalize_v_test.test | RUN | 0.219160 | 0.717559 | 0.696543 | 0.001088 | 0.001330 | 0.001356 |
| plus_eq_vv_test.test | RUN | 0.202660 | 0.543263 | 0.611800 | 0.000996 | 0.001058 | 0.001246 |
| plus_vv_test.test | RUN | 0.211466 | 0.584768 | 0.671754 | 0.001188 | 0.001291 | 0.001208 |
| scalar_cast_v_test.test | RUN | 0.197120 | 0.428407 | 0.565245 | 0.001028 | 0.001086 | 0.001234 |
| vec_index_test.test | RUN | 0.173475 | 0.439205 | 0.530134 | 0.001206 | 0.001218 | 0.001345 |
| vec_register_test.test | RUN | 0.111124 | 0.400392 | 0.375067 | 0.001233 | 0.001202 | 0.001327 |
| cmp_mm_test.test | RUN | 0.354688 | 1.276064 | 1.352986 | 0.001148 | 0.001265 | 0.001228 |
| determinant_test.test | RUN | 0.234750 | 0.647920 | 0.727569 | 0.001270 | 0.001257 | 0.001356 |
| div_eq_ms_test.test | RUN | 0.238067 | 0.598517 | 0.839197 | 0.001332 | 0.001192 | 0.001294 |
| div_ms_test.test | RUN | 0.280156 | 0.960375 | 1.019313 | 0.001274 | 0.001303 | 0.001314 |
| eq_mm_test.test | RUN | 0.330540 | 1.180712 | 1.322713 | 0.001138 | 0.001263 | 0.001025 |
| minus_m_test.test | RUN | 0.273785 | 0.955076 | 0.973186 | 0.001187 | 0.001316 | 0.001232 |
| minus_eq_mm_test.test | RUN | 0.262355 | 0.882733 | 0.920186 | 0.001117 | 0.001174 | 0.001311 |
| minus_mm_test.test | RUN | 0.295804 | 1.122026 | 1.082775 | 0.001144 | 0.001322 | 0.001347 |
| mul_eq_mm_test.test | RUN | 0.241028 | 0.814933 | 0.808745 | 0.001465 | 0.001264 | 0.001275 |
| mul_eq_ms_test.test | RUN | 0.243723 | 0.597694 | 0.835598 | 0.001229 | 0.001319 | 0.001139 |
| mul_mm_test.test | RUN | 0.348195 | 1.837684 | 1.352814 | 0.001279 | 0.001251 | 0.001241 |
| mul_ms_test.test | RUN | 0.289284 | 0.974441 | 1.049792 | 0.001166 | 0.001205 | 0.001143 |
| mul_sm_test.test | RUN | 0.283023 | 0.948803 | 1.055151 | 0.001306 | 0.001220 | 0.001482 |
| mul_mv_test.test | RUN | 0.291230 | 1.045694 | 1.046655 | 0.001230 | 0.001155 | 0.001152 |
| inverse_m_test.test | RUN | 0.397367 | 1.913734 | 1.494683 | 0.001205 | 0.001313 | 0.001270 |
| plus_eq_mm_test.test | RUN | 0.267602 | 0.889689 | 0.922812 | 0.001288 | 0.001191 | 0.001366 |
| plus_mm_test.test | RUN | 0.291454 | 1.104759 | 1.085562 | 0.001318 | 0.001313 | 0.001228 |
| scalar_cast_m_test.test | RUN | 0.217205 | 0.500398 | 0.664070 | 0.001287 | 0.001308 | 0.001374 |
| mat_index_test.test | RUN | 0.182848 | 0.480501 | 0.578237 | 0.001218 | 0.001087 | 0.001312 |
| cmp_qq_test.test | RUN | 0.201643 | 0.439949 | 0.567550 | 0.001174 | 0.001368 | 0.001280 |
| conjugate_test.test | RUN | 0.190250 | 0.450340 | 0.584753 | 0.001224 | 0.001272 | 0.001244 |
| normalize_q_test.test | RUN | 0.196180 | 0.510877 | 0.597558 | 0.001096 | 0.001422 | 0.001355 |
| div_eq_qs_test.test | RUN | 0.196043 | 0.432814 | 0.574111 | 0.001252 | 0.001279 | 0.001141 |
| div_qs_test.test | RUN | 0.195934 | 0.456256 | 0.579606 | 0.001227 | 0.001164 | 0.001220 |
| dot_qq_test.test | RUN | 0.196772 | 0.449055 | 0.576801 | 0.001153 | 0.001406 | 0.001218 |
| eq_qq_test.test | RUN | 0.202286 | 0.470065 | 0.593177 | 0.001098 | 0.001183 | 0.001189 |
| inverse_q_test.test | RUN | 0.240570 | 0.620661 | 0.733240 | 0.001237 | 0.001258 | 0.001221 |
| mag_q_test.test | RUN | 0.193796 | 0.454850 | 0.569918 | 0.001281 | 0.001232 | 0.001254 |
| mag_sqr_q_test.test | RUN | 0.193532 | 0.453362 | 0.570959 | 0.001260 | 0.001356 | 0.001259 |
| minus_q_test.test | RUN | 0.199615 | 0.458194 | 0.569658 | 0.001104 | 0.001242 | 0.001180 |
| minus_eq_qq_test.test | RUN | 0.195563 | 0.455505 | 0.566589 | 0.001175 | 0.001189 | 0.001294 |
| minus_qq_test.test | RUN | 0.197567 | 0.463409 | 0.582247 | 0.001036 | 0.001328 | 0.001271 |
| mul_eq_qs_test.test | RUN | 0.200067 | 0.437798 | 0.568082 | 0.001233 | 0.001332 | 0.001219 |
| mul_qs_test.test | RUN | 0.193340 | 0.454370 | 0.574252 | 0.001191 | 0.001244 | 0.001282 |
| mul_qv_test.test | RUN | 0.243108 | 0.626370 | 0.745264 | 0.001236 | 0.001275 | 0.001312 |
| mul_qq_test.test | RUN | 0.235559 | 0.635513 | 0.731862 | 0.001263 | 0.001220 | 0.001308 |
| mul_eq_qq_test.test | RUN | 0.236105 | 0.634801 | 0.727182 | 0.001173 | 0.001409 | 0.001222 |
| plus_eq_qq_test.test | RUN | 0.195228 | 0.450317 | 0.563875 | 0.001165 | 0.001150 | 0.001117 |
| plus_qq_test.test | RUN | 0.198220 | 0.464371 | 0.579869 | 0.001278 | 0.001248 | 0.001389 |
| scalar_cast_q_test.test | RUN | 0.191674 | 0.437281 | 0.571370 | 0.001252 | 0.001212 | 0.001294 |
| slerp_test.test | RUN | 0.215745 | 0.902631 | 0.695594 | 0.015022 | 0.012829 | 0.013354 |
| convert_to_test.test | RUN | 0.292885 | 0.804324 | 1.073118 | 0.001249 | 0.001182 | 0.001298 |
| rot_mat_test.test | RUN | 0.478690 | 3.784914 | 3.339521 | 0.033325 | 0.032677 | 0.034227 |
| rot_quat_test.test | RUN | 0.244162 | 0.743848 | 0.738817 | 0.001302 | 0.001276 | 0.001232 |
| rotx_mat_test.test | RUN | 0.272240 | 0.973598 | 0.990999 | 0.001223 | 0.001449 | 0.001274 |
| rotx_quat_test.test | RUN | 0.234164 | 0.630679 | 0.689410 | 0.001196 | 0.001244 | 0.001260 |
| roty_mat_test.test | RUN | 0.274942 | 0.985701 | 0.987940 | 0.001188 | 0.001202 | 0.001195 |
| roty_quat_test.test | RUN | 0.240717 | 0.628218 | 0.705690 | 0.001262 | 0.001283 | 0.001222 |
| rotz_mat_test.test | RUN | 0.284969 | 1.093115 | 0.976776 | 0.001154 | 0.001254 | 0.001295 |
| rotz_quat_test.test | RUN | 0.231663 | 0.629022 | 0.715519 | 0.001207 | 0.001212 | 0.001302 |
| zero_vec_test.test | RUN | 0.197478 | 0.556656 | 0.620591 | 0.001236 | 0.001204 | 0.001180 |
| zero_mat_test.test | RUN | 0.251998 | 0.896983 | 0.853227 | 0.001111 | 0.001226 | 0.001207 |
| zero_quat_test.test | RUN | 0.188398 | 0.449475 | 0.556321 | 0.001233 | 0.001234 | 0.001342 |
| identity_mat_test.test | RUN | 0.224513 | 0.669188 | 0.735967 | 0.001215 | 0.001208 | 0.001175 |
| identity_quat_test.test | RUN | 0.191170 | 0.445650 | 0.569264 | 0.001168 | 0.001398 | 0.001325 |
| col_test.test | RUN | 0.366773 | 1.403599 | 1.641953 | 0.001125 | 0.001329 | 0.001326 |
| col_mat_test.test | RUN | 0.244383 | 0.627072 | 0.760963 | 0.001287 | 0.001425 | 0.001162 |
| neg_col_test.test | RUN | 0.275060 | 0.887703 | 0.988789 | 0.001125 | 0.001294 | 0.001096 |
| neg_row_test.test | RUN | 0.282536 | 0.906506 | 0.966972 | 0.001271 | 0.001345 | 0.001147 |
| del_col_test.test | RUN | 0.293780 | 1.001679 | 1.016994 | 0.001224 | 0.001284 | 0.001200 |
| del_row_test.test | RUN | 0.288031 | 0.966705 | 1.016051 | 0.001309 | 0.001338 | 0.001180 |
| del_row_col_test.test | RUN | 0.408367 | 1.836121 | 1.876158 | 0.001206 | 0.001320 | 0.001411 |
| swap_cols_test.test | RUN | 0.509317 | 2.426599 | 2.329976 | 0.001291 | 0.001241 | 0.001273 |
| swap_rows_test.test | RUN | 0.562315 | 2.572150 | 2.318189 | 0.001300 | 0.001197 | 0.001162 |
| diag_test.test | RUN | 0.253725 | 0.657393 | 0.882527 | 0.001138 | 0.001228 | 0.001172 |
| diag_mat_test.test | RUN | 0.251046 | 0.638894 | 0.774208 | 0.001145 | 0.001256 | 0.001292 |
| row_test.test | RUN | 0.370987 | 1.372883 | 1.609694 | 0.001187 | 0.001342 | 0.001280 |
| row_mat_test.test | RUN | 0.240388 | 0.613470 | 0.754800 | 0.001251 | 0.001207 | 0.001272 |
| transpose_test.test | RUN | 0.289921 | 0.946725 | 1.020810 | 0.001100 | 0.001172 | 0.001259 |
| translation_test.test | RUN | 0.237358 | 0.591259 | 0.775445 | 0.001395 | 0.001330 | 0.001066 |
| translation_mat_test.test | RUN | 0.250697 | 0.598624 | 0.836781 | 0.001320 | 0.001199 | 0.001348 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.084587 | 0.173529 | 0.226492 | — | — | — |
| swizzle2_test2.test | RUN | 0.102242 | 0.258346 | 0.313259 | 0.000971 | 0.001117 | 0.001252 |
| swizzle2_test3.test | RUN | 0.102343 | 0.255612 | 0.322644 | 0.001206 | 0.001214 | 0.001199 |
| swizzle2_test4.test | RUN | 0.101874 | 0.254800 | 0.302484 | 0.001111 | 0.001212 | 0.001033 |
| swizzle2_test.test | RUN | 0.333543 | 0.705873 | 0.983153 | 0.001173 | 0.001120 | 0.001268 |
| swizzle3_test2.test | RUN | 0.115752 | 0.278162 | 0.344364 | 0.001115 | 0.001203 | 0.001175 |
| swizzle3_test3.test | RUN | 0.116373 | 0.276558 | 0.346591 | 0.001209 | 0.001210 | 0.000901 |
| swizzle3_test4.test | RUN | 0.120439 | 0.276880 | 0.341779 | 0.001064 | 0.001314 | 0.001103 |
| swizzle3_test.test | RUN | 0.322640 | 0.721153 | 1.005873 | 0.001110 | 0.001238 | 0.001236 |
| swizzle4_test2.test | RUN | 0.192249 | 0.396240 | 0.556528 | 0.001189 | 0.001331 | 0.001234 |
| swizzle4_test3.test | RUN | 0.190988 | 0.389649 | 0.553304 | 0.001208 | 0.001346 | 0.001296 |
| swizzle4_test4.test | RUN | 0.201412 | 0.397729 | 0.562257 | 0.001124 | 0.001225 | 0.001298 |
| swizzle4_test.test | RUN | 0.340447 | 0.781694 | 1.025964 | 0.001247 | 0.001312 | 0.001146 |
| deduce_scalar_test.test | COMPILE | 0.015504 | 0.038518 | 0.054642 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.123569 | 0.299488 | 0.374077 | 0.001253 | 0.001182 | 0.001212 |
| deduce_scalar_mv_test.test | RUN | 0.146079 | 0.343679 | 0.437247 | 0.001301 | 0.001296 | 0.001151 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013236 | 0.024485 | 0.042333 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014038 | 0.033331 | 0.048857 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.014824 | 0.032627 | 0.048103 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.013779 | 0.031586 | 0.044440 | — | — | — |
| interop_test.test | RUN | 0.160187 | 0.441698 | 0.636026 | 0.000375 | 0.000561 | 0.001214 |
| transform_test.test | RUN | 0.308188 | 0.586983 | 0.844051 | 0.000828 | 0.000870 | 0.000847 |
| projection_test.test | RUN | 0.213145 | 0.490436 | 0.581978 | 0.000884 | 0.000936 | 0.000872 |
| scalar_traits_test.test | COMPILE | 0.015322 | 0.034389 | 0.051136 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973× | 0.973×, 0.973× | 1.004× |
| clang | 1.022× | 1.027×, 1.017× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000811s | 0.000827s | 0.000809s | byte equality observed |
| access_q_test.test | 10 | 0.000816s | 0.000828s | 0.000807s | byte equality observed |
| access_v_test.test | 10 | 0.000803s | 0.000792s | 0.000794s | byte equality observed |
| assign_test.test | 10 | 0.000800s | 0.000803s | 0.000799s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000818s | 0.000817s | 0.000825s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000823s | 0.000798s | 0.000819s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000836s | 0.000800s | 0.000804s | byte equality observed |
| col_mat_test.test | 10 | 0.000818s | 0.000813s | 0.000778s | byte equality observed |
| col_test.test | 10 | 0.000823s | 0.000842s | 0.000815s | byte equality observed |
| conjugate_test.test | 10 | 0.000831s | 0.000844s | 0.000813s | byte equality observed |
| convert_to_test.test | 10 | 0.000825s | 0.000829s | 0.000824s | byte equality observed |
| cross_test.test | 10 | 0.000825s | 0.000849s | 0.000834s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000820s | 0.000820s | 0.000818s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000808s | 0.000816s | 0.000810s | byte equality observed |
| del_col_test.test | 10 | 0.000814s | 0.000818s | 0.000804s | byte equality observed |
| del_row_col_test.test | 10 | 0.000814s | 0.000811s | 0.000817s | byte equality observed |
| del_row_test.test | 10 | 0.000809s | 0.000820s | 0.000811s | byte equality observed |
| determinant_test.test | 10 | 0.000817s | 0.000811s | 0.000845s | byte equality observed |
| diag_mat_test.test | 10 | 0.000792s | 0.000817s | 0.000814s | byte equality observed |
| diag_test.test | 10 | 0.000804s | 0.000813s | 0.000800s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000790s | 0.000826s | 0.000817s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000792s | 0.000809s | 0.000847s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000810s | 0.000837s | 0.000813s | byte equality observed |
| div_ms_test.test | 10 | 0.000822s | 0.000805s | 0.000794s | byte equality observed |
| div_qs_test.test | 10 | 0.000816s | 0.000841s | 0.000797s | byte equality observed |
| div_vs_test.test | 10 | 0.000834s | 0.000828s | 0.000800s | byte equality observed |
| dot_qq_test.test | 10 | 0.000820s | 0.000785s | 0.000821s | byte equality observed |
| dot_vv_test.test | 10 | 0.000830s | 0.000781s | 0.000832s | byte equality observed |
| eq_mm_test.test | 10 | 0.000816s | 0.000811s | 0.000843s | byte equality observed |
| eq_qq_test.test | 10 | 0.000813s | 0.000804s | 0.000846s | byte equality observed |
| eq_vv_test.test | 10 | 0.000802s | 0.000790s | 0.000845s | byte equality observed |
| identity_mat_test.test | 10 | 0.000799s | 0.000805s | 0.000838s | byte equality observed |
| identity_quat_test.test | 10 | 0.000794s | 0.000800s | 0.000830s | byte equality observed |
| interop_test.test | 10 | 0.000379s | 0.000368s | 0.000841s | byte equality observed |
| inverse_m_test.test | 10 | 0.000865s | 0.000839s | 0.000847s | byte equality observed |
| inverse_q_test.test | 10 | 0.000829s | 0.000824s | 0.000815s | byte equality observed |
| mag_q_test.test | 10 | 0.000814s | 0.000816s | 0.000818s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000796s | 0.000815s | 0.000830s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000800s | 0.000839s | 0.000855s | byte equality observed |
| mag_v_test.test | 10 | 0.000812s | 0.000839s | 0.000865s | byte equality observed |
| mat_index_test.test | 10 | 0.000817s | 0.000832s | 0.000839s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000819s | 0.000823s | 0.000832s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000786s | 0.000786s | 0.000808s | byte equality observed |
| math_test.test | 10 | 0.001208s | 0.001157s | 0.001067s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000810s | 0.000809s | 0.000814s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000820s | 0.000820s | 0.000804s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000793s | 0.000817s | 0.000824s | byte equality observed |
| minus_m_test.test | 10 | 0.000787s | 0.000803s | 0.000846s | byte equality observed |
| minus_mm_test.test | 10 | 0.000802s | 0.000829s | 0.000826s | byte equality observed |
| minus_q_test.test | 10 | 0.000812s | 0.000830s | 0.000834s | byte equality observed |
| minus_qq_test.test | 10 | 0.000839s | 0.000780s | 0.000810s | byte equality observed |
| minus_v_test.test | 10 | 0.000815s | 0.000795s | 0.000809s | byte equality observed |
| minus_vv_test.test | 10 | 0.000820s | 0.000805s | 0.000846s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000810s | 0.000796s | 0.000847s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000801s | 0.000785s | 0.000818s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000832s | 0.000783s | 0.000813s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000807s | 0.000791s | 0.000811s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000796s | 0.000767s | 0.000838s | byte equality observed |
| mul_mm_test.test | 10 | 0.000805s | 0.000802s | 0.000837s | byte equality observed |
| mul_ms_test.test | 10 | 0.000798s | 0.000785s | 0.000840s | byte equality observed |
| mul_mv_test.test | 10 | 0.000811s | 0.000800s | 0.000836s | byte equality observed |
| mul_qq_test.test | 10 | 0.000819s | 0.000829s | 0.000819s | byte equality observed |
| mul_qs_test.test | 10 | 0.000778s | 0.000810s | 0.000796s | byte equality observed |
| mul_qv_test.test | 10 | 0.000813s | 0.000831s | 0.000825s | byte equality observed |
| mul_sm_test.test | 10 | 0.000832s | 0.000793s | 0.000790s | byte equality observed |
| mul_sv_test.test | 10 | 0.000813s | 0.000809s | 0.000816s | byte equality observed |
| mul_vm_test.test | 10 | 0.000791s | 0.000804s | 0.000836s | byte equality observed |
| mul_vs_test.test | 10 | 0.000793s | 0.000802s | 0.000838s | byte equality observed |
| neg_col_test.test | 10 | 0.000785s | 0.000811s | 0.000813s | byte equality observed |
| neg_row_test.test | 10 | 0.000806s | 0.000827s | 0.000836s | byte equality observed |
| normalize_q_test.test | 10 | 0.000842s | 0.000781s | 0.000838s | byte equality observed |
| normalize_v_test.test | 10 | 0.000824s | 0.000810s | 0.000818s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000833s | 0.000796s | 0.000836s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000818s | 0.000768s | 0.000853s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000801s | 0.000781s | 0.000812s | byte equality observed |
| plus_mm_test.test | 10 | 0.000824s | 0.000822s | 0.000799s | byte equality observed |
| plus_qq_test.test | 10 | 0.000806s | 0.000807s | 0.000817s | byte equality observed |
| plus_vv_test.test | 10 | 0.000811s | 0.000831s | 0.000821s | byte equality observed |
| projection_test.test | 10 | 0.000829s | 0.000785s | 0.000828s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000815s | 0.000793s | 0.000811s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000780s | 0.000774s | 0.000778s | byte equality observed |
| rot_mat_test.test | 1 | 0.023207s | 0.021785s | 0.026226s | byte equality observed |
| rot_quat_test.test | 10 | 0.000761s | 0.000750s | 0.000772s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000773s | 0.000760s | 0.000781s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000860s | 0.000806s | 0.000838s | byte equality observed |
| roty_mat_test.test | 10 | 0.000863s | 0.000826s | 0.000849s | byte equality observed |
| roty_quat_test.test | 10 | 0.000838s | 0.000835s | 0.000798s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000855s | 0.000832s | 0.000836s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000836s | 0.000814s | 0.000843s | byte equality observed |
| row_mat_test.test | 10 | 0.000817s | 0.000806s | 0.000817s | byte equality observed |
| row_test.test | 10 | 0.000816s | 0.000849s | 0.000798s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000801s | 0.000808s | 0.000828s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000800s | 0.000789s | 0.000829s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000798s | 0.000789s | 0.000827s | byte equality observed |
| slerp_test.test | 2 | 0.011012s | 0.009555s | 0.009833s | byte equality observed |
| swap_cols_test.test | 10 | 0.000759s | 0.000736s | 0.000761s | byte equality observed |
| swap_rows_test.test | 10 | 0.000755s | 0.000771s | 0.000786s | byte equality observed |
| swizzle2_test.test | 10 | 0.000794s | 0.000802s | 0.000816s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000817s | 0.000789s | 0.000829s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000810s | 0.000828s | 0.000850s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000814s | 0.000850s | 0.000859s | byte equality observed |
| swizzle3_test.test | 10 | 0.000801s | 0.000853s | 0.000834s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000806s | 0.000856s | 0.000821s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000816s | 0.000811s | 0.000806s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000823s | 0.000792s | 0.000811s | byte equality observed |
| swizzle4_test.test | 10 | 0.000811s | 0.000803s | 0.000796s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000815s | 0.000811s | 0.000815s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000804s | 0.000800s | 0.000831s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000832s | 0.000843s | 0.000822s | byte equality observed |
| to_string_test.test | 10 | 0.000863s | 0.000828s | 0.000845s | byte equality observed |
| transform_test.test | 10 | 0.000853s | 0.000784s | 0.000797s | byte equality observed |
| translation_mat_test.test | 10 | 0.000808s | 0.000803s | 0.000814s | byte equality observed |
| translation_test.test | 10 | 0.000830s | 0.000806s | 0.000804s | byte equality observed |
| transpose_test.test | 10 | 0.000798s | 0.000832s | 0.000819s | byte equality observed |
| vec_index_test.test | 10 | 0.000806s | 0.000837s | 0.000832s | byte equality observed |
| vec_register_test.test | 10 | 0.000816s | 0.000822s | 0.000850s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000820s | 0.000813s | 0.000815s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000811s | 0.000795s | 0.000851s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000805s | 0.000812s | 0.000817s | byte equality observed |
| zero_mat_test.test | 10 | 0.000816s | 0.000812s | 0.000801s | byte equality observed |
| zero_quat_test.test | 10 | 0.000808s | 0.000792s | 0.000789s | byte equality observed |
| zero_vec_test.test | 10 | 0.000798s | 0.000786s | 0.000822s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
