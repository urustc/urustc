# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.192442 | 0.549277 | 0.571865 | 0.001538 | 0.001618 | 0.001361 |
| mat_traits_array_test.test | RUN | 0.153461 | 0.551808 | 0.453288 | 0.001080 | 0.001169 | 0.000894 |
| mat_traits_std_array_test.test | RUN | 0.152118 | 0.420151 | 0.453399 | 0.001198 | 0.001232 | 0.001074 |
| vec_traits_array_test.test | RUN | 0.133538 | 0.423844 | 0.379550 | 0.001107 | 0.001282 | 0.000986 |
| vec_traits_gnuc_test.test | RUN | 0.242019 | 0.490429 | 0.720453 | 0.001150 | 0.001112 | 0.001051 |
| vec_traits_std_array_test.test | RUN | 0.131098 | 0.311100 | 0.381632 | 0.001117 | 0.001163 | 0.001144 |
| quat_traits_array_test.test | RUN | 0.130669 | 0.442691 | 0.376696 | 0.001237 | 0.001124 | 0.001077 |
| quat_traits_std_array_test.test | RUN | 0.127784 | 0.331946 | 0.371586 | 0.001021 | 0.001225 | 0.000988 |
| access_m_test.test | RUN | 0.212356 | 0.781648 | 0.835623 | 0.001314 | 0.001340 | 0.001019 |
| access_m_fail1.test | COMPILE_FAIL | 0.019267 | 0.034249 | 0.052284 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020370 | 0.032276 | 0.049376 | — | — | — |
| access_q_test.test | RUN | 0.173405 | 0.397598 | 0.515751 | 0.001058 | 0.001314 | 0.000982 |
| access_q_fail.test | COMPILE_FAIL | 0.014640 | 0.025306 | 0.042271 | — | — | — |
| access_v_test.test | RUN | 0.170998 | 0.418777 | 0.510223 | 0.001087 | 0.001245 | 0.000964 |
| access_v_fail1.test | COMPILE_FAIL | 0.012533 | 0.023718 | 0.038310 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014079 | 0.023752 | 0.036886 | — | — | — |
| assign_test.test | RUN | 0.258245 | 0.666189 | 0.938600 | 0.001296 | 0.001167 | 0.001037 |
| to_string_test.test | RUN | 0.322685 | 1.138046 | 5.439197 | 0.001193 | 0.001130 | 0.001142 |
| cmp_vv_test.test | RUN | 0.209619 | 0.546850 | 0.607367 | 0.001148 | 0.001206 | 0.001041 |
| cross_test.test | RUN | 0.208164 | 0.504577 | 0.601799 | 0.001233 | 0.001344 | 0.001052 |
| div_eq_vs_test.test | RUN | 0.200083 | 0.451929 | 0.602078 | 0.001120 | 0.001181 | 0.001169 |
| div_vs_test.test | RUN | 0.208311 | 0.575396 | 0.615960 | 0.001271 | 0.001183 | 0.000961 |
| dot_vv_test.test | RUN | 0.201009 | 0.502486 | 0.579469 | 0.001187 | 0.001266 | 0.001020 |
| eq_vv_test.test | RUN | 0.220990 | 0.569330 | 0.641693 | 0.001129 | 0.001353 | 0.001112 |
| mag_v_test.test | RUN | 0.197874 | 0.460812 | 0.585197 | 0.000889 | 0.001187 | 0.001048 |
| mag_sqr_v_test.test | RUN | 0.196179 | 0.463382 | 0.579793 | 0.001262 | 0.001187 | 0.001024 |
| minus_v_test.test | RUN | 0.206686 | 0.538802 | 0.625799 | 0.001272 | 0.001291 | 0.001101 |
| minus_eq_vv_test.test | RUN | 0.202417 | 0.524541 | 0.605195 | 0.001148 | 0.001122 | 0.000976 |
| minus_vv_test.test | RUN | 0.209400 | 0.567465 | 0.611806 | 0.001368 | 0.001240 | 0.001025 |
| mul_eq_vs_test.test | RUN | 0.198719 | 0.459549 | 0.603785 | 0.001249 | 0.001176 | 0.001016 |
| mul_vs_test.test | RUN | 0.207549 | 0.566616 | 0.647883 | 0.001213 | 0.001271 | 0.000981 |
| mul_sv_test.test | RUN | 0.208832 | 0.575978 | 0.613817 | 0.001128 | 0.001206 | 0.001084 |
| mul_vm_test.test | RUN | 0.282626 | 1.010372 | 1.003117 | 0.001222 | 0.001291 | 0.001071 |
| normalize_v_test.test | RUN | 0.213999 | 0.694564 | 0.662286 | 0.001323 | 0.001306 | 0.001040 |
| plus_eq_vv_test.test | RUN | 0.197534 | 0.534152 | 0.552757 | 0.001185 | 0.001150 | 0.001052 |
| plus_vv_test.test | RUN | 0.213236 | 0.570846 | 0.617163 | 0.001075 | 0.001162 | 0.000999 |
| scalar_cast_v_test.test | RUN | 0.194040 | 0.427314 | 0.547327 | 0.001123 | 0.001090 | 0.001011 |
| vec_index_test.test | RUN | 0.171159 | 0.429220 | 0.490917 | 0.001159 | 0.001205 | 0.001033 |
| vec_register_test.test | RUN | 0.115160 | 0.397592 | 0.361858 | 0.001335 | 0.001098 | 0.000978 |
| cmp_mm_test.test | RUN | 0.381572 | 1.260010 | 1.317165 | 0.001162 | 0.001139 | 0.001049 |
| determinant_test.test | RUN | 0.233563 | 0.646664 | 0.694149 | 0.001238 | 0.001244 | 0.001030 |
| div_eq_ms_test.test | RUN | 0.244054 | 0.584453 | 0.806369 | 0.001115 | 0.001112 | 0.001003 |
| div_ms_test.test | RUN | 0.280323 | 0.943566 | 0.967258 | 0.001096 | 0.001145 | 0.001061 |
| eq_mm_test.test | RUN | 0.345621 | 1.164581 | 1.266807 | 0.001351 | 0.001179 | 0.000987 |
| minus_m_test.test | RUN | 0.270278 | 0.918183 | 0.933039 | 0.001309 | 0.001129 | 0.001031 |
| minus_eq_mm_test.test | RUN | 0.259930 | 0.860290 | 0.881411 | 0.001105 | 0.001207 | 0.001006 |
| minus_mm_test.test | RUN | 0.289516 | 1.089070 | 1.017883 | 0.001152 | 0.001190 | 0.000981 |
| mul_eq_mm_test.test | RUN | 0.239210 | 0.799256 | 0.769095 | 0.001194 | 0.001163 | 0.001039 |
| mul_eq_ms_test.test | RUN | 0.238358 | 0.577601 | 0.797915 | 0.001028 | 0.001206 | 0.001068 |
| mul_mm_test.test | RUN | 0.366403 | 1.784313 | 1.305158 | 0.001171 | 0.001326 | 0.001030 |
| mul_ms_test.test | RUN | 0.288308 | 0.949290 | 0.995493 | 0.001205 | 0.001136 | 0.001067 |
| mul_sm_test.test | RUN | 0.284192 | 0.935763 | 0.983118 | 0.001235 | 0.001117 | 0.001049 |
| mul_mv_test.test | RUN | 0.294525 | 1.015622 | 1.001922 | 0.001225 | 0.001297 | 0.001034 |
| inverse_m_test.test | RUN | 0.404815 | 1.872387 | 1.432893 | 0.001287 | 0.001208 | 0.000985 |
| plus_eq_mm_test.test | RUN | 0.266622 | 0.857385 | 0.884816 | 0.001126 | 0.001165 | 0.001105 |
| plus_mm_test.test | RUN | 0.289331 | 1.096323 | 1.030965 | 0.001182 | 0.001159 | 0.000976 |
| scalar_cast_m_test.test | RUN | 0.218436 | 0.486478 | 0.632210 | 0.001172 | 0.001091 | 0.001043 |
| mat_index_test.test | RUN | 0.181342 | 0.467651 | 0.551134 | 0.001200 | 0.001220 | 0.001029 |
| cmp_qq_test.test | RUN | 0.193236 | 0.437008 | 0.529553 | 0.001234 | 0.001105 | 0.000997 |
| conjugate_test.test | RUN | 0.193574 | 0.441884 | 0.551827 | 0.001291 | 0.001180 | 0.000995 |
| normalize_q_test.test | RUN | 0.200383 | 0.501734 | 0.571307 | 0.001162 | 0.001238 | 0.001003 |
| div_eq_qs_test.test | RUN | 0.188853 | 0.419018 | 0.540760 | 0.001136 | 0.001321 | 0.001007 |
| div_qs_test.test | RUN | 0.189386 | 0.453814 | 0.556099 | 0.001216 | 0.001111 | 0.000964 |
| dot_qq_test.test | RUN | 0.193433 | 0.427456 | 0.555913 | 0.001240 | 0.001276 | 0.001002 |
| eq_qq_test.test | RUN | 0.196580 | 0.457112 | 0.557057 | 0.001219 | 0.001223 | 0.000998 |
| inverse_q_test.test | RUN | 0.237029 | 0.602311 | 0.704245 | 0.001202 | 0.001262 | 0.001107 |
| mag_q_test.test | RUN | 0.195430 | 0.447410 | 0.545456 | 0.001052 | 0.001070 | 0.001018 |
| mag_sqr_q_test.test | RUN | 0.197980 | 0.444053 | 0.547741 | 0.001206 | 0.001177 | 0.000913 |
| minus_q_test.test | RUN | 0.192091 | 0.440390 | 0.554534 | 0.001125 | 0.001274 | 0.001023 |
| minus_eq_qq_test.test | RUN | 0.194856 | 0.435240 | 0.550571 | 0.001144 | 0.001164 | 0.001050 |
| minus_qq_test.test | RUN | 0.196317 | 0.458328 | 0.559623 | 0.001196 | 0.001085 | 0.001041 |
| mul_eq_qs_test.test | RUN | 0.197817 | 0.413298 | 0.547620 | 0.001332 | 0.001264 | 0.001028 |
| mul_qs_test.test | RUN | 0.195955 | 0.445369 | 0.548406 | 0.001210 | 0.001283 | 0.001020 |
| mul_qv_test.test | RUN | 0.240265 | 0.609995 | 0.723150 | 0.001096 | 0.001232 | 0.001104 |
| mul_qq_test.test | RUN | 0.235792 | 0.619306 | 0.703614 | 0.001113 | 0.001204 | 0.001049 |
| mul_eq_qq_test.test | RUN | 0.228800 | 0.624889 | 0.691974 | 0.001182 | 0.001099 | 0.001037 |
| plus_eq_qq_test.test | RUN | 0.188949 | 0.430626 | 0.544843 | 0.001225 | 0.001258 | 0.001049 |
| plus_qq_test.test | RUN | 0.195692 | 0.455166 | 0.561910 | 0.001212 | 0.001232 | 0.001066 |
| scalar_cast_q_test.test | RUN | 0.191681 | 0.418507 | 0.539972 | 0.001167 | 0.001152 | 0.001173 |
| slerp_test.test | RUN | 0.214564 | 0.885700 | 0.666810 | 0.015264 | 0.012757 | 0.013163 |
| convert_to_test.test | RUN | 0.284926 | 0.791642 | 1.045243 | 0.001261 | 0.001230 | 0.001029 |
| rot_mat_test.test | RUN | 0.539659 | 3.704252 | 3.235912 | 0.032602 | 0.032904 | 0.033519 |
| rot_quat_test.test | RUN | 0.235726 | 0.728183 | 0.697330 | 0.001220 | 0.001376 | 0.001033 |
| rotx_mat_test.test | RUN | 0.263303 | 0.973342 | 0.942213 | 0.001162 | 0.001228 | 0.001163 |
| rotx_quat_test.test | RUN | 0.228569 | 0.615501 | 0.672214 | 0.001111 | 0.001143 | 0.001029 |
| roty_mat_test.test | RUN | 0.261449 | 0.965211 | 0.931477 | 0.001325 | 0.001224 | 0.001119 |
| roty_quat_test.test | RUN | 0.230366 | 0.609358 | 0.666146 | 0.001375 | 0.001170 | 0.001127 |
| rotz_mat_test.test | RUN | 0.267139 | 1.096701 | 0.955954 | 0.001139 | 0.001140 | 0.001115 |
| rotz_quat_test.test | RUN | 0.235783 | 0.619545 | 0.664982 | 0.001160 | 0.001220 | 0.001054 |
| zero_vec_test.test | RUN | 0.203893 | 0.526646 | 0.572747 | 0.001246 | 0.001145 | 0.001084 |
| zero_mat_test.test | RUN | 0.246543 | 0.892477 | 0.822810 | 0.001247 | 0.001111 | 0.001006 |
| zero_quat_test.test | RUN | 0.191245 | 0.439159 | 0.548304 | 0.001101 | 0.001178 | 0.001038 |
| identity_mat_test.test | RUN | 0.227056 | 0.664447 | 0.682162 | 0.001122 | 0.001074 | 0.000998 |
| identity_quat_test.test | RUN | 0.190090 | 0.416642 | 0.541488 | 0.001234 | 0.001281 | 0.000940 |
| col_test.test | RUN | 0.375273 | 1.384734 | 1.567308 | 0.001208 | 0.001256 | 0.001003 |
| col_mat_test.test | RUN | 0.243309 | 0.609993 | 0.736173 | 0.001256 | 0.001303 | 0.001041 |
| neg_col_test.test | RUN | 0.275587 | 0.858658 | 0.949967 | 0.001270 | 0.001318 | 0.001166 |
| neg_row_test.test | RUN | 0.277203 | 0.880808 | 0.950666 | 0.001085 | 0.001212 | 0.001082 |
| del_col_test.test | RUN | 0.285691 | 0.970047 | 0.971660 | 0.001222 | 0.001205 | 0.001088 |
| del_row_test.test | RUN | 0.287766 | 0.936311 | 0.976583 | 0.001234 | 0.001343 | 0.001009 |
| del_row_col_test.test | RUN | 0.411496 | 1.773716 | 1.823619 | 0.001215 | 0.001216 | 0.001059 |
| swap_cols_test.test | RUN | 0.514680 | 2.409977 | 2.227816 | 0.001285 | 0.001266 | 0.001030 |
| swap_rows_test.test | RUN | 0.548259 | 2.497981 | 2.201002 | 0.001214 | 0.001294 | 0.001062 |
| diag_test.test | RUN | 0.248828 | 0.650456 | 0.835000 | 0.001150 | 0.001207 | 0.001142 |
| diag_mat_test.test | RUN | 0.249538 | 0.626617 | 0.732843 | 0.001095 | 0.001171 | 0.001014 |
| row_test.test | RUN | 0.370204 | 1.359489 | 1.548038 | 0.001194 | 0.001162 | 0.001006 |
| row_mat_test.test | RUN | 0.243042 | 0.593450 | 0.731557 | 0.001312 | 0.001192 | 0.001102 |
| transpose_test.test | RUN | 0.286648 | 0.927101 | 0.996135 | 0.001259 | 0.001150 | 0.001001 |
| translation_test.test | RUN | 0.224940 | 0.585846 | 0.740216 | 0.001116 | 0.001193 | 0.000963 |
| translation_mat_test.test | RUN | 0.250625 | 0.593536 | 0.795717 | 0.001389 | 0.001140 | 0.001001 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.083558 | 0.166994 | 0.205195 | — | — | — |
| swizzle2_test2.test | RUN | 0.103221 | 0.252866 | 0.303007 | 0.001148 | 0.001222 | 0.000984 |
| swizzle2_test3.test | RUN | 0.102436 | 0.250183 | 0.299445 | 0.001138 | 0.001168 | 0.001016 |
| swizzle2_test4.test | RUN | 0.102560 | 0.249286 | 0.298955 | 0.001001 | 0.001297 | 0.001021 |
| swizzle2_test.test | RUN | 0.331435 | 0.691855 | 0.943588 | 0.001123 | 0.001213 | 0.001059 |
| swizzle3_test2.test | RUN | 0.115516 | 0.273226 | 0.340025 | 0.001062 | 0.001242 | 0.001047 |
| swizzle3_test3.test | RUN | 0.113803 | 0.273468 | 0.321922 | 0.001089 | 0.001094 | 0.000952 |
| swizzle3_test4.test | RUN | 0.114780 | 0.265033 | 0.332091 | 0.001087 | 0.001278 | 0.001045 |
| swizzle3_test.test | RUN | 0.326191 | 0.703729 | 0.944237 | 0.001205 | 0.001253 | 0.000976 |
| swizzle4_test2.test | RUN | 0.190321 | 0.379410 | 0.532164 | 0.001030 | 0.001259 | 0.000968 |
| swizzle4_test3.test | RUN | 0.193460 | 0.391468 | 0.533982 | 0.001138 | 0.001149 | 0.000978 |
| swizzle4_test4.test | RUN | 0.198161 | 0.383924 | 0.535906 | 0.001101 | 0.001126 | 0.000976 |
| swizzle4_test.test | RUN | 0.332665 | 0.776762 | 0.987476 | 0.001204 | 0.001293 | 0.001003 |
| deduce_scalar_test.test | COMPILE | 0.015889 | 0.036831 | 0.049612 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.125154 | 0.302198 | 0.366840 | 0.001500 | 0.001064 | 0.001013 |
| deduce_scalar_mv_test.test | RUN | 0.149306 | 0.334326 | 0.424181 | 0.001219 | 0.001127 | 0.001020 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013150 | 0.022820 | 0.037617 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.013946 | 0.032525 | 0.042417 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.014441 | 0.031569 | 0.041265 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015427 | 0.032565 | 0.043395 | — | — | — |
| interop_test.test | RUN | 0.153472 | 0.431151 | 0.543919 | 0.000391 | 0.000535 | 0.000721 |
| transform_test.test | RUN | 0.296431 | 0.608904 | 0.828937 | 0.000862 | 0.000834 | 0.000725 |
| projection_test.test | RUN | 0.208465 | 0.483838 | 0.558513 | 0.000868 | 0.000889 | 0.000772 |
| scalar_traits_test.test | COMPILE | 0.016030 | 0.032786 | 0.046573 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.991×, 0.996× | 1.001× |
| clang | 1.019× | 1.022×, 1.015× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000780s | 0.000807s | 0.000790s | byte equality observed |
| access_q_test.test | 10 | 0.000787s | 0.000802s | 0.000788s | byte equality observed |
| access_v_test.test | 10 | 0.000775s | 0.000793s | 0.000776s | byte equality observed |
| assign_test.test | 10 | 0.000786s | 0.000835s | 0.000768s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000794s | 0.000850s | 0.000784s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000786s | 0.000805s | 0.000832s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000787s | 0.000783s | 0.000786s | byte equality observed |
| col_mat_test.test | 10 | 0.000787s | 0.000792s | 0.000788s | byte equality observed |
| col_test.test | 10 | 0.000771s | 0.000821s | 0.000806s | byte equality observed |
| conjugate_test.test | 10 | 0.000797s | 0.000797s | 0.000816s | byte equality observed |
| convert_to_test.test | 10 | 0.000782s | 0.000781s | 0.000791s | byte equality observed |
| cross_test.test | 10 | 0.000754s | 0.000774s | 0.000795s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000793s | 0.000772s | 0.000770s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000808s | 0.000783s | 0.000780s | byte equality observed |
| del_col_test.test | 10 | 0.000789s | 0.000807s | 0.000804s | byte equality observed |
| del_row_col_test.test | 10 | 0.000789s | 0.000812s | 0.000795s | byte equality observed |
| del_row_test.test | 10 | 0.000804s | 0.000794s | 0.000777s | byte equality observed |
| determinant_test.test | 10 | 0.000814s | 0.000788s | 0.000815s | byte equality observed |
| diag_mat_test.test | 10 | 0.000779s | 0.000784s | 0.000823s | byte equality observed |
| diag_test.test | 10 | 0.000792s | 0.000782s | 0.000815s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000769s | 0.000783s | 0.000833s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000797s | 0.000786s | 0.000829s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000785s | 0.000781s | 0.000805s | byte equality observed |
| div_ms_test.test | 10 | 0.000771s | 0.000797s | 0.000817s | byte equality observed |
| div_qs_test.test | 10 | 0.000789s | 0.000813s | 0.000831s | byte equality observed |
| div_vs_test.test | 10 | 0.000808s | 0.000830s | 0.000796s | byte equality observed |
| dot_qq_test.test | 10 | 0.000802s | 0.000793s | 0.000799s | byte equality observed |
| dot_vv_test.test | 10 | 0.000786s | 0.000791s | 0.000786s | byte equality observed |
| eq_mm_test.test | 10 | 0.000802s | 0.000797s | 0.000811s | byte equality observed |
| eq_qq_test.test | 10 | 0.000772s | 0.000786s | 0.000795s | byte equality observed |
| eq_vv_test.test | 10 | 0.000792s | 0.000818s | 0.000761s | byte equality observed |
| identity_mat_test.test | 10 | 0.000804s | 0.000792s | 0.000787s | byte equality observed |
| identity_quat_test.test | 10 | 0.000779s | 0.000800s | 0.000790s | byte equality observed |
| interop_test.test | 10 | 0.000375s | 0.000363s | 0.000761s | byte equality observed |
| inverse_m_test.test | 10 | 0.000821s | 0.000829s | 0.000827s | byte equality observed |
| inverse_q_test.test | 10 | 0.000812s | 0.000771s | 0.000810s | byte equality observed |
| mag_q_test.test | 10 | 0.000795s | 0.000779s | 0.000784s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000797s | 0.000790s | 0.000809s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000784s | 0.000780s | 0.000798s | byte equality observed |
| mag_v_test.test | 10 | 0.000796s | 0.000797s | 0.000794s | byte equality observed |
| mat_index_test.test | 10 | 0.000792s | 0.000811s | 0.000811s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000773s | 0.000779s | 0.000819s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000758s | 0.000781s | 0.000772s | byte equality observed |
| math_test.test | 10 | 0.001186s | 0.001146s | 0.001038s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000782s | 0.000809s | 0.000802s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000807s | 0.000812s | 0.000780s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000784s | 0.000789s | 0.000796s | byte equality observed |
| minus_m_test.test | 10 | 0.000776s | 0.000808s | 0.000777s | byte equality observed |
| minus_mm_test.test | 10 | 0.000789s | 0.000786s | 0.000784s | byte equality observed |
| minus_q_test.test | 10 | 0.000781s | 0.000780s | 0.000775s | byte equality observed |
| minus_qq_test.test | 10 | 0.000784s | 0.000791s | 0.000800s | byte equality observed |
| minus_v_test.test | 10 | 0.000782s | 0.000788s | 0.000804s | byte equality observed |
| minus_vv_test.test | 10 | 0.000784s | 0.000816s | 0.000782s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000802s | 0.000807s | 0.000780s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000809s | 0.000775s | 0.000780s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000812s | 0.000816s | 0.000795s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000794s | 0.000836s | 0.000749s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000757s | 0.000783s | 0.000787s | byte equality observed |
| mul_mm_test.test | 10 | 0.000785s | 0.000814s | 0.000832s | byte equality observed |
| mul_ms_test.test | 10 | 0.000783s | 0.000817s | 0.000827s | byte equality observed |
| mul_mv_test.test | 10 | 0.000783s | 0.000811s | 0.000780s | byte equality observed |
| mul_qq_test.test | 10 | 0.000807s | 0.000790s | 0.000793s | byte equality observed |
| mul_qs_test.test | 10 | 0.000784s | 0.000818s | 0.000788s | byte equality observed |
| mul_qv_test.test | 10 | 0.000791s | 0.000821s | 0.000787s | byte equality observed |
| mul_sm_test.test | 10 | 0.000782s | 0.000804s | 0.000784s | byte equality observed |
| mul_sv_test.test | 10 | 0.000770s | 0.000792s | 0.000756s | byte equality observed |
| mul_vm_test.test | 10 | 0.000792s | 0.000776s | 0.000766s | byte equality observed |
| mul_vs_test.test | 10 | 0.000782s | 0.000801s | 0.000793s | byte equality observed |
| neg_col_test.test | 10 | 0.000801s | 0.000809s | 0.000801s | byte equality observed |
| neg_row_test.test | 10 | 0.000802s | 0.000795s | 0.000799s | byte equality observed |
| normalize_q_test.test | 10 | 0.000805s | 0.000787s | 0.000768s | byte equality observed |
| normalize_v_test.test | 10 | 0.000798s | 0.000823s | 0.000780s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000775s | 0.000804s | 0.000782s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000794s | 0.000786s | 0.000788s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000797s | 0.000799s | 0.000778s | byte equality observed |
| plus_mm_test.test | 10 | 0.000772s | 0.000784s | 0.000789s | byte equality observed |
| plus_qq_test.test | 10 | 0.000772s | 0.000792s | 0.000773s | byte equality observed |
| plus_vv_test.test | 10 | 0.000798s | 0.000801s | 0.000779s | byte equality observed |
| projection_test.test | 10 | 0.000781s | 0.000806s | 0.000781s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000776s | 0.000804s | 0.000796s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000767s | 0.000778s | 0.000765s | byte equality observed |
| rot_mat_test.test | 1 | 0.023287s | 0.021947s | 0.026129s | byte equality observed |
| rot_quat_test.test | 10 | 0.000715s | 0.000744s | 0.000753s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000728s | 0.000750s | 0.000741s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000779s | 0.000816s | 0.000780s | byte equality observed |
| roty_mat_test.test | 10 | 0.000809s | 0.000824s | 0.000812s | byte equality observed |
| roty_quat_test.test | 10 | 0.000791s | 0.000790s | 0.000811s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000803s | 0.000836s | 0.000814s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000797s | 0.000815s | 0.000844s | byte equality observed |
| row_mat_test.test | 10 | 0.000775s | 0.000810s | 0.000833s | byte equality observed |
| row_test.test | 10 | 0.000794s | 0.000834s | 0.000809s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000801s | 0.000792s | 0.000807s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000767s | 0.000802s | 0.000816s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000776s | 0.000803s | 0.000785s | byte equality observed |
| slerp_test.test | 2 | 0.010824s | 0.009284s | 0.009624s | byte equality observed |
| swap_cols_test.test | 10 | 0.000733s | 0.000730s | 0.000722s | byte equality observed |
| swap_rows_test.test | 10 | 0.000737s | 0.000781s | 0.000739s | byte equality observed |
| swizzle2_test.test | 10 | 0.000779s | 0.000786s | 0.000780s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000793s | 0.000807s | 0.000802s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000796s | 0.000797s | 0.000790s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000785s | 0.000791s | 0.000833s | byte equality observed |
| swizzle3_test.test | 10 | 0.000786s | 0.000805s | 0.000784s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000785s | 0.000824s | 0.000813s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000796s | 0.000844s | 0.000798s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000795s | 0.000835s | 0.000807s | byte equality observed |
| swizzle4_test.test | 10 | 0.000784s | 0.000829s | 0.000806s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000790s | 0.000811s | 0.000770s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000770s | 0.000790s | 0.000792s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000780s | 0.000800s | 0.000814s | byte equality observed |
| to_string_test.test | 10 | 0.000817s | 0.000822s | 0.000849s | byte equality observed |
| transform_test.test | 10 | 0.000802s | 0.000773s | 0.000793s | byte equality observed |
| translation_mat_test.test | 10 | 0.000805s | 0.000795s | 0.000785s | byte equality observed |
| translation_test.test | 10 | 0.000817s | 0.000796s | 0.000810s | byte equality observed |
| transpose_test.test | 10 | 0.000775s | 0.000793s | 0.000799s | byte equality observed |
| vec_index_test.test | 10 | 0.000801s | 0.000815s | 0.000808s | byte equality observed |
| vec_register_test.test | 10 | 0.000802s | 0.000786s | 0.000809s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000770s | 0.000788s | 0.000794s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000788s | 0.000802s | 0.000803s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000825s | 0.000776s | 0.000801s | byte equality observed |
| zero_mat_test.test | 10 | 0.000773s | 0.000808s | 0.000784s | byte equality observed |
| zero_quat_test.test | 10 | 0.000787s | 0.000802s | 0.000800s | byte equality observed |
| zero_vec_test.test | 10 | 0.000804s | 0.000796s | 0.000811s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
