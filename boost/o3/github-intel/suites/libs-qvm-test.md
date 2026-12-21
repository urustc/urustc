# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.199447 | 0.570535 | 0.583933 | 0.001558 | 0.001694 | 0.001387 |
| mat_traits_array_test.test | RUN | 0.155489 | 0.561991 | 0.454751 | 0.001322 | 0.001154 | 0.001094 |
| mat_traits_std_array_test.test | RUN | 0.156653 | 0.424393 | 0.463851 | 0.001115 | 0.001282 | 0.001016 |
| vec_traits_array_test.test | RUN | 0.128385 | 0.430604 | 0.391465 | 0.001068 | 0.001592 | 0.000990 |
| vec_traits_gnuc_test.test | RUN | 0.251473 | 0.518184 | 0.723704 | 0.001229 | 0.001151 | 0.001019 |
| vec_traits_std_array_test.test | RUN | 0.133411 | 0.331654 | 0.385179 | 0.001202 | 0.001480 | 0.001048 |
| quat_traits_array_test.test | RUN | 0.130951 | 0.463090 | 0.379947 | 0.001207 | 0.001283 | 0.000966 |
| quat_traits_std_array_test.test | RUN | 0.132951 | 0.341637 | 0.377820 | 0.001094 | 0.001295 | 0.001031 |
| access_m_test.test | RUN | 0.211346 | 0.809340 | 0.868398 | 0.001326 | 0.001341 | 0.001093 |
| access_m_fail1.test | COMPILE_FAIL | 0.020046 | 0.035045 | 0.054993 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019673 | 0.033280 | 0.050864 | — | — | — |
| access_q_test.test | RUN | 0.175615 | 0.414090 | 0.521633 | 0.001178 | 0.001490 | 0.001031 |
| access_q_fail.test | COMPILE_FAIL | 0.015192 | 0.028587 | 0.044921 | — | — | — |
| access_v_test.test | RUN | 0.178153 | 0.435317 | 0.511298 | 0.000918 | 0.001124 | 0.001069 |
| access_v_fail1.test | COMPILE_FAIL | 0.012948 | 0.025796 | 0.039018 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013973 | 0.025825 | 0.038342 | — | — | — |
| assign_test.test | RUN | 0.263724 | 0.675441 | 0.948541 | 0.001422 | 0.001465 | 0.001165 |
| to_string_test.test | RUN | 0.321591 | 1.180755 | 5.554004 | 0.001029 | 0.001318 | 0.001194 |
| cmp_vv_test.test | RUN | 0.215054 | 0.557510 | 0.615641 | 0.001162 | 0.001470 | 0.001086 |
| cross_test.test | RUN | 0.207931 | 0.509342 | 0.619748 | 0.001202 | 0.001514 | 0.000999 |
| div_eq_vs_test.test | RUN | 0.198284 | 0.480006 | 0.607175 | 0.001411 | 0.001238 | 0.001066 |
| div_vs_test.test | RUN | 0.205997 | 0.590436 | 0.637272 | 0.001221 | 0.001365 | 0.001110 |
| dot_vv_test.test | RUN | 0.202847 | 0.526798 | 0.595146 | 0.001238 | 0.001208 | 0.001088 |
| eq_vv_test.test | RUN | 0.223695 | 0.590167 | 0.669717 | 0.001090 | 0.001329 | 0.001079 |
| mag_v_test.test | RUN | 0.203876 | 0.484624 | 0.553367 | 0.001312 | 0.001137 | 0.000995 |
| mag_sqr_v_test.test | RUN | 0.197119 | 0.476170 | 0.571222 | 0.001186 | 0.001196 | 0.000989 |
| minus_v_test.test | RUN | 0.200395 | 0.556948 | 0.631831 | 0.001094 | 0.001181 | 0.001073 |
| minus_eq_vv_test.test | RUN | 0.201148 | 0.541313 | 0.609518 | 0.001152 | 0.001302 | 0.001101 |
| minus_vv_test.test | RUN | 0.212339 | 0.587075 | 0.627658 | 0.001254 | 0.001212 | 0.000946 |
| mul_eq_vs_test.test | RUN | 0.205140 | 0.466706 | 0.591530 | 0.001198 | 0.001380 | 0.001144 |
| mul_vs_test.test | RUN | 0.210715 | 0.591856 | 0.652660 | 0.001316 | 0.001434 | 0.001122 |
| mul_sv_test.test | RUN | 0.212603 | 0.593400 | 0.658133 | 0.001041 | 0.001226 | 0.001025 |
| mul_vm_test.test | RUN | 0.298517 | 1.054964 | 0.967856 | 0.001120 | 0.001488 | 0.001040 |
| normalize_v_test.test | RUN | 0.219726 | 0.721223 | 0.667575 | 0.001189 | 0.001505 | 0.000969 |
| plus_eq_vv_test.test | RUN | 0.201242 | 0.542032 | 0.610618 | 0.001325 | 0.001172 | 0.001054 |
| plus_vv_test.test | RUN | 0.212489 | 0.593161 | 0.664720 | 0.001105 | 0.001276 | 0.001000 |
| scalar_cast_v_test.test | RUN | 0.194934 | 0.435808 | 0.575001 | 0.000869 | 0.001249 | 0.001010 |
| vec_index_test.test | RUN | 0.172187 | 0.448519 | 0.493114 | 0.001287 | 0.001330 | 0.001048 |
| vec_register_test.test | RUN | 0.116712 | 0.405080 | 0.361349 | 0.001186 | 0.001196 | 0.001058 |
| cmp_mm_test.test | RUN | 0.376006 | 1.302384 | 1.343211 | 0.001328 | 0.001426 | 0.001175 |
| determinant_test.test | RUN | 0.236507 | 0.664376 | 0.713422 | 0.001146 | 0.001202 | 0.001180 |
| div_eq_ms_test.test | RUN | 0.240856 | 0.609331 | 0.813793 | 0.001087 | 0.001204 | 0.000977 |
| div_ms_test.test | RUN | 0.281360 | 0.978759 | 0.988432 | 0.001217 | 0.001296 | 0.001091 |
| eq_mm_test.test | RUN | 0.352287 | 1.212266 | 1.265409 | 0.001168 | 0.001287 | 0.001100 |
| minus_m_test.test | RUN | 0.277844 | 0.970171 | 0.970136 | 0.001013 | 0.001400 | 0.001170 |
| minus_eq_mm_test.test | RUN | 0.258997 | 0.884852 | 0.877997 | 0.001167 | 0.001502 | 0.001051 |
| minus_mm_test.test | RUN | 0.292123 | 1.140742 | 1.052869 | 0.001092 | 0.001393 | 0.001026 |
| mul_eq_mm_test.test | RUN | 0.242100 | 0.827436 | 0.794915 | 0.001188 | 0.001216 | 0.001147 |
| mul_eq_ms_test.test | RUN | 0.241210 | 0.591302 | 0.812780 | 0.001190 | 0.001223 | 0.001102 |
| mul_mm_test.test | RUN | 0.363906 | 1.842524 | 1.324619 | 0.001098 | 0.001301 | 0.001068 |
| mul_ms_test.test | RUN | 0.283117 | 0.983166 | 1.016564 | 0.001139 | 0.001319 | 0.001122 |
| mul_sm_test.test | RUN | 0.283312 | 0.961298 | 1.011959 | 0.001285 | 0.001227 | 0.001089 |
| mul_mv_test.test | RUN | 0.300790 | 1.033714 | 1.021270 | 0.001200 | 0.001253 | 0.001053 |
| inverse_m_test.test | RUN | 0.401078 | 1.901922 | 1.458856 | 0.001265 | 0.001194 | 0.001077 |
| plus_eq_mm_test.test | RUN | 0.262441 | 0.874815 | 0.897511 | 0.001140 | 0.001118 | 0.001184 |
| plus_mm_test.test | RUN | 0.294218 | 1.117215 | 1.035529 | 0.001365 | 0.001252 | 0.001022 |
| scalar_cast_m_test.test | RUN | 0.224195 | 0.496911 | 0.647904 | 0.001203 | 0.001089 | 0.000988 |
| mat_index_test.test | RUN | 0.184786 | 0.481416 | 0.558762 | 0.001179 | 0.001286 | 0.001111 |
| cmp_qq_test.test | RUN | 0.197283 | 0.445743 | 0.534545 | 0.001246 | 0.001314 | 0.001079 |
| conjugate_test.test | RUN | 0.194596 | 0.456990 | 0.556037 | 0.001330 | 0.001345 | 0.001084 |
| normalize_q_test.test | RUN | 0.198062 | 0.512213 | 0.578387 | 0.001178 | 0.001373 | 0.001065 |
| div_eq_qs_test.test | RUN | 0.198790 | 0.425900 | 0.559839 | 0.001115 | 0.001154 | 0.001086 |
| div_qs_test.test | RUN | 0.197563 | 0.458423 | 0.554789 | 0.001222 | 0.001181 | 0.001048 |
| dot_qq_test.test | RUN | 0.195408 | 0.442057 | 0.564769 | 0.001600 | 0.001292 | 0.001099 |
| eq_qq_test.test | RUN | 0.201780 | 0.466350 | 0.563612 | 0.001116 | 0.001367 | 0.001045 |
| inverse_q_test.test | RUN | 0.242143 | 0.617450 | 0.720096 | 0.001332 | 0.001259 | 0.001044 |
| mag_q_test.test | RUN | 0.201346 | 0.456655 | 0.546487 | 0.001244 | 0.001226 | 0.001036 |
| mag_sqr_q_test.test | RUN | 0.200563 | 0.451092 | 0.551542 | 0.001468 | 0.001263 | 0.001103 |
| minus_q_test.test | RUN | 0.198949 | 0.455313 | 0.550715 | 0.001292 | 0.001242 | 0.001087 |
| minus_eq_qq_test.test | RUN | 0.199912 | 0.458347 | 0.555529 | 0.001263 | 0.001172 | 0.001128 |
| minus_qq_test.test | RUN | 0.205610 | 0.463827 | 0.565018 | 0.001315 | 0.001527 | 0.001100 |
| mul_eq_qs_test.test | RUN | 0.199102 | 0.441585 | 0.552179 | 0.001322 | 0.001338 | 0.001108 |
| mul_qs_test.test | RUN | 0.192985 | 0.463649 | 0.560913 | 0.001230 | 0.001200 | 0.000996 |
| mul_qv_test.test | RUN | 0.245739 | 0.627269 | 0.731335 | 0.001175 | 0.001216 | 0.001197 |
| mul_qq_test.test | RUN | 0.240772 | 0.633908 | 0.700265 | 0.001202 | 0.001253 | 0.001193 |
| mul_eq_qq_test.test | RUN | 0.234110 | 0.629777 | 0.691234 | 0.001095 | 0.001292 | 0.001091 |
| plus_eq_qq_test.test | RUN | 0.193359 | 0.448713 | 0.547751 | 0.001208 | 0.001241 | 0.001122 |
| plus_qq_test.test | RUN | 0.200819 | 0.461429 | 0.563617 | 0.001276 | 0.001333 | 0.001067 |
| scalar_cast_q_test.test | RUN | 0.199323 | 0.427903 | 0.540069 | 0.001141 | 0.001279 | 0.001069 |
| slerp_test.test | RUN | 0.213598 | 0.897865 | 0.667704 | 0.015234 | 0.012776 | 0.013128 |
| convert_to_test.test | RUN | 0.290267 | 0.820610 | 1.065036 | 0.001271 | 0.001273 | 0.001025 |
| rot_mat_test.test | RUN | 0.551140 | 3.825490 | 3.291773 | 0.032058 | 0.031626 | 0.033637 |
| rot_quat_test.test | RUN | 0.247067 | 0.742270 | 0.734563 | 0.001174 | 0.001390 | 0.001098 |
| rotx_mat_test.test | RUN | 0.260147 | 0.981843 | 0.969849 | 0.001326 | 0.001404 | 0.001048 |
| rotx_quat_test.test | RUN | 0.235924 | 0.643692 | 0.687104 | 0.001124 | 0.001398 | 0.001122 |
| roty_mat_test.test | RUN | 0.258892 | 1.033808 | 0.958761 | 0.001330 | 0.001674 | 0.001128 |
| roty_quat_test.test | RUN | 0.234106 | 0.662027 | 0.642704 | 0.001306 | 0.001287 | 0.001088 |
| rotz_mat_test.test | RUN | 0.273781 | 1.113630 | 1.011365 | 0.001144 | 0.001357 | 0.001109 |
| rotz_quat_test.test | RUN | 0.233804 | 0.650984 | 0.683494 | 0.001119 | 0.001447 | 0.001060 |
| zero_vec_test.test | RUN | 0.208891 | 0.565997 | 0.569874 | 0.001265 | 0.001172 | 0.001102 |
| zero_mat_test.test | RUN | 0.246760 | 0.926685 | 0.833541 | 0.001291 | 0.001370 | 0.001034 |
| zero_quat_test.test | RUN | 0.196373 | 0.450599 | 0.552649 | 0.001161 | 0.001432 | 0.000985 |
| identity_mat_test.test | RUN | 0.234594 | 0.681561 | 0.691146 | 0.001103 | 0.001170 | 0.001031 |
| identity_quat_test.test | RUN | 0.195424 | 0.441574 | 0.544006 | 0.001106 | 0.001279 | 0.001012 |
| col_test.test | RUN | 0.378899 | 1.410001 | 1.584283 | 0.001163 | 0.001157 | 0.001057 |
| col_mat_test.test | RUN | 0.245872 | 0.634217 | 0.745987 | 0.001122 | 0.001273 | 0.001102 |
| neg_col_test.test | RUN | 0.277090 | 0.886742 | 0.966812 | 0.001188 | 0.001270 | 0.001078 |
| neg_row_test.test | RUN | 0.280529 | 0.881646 | 0.954352 | 0.001225 | 0.001326 | 0.001123 |
| del_col_test.test | RUN | 0.297639 | 0.978257 | 0.999484 | 0.001239 | 0.001417 | 0.001130 |
| del_row_test.test | RUN | 0.295684 | 0.965698 | 0.997346 | 0.001296 | 0.001334 | 0.001135 |
| del_row_col_test.test | RUN | 0.419362 | 1.832942 | 1.839419 | 0.001118 | 0.001308 | 0.001147 |
| swap_cols_test.test | RUN | 0.524762 | 2.437618 | 2.258129 | 0.001273 | 0.001128 | 0.001062 |
| swap_rows_test.test | RUN | 0.554355 | 2.543434 | 2.218900 | 0.001298 | 0.001198 | 0.001116 |
| diag_test.test | RUN | 0.253170 | 0.647251 | 0.854960 | 0.001334 | 0.001219 | 0.001077 |
| diag_mat_test.test | RUN | 0.258702 | 0.635533 | 0.781058 | 0.001141 | 0.001358 | 0.001114 |
| row_test.test | RUN | 0.385834 | 1.383158 | 1.628909 | 0.001255 | 0.001185 | 0.001097 |
| row_mat_test.test | RUN | 0.246908 | 0.612414 | 0.716454 | 0.001498 | 0.001126 | 0.001098 |
| transpose_test.test | RUN | 0.291353 | 0.944395 | 1.021073 | 0.001215 | 0.001384 | 0.001059 |
| translation_test.test | RUN | 0.228980 | 0.595668 | 0.750001 | 0.001127 | 0.001364 | 0.001062 |
| translation_mat_test.test | RUN | 0.256064 | 0.601423 | 0.819239 | 0.001360 | 0.001155 | 0.001207 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.086501 | 0.172467 | 0.215543 | — | — | — |
| swizzle2_test2.test | RUN | 0.104140 | 0.259678 | 0.306845 | 0.001195 | 0.001155 | 0.000957 |
| swizzle2_test3.test | RUN | 0.104339 | 0.258241 | 0.311032 | 0.001099 | 0.001224 | 0.001024 |
| swizzle2_test4.test | RUN | 0.102697 | 0.258493 | 0.310081 | 0.001094 | 0.001359 | 0.000927 |
| swizzle2_test.test | RUN | 0.333897 | 0.699107 | 0.960890 | 0.001210 | 0.001290 | 0.001109 |
| swizzle3_test2.test | RUN | 0.116920 | 0.274292 | 0.342838 | 0.001261 | 0.001166 | 0.000957 |
| swizzle3_test3.test | RUN | 0.114536 | 0.274582 | 0.339603 | 0.001087 | 0.001167 | 0.000912 |
| swizzle3_test4.test | RUN | 0.116464 | 0.273961 | 0.336129 | 0.001029 | 0.001201 | 0.001029 |
| swizzle3_test.test | RUN | 0.331600 | 0.716164 | 0.961125 | 0.001171 | 0.001142 | 0.001080 |
| swizzle4_test2.test | RUN | 0.194545 | 0.386503 | 0.545484 | 0.001233 | 0.001340 | 0.001092 |
| swizzle4_test3.test | RUN | 0.198297 | 0.388657 | 0.547419 | 0.001227 | 0.001236 | 0.001150 |
| swizzle4_test4.test | RUN | 0.198785 | 0.393920 | 0.545540 | 0.001205 | 0.001162 | 0.001062 |
| swizzle4_test.test | RUN | 0.328981 | 0.786917 | 1.016155 | 0.001143 | 0.001171 | 0.001100 |
| deduce_scalar_test.test | COMPILE | 0.016374 | 0.038971 | 0.051291 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.129162 | 0.304344 | 0.374576 | 0.001417 | 0.001313 | 0.001039 |
| deduce_scalar_mv_test.test | RUN | 0.149763 | 0.337335 | 0.420339 | 0.001207 | 0.001219 | 0.001027 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013417 | 0.023495 | 0.039001 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014274 | 0.033836 | 0.046401 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.014817 | 0.032587 | 0.042290 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015220 | 0.032319 | 0.043434 | — | — | — |
| interop_test.test | RUN | 0.157533 | 0.437462 | 0.551606 | 0.000568 | 0.000469 | 0.001063 |
| transform_test.test | RUN | 0.293326 | 0.630342 | 0.840988 | 0.000861 | 0.000921 | 0.000742 |
| projection_test.test | RUN | 0.186386 | 0.433337 | 0.589407 | 0.000884 | 0.000897 | 0.000781 |
| scalar_traits_test.test | COMPILE | 0.015480 | 0.033894 | 0.047306 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974× | 0.972×, 0.976× | 1.002× |
| clang | 1.024× | 1.029×, 1.019× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000806s | 0.000801s | 0.000792s | byte equality observed |
| access_q_test.test | 10 | 0.000812s | 0.000779s | 0.000788s | byte equality observed |
| access_v_test.test | 10 | 0.000804s | 0.000811s | 0.000795s | byte equality observed |
| assign_test.test | 10 | 0.000789s | 0.000789s | 0.000810s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000781s | 0.000802s | 0.000797s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000793s | 0.000764s | 0.000772s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000783s | 0.000786s | 0.000817s | byte equality observed |
| col_mat_test.test | 10 | 0.000793s | 0.000770s | 0.000811s | byte equality observed |
| col_test.test | 10 | 0.000817s | 0.000781s | 0.000790s | byte equality observed |
| conjugate_test.test | 10 | 0.000795s | 0.000770s | 0.000792s | byte equality observed |
| convert_to_test.test | 10 | 0.000816s | 0.000792s | 0.000781s | byte equality observed |
| cross_test.test | 10 | 0.000799s | 0.000806s | 0.000804s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000813s | 0.000801s | 0.000794s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000813s | 0.000803s | 0.000793s | byte equality observed |
| del_col_test.test | 10 | 0.000796s | 0.000788s | 0.000814s | byte equality observed |
| del_row_col_test.test | 10 | 0.000788s | 0.000776s | 0.000828s | byte equality observed |
| del_row_test.test | 10 | 0.000807s | 0.000769s | 0.000813s | byte equality observed |
| determinant_test.test | 10 | 0.000811s | 0.000798s | 0.000824s | byte equality observed |
| diag_mat_test.test | 10 | 0.000797s | 0.000821s | 0.000794s | byte equality observed |
| diag_test.test | 10 | 0.000816s | 0.000808s | 0.000820s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000801s | 0.000784s | 0.000793s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000819s | 0.000805s | 0.000802s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000814s | 0.000785s | 0.000796s | byte equality observed |
| div_ms_test.test | 10 | 0.000806s | 0.000792s | 0.000808s | byte equality observed |
| div_qs_test.test | 10 | 0.000804s | 0.000786s | 0.000822s | byte equality observed |
| div_vs_test.test | 10 | 0.000813s | 0.000816s | 0.000801s | byte equality observed |
| dot_qq_test.test | 10 | 0.000785s | 0.000813s | 0.000800s | byte equality observed |
| dot_vv_test.test | 10 | 0.000805s | 0.000786s | 0.000759s | byte equality observed |
| eq_mm_test.test | 10 | 0.000822s | 0.000831s | 0.000788s | byte equality observed |
| eq_qq_test.test | 10 | 0.000807s | 0.000782s | 0.000828s | byte equality observed |
| eq_vv_test.test | 10 | 0.000788s | 0.000802s | 0.000787s | byte equality observed |
| identity_mat_test.test | 10 | 0.000806s | 0.000797s | 0.000793s | byte equality observed |
| identity_quat_test.test | 10 | 0.000808s | 0.000810s | 0.000808s | byte equality observed |
| interop_test.test | 10 | 0.000369s | 0.000363s | 0.000780s | byte equality observed |
| inverse_m_test.test | 10 | 0.000839s | 0.000818s | 0.000821s | byte equality observed |
| inverse_q_test.test | 10 | 0.000800s | 0.000806s | 0.000800s | byte equality observed |
| mag_q_test.test | 10 | 0.000805s | 0.000808s | 0.000809s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000792s | 0.000794s | 0.000819s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000817s | 0.000780s | 0.000806s | byte equality observed |
| mag_v_test.test | 10 | 0.000807s | 0.000765s | 0.000822s | byte equality observed |
| mat_index_test.test | 10 | 0.000811s | 0.000800s | 0.000836s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000819s | 0.000772s | 0.000810s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000782s | 0.000767s | 0.000778s | byte equality observed |
| math_test.test | 10 | 0.001196s | 0.001156s | 0.001060s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000788s | 0.000800s | 0.000796s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000789s | 0.000796s | 0.000812s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000785s | 0.000812s | 0.000802s | byte equality observed |
| minus_m_test.test | 10 | 0.000808s | 0.000799s | 0.000803s | byte equality observed |
| minus_mm_test.test | 10 | 0.000791s | 0.000809s | 0.000787s | byte equality observed |
| minus_q_test.test | 10 | 0.000786s | 0.000807s | 0.000797s | byte equality observed |
| minus_qq_test.test | 10 | 0.000805s | 0.000784s | 0.000812s | byte equality observed |
| minus_v_test.test | 10 | 0.000814s | 0.000795s | 0.000821s | byte equality observed |
| minus_vv_test.test | 10 | 0.000818s | 0.000779s | 0.000810s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000804s | 0.000794s | 0.000822s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000807s | 0.000814s | 0.000809s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000799s | 0.000826s | 0.000837s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000803s | 0.000777s | 0.000823s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000777s | 0.000782s | 0.000817s | byte equality observed |
| mul_mm_test.test | 10 | 0.000799s | 0.000775s | 0.000807s | byte equality observed |
| mul_ms_test.test | 10 | 0.000780s | 0.000765s | 0.000804s | byte equality observed |
| mul_mv_test.test | 10 | 0.000801s | 0.000770s | 0.000793s | byte equality observed |
| mul_qq_test.test | 10 | 0.000848s | 0.000787s | 0.000800s | byte equality observed |
| mul_qs_test.test | 10 | 0.000804s | 0.000780s | 0.000807s | byte equality observed |
| mul_qv_test.test | 10 | 0.000815s | 0.000788s | 0.000790s | byte equality observed |
| mul_sm_test.test | 10 | 0.000801s | 0.000812s | 0.000786s | byte equality observed |
| mul_sv_test.test | 10 | 0.000802s | 0.000783s | 0.000790s | byte equality observed |
| mul_vm_test.test | 10 | 0.000795s | 0.000799s | 0.000798s | byte equality observed |
| mul_vs_test.test | 10 | 0.000805s | 0.000800s | 0.000808s | byte equality observed |
| neg_col_test.test | 10 | 0.000824s | 0.000774s | 0.000775s | byte equality observed |
| neg_row_test.test | 10 | 0.000831s | 0.000784s | 0.000778s | byte equality observed |
| normalize_q_test.test | 10 | 0.000802s | 0.000797s | 0.000785s | byte equality observed |
| normalize_v_test.test | 10 | 0.000783s | 0.000797s | 0.000780s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000781s | 0.000774s | 0.000795s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000777s | 0.000813s | 0.000802s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000787s | 0.000805s | 0.000782s | byte equality observed |
| plus_mm_test.test | 10 | 0.000791s | 0.000835s | 0.000803s | byte equality observed |
| plus_qq_test.test | 10 | 0.000780s | 0.000805s | 0.000785s | byte equality observed |
| plus_vv_test.test | 10 | 0.000794s | 0.000775s | 0.000820s | byte equality observed |
| projection_test.test | 10 | 0.000835s | 0.000785s | 0.000838s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000803s | 0.000829s | 0.000812s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000773s | 0.000755s | 0.000782s | byte equality observed |
| rot_mat_test.test | 1 | 0.023070s | 0.021753s | 0.026710s | byte equality observed |
| rot_quat_test.test | 10 | 0.000729s | 0.000744s | 0.000743s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000759s | 0.000766s | 0.000726s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000846s | 0.000802s | 0.000830s | byte equality observed |
| roty_mat_test.test | 10 | 0.000850s | 0.000840s | 0.000857s | byte equality observed |
| roty_quat_test.test | 10 | 0.000816s | 0.000808s | 0.000840s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000827s | 0.000827s | 0.000845s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000833s | 0.000867s | 0.000812s | byte equality observed |
| row_mat_test.test | 10 | 0.000820s | 0.000836s | 0.000787s | byte equality observed |
| row_test.test | 10 | 0.000795s | 0.000796s | 0.000796s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000789s | 0.000791s | 0.000830s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000792s | 0.000809s | 0.000826s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000802s | 0.000779s | 0.000778s | byte equality observed |
| slerp_test.test | 2 | 0.010769s | 0.009534s | 0.010118s | byte equality observed |
| swap_cols_test.test | 10 | 0.000738s | 0.000722s | 0.000715s | byte equality observed |
| swap_rows_test.test | 10 | 0.000743s | 0.000754s | 0.000715s | byte equality observed |
| swizzle2_test.test | 10 | 0.000804s | 0.000792s | 0.000813s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000794s | 0.000813s | 0.000813s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000801s | 0.000789s | 0.000793s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000811s | 0.000788s | 0.000798s | byte equality observed |
| swizzle3_test.test | 10 | 0.000808s | 0.000789s | 0.000797s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000787s | 0.000788s | 0.000791s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000809s | 0.000810s | 0.000807s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000809s | 0.000808s | 0.000810s | byte equality observed |
| swizzle4_test.test | 10 | 0.000834s | 0.000776s | 0.000807s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000827s | 0.000792s | 0.000811s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000786s | 0.000809s | 0.000814s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000789s | 0.000822s | 0.000776s | byte equality observed |
| to_string_test.test | 10 | 0.000823s | 0.000866s | 0.000819s | byte equality observed |
| transform_test.test | 10 | 0.000807s | 0.000839s | 0.000802s | byte equality observed |
| translation_mat_test.test | 10 | 0.000794s | 0.000814s | 0.000801s | byte equality observed |
| translation_test.test | 10 | 0.000819s | 0.000795s | 0.000797s | byte equality observed |
| transpose_test.test | 10 | 0.000802s | 0.000819s | 0.000804s | byte equality observed |
| vec_index_test.test | 10 | 0.000794s | 0.000821s | 0.000811s | byte equality observed |
| vec_register_test.test | 10 | 0.000797s | 0.000809s | 0.000785s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000785s | 0.000800s | 0.000831s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000799s | 0.000776s | 0.000770s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000819s | 0.000781s | 0.000811s | byte equality observed |
| zero_mat_test.test | 10 | 0.000811s | 0.000811s | 0.000804s | byte equality observed |
| zero_quat_test.test | 10 | 0.000799s | 0.000803s | 0.000798s | byte equality observed |
| zero_vec_test.test | 10 | 0.000800s | 0.000810s | 0.000817s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
