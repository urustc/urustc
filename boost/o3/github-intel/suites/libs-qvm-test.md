# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.196226 | 0.565986 | 0.598266 | 0.001550 | 0.001584 | 0.001522 |
| mat_traits_array_test.test | RUN | 0.153663 | 0.562303 | 0.466910 | 0.001089 | 0.001191 | 0.001164 |
| mat_traits_std_array_test.test | RUN | 0.151932 | 0.423644 | 0.460627 | 0.001035 | 0.001351 | 0.001315 |
| vec_traits_array_test.test | RUN | 0.125721 | 0.419284 | 0.386665 | 0.001103 | 0.001104 | 0.000998 |
| vec_traits_gnuc_test.test | RUN | 0.245000 | 0.510704 | 0.739507 | 0.001008 | 0.001362 | 0.001096 |
| vec_traits_std_array_test.test | RUN | 0.129642 | 0.331967 | 0.382433 | 0.001293 | 0.001287 | 0.001351 |
| quat_traits_array_test.test | RUN | 0.128252 | 0.455430 | 0.385692 | 0.001070 | 0.001349 | 0.001115 |
| quat_traits_std_array_test.test | RUN | 0.129086 | 0.335889 | 0.380518 | 0.001005 | 0.001349 | 0.001143 |
| access_m_test.test | RUN | 0.207970 | 0.795678 | 0.866670 | 0.001255 | 0.001342 | 0.001040 |
| access_m_fail1.test | COMPILE_FAIL | 0.019427 | 0.033384 | 0.054953 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019630 | 0.033031 | 0.060023 | — | — | — |
| access_q_test.test | RUN | 0.174190 | 0.411214 | 0.510762 | 0.001153 | 0.001255 | 0.001263 |
| access_q_fail.test | COMPILE_FAIL | 0.014956 | 0.027767 | 0.047218 | — | — | — |
| access_v_test.test | RUN | 0.176225 | 0.418722 | 0.500661 | 0.001107 | 0.001258 | 0.001131 |
| access_v_fail1.test | COMPILE_FAIL | 0.013086 | 0.023285 | 0.040628 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013325 | 0.025341 | 0.041812 | — | — | — |
| assign_test.test | RUN | 0.260552 | 0.684257 | 0.948295 | 0.001134 | 0.001260 | 0.001258 |
| to_string_test.test | RUN | 0.318724 | 1.146769 | 5.506474 | 0.001181 | 0.001259 | 0.001196 |
| cmp_vv_test.test | RUN | 0.212866 | 0.553356 | 0.626976 | 0.001247 | 0.001199 | 0.001135 |
| cross_test.test | RUN | 0.215614 | 0.494831 | 0.624539 | 0.001160 | 0.001171 | 0.001086 |
| div_eq_vs_test.test | RUN | 0.200264 | 0.452369 | 0.613737 | 0.001216 | 0.001230 | 0.001241 |
| div_vs_test.test | RUN | 0.212354 | 0.578113 | 0.650110 | 0.001178 | 0.001301 | 0.001143 |
| dot_vv_test.test | RUN | 0.204819 | 0.504184 | 0.588134 | 0.001105 | 0.001315 | 0.001126 |
| eq_vv_test.test | RUN | 0.223006 | 0.574167 | 0.674238 | 0.001179 | 0.001282 | 0.001221 |
| mag_v_test.test | RUN | 0.202865 | 0.471532 | 0.581085 | 0.001190 | 0.001232 | 0.001064 |
| mag_sqr_v_test.test | RUN | 0.200465 | 0.464087 | 0.553046 | 0.001290 | 0.001222 | 0.001081 |
| minus_v_test.test | RUN | 0.202877 | 0.546457 | 0.637509 | 0.001174 | 0.001296 | 0.001091 |
| minus_eq_vv_test.test | RUN | 0.207335 | 0.530473 | 0.599460 | 0.001109 | 0.001292 | 0.001127 |
| minus_vv_test.test | RUN | 0.212115 | 0.584629 | 0.649216 | 0.001346 | 0.001116 | 0.001105 |
| mul_eq_vs_test.test | RUN | 0.199773 | 0.467514 | 0.616549 | 0.001253 | 0.001172 | 0.001026 |
| mul_vs_test.test | RUN | 0.213779 | 0.576621 | 0.630389 | 0.001124 | 0.001391 | 0.001009 |
| mul_sv_test.test | RUN | 0.219025 | 0.579742 | 0.658240 | 0.001198 | 0.001299 | 0.001007 |
| mul_vm_test.test | RUN | 0.300724 | 1.046196 | 0.959976 | 0.001130 | 0.001231 | 0.001097 |
| normalize_v_test.test | RUN | 0.220997 | 0.699504 | 0.668359 | 0.001345 | 0.001388 | 0.001102 |
| plus_eq_vv_test.test | RUN | 0.202757 | 0.538065 | 0.619621 | 0.001236 | 0.001139 | 0.001042 |
| plus_vv_test.test | RUN | 0.215243 | 0.574205 | 0.656111 | 0.001132 | 0.001193 | 0.001133 |
| scalar_cast_v_test.test | RUN | 0.193645 | 0.425230 | 0.567159 | 0.001060 | 0.001340 | 0.001218 |
| vec_index_test.test | RUN | 0.170869 | 0.441575 | 0.505526 | 0.001211 | 0.001182 | 0.001140 |
| vec_register_test.test | RUN | 0.114360 | 0.392239 | 0.371333 | 0.001281 | 0.001322 | 0.001148 |
| cmp_mm_test.test | RUN | 0.375761 | 1.274279 | 1.338289 | 0.001281 | 0.001240 | 0.001100 |
| determinant_test.test | RUN | 0.233789 | 0.640636 | 0.728869 | 0.001257 | 0.001195 | 0.001168 |
| div_eq_ms_test.test | RUN | 0.244498 | 0.595379 | 0.816044 | 0.001203 | 0.001140 | 0.001171 |
| div_ms_test.test | RUN | 0.276336 | 0.959483 | 0.981751 | 0.001207 | 0.001258 | 0.001094 |
| eq_mm_test.test | RUN | 0.351739 | 1.187101 | 1.270466 | 0.001274 | 0.001218 | 0.001087 |
| minus_m_test.test | RUN | 0.268514 | 0.944088 | 0.965682 | 0.001131 | 0.001294 | 0.001096 |
| minus_eq_mm_test.test | RUN | 0.259424 | 0.870482 | 0.882748 | 0.001106 | 0.001371 | 0.001173 |
| minus_mm_test.test | RUN | 0.288205 | 1.112744 | 1.046665 | 0.001156 | 0.001265 | 0.001094 |
| mul_eq_mm_test.test | RUN | 0.242453 | 0.815698 | 0.790435 | 0.001291 | 0.001095 | 0.001098 |
| mul_eq_ms_test.test | RUN | 0.236761 | 0.587818 | 0.808251 | 0.001098 | 0.001212 | 0.001044 |
| mul_mm_test.test | RUN | 0.357425 | 1.815558 | 1.310723 | 0.001092 | 0.001263 | 0.001085 |
| mul_ms_test.test | RUN | 0.282730 | 0.952559 | 1.010513 | 0.001067 | 0.001169 | 0.001204 |
| mul_sm_test.test | RUN | 0.268828 | 0.953055 | 1.019357 | 0.001208 | 0.001250 | 0.001048 |
| mul_mv_test.test | RUN | 0.288801 | 1.016266 | 1.015072 | 0.001206 | 0.001114 | 0.001071 |
| inverse_m_test.test | RUN | 0.399275 | 1.886596 | 1.440103 | 0.001313 | 0.001251 | 0.001083 |
| plus_eq_mm_test.test | RUN | 0.257315 | 0.876090 | 0.887228 | 0.001093 | 0.001159 | 0.001088 |
| plus_mm_test.test | RUN | 0.283589 | 1.097796 | 1.045111 | 0.001245 | 0.001272 | 0.001091 |
| scalar_cast_m_test.test | RUN | 0.218926 | 0.495793 | 0.632927 | 0.001156 | 0.001210 | 0.001129 |
| mat_index_test.test | RUN | 0.175832 | 0.467578 | 0.559917 | 0.001078 | 0.001383 | 0.001087 |
| cmp_qq_test.test | RUN | 0.189336 | 0.437464 | 0.538939 | 0.001228 | 0.001124 | 0.001072 |
| conjugate_test.test | RUN | 0.194933 | 0.447477 | 0.540497 | 0.001214 | 0.001288 | 0.001052 |
| normalize_q_test.test | RUN | 0.194098 | 0.502902 | 0.576949 | 0.001141 | 0.001079 | 0.001028 |
| div_eq_qs_test.test | RUN | 0.190627 | 0.424483 | 0.547178 | 0.001185 | 0.001464 | 0.001024 |
| div_qs_test.test | RUN | 0.191024 | 0.453165 | 0.560179 | 0.001298 | 0.001240 | 0.001072 |
| dot_qq_test.test | RUN | 0.198996 | 0.440888 | 0.557570 | 0.001278 | 0.001304 | 0.001065 |
| eq_qq_test.test | RUN | 0.196271 | 0.462160 | 0.571227 | 0.001163 | 0.001162 | 0.001110 |
| inverse_q_test.test | RUN | 0.232352 | 0.605438 | 0.705606 | 0.001282 | 0.001196 | 0.001072 |
| mag_q_test.test | RUN | 0.194199 | 0.441499 | 0.548982 | 0.001276 | 0.001190 | 0.001042 |
| mag_sqr_q_test.test | RUN | 0.195148 | 0.449565 | 0.548762 | 0.001262 | 0.001406 | 0.000978 |
| minus_q_test.test | RUN | 0.196766 | 0.454010 | 0.564325 | 0.001258 | 0.001231 | 0.001135 |
| minus_eq_qq_test.test | RUN | 0.198760 | 0.447009 | 0.550594 | 0.001242 | 0.001350 | 0.001100 |
| minus_qq_test.test | RUN | 0.197614 | 0.463023 | 0.566111 | 0.001247 | 0.001139 | 0.001167 |
| mul_eq_qs_test.test | RUN | 0.194602 | 0.428570 | 0.545519 | 0.001233 | 0.001264 | 0.001031 |
| mul_qs_test.test | RUN | 0.196406 | 0.450457 | 0.566890 | 0.001095 | 0.001314 | 0.001122 |
| mul_qv_test.test | RUN | 0.245154 | 0.614548 | 0.729772 | 0.001196 | 0.001304 | 0.001226 |
| mul_qq_test.test | RUN | 0.233372 | 0.625048 | 0.713130 | 0.001320 | 0.001257 | 0.001084 |
| mul_eq_qq_test.test | RUN | 0.236217 | 0.619980 | 0.705845 | 0.001308 | 0.001382 | 0.001121 |
| plus_eq_qq_test.test | RUN | 0.199026 | 0.451645 | 0.543180 | 0.001254 | 0.001281 | 0.001146 |
| plus_qq_test.test | RUN | 0.202648 | 0.461681 | 0.561133 | 0.001241 | 0.001117 | 0.001194 |
| scalar_cast_q_test.test | RUN | 0.197288 | 0.429074 | 0.547531 | 0.001274 | 0.001136 | 0.001036 |
| slerp_test.test | RUN | 0.212716 | 0.887300 | 0.664490 | 0.015174 | 0.012855 | 0.013280 |
| convert_to_test.test | RUN | 0.287684 | 0.813547 | 1.059932 | 0.001200 | 0.001152 | 0.001176 |
| rot_mat_test.test | RUN | 0.549451 | 3.733538 | 3.265158 | 0.031522 | 0.032338 | 0.033649 |
| rot_quat_test.test | RUN | 0.240810 | 0.742550 | 0.733608 | 0.001279 | 0.001147 | 0.001237 |
| rotx_mat_test.test | RUN | 0.262212 | 0.974335 | 0.959299 | 0.001194 | 0.001349 | 0.001280 |
| rotx_quat_test.test | RUN | 0.225153 | 0.627995 | 0.697645 | 0.001077 | 0.001289 | 0.001116 |
| roty_mat_test.test | RUN | 0.252344 | 0.957563 | 0.972220 | 0.001278 | 0.001254 | 0.001184 |
| roty_quat_test.test | RUN | 0.232198 | 0.632483 | 0.644437 | 0.001368 | 0.001258 | 0.001074 |
| rotz_mat_test.test | RUN | 0.267822 | 1.115467 | 1.026492 | 0.001187 | 0.001127 | 0.001203 |
| rotz_quat_test.test | RUN | 0.230226 | 0.612092 | 0.691273 | 0.001161 | 0.001277 | 0.001124 |
| zero_vec_test.test | RUN | 0.204419 | 0.538078 | 0.569712 | 0.001170 | 0.001306 | 0.001073 |
| zero_mat_test.test | RUN | 0.247258 | 0.887480 | 0.854962 | 0.001268 | 0.001129 | 0.000962 |
| zero_quat_test.test | RUN | 0.190297 | 0.450460 | 0.529911 | 0.001286 | 0.001152 | 0.001213 |
| identity_mat_test.test | RUN | 0.225308 | 0.662175 | 0.726458 | 0.001165 | 0.001452 | 0.001091 |
| identity_quat_test.test | RUN | 0.192711 | 0.433064 | 0.546591 | 0.001152 | 0.001384 | 0.001302 |
| col_test.test | RUN | 0.371082 | 1.390714 | 1.597811 | 0.001105 | 0.001094 | 0.001103 |
| col_mat_test.test | RUN | 0.237533 | 0.628619 | 0.756716 | 0.001194 | 0.001336 | 0.001234 |
| neg_col_test.test | RUN | 0.275583 | 0.877064 | 0.966321 | 0.001139 | 0.001284 | 0.001225 |
| neg_row_test.test | RUN | 0.282003 | 0.886546 | 0.955890 | 0.001120 | 0.001209 | 0.001057 |
| del_col_test.test | RUN | 0.288339 | 0.973974 | 1.005738 | 0.001426 | 0.001289 | 0.001214 |
| del_row_test.test | RUN | 0.286267 | 0.942021 | 0.998944 | 0.001146 | 0.001375 | 0.001115 |
| del_row_col_test.test | RUN | 0.412476 | 1.803492 | 1.817196 | 0.001312 | 0.001238 | 0.001068 |
| swap_cols_test.test | RUN | 0.507718 | 2.384050 | 2.245757 | 0.001323 | 0.001236 | 0.001085 |
| swap_rows_test.test | RUN | 0.543987 | 2.532491 | 2.245096 | 0.001244 | 0.001236 | 0.001224 |
| diag_test.test | RUN | 0.253477 | 0.658947 | 0.867642 | 0.001131 | 0.001228 | 0.001030 |
| diag_mat_test.test | RUN | 0.250706 | 0.639779 | 0.760300 | 0.001095 | 0.001222 | 0.001056 |
| row_test.test | RUN | 0.373632 | 1.391957 | 1.564041 | 0.000939 | 0.001380 | 0.001165 |
| row_mat_test.test | RUN | 0.247863 | 0.622524 | 0.748265 | 0.001183 | 0.001271 | 0.001080 |
| transpose_test.test | RUN | 0.286327 | 0.940140 | 1.004528 | 0.001226 | 0.001251 | 0.001143 |
| translation_test.test | RUN | 0.225447 | 0.588298 | 0.751877 | 0.001140 | 0.001382 | 0.001028 |
| translation_mat_test.test | RUN | 0.252498 | 0.587339 | 0.809102 | 0.001314 | 0.001211 | 0.001211 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.083060 | 0.168738 | 0.220434 | — | — | — |
| swizzle2_test2.test | RUN | 0.101338 | 0.258554 | 0.307496 | 0.001113 | 0.001372 | 0.001061 |
| swizzle2_test3.test | RUN | 0.103268 | 0.251668 | 0.305727 | 0.001049 | 0.001233 | 0.001071 |
| swizzle2_test4.test | RUN | 0.103102 | 0.258962 | 0.307366 | 0.001113 | 0.001285 | 0.001020 |
| swizzle2_test.test | RUN | 0.329516 | 0.706143 | 0.961221 | 0.001242 | 0.001220 | 0.001222 |
| swizzle3_test2.test | RUN | 0.114273 | 0.275817 | 0.343427 | 0.001185 | 0.001254 | 0.001070 |
| swizzle3_test3.test | RUN | 0.115557 | 0.281059 | 0.346258 | 0.001156 | 0.001182 | 0.001201 |
| swizzle3_test4.test | RUN | 0.114279 | 0.275303 | 0.345167 | 0.001112 | 0.001219 | 0.001004 |
| swizzle3_test.test | RUN | 0.328331 | 0.712367 | 0.980491 | 0.001251 | 0.001280 | 0.001021 |
| swizzle4_test2.test | RUN | 0.196615 | 0.386096 | 0.544428 | 0.001153 | 0.001237 | 0.001069 |
| swizzle4_test3.test | RUN | 0.194378 | 0.392671 | 0.562457 | 0.001127 | 0.001135 | 0.001049 |
| swizzle4_test4.test | RUN | 0.194231 | 0.393061 | 0.539036 | 0.001090 | 0.001100 | 0.001188 |
| swizzle4_test.test | RUN | 0.329697 | 0.782103 | 0.987587 | 0.001080 | 0.001342 | 0.001234 |
| deduce_scalar_test.test | COMPILE | 0.015835 | 0.038755 | 0.052116 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.126216 | 0.299188 | 0.355332 | 0.001300 | 0.001331 | 0.001115 |
| deduce_scalar_mv_test.test | RUN | 0.146099 | 0.338958 | 0.436499 | 0.001246 | 0.001364 | 0.001272 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013161 | 0.024102 | 0.041102 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.013544 | 0.033058 | 0.047301 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.014020 | 0.032408 | 0.044657 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.014288 | 0.031958 | 0.047467 | — | — | — |
| interop_test.test | RUN | 0.150994 | 0.441826 | 0.616912 | 0.000515 | 0.000531 | 0.001213 |
| transform_test.test | RUN | 0.269559 | 0.634520 | 0.756261 | 0.000890 | 0.000857 | 0.000808 |
| projection_test.test | RUN | 0.193822 | 0.461903 | 0.590125 | 0.000923 | 0.000880 | 0.000816 |
| scalar_traits_test.test | COMPILE | 0.014886 | 0.034389 | 0.050258 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974× | 0.972×, 0.976× | 1.002× |
| clang | 1.022× | 1.020×, 1.024× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000790s | 0.000783s | 0.000777s | byte equality observed |
| access_q_test.test | 10 | 0.000789s | 0.000756s | 0.000775s | byte equality observed |
| access_v_test.test | 10 | 0.000794s | 0.000780s | 0.000795s | byte equality observed |
| assign_test.test | 10 | 0.000784s | 0.000797s | 0.000786s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000801s | 0.000831s | 0.000807s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000790s | 0.000779s | 0.000817s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000784s | 0.000792s | 0.000821s | byte equality observed |
| col_mat_test.test | 10 | 0.000772s | 0.000795s | 0.000823s | byte equality observed |
| col_test.test | 10 | 0.000777s | 0.000775s | 0.000806s | byte equality observed |
| conjugate_test.test | 10 | 0.000789s | 0.000781s | 0.000821s | byte equality observed |
| convert_to_test.test | 10 | 0.000815s | 0.000803s | 0.000793s | byte equality observed |
| cross_test.test | 10 | 0.000790s | 0.000808s | 0.000790s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000802s | 0.000789s | 0.000794s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000801s | 0.000814s | 0.000783s | byte equality observed |
| del_col_test.test | 10 | 0.000782s | 0.000798s | 0.000762s | byte equality observed |
| del_row_col_test.test | 10 | 0.000803s | 0.000801s | 0.000777s | byte equality observed |
| del_row_test.test | 10 | 0.000785s | 0.000783s | 0.000784s | byte equality observed |
| determinant_test.test | 10 | 0.000790s | 0.000818s | 0.000797s | byte equality observed |
| diag_mat_test.test | 10 | 0.000778s | 0.000819s | 0.000754s | byte equality observed |
| diag_test.test | 10 | 0.000802s | 0.000762s | 0.000791s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000793s | 0.000804s | 0.000810s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000777s | 0.000761s | 0.000799s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000788s | 0.000760s | 0.000804s | byte equality observed |
| div_ms_test.test | 10 | 0.000785s | 0.000782s | 0.000791s | byte equality observed |
| div_qs_test.test | 10 | 0.000793s | 0.000763s | 0.000815s | byte equality observed |
| div_vs_test.test | 10 | 0.000787s | 0.000793s | 0.000815s | byte equality observed |
| dot_qq_test.test | 10 | 0.000775s | 0.000767s | 0.000791s | byte equality observed |
| dot_vv_test.test | 10 | 0.000782s | 0.000808s | 0.000806s | byte equality observed |
| eq_mm_test.test | 10 | 0.000825s | 0.000811s | 0.000780s | byte equality observed |
| eq_qq_test.test | 10 | 0.000782s | 0.000786s | 0.000786s | byte equality observed |
| eq_vv_test.test | 10 | 0.000791s | 0.000800s | 0.000772s | byte equality observed |
| identity_mat_test.test | 10 | 0.000790s | 0.000819s | 0.000792s | byte equality observed |
| identity_quat_test.test | 10 | 0.000778s | 0.000783s | 0.000790s | byte equality observed |
| interop_test.test | 10 | 0.000360s | 0.000358s | 0.000805s | byte equality observed |
| inverse_m_test.test | 10 | 0.000825s | 0.000838s | 0.000812s | byte equality observed |
| inverse_q_test.test | 10 | 0.000783s | 0.000805s | 0.000767s | byte equality observed |
| mag_q_test.test | 10 | 0.000763s | 0.000783s | 0.000783s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000761s | 0.000801s | 0.000791s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000790s | 0.000804s | 0.000806s | byte equality observed |
| mag_v_test.test | 10 | 0.000777s | 0.000801s | 0.000786s | byte equality observed |
| mat_index_test.test | 10 | 0.000788s | 0.000796s | 0.000818s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000795s | 0.000806s | 0.000780s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000767s | 0.000780s | 0.000772s | byte equality observed |
| math_test.test | 10 | 0.001193s | 0.001143s | 0.001017s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000776s | 0.000774s | 0.000782s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000771s | 0.000767s | 0.000790s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000783s | 0.000773s | 0.000779s | byte equality observed |
| minus_m_test.test | 10 | 0.000788s | 0.000797s | 0.000802s | byte equality observed |
| minus_mm_test.test | 10 | 0.000791s | 0.000762s | 0.000796s | byte equality observed |
| minus_q_test.test | 10 | 0.000801s | 0.000766s | 0.000780s | byte equality observed |
| minus_qq_test.test | 10 | 0.000782s | 0.000791s | 0.000784s | byte equality observed |
| minus_v_test.test | 10 | 0.000780s | 0.000777s | 0.000772s | byte equality observed |
| minus_vv_test.test | 10 | 0.000796s | 0.000772s | 0.000772s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000809s | 0.000777s | 0.000772s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000794s | 0.000792s | 0.000804s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000822s | 0.000791s | 0.000783s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000818s | 0.000783s | 0.000794s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000794s | 0.000806s | 0.000774s | byte equality observed |
| mul_mm_test.test | 10 | 0.000793s | 0.000819s | 0.000809s | byte equality observed |
| mul_ms_test.test | 10 | 0.000779s | 0.000804s | 0.000773s | byte equality observed |
| mul_mv_test.test | 10 | 0.000795s | 0.000773s | 0.000791s | byte equality observed |
| mul_qq_test.test | 10 | 0.000799s | 0.000790s | 0.000795s | byte equality observed |
| mul_qs_test.test | 10 | 0.000778s | 0.000774s | 0.000779s | byte equality observed |
| mul_qv_test.test | 10 | 0.000813s | 0.000780s | 0.000785s | byte equality observed |
| mul_sm_test.test | 10 | 0.000803s | 0.000826s | 0.000799s | byte equality observed |
| mul_sv_test.test | 10 | 0.000776s | 0.000812s | 0.000790s | byte equality observed |
| mul_vm_test.test | 10 | 0.000806s | 0.000795s | 0.000784s | byte equality observed |
| mul_vs_test.test | 10 | 0.000811s | 0.000784s | 0.000792s | byte equality observed |
| neg_col_test.test | 10 | 0.000787s | 0.000785s | 0.000780s | byte equality observed |
| neg_row_test.test | 10 | 0.000775s | 0.000789s | 0.000802s | byte equality observed |
| normalize_q_test.test | 10 | 0.000796s | 0.000769s | 0.000800s | byte equality observed |
| normalize_v_test.test | 10 | 0.000781s | 0.000779s | 0.000817s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000794s | 0.000782s | 0.000808s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000802s | 0.000783s | 0.000789s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000783s | 0.000772s | 0.000809s | byte equality observed |
| plus_mm_test.test | 10 | 0.000795s | 0.000745s | 0.000807s | byte equality observed |
| plus_qq_test.test | 9 | 0.000799s | 0.000789s | 0.000828s | byte equality observed |
| plus_vv_test.test | 10 | 0.000764s | 0.000779s | 0.000778s | byte equality observed |
| projection_test.test | 10 | 0.000780s | 0.000777s | 0.000774s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000774s | 0.000777s | 0.000791s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000774s | 0.000788s | 0.000732s | byte equality observed |
| rot_mat_test.test | 1 | 0.023250s | 0.021639s | 0.027196s | byte equality observed |
| rot_quat_test.test | 10 | 0.000716s | 0.000741s | 0.000725s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000731s | 0.000771s | 0.000708s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000797s | 0.000792s | 0.000790s | byte equality observed |
| roty_mat_test.test | 10 | 0.000805s | 0.000834s | 0.000782s | byte equality observed |
| roty_quat_test.test | 10 | 0.000811s | 0.000816s | 0.000791s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000808s | 0.000822s | 0.000815s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000795s | 0.000794s | 0.000789s | byte equality observed |
| row_mat_test.test | 10 | 0.000775s | 0.000781s | 0.000794s | byte equality observed |
| row_test.test | 10 | 0.000810s | 0.000798s | 0.000773s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000792s | 0.000771s | 0.000765s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000794s | 0.000777s | 0.000789s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000788s | 0.000801s | 0.000774s | byte equality observed |
| slerp_test.test | 2 | 0.010885s | 0.009192s | 0.009883s | byte equality observed |
| swap_cols_test.test | 10 | 0.000736s | 0.000746s | 0.000713s | byte equality observed |
| swap_rows_test.test | 10 | 0.000721s | 0.000741s | 0.000721s | byte equality observed |
| swizzle2_test.test | 10 | 0.000803s | 0.000780s | 0.000795s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000804s | 0.000797s | 0.000811s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000805s | 0.000821s | 0.000758s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000803s | 0.000770s | 0.000769s | byte equality observed |
| swizzle3_test.test | 10 | 0.000782s | 0.000793s | 0.000798s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000806s | 0.000760s | 0.000803s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000785s | 0.000759s | 0.000807s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000789s | 0.000820s | 0.000792s | byte equality observed |
| swizzle4_test.test | 10 | 0.000802s | 0.000793s | 0.000824s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000803s | 0.000817s | 0.000826s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000812s | 0.000795s | 0.000804s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000793s | 0.000784s | 0.000813s | byte equality observed |
| to_string_test.test | 10 | 0.000815s | 0.000798s | 0.000830s | byte equality observed |
| transform_test.test | 10 | 0.000810s | 0.000791s | 0.000808s | byte equality observed |
| translation_mat_test.test | 10 | 0.000769s | 0.000806s | 0.000796s | byte equality observed |
| translation_test.test | 10 | 0.000785s | 0.000828s | 0.000772s | byte equality observed |
| transpose_test.test | 10 | 0.000791s | 0.000773s | 0.000781s | byte equality observed |
| vec_index_test.test | 10 | 0.000804s | 0.000782s | 0.000781s | byte equality observed |
| vec_register_test.test | 10 | 0.000810s | 0.000777s | 0.000782s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000797s | 0.000785s | 0.000814s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000794s | 0.000793s | 0.000765s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000790s | 0.000775s | 0.000815s | byte equality observed |
| zero_mat_test.test | 10 | 0.000813s | 0.000770s | 0.000798s | byte equality observed |
| zero_quat_test.test | 10 | 0.000811s | 0.000798s | 0.000810s | byte equality observed |
| zero_vec_test.test | 10 | 0.000786s | 0.000769s | 0.000806s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
