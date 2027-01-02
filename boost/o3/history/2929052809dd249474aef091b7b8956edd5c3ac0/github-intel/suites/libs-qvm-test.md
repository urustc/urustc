# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.193823 | 0.573749 | 0.593761 | 0.001852 | 0.001650 | 0.001650 |
| mat_traits_array_test.test | RUN | 0.153659 | 0.573434 | 0.470800 | 0.001089 | 0.001192 | 0.001256 |
| mat_traits_std_array_test.test | RUN | 0.154658 | 0.433603 | 0.472953 | 0.001124 | 0.001419 | 0.000977 |
| vec_traits_array_test.test | RUN | 0.133617 | 0.427645 | 0.395512 | 0.001199 | 0.001637 | 0.001120 |
| vec_traits_gnuc_test.test | RUN | 0.244572 | 0.523166 | 0.765884 | 0.001210 | 0.001476 | 0.001269 |
| vec_traits_std_array_test.test | RUN | 0.134251 | 0.335194 | 0.400983 | 0.001227 | 0.001379 | 0.001165 |
| quat_traits_array_test.test | RUN | 0.132922 | 0.466320 | 0.392049 | 0.001136 | 0.001218 | 0.001194 |
| quat_traits_std_array_test.test | RUN | 0.132361 | 0.341798 | 0.392852 | 0.001151 | 0.001235 | 0.001341 |
| access_m_test.test | RUN | 0.212026 | 0.805669 | 0.893380 | 0.001370 | 0.001544 | 0.001041 |
| access_m_fail1.test | COMPILE_FAIL | 0.019920 | 0.034902 | 0.056852 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019973 | 0.034970 | 0.058670 | — | — | — |
| access_q_test.test | RUN | 0.176340 | 0.421513 | 0.523064 | 0.001240 | 0.001307 | 0.001282 |
| access_q_fail.test | COMPILE_FAIL | 0.015258 | 0.027473 | 0.048539 | — | — | — |
| access_v_test.test | RUN | 0.173931 | 0.425593 | 0.523502 | 0.001215 | 0.001273 | 0.001155 |
| access_v_fail1.test | COMPILE_FAIL | 0.013722 | 0.024222 | 0.042096 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014571 | 0.025712 | 0.044545 | — | — | — |
| assign_test.test | RUN | 0.267916 | 0.695298 | 0.972752 | 0.001483 | 0.001487 | 0.001243 |
| to_string_test.test | RUN | 0.340135 | 1.177069 | 5.646697 | 0.001327 | 0.001293 | 0.001317 |
| cmp_vv_test.test | RUN | 0.218911 | 0.558560 | 0.643603 | 0.000913 | 0.001306 | 0.001276 |
| cross_test.test | RUN | 0.210351 | 0.502105 | 0.635105 | 0.001225 | 0.001378 | 0.001238 |
| div_eq_vs_test.test | RUN | 0.202628 | 0.469510 | 0.629704 | 0.001486 | 0.001296 | 0.001262 |
| div_vs_test.test | RUN | 0.217264 | 0.587216 | 0.660513 | 0.001171 | 0.001225 | 0.001160 |
| dot_vv_test.test | RUN | 0.206403 | 0.513239 | 0.622989 | 0.001353 | 0.001168 | 0.001335 |
| eq_vv_test.test | RUN | 0.219682 | 0.587889 | 0.699022 | 0.001227 | 0.001331 | 0.001318 |
| mag_v_test.test | RUN | 0.200683 | 0.478748 | 0.600474 | 0.001470 | 0.001306 | 0.001115 |
| mag_sqr_v_test.test | RUN | 0.200479 | 0.473325 | 0.573976 | 0.001208 | 0.001243 | 0.001124 |
| minus_v_test.test | RUN | 0.208395 | 0.560817 | 0.651942 | 0.001127 | 0.001363 | 0.001474 |
| minus_eq_vv_test.test | RUN | 0.206307 | 0.544146 | 0.634415 | 0.001192 | 0.001268 | 0.001111 |
| minus_vv_test.test | RUN | 0.214079 | 0.582399 | 0.642259 | 0.001504 | 0.001342 | 0.001133 |
| mul_eq_vs_test.test | RUN | 0.199686 | 0.472491 | 0.606434 | 0.001149 | 0.001184 | 0.001293 |
| mul_vs_test.test | RUN | 0.216183 | 0.590380 | 0.674011 | 0.001262 | 0.001418 | 0.001173 |
| mul_sv_test.test | RUN | 0.218872 | 0.590110 | 0.670532 | 0.001188 | 0.001314 | 0.001055 |
| mul_vm_test.test | RUN | 0.289502 | 1.046298 | 0.994438 | 0.001194 | 0.001256 | 0.001249 |
| normalize_v_test.test | RUN | 0.218334 | 0.715815 | 0.684262 | 0.001271 | 0.001332 | 0.001156 |
| plus_eq_vv_test.test | RUN | 0.207594 | 0.548158 | 0.634128 | 0.001216 | 0.001240 | 0.001336 |
| plus_vv_test.test | RUN | 0.215880 | 0.589248 | 0.673745 | 0.001252 | 0.001230 | 0.001182 |
| scalar_cast_v_test.test | RUN | 0.197073 | 0.434063 | 0.584476 | 0.001008 | 0.001250 | 0.001296 |
| vec_index_test.test | RUN | 0.175160 | 0.449288 | 0.513099 | 0.001052 | 0.001370 | 0.001305 |
| vec_register_test.test | RUN | 0.116076 | 0.393114 | 0.373741 | 0.001489 | 0.001468 | 0.001345 |
| cmp_mm_test.test | RUN | 0.358323 | 1.309580 | 1.376009 | 0.001312 | 0.001153 | 0.001174 |
| determinant_test.test | RUN | 0.237717 | 0.653736 | 0.726217 | 0.001197 | 0.001388 | 0.001351 |
| div_eq_ms_test.test | RUN | 0.239142 | 0.600318 | 0.841501 | 0.001252 | 0.001194 | 0.001376 |
| div_ms_test.test | RUN | 0.282955 | 0.978065 | 1.015455 | 0.001292 | 0.001282 | 0.001165 |
| eq_mm_test.test | RUN | 0.336709 | 1.190636 | 1.313619 | 0.001191 | 0.001329 | 0.001316 |
| minus_m_test.test | RUN | 0.282518 | 0.949207 | 0.975530 | 0.001274 | 0.001484 | 0.001193 |
| minus_eq_mm_test.test | RUN | 0.265057 | 0.887638 | 0.911792 | 0.001172 | 0.001368 | 0.001292 |
| minus_mm_test.test | RUN | 0.300314 | 1.122364 | 1.077539 | 0.001255 | 0.001492 | 0.001206 |
| mul_eq_mm_test.test | RUN | 0.247821 | 0.829001 | 0.811358 | 0.001404 | 0.001158 | 0.001268 |
| mul_eq_ms_test.test | RUN | 0.245172 | 0.605309 | 0.845951 | 0.001295 | 0.001233 | 0.001291 |
| mul_mm_test.test | RUN | 0.384632 | 1.860837 | 1.367334 | 0.001282 | 0.001423 | 0.001178 |
| mul_ms_test.test | RUN | 0.297083 | 0.975095 | 1.030167 | 0.001352 | 0.001415 | 0.001152 |
| mul_sm_test.test | RUN | 0.301347 | 0.972129 | 1.041788 | 0.001225 | 0.001172 | 0.001260 |
| mul_mv_test.test | RUN | 0.301851 | 1.036550 | 1.053518 | 0.001275 | 0.001218 | 0.001324 |
| inverse_m_test.test | RUN | 0.416178 | 1.930391 | 1.488236 | 0.001368 | 0.001323 | 0.001390 |
| plus_eq_mm_test.test | RUN | 0.272729 | 0.887777 | 0.913352 | 0.001322 | 0.001394 | 0.001219 |
| plus_mm_test.test | RUN | 0.299384 | 1.124656 | 1.068526 | 0.001318 | 0.001498 | 0.001276 |
| scalar_cast_m_test.test | RUN | 0.226172 | 0.490931 | 0.677551 | 0.001152 | 0.001259 | 0.001266 |
| mat_index_test.test | RUN | 0.183414 | 0.485223 | 0.577453 | 0.001378 | 0.001344 | 0.001192 |
| cmp_qq_test.test | RUN | 0.196246 | 0.444535 | 0.559086 | 0.001356 | 0.001314 | 0.001179 |
| conjugate_test.test | RUN | 0.197586 | 0.461087 | 0.567275 | 0.001242 | 0.001447 | 0.001121 |
| normalize_q_test.test | RUN | 0.199366 | 0.515138 | 0.597698 | 0.001257 | 0.001218 | 0.001314 |
| div_eq_qs_test.test | RUN | 0.194212 | 0.428349 | 0.564707 | 0.001329 | 0.001266 | 0.001155 |
| div_qs_test.test | RUN | 0.198369 | 0.462561 | 0.563261 | 0.001346 | 0.001430 | 0.001184 |
| dot_qq_test.test | RUN | 0.197137 | 0.451485 | 0.581551 | 0.001252 | 0.001465 | 0.001266 |
| eq_qq_test.test | RUN | 0.198595 | 0.475998 | 0.579292 | 0.001242 | 0.001353 | 0.001236 |
| inverse_q_test.test | RUN | 0.239428 | 0.619216 | 0.719433 | 0.001579 | 0.001221 | 0.001210 |
| mag_q_test.test | RUN | 0.197588 | 0.450010 | 0.566291 | 0.001231 | 0.001189 | 0.001166 |
| mag_sqr_q_test.test | RUN | 0.196547 | 0.460352 | 0.563852 | 0.001465 | 0.001301 | 0.001314 |
| minus_q_test.test | RUN | 0.197799 | 0.458161 | 0.570402 | 0.001165 | 0.001328 | 0.001328 |
| minus_eq_qq_test.test | RUN | 0.195437 | 0.458879 | 0.577141 | 0.001113 | 0.001192 | 0.001223 |
| minus_qq_test.test | RUN | 0.201948 | 0.471772 | 0.579606 | 0.001306 | 0.001350 | 0.001376 |
| mul_eq_qs_test.test | RUN | 0.193441 | 0.431919 | 0.574259 | 0.001474 | 0.001326 | 0.001490 |
| mul_qs_test.test | RUN | 0.195436 | 0.458097 | 0.582633 | 0.001253 | 0.001397 | 0.001324 |
| mul_qv_test.test | RUN | 0.242835 | 0.621444 | 0.765469 | 0.001053 | 0.001383 | 0.001242 |
| mul_qq_test.test | RUN | 0.239771 | 0.650605 | 0.737885 | 0.001222 | 0.001343 | 0.001248 |
| mul_eq_qq_test.test | RUN | 0.232266 | 0.636442 | 0.727877 | 0.001232 | 0.001329 | 0.001021 |
| plus_eq_qq_test.test | RUN | 0.193158 | 0.461276 | 0.574208 | 0.001215 | 0.001280 | 0.001170 |
| plus_qq_test.test | RUN | 0.203089 | 0.471995 | 0.577348 | 0.001355 | 0.001263 | 0.001104 |
| scalar_cast_q_test.test | RUN | 0.196975 | 0.436996 | 0.562059 | 0.001316 | 0.001460 | 0.001246 |
| slerp_test.test | RUN | 0.212029 | 0.911621 | 0.695343 | 0.015076 | 0.012962 | 0.013335 |
| convert_to_test.test | RUN | 0.294137 | 0.819419 | 1.071949 | 0.001221 | 0.001282 | 0.001321 |
| rot_mat_test.test | RUN | 0.486809 | 3.798340 | 3.391548 | 0.031696 | 0.033536 | 0.033756 |
| rot_quat_test.test | RUN | 0.243141 | 0.764834 | 0.753883 | 0.001320 | 0.001456 | 0.001268 |
| rotx_mat_test.test | RUN | 0.264670 | 1.006433 | 0.991087 | 0.001207 | 0.001404 | 0.001497 |
| rotx_quat_test.test | RUN | 0.239646 | 0.630997 | 0.713895 | 0.001204 | 0.001344 | 0.001280 |
| roty_mat_test.test | RUN | 0.265683 | 0.987305 | 0.955396 | 0.001278 | 0.001344 | 0.001278 |
| roty_quat_test.test | RUN | 0.236146 | 0.641575 | 0.724100 | 0.001494 | 0.001361 | 0.001337 |
| rotz_mat_test.test | RUN | 0.275877 | 1.138131 | 1.068946 | 0.001330 | 0.001284 | 0.001355 |
| rotz_quat_test.test | RUN | 0.234103 | 0.628332 | 0.692132 | 0.001154 | 0.001340 | 0.001383 |
| zero_vec_test.test | RUN | 0.202362 | 0.548058 | 0.607603 | 0.001442 | 0.001280 | 0.001218 |
| zero_mat_test.test | RUN | 0.246625 | 0.900751 | 0.881948 | 0.001333 | 0.001292 | 0.001268 |
| zero_quat_test.test | RUN | 0.191741 | 0.454114 | 0.554341 | 0.001273 | 0.001377 | 0.001438 |
| identity_mat_test.test | RUN | 0.232809 | 0.666324 | 0.746127 | 0.001170 | 0.001414 | 0.001328 |
| identity_quat_test.test | RUN | 0.194018 | 0.442837 | 0.572407 | 0.001396 | 0.001458 | 0.001133 |
| col_test.test | RUN | 0.381193 | 1.439026 | 1.634877 | 0.001523 | 0.001266 | 0.001313 |
| col_mat_test.test | RUN | 0.248782 | 0.632534 | 0.765256 | 0.001360 | 0.001255 | 0.001240 |
| neg_col_test.test | RUN | 0.276687 | 0.897578 | 0.984492 | 0.001441 | 0.001504 | 0.001497 |
| neg_row_test.test | RUN | 0.285844 | 0.903695 | 0.979052 | 0.001462 | 0.001503 | 0.001181 |
| del_col_test.test | RUN | 0.298997 | 0.998531 | 1.032066 | 0.001397 | 0.001343 | 0.001265 |
| del_row_test.test | RUN | 0.290444 | 0.991288 | 1.021051 | 0.001287 | 0.001339 | 0.001237 |
| del_row_col_test.test | RUN | 0.414706 | 1.846270 | 1.905999 | 0.001375 | 0.001516 | 0.001289 |
| swap_cols_test.test | RUN | 0.508564 | 2.460991 | 2.327396 | 0.001321 | 0.001362 | 0.001353 |
| swap_rows_test.test | RUN | 0.544882 | 2.588929 | 2.318441 | 0.001214 | 0.001521 | 0.001394 |
| diag_test.test | RUN | 0.254858 | 0.655826 | 0.870118 | 0.001238 | 0.001445 | 0.001422 |
| diag_mat_test.test | RUN | 0.257206 | 0.663183 | 0.788508 | 0.001403 | 0.001263 | 0.001236 |
| row_test.test | RUN | 0.384011 | 1.426915 | 1.631102 | 0.001249 | 0.001280 | 0.001342 |
| row_mat_test.test | RUN | 0.252341 | 0.608340 | 0.770769 | 0.001486 | 0.001378 | 0.001327 |
| transpose_test.test | RUN | 0.294610 | 0.971867 | 1.033630 | 0.001209 | 0.001427 | 0.001304 |
| translation_test.test | RUN | 0.227846 | 0.606430 | 0.771752 | 0.001380 | 0.001502 | 0.001121 |
| translation_mat_test.test | RUN | 0.259166 | 0.610440 | 0.830417 | 0.001585 | 0.001244 | 0.001306 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.086174 | 0.172569 | 0.227804 | — | — | — |
| swizzle2_test2.test | RUN | 0.103958 | 0.264910 | 0.320613 | 0.001224 | 0.001384 | 0.001164 |
| swizzle2_test3.test | RUN | 0.105804 | 0.259701 | 0.318878 | 0.001227 | 0.001383 | 0.001346 |
| swizzle2_test4.test | RUN | 0.106295 | 0.260516 | 0.317493 | 0.001070 | 0.001361 | 0.001250 |
| swizzle2_test.test | RUN | 0.333459 | 0.721832 | 0.997806 | 0.001281 | 0.001287 | 0.001190 |
| swizzle3_test2.test | RUN | 0.118708 | 0.277456 | 0.346555 | 0.001168 | 0.001436 | 0.001284 |
| swizzle3_test3.test | RUN | 0.119089 | 0.278502 | 0.349979 | 0.001349 | 0.001190 | 0.001319 |
| swizzle3_test4.test | RUN | 0.120984 | 0.274726 | 0.348458 | 0.001281 | 0.001380 | 0.001053 |
| swizzle3_test.test | RUN | 0.324341 | 0.723451 | 0.998796 | 0.001210 | 0.001197 | 0.001244 |
| swizzle4_test2.test | RUN | 0.192531 | 0.384694 | 0.566202 | 0.001292 | 0.001293 | 0.001198 |
| swizzle4_test3.test | RUN | 0.193193 | 0.407231 | 0.560047 | 0.001200 | 0.001607 | 0.001140 |
| swizzle4_test4.test | RUN | 0.197517 | 0.385503 | 0.565282 | 0.001146 | 0.001384 | 0.001244 |
| swizzle4_test.test | RUN | 0.329546 | 0.795635 | 1.037566 | 0.001199 | 0.001491 | 0.001375 |
| deduce_scalar_test.test | COMPILE | 0.017003 | 0.037984 | 0.053492 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.130694 | 0.306323 | 0.376996 | 0.001317 | 0.001218 | 0.001349 |
| deduce_scalar_mv_test.test | RUN | 0.149631 | 0.348678 | 0.440994 | 0.001209 | 0.001190 | 0.001239 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014085 | 0.024711 | 0.043695 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014448 | 0.033943 | 0.049717 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.016034 | 0.032282 | 0.048136 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015200 | 0.032395 | 0.047383 | — | — | — |
| interop_test.test | RUN | 0.146664 | 0.384595 | 0.640368 | 0.000437 | 0.000435 | 0.001243 |
| transform_test.test | RUN | 0.315850 | 0.646780 | 0.826820 | 0.000968 | 0.000932 | 0.000927 |
| projection_test.test | RUN | 0.229227 | 0.493719 | 0.603110 | 0.000962 | 0.000902 | 0.000923 |
| scalar_traits_test.test | COMPILE | 0.016049 | 0.035275 | 0.050804 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.980× | 0.975×, 0.985× | 1.003× |
| clang | 1.021× | 1.021×, 1.021× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000804s | 0.000811s | 0.000814s | byte equality observed |
| access_q_test.test | 10 | 0.000807s | 0.000840s | 0.000799s | byte equality observed |
| access_v_test.test | 10 | 0.000815s | 0.000818s | 0.000815s | byte equality observed |
| assign_test.test | 10 | 0.000812s | 0.000798s | 0.000813s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000851s | 0.000781s | 0.000836s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000841s | 0.000797s | 0.000854s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000813s | 0.000808s | 0.000825s | byte equality observed |
| col_mat_test.test | 10 | 0.000814s | 0.000815s | 0.000821s | byte equality observed |
| col_test.test | 10 | 0.000819s | 0.000838s | 0.000856s | byte equality observed |
| conjugate_test.test | 10 | 0.000838s | 0.000805s | 0.000871s | byte equality observed |
| convert_to_test.test | 10 | 0.000811s | 0.000797s | 0.000805s | byte equality observed |
| cross_test.test | 10 | 0.000829s | 0.000779s | 0.000824s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000829s | 0.000790s | 0.000820s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000839s | 0.000784s | 0.000792s | byte equality observed |
| del_col_test.test | 10 | 0.000825s | 0.000840s | 0.000821s | byte equality observed |
| del_row_col_test.test | 10 | 0.000821s | 0.000853s | 0.000816s | byte equality observed |
| del_row_test.test | 10 | 0.000831s | 0.000855s | 0.000828s | byte equality observed |
| determinant_test.test | 10 | 0.000824s | 0.000844s | 0.000834s | byte equality observed |
| diag_mat_test.test | 10 | 0.000821s | 0.000824s | 0.000812s | byte equality observed |
| diag_test.test | 10 | 0.000807s | 0.000796s | 0.000816s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000816s | 0.000804s | 0.000795s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000835s | 0.000828s | 0.000814s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000801s | 0.000820s | 0.000777s | byte equality observed |
| div_ms_test.test | 10 | 0.000810s | 0.000823s | 0.000799s | byte equality observed |
| div_qs_test.test | 10 | 0.000840s | 0.000817s | 0.000819s | byte equality observed |
| div_vs_test.test | 10 | 0.000839s | 0.000805s | 0.000823s | byte equality observed |
| dot_qq_test.test | 10 | 0.000844s | 0.000798s | 0.000807s | byte equality observed |
| dot_vv_test.test | 10 | 0.000830s | 0.000820s | 0.000808s | byte equality observed |
| eq_mm_test.test | 10 | 0.000824s | 0.000852s | 0.000852s | byte equality observed |
| eq_qq_test.test | 10 | 0.000809s | 0.000830s | 0.000829s | byte equality observed |
| eq_vv_test.test | 10 | 0.000810s | 0.000815s | 0.000818s | byte equality observed |
| identity_mat_test.test | 10 | 0.000807s | 0.000800s | 0.000836s | byte equality observed |
| identity_quat_test.test | 10 | 0.000813s | 0.000792s | 0.000799s | byte equality observed |
| interop_test.test | 10 | 0.000374s | 0.000370s | 0.000809s | byte equality observed |
| inverse_m_test.test | 10 | 0.000876s | 0.000843s | 0.000844s | byte equality observed |
| inverse_q_test.test | 10 | 0.000804s | 0.000814s | 0.000829s | byte equality observed |
| mag_q_test.test | 10 | 0.000823s | 0.000798s | 0.000809s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000823s | 0.000806s | 0.000807s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000835s | 0.000826s | 0.000809s | byte equality observed |
| mag_v_test.test | 10 | 0.000851s | 0.000807s | 0.000816s | byte equality observed |
| mat_index_test.test | 10 | 0.000823s | 0.000826s | 0.000822s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000816s | 0.000814s | 0.000845s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000811s | 0.000787s | 0.000813s | byte equality observed |
| math_test.test | 10 | 0.001219s | 0.001172s | 0.001064s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000796s | 0.000816s | 0.000794s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000796s | 0.000841s | 0.000784s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000818s | 0.000848s | 0.000813s | byte equality observed |
| minus_m_test.test | 10 | 0.000827s | 0.000837s | 0.000842s | byte equality observed |
| minus_mm_test.test | 10 | 0.000846s | 0.000823s | 0.000819s | byte equality observed |
| minus_q_test.test | 10 | 0.000823s | 0.000802s | 0.000804s | byte equality observed |
| minus_qq_test.test | 10 | 0.000814s | 0.000815s | 0.000803s | byte equality observed |
| minus_v_test.test | 10 | 0.000822s | 0.000816s | 0.000797s | byte equality observed |
| minus_vv_test.test | 10 | 0.000796s | 0.000812s | 0.000821s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000813s | 0.000779s | 0.000852s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000819s | 0.000781s | 0.000819s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000829s | 0.000808s | 0.000823s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000813s | 0.000825s | 0.000813s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000811s | 0.000823s | 0.000823s | byte equality observed |
| mul_mm_test.test | 10 | 0.000827s | 0.000787s | 0.000802s | byte equality observed |
| mul_ms_test.test | 10 | 0.000834s | 0.000805s | 0.000807s | byte equality observed |
| mul_mv_test.test | 10 | 0.000809s | 0.000821s | 0.000840s | byte equality observed |
| mul_qq_test.test | 10 | 0.000830s | 0.000824s | 0.000826s | byte equality observed |
| mul_qs_test.test | 10 | 0.000820s | 0.000824s | 0.000814s | byte equality observed |
| mul_qv_test.test | 10 | 0.000816s | 0.000830s | 0.000814s | byte equality observed |
| mul_sm_test.test | 10 | 0.000818s | 0.000821s | 0.000794s | byte equality observed |
| mul_sv_test.test | 10 | 0.000808s | 0.000798s | 0.000801s | byte equality observed |
| mul_vm_test.test | 10 | 0.000826s | 0.000807s | 0.000783s | byte equality observed |
| mul_vs_test.test | 10 | 0.000802s | 0.000777s | 0.000803s | byte equality observed |
| neg_col_test.test | 10 | 0.000821s | 0.000808s | 0.000797s | byte equality observed |
| neg_row_test.test | 10 | 0.000804s | 0.000828s | 0.000826s | byte equality observed |
| normalize_q_test.test | 10 | 0.000813s | 0.000827s | 0.000838s | byte equality observed |
| normalize_v_test.test | 10 | 0.000807s | 0.000788s | 0.000814s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000817s | 0.000794s | 0.000799s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000816s | 0.000800s | 0.000801s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000815s | 0.000820s | 0.000805s | byte equality observed |
| plus_mm_test.test | 10 | 0.000829s | 0.000809s | 0.000836s | byte equality observed |
| plus_qq_test.test | 10 | 0.000814s | 0.000791s | 0.000828s | byte equality observed |
| plus_vv_test.test | 10 | 0.000810s | 0.000788s | 0.000821s | byte equality observed |
| projection_test.test | 10 | 0.000834s | 0.000784s | 0.000806s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000806s | 0.000788s | 0.000780s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000795s | 0.000773s | 0.000776s | byte equality observed |
| rot_mat_test.test | 1 | 0.021996s | 0.021569s | 0.026582s | byte equality observed |
| rot_quat_test.test | 10 | 0.000758s | 0.000763s | 0.000770s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000795s | 0.000758s | 0.000774s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000820s | 0.000791s | 0.000816s | byte equality observed |
| roty_mat_test.test | 10 | 0.000860s | 0.000808s | 0.000862s | byte equality observed |
| roty_quat_test.test | 10 | 0.000818s | 0.000818s | 0.000845s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000839s | 0.000841s | 0.000840s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000818s | 0.000815s | 0.000810s | byte equality observed |
| row_mat_test.test | 10 | 0.000800s | 0.000787s | 0.000795s | byte equality observed |
| row_test.test | 10 | 0.000816s | 0.000773s | 0.000789s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000812s | 0.000811s | 0.000830s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000807s | 0.000823s | 0.000774s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000785s | 0.000797s | 0.000794s | byte equality observed |
| slerp_test.test | 2 | 0.011043s | 0.009326s | 0.009990s | byte equality observed |
| swap_cols_test.test | 10 | 0.000749s | 0.000749s | 0.000750s | byte equality observed |
| swap_rows_test.test | 10 | 0.000746s | 0.000754s | 0.000770s | byte equality observed |
| swizzle2_test.test | 10 | 0.000811s | 0.000836s | 0.000829s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000835s | 0.000798s | 0.000818s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000821s | 0.000805s | 0.000847s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000825s | 0.000797s | 0.000838s | byte equality observed |
| swizzle3_test.test | 10 | 0.000816s | 0.000816s | 0.000812s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000819s | 0.000840s | 0.000803s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000820s | 0.000826s | 0.000790s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000796s | 0.000799s | 0.000799s | byte equality observed |
| swizzle4_test.test | 10 | 0.000824s | 0.000790s | 0.000835s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000810s | 0.000794s | 0.000845s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000837s | 0.000786s | 0.000830s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000825s | 0.000777s | 0.000813s | byte equality observed |
| to_string_test.test | 10 | 0.000847s | 0.000819s | 0.000844s | byte equality observed |
| transform_test.test | 10 | 0.000844s | 0.000796s | 0.000819s | byte equality observed |
| translation_mat_test.test | 10 | 0.000815s | 0.000824s | 0.000821s | byte equality observed |
| translation_test.test | 10 | 0.000816s | 0.000826s | 0.000803s | byte equality observed |
| transpose_test.test | 10 | 0.000812s | 0.000829s | 0.000804s | byte equality observed |
| vec_index_test.test | 10 | 0.000825s | 0.000816s | 0.000807s | byte equality observed |
| vec_register_test.test | 10 | 0.000835s | 0.000828s | 0.000806s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000822s | 0.000806s | 0.000777s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000817s | 0.000844s | 0.000800s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000823s | 0.000827s | 0.000816s | byte equality observed |
| zero_mat_test.test | 10 | 0.000814s | 0.000803s | 0.000832s | byte equality observed |
| zero_quat_test.test | 10 | 0.000818s | 0.000779s | 0.000830s | byte equality observed |
| zero_vec_test.test | 10 | 0.000797s | 0.000802s | 0.000839s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
