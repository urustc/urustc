# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.196832 | 0.571673 | 0.579862 | 0.001622 | 0.001607 | 0.001346 |
| mat_traits_array_test.test | RUN | 0.159150 | 0.568839 | 0.458233 | 0.001160 | 0.001240 | 0.001168 |
| mat_traits_std_array_test.test | RUN | 0.160032 | 0.433254 | 0.461230 | 0.001252 | 0.001188 | 0.001094 |
| vec_traits_array_test.test | RUN | 0.134678 | 0.441028 | 0.394019 | 0.001131 | 0.001263 | 0.001009 |
| vec_traits_gnuc_test.test | RUN | 0.250984 | 0.513184 | 0.727897 | 0.001147 | 0.001191 | 0.001117 |
| vec_traits_std_array_test.test | RUN | 0.133996 | 0.335189 | 0.387517 | 0.001160 | 0.001459 | 0.001200 |
| quat_traits_array_test.test | RUN | 0.132332 | 0.458420 | 0.382945 | 0.001121 | 0.001201 | 0.001012 |
| quat_traits_std_array_test.test | RUN | 0.133022 | 0.343649 | 0.382243 | 0.001039 | 0.001181 | 0.001063 |
| access_m_test.test | RUN | 0.213817 | 0.816676 | 0.883503 | 0.001318 | 0.001385 | 0.001046 |
| access_m_fail1.test | COMPILE_FAIL | 0.019634 | 0.035018 | 0.056210 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020181 | 0.033871 | 0.056719 | — | — | — |
| access_q_test.test | RUN | 0.177239 | 0.417393 | 0.518392 | 0.001254 | 0.001476 | 0.001196 |
| access_q_fail.test | COMPILE_FAIL | 0.015399 | 0.028501 | 0.047258 | — | — | — |
| access_v_test.test | RUN | 0.179400 | 0.434870 | 0.513296 | 0.001156 | 0.001149 | 0.001197 |
| access_v_fail1.test | COMPILE_FAIL | 0.013491 | 0.025386 | 0.041539 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013575 | 0.025335 | 0.042271 | — | — | — |
| assign_test.test | RUN | 0.265545 | 0.683846 | 0.951240 | 0.001203 | 0.001260 | 0.001102 |
| to_string_test.test | RUN | 0.318828 | 1.173580 | 5.559247 | 0.001159 | 0.001334 | 0.001142 |
| cmp_vv_test.test | RUN | 0.217752 | 0.556979 | 0.631005 | 0.001370 | 0.001220 | 0.001064 |
| cross_test.test | RUN | 0.215921 | 0.494697 | 0.621814 | 0.001164 | 0.001133 | 0.000991 |
| div_eq_vs_test.test | RUN | 0.204225 | 0.467028 | 0.608044 | 0.001141 | 0.001386 | 0.001103 |
| div_vs_test.test | RUN | 0.214913 | 0.589774 | 0.655025 | 0.001214 | 0.001240 | 0.001107 |
| dot_vv_test.test | RUN | 0.204810 | 0.519327 | 0.611240 | 0.001177 | 0.001199 | 0.001042 |
| eq_vv_test.test | RUN | 0.224809 | 0.583526 | 0.674709 | 0.001169 | 0.001340 | 0.000992 |
| mag_v_test.test | RUN | 0.201605 | 0.475167 | 0.556498 | 0.001242 | 0.001220 | 0.001225 |
| mag_sqr_v_test.test | RUN | 0.204315 | 0.476408 | 0.577857 | 0.001141 | 0.001362 | 0.001059 |
| minus_v_test.test | RUN | 0.203375 | 0.554723 | 0.628759 | 0.001261 | 0.001346 | 0.001166 |
| minus_eq_vv_test.test | RUN | 0.202420 | 0.544622 | 0.627819 | 0.001109 | 0.001243 | 0.000923 |
| minus_vv_test.test | RUN | 0.214758 | 0.589690 | 0.662891 | 0.001358 | 0.001161 | 0.001109 |
| mul_eq_vs_test.test | RUN | 0.201937 | 0.471196 | 0.594485 | 0.001140 | 0.001276 | 0.001108 |
| mul_vs_test.test | RUN | 0.209485 | 0.580134 | 0.668169 | 0.001215 | 0.001374 | 0.001105 |
| mul_sv_test.test | RUN | 0.210420 | 0.590709 | 0.669380 | 0.001086 | 0.001345 | 0.001049 |
| mul_vm_test.test | RUN | 0.297111 | 1.055348 | 1.017361 | 0.001095 | 0.001252 | 0.001072 |
| normalize_v_test.test | RUN | 0.218358 | 0.719094 | 0.614315 | 0.001287 | 0.001301 | 0.001298 |
| plus_eq_vv_test.test | RUN | 0.201505 | 0.547223 | 0.614844 | 0.001150 | 0.001242 | 0.001048 |
| plus_vv_test.test | RUN | 0.211428 | 0.584926 | 0.629766 | 0.000946 | 0.001327 | 0.001210 |
| scalar_cast_v_test.test | RUN | 0.198862 | 0.438366 | 0.563900 | 0.001144 | 0.001156 | 0.001087 |
| vec_index_test.test | RUN | 0.175617 | 0.447496 | 0.511411 | 0.001142 | 0.001349 | 0.001098 |
| vec_register_test.test | RUN | 0.115680 | 0.398020 | 0.375567 | 0.001410 | 0.001334 | 0.001169 |
| cmp_mm_test.test | RUN | 0.375562 | 1.314425 | 1.359129 | 0.001399 | 0.001256 | 0.001113 |
| determinant_test.test | RUN | 0.243161 | 0.659881 | 0.721313 | 0.001283 | 0.001317 | 0.001082 |
| div_eq_ms_test.test | RUN | 0.242505 | 0.604361 | 0.815237 | 0.001328 | 0.001410 | 0.001206 |
| div_ms_test.test | RUN | 0.279363 | 0.978422 | 1.015246 | 0.001125 | 0.001230 | 0.001080 |
| eq_mm_test.test | RUN | 0.348218 | 1.203559 | 1.294347 | 0.001352 | 0.001231 | 0.001161 |
| minus_m_test.test | RUN | 0.278923 | 0.962262 | 0.952931 | 0.001206 | 0.001234 | 0.001014 |
| minus_eq_mm_test.test | RUN | 0.259208 | 0.876122 | 0.900897 | 0.001066 | 0.001252 | 0.001198 |
| minus_mm_test.test | RUN | 0.292810 | 1.125903 | 1.051898 | 0.001152 | 0.001261 | 0.001143 |
| mul_eq_mm_test.test | RUN | 0.241677 | 0.823519 | 0.794762 | 0.001097 | 0.001271 | 0.001096 |
| mul_eq_ms_test.test | RUN | 0.240651 | 0.597106 | 0.823481 | 0.001229 | 0.001377 | 0.001109 |
| mul_mm_test.test | RUN | 0.373212 | 1.838128 | 1.322029 | 0.001029 | 0.001334 | 0.001114 |
| mul_ms_test.test | RUN | 0.287478 | 0.977979 | 1.025207 | 0.001218 | 0.001258 | 0.001172 |
| mul_sm_test.test | RUN | 0.286623 | 0.959991 | 1.023809 | 0.001224 | 0.001366 | 0.001077 |
| mul_mv_test.test | RUN | 0.301450 | 1.033984 | 1.027360 | 0.001265 | 0.001359 | 0.001061 |
| inverse_m_test.test | RUN | 0.396178 | 1.909765 | 1.452233 | 0.001398 | 0.001287 | 0.001181 |
| plus_eq_mm_test.test | RUN | 0.263863 | 0.887040 | 0.900039 | 0.001288 | 0.001276 | 0.001246 |
| plus_mm_test.test | RUN | 0.297071 | 1.115799 | 1.051603 | 0.001163 | 0.001160 | 0.001085 |
| scalar_cast_m_test.test | RUN | 0.229436 | 0.494466 | 0.652352 | 0.001243 | 0.001329 | 0.001120 |
| mat_index_test.test | RUN | 0.189764 | 0.485196 | 0.568077 | 0.001258 | 0.001352 | 0.001196 |
| cmp_qq_test.test | RUN | 0.194108 | 0.445764 | 0.546566 | 0.001217 | 0.001131 | 0.001152 |
| conjugate_test.test | RUN | 0.201579 | 0.457548 | 0.562984 | 0.001268 | 0.001385 | 0.001157 |
| normalize_q_test.test | RUN | 0.202453 | 0.512694 | 0.584445 | 0.001268 | 0.001135 | 0.001111 |
| div_eq_qs_test.test | RUN | 0.195178 | 0.429934 | 0.560748 | 0.001148 | 0.001258 | 0.001133 |
| div_qs_test.test | RUN | 0.199142 | 0.453420 | 0.564835 | 0.001261 | 0.001291 | 0.001083 |
| dot_qq_test.test | RUN | 0.200103 | 0.445629 | 0.573030 | 0.001279 | 0.001301 | 0.001063 |
| eq_qq_test.test | RUN | 0.201312 | 0.467924 | 0.568475 | 0.001325 | 0.001225 | 0.001128 |
| inverse_q_test.test | RUN | 0.243909 | 0.624924 | 0.722454 | 0.001155 | 0.001312 | 0.001157 |
| mag_q_test.test | RUN | 0.200364 | 0.447839 | 0.551525 | 0.001147 | 0.001330 | 0.001178 |
| mag_sqr_q_test.test | RUN | 0.201366 | 0.449096 | 0.557546 | 0.001203 | 0.001252 | 0.001118 |
| minus_q_test.test | RUN | 0.200378 | 0.455696 | 0.561258 | 0.001286 | 0.001218 | 0.001065 |
| minus_eq_qq_test.test | RUN | 0.200345 | 0.445643 | 0.560895 | 0.001139 | 0.001136 | 0.001083 |
| minus_qq_test.test | RUN | 0.199617 | 0.464617 | 0.565524 | 0.001326 | 0.001210 | 0.001138 |
| mul_eq_qs_test.test | RUN | 0.199620 | 0.428046 | 0.558035 | 0.001324 | 0.001222 | 0.001124 |
| mul_qs_test.test | RUN | 0.199396 | 0.455680 | 0.564656 | 0.001206 | 0.001360 | 0.001053 |
| mul_qv_test.test | RUN | 0.246618 | 0.625422 | 0.730900 | 0.001220 | 0.001152 | 0.001195 |
| mul_qq_test.test | RUN | 0.235424 | 0.641392 | 0.710685 | 0.001308 | 0.001183 | 0.001203 |
| mul_eq_qq_test.test | RUN | 0.241456 | 0.633322 | 0.709652 | 0.001195 | 0.001399 | 0.001148 |
| plus_eq_qq_test.test | RUN | 0.195438 | 0.458482 | 0.559048 | 0.001109 | 0.001232 | 0.001139 |
| plus_qq_test.test | RUN | 0.203360 | 0.464246 | 0.575499 | 0.001177 | 0.001239 | 0.001066 |
| scalar_cast_q_test.test | RUN | 0.196843 | 0.435077 | 0.554613 | 0.001184 | 0.001386 | 0.001142 |
| slerp_test.test | RUN | 0.219544 | 0.906682 | 0.679849 | 0.014885 | 0.012859 | 0.013313 |
| convert_to_test.test | RUN | 0.295351 | 0.821119 | 1.081073 | 0.001368 | 0.001295 | 0.000960 |
| rot_mat_test.test | RUN | 0.546653 | 3.736024 | 3.289453 | 0.032010 | 0.030827 | 0.034011 |
| rot_quat_test.test | RUN | 0.248494 | 0.750163 | 0.743239 | 0.001236 | 0.001394 | 0.001122 |
| rotx_mat_test.test | RUN | 0.262615 | 0.972538 | 0.963104 | 0.001381 | 0.001264 | 0.001125 |
| rotx_quat_test.test | RUN | 0.238063 | 0.629997 | 0.698711 | 0.001188 | 0.001213 | 0.001110 |
| roty_mat_test.test | RUN | 0.268550 | 0.995839 | 0.969013 | 0.001405 | 0.001230 | 0.001150 |
| roty_quat_test.test | RUN | 0.237641 | 0.630158 | 0.648645 | 0.001311 | 0.001224 | 0.001080 |
| rotz_mat_test.test | RUN | 0.269728 | 1.095899 | 1.026677 | 0.001286 | 0.001219 | 0.001221 |
| rotz_quat_test.test | RUN | 0.235053 | 0.636152 | 0.693104 | 0.001185 | 0.001199 | 0.001067 |
| zero_vec_test.test | RUN | 0.205564 | 0.553251 | 0.574148 | 0.001127 | 0.001191 | 0.001081 |
| zero_mat_test.test | RUN | 0.247499 | 0.905050 | 0.860072 | 0.001093 | 0.001362 | 0.000984 |
| zero_quat_test.test | RUN | 0.193069 | 0.452369 | 0.529213 | 0.001255 | 0.001167 | 0.001157 |
| identity_mat_test.test | RUN | 0.231368 | 0.655510 | 0.740229 | 0.001200 | 0.001172 | 0.000978 |
| identity_quat_test.test | RUN | 0.202075 | 0.442667 | 0.552970 | 0.001267 | 0.001378 | 0.001139 |
| col_test.test | RUN | 0.375573 | 1.418600 | 1.616172 | 0.001170 | 0.001164 | 0.001081 |
| col_mat_test.test | RUN | 0.245189 | 0.637198 | 0.763641 | 0.001322 | 0.001271 | 0.001224 |
| neg_col_test.test | RUN | 0.274551 | 0.885032 | 0.965877 | 0.001409 | 0.001334 | 0.001172 |
| neg_row_test.test | RUN | 0.286521 | 0.901185 | 0.967018 | 0.001240 | 0.001349 | 0.000854 |
| del_col_test.test | RUN | 0.291823 | 0.988658 | 1.003780 | 0.001266 | 0.001287 | 0.001272 |
| del_row_test.test | RUN | 0.288833 | 0.971152 | 1.001398 | 0.001293 | 0.001311 | 0.001146 |
| del_row_col_test.test | RUN | 0.415797 | 1.826513 | 1.845788 | 0.001299 | 0.001215 | 0.001095 |
| swap_cols_test.test | RUN | 0.513851 | 2.456834 | 2.277831 | 0.001321 | 0.001215 | 0.001130 |
| swap_rows_test.test | RUN | 0.534682 | 2.579275 | 2.279856 | 0.001160 | 0.001284 | 0.001129 |
| diag_test.test | RUN | 0.254155 | 0.655227 | 0.891009 | 0.001231 | 0.001193 | 0.001142 |
| diag_mat_test.test | RUN | 0.252793 | 0.641181 | 0.771173 | 0.001410 | 0.001198 | 0.001176 |
| row_test.test | RUN | 0.374377 | 1.378062 | 1.582322 | 0.001182 | 0.001430 | 0.001141 |
| row_mat_test.test | RUN | 0.249039 | 0.622902 | 0.746860 | 0.001340 | 0.001159 | 0.001171 |
| transpose_test.test | RUN | 0.286514 | 0.952554 | 1.011069 | 0.001150 | 0.001381 | 0.001086 |
| translation_test.test | RUN | 0.226360 | 0.599077 | 0.758324 | 0.001322 | 0.001171 | 0.001237 |
| translation_mat_test.test | RUN | 0.254649 | 0.609844 | 0.803612 | 0.001482 | 0.001105 | 0.001235 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.085114 | 0.173168 | 0.225411 | — | — | — |
| swizzle2_test2.test | RUN | 0.102817 | 0.264474 | 0.305572 | 0.001162 | 0.001304 | 0.001069 |
| swizzle2_test3.test | RUN | 0.103172 | 0.262255 | 0.309600 | 0.001190 | 0.001062 | 0.001047 |
| swizzle2_test4.test | RUN | 0.102470 | 0.259031 | 0.309095 | 0.001070 | 0.001310 | 0.001047 |
| swizzle2_test.test | RUN | 0.334992 | 0.712796 | 0.958287 | 0.001224 | 0.001165 | 0.001172 |
| swizzle3_test2.test | RUN | 0.117552 | 0.281942 | 0.350526 | 0.001372 | 0.001369 | 0.001121 |
| swizzle3_test3.test | RUN | 0.117951 | 0.275357 | 0.347549 | 0.001243 | 0.001418 | 0.001130 |
| swizzle3_test4.test | RUN | 0.116726 | 0.278111 | 0.337407 | 0.001251 | 0.001418 | 0.001024 |
| swizzle3_test.test | RUN | 0.330480 | 0.723878 | 0.986846 | 0.001213 | 0.001123 | 0.001113 |
| swizzle4_test2.test | RUN | 0.198928 | 0.390582 | 0.563982 | 0.001145 | 0.001426 | 0.001139 |
| swizzle4_test3.test | RUN | 0.196560 | 0.385643 | 0.540054 | 0.001236 | 0.001266 | 0.001106 |
| swizzle4_test4.test | RUN | 0.196724 | 0.402894 | 0.538323 | 0.001209 | 0.001119 | 0.001134 |
| swizzle4_test.test | RUN | 0.340971 | 0.791844 | 0.997349 | 0.001140 | 0.001383 | 0.001085 |
| deduce_scalar_test.test | COMPILE | 0.016238 | 0.039673 | 0.055950 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.130530 | 0.307734 | 0.358247 | 0.001505 | 0.001412 | 0.001001 |
| deduce_scalar_mv_test.test | RUN | 0.152785 | 0.345306 | 0.447873 | 0.001456 | 0.001268 | 0.001146 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013344 | 0.024337 | 0.038380 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014095 | 0.034314 | 0.044830 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.013808 | 0.033173 | 0.043022 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015405 | 0.033202 | 0.042994 | — | — | — |
| interop_test.test | RUN | 0.151374 | 0.364394 | 0.634242 | 0.000560 | 0.000399 | 0.001181 |
| transform_test.test | RUN | 0.298026 | 0.641908 | 0.865755 | 0.000896 | 0.000910 | 0.000825 |
| projection_test.test | RUN | 0.201995 | 0.499426 | 0.510757 | 0.000947 | 0.000910 | 0.000832 |
| scalar_traits_test.test | COMPILE | 0.016294 | 0.034781 | 0.049832 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981× | 0.984×, 0.979× | 1.006× |
| clang | 1.020× | 1.024×, 1.016× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000800s | 0.000805s | 0.000794s | byte equality observed |
| access_q_test.test | 10 | 0.000808s | 0.000807s | 0.000804s | byte equality observed |
| access_v_test.test | 10 | 0.000818s | 0.000810s | 0.000810s | byte equality observed |
| assign_test.test | 10 | 0.000824s | 0.000821s | 0.000812s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000809s | 0.000835s | 0.000844s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000815s | 0.000839s | 0.000831s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000802s | 0.000834s | 0.000809s | byte equality observed |
| col_mat_test.test | 10 | 0.000805s | 0.000801s | 0.000829s | byte equality observed |
| col_test.test | 10 | 0.000800s | 0.000806s | 0.000844s | byte equality observed |
| conjugate_test.test | 10 | 0.000813s | 0.000808s | 0.000813s | byte equality observed |
| convert_to_test.test | 10 | 0.000835s | 0.000792s | 0.000806s | byte equality observed |
| cross_test.test | 10 | 0.000831s | 0.000788s | 0.000794s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000814s | 0.000818s | 0.000823s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000839s | 0.000816s | 0.000832s | byte equality observed |
| del_col_test.test | 10 | 0.000800s | 0.000813s | 0.000835s | byte equality observed |
| del_row_col_test.test | 10 | 0.000812s | 0.000810s | 0.000813s | byte equality observed |
| del_row_test.test | 10 | 0.000813s | 0.000821s | 0.000821s | byte equality observed |
| determinant_test.test | 10 | 0.000833s | 0.000803s | 0.000816s | byte equality observed |
| diag_mat_test.test | 10 | 0.000808s | 0.000822s | 0.000826s | byte equality observed |
| diag_test.test | 10 | 0.000806s | 0.000806s | 0.000831s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000819s | 0.000804s | 0.000847s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000816s | 0.000831s | 0.000827s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000821s | 0.000817s | 0.000778s | byte equality observed |
| div_ms_test.test | 10 | 0.000816s | 0.000823s | 0.000806s | byte equality observed |
| div_qs_test.test | 10 | 0.000821s | 0.000836s | 0.000793s | byte equality observed |
| div_vs_test.test | 10 | 0.000821s | 0.000825s | 0.000811s | byte equality observed |
| dot_qq_test.test | 10 | 0.000829s | 0.000850s | 0.000817s | byte equality observed |
| dot_vv_test.test | 10 | 0.000804s | 0.000820s | 0.000824s | byte equality observed |
| eq_mm_test.test | 10 | 0.000826s | 0.000825s | 0.000832s | byte equality observed |
| eq_qq_test.test | 10 | 0.000825s | 0.000854s | 0.000815s | byte equality observed |
| eq_vv_test.test | 10 | 0.000800s | 0.000818s | 0.000838s | byte equality observed |
| identity_mat_test.test | 10 | 0.000810s | 0.000830s | 0.000797s | byte equality observed |
| identity_quat_test.test | 10 | 0.000807s | 0.000831s | 0.000777s | byte equality observed |
| interop_test.test | 10 | 0.000375s | 0.000379s | 0.000764s | byte equality observed |
| inverse_m_test.test | 10 | 0.000864s | 0.000864s | 0.000840s | byte equality observed |
| inverse_q_test.test | 10 | 0.000830s | 0.000796s | 0.000800s | byte equality observed |
| mag_q_test.test | 10 | 0.000808s | 0.000805s | 0.000791s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000822s | 0.000829s | 0.000793s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000820s | 0.000828s | 0.000833s | byte equality observed |
| mag_v_test.test | 10 | 0.000819s | 0.000806s | 0.000831s | byte equality observed |
| mat_index_test.test | 10 | 0.000801s | 0.000842s | 0.000846s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000794s | 0.000805s | 0.000817s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000790s | 0.000792s | 0.000777s | byte equality observed |
| math_test.test | 10 | 0.001205s | 0.001179s | 0.001058s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000803s | 0.000810s | 0.000807s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000811s | 0.000801s | 0.000832s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000826s | 0.000787s | 0.000841s | byte equality observed |
| minus_m_test.test | 10 | 0.000830s | 0.000803s | 0.000841s | byte equality observed |
| minus_mm_test.test | 10 | 0.000821s | 0.000806s | 0.000830s | byte equality observed |
| minus_q_test.test | 10 | 0.000828s | 0.000832s | 0.000803s | byte equality observed |
| minus_qq_test.test | 10 | 0.000825s | 0.000831s | 0.000803s | byte equality observed |
| minus_v_test.test | 10 | 0.000800s | 0.000842s | 0.000789s | byte equality observed |
| minus_vv_test.test | 10 | 0.000829s | 0.000848s | 0.000813s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000822s | 0.000802s | 0.000803s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000804s | 0.000824s | 0.000808s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000818s | 0.000839s | 0.000799s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000836s | 0.000800s | 0.000806s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000831s | 0.000792s | 0.000817s | byte equality observed |
| mul_mm_test.test | 10 | 0.000834s | 0.000803s | 0.000846s | byte equality observed |
| mul_ms_test.test | 10 | 0.000814s | 0.000811s | 0.000816s | byte equality observed |
| mul_mv_test.test | 10 | 0.000806s | 0.000823s | 0.000787s | byte equality observed |
| mul_qq_test.test | 10 | 0.000841s | 0.000848s | 0.000808s | byte equality observed |
| mul_qs_test.test | 10 | 0.000812s | 0.000856s | 0.000804s | byte equality observed |
| mul_qv_test.test | 10 | 0.000828s | 0.000822s | 0.000823s | byte equality observed |
| mul_sm_test.test | 10 | 0.000784s | 0.000822s | 0.000824s | byte equality observed |
| mul_sv_test.test | 10 | 0.000808s | 0.000815s | 0.000820s | byte equality observed |
| mul_vm_test.test | 10 | 0.000810s | 0.000844s | 0.000826s | byte equality observed |
| mul_vs_test.test | 10 | 0.000807s | 0.000800s | 0.000803s | byte equality observed |
| neg_col_test.test | 10 | 0.000813s | 0.000810s | 0.000804s | byte equality observed |
| neg_row_test.test | 10 | 0.000802s | 0.000825s | 0.000790s | byte equality observed |
| normalize_q_test.test | 10 | 0.000805s | 0.000856s | 0.000813s | byte equality observed |
| normalize_v_test.test | 10 | 0.000807s | 0.000846s | 0.000836s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000784s | 0.000832s | 0.000791s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000811s | 0.000855s | 0.000799s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000790s | 0.000836s | 0.000803s | byte equality observed |
| plus_mm_test.test | 10 | 0.000802s | 0.000826s | 0.000836s | byte equality observed |
| plus_qq_test.test | 10 | 0.000828s | 0.000809s | 0.000828s | byte equality observed |
| plus_vv_test.test | 10 | 0.000800s | 0.000828s | 0.000824s | byte equality observed |
| projection_test.test | 10 | 0.000820s | 0.000823s | 0.000838s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000807s | 0.000839s | 0.000833s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000786s | 0.000811s | 0.000770s | byte equality observed |
| rot_mat_test.test | 1 | 0.022936s | 0.022386s | 0.026338s | byte equality observed |
| rot_quat_test.test | 10 | 0.000749s | 0.000743s | 0.000761s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000763s | 0.000758s | 0.000755s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000813s | 0.000860s | 0.000840s | byte equality observed |
| roty_mat_test.test | 10 | 0.000830s | 0.000855s | 0.000829s | byte equality observed |
| roty_quat_test.test | 10 | 0.000826s | 0.000855s | 0.000821s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000825s | 0.000833s | 0.000847s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000818s | 0.000842s | 0.000829s | byte equality observed |
| row_mat_test.test | 10 | 0.000798s | 0.000844s | 0.000806s | byte equality observed |
| row_test.test | 10 | 0.000818s | 0.000812s | 0.000809s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000812s | 0.000814s | 0.000824s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000817s | 0.000820s | 0.000787s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000817s | 0.000832s | 0.000825s | byte equality observed |
| slerp_test.test | 2 | 0.010867s | 0.009359s | 0.009712s | byte equality observed |
| swap_cols_test.test | 10 | 0.000743s | 0.000747s | 0.000740s | byte equality observed |
| swap_rows_test.test | 10 | 0.000746s | 0.000772s | 0.000745s | byte equality observed |
| swizzle2_test.test | 10 | 0.000801s | 0.000836s | 0.000798s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000831s | 0.000847s | 0.000783s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000849s | 0.000829s | 0.000815s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000842s | 0.000830s | 0.000811s | byte equality observed |
| swizzle3_test.test | 10 | 0.000811s | 0.000802s | 0.000819s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000824s | 0.000793s | 0.000823s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000794s | 0.000804s | 0.000809s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000790s | 0.000805s | 0.000781s | byte equality observed |
| swizzle4_test.test | 10 | 0.000821s | 0.000822s | 0.000819s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000828s | 0.000802s | 0.000837s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000804s | 0.000805s | 0.000825s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000817s | 0.000818s | 0.000803s | byte equality observed |
| to_string_test.test | 10 | 0.000837s | 0.000846s | 0.000825s | byte equality observed |
| transform_test.test | 10 | 0.000827s | 0.000824s | 0.000816s | byte equality observed |
| translation_mat_test.test | 10 | 0.000809s | 0.000820s | 0.000808s | byte equality observed |
| translation_test.test | 10 | 0.000813s | 0.000838s | 0.000818s | byte equality observed |
| transpose_test.test | 10 | 0.000839s | 0.000835s | 0.000804s | byte equality observed |
| vec_index_test.test | 10 | 0.000824s | 0.000817s | 0.000826s | byte equality observed |
| vec_register_test.test | 10 | 0.000806s | 0.000794s | 0.000823s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000825s | 0.000826s | 0.000827s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000816s | 0.000829s | 0.000829s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000821s | 0.000840s | 0.000811s | byte equality observed |
| zero_mat_test.test | 10 | 0.000822s | 0.000806s | 0.000814s | byte equality observed |
| zero_quat_test.test | 10 | 0.000823s | 0.000796s | 0.000834s | byte equality observed |
| zero_vec_test.test | 10 | 0.000793s | 0.000789s | 0.000796s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
