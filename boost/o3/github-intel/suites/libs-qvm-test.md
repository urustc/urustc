# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.191268 | 0.566619 | 0.599018 | 0.001504 | 0.001659 | 0.001593 |
| mat_traits_array_test.test | RUN | 0.150448 | 0.558000 | 0.459270 | 0.001042 | 0.001203 | 0.001235 |
| mat_traits_std_array_test.test | RUN | 0.151118 | 0.429454 | 0.467618 | 0.001205 | 0.001443 | 0.001144 |
| vec_traits_array_test.test | RUN | 0.129870 | 0.432984 | 0.392550 | 0.001026 | 0.001427 | 0.001074 |
| vec_traits_gnuc_test.test | RUN | 0.237859 | 0.522546 | 0.749592 | 0.001070 | 0.001226 | 0.001335 |
| vec_traits_std_array_test.test | RUN | 0.130081 | 0.334915 | 0.390557 | 0.001225 | 0.001419 | 0.001309 |
| quat_traits_array_test.test | RUN | 0.127587 | 0.453937 | 0.389300 | 0.001170 | 0.001221 | 0.001208 |
| quat_traits_std_array_test.test | RUN | 0.127343 | 0.342373 | 0.385379 | 0.001049 | 0.001302 | 0.001347 |
| access_m_test.test | RUN | 0.209722 | 0.809286 | 0.888445 | 0.001390 | 0.001532 | 0.001128 |
| access_m_fail1.test | COMPILE_FAIL | 0.019420 | 0.035011 | 0.056886 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.018968 | 0.035343 | 0.056888 | — | — | — |
| access_q_test.test | RUN | 0.175847 | 0.414504 | 0.537722 | 0.001177 | 0.001399 | 0.001364 |
| access_q_fail.test | COMPILE_FAIL | 0.015024 | 0.026956 | 0.048542 | — | — | — |
| access_v_test.test | RUN | 0.176063 | 0.433457 | 0.531118 | 0.001092 | 0.001135 | 0.001370 |
| access_v_fail1.test | COMPILE_FAIL | 0.013260 | 0.025361 | 0.043950 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013319 | 0.025428 | 0.044704 | — | — | — |
| assign_test.test | RUN | 0.261991 | 0.694004 | 0.957411 | 0.001236 | 0.001422 | 0.001297 |
| to_string_test.test | RUN | 0.315536 | 1.172593 | 5.598859 | 0.001171 | 0.001300 | 0.001400 |
| cmp_vv_test.test | RUN | 0.210999 | 0.557973 | 0.630147 | 0.001070 | 0.001178 | 0.001311 |
| cross_test.test | RUN | 0.206114 | 0.508248 | 0.631847 | 0.001269 | 0.001271 | 0.001108 |
| div_eq_vs_test.test | RUN | 0.198639 | 0.474450 | 0.625016 | 0.001199 | 0.001310 | 0.001369 |
| div_vs_test.test | RUN | 0.205633 | 0.585031 | 0.660318 | 0.001431 | 0.001407 | 0.001315 |
| dot_vv_test.test | RUN | 0.197401 | 0.519237 | 0.601472 | 0.001127 | 0.001114 | 0.001242 |
| eq_vv_test.test | RUN | 0.216237 | 0.581364 | 0.686003 | 0.001037 | 0.001235 | 0.001216 |
| mag_v_test.test | RUN | 0.192659 | 0.484572 | 0.594439 | 0.001189 | 0.001225 | 0.001105 |
| mag_sqr_v_test.test | RUN | 0.189875 | 0.474271 | 0.568022 | 0.001217 | 0.001354 | 0.001088 |
| minus_v_test.test | RUN | 0.197937 | 0.555148 | 0.646222 | 0.001188 | 0.001250 | 0.001261 |
| minus_eq_vv_test.test | RUN | 0.202330 | 0.542411 | 0.607110 | 0.001086 | 0.001481 | 0.000968 |
| minus_vv_test.test | RUN | 0.205927 | 0.578160 | 0.665303 | 0.001329 | 0.001219 | 0.001105 |
| mul_eq_vs_test.test | RUN | 0.193706 | 0.471145 | 0.603477 | 0.001130 | 0.001220 | 0.001298 |
| mul_vs_test.test | RUN | 0.202169 | 0.591026 | 0.668144 | 0.001143 | 0.001419 | 0.001249 |
| mul_sv_test.test | RUN | 0.204951 | 0.582519 | 0.678007 | 0.001056 | 0.001441 | 0.001203 |
| mul_vm_test.test | RUN | 0.282663 | 1.027643 | 0.985318 | 0.001015 | 0.001485 | 0.001293 |
| normalize_v_test.test | RUN | 0.207945 | 0.716511 | 0.677885 | 0.001338 | 0.001305 | 0.001312 |
| plus_eq_vv_test.test | RUN | 0.191672 | 0.534086 | 0.635525 | 0.001204 | 0.001353 | 0.001336 |
| plus_vv_test.test | RUN | 0.203179 | 0.589097 | 0.669274 | 0.001065 | 0.001297 | 0.001112 |
| scalar_cast_v_test.test | RUN | 0.190009 | 0.429513 | 0.576367 | 0.001176 | 0.001211 | 0.001154 |
| vec_index_test.test | RUN | 0.165222 | 0.445288 | 0.499222 | 0.001166 | 0.001313 | 0.001065 |
| vec_register_test.test | RUN | 0.105546 | 0.394241 | 0.378502 | 0.001341 | 0.001144 | 0.001341 |
| cmp_mm_test.test | RUN | 0.338270 | 1.302371 | 1.359740 | 0.001229 | 0.001316 | 0.001257 |
| determinant_test.test | RUN | 0.233848 | 0.654722 | 0.709674 | 0.001208 | 0.001320 | 0.001268 |
| div_eq_ms_test.test | RUN | 0.233538 | 0.596131 | 0.827877 | 0.001229 | 0.001287 | 0.001424 |
| div_ms_test.test | RUN | 0.271806 | 0.976514 | 1.006416 | 0.001132 | 0.001459 | 0.001118 |
| eq_mm_test.test | RUN | 0.324767 | 1.194147 | 1.295331 | 0.001435 | 0.001328 | 0.001224 |
| minus_m_test.test | RUN | 0.274682 | 0.959519 | 0.967462 | 0.001192 | 0.001340 | 0.001391 |
| minus_eq_mm_test.test | RUN | 0.255086 | 0.883269 | 0.898232 | 0.001034 | 0.001368 | 0.001350 |
| minus_mm_test.test | RUN | 0.284461 | 1.134024 | 1.067454 | 0.001120 | 0.001451 | 0.001200 |
| mul_eq_mm_test.test | RUN | 0.236357 | 0.812805 | 0.800662 | 0.001268 | 0.001232 | 0.001311 |
| mul_eq_ms_test.test | RUN | 0.229546 | 0.603963 | 0.825165 | 0.001213 | 0.001314 | 0.001291 |
| mul_mm_test.test | RUN | 0.342735 | 1.837429 | 1.351750 | 0.001173 | 0.001493 | 0.001308 |
| mul_ms_test.test | RUN | 0.285073 | 0.978666 | 1.029429 | 0.001076 | 0.001307 | 0.001195 |
| mul_sm_test.test | RUN | 0.282338 | 0.962034 | 1.027276 | 0.001154 | 0.001210 | 0.001222 |
| mul_mv_test.test | RUN | 0.292569 | 1.037168 | 1.037135 | 0.001213 | 0.001372 | 0.001330 |
| inverse_m_test.test | RUN | 0.384830 | 1.912398 | 1.469130 | 0.001246 | 0.001432 | 0.001401 |
| plus_eq_mm_test.test | RUN | 0.259199 | 0.881010 | 0.922314 | 0.001108 | 0.001262 | 0.001282 |
| plus_mm_test.test | RUN | 0.287621 | 1.112026 | 1.051330 | 0.001290 | 0.001312 | 0.001271 |
| scalar_cast_m_test.test | RUN | 0.216316 | 0.498636 | 0.668507 | 0.001222 | 0.001464 | 0.001362 |
| mat_index_test.test | RUN | 0.177633 | 0.480413 | 0.567044 | 0.001149 | 0.001167 | 0.001253 |
| cmp_qq_test.test | RUN | 0.187374 | 0.441134 | 0.552750 | 0.001189 | 0.001171 | 0.001317 |
| conjugate_test.test | RUN | 0.193150 | 0.452849 | 0.561865 | 0.001203 | 0.001419 | 0.001144 |
| normalize_q_test.test | RUN | 0.193671 | 0.505615 | 0.594527 | 0.001204 | 0.001344 | 0.001184 |
| div_eq_qs_test.test | RUN | 0.187719 | 0.431995 | 0.561024 | 0.001152 | 0.001122 | 0.001194 |
| div_qs_test.test | RUN | 0.186045 | 0.455499 | 0.564952 | 0.001091 | 0.001272 | 0.001201 |
| dot_qq_test.test | RUN | 0.189373 | 0.447342 | 0.578284 | 0.001243 | 0.001515 | 0.001156 |
| eq_qq_test.test | RUN | 0.194396 | 0.471566 | 0.573458 | 0.001190 | 0.001244 | 0.001263 |
| inverse_q_test.test | RUN | 0.235215 | 0.617547 | 0.735269 | 0.001107 | 0.001195 | 0.001306 |
| mag_q_test.test | RUN | 0.189414 | 0.450691 | 0.561523 | 0.001187 | 0.001313 | 0.001253 |
| mag_sqr_q_test.test | RUN | 0.189995 | 0.455429 | 0.555284 | 0.001244 | 0.001302 | 0.001263 |
| minus_q_test.test | RUN | 0.190551 | 0.460195 | 0.563332 | 0.001140 | 0.001192 | 0.001362 |
| minus_eq_qq_test.test | RUN | 0.192489 | 0.458564 | 0.573195 | 0.001125 | 0.001240 | 0.001366 |
| minus_qq_test.test | RUN | 0.190895 | 0.464814 | 0.573620 | 0.001083 | 0.001227 | 0.001311 |
| mul_eq_qs_test.test | RUN | 0.182923 | 0.434213 | 0.565266 | 0.001193 | 0.001505 | 0.001223 |
| mul_qs_test.test | RUN | 0.189370 | 0.460940 | 0.578096 | 0.001187 | 0.001338 | 0.001274 |
| mul_qv_test.test | RUN | 0.230690 | 0.624597 | 0.747079 | 0.001269 | 0.001174 | 0.001133 |
| mul_qq_test.test | RUN | 0.226778 | 0.637737 | 0.716704 | 0.001165 | 0.001414 | 0.001049 |
| mul_eq_qq_test.test | RUN | 0.224404 | 0.634047 | 0.718272 | 0.001245 | 0.001361 | 0.001191 |
| plus_eq_qq_test.test | RUN | 0.186855 | 0.452073 | 0.568376 | 0.001075 | 0.001397 | 0.001426 |
| plus_qq_test.test | RUN | 0.190273 | 0.471845 | 0.581212 | 0.001262 | 0.001615 | 0.001232 |
| scalar_cast_q_test.test | RUN | 0.187345 | 0.431458 | 0.567473 | 0.001118 | 0.001397 | 0.001109 |
| slerp_test.test | RUN | 0.204688 | 0.895559 | 0.694526 | 0.014883 | 0.013205 | 0.013402 |
| convert_to_test.test | RUN | 0.284091 | 0.820708 | 1.065680 | 0.001231 | 0.001210 | 0.001278 |
| rot_mat_test.test | RUN | 0.443495 | 3.776331 | 3.356503 | 0.033817 | 0.031835 | 0.034387 |
| rot_quat_test.test | RUN | 0.237783 | 0.756276 | 0.755092 | 0.001196 | 0.001308 | 0.001361 |
| rotx_mat_test.test | RUN | 0.254433 | 0.983607 | 0.988514 | 0.001289 | 0.001485 | 0.001287 |
| rotx_quat_test.test | RUN | 0.230447 | 0.636472 | 0.706424 | 0.001174 | 0.001412 | 0.001400 |
| roty_mat_test.test | RUN | 0.252993 | 0.970686 | 0.954995 | 0.001304 | 0.001301 | 0.001323 |
| roty_quat_test.test | RUN | 0.236968 | 0.635477 | 0.718452 | 0.001206 | 0.001500 | 0.001299 |
| rotz_mat_test.test | RUN | 0.261251 | 1.130419 | 1.053447 | 0.001204 | 0.001027 | 0.001368 |
| rotz_quat_test.test | RUN | 0.228288 | 0.619638 | 0.677778 | 0.001070 | 0.001379 | 0.001469 |
| zero_vec_test.test | RUN | 0.196409 | 0.544843 | 0.600454 | 0.001210 | 0.001539 | 0.001378 |
| zero_mat_test.test | RUN | 0.242526 | 0.900068 | 0.829156 | 0.001231 | 0.001176 | 0.001331 |
| zero_quat_test.test | RUN | 0.184557 | 0.450946 | 0.563596 | 0.001050 | 0.001287 | 0.001317 |
| identity_mat_test.test | RUN | 0.221932 | 0.669438 | 0.726581 | 0.001006 | 0.001227 | 0.001352 |
| identity_quat_test.test | RUN | 0.188297 | 0.444933 | 0.565765 | 0.001094 | 0.001519 | 0.001374 |
| col_test.test | RUN | 0.363121 | 1.432184 | 1.644091 | 0.001085 | 0.001348 | 0.001443 |
| col_mat_test.test | RUN | 0.238565 | 0.623269 | 0.760306 | 0.001209 | 0.001328 | 0.001311 |
| neg_col_test.test | RUN | 0.272094 | 0.883462 | 0.978397 | 0.001179 | 0.001468 | 0.001351 |
| neg_row_test.test | RUN | 0.277405 | 0.907679 | 0.981375 | 0.001135 | 0.001356 | 0.001096 |
| del_col_test.test | RUN | 0.282188 | 0.987362 | 1.019061 | 0.001415 | 0.001333 | 0.001359 |
| del_row_test.test | RUN | 0.283468 | 0.987232 | 1.042116 | 0.001211 | 0.001398 | 0.001269 |
| del_row_col_test.test | RUN | 0.404073 | 1.808184 | 1.913567 | 0.001204 | 0.001307 | 0.001383 |
| swap_cols_test.test | RUN | 0.490022 | 2.443903 | 2.339793 | 0.001247 | 0.001383 | 0.001353 |
| swap_rows_test.test | RUN | 0.552904 | 2.590161 | 2.338544 | 0.001188 | 0.001267 | 0.001165 |
| diag_test.test | RUN | 0.250554 | 0.666785 | 0.873874 | 0.001197 | 0.001327 | 0.001207 |
| diag_mat_test.test | RUN | 0.250159 | 0.648439 | 0.784248 | 0.001152 | 0.001439 | 0.001331 |
| row_test.test | RUN | 0.366991 | 1.410187 | 1.642389 | 0.001208 | 0.001305 | 0.001306 |
| row_mat_test.test | RUN | 0.241760 | 0.612580 | 0.776494 | 0.001138 | 0.001078 | 0.001289 |
| transpose_test.test | RUN | 0.278086 | 0.954893 | 1.031627 | 0.001214 | 0.001434 | 0.001258 |
| translation_test.test | RUN | 0.214173 | 0.604728 | 0.788036 | 0.001067 | 0.001374 | 0.001338 |
| translation_mat_test.test | RUN | 0.244195 | 0.607884 | 0.837623 | 0.001086 | 0.001190 | 0.001264 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.080788 | 0.168094 | 0.222744 | — | — | — |
| swizzle2_test2.test | RUN | 0.097616 | 0.259172 | 0.314254 | 0.001220 | 0.001217 | 0.001296 |
| swizzle2_test3.test | RUN | 0.099376 | 0.258356 | 0.309889 | 0.000983 | 0.001166 | 0.001429 |
| swizzle2_test4.test | RUN | 0.099151 | 0.257605 | 0.307841 | 0.000997 | 0.001497 | 0.001272 |
| swizzle2_test.test | RUN | 0.318157 | 0.716852 | 1.002166 | 0.001155 | 0.001456 | 0.001429 |
| swizzle3_test2.test | RUN | 0.112286 | 0.277505 | 0.343354 | 0.001248 | 0.001222 | 0.001366 |
| swizzle3_test3.test | RUN | 0.110502 | 0.275441 | 0.353086 | 0.001062 | 0.001317 | 0.001195 |
| swizzle3_test4.test | RUN | 0.110483 | 0.278029 | 0.342314 | 0.000979 | 0.001195 | 0.000957 |
| swizzle3_test.test | RUN | 0.323109 | 0.732518 | 0.997664 | 0.000986 | 0.001330 | 0.001470 |
| swizzle4_test2.test | RUN | 0.191005 | 0.387899 | 0.572943 | 0.001191 | 0.001314 | 0.001135 |
| swizzle4_test3.test | RUN | 0.189744 | 0.391770 | 0.561546 | 0.001178 | 0.001178 | 0.000913 |
| swizzle4_test4.test | RUN | 0.184781 | 0.397885 | 0.563359 | 0.001140 | 0.001152 | 0.001293 |
| swizzle4_test.test | RUN | 0.331993 | 0.792364 | 1.028747 | 0.001181 | 0.001456 | 0.001303 |
| deduce_scalar_test.test | COMPILE | 0.015246 | 0.040128 | 0.056343 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.124677 | 0.303404 | 0.377233 | 0.001192 | 0.001393 | 0.001253 |
| deduce_scalar_mv_test.test | RUN | 0.146610 | 0.348136 | 0.439563 | 0.001304 | 0.001210 | 0.001278 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.012663 | 0.024843 | 0.044047 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.013712 | 0.034048 | 0.047827 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.011600 | 0.028911 | 0.046662 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.013919 | 0.033289 | 0.048081 | — | — | — |
| interop_test.test | RUN | 0.157149 | 0.435320 | 0.639885 | 0.000415 | 0.000654 | 0.000923 |
| transform_test.test | RUN | 0.289699 | 0.607931 | 0.846554 | 0.000852 | 0.000944 | 0.000896 |
| projection_test.test | RUN | 0.184949 | 0.483338 | 0.617419 | 0.000896 | 0.000896 | 0.000910 |
| scalar_traits_test.test | COMPILE | 0.015375 | 0.035013 | 0.050272 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.993×, 0.977× | 1.003× |
| clang | 1.025× | 1.024×, 1.026× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000787s | 0.000786s | 0.000829s | byte equality observed |
| access_q_test.test | 10 | 0.000809s | 0.000774s | 0.000804s | byte equality observed |
| access_v_test.test | 10 | 0.000807s | 0.000770s | 0.000811s | byte equality observed |
| assign_test.test | 10 | 0.000793s | 0.000808s | 0.000796s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000825s | 0.000807s | 0.000809s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000787s | 0.000772s | 0.000809s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000782s | 0.000775s | 0.000804s | byte equality observed |
| col_mat_test.test | 10 | 0.000793s | 0.000771s | 0.000818s | byte equality observed |
| col_test.test | 10 | 0.000796s | 0.000787s | 0.000798s | byte equality observed |
| conjugate_test.test | 10 | 0.000780s | 0.000779s | 0.000789s | byte equality observed |
| convert_to_test.test | 10 | 0.000803s | 0.000785s | 0.000811s | byte equality observed |
| cross_test.test | 10 | 0.000778s | 0.000776s | 0.000803s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000822s | 0.000784s | 0.000809s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000813s | 0.000801s | 0.000801s | byte equality observed |
| del_col_test.test | 10 | 0.000800s | 0.000830s | 0.000811s | byte equality observed |
| del_row_col_test.test | 10 | 0.000806s | 0.000806s | 0.000804s | byte equality observed |
| del_row_test.test | 10 | 0.000799s | 0.000794s | 0.000806s | byte equality observed |
| determinant_test.test | 10 | 0.000815s | 0.000829s | 0.000836s | byte equality observed |
| diag_mat_test.test | 10 | 0.000797s | 0.000791s | 0.000786s | byte equality observed |
| diag_test.test | 10 | 0.000794s | 0.000780s | 0.000804s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000783s | 0.000789s | 0.000799s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000774s | 0.000759s | 0.000794s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000788s | 0.000805s | 0.000797s | byte equality observed |
| div_ms_test.test | 10 | 0.000780s | 0.000800s | 0.000795s | byte equality observed |
| div_qs_test.test | 10 | 0.000785s | 0.000788s | 0.000799s | byte equality observed |
| div_vs_test.test | 10 | 0.000779s | 0.000783s | 0.000776s | byte equality observed |
| dot_qq_test.test | 10 | 0.000772s | 0.000805s | 0.000819s | byte equality observed |
| dot_vv_test.test | 10 | 0.000778s | 0.000819s | 0.000816s | byte equality observed |
| eq_mm_test.test | 10 | 0.000799s | 0.000814s | 0.000809s | byte equality observed |
| eq_qq_test.test | 10 | 0.000782s | 0.000817s | 0.000830s | byte equality observed |
| eq_vv_test.test | 10 | 0.000797s | 0.000775s | 0.000799s | byte equality observed |
| identity_mat_test.test | 10 | 0.000801s | 0.000822s | 0.000825s | byte equality observed |
| identity_quat_test.test | 10 | 0.000789s | 0.000815s | 0.000772s | byte equality observed |
| interop_test.test | 10 | 0.000366s | 0.000370s | 0.000808s | byte equality observed |
| inverse_m_test.test | 10 | 0.000828s | 0.000818s | 0.000829s | byte equality observed |
| inverse_q_test.test | 10 | 0.000788s | 0.000763s | 0.000799s | byte equality observed |
| mag_q_test.test | 10 | 0.000801s | 0.000793s | 0.000795s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000807s | 0.000810s | 0.000826s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000788s | 0.000787s | 0.000831s | byte equality observed |
| mag_v_test.test | 10 | 0.000774s | 0.000801s | 0.000793s | byte equality observed |
| mat_index_test.test | 10 | 0.000788s | 0.000799s | 0.000770s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000814s | 0.000793s | 0.000798s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000773s | 0.000790s | 0.000790s | byte equality observed |
| math_test.test | 10 | 0.001204s | 0.001145s | 0.001059s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000779s | 0.000800s | 0.000797s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000777s | 0.000798s | 0.000804s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000780s | 0.000783s | 0.000766s | byte equality observed |
| minus_m_test.test | 10 | 0.000781s | 0.000765s | 0.000794s | byte equality observed |
| minus_mm_test.test | 10 | 0.000796s | 0.000783s | 0.000786s | byte equality observed |
| minus_q_test.test | 10 | 0.000789s | 0.000790s | 0.000816s | byte equality observed |
| minus_qq_test.test | 10 | 0.000818s | 0.000799s | 0.000816s | byte equality observed |
| minus_v_test.test | 10 | 0.000775s | 0.000840s | 0.000812s | byte equality observed |
| minus_vv_test.test | 10 | 0.000776s | 0.000766s | 0.000816s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000784s | 0.000781s | 0.000817s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000790s | 0.000783s | 0.000767s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000786s | 0.000827s | 0.000814s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000785s | 0.000801s | 0.000827s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000796s | 0.000762s | 0.000816s | byte equality observed |
| mul_mm_test.test | 10 | 0.000797s | 0.000807s | 0.000800s | byte equality observed |
| mul_ms_test.test | 10 | 0.000801s | 0.000787s | 0.000812s | byte equality observed |
| mul_mv_test.test | 10 | 0.000800s | 0.000776s | 0.000795s | byte equality observed |
| mul_qq_test.test | 10 | 0.000805s | 0.000809s | 0.000812s | byte equality observed |
| mul_qs_test.test | 10 | 0.000807s | 0.000774s | 0.000812s | byte equality observed |
| mul_qv_test.test | 10 | 0.000818s | 0.000784s | 0.000832s | byte equality observed |
| mul_sm_test.test | 10 | 0.000821s | 0.000754s | 0.000832s | byte equality observed |
| mul_sv_test.test | 10 | 0.000812s | 0.000790s | 0.000791s | byte equality observed |
| mul_vm_test.test | 10 | 0.000819s | 0.000763s | 0.000796s | byte equality observed |
| mul_vs_test.test | 10 | 0.000795s | 0.000799s | 0.000794s | byte equality observed |
| neg_col_test.test | 10 | 0.000782s | 0.000784s | 0.000772s | byte equality observed |
| neg_row_test.test | 10 | 0.000798s | 0.000774s | 0.000806s | byte equality observed |
| normalize_q_test.test | 10 | 0.000802s | 0.000789s | 0.000798s | byte equality observed |
| normalize_v_test.test | 10 | 0.000786s | 0.000766s | 0.000814s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000788s | 0.000816s | 0.000802s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000802s | 0.000806s | 0.000777s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000793s | 0.000779s | 0.000783s | byte equality observed |
| plus_mm_test.test | 10 | 0.000801s | 0.000812s | 0.000787s | byte equality observed |
| plus_qq_test.test | 10 | 0.000789s | 0.000804s | 0.000812s | byte equality observed |
| plus_vv_test.test | 10 | 0.000808s | 0.000787s | 0.000826s | byte equality observed |
| projection_test.test | 10 | 0.000831s | 0.000812s | 0.000789s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000798s | 0.000790s | 0.000811s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000760s | 0.000755s | 0.000800s | byte equality observed |
| rot_mat_test.test | 1 | 0.022783s | 0.021819s | 0.027068s | byte equality observed |
| rot_quat_test.test | 10 | 0.000751s | 0.000722s | 0.000744s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000759s | 0.000760s | 0.000750s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000802s | 0.000782s | 0.000834s | byte equality observed |
| roty_mat_test.test | 10 | 0.000808s | 0.000812s | 0.000804s | byte equality observed |
| roty_quat_test.test | 10 | 0.000786s | 0.000822s | 0.000836s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000791s | 0.000787s | 0.000829s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000806s | 0.000806s | 0.000801s | byte equality observed |
| row_mat_test.test | 10 | 0.000799s | 0.000769s | 0.000805s | byte equality observed |
| row_test.test | 10 | 0.000794s | 0.000800s | 0.000828s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000815s | 0.000815s | 0.000831s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000809s | 0.000756s | 0.000791s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000789s | 0.000776s | 0.000768s | byte equality observed |
| slerp_test.test | 2 | 0.010718s | 0.009268s | 0.009703s | byte equality observed |
| swap_cols_test.test | 10 | 0.000736s | 0.000726s | 0.000747s | byte equality observed |
| swap_rows_test.test | 10 | 0.000732s | 0.000747s | 0.000751s | byte equality observed |
| swizzle2_test.test | 10 | 0.000791s | 0.000796s | 0.000838s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000788s | 0.000814s | 0.000805s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000779s | 0.000826s | 0.000795s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000785s | 0.000797s | 0.000801s | byte equality observed |
| swizzle3_test.test | 10 | 0.000790s | 0.000783s | 0.000786s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000769s | 0.000792s | 0.000810s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000788s | 0.000762s | 0.000811s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000800s | 0.000775s | 0.000790s | byte equality observed |
| swizzle4_test.test | 10 | 0.000808s | 0.000790s | 0.000804s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000813s | 0.000779s | 0.000830s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000806s | 0.000786s | 0.000802s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000787s | 0.000803s | 0.000802s | byte equality observed |
| to_string_test.test | 10 | 0.000832s | 0.000785s | 0.000855s | byte equality observed |
| transform_test.test | 10 | 0.000809s | 0.000778s | 0.000845s | byte equality observed |
| translation_mat_test.test | 10 | 0.000773s | 0.000799s | 0.000787s | byte equality observed |
| translation_test.test | 10 | 0.000795s | 0.000792s | 0.000815s | byte equality observed |
| transpose_test.test | 10 | 0.000801s | 0.000769s | 0.000806s | byte equality observed |
| vec_index_test.test | 10 | 0.000798s | 0.000765s | 0.000787s | byte equality observed |
| vec_register_test.test | 10 | 0.000793s | 0.000802s | 0.000812s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000777s | 0.000803s | 0.000790s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000786s | 0.000789s | 0.000789s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000816s | 0.000791s | 0.000801s | byte equality observed |
| zero_mat_test.test | 10 | 0.000791s | 0.000784s | 0.000787s | byte equality observed |
| zero_quat_test.test | 10 | 0.000816s | 0.000768s | 0.000820s | byte equality observed |
| zero_vec_test.test | 10 | 0.000806s | 0.000772s | 0.000805s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
