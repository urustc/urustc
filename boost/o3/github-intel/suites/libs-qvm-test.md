# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.188071 | 0.538969 | 0.592531 | 0.001540 | 0.001562 | 0.001646 |
| mat_traits_array_test.test | RUN | 0.149829 | 0.552093 | 0.459381 | 0.001269 | 0.001079 | 0.001215 |
| mat_traits_std_array_test.test | RUN | 0.150151 | 0.417552 | 0.458618 | 0.001182 | 0.001242 | 0.001270 |
| vec_traits_array_test.test | RUN | 0.129347 | 0.422925 | 0.400995 | 0.001012 | 0.001256 | 0.001019 |
| vec_traits_gnuc_test.test | RUN | 0.213609 | 0.502486 | 0.752427 | 0.001010 | 0.001162 | 0.001146 |
| vec_traits_std_array_test.test | RUN | 0.112069 | 0.324116 | 0.392257 | 0.001112 | 0.001384 | 0.001131 |
| quat_traits_array_test.test | RUN | 0.126345 | 0.442389 | 0.388745 | 0.001028 | 0.000992 | 0.001092 |
| quat_traits_std_array_test.test | RUN | 0.122077 | 0.336371 | 0.390035 | 0.001095 | 0.001118 | 0.001307 |
| access_m_test.test | RUN | 0.199477 | 0.784332 | 0.871123 | 0.001474 | 0.001162 | 0.001172 |
| access_m_fail1.test | COMPILE_FAIL | 0.018547 | 0.032285 | 0.055008 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019358 | 0.032017 | 0.061389 | — | — | — |
| access_q_test.test | RUN | 0.167719 | 0.413334 | 0.529000 | 0.001305 | 0.001135 | 0.001234 |
| access_q_fail.test | COMPILE_FAIL | 0.014506 | 0.025068 | 0.050970 | — | — | — |
| access_v_test.test | RUN | 0.171857 | 0.418371 | 0.525508 | 0.000847 | 0.001190 | 0.001103 |
| access_v_fail1.test | COMPILE_FAIL | 0.012833 | 0.022485 | 0.043391 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013543 | 0.023618 | 0.044500 | — | — | — |
| assign_test.test | RUN | 0.250255 | 0.667576 | 0.935505 | 0.001183 | 0.001307 | 0.001336 |
| to_string_test.test | RUN | 0.310944 | 1.128734 | 5.580349 | 0.001185 | 0.001226 | 0.001204 |
| cmp_vv_test.test | RUN | 0.206932 | 0.535139 | 0.630678 | 0.001327 | 0.001196 | 0.001166 |
| cross_test.test | RUN | 0.206837 | 0.498066 | 0.630161 | 0.001085 | 0.001185 | 0.001240 |
| div_eq_vs_test.test | RUN | 0.201934 | 0.452716 | 0.624500 | 0.001338 | 0.001213 | 0.001268 |
| div_vs_test.test | RUN | 0.211394 | 0.567358 | 0.657553 | 0.001095 | 0.001177 | 0.001260 |
| dot_vv_test.test | RUN | 0.199854 | 0.502972 | 0.612804 | 0.001118 | 0.001157 | 0.001309 |
| eq_vv_test.test | RUN | 0.222883 | 0.570706 | 0.691297 | 0.001113 | 0.001302 | 0.001151 |
| mag_v_test.test | RUN | 0.195585 | 0.458025 | 0.571151 | 0.001125 | 0.001206 | 0.001190 |
| mag_sqr_v_test.test | RUN | 0.191637 | 0.460348 | 0.594767 | 0.001286 | 0.001225 | 0.001101 |
| minus_v_test.test | RUN | 0.205132 | 0.539453 | 0.647555 | 0.001136 | 0.001239 | 0.001173 |
| minus_eq_vv_test.test | RUN | 0.202539 | 0.518034 | 0.630810 | 0.001071 | 0.001170 | 0.001269 |
| minus_vv_test.test | RUN | 0.202398 | 0.573610 | 0.636907 | 0.001249 | 0.001232 | 0.001170 |
| mul_eq_vs_test.test | RUN | 0.194204 | 0.451496 | 0.626085 | 0.001001 | 0.001173 | 0.001393 |
| mul_vs_test.test | RUN | 0.212804 | 0.561173 | 0.663332 | 0.001065 | 0.001277 | 0.001181 |
| mul_sv_test.test | RUN | 0.207862 | 0.570868 | 0.652357 | 0.001056 | 0.001130 | 0.001140 |
| mul_vm_test.test | RUN | 0.287337 | 1.018632 | 1.032484 | 0.001140 | 0.001083 | 0.001281 |
| normalize_v_test.test | RUN | 0.214680 | 0.695078 | 0.632887 | 0.001388 | 0.001083 | 0.001285 |
| plus_eq_vv_test.test | RUN | 0.200535 | 0.523352 | 0.633002 | 0.001165 | 0.001138 | 0.001104 |
| plus_vv_test.test | RUN | 0.206085 | 0.566935 | 0.641406 | 0.001043 | 0.001168 | 0.001072 |
| scalar_cast_v_test.test | RUN | 0.190024 | 0.418321 | 0.563651 | 0.001229 | 0.001036 | 0.001170 |
| vec_index_test.test | RUN | 0.164301 | 0.432867 | 0.512713 | 0.001049 | 0.001070 | 0.001058 |
| vec_register_test.test | RUN | 0.107360 | 0.382469 | 0.369310 | 0.001196 | 0.001121 | 0.001163 |
| cmp_mm_test.test | RUN | 0.345913 | 1.246239 | 1.333208 | 0.001256 | 0.001187 | 0.001208 |
| determinant_test.test | RUN | 0.228986 | 0.636001 | 0.710725 | 0.001193 | 0.001221 | 0.001282 |
| div_eq_ms_test.test | RUN | 0.231177 | 0.589934 | 0.809823 | 0.001022 | 0.001151 | 0.001172 |
| div_ms_test.test | RUN | 0.271303 | 0.934423 | 1.006606 | 0.001195 | 0.001185 | 0.001229 |
| eq_mm_test.test | RUN | 0.323194 | 1.158248 | 1.306250 | 0.001293 | 0.001059 | 0.001132 |
| minus_m_test.test | RUN | 0.269327 | 0.916490 | 0.968222 | 0.001146 | 0.001117 | 0.001204 |
| minus_eq_mm_test.test | RUN | 0.256951 | 0.859370 | 0.901145 | 0.001200 | 0.001189 | 0.001197 |
| minus_mm_test.test | RUN | 0.279826 | 1.088733 | 1.067943 | 0.001133 | 0.001193 | 0.001161 |
| mul_eq_mm_test.test | RUN | 0.237032 | 0.789048 | 0.801744 | 0.001147 | 0.001147 | 0.001219 |
| mul_eq_ms_test.test | RUN | 0.233917 | 0.580727 | 0.824940 | 0.001145 | 0.001230 | 0.001115 |
| mul_mm_test.test | RUN | 0.341103 | 1.806831 | 1.327777 | 0.001201 | 0.001141 | 0.001226 |
| mul_ms_test.test | RUN | 0.278358 | 0.946849 | 1.022463 | 0.001110 | 0.001178 | 0.001265 |
| mul_sm_test.test | RUN | 0.280131 | 0.925488 | 1.032884 | 0.001307 | 0.001197 | 0.001190 |
| mul_mv_test.test | RUN | 0.286288 | 1.007204 | 1.052416 | 0.001162 | 0.001225 | 0.001159 |
| inverse_m_test.test | RUN | 0.386111 | 1.869035 | 1.462166 | 0.001256 | 0.001230 | 0.001252 |
| plus_eq_mm_test.test | RUN | 0.259608 | 0.856363 | 0.889854 | 0.001121 | 0.001113 | 0.001275 |
| plus_mm_test.test | RUN | 0.284734 | 1.089627 | 1.069386 | 0.001300 | 0.001169 | 0.001319 |
| scalar_cast_m_test.test | RUN | 0.218245 | 0.490600 | 0.660529 | 0.001148 | 0.001120 | 0.001070 |
| mat_index_test.test | RUN | 0.173156 | 0.461049 | 0.573369 | 0.001131 | 0.001282 | 0.001166 |
| cmp_qq_test.test | RUN | 0.188996 | 0.426615 | 0.548945 | 0.001168 | 0.001111 | 0.001132 |
| conjugate_test.test | RUN | 0.187283 | 0.435477 | 0.563958 | 0.001284 | 0.001174 | 0.001234 |
| normalize_q_test.test | RUN | 0.189985 | 0.491633 | 0.597151 | 0.001175 | 0.001194 | 0.001236 |
| div_eq_qs_test.test | RUN | 0.188662 | 0.420842 | 0.560285 | 0.001005 | 0.001060 | 0.001014 |
| div_qs_test.test | RUN | 0.183640 | 0.436557 | 0.565761 | 0.001113 | 0.001045 | 0.001139 |
| dot_qq_test.test | RUN | 0.189368 | 0.428553 | 0.573071 | 0.001231 | 0.001169 | 0.001269 |
| eq_qq_test.test | RUN | 0.193153 | 0.451530 | 0.587865 | 0.001171 | 0.001332 | 0.001130 |
| inverse_q_test.test | RUN | 0.225854 | 0.597929 | 0.720685 | 0.001284 | 0.001124 | 0.001245 |
| mag_q_test.test | RUN | 0.188759 | 0.446076 | 0.557482 | 0.001046 | 0.001049 | 0.001289 |
| mag_sqr_q_test.test | RUN | 0.188101 | 0.434497 | 0.559882 | 0.001258 | 0.001146 | 0.001249 |
| minus_q_test.test | RUN | 0.187160 | 0.445943 | 0.576542 | 0.001160 | 0.001224 | 0.001236 |
| minus_eq_qq_test.test | RUN | 0.188921 | 0.437382 | 0.567653 | 0.001100 | 0.000984 | 0.001117 |
| minus_qq_test.test | RUN | 0.189398 | 0.451355 | 0.571798 | 0.001153 | 0.001142 | 0.001200 |
| mul_eq_qs_test.test | RUN | 0.192148 | 0.419547 | 0.561619 | 0.001130 | 0.001254 | 0.001114 |
| mul_qs_test.test | RUN | 0.186809 | 0.445367 | 0.568481 | 0.001173 | 0.001305 | 0.001185 |
| mul_qv_test.test | RUN | 0.243436 | 0.602086 | 0.735016 | 0.001144 | 0.001198 | 0.001210 |
| mul_qq_test.test | RUN | 0.227089 | 0.612774 | 0.714879 | 0.001172 | 0.001153 | 0.001225 |
| mul_eq_qq_test.test | RUN | 0.222790 | 0.615256 | 0.719692 | 0.001192 | 0.001205 | 0.001149 |
| plus_eq_qq_test.test | RUN | 0.190012 | 0.438773 | 0.563782 | 0.001156 | 0.001173 | 0.001201 |
| plus_qq_test.test | RUN | 0.194054 | 0.447097 | 0.567829 | 0.001146 | 0.001159 | 0.001140 |
| scalar_cast_q_test.test | RUN | 0.182334 | 0.411492 | 0.557651 | 0.001201 | 0.001186 | 0.001077 |
| slerp_test.test | RUN | 0.208320 | 0.890584 | 0.676873 | 0.015058 | 0.012732 | 0.013060 |
| convert_to_test.test | RUN | 0.282322 | 0.788282 | 1.062778 | 0.001155 | 0.001131 | 0.001155 |
| rot_mat_test.test | RUN | 0.461736 | 3.674095 | 3.298250 | 0.033388 | 0.033368 | 0.033336 |
| rot_quat_test.test | RUN | 0.239303 | 0.724238 | 0.726874 | 0.001123 | 0.001146 | 0.001158 |
| rotx_mat_test.test | RUN | 0.259307 | 0.970467 | 0.969359 | 0.001142 | 0.001137 | 0.001187 |
| rotx_quat_test.test | RUN | 0.228298 | 0.608141 | 0.681163 | 0.001113 | 0.001155 | 0.001157 |
| roty_mat_test.test | RUN | 0.269550 | 0.958808 | 0.966884 | 0.001324 | 0.001210 | 0.001219 |
| roty_quat_test.test | RUN | 0.228098 | 0.607373 | 0.694828 | 0.001292 | 0.001168 | 0.001193 |
| rotz_mat_test.test | RUN | 0.278199 | 1.085079 | 0.969610 | 0.001208 | 0.001189 | 0.001182 |
| rotz_quat_test.test | RUN | 0.231566 | 0.615670 | 0.698844 | 0.001072 | 0.001250 | 0.001114 |
| zero_vec_test.test | RUN | 0.197494 | 0.523872 | 0.605195 | 0.001194 | 0.001190 | 0.001115 |
| zero_mat_test.test | RUN | 0.240342 | 0.886590 | 0.834131 | 0.001416 | 0.001120 | 0.001156 |
| zero_quat_test.test | RUN | 0.186857 | 0.431441 | 0.551605 | 0.001148 | 0.001169 | 0.001148 |
| identity_mat_test.test | RUN | 0.222021 | 0.653478 | 0.719919 | 0.001103 | 0.001213 | 0.001178 |
| identity_quat_test.test | RUN | 0.188016 | 0.420056 | 0.552256 | 0.001116 | 0.001198 | 0.001179 |
| col_test.test | RUN | 0.366134 | 1.380656 | 1.598068 | 0.001082 | 0.001144 | 0.001144 |
| col_mat_test.test | RUN | 0.231557 | 0.614735 | 0.747067 | 0.001367 | 0.001272 | 0.001173 |
| neg_col_test.test | RUN | 0.267915 | 0.868111 | 0.971110 | 0.001219 | 0.001187 | 0.001228 |
| neg_row_test.test | RUN | 0.270707 | 0.867737 | 0.965402 | 0.001085 | 0.001292 | 0.001109 |
| del_col_test.test | RUN | 0.281703 | 0.944393 | 1.011360 | 0.001290 | 0.001178 | 0.001236 |
| del_row_test.test | RUN | 0.279384 | 0.943090 | 1.007829 | 0.000977 | 0.001199 | 0.001145 |
| del_row_col_test.test | RUN | 0.395580 | 1.771560 | 1.834424 | 0.001267 | 0.001111 | 0.001302 |
| swap_cols_test.test | RUN | 0.493908 | 2.373184 | 2.256520 | 0.001150 | 0.001090 | 0.001276 |
| swap_rows_test.test | RUN | 0.547972 | 2.469779 | 2.288963 | 0.001386 | 0.001194 | 0.001175 |
| diag_test.test | RUN | 0.246490 | 0.631673 | 0.880703 | 0.001137 | 0.001270 | 0.001311 |
| diag_mat_test.test | RUN | 0.246460 | 0.620041 | 0.759064 | 0.001272 | 0.001328 | 0.001226 |
| row_test.test | RUN | 0.364327 | 1.378288 | 1.602592 | 0.001189 | 0.001155 | 0.001108 |
| row_mat_test.test | RUN | 0.230893 | 0.607072 | 0.740459 | 0.001225 | 0.001118 | 0.001279 |
| transpose_test.test | RUN | 0.285318 | 0.911203 | 1.014128 | 0.001202 | 0.001165 | 0.001129 |
| translation_test.test | RUN | 0.220866 | 0.572267 | 0.763308 | 0.001106 | 0.001201 | 0.001052 |
| translation_mat_test.test | RUN | 0.241035 | 0.581825 | 0.820391 | 0.001259 | 0.001095 | 0.001146 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.082158 | 0.171287 | 0.209914 | — | — | — |
| swizzle2_test2.test | RUN | 0.097741 | 0.250921 | 0.309924 | 0.001243 | 0.001149 | 0.001068 |
| swizzle2_test3.test | RUN | 0.099079 | 0.247999 | 0.304914 | 0.000965 | 0.001056 | 0.001237 |
| swizzle2_test4.test | RUN | 0.100090 | 0.246430 | 0.303511 | 0.001042 | 0.001186 | 0.001080 |
| swizzle2_test.test | RUN | 0.316439 | 0.688497 | 0.957002 | 0.001119 | 0.001198 | 0.001185 |
| swizzle3_test2.test | RUN | 0.111696 | 0.272429 | 0.337783 | 0.001417 | 0.001116 | 0.001253 |
| swizzle3_test3.test | RUN | 0.113522 | 0.265197 | 0.335219 | 0.001164 | 0.001142 | 0.001158 |
| swizzle3_test4.test | RUN | 0.113134 | 0.262585 | 0.338097 | 0.001060 | 0.001281 | 0.001132 |
| swizzle3_test.test | RUN | 0.320699 | 0.704060 | 0.954978 | 0.001127 | 0.001133 | 0.001175 |
| swizzle4_test2.test | RUN | 0.188706 | 0.377148 | 0.544611 | 0.001110 | 0.001140 | 0.001197 |
| swizzle4_test3.test | RUN | 0.184514 | 0.390170 | 0.543472 | 0.001119 | 0.001177 | 0.001087 |
| swizzle4_test4.test | RUN | 0.192537 | 0.373667 | 0.550033 | 0.001130 | 0.001217 | 0.001070 |
| swizzle4_test.test | RUN | 0.322331 | 0.760863 | 1.002990 | 0.001132 | 0.001263 | 0.001141 |
| deduce_scalar_test.test | COMPILE | 0.017185 | 0.035723 | 0.053909 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.124355 | 0.290842 | 0.368546 | 0.001173 | 0.001209 | 0.001004 |
| deduce_scalar_mv_test.test | RUN | 0.146228 | 0.332717 | 0.436342 | 0.001159 | 0.001136 | 0.001144 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.012446 | 0.023210 | 0.042788 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.013804 | 0.031555 | 0.049469 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.013604 | 0.030644 | 0.048332 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.014205 | 0.029921 | 0.045418 | — | — | — |
| interop_test.test | RUN | 0.147411 | 0.371664 | 0.618996 | 0.000532 | 0.000398 | 0.001144 |
| transform_test.test | RUN | 0.283910 | 0.615317 | 0.760419 | 0.000880 | 0.000817 | 0.000817 |
| projection_test.test | RUN | 0.201877 | 0.473216 | 0.585297 | 0.000878 | 0.000904 | 0.000827 |
| scalar_traits_test.test | COMPILE | 0.015047 | 0.033627 | 0.050764 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.984× | 0.982×, 0.985× | 0.999× |
| clang | 1.013× | 1.013×, 1.014× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000793s | 0.000778s | 0.000785s | byte equality observed |
| access_q_test.test | 10 | 0.000795s | 0.000814s | 0.000778s | byte equality observed |
| access_v_test.test | 10 | 0.000792s | 0.000793s | 0.000790s | byte equality observed |
| assign_test.test | 10 | 0.000782s | 0.000794s | 0.000801s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000786s | 0.000814s | 0.000829s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000810s | 0.000782s | 0.000831s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000787s | 0.000800s | 0.000806s | byte equality observed |
| col_mat_test.test | 10 | 0.000798s | 0.000802s | 0.000816s | byte equality observed |
| col_test.test | 10 | 0.000782s | 0.000802s | 0.000817s | byte equality observed |
| conjugate_test.test | 10 | 0.000781s | 0.000784s | 0.000817s | byte equality observed |
| convert_to_test.test | 10 | 0.000809s | 0.000802s | 0.000790s | byte equality observed |
| cross_test.test | 10 | 0.000783s | 0.000779s | 0.000800s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000804s | 0.000817s | 0.000787s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000792s | 0.000803s | 0.000807s | byte equality observed |
| del_col_test.test | 10 | 0.000788s | 0.000794s | 0.000803s | byte equality observed |
| del_row_col_test.test | 10 | 0.000804s | 0.000778s | 0.000786s | byte equality observed |
| del_row_test.test | 10 | 0.000804s | 0.000792s | 0.000801s | byte equality observed |
| determinant_test.test | 10 | 0.000817s | 0.000777s | 0.000800s | byte equality observed |
| diag_mat_test.test | 10 | 0.000806s | 0.000789s | 0.000788s | byte equality observed |
| diag_test.test | 10 | 0.000795s | 0.000788s | 0.000788s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000768s | 0.000814s | 0.000790s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000788s | 0.000775s | 0.000804s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000782s | 0.000790s | 0.000817s | byte equality observed |
| div_ms_test.test | 10 | 0.000805s | 0.000828s | 0.000825s | byte equality observed |
| div_qs_test.test | 10 | 0.000798s | 0.000819s | 0.000815s | byte equality observed |
| div_vs_test.test | 10 | 0.000815s | 0.000795s | 0.000806s | byte equality observed |
| dot_qq_test.test | 10 | 0.000786s | 0.000809s | 0.000808s | byte equality observed |
| dot_vv_test.test | 10 | 0.000806s | 0.000798s | 0.000795s | byte equality observed |
| eq_mm_test.test | 10 | 0.000799s | 0.000804s | 0.000812s | byte equality observed |
| eq_qq_test.test | 10 | 0.000789s | 0.000793s | 0.000822s | byte equality observed |
| eq_vv_test.test | 10 | 0.000793s | 0.000786s | 0.000790s | byte equality observed |
| identity_mat_test.test | 10 | 0.000796s | 0.000786s | 0.000802s | byte equality observed |
| identity_quat_test.test | 10 | 0.000787s | 0.000794s | 0.000779s | byte equality observed |
| interop_test.test | 10 | 0.000361s | 0.000362s | 0.000786s | byte equality observed |
| inverse_m_test.test | 10 | 0.000817s | 0.000821s | 0.000807s | byte equality observed |
| inverse_q_test.test | 10 | 0.000798s | 0.000802s | 0.000790s | byte equality observed |
| mag_q_test.test | 10 | 0.000799s | 0.000786s | 0.000785s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000799s | 0.000811s | 0.000783s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000793s | 0.000787s | 0.000780s | byte equality observed |
| mag_v_test.test | 10 | 0.000783s | 0.000790s | 0.000794s | byte equality observed |
| mat_index_test.test | 10 | 0.000785s | 0.000798s | 0.000773s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000790s | 0.000796s | 0.000788s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000758s | 0.000784s | 0.000775s | byte equality observed |
| math_test.test | 10 | 0.001193s | 0.001139s | 0.001040s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000787s | 0.000790s | 0.000797s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000759s | 0.000781s | 0.000794s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000788s | 0.000793s | 0.000798s | byte equality observed |
| minus_m_test.test | 10 | 0.000819s | 0.000783s | 0.000813s | byte equality observed |
| minus_mm_test.test | 10 | 0.000807s | 0.000784s | 0.000797s | byte equality observed |
| minus_q_test.test | 10 | 0.000786s | 0.000790s | 0.000801s | byte equality observed |
| minus_qq_test.test | 10 | 0.000768s | 0.000803s | 0.000796s | byte equality observed |
| minus_v_test.test | 10 | 0.000794s | 0.000782s | 0.000786s | byte equality observed |
| minus_vv_test.test | 10 | 0.000782s | 0.000797s | 0.000793s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000774s | 0.000796s | 0.000808s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000784s | 0.000786s | 0.000793s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000801s | 0.000794s | 0.000790s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000799s | 0.000787s | 0.000789s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000785s | 0.000794s | 0.000788s | byte equality observed |
| mul_mm_test.test | 10 | 0.000792s | 0.000778s | 0.000790s | byte equality observed |
| mul_ms_test.test | 10 | 0.000789s | 0.000757s | 0.000759s | byte equality observed |
| mul_mv_test.test | 10 | 0.000795s | 0.000794s | 0.000782s | byte equality observed |
| mul_qq_test.test | 10 | 0.000798s | 0.000778s | 0.000830s | byte equality observed |
| mul_qs_test.test | 10 | 0.000789s | 0.000792s | 0.000787s | byte equality observed |
| mul_qv_test.test | 10 | 0.000811s | 0.000817s | 0.000793s | byte equality observed |
| mul_sm_test.test | 10 | 0.000790s | 0.000836s | 0.000793s | byte equality observed |
| mul_sv_test.test | 10 | 0.000803s | 0.000820s | 0.000775s | byte equality observed |
| mul_vm_test.test | 10 | 0.000795s | 0.000805s | 0.000797s | byte equality observed |
| mul_vs_test.test | 10 | 0.000790s | 0.000766s | 0.000788s | byte equality observed |
| neg_col_test.test | 10 | 0.000793s | 0.000816s | 0.000784s | byte equality observed |
| neg_row_test.test | 10 | 0.000806s | 0.000825s | 0.000790s | byte equality observed |
| normalize_q_test.test | 10 | 0.000796s | 0.000785s | 0.000810s | byte equality observed |
| normalize_v_test.test | 10 | 0.000791s | 0.000792s | 0.000810s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000785s | 0.000805s | 0.000809s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000787s | 0.000789s | 0.000778s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000796s | 0.000797s | 0.000772s | byte equality observed |
| plus_mm_test.test | 10 | 0.000788s | 0.000831s | 0.000794s | byte equality observed |
| plus_qq_test.test | 10 | 0.000774s | 0.000775s | 0.000796s | byte equality observed |
| plus_vv_test.test | 10 | 0.000799s | 0.000796s | 0.000807s | byte equality observed |
| projection_test.test | 10 | 0.000784s | 0.000775s | 0.000794s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000796s | 0.000795s | 0.000802s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000790s | 0.000751s | 0.000763s | byte equality observed |
| rot_mat_test.test | 1 | 0.023060s | 0.022519s | 0.026022s | byte equality observed |
| rot_quat_test.test | 10 | 0.000740s | 0.000718s | 0.000752s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000747s | 0.000739s | 0.000760s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000809s | 0.000813s | 0.000813s | byte equality observed |
| roty_mat_test.test | 10 | 0.000809s | 0.000803s | 0.000780s | byte equality observed |
| roty_quat_test.test | 10 | 0.000815s | 0.000812s | 0.000816s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000826s | 0.000819s | 0.000781s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000822s | 0.000835s | 0.000813s | byte equality observed |
| row_mat_test.test | 10 | 0.000812s | 0.000804s | 0.000774s | byte equality observed |
| row_test.test | 10 | 0.000807s | 0.000801s | 0.000780s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000807s | 0.000808s | 0.000783s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000781s | 0.000839s | 0.000778s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000797s | 0.000798s | 0.000776s | byte equality observed |
| slerp_test.test | 2 | 0.010913s | 0.009359s | 0.009742s | byte equality observed |
| swap_cols_test.test | 10 | 0.000731s | 0.000713s | 0.000726s | byte equality observed |
| swap_rows_test.test | 10 | 0.000735s | 0.000766s | 0.000732s | byte equality observed |
| swizzle2_test.test | 10 | 0.000811s | 0.000783s | 0.000807s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000813s | 0.000798s | 0.000806s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000788s | 0.000751s | 0.000769s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000783s | 0.000797s | 0.000759s | byte equality observed |
| swizzle3_test.test | 10 | 0.000783s | 0.000766s | 0.000802s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000793s | 0.000786s | 0.000798s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000784s | 0.000761s | 0.000810s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000795s | 0.000775s | 0.000810s | byte equality observed |
| swizzle4_test.test | 10 | 0.000794s | 0.000798s | 0.000793s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000784s | 0.000781s | 0.000796s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000805s | 0.000803s | 0.000796s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000807s | 0.000822s | 0.000803s | byte equality observed |
| to_string_test.test | 10 | 0.000824s | 0.000802s | 0.000840s | byte equality observed |
| transform_test.test | 10 | 0.000808s | 0.000775s | 0.000810s | byte equality observed |
| translation_mat_test.test | 10 | 0.000780s | 0.000776s | 0.000769s | byte equality observed |
| translation_test.test | 10 | 0.000785s | 0.000758s | 0.000766s | byte equality observed |
| transpose_test.test | 10 | 0.000776s | 0.000782s | 0.000791s | byte equality observed |
| vec_index_test.test | 10 | 0.000791s | 0.000767s | 0.000811s | byte equality observed |
| vec_register_test.test | 10 | 0.000785s | 0.000809s | 0.000781s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000773s | 0.000799s | 0.000775s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000801s | 0.000801s | 0.000786s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000792s | 0.000798s | 0.000804s | byte equality observed |
| zero_mat_test.test | 10 | 0.000795s | 0.000832s | 0.000795s | byte equality observed |
| zero_quat_test.test | 10 | 0.000767s | 0.000832s | 0.000807s | byte equality observed |
| zero_vec_test.test | 10 | 0.000774s | 0.000778s | 0.000833s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
