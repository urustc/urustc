# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.202163 | 0.552248 | 0.597956 | 0.001525 | 0.001793 | 0.001525 |
| mat_traits_array_test.test | RUN | 0.149304 | 0.567169 | 0.453083 | 0.001231 | 0.001298 | 0.001319 |
| mat_traits_std_array_test.test | RUN | 0.155415 | 0.429901 | 0.470648 | 0.001301 | 0.001244 | 0.001221 |
| vec_traits_array_test.test | RUN | 0.134410 | 0.431743 | 0.394801 | 0.001082 | 0.001435 | 0.001111 |
| vec_traits_gnuc_test.test | RUN | 0.245358 | 0.516084 | 0.749348 | 0.001103 | 0.001486 | 0.001114 |
| vec_traits_std_array_test.test | RUN | 0.131915 | 0.335800 | 0.391151 | 0.001218 | 0.001198 | 0.001225 |
| quat_traits_array_test.test | RUN | 0.131906 | 0.446961 | 0.386079 | 0.001031 | 0.001094 | 0.001137 |
| quat_traits_std_array_test.test | RUN | 0.130570 | 0.328237 | 0.387982 | 0.001198 | 0.001217 | 0.001213 |
| access_m_test.test | RUN | 0.208020 | 0.801851 | 0.874546 | 0.001244 | 0.001375 | 0.001070 |
| access_m_fail1.test | COMPILE_FAIL | 0.019022 | 0.034656 | 0.057075 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019532 | 0.034899 | 0.060051 | — | — | — |
| access_q_test.test | RUN | 0.176588 | 0.419230 | 0.524945 | 0.001344 | 0.001345 | 0.001252 |
| access_q_fail.test | COMPILE_FAIL | 0.014595 | 0.027024 | 0.049507 | — | — | — |
| access_v_test.test | RUN | 0.179295 | 0.438535 | 0.510570 | 0.001193 | 0.001155 | 0.001093 |
| access_v_fail1.test | COMPILE_FAIL | 0.013114 | 0.024947 | 0.043075 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.012701 | 0.025304 | 0.044869 | — | — | — |
| assign_test.test | RUN | 0.272672 | 0.690443 | 0.953013 | 0.001270 | 0.001268 | 0.001240 |
| to_string_test.test | RUN | 0.328072 | 1.166256 | 5.621912 | 0.001111 | 0.001319 | 0.001324 |
| cmp_vv_test.test | RUN | 0.220206 | 0.555552 | 0.630066 | 0.001279 | 0.001211 | 0.001235 |
| cross_test.test | RUN | 0.221963 | 0.499077 | 0.627269 | 0.001153 | 0.001196 | 0.001080 |
| div_eq_vs_test.test | RUN | 0.207359 | 0.473782 | 0.611854 | 0.001339 | 0.001251 | 0.001172 |
| div_vs_test.test | RUN | 0.215397 | 0.574947 | 0.654429 | 0.001177 | 0.001235 | 0.001068 |
| dot_vv_test.test | RUN | 0.213675 | 0.508308 | 0.608626 | 0.001135 | 0.001336 | 0.001208 |
| eq_vv_test.test | RUN | 0.225567 | 0.581447 | 0.678659 | 0.001148 | 0.001204 | 0.001120 |
| mag_v_test.test | RUN | 0.205674 | 0.473838 | 0.569275 | 0.001281 | 0.001240 | 0.001150 |
| mag_sqr_v_test.test | RUN | 0.205034 | 0.466767 | 0.587053 | 0.001274 | 0.001342 | 0.001112 |
| minus_v_test.test | RUN | 0.208255 | 0.548959 | 0.636883 | 0.001101 | 0.001302 | 0.001087 |
| minus_eq_vv_test.test | RUN | 0.205391 | 0.533590 | 0.607997 | 0.001054 | 0.001213 | 0.001080 |
| minus_vv_test.test | RUN | 0.214063 | 0.583837 | 0.658494 | 0.001394 | 0.001138 | 0.001070 |
| mul_eq_vs_test.test | RUN | 0.204039 | 0.468700 | 0.598348 | 0.001131 | 0.001104 | 0.001144 |
| mul_vs_test.test | RUN | 0.213587 | 0.571546 | 0.655568 | 0.001153 | 0.001286 | 0.001128 |
| mul_sv_test.test | RUN | 0.213466 | 0.582481 | 0.658524 | 0.001058 | 0.001392 | 0.001148 |
| mul_vm_test.test | RUN | 0.293920 | 1.033099 | 0.989693 | 0.001065 | 0.001352 | 0.001435 |
| normalize_v_test.test | RUN | 0.217365 | 0.705446 | 0.670279 | 0.001197 | 0.001349 | 0.001290 |
| plus_eq_vv_test.test | RUN | 0.200951 | 0.538869 | 0.623095 | 0.001088 | 0.001144 | 0.001153 |
| plus_vv_test.test | RUN | 0.210220 | 0.584406 | 0.668115 | 0.000964 | 0.001417 | 0.001188 |
| scalar_cast_v_test.test | RUN | 0.193873 | 0.433786 | 0.579721 | 0.001098 | 0.001252 | 0.001281 |
| vec_index_test.test | RUN | 0.171982 | 0.443304 | 0.509121 | 0.001125 | 0.001187 | 0.001144 |
| vec_register_test.test | RUN | 0.113889 | 0.397180 | 0.374213 | 0.001380 | 0.001158 | 0.001229 |
| cmp_mm_test.test | RUN | 0.373329 | 1.278583 | 1.357236 | 0.001356 | 0.001125 | 0.001298 |
| determinant_test.test | RUN | 0.241468 | 0.657333 | 0.727545 | 0.001181 | 0.001239 | 0.001273 |
| div_eq_ms_test.test | RUN | 0.242369 | 0.601712 | 0.832205 | 0.001241 | 0.001094 | 0.001284 |
| div_ms_test.test | RUN | 0.279760 | 0.964909 | 1.005857 | 0.001227 | 0.001221 | 0.001257 |
| eq_mm_test.test | RUN | 0.350238 | 1.187448 | 1.305775 | 0.001291 | 0.001188 | 0.001309 |
| minus_m_test.test | RUN | 0.278175 | 0.945738 | 0.997221 | 0.001135 | 0.001266 | 0.001325 |
| minus_eq_mm_test.test | RUN | 0.262505 | 0.876981 | 0.915408 | 0.001182 | 0.001261 | 0.001177 |
| minus_mm_test.test | RUN | 0.294361 | 1.103553 | 1.068832 | 0.001165 | 0.001366 | 0.001192 |
| mul_eq_mm_test.test | RUN | 0.243026 | 0.820259 | 0.819128 | 0.001163 | 0.001320 | 0.001169 |
| mul_eq_ms_test.test | RUN | 0.239328 | 0.587958 | 0.831056 | 0.001196 | 0.001214 | 0.001075 |
| mul_mm_test.test | RUN | 0.369253 | 1.827393 | 1.323923 | 0.001301 | 0.001301 | 0.001176 |
| mul_ms_test.test | RUN | 0.284165 | 0.957649 | 1.027980 | 0.001199 | 0.001363 | 0.001060 |
| mul_sm_test.test | RUN | 0.284222 | 0.953801 | 1.050860 | 0.001164 | 0.001243 | 0.001188 |
| mul_mv_test.test | RUN | 0.296432 | 1.023066 | 1.054481 | 0.001159 | 0.001092 | 0.001502 |
| inverse_m_test.test | RUN | 0.402865 | 1.896102 | 1.479765 | 0.001314 | 0.001457 | 0.001322 |
| plus_eq_mm_test.test | RUN | 0.262779 | 0.872716 | 0.914665 | 0.001228 | 0.001223 | 0.001263 |
| plus_mm_test.test | RUN | 0.287343 | 1.113752 | 1.081836 | 0.001164 | 0.001266 | 0.001312 |
| scalar_cast_m_test.test | RUN | 0.223506 | 0.496880 | 0.673638 | 0.001178 | 0.001232 | 0.001393 |
| mat_index_test.test | RUN | 0.187795 | 0.472211 | 0.578493 | 0.001219 | 0.001337 | 0.001186 |
| cmp_qq_test.test | RUN | 0.192635 | 0.434952 | 0.566410 | 0.001132 | 0.001168 | 0.001318 |
| conjugate_test.test | RUN | 0.196798 | 0.455298 | 0.567646 | 0.001323 | 0.001399 | 0.001391 |
| normalize_q_test.test | RUN | 0.205459 | 0.500723 | 0.603638 | 0.001229 | 0.001184 | 0.001450 |
| div_eq_qs_test.test | RUN | 0.198094 | 0.421846 | 0.567576 | 0.001307 | 0.001147 | 0.001230 |
| div_qs_test.test | RUN | 0.197166 | 0.449090 | 0.582260 | 0.001280 | 0.001117 | 0.001360 |
| dot_qq_test.test | RUN | 0.205235 | 0.442614 | 0.581760 | 0.001229 | 0.001331 | 0.001264 |
| eq_qq_test.test | RUN | 0.198825 | 0.465135 | 0.587064 | 0.001277 | 0.001244 | 0.001255 |
| inverse_q_test.test | RUN | 0.243996 | 0.614733 | 0.743725 | 0.001121 | 0.001252 | 0.001300 |
| mag_q_test.test | RUN | 0.197785 | 0.457853 | 0.565064 | 0.001091 | 0.001226 | 0.001358 |
| mag_sqr_q_test.test | RUN | 0.192667 | 0.447145 | 0.565015 | 0.001264 | 0.001392 | 0.001391 |
| minus_q_test.test | RUN | 0.200180 | 0.456209 | 0.571823 | 0.001155 | 0.001181 | 0.001284 |
| minus_eq_qq_test.test | RUN | 0.198155 | 0.461083 | 0.572015 | 0.001280 | 0.001254 | 0.001190 |
| minus_qq_test.test | RUN | 0.196902 | 0.464901 | 0.581095 | 0.001213 | 0.001308 | 0.001309 |
| mul_eq_qs_test.test | RUN | 0.192735 | 0.426764 | 0.555020 | 0.001160 | 0.001228 | 0.001330 |
| mul_qs_test.test | RUN | 0.198663 | 0.453493 | 0.578526 | 0.001208 | 0.001439 | 0.001253 |
| mul_qv_test.test | RUN | 0.246117 | 0.621873 | 0.740028 | 0.001316 | 0.001337 | 0.001216 |
| mul_qq_test.test | RUN | 0.235162 | 0.624733 | 0.735916 | 0.000946 | 0.001222 | 0.001234 |
| mul_eq_qq_test.test | RUN | 0.237508 | 0.634109 | 0.715847 | 0.001151 | 0.001162 | 0.001325 |
| plus_eq_qq_test.test | RUN | 0.197369 | 0.453783 | 0.574881 | 0.001383 | 0.001278 | 0.001130 |
| plus_qq_test.test | RUN | 0.199100 | 0.463407 | 0.570590 | 0.001322 | 0.001268 | 0.001122 |
| scalar_cast_q_test.test | RUN | 0.196174 | 0.424924 | 0.556820 | 0.001174 | 0.001154 | 0.001144 |
| slerp_test.test | RUN | 0.212158 | 0.883509 | 0.679918 | 0.015214 | 0.012726 | 0.013335 |
| convert_to_test.test | RUN | 0.287559 | 0.812249 | 1.087246 | 0.001258 | 0.001314 | 0.001331 |
| rot_mat_test.test | RUN | 0.542268 | 3.767018 | 3.340309 | 0.031597 | 0.033100 | 0.034288 |
| rot_quat_test.test | RUN | 0.238205 | 0.734806 | 0.735333 | 0.001326 | 0.001368 | 0.001384 |
| rotx_mat_test.test | RUN | 0.270237 | 0.984610 | 0.969148 | 0.001453 | 0.001280 | 0.001291 |
| rotx_quat_test.test | RUN | 0.239814 | 0.626590 | 0.715106 | 0.001222 | 0.001242 | 0.001293 |
| roty_mat_test.test | RUN | 0.260219 | 0.975963 | 0.995289 | 0.001322 | 0.001280 | 0.001222 |
| roty_quat_test.test | RUN | 0.239077 | 0.624007 | 0.681881 | 0.001319 | 0.001228 | 0.001272 |
| rotz_mat_test.test | RUN | 0.269651 | 1.117451 | 1.017143 | 0.001147 | 0.001133 | 0.001328 |
| rotz_quat_test.test | RUN | 0.238264 | 0.628809 | 0.704167 | 0.001194 | 0.001273 | 0.001292 |
| zero_vec_test.test | RUN | 0.205186 | 0.542346 | 0.574400 | 0.001298 | 0.001487 | 0.001202 |
| zero_mat_test.test | RUN | 0.252046 | 0.896893 | 0.856775 | 0.001216 | 0.001280 | 0.001062 |
| zero_quat_test.test | RUN | 0.190333 | 0.450899 | 0.573708 | 0.001115 | 0.001232 | 0.001176 |
| identity_mat_test.test | RUN | 0.234522 | 0.658206 | 0.710927 | 0.001228 | 0.001114 | 0.001185 |
| identity_quat_test.test | RUN | 0.196771 | 0.431722 | 0.559488 | 0.001210 | 0.001246 | 0.001189 |
| col_test.test | RUN | 0.379318 | 1.414032 | 1.639210 | 0.001125 | 0.001214 | 0.001213 |
| col_mat_test.test | RUN | 0.240571 | 0.615099 | 0.769737 | 0.001334 | 0.001280 | 0.001305 |
| neg_col_test.test | RUN | 0.277177 | 0.884917 | 0.968652 | 0.001201 | 0.001387 | 0.001158 |
| neg_row_test.test | RUN | 0.286842 | 0.891512 | 0.968136 | 0.001153 | 0.001264 | 0.001194 |
| del_col_test.test | RUN | 0.290282 | 0.978738 | 1.033480 | 0.001229 | 0.001410 | 0.001327 |
| del_row_test.test | RUN | 0.292650 | 0.973419 | 1.001927 | 0.001167 | 0.001457 | 0.001254 |
| del_row_col_test.test | RUN | 0.418546 | 1.826142 | 1.854915 | 0.001281 | 0.001373 | 0.001203 |
| swap_cols_test.test | RUN | 0.518997 | 2.407986 | 2.312625 | 0.001234 | 0.001306 | 0.001293 |
| swap_rows_test.test | RUN | 0.546671 | 2.542504 | 2.265835 | 0.001277 | 0.001204 | 0.001217 |
| diag_test.test | RUN | 0.246344 | 0.651730 | 0.851925 | 0.001228 | 0.001298 | 0.001277 |
| diag_mat_test.test | RUN | 0.253656 | 0.645834 | 0.791489 | 0.001273 | 0.001277 | 0.001038 |
| row_test.test | RUN | 0.376172 | 1.420842 | 1.627689 | 0.001166 | 0.001268 | 0.001155 |
| row_mat_test.test | RUN | 0.238388 | 0.627997 | 0.740633 | 0.001335 | 0.001288 | 0.001139 |
| transpose_test.test | RUN | 0.290116 | 0.934206 | 1.029368 | 0.001148 | 0.001390 | 0.001107 |
| translation_test.test | RUN | 0.234007 | 0.596503 | 0.753964 | 0.001213 | 0.001178 | 0.001204 |
| translation_mat_test.test | RUN | 0.250364 | 0.597463 | 0.820739 | 0.001174 | 0.001254 | 0.001120 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.084988 | 0.173102 | 0.215521 | — | — | — |
| swizzle2_test2.test | RUN | 0.105152 | 0.253503 | 0.314873 | 0.001169 | 0.001291 | 0.001288 |
| swizzle2_test3.test | RUN | 0.103545 | 0.250966 | 0.308662 | 0.001153 | 0.001086 | 0.001148 |
| swizzle2_test4.test | RUN | 0.104984 | 0.252827 | 0.309428 | 0.001172 | 0.001281 | 0.001241 |
| swizzle2_test.test | RUN | 0.332796 | 0.705605 | 0.983771 | 0.001117 | 0.000968 | 0.001207 |
| swizzle3_test2.test | RUN | 0.116533 | 0.273285 | 0.349986 | 0.001200 | 0.001303 | 0.001144 |
| swizzle3_test3.test | RUN | 0.116297 | 0.273570 | 0.342282 | 0.001088 | 0.001087 | 0.001245 |
| swizzle3_test4.test | RUN | 0.118811 | 0.277856 | 0.343819 | 0.001106 | 0.001430 | 0.001078 |
| swizzle3_test.test | RUN | 0.329863 | 0.718372 | 0.988848 | 0.001293 | 0.001197 | 0.001270 |
| swizzle4_test2.test | RUN | 0.200713 | 0.389466 | 0.545314 | 0.001298 | 0.001217 | 0.001164 |
| swizzle4_test3.test | RUN | 0.195591 | 0.391705 | 0.547883 | 0.001241 | 0.001252 | 0.001152 |
| swizzle4_test4.test | RUN | 0.199941 | 0.398882 | 0.557984 | 0.001119 | 0.001221 | 0.001187 |
| swizzle4_test.test | RUN | 0.329099 | 0.774845 | 1.012292 | 0.001155 | 0.001319 | 0.001127 |
| deduce_scalar_test.test | COMPILE | 0.016955 | 0.037265 | 0.054779 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.123328 | 0.300483 | 0.371213 | 0.001332 | 0.001336 | 0.001145 |
| deduce_scalar_mv_test.test | RUN | 0.152989 | 0.336483 | 0.440518 | 0.001242 | 0.001221 | 0.001122 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013244 | 0.023657 | 0.040231 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014307 | 0.033035 | 0.049138 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.013270 | 0.031933 | 0.046480 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015063 | 0.031630 | 0.047824 | — | — | — |
| interop_test.test | RUN | 0.152596 | 0.391959 | 0.629214 | 0.000495 | 0.000378 | 0.001258 |
| transform_test.test | RUN | 0.275752 | 0.616524 | 0.751028 | 0.000895 | 0.000848 | 0.000828 |
| projection_test.test | RUN | 0.202558 | 0.482047 | 0.582033 | 0.000875 | 0.000867 | 0.000865 |
| scalar_traits_test.test | COMPILE | 0.015486 | 0.034143 | 0.050663 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.969×, 0.980× | 1.001× |
| clang | 1.020× | 1.020×, 1.019× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000805s | 0.000791s | 0.000784s | byte equality observed |
| access_q_test.test | 10 | 0.000832s | 0.000780s | 0.000788s | byte equality observed |
| access_v_test.test | 10 | 0.000808s | 0.000787s | 0.000820s | byte equality observed |
| assign_test.test | 10 | 0.000802s | 0.000789s | 0.000834s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000800s | 0.000797s | 0.000830s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000806s | 0.000791s | 0.000823s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000828s | 0.000811s | 0.000782s | byte equality observed |
| col_mat_test.test | 10 | 0.000813s | 0.000808s | 0.000792s | byte equality observed |
| col_test.test | 10 | 0.000810s | 0.000795s | 0.000796s | byte equality observed |
| conjugate_test.test | 10 | 0.000793s | 0.000823s | 0.000781s | byte equality observed |
| convert_to_test.test | 10 | 0.000808s | 0.000832s | 0.000812s | byte equality observed |
| cross_test.test | 10 | 0.000794s | 0.000775s | 0.000801s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000819s | 0.000808s | 0.000792s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000827s | 0.000798s | 0.000773s | byte equality observed |
| del_col_test.test | 10 | 0.000802s | 0.000802s | 0.000789s | byte equality observed |
| del_row_col_test.test | 10 | 0.000816s | 0.000769s | 0.000816s | byte equality observed |
| del_row_test.test | 10 | 0.000797s | 0.000789s | 0.000829s | byte equality observed |
| determinant_test.test | 10 | 0.000808s | 0.000817s | 0.000793s | byte equality observed |
| diag_mat_test.test | 10 | 0.000799s | 0.000797s | 0.000791s | byte equality observed |
| diag_test.test | 10 | 0.000807s | 0.000804s | 0.000805s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000796s | 0.000784s | 0.000798s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000798s | 0.000790s | 0.000807s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000811s | 0.000799s | 0.000820s | byte equality observed |
| div_ms_test.test | 10 | 0.000792s | 0.000812s | 0.000785s | byte equality observed |
| div_qs_test.test | 10 | 0.000783s | 0.000785s | 0.000809s | byte equality observed |
| div_vs_test.test | 10 | 0.000809s | 0.000799s | 0.000808s | byte equality observed |
| dot_qq_test.test | 10 | 0.000813s | 0.000812s | 0.000778s | byte equality observed |
| dot_vv_test.test | 10 | 0.000789s | 0.000758s | 0.000802s | byte equality observed |
| eq_mm_test.test | 10 | 0.000808s | 0.000783s | 0.000825s | byte equality observed |
| eq_qq_test.test | 10 | 0.000790s | 0.000814s | 0.000804s | byte equality observed |
| eq_vv_test.test | 10 | 0.000795s | 0.000781s | 0.000793s | byte equality observed |
| identity_mat_test.test | 10 | 0.000793s | 0.000784s | 0.000795s | byte equality observed |
| identity_quat_test.test | 10 | 0.000807s | 0.000795s | 0.000830s | byte equality observed |
| interop_test.test | 10 | 0.000361s | 0.000362s | 0.000803s | byte equality observed |
| inverse_m_test.test | 10 | 0.000823s | 0.000814s | 0.000824s | byte equality observed |
| inverse_q_test.test | 10 | 0.000798s | 0.000793s | 0.000813s | byte equality observed |
| mag_q_test.test | 10 | 0.000784s | 0.000803s | 0.000768s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000798s | 0.000795s | 0.000782s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000809s | 0.000783s | 0.000770s | byte equality observed |
| mag_v_test.test | 10 | 0.000800s | 0.000787s | 0.000782s | byte equality observed |
| mat_index_test.test | 10 | 0.000779s | 0.000788s | 0.000827s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000788s | 0.000804s | 0.000805s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000779s | 0.000772s | 0.000781s | byte equality observed |
| math_test.test | 10 | 0.001200s | 0.001134s | 0.001035s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000782s | 0.000775s | 0.000791s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000799s | 0.000771s | 0.000799s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000803s | 0.000799s | 0.000770s | byte equality observed |
| minus_m_test.test | 10 | 0.000788s | 0.000774s | 0.000768s | byte equality observed |
| minus_mm_test.test | 10 | 0.000817s | 0.000790s | 0.000768s | byte equality observed |
| minus_q_test.test | 10 | 0.000805s | 0.000788s | 0.000795s | byte equality observed |
| minus_qq_test.test | 10 | 0.000806s | 0.000793s | 0.000812s | byte equality observed |
| minus_v_test.test | 10 | 0.000817s | 0.000785s | 0.000826s | byte equality observed |
| minus_vv_test.test | 10 | 0.000806s | 0.000793s | 0.000815s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000829s | 0.000796s | 0.000815s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000803s | 0.000834s | 0.000775s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000796s | 0.000839s | 0.000795s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000806s | 0.000807s | 0.000783s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000801s | 0.000784s | 0.000806s | byte equality observed |
| mul_mm_test.test | 10 | 0.000822s | 0.000795s | 0.000846s | byte equality observed |
| mul_ms_test.test | 10 | 0.000803s | 0.000790s | 0.000825s | byte equality observed |
| mul_mv_test.test | 10 | 0.000779s | 0.000818s | 0.000782s | byte equality observed |
| mul_qq_test.test | 10 | 0.000787s | 0.000841s | 0.000794s | byte equality observed |
| mul_qs_test.test | 10 | 0.000785s | 0.000817s | 0.000788s | byte equality observed |
| mul_qv_test.test | 10 | 0.000811s | 0.000795s | 0.000800s | byte equality observed |
| mul_sm_test.test | 10 | 0.000802s | 0.000799s | 0.000773s | byte equality observed |
| mul_sv_test.test | 10 | 0.000783s | 0.000775s | 0.000785s | byte equality observed |
| mul_vm_test.test | 10 | 0.000789s | 0.000765s | 0.000772s | byte equality observed |
| mul_vs_test.test | 10 | 0.000787s | 0.000770s | 0.000777s | byte equality observed |
| neg_col_test.test | 10 | 0.000793s | 0.000775s | 0.000773s | byte equality observed |
| neg_row_test.test | 10 | 0.000803s | 0.000804s | 0.000812s | byte equality observed |
| normalize_q_test.test | 10 | 0.000819s | 0.000799s | 0.000840s | byte equality observed |
| normalize_v_test.test | 10 | 0.000808s | 0.000800s | 0.000852s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000783s | 0.000788s | 0.000824s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000796s | 0.000807s | 0.000822s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000797s | 0.000788s | 0.000820s | byte equality observed |
| plus_mm_test.test | 10 | 0.000811s | 0.000796s | 0.000801s | byte equality observed |
| plus_qq_test.test | 10 | 0.000812s | 0.000790s | 0.000810s | byte equality observed |
| plus_vv_test.test | 10 | 0.000778s | 0.000821s | 0.000820s | byte equality observed |
| projection_test.test | 10 | 0.000792s | 0.000821s | 0.000827s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000806s | 0.000809s | 0.000811s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000761s | 0.000762s | 0.000740s | byte equality observed |
| rot_mat_test.test | 1 | 0.023024s | 0.021989s | 0.026430s | byte equality observed |
| rot_quat_test.test | 10 | 0.000739s | 0.000741s | 0.000727s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000737s | 0.000769s | 0.000739s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000817s | 0.000772s | 0.000810s | byte equality observed |
| roty_mat_test.test | 10 | 0.000810s | 0.000787s | 0.000798s | byte equality observed |
| roty_quat_test.test | 10 | 0.000801s | 0.000803s | 0.000800s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000816s | 0.000792s | 0.000817s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000814s | 0.000801s | 0.000831s | byte equality observed |
| row_mat_test.test | 10 | 0.000820s | 0.000800s | 0.000817s | byte equality observed |
| row_test.test | 10 | 0.000816s | 0.000816s | 0.000829s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000803s | 0.000825s | 0.000814s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000795s | 0.000835s | 0.000839s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000795s | 0.000788s | 0.000807s | byte equality observed |
| slerp_test.test | 2 | 0.010987s | 0.009342s | 0.009998s | byte equality observed |
| swap_cols_test.test | 10 | 0.000719s | 0.000734s | 0.000713s | byte equality observed |
| swap_rows_test.test | 10 | 0.000731s | 0.000746s | 0.000736s | byte equality observed |
| swizzle2_test.test | 10 | 0.000790s | 0.000785s | 0.000801s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000793s | 0.000801s | 0.000824s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000818s | 0.000765s | 0.000836s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000821s | 0.000800s | 0.000819s | byte equality observed |
| swizzle3_test.test | 10 | 0.000804s | 0.000788s | 0.000809s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000803s | 0.000782s | 0.000818s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000811s | 0.000812s | 0.000811s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000811s | 0.000803s | 0.000792s | byte equality observed |
| swizzle4_test.test | 10 | 0.000825s | 0.000792s | 0.000788s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000809s | 0.000810s | 0.000811s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000798s | 0.000771s | 0.000788s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000794s | 0.000774s | 0.000781s | byte equality observed |
| to_string_test.test | 10 | 0.000837s | 0.000842s | 0.000805s | byte equality observed |
| transform_test.test | 10 | 0.000819s | 0.000796s | 0.000801s | byte equality observed |
| translation_mat_test.test | 10 | 0.000783s | 0.000799s | 0.000795s | byte equality observed |
| translation_test.test | 10 | 0.000788s | 0.000797s | 0.000795s | byte equality observed |
| transpose_test.test | 10 | 0.000773s | 0.000800s | 0.000799s | byte equality observed |
| vec_index_test.test | 10 | 0.000822s | 0.000783s | 0.000813s | byte equality observed |
| vec_register_test.test | 10 | 0.000787s | 0.000821s | 0.000829s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000793s | 0.000819s | 0.000824s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000794s | 0.000787s | 0.000781s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000792s | 0.000787s | 0.000774s | byte equality observed |
| zero_mat_test.test | 10 | 0.000808s | 0.000795s | 0.000799s | byte equality observed |
| zero_quat_test.test | 10 | 0.000828s | 0.000810s | 0.000772s | byte equality observed |
| zero_vec_test.test | 10 | 0.000832s | 0.000790s | 0.000789s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
