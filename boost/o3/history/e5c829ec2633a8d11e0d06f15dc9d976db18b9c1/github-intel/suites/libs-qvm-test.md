# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.194249 | 0.564712 | 0.581949 | 0.001628 | 0.001755 | 0.001491 |
| mat_traits_array_test.test | RUN | 0.152589 | 0.571244 | 0.450659 | 0.001265 | 0.001254 | 0.001177 |
| mat_traits_std_array_test.test | RUN | 0.151740 | 0.429937 | 0.461195 | 0.001269 | 0.001186 | 0.001088 |
| vec_traits_array_test.test | RUN | 0.131710 | 0.432889 | 0.389064 | 0.001217 | 0.001335 | 0.001081 |
| vec_traits_gnuc_test.test | RUN | 0.244213 | 0.518796 | 0.743627 | 0.001309 | 0.001154 | 0.001137 |
| vec_traits_std_array_test.test | RUN | 0.128276 | 0.334413 | 0.394237 | 0.001207 | 0.001368 | 0.000884 |
| quat_traits_array_test.test | RUN | 0.126602 | 0.458167 | 0.380327 | 0.001111 | 0.001099 | 0.001173 |
| quat_traits_std_array_test.test | RUN | 0.126238 | 0.343175 | 0.377564 | 0.001203 | 0.001229 | 0.001071 |
| access_m_test.test | RUN | 0.209048 | 0.814603 | 0.853648 | 0.001129 | 0.001466 | 0.001065 |
| access_m_fail1.test | COMPILE_FAIL | 0.019866 | 0.034126 | 0.052631 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019436 | 0.032925 | 0.057675 | — | — | — |
| access_q_test.test | RUN | 0.175108 | 0.418320 | 0.519261 | 0.001141 | 0.001645 | 0.001187 |
| access_q_fail.test | COMPILE_FAIL | 0.014815 | 0.028472 | 0.046219 | — | — | — |
| access_v_test.test | RUN | 0.175271 | 0.430398 | 0.507694 | 0.001115 | 0.001242 | 0.001131 |
| access_v_fail1.test | COMPILE_FAIL | 0.012985 | 0.026040 | 0.041268 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013711 | 0.026249 | 0.043298 | — | — | — |
| assign_test.test | RUN | 0.262256 | 0.686337 | 0.922286 | 0.001323 | 0.001391 | 0.001236 |
| to_string_test.test | RUN | 0.317992 | 1.164336 | 5.457749 | 0.001131 | 0.001333 | 0.001275 |
| cmp_vv_test.test | RUN | 0.215072 | 0.554565 | 0.626314 | 0.001330 | 0.001286 | 0.001073 |
| cross_test.test | RUN | 0.208770 | 0.500761 | 0.613457 | 0.001171 | 0.001348 | 0.001168 |
| div_eq_vs_test.test | RUN | 0.199861 | 0.466797 | 0.610224 | 0.001243 | 0.001373 | 0.001141 |
| div_vs_test.test | RUN | 0.211313 | 0.587494 | 0.659746 | 0.001106 | 0.001269 | 0.001083 |
| dot_vv_test.test | RUN | 0.200166 | 0.522669 | 0.599472 | 0.001353 | 0.001150 | 0.001173 |
| eq_vv_test.test | RUN | 0.221312 | 0.585605 | 0.648918 | 0.001151 | 0.001327 | 0.001210 |
| mag_v_test.test | RUN | 0.196303 | 0.476312 | 0.582231 | 0.001080 | 0.001325 | 0.001226 |
| mag_sqr_v_test.test | RUN | 0.198253 | 0.481570 | 0.580322 | 0.001305 | 0.001389 | 0.001071 |
| minus_v_test.test | RUN | 0.205875 | 0.555458 | 0.609299 | 0.001066 | 0.001341 | 0.001236 |
| minus_eq_vv_test.test | RUN | 0.199294 | 0.538351 | 0.623502 | 0.001033 | 0.001452 | 0.000989 |
| minus_vv_test.test | RUN | 0.207346 | 0.584624 | 0.657326 | 0.001027 | 0.001330 | 0.001023 |
| mul_eq_vs_test.test | RUN | 0.199357 | 0.473422 | 0.586440 | 0.001323 | 0.001434 | 0.001247 |
| mul_vs_test.test | RUN | 0.205715 | 0.586752 | 0.663377 | 0.001097 | 0.001329 | 0.001057 |
| mul_sv_test.test | RUN | 0.209674 | 0.581958 | 0.662015 | 0.001114 | 0.001389 | 0.001058 |
| mul_vm_test.test | RUN | 0.290379 | 1.033442 | 0.959527 | 0.001170 | 0.001281 | 0.001069 |
| normalize_v_test.test | RUN | 0.211615 | 0.718767 | 0.672489 | 0.001024 | 0.001231 | 0.001254 |
| plus_eq_vv_test.test | RUN | 0.199206 | 0.535066 | 0.621319 | 0.001134 | 0.001256 | 0.001047 |
| plus_vv_test.test | RUN | 0.208892 | 0.582975 | 0.654091 | 0.001079 | 0.001432 | 0.000970 |
| scalar_cast_v_test.test | RUN | 0.194703 | 0.435394 | 0.569712 | 0.001145 | 0.001259 | 0.001031 |
| vec_index_test.test | RUN | 0.169499 | 0.444888 | 0.490189 | 0.001238 | 0.001222 | 0.001129 |
| vec_register_test.test | RUN | 0.108947 | 0.396014 | 0.363275 | 0.001290 | 0.001281 | 0.001151 |
| cmp_mm_test.test | RUN | 0.350253 | 1.300268 | 1.326964 | 0.001187 | 0.001252 | 0.001046 |
| determinant_test.test | RUN | 0.232105 | 0.659580 | 0.722184 | 0.001294 | 0.001358 | 0.001071 |
| div_eq_ms_test.test | RUN | 0.234394 | 0.600219 | 0.819837 | 0.001249 | 0.001275 | 0.001177 |
| div_ms_test.test | RUN | 0.274342 | 0.963158 | 0.987147 | 0.001174 | 0.001383 | 0.001305 |
| eq_mm_test.test | RUN | 0.328448 | 1.199787 | 1.269759 | 0.001246 | 0.001325 | 0.001196 |
| minus_m_test.test | RUN | 0.268107 | 0.950585 | 0.962722 | 0.001179 | 0.001316 | 0.001161 |
| minus_eq_mm_test.test | RUN | 0.265036 | 0.878645 | 0.891634 | 0.001162 | 0.001423 | 0.001100 |
| minus_mm_test.test | RUN | 0.291669 | 1.135084 | 1.039009 | 0.001212 | 0.001304 | 0.001159 |
| mul_eq_mm_test.test | RUN | 0.241608 | 0.829899 | 0.793648 | 0.001264 | 0.001164 | 0.001223 |
| mul_eq_ms_test.test | RUN | 0.239756 | 0.593036 | 0.822428 | 0.001160 | 0.001441 | 0.001152 |
| mul_mm_test.test | RUN | 0.344232 | 1.860509 | 1.304318 | 0.001138 | 0.001378 | 0.001109 |
| mul_ms_test.test | RUN | 0.281900 | 0.988679 | 1.009437 | 0.001133 | 0.001521 | 0.001019 |
| mul_sm_test.test | RUN | 0.281540 | 0.979768 | 1.019779 | 0.001174 | 0.001521 | 0.001105 |
| mul_mv_test.test | RUN | 0.295094 | 1.043284 | 1.023425 | 0.001180 | 0.001388 | 0.001148 |
| inverse_m_test.test | RUN | 0.385851 | 1.944133 | 1.425837 | 0.001255 | 0.001195 | 0.001137 |
| plus_eq_mm_test.test | RUN | 0.262677 | 0.908395 | 0.894160 | 0.001285 | 0.001484 | 0.001155 |
| plus_mm_test.test | RUN | 0.285621 | 1.137322 | 1.059020 | 0.001168 | 0.001412 | 0.001175 |
| scalar_cast_m_test.test | RUN | 0.218351 | 0.503676 | 0.664377 | 0.001276 | 0.001400 | 0.001170 |
| mat_index_test.test | RUN | 0.171819 | 0.482373 | 0.564905 | 0.001149 | 0.001443 | 0.001134 |
| cmp_qq_test.test | RUN | 0.183917 | 0.451542 | 0.546530 | 0.001258 | 0.001465 | 0.001123 |
| conjugate_test.test | RUN | 0.191747 | 0.463440 | 0.546226 | 0.001402 | 0.001412 | 0.001104 |
| normalize_q_test.test | RUN | 0.199371 | 0.513960 | 0.583631 | 0.001246 | 0.001324 | 0.001107 |
| div_eq_qs_test.test | RUN | 0.194854 | 0.439076 | 0.555503 | 0.001184 | 0.001257 | 0.001167 |
| div_qs_test.test | RUN | 0.200137 | 0.467369 | 0.564482 | 0.001303 | 0.001351 | 0.001120 |
| dot_qq_test.test | RUN | 0.195633 | 0.451063 | 0.569196 | 0.001219 | 0.001476 | 0.001220 |
| eq_qq_test.test | RUN | 0.205531 | 0.473450 | 0.572265 | 0.001285 | 0.001459 | 0.001254 |
| inverse_q_test.test | RUN | 0.243200 | 0.621291 | 0.719304 | 0.001212 | 0.001380 | 0.000884 |
| mag_q_test.test | RUN | 0.198557 | 0.458185 | 0.554589 | 0.001248 | 0.001281 | 0.001095 |
| mag_sqr_q_test.test | RUN | 0.195671 | 0.458227 | 0.549633 | 0.001278 | 0.001534 | 0.001054 |
| minus_q_test.test | RUN | 0.194621 | 0.460920 | 0.562167 | 0.001287 | 0.001566 | 0.001093 |
| minus_eq_qq_test.test | RUN | 0.189905 | 0.458701 | 0.549984 | 0.001179 | 0.001487 | 0.001107 |
| minus_qq_test.test | RUN | 0.196450 | 0.478826 | 0.558670 | 0.001241 | 0.001490 | 0.001049 |
| mul_eq_qs_test.test | RUN | 0.193553 | 0.443897 | 0.540555 | 0.001227 | 0.001528 | 0.001114 |
| mul_qs_test.test | RUN | 0.194783 | 0.466396 | 0.563053 | 0.001307 | 0.001426 | 0.001093 |
| mul_qv_test.test | RUN | 0.241067 | 0.626709 | 0.720452 | 0.000893 | 0.001397 | 0.001207 |
| mul_qq_test.test | RUN | 0.235443 | 0.644632 | 0.714387 | 0.001211 | 0.001276 | 0.000861 |
| mul_eq_qq_test.test | RUN | 0.229034 | 0.644591 | 0.694761 | 0.001408 | 0.001388 | 0.001095 |
| plus_eq_qq_test.test | RUN | 0.191624 | 0.464922 | 0.566095 | 0.001087 | 0.001524 | 0.001120 |
| plus_qq_test.test | RUN | 0.196022 | 0.469063 | 0.567733 | 0.001254 | 0.001319 | 0.001193 |
| scalar_cast_q_test.test | RUN | 0.196929 | 0.432518 | 0.554287 | 0.001140 | 0.001383 | 0.001142 |
| slerp_test.test | RUN | 0.210646 | 0.909518 | 0.665936 | 0.015036 | 0.013015 | 0.013033 |
| convert_to_test.test | RUN | 0.286284 | 0.829888 | 1.058533 | 0.001206 | 0.001298 | 0.001167 |
| rot_mat_test.test | RUN | 0.469466 | 3.825976 | 3.252061 | 0.032708 | 0.032640 | 0.034895 |
| rot_quat_test.test | RUN | 0.244438 | 0.767773 | 0.737014 | 0.001373 | 0.001610 | 0.001223 |
| rotx_mat_test.test | RUN | 0.270284 | 0.989264 | 0.954058 | 0.001244 | 0.001426 | 0.001285 |
| rotx_quat_test.test | RUN | 0.233059 | 0.645792 | 0.692526 | 0.001217 | 0.001488 | 0.001180 |
| roty_mat_test.test | RUN | 0.273792 | 1.013332 | 0.981456 | 0.001320 | 0.001276 | 0.001268 |
| roty_quat_test.test | RUN | 0.233763 | 0.653639 | 0.694016 | 0.001255 | 0.001344 | 0.001160 |
| rotz_mat_test.test | RUN | 0.283352 | 1.112918 | 0.952188 | 0.001182 | 0.001480 | 0.001199 |
| rotz_quat_test.test | RUN | 0.235119 | 0.645987 | 0.699506 | 0.001204 | 0.001606 | 0.001096 |
| zero_vec_test.test | RUN | 0.201406 | 0.567465 | 0.602987 | 0.001336 | 0.001212 | 0.001123 |
| zero_mat_test.test | RUN | 0.251055 | 0.931069 | 0.801571 | 0.001161 | 0.001512 | 0.001118 |
| zero_quat_test.test | RUN | 0.189579 | 0.454563 | 0.557034 | 0.001202 | 0.001273 | 0.001124 |
| identity_mat_test.test | RUN | 0.226044 | 0.672975 | 0.719104 | 0.000985 | 0.001238 | 0.001289 |
| identity_quat_test.test | RUN | 0.195223 | 0.454554 | 0.544998 | 0.001306 | 0.001432 | 0.001188 |
| col_test.test | RUN | 0.369993 | 1.441966 | 1.602546 | 0.001151 | 0.001347 | 0.001241 |
| col_mat_test.test | RUN | 0.243447 | 0.638566 | 0.750310 | 0.001286 | 0.001405 | 0.001221 |
| neg_col_test.test | RUN | 0.275069 | 0.905631 | 0.969847 | 0.001205 | 0.001551 | 0.001204 |
| neg_row_test.test | RUN | 0.277459 | 0.914310 | 0.961998 | 0.001258 | 0.001814 | 0.001150 |
| del_col_test.test | RUN | 0.290955 | 1.017045 | 1.004599 | 0.001306 | 0.001454 | 0.001170 |
| del_row_test.test | RUN | 0.285927 | 0.972827 | 1.002429 | 0.001300 | 0.001488 | 0.001260 |
| del_row_col_test.test | RUN | 0.414338 | 1.831375 | 1.824566 | 0.001311 | 0.001431 | 0.001142 |
| swap_cols_test.test | RUN | 0.503555 | 2.486095 | 2.262289 | 0.001417 | 0.001572 | 0.001218 |
| swap_rows_test.test | RUN | 0.565073 | 2.599522 | 2.301174 | 0.001308 | 0.001318 | 0.001194 |
| diag_test.test | RUN | 0.252275 | 0.669142 | 0.882099 | 0.001222 | 0.001347 | 0.001196 |
| diag_mat_test.test | RUN | 0.253607 | 0.646499 | 0.751313 | 0.001343 | 0.001259 | 0.001225 |
| row_test.test | RUN | 0.368463 | 1.425764 | 1.601196 | 0.001141 | 0.001519 | 0.001126 |
| row_mat_test.test | RUN | 0.243710 | 0.613441 | 0.747187 | 0.001198 | 0.001315 | 0.001216 |
| transpose_test.test | RUN | 0.286750 | 0.963800 | 1.011899 | 0.001172 | 0.001219 | 0.001102 |
| translation_test.test | RUN | 0.233457 | 0.610499 | 0.762117 | 0.001103 | 0.001386 | 0.001116 |
| translation_mat_test.test | RUN | 0.250951 | 0.611614 | 0.815233 | 0.001154 | 0.001420 | 0.001090 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.082664 | 0.169352 | 0.216073 | — | — | — |
| swizzle2_test2.test | RUN | 0.105953 | 0.262577 | 0.307713 | 0.001158 | 0.001252 | 0.001089 |
| swizzle2_test3.test | RUN | 0.102671 | 0.261204 | 0.309461 | 0.001218 | 0.001264 | 0.001059 |
| swizzle2_test4.test | RUN | 0.103488 | 0.264581 | 0.305436 | 0.001016 | 0.001393 | 0.001070 |
| swizzle2_test.test | RUN | 0.331664 | 0.713619 | 0.968140 | 0.001227 | 0.001322 | 0.001173 |
| swizzle3_test2.test | RUN | 0.115778 | 0.279491 | 0.340986 | 0.001141 | 0.001438 | 0.001202 |
| swizzle3_test3.test | RUN | 0.116749 | 0.281422 | 0.341077 | 0.001303 | 0.001266 | 0.001152 |
| swizzle3_test4.test | RUN | 0.115509 | 0.277551 | 0.339030 | 0.000976 | 0.001362 | 0.001044 |
| swizzle3_test.test | RUN | 0.324137 | 0.727109 | 0.997172 | 0.001128 | 0.001257 | 0.001248 |
| swizzle4_test2.test | RUN | 0.196874 | 0.395691 | 0.543779 | 0.001357 | 0.001313 | 0.001090 |
| swizzle4_test3.test | RUN | 0.195584 | 0.395240 | 0.565753 | 0.001263 | 0.001248 | 0.001128 |
| swizzle4_test4.test | RUN | 0.191560 | 0.393783 | 0.523314 | 0.001194 | 0.001286 | 0.001081 |
| swizzle4_test.test | RUN | 0.338239 | 0.804131 | 1.007474 | 0.001138 | 0.001362 | 0.001138 |
| deduce_scalar_test.test | COMPILE | 0.016518 | 0.039580 | 0.052876 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.128151 | 0.308510 | 0.358654 | 0.001429 | 0.001455 | 0.001048 |
| deduce_scalar_mv_test.test | RUN | 0.152233 | 0.339177 | 0.445038 | 0.001355 | 0.001178 | 0.001137 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013419 | 0.024266 | 0.040308 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014241 | 0.034931 | 0.045592 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.014360 | 0.033970 | 0.047450 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.014730 | 0.032907 | 0.044232 | — | — | — |
| interop_test.test | RUN | 0.152942 | 0.449623 | 0.623165 | 0.000368 | 0.000535 | 0.000836 |
| transform_test.test | RUN | 0.302761 | 0.643172 | 0.880987 | 0.000866 | 0.000980 | 0.000797 |
| projection_test.test | RUN | 0.210169 | 0.458773 | 0.507658 | 0.000934 | 0.001005 | 0.000895 |
| scalar_traits_test.test | COMPILE | 0.015228 | 0.035728 | 0.050859 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974× | 0.971×, 0.977× | 1.002× |
| clang | 1.020× | 1.016×, 1.023× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000800s | 0.000794s | 0.000781s | byte equality observed |
| access_q_test.test | 10 | 0.000780s | 0.000750s | 0.000813s | byte equality observed |
| access_v_test.test | 10 | 0.000787s | 0.000778s | 0.000818s | byte equality observed |
| assign_test.test | 10 | 0.000803s | 0.000764s | 0.000821s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000822s | 0.000793s | 0.000823s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000803s | 0.000777s | 0.000815s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000777s | 0.000758s | 0.000783s | byte equality observed |
| col_mat_test.test | 10 | 0.000795s | 0.000782s | 0.000770s | byte equality observed |
| col_test.test | 10 | 0.000788s | 0.000801s | 0.000802s | byte equality observed |
| conjugate_test.test | 10 | 0.000791s | 0.000807s | 0.000785s | byte equality observed |
| convert_to_test.test | 10 | 0.000775s | 0.000795s | 0.000802s | byte equality observed |
| cross_test.test | 10 | 0.000798s | 0.000811s | 0.000807s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000789s | 0.000781s | 0.000777s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000801s | 0.000807s | 0.000802s | byte equality observed |
| del_col_test.test | 10 | 0.000800s | 0.000793s | 0.000792s | byte equality observed |
| del_row_col_test.test | 10 | 0.000791s | 0.000800s | 0.000808s | byte equality observed |
| del_row_test.test | 10 | 0.000816s | 0.000810s | 0.000820s | byte equality observed |
| determinant_test.test | 10 | 0.000799s | 0.000811s | 0.000834s | byte equality observed |
| diag_mat_test.test | 10 | 0.000796s | 0.000779s | 0.000796s | byte equality observed |
| diag_test.test | 10 | 0.000803s | 0.000791s | 0.000783s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000788s | 0.000782s | 0.000796s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000787s | 0.000789s | 0.000796s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000799s | 0.000801s | 0.000783s | byte equality observed |
| div_ms_test.test | 10 | 0.000791s | 0.000801s | 0.000802s | byte equality observed |
| div_qs_test.test | 10 | 0.000813s | 0.000797s | 0.000796s | byte equality observed |
| div_vs_test.test | 10 | 0.000816s | 0.000783s | 0.000804s | byte equality observed |
| dot_qq_test.test | 10 | 0.000810s | 0.000771s | 0.000821s | byte equality observed |
| dot_vv_test.test | 10 | 0.000792s | 0.000785s | 0.000812s | byte equality observed |
| eq_mm_test.test | 10 | 0.000789s | 0.000795s | 0.000810s | byte equality observed |
| eq_qq_test.test | 10 | 0.000814s | 0.000789s | 0.000813s | byte equality observed |
| eq_vv_test.test | 10 | 0.000800s | 0.000791s | 0.000817s | byte equality observed |
| identity_mat_test.test | 10 | 0.000819s | 0.000799s | 0.000826s | byte equality observed |
| identity_quat_test.test | 10 | 0.000794s | 0.000797s | 0.000807s | byte equality observed |
| interop_test.test | 10 | 0.000353s | 0.000363s | 0.000783s | byte equality observed |
| inverse_m_test.test | 10 | 0.000827s | 0.000801s | 0.000803s | byte equality observed |
| inverse_q_test.test | 10 | 0.000807s | 0.000785s | 0.000786s | byte equality observed |
| mag_q_test.test | 10 | 0.000781s | 0.000807s | 0.000804s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000782s | 0.000785s | 0.000778s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000817s | 0.000794s | 0.000803s | byte equality observed |
| mag_v_test.test | 10 | 0.000793s | 0.000793s | 0.000798s | byte equality observed |
| mat_index_test.test | 10 | 0.000794s | 0.000791s | 0.000807s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000817s | 0.000759s | 0.000801s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000792s | 0.000790s | 0.000795s | byte equality observed |
| math_test.test | 10 | 0.001184s | 0.001142s | 0.001046s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000785s | 0.000768s | 0.000771s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000794s | 0.000775s | 0.000802s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000802s | 0.000794s | 0.000807s | byte equality observed |
| minus_m_test.test | 10 | 0.000806s | 0.000789s | 0.000779s | byte equality observed |
| minus_mm_test.test | 10 | 0.000815s | 0.000778s | 0.000791s | byte equality observed |
| minus_q_test.test | 10 | 0.000799s | 0.000789s | 0.000806s | byte equality observed |
| minus_qq_test.test | 10 | 0.000804s | 0.000785s | 0.000806s | byte equality observed |
| minus_v_test.test | 10 | 0.000795s | 0.000769s | 0.000778s | byte equality observed |
| minus_vv_test.test | 10 | 0.000809s | 0.000765s | 0.000819s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000777s | 0.000795s | 0.000811s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000793s | 0.000790s | 0.000811s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000787s | 0.000812s | 0.000824s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000789s | 0.000794s | 0.000791s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000795s | 0.000772s | 0.000822s | byte equality observed |
| mul_mm_test.test | 10 | 0.000809s | 0.000784s | 0.000830s | byte equality observed |
| mul_ms_test.test | 10 | 0.000804s | 0.000805s | 0.000814s | byte equality observed |
| mul_mv_test.test | 10 | 0.000792s | 0.000816s | 0.000804s | byte equality observed |
| mul_qq_test.test | 10 | 0.000799s | 0.000854s | 0.000804s | byte equality observed |
| mul_qs_test.test | 10 | 0.000792s | 0.000828s | 0.000804s | byte equality observed |
| mul_qv_test.test | 10 | 0.000801s | 0.000837s | 0.000815s | byte equality observed |
| mul_sm_test.test | 10 | 0.000808s | 0.000795s | 0.000822s | byte equality observed |
| mul_sv_test.test | 10 | 0.000811s | 0.000798s | 0.000812s | byte equality observed |
| mul_vm_test.test | 10 | 0.000786s | 0.000787s | 0.000819s | byte equality observed |
| mul_vs_test.test | 10 | 0.000809s | 0.000781s | 0.000830s | byte equality observed |
| neg_col_test.test | 10 | 0.000784s | 0.000793s | 0.000820s | byte equality observed |
| neg_row_test.test | 10 | 0.000796s | 0.000803s | 0.000819s | byte equality observed |
| normalize_q_test.test | 10 | 0.000784s | 0.000810s | 0.000792s | byte equality observed |
| normalize_v_test.test | 10 | 0.000800s | 0.000817s | 0.000791s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000794s | 0.000794s | 0.000765s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000805s | 0.000795s | 0.000792s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000807s | 0.000799s | 0.000788s | byte equality observed |
| plus_mm_test.test | 10 | 0.000792s | 0.000787s | 0.000818s | byte equality observed |
| plus_qq_test.test | 10 | 0.000780s | 0.000773s | 0.000822s | byte equality observed |
| plus_vv_test.test | 10 | 0.000784s | 0.000793s | 0.000818s | byte equality observed |
| projection_test.test | 10 | 0.000801s | 0.000770s | 0.000821s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000768s | 0.000797s | 0.000790s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000772s | 0.000782s | 0.000787s | byte equality observed |
| rot_mat_test.test | 1 | 0.023031s | 0.021991s | 0.026177s | byte equality observed |
| rot_quat_test.test | 10 | 0.000739s | 0.000737s | 0.000761s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000749s | 0.000739s | 0.000736s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000801s | 0.000806s | 0.000787s | byte equality observed |
| roty_mat_test.test | 10 | 0.000855s | 0.000795s | 0.000834s | byte equality observed |
| roty_quat_test.test | 10 | 0.000825s | 0.000775s | 0.000775s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000838s | 0.000834s | 0.000821s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000812s | 0.000809s | 0.000835s | byte equality observed |
| row_mat_test.test | 10 | 0.000798s | 0.000799s | 0.000782s | byte equality observed |
| row_test.test | 10 | 0.000802s | 0.000796s | 0.000789s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000806s | 0.000778s | 0.000802s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000773s | 0.000820s | 0.000807s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000804s | 0.000811s | 0.000769s | byte equality observed |
| slerp_test.test | 2 | 0.010977s | 0.009301s | 0.009905s | byte equality observed |
| swap_cols_test.test | 10 | 0.000722s | 0.000731s | 0.000723s | byte equality observed |
| swap_rows_test.test | 10 | 0.000742s | 0.000734s | 0.000740s | byte equality observed |
| swizzle2_test.test | 10 | 0.000793s | 0.000801s | 0.000823s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000819s | 0.000813s | 0.000826s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000798s | 0.000802s | 0.000805s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000803s | 0.000771s | 0.000808s | byte equality observed |
| swizzle3_test.test | 10 | 0.000797s | 0.000768s | 0.000828s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000797s | 0.000797s | 0.000784s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000787s | 0.000775s | 0.000822s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000783s | 0.000792s | 0.000802s | byte equality observed |
| swizzle4_test.test | 10 | 0.000798s | 0.000757s | 0.000789s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000795s | 0.000786s | 0.000809s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000786s | 0.000797s | 0.000784s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000807s | 0.000792s | 0.000789s | byte equality observed |
| to_string_test.test | 10 | 0.000808s | 0.000827s | 0.000818s | byte equality observed |
| transform_test.test | 10 | 0.000791s | 0.000796s | 0.000766s | byte equality observed |
| translation_mat_test.test | 10 | 0.000788s | 0.000803s | 0.000797s | byte equality observed |
| translation_test.test | 10 | 0.000789s | 0.000824s | 0.000804s | byte equality observed |
| transpose_test.test | 10 | 0.000802s | 0.000804s | 0.000789s | byte equality observed |
| vec_index_test.test | 10 | 0.000809s | 0.000825s | 0.000825s | byte equality observed |
| vec_register_test.test | 10 | 0.000803s | 0.000787s | 0.000806s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000808s | 0.000788s | 0.000803s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000822s | 0.000789s | 0.000820s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000807s | 0.000780s | 0.000802s | byte equality observed |
| zero_mat_test.test | 10 | 0.000780s | 0.000811s | 0.000815s | byte equality observed |
| zero_quat_test.test | 10 | 0.000792s | 0.000777s | 0.000809s | byte equality observed |
| zero_vec_test.test | 10 | 0.000789s | 0.000758s | 0.000772s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
