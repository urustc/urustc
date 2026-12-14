# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.190268 | 0.556556 | 0.577772 | 0.001498 | 0.001539 | 0.001348 |
| mat_traits_array_test.test | RUN | 0.150024 | 0.550263 | 0.456381 | 0.001374 | 0.001136 | 0.000960 |
| mat_traits_std_array_test.test | RUN | 0.150071 | 0.412256 | 0.457764 | 0.001071 | 0.001105 | 0.001044 |
| vec_traits_array_test.test | RUN | 0.129162 | 0.421728 | 0.383257 | 0.000997 | 0.001288 | 0.001002 |
| vec_traits_gnuc_test.test | RUN | 0.238879 | 0.505572 | 0.726536 | 0.001082 | 0.001049 | 0.001167 |
| vec_traits_std_array_test.test | RUN | 0.125481 | 0.323621 | 0.382828 | 0.000950 | 0.001343 | 0.001158 |
| quat_traits_array_test.test | RUN | 0.123340 | 0.445750 | 0.376456 | 0.001195 | 0.001150 | 0.001098 |
| quat_traits_std_array_test.test | RUN | 0.125252 | 0.333200 | 0.374039 | 0.001042 | 0.001280 | 0.001094 |
| access_m_test.test | RUN | 0.199237 | 0.798951 | 0.845974 | 0.001230 | 0.001184 | 0.001087 |
| access_m_fail1.test | COMPILE_FAIL | 0.019242 | 0.032149 | 0.055474 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019243 | 0.033237 | 0.057433 | — | — | — |
| access_q_test.test | RUN | 0.167659 | 0.408600 | 0.514683 | 0.001193 | 0.001286 | 0.001093 |
| access_q_fail.test | COMPILE_FAIL | 0.014750 | 0.027193 | 0.046574 | — | — | — |
| access_v_test.test | RUN | 0.167581 | 0.415700 | 0.514845 | 0.001057 | 0.001122 | 0.001055 |
| access_v_fail1.test | COMPILE_FAIL | 0.012758 | 0.023251 | 0.040187 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013603 | 0.024537 | 0.042341 | — | — | — |
| assign_test.test | RUN | 0.255847 | 0.673872 | 0.902715 | 0.001198 | 0.001290 | 0.001108 |
| to_string_test.test | RUN | 0.310925 | 1.136504 | 5.469461 | 0.001122 | 0.001217 | 0.001140 |
| cmp_vv_test.test | RUN | 0.205811 | 0.536959 | 0.617870 | 0.001257 | 0.001131 | 0.001062 |
| cross_test.test | RUN | 0.202534 | 0.495317 | 0.613555 | 0.001081 | 0.001150 | 0.001027 |
| div_eq_vs_test.test | RUN | 0.195790 | 0.450922 | 0.602252 | 0.001362 | 0.001138 | 0.001026 |
| div_vs_test.test | RUN | 0.205262 | 0.578652 | 0.634254 | 0.001083 | 0.001150 | 0.001011 |
| dot_vv_test.test | RUN | 0.196304 | 0.509672 | 0.591826 | 0.001162 | 0.001134 | 0.001214 |
| eq_vv_test.test | RUN | 0.223143 | 0.578787 | 0.656315 | 0.001102 | 0.001138 | 0.001171 |
| mag_v_test.test | RUN | 0.194930 | 0.468107 | 0.568903 | 0.001161 | 0.001129 | 0.001001 |
| mag_sqr_v_test.test | RUN | 0.192012 | 0.465017 | 0.567774 | 0.001180 | 0.001186 | 0.000899 |
| minus_v_test.test | RUN | 0.199705 | 0.547302 | 0.612959 | 0.001092 | 0.001189 | 0.001214 |
| minus_eq_vv_test.test | RUN | 0.200476 | 0.532563 | 0.616023 | 0.001055 | 0.001194 | 0.001127 |
| minus_vv_test.test | RUN | 0.204188 | 0.568746 | 0.644937 | 0.001213 | 0.001276 | 0.001016 |
| mul_eq_vs_test.test | RUN | 0.197159 | 0.461232 | 0.605379 | 0.001232 | 0.001191 | 0.001166 |
| mul_vs_test.test | RUN | 0.204183 | 0.575163 | 0.648761 | 0.001051 | 0.001186 | 0.001052 |
| mul_sv_test.test | RUN | 0.205633 | 0.572184 | 0.628856 | 0.001043 | 0.001246 | 0.001032 |
| mul_vm_test.test | RUN | 0.287392 | 1.023654 | 0.999624 | 0.001079 | 0.001115 | 0.001064 |
| normalize_v_test.test | RUN | 0.207643 | 0.707762 | 0.657756 | 0.001268 | 0.001318 | 0.001086 |
| plus_eq_vv_test.test | RUN | 0.197511 | 0.537208 | 0.562576 | 0.001170 | 0.001242 | 0.001077 |
| plus_vv_test.test | RUN | 0.205917 | 0.571175 | 0.627929 | 0.001098 | 0.001202 | 0.001034 |
| scalar_cast_v_test.test | RUN | 0.188062 | 0.428183 | 0.550640 | 0.001131 | 0.001163 | 0.001031 |
| vec_index_test.test | RUN | 0.166228 | 0.432088 | 0.500244 | 0.001187 | 0.001314 | 0.001001 |
| vec_register_test.test | RUN | 0.109544 | 0.393315 | 0.360993 | 0.001320 | 0.001196 | 0.001104 |
| cmp_mm_test.test | RUN | 0.345674 | 1.258563 | 1.325210 | 0.001285 | 0.000975 | 0.001076 |
| determinant_test.test | RUN | 0.227435 | 0.640397 | 0.703585 | 0.000905 | 0.001331 | 0.001064 |
| div_eq_ms_test.test | RUN | 0.233280 | 0.585749 | 0.803287 | 0.001182 | 0.001224 | 0.001201 |
| div_ms_test.test | RUN | 0.271303 | 0.950012 | 0.987800 | 0.001174 | 0.001198 | 0.001002 |
| eq_mm_test.test | RUN | 0.317583 | 1.169752 | 1.251759 | 0.001303 | 0.001224 | 0.001008 |
| minus_m_test.test | RUN | 0.270928 | 0.931732 | 0.949821 | 0.001185 | 0.001376 | 0.001179 |
| minus_eq_mm_test.test | RUN | 0.260059 | 0.857796 | 0.871545 | 0.001067 | 0.001288 | 0.001049 |
| minus_mm_test.test | RUN | 0.293900 | 1.082566 | 1.036676 | 0.001151 | 0.001288 | 0.001059 |
| mul_eq_mm_test.test | RUN | 0.232164 | 0.809576 | 0.783854 | 0.001338 | 0.001230 | 0.001109 |
| mul_eq_ms_test.test | RUN | 0.235776 | 0.590868 | 0.801754 | 0.001149 | 0.001213 | 0.001099 |
| mul_mm_test.test | RUN | 0.338597 | 1.810621 | 1.317861 | 0.001283 | 0.001393 | 0.001073 |
| mul_ms_test.test | RUN | 0.283861 | 0.965549 | 1.006205 | 0.001161 | 0.001175 | 0.001131 |
| mul_sm_test.test | RUN | 0.281756 | 0.939094 | 1.011802 | 0.001186 | 0.001190 | 0.001142 |
| mul_mv_test.test | RUN | 0.293382 | 1.018625 | 1.010923 | 0.001110 | 0.001203 | 0.001046 |
| inverse_m_test.test | RUN | 0.388347 | 1.865353 | 1.446594 | 0.001323 | 0.001337 | 0.001065 |
| plus_eq_mm_test.test | RUN | 0.265402 | 0.862948 | 0.889370 | 0.001260 | 0.001202 | 0.001183 |
| plus_mm_test.test | RUN | 0.294098 | 1.094814 | 1.053188 | 0.001207 | 0.001236 | 0.001054 |
| scalar_cast_m_test.test | RUN | 0.222312 | 0.490552 | 0.641094 | 0.001120 | 0.001342 | 0.001060 |
| mat_index_test.test | RUN | 0.184468 | 0.470039 | 0.561571 | 0.001124 | 0.001222 | 0.001168 |
| cmp_qq_test.test | RUN | 0.195310 | 0.439820 | 0.540107 | 0.001266 | 0.001113 | 0.001186 |
| conjugate_test.test | RUN | 0.197813 | 0.446166 | 0.564349 | 0.001279 | 0.001313 | 0.001190 |
| normalize_q_test.test | RUN | 0.198553 | 0.498353 | 0.584435 | 0.001176 | 0.001282 | 0.001065 |
| div_eq_qs_test.test | RUN | 0.190634 | 0.421283 | 0.546300 | 0.001120 | 0.001289 | 0.001219 |
| div_qs_test.test | RUN | 0.191634 | 0.459374 | 0.556954 | 0.001093 | 0.001246 | 0.001175 |
| dot_qq_test.test | RUN | 0.189749 | 0.431168 | 0.567857 | 0.001285 | 0.001237 | 0.000850 |
| eq_qq_test.test | RUN | 0.195346 | 0.465144 | 0.572103 | 0.001265 | 0.001261 | 0.001139 |
| inverse_q_test.test | RUN | 0.230297 | 0.597358 | 0.712353 | 0.001179 | 0.001200 | 0.001155 |
| mag_q_test.test | RUN | 0.189195 | 0.449847 | 0.552751 | 0.001141 | 0.001190 | 0.001155 |
| mag_sqr_q_test.test | RUN | 0.186524 | 0.440548 | 0.549817 | 0.001214 | 0.001226 | 0.001186 |
| minus_q_test.test | RUN | 0.191674 | 0.454191 | 0.560881 | 0.001237 | 0.001332 | 0.001050 |
| minus_eq_qq_test.test | RUN | 0.192993 | 0.444418 | 0.557822 | 0.001222 | 0.001181 | 0.001235 |
| minus_qq_test.test | RUN | 0.192110 | 0.462744 | 0.564656 | 0.001148 | 0.001184 | 0.001124 |
| mul_eq_qs_test.test | RUN | 0.182187 | 0.420416 | 0.551753 | 0.001177 | 0.001221 | 0.001038 |
| mul_qs_test.test | RUN | 0.194252 | 0.450530 | 0.562495 | 0.001179 | 0.001311 | 0.001057 |
| mul_qv_test.test | RUN | 0.228387 | 0.613665 | 0.726596 | 0.001303 | 0.001346 | 0.001251 |
| mul_qq_test.test | RUN | 0.230212 | 0.632436 | 0.699852 | 0.001250 | 0.001190 | 0.001064 |
| mul_eq_qq_test.test | RUN | 0.227710 | 0.612082 | 0.698040 | 0.001345 | 0.001165 | 0.000833 |
| plus_eq_qq_test.test | RUN | 0.190068 | 0.441411 | 0.559794 | 0.001177 | 0.001220 | 0.001096 |
| plus_qq_test.test | RUN | 0.189467 | 0.448115 | 0.560377 | 0.001279 | 0.001281 | 0.001217 |
| scalar_cast_q_test.test | RUN | 0.188666 | 0.422278 | 0.544281 | 0.001066 | 0.001127 | 0.001223 |
| slerp_test.test | RUN | 0.205750 | 0.884150 | 0.675669 | 0.015675 | 0.012943 | 0.013044 |
| convert_to_test.test | RUN | 0.283364 | 0.798623 | 1.056853 | 0.001137 | 0.001180 | 0.001083 |
| rot_mat_test.test | RUN | 0.461975 | 3.700384 | 3.258206 | 0.032517 | 0.032719 | 0.033658 |
| rot_quat_test.test | RUN | 0.233542 | 0.738394 | 0.735783 | 0.001200 | 0.001338 | 0.001092 |
| rotx_mat_test.test | RUN | 0.272902 | 0.959565 | 0.960529 | 0.001216 | 0.001178 | 0.001070 |
| rotx_quat_test.test | RUN | 0.228684 | 0.620326 | 0.669669 | 0.001181 | 0.001285 | 0.001012 |
| roty_mat_test.test | RUN | 0.262032 | 0.981038 | 0.945911 | 0.001218 | 0.001187 | 0.001105 |
| roty_quat_test.test | RUN | 0.230782 | 0.621864 | 0.670227 | 0.001270 | 0.001298 | 0.001215 |
| rotz_mat_test.test | RUN | 0.288425 | 1.079192 | 0.944734 | 0.001274 | 0.001144 | 0.001194 |
| rotz_quat_test.test | RUN | 0.225819 | 0.627855 | 0.682646 | 0.001149 | 0.001316 | 0.001207 |
| zero_vec_test.test | RUN | 0.195913 | 0.539747 | 0.591375 | 0.001187 | 0.001224 | 0.001214 |
| zero_mat_test.test | RUN | 0.241556 | 0.887026 | 0.813976 | 0.001159 | 0.001219 | 0.001048 |
| zero_quat_test.test | RUN | 0.190934 | 0.446293 | 0.543052 | 0.001054 | 0.001283 | 0.001152 |
| identity_mat_test.test | RUN | 0.225687 | 0.647009 | 0.695560 | 0.000969 | 0.001174 | 0.001037 |
| identity_quat_test.test | RUN | 0.195933 | 0.428707 | 0.542266 | 0.001114 | 0.001204 | 0.001001 |
| col_test.test | RUN | 0.368476 | 1.380940 | 1.591759 | 0.001083 | 0.001270 | 0.001045 |
| col_mat_test.test | RUN | 0.237737 | 0.612708 | 0.741749 | 0.001292 | 0.001341 | 0.001126 |
| neg_col_test.test | RUN | 0.271378 | 0.876266 | 0.948735 | 0.001201 | 0.001146 | 0.000983 |
| neg_row_test.test | RUN | 0.279473 | 0.870411 | 0.950520 | 0.001222 | 0.001347 | 0.001075 |
| del_col_test.test | RUN | 0.283356 | 0.974774 | 1.007270 | 0.001136 | 0.001378 | 0.001164 |
| del_row_test.test | RUN | 0.280496 | 0.948926 | 0.986491 | 0.001200 | 0.001202 | 0.001157 |
| del_row_col_test.test | RUN | 0.402640 | 1.803991 | 1.836702 | 0.001224 | 0.001268 | 0.001255 |
| swap_cols_test.test | RUN | 0.492766 | 2.428468 | 2.224857 | 0.001519 | 0.001191 | 0.001245 |
| swap_rows_test.test | RUN | 0.560404 | 2.517981 | 2.227248 | 0.001316 | 0.001264 | 0.001061 |
| diag_test.test | RUN | 0.249731 | 0.644128 | 0.842310 | 0.001152 | 0.001170 | 0.001068 |
| diag_mat_test.test | RUN | 0.244730 | 0.630237 | 0.775878 | 0.001206 | 0.001367 | 0.001093 |
| row_test.test | RUN | 0.365811 | 1.353040 | 1.559285 | 0.001211 | 0.001248 | 0.001257 |
| row_mat_test.test | RUN | 0.238114 | 0.607778 | 0.720346 | 0.001242 | 0.001086 | 0.001247 |
| transpose_test.test | RUN | 0.289535 | 0.949089 | 1.012568 | 0.001195 | 0.001171 | 0.001202 |
| translation_test.test | RUN | 0.232860 | 0.588596 | 0.749487 | 0.001168 | 0.001266 | 0.001046 |
| translation_mat_test.test | RUN | 0.245243 | 0.590410 | 0.819670 | 0.001114 | 0.001315 | 0.000971 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.080696 | 0.169550 | 0.211624 | — | — | — |
| swizzle2_test2.test | RUN | 0.098701 | 0.255353 | 0.308583 | 0.001196 | 0.001312 | 0.000978 |
| swizzle2_test3.test | RUN | 0.100170 | 0.253071 | 0.307353 | 0.001074 | 0.001148 | 0.001045 |
| swizzle2_test4.test | RUN | 0.101991 | 0.253143 | 0.291627 | 0.001105 | 0.001172 | 0.001035 |
| swizzle2_test.test | RUN | 0.328355 | 0.696732 | 0.956046 | 0.001160 | 0.001233 | 0.001194 |
| swizzle3_test2.test | RUN | 0.116048 | 0.270504 | 0.331730 | 0.001237 | 0.001345 | 0.001096 |
| swizzle3_test3.test | RUN | 0.115944 | 0.275109 | 0.330643 | 0.001095 | 0.001231 | 0.001066 |
| swizzle3_test4.test | RUN | 0.115646 | 0.267136 | 0.334781 | 0.001140 | 0.001186 | 0.001149 |
| swizzle3_test.test | RUN | 0.321238 | 0.703475 | 0.961551 | 0.001233 | 0.001218 | 0.001109 |
| swizzle4_test2.test | RUN | 0.194534 | 0.382047 | 0.545404 | 0.001289 | 0.001209 | 0.001252 |
| swizzle4_test3.test | RUN | 0.192892 | 0.387088 | 0.531600 | 0.001210 | 0.001097 | 0.001031 |
| swizzle4_test4.test | RUN | 0.198108 | 0.399797 | 0.534103 | 0.001161 | 0.001226 | 0.001082 |
| swizzle4_test.test | RUN | 0.331190 | 0.782951 | 1.002807 | 0.001155 | 0.001330 | 0.001136 |
| deduce_scalar_test.test | COMPILE | 0.015484 | 0.037315 | 0.050321 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.123974 | 0.294395 | 0.365298 | 0.001122 | 0.001185 | 0.001033 |
| deduce_scalar_mv_test.test | RUN | 0.144532 | 0.341292 | 0.423993 | 0.001228 | 0.001167 | 0.001025 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.012920 | 0.023651 | 0.040874 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.013374 | 0.033016 | 0.044841 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.014155 | 0.031186 | 0.041635 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.013606 | 0.033039 | 0.043796 | — | — | — |
| interop_test.test | RUN | 0.152725 | 0.426797 | 0.538012 | 0.000424 | 0.000522 | 0.000833 |
| transform_test.test | RUN | 0.284979 | 0.593241 | 0.866894 | 0.000900 | 0.000850 | 0.000929 |
| projection_test.test | RUN | 0.198715 | 0.482884 | 0.615342 | 0.000892 | 0.000904 | 0.000854 |
| scalar_traits_test.test | COMPILE | 0.015624 | 0.034981 | 0.047887 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973× | 0.973×, 0.973× | 1.001× |
| clang | 1.011× | 1.017×, 1.006× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000788s | 0.000784s | 0.000771s | byte equality observed |
| access_q_test.test | 10 | 0.000767s | 0.000805s | 0.000780s | byte equality observed |
| access_v_test.test | 10 | 0.000797s | 0.000777s | 0.000806s | byte equality observed |
| assign_test.test | 10 | 0.000804s | 0.000779s | 0.000793s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000822s | 0.000790s | 0.000803s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000813s | 0.000772s | 0.000795s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000810s | 0.000771s | 0.000780s | byte equality observed |
| col_mat_test.test | 10 | 0.000811s | 0.000770s | 0.000767s | byte equality observed |
| col_test.test | 10 | 0.000795s | 0.000787s | 0.000770s | byte equality observed |
| conjugate_test.test | 10 | 0.000797s | 0.000804s | 0.000801s | byte equality observed |
| convert_to_test.test | 10 | 0.000799s | 0.000782s | 0.000779s | byte equality observed |
| cross_test.test | 10 | 0.000779s | 0.000766s | 0.000782s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000793s | 0.000800s | 0.000807s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000792s | 0.000779s | 0.000773s | byte equality observed |
| del_col_test.test | 10 | 0.000802s | 0.000786s | 0.000783s | byte equality observed |
| del_row_col_test.test | 10 | 0.000804s | 0.000791s | 0.000784s | byte equality observed |
| del_row_test.test | 10 | 0.000802s | 0.000808s | 0.000803s | byte equality observed |
| determinant_test.test | 10 | 0.000802s | 0.000813s | 0.000793s | byte equality observed |
| diag_mat_test.test | 10 | 0.000795s | 0.000828s | 0.000803s | byte equality observed |
| diag_test.test | 10 | 0.000777s | 0.000775s | 0.000782s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000786s | 0.000778s | 0.000775s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000785s | 0.000793s | 0.000804s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000787s | 0.000793s | 0.000810s | byte equality observed |
| div_ms_test.test | 10 | 0.000779s | 0.000800s | 0.000816s | byte equality observed |
| div_qs_test.test | 10 | 0.000780s | 0.000789s | 0.000814s | byte equality observed |
| div_vs_test.test | 10 | 0.000772s | 0.000783s | 0.000801s | byte equality observed |
| dot_qq_test.test | 10 | 0.000782s | 0.000801s | 0.000793s | byte equality observed |
| dot_vv_test.test | 10 | 0.000762s | 0.000790s | 0.000812s | byte equality observed |
| eq_mm_test.test | 10 | 0.000787s | 0.000808s | 0.000804s | byte equality observed |
| eq_qq_test.test | 10 | 0.000786s | 0.000760s | 0.000796s | byte equality observed |
| eq_vv_test.test | 10 | 0.000789s | 0.000778s | 0.000784s | byte equality observed |
| identity_mat_test.test | 10 | 0.000802s | 0.000760s | 0.000779s | byte equality observed |
| identity_quat_test.test | 10 | 0.000791s | 0.000775s | 0.000778s | byte equality observed |
| interop_test.test | 10 | 0.000361s | 0.000364s | 0.000767s | byte equality observed |
| inverse_m_test.test | 10 | 0.000816s | 0.000795s | 0.000803s | byte equality observed |
| inverse_q_test.test | 10 | 0.000766s | 0.000780s | 0.000765s | byte equality observed |
| mag_q_test.test | 10 | 0.000775s | 0.000802s | 0.000770s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000778s | 0.000803s | 0.000769s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000812s | 0.000803s | 0.000780s | byte equality observed |
| mag_v_test.test | 10 | 0.000799s | 0.000802s | 0.000787s | byte equality observed |
| mat_index_test.test | 10 | 0.000792s | 0.000794s | 0.000773s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000806s | 0.000795s | 0.000781s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000782s | 0.000785s | 0.000773s | byte equality observed |
| math_test.test | 10 | 0.001177s | 0.001146s | 0.001021s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000773s | 0.000763s | 0.000767s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000769s | 0.000786s | 0.000779s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000788s | 0.000785s | 0.000805s | byte equality observed |
| minus_m_test.test | 10 | 0.000774s | 0.000785s | 0.000808s | byte equality observed |
| minus_mm_test.test | 10 | 0.000797s | 0.000776s | 0.000821s | byte equality observed |
| minus_q_test.test | 10 | 0.000796s | 0.000807s | 0.000814s | byte equality observed |
| minus_qq_test.test | 10 | 0.000779s | 0.000768s | 0.000779s | byte equality observed |
| minus_v_test.test | 10 | 0.000776s | 0.000787s | 0.000797s | byte equality observed |
| minus_vv_test.test | 10 | 0.000769s | 0.000823s | 0.000795s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000775s | 0.000772s | 0.000768s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000790s | 0.000786s | 0.000767s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000797s | 0.000787s | 0.000788s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000784s | 0.000787s | 0.000809s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000811s | 0.000797s | 0.000803s | byte equality observed |
| mul_mm_test.test | 10 | 0.000790s | 0.000804s | 0.000811s | byte equality observed |
| mul_ms_test.test | 10 | 0.000812s | 0.000788s | 0.000814s | byte equality observed |
| mul_mv_test.test | 10 | 0.000813s | 0.000793s | 0.000790s | byte equality observed |
| mul_qq_test.test | 10 | 0.000792s | 0.000799s | 0.000832s | byte equality observed |
| mul_qs_test.test | 10 | 0.000793s | 0.000775s | 0.000835s | byte equality observed |
| mul_qv_test.test | 10 | 0.000797s | 0.000780s | 0.000788s | byte equality observed |
| mul_sm_test.test | 10 | 0.000782s | 0.000744s | 0.000769s | byte equality observed |
| mul_sv_test.test | 10 | 0.000780s | 0.000775s | 0.000784s | byte equality observed |
| mul_vm_test.test | 10 | 0.000774s | 0.000749s | 0.000774s | byte equality observed |
| mul_vs_test.test | 10 | 0.000778s | 0.000789s | 0.000773s | byte equality observed |
| neg_col_test.test | 10 | 0.000786s | 0.000789s | 0.000772s | byte equality observed |
| neg_row_test.test | 10 | 0.000809s | 0.000788s | 0.000797s | byte equality observed |
| normalize_q_test.test | 10 | 0.000808s | 0.000757s | 0.000786s | byte equality observed |
| normalize_v_test.test | 10 | 0.000807s | 0.000776s | 0.000779s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000787s | 0.000756s | 0.000802s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000785s | 0.000779s | 0.000818s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000775s | 0.000808s | 0.000778s | byte equality observed |
| plus_mm_test.test | 10 | 0.000799s | 0.000810s | 0.000799s | byte equality observed |
| plus_qq_test.test | 10 | 0.000808s | 0.000760s | 0.000781s | byte equality observed |
| plus_vv_test.test | 10 | 0.000813s | 0.000789s | 0.000801s | byte equality observed |
| projection_test.test | 10 | 0.000782s | 0.000800s | 0.000805s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000802s | 0.000786s | 0.000808s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000775s | 0.000751s | 0.000768s | byte equality observed |
| rot_mat_test.test | 1 | 0.023502s | 0.022165s | 0.026394s | byte equality observed |
| rot_quat_test.test | 10 | 0.000709s | 0.000710s | 0.000724s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000732s | 0.000731s | 0.000724s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000788s | 0.000771s | 0.000757s | byte equality observed |
| roty_mat_test.test | 10 | 0.000804s | 0.000807s | 0.000784s | byte equality observed |
| roty_quat_test.test | 10 | 0.000797s | 0.000833s | 0.000775s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000810s | 0.000788s | 0.000809s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000822s | 0.000816s | 0.000796s | byte equality observed |
| row_mat_test.test | 10 | 0.000807s | 0.000787s | 0.000781s | byte equality observed |
| row_test.test | 10 | 0.000779s | 0.000814s | 0.000785s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000792s | 0.000802s | 0.000777s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000809s | 0.000795s | 0.000778s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000804s | 0.000782s | 0.000801s | byte equality observed |
| slerp_test.test | 2 | 0.011023s | 0.009531s | 0.009677s | byte equality observed |
| swap_cols_test.test | 10 | 0.000714s | 0.000707s | 0.000737s | byte equality observed |
| swap_rows_test.test | 10 | 0.000725s | 0.000710s | 0.000711s | byte equality observed |
| swizzle2_test.test | 10 | 0.000749s | 0.000779s | 0.000778s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000775s | 0.000771s | 0.000777s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000815s | 0.000785s | 0.000783s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000812s | 0.000769s | 0.000799s | byte equality observed |
| swizzle3_test.test | 10 | 0.000804s | 0.000774s | 0.000765s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000793s | 0.000778s | 0.000785s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000807s | 0.000793s | 0.000793s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000770s | 0.000795s | 0.000759s | byte equality observed |
| swizzle4_test.test | 10 | 0.000810s | 0.000782s | 0.000787s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000799s | 0.000763s | 0.000791s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000801s | 0.000786s | 0.000812s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000791s | 0.000775s | 0.000759s | byte equality observed |
| to_string_test.test | 10 | 0.000839s | 0.000822s | 0.000810s | byte equality observed |
| transform_test.test | 10 | 0.000790s | 0.000781s | 0.000764s | byte equality observed |
| translation_mat_test.test | 10 | 0.000790s | 0.000764s | 0.000785s | byte equality observed |
| translation_test.test | 10 | 0.000784s | 0.000751s | 0.000791s | byte equality observed |
| transpose_test.test | 10 | 0.000768s | 0.000785s | 0.000780s | byte equality observed |
| vec_index_test.test | 10 | 0.000809s | 0.000777s | 0.000788s | byte equality observed |
| vec_register_test.test | 10 | 0.000775s | 0.000802s | 0.000787s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000792s | 0.000775s | 0.000813s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000780s | 0.000769s | 0.000832s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000800s | 0.000776s | 0.000791s | byte equality observed |
| zero_mat_test.test | 10 | 0.000824s | 0.000777s | 0.000792s | byte equality observed |
| zero_quat_test.test | 10 | 0.000806s | 0.000787s | 0.000758s | byte equality observed |
| zero_vec_test.test | 10 | 0.000811s | 0.000789s | 0.000804s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
