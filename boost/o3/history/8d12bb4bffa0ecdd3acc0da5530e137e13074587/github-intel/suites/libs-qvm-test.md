# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.204526 | 0.555891 | 0.600692 | 0.001637 | 0.001609 | 0.001582 |
| mat_traits_array_test.test | RUN | 0.158837 | 0.560059 | 0.466745 | 0.001326 | 0.001143 | 0.001418 |
| mat_traits_std_array_test.test | RUN | 0.157603 | 0.423614 | 0.465429 | 0.001243 | 0.001220 | 0.001086 |
| vec_traits_array_test.test | RUN | 0.130320 | 0.425758 | 0.406895 | 0.001138 | 0.001208 | 0.001141 |
| vec_traits_gnuc_test.test | RUN | 0.251077 | 0.512650 | 0.765562 | 0.001262 | 0.001308 | 0.001353 |
| vec_traits_std_array_test.test | RUN | 0.138267 | 0.326565 | 0.397157 | 0.001339 | 0.001212 | 0.001142 |
| quat_traits_array_test.test | RUN | 0.133691 | 0.447396 | 0.392659 | 0.001224 | 0.001226 | 0.001122 |
| quat_traits_std_array_test.test | RUN | 0.133650 | 0.338029 | 0.391279 | 0.001147 | 0.001277 | 0.001257 |
| access_m_test.test | RUN | 0.217649 | 0.783700 | 0.904264 | 0.001438 | 0.001357 | 0.001250 |
| access_m_fail1.test | COMPILE_FAIL | 0.021393 | 0.033190 | 0.056949 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020375 | 0.031324 | 0.056842 | — | — | — |
| access_q_test.test | RUN | 0.180837 | 0.408699 | 0.540349 | 0.001366 | 0.001145 | 0.001259 |
| access_q_fail.test | COMPILE_FAIL | 0.015904 | 0.027095 | 0.050957 | — | — | — |
| access_v_test.test | RUN | 0.179347 | 0.429500 | 0.520303 | 0.001239 | 0.001353 | 0.001198 |
| access_v_fail1.test | COMPILE_FAIL | 0.014191 | 0.024697 | 0.043512 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014245 | 0.024268 | 0.044519 | — | — | — |
| assign_test.test | RUN | 0.276139 | 0.675875 | 0.939411 | 0.001488 | 0.001191 | 0.001350 |
| to_string_test.test | RUN | 0.326053 | 1.142674 | 5.598424 | 0.001382 | 0.001148 | 0.001271 |
| cmp_vv_test.test | RUN | 0.222141 | 0.545173 | 0.649847 | 0.001449 | 0.001278 | 0.001176 |
| cross_test.test | RUN | 0.221458 | 0.508302 | 0.638877 | 0.001282 | 0.001277 | 0.001147 |
| div_eq_vs_test.test | RUN | 0.209824 | 0.457199 | 0.626873 | 0.001366 | 0.001348 | 0.001343 |
| div_vs_test.test | RUN | 0.214708 | 0.577259 | 0.670706 | 0.001357 | 0.001280 | 0.001277 |
| dot_vv_test.test | RUN | 0.208033 | 0.509807 | 0.621429 | 0.001360 | 0.001215 | 0.001386 |
| eq_vv_test.test | RUN | 0.236887 | 0.574992 | 0.673299 | 0.001374 | 0.001078 | 0.001352 |
| mag_v_test.test | RUN | 0.208184 | 0.472712 | 0.606011 | 0.001660 | 0.001177 | 0.001303 |
| mag_sqr_v_test.test | RUN | 0.207467 | 0.470101 | 0.598828 | 0.001224 | 0.001315 | 0.001088 |
| minus_v_test.test | RUN | 0.211490 | 0.541831 | 0.642749 | 0.001169 | 0.001290 | 0.001279 |
| minus_eq_vv_test.test | RUN | 0.212527 | 0.540739 | 0.628426 | 0.001312 | 0.001309 | 0.001302 |
| minus_vv_test.test | RUN | 0.220706 | 0.577902 | 0.631139 | 0.001592 | 0.001223 | 0.001136 |
| mul_eq_vs_test.test | RUN | 0.209277 | 0.465595 | 0.625303 | 0.001340 | 0.001349 | 0.001305 |
| mul_vs_test.test | RUN | 0.218655 | 0.583268 | 0.650899 | 0.001322 | 0.001335 | 0.001207 |
| mul_sv_test.test | RUN | 0.224319 | 0.580240 | 0.670336 | 0.001333 | 0.001161 | 0.001160 |
| mul_vm_test.test | RUN | 0.301479 | 1.033684 | 1.038952 | 0.001177 | 0.001184 | 0.001194 |
| normalize_v_test.test | RUN | 0.225036 | 0.705081 | 0.637531 | 0.001444 | 0.001284 | 0.001267 |
| plus_eq_vv_test.test | RUN | 0.208826 | 0.536706 | 0.623368 | 0.001306 | 0.001220 | 0.001147 |
| plus_vv_test.test | RUN | 0.224393 | 0.577208 | 0.660728 | 0.001421 | 0.001324 | 0.001104 |
| scalar_cast_v_test.test | RUN | 0.202697 | 0.425100 | 0.558935 | 0.001306 | 0.001297 | 0.001227 |
| vec_index_test.test | RUN | 0.179561 | 0.444419 | 0.524615 | 0.001217 | 0.001192 | 0.001153 |
| vec_register_test.test | RUN | 0.116478 | 0.390198 | 0.366052 | 0.001277 | 0.001288 | 0.001291 |
| cmp_mm_test.test | RUN | 0.363742 | 1.276861 | 1.359358 | 0.001487 | 0.001231 | 0.001061 |
| determinant_test.test | RUN | 0.244048 | 0.654304 | 0.719971 | 0.001208 | 0.001204 | 0.001445 |
| div_eq_ms_test.test | RUN | 0.245404 | 0.601545 | 0.826702 | 0.001372 | 0.001293 | 0.001306 |
| div_ms_test.test | RUN | 0.293939 | 0.964342 | 1.013195 | 0.001301 | 0.001162 | 0.001179 |
| eq_mm_test.test | RUN | 0.341055 | 1.188487 | 1.314617 | 0.001332 | 0.001230 | 0.001184 |
| minus_m_test.test | RUN | 0.282356 | 0.948719 | 0.964231 | 0.001103 | 0.001321 | 0.001184 |
| minus_eq_mm_test.test | RUN | 0.270064 | 0.885794 | 0.910365 | 0.001362 | 0.001207 | 0.001243 |
| minus_mm_test.test | RUN | 0.300352 | 1.131760 | 1.069539 | 0.001470 | 0.001280 | 0.001280 |
| mul_eq_mm_test.test | RUN | 0.251933 | 0.814519 | 0.809504 | 0.001326 | 0.001182 | 0.001306 |
| mul_eq_ms_test.test | RUN | 0.244520 | 0.603777 | 0.827134 | 0.001280 | 0.001364 | 0.001186 |
| mul_mm_test.test | RUN | 0.353443 | 1.841293 | 1.350457 | 0.001406 | 0.001212 | 0.001339 |
| mul_ms_test.test | RUN | 0.295065 | 0.976124 | 1.030707 | 0.001245 | 0.001228 | 0.001307 |
| mul_sm_test.test | RUN | 0.297506 | 0.949906 | 1.028561 | 0.001287 | 0.000961 | 0.001446 |
| mul_mv_test.test | RUN | 0.298395 | 1.037732 | 1.051167 | 0.001354 | 0.001228 | 0.001259 |
| inverse_m_test.test | RUN | 0.407431 | 1.888392 | 1.487580 | 0.001498 | 0.001278 | 0.001141 |
| plus_eq_mm_test.test | RUN | 0.277365 | 0.862537 | 0.918960 | 0.001223 | 0.001108 | 0.001181 |
| plus_mm_test.test | RUN | 0.309706 | 1.102623 | 1.079632 | 0.001153 | 0.001176 | 0.001144 |
| scalar_cast_m_test.test | RUN | 0.229316 | 0.489793 | 0.669657 | 0.001161 | 0.001102 | 0.001143 |
| mat_index_test.test | RUN | 0.188210 | 0.476065 | 0.575257 | 0.001204 | 0.001203 | 0.001173 |
| cmp_qq_test.test | RUN | 0.202903 | 0.443509 | 0.562459 | 0.001507 | 0.001256 | 0.001192 |
| conjugate_test.test | RUN | 0.200316 | 0.455201 | 0.572062 | 0.001309 | 0.001247 | 0.001133 |
| normalize_q_test.test | RUN | 0.205118 | 0.502607 | 0.590434 | 0.001364 | 0.001360 | 0.001188 |
| div_eq_qs_test.test | RUN | 0.199005 | 0.435271 | 0.563105 | 0.001306 | 0.001109 | 0.001182 |
| div_qs_test.test | RUN | 0.199036 | 0.448714 | 0.565978 | 0.001360 | 0.001281 | 0.001143 |
| dot_qq_test.test | RUN | 0.201094 | 0.444149 | 0.579293 | 0.001304 | 0.001406 | 0.001306 |
| eq_qq_test.test | RUN | 0.203308 | 0.467197 | 0.579931 | 0.001380 | 0.001335 | 0.001307 |
| inverse_q_test.test | RUN | 0.249848 | 0.622355 | 0.726997 | 0.001026 | 0.001152 | 0.001259 |
| mag_q_test.test | RUN | 0.202666 | 0.452702 | 0.557423 | 0.001444 | 0.001325 | 0.001086 |
| mag_sqr_q_test.test | RUN | 0.201087 | 0.453390 | 0.564025 | 0.001229 | 0.001333 | 0.001134 |
| minus_q_test.test | RUN | 0.199300 | 0.458601 | 0.569996 | 0.001136 | 0.001290 | 0.001317 |
| minus_eq_qq_test.test | RUN | 0.204121 | 0.452239 | 0.569454 | 0.001196 | 0.001163 | 0.001249 |
| minus_qq_test.test | RUN | 0.205478 | 0.472206 | 0.571599 | 0.001419 | 0.001184 | 0.001202 |
| mul_eq_qs_test.test | RUN | 0.196066 | 0.430630 | 0.558408 | 0.001185 | 0.001341 | 0.001231 |
| mul_qs_test.test | RUN | 0.197192 | 0.458514 | 0.581018 | 0.001468 | 0.001352 | 0.001174 |
| mul_qv_test.test | RUN | 0.253396 | 0.622450 | 0.745280 | 0.001270 | 0.001335 | 0.001231 |
| mul_qq_test.test | RUN | 0.242232 | 0.627971 | 0.722727 | 0.001224 | 0.001157 | 0.001014 |
| mul_eq_qq_test.test | RUN | 0.243541 | 0.629278 | 0.717582 | 0.001232 | 0.001131 | 0.001232 |
| plus_eq_qq_test.test | RUN | 0.206065 | 0.457738 | 0.561067 | 0.001276 | 0.001197 | 0.001126 |
| plus_qq_test.test | RUN | 0.207665 | 0.458689 | 0.580569 | 0.001268 | 0.001400 | 0.001454 |
| scalar_cast_q_test.test | RUN | 0.203358 | 0.431549 | 0.575575 | 0.001314 | 0.001086 | 0.001115 |
| slerp_test.test | RUN | 0.221581 | 0.895505 | 0.695369 | 0.015524 | 0.013349 | 0.013340 |
| convert_to_test.test | RUN | 0.301841 | 0.815784 | 1.085196 | 0.001408 | 0.001169 | 0.001259 |
| rot_mat_test.test | RUN | 0.490895 | 3.736828 | 3.375484 | 0.032980 | 0.031682 | 0.034342 |
| rot_quat_test.test | RUN | 0.252215 | 0.752975 | 0.759260 | 0.001330 | 0.001196 | 0.001453 |
| rotx_mat_test.test | RUN | 0.283283 | 0.978519 | 0.986702 | 0.001208 | 0.001296 | 0.001234 |
| rotx_quat_test.test | RUN | 0.244732 | 0.633648 | 0.708955 | 0.001383 | 0.001190 | 0.001341 |
| roty_mat_test.test | RUN | 0.290471 | 0.968067 | 0.996262 | 0.001580 | 0.001146 | 0.001247 |
| roty_quat_test.test | RUN | 0.244677 | 0.632747 | 0.661219 | 0.001575 | 0.001359 | 0.001184 |
| rotz_mat_test.test | RUN | 0.297344 | 1.122878 | 1.045316 | 0.001316 | 0.001211 | 0.001193 |
| rotz_quat_test.test | RUN | 0.250849 | 0.617638 | 0.704938 | 0.001248 | 0.001288 | 0.001266 |
| zero_vec_test.test | RUN | 0.214546 | 0.540752 | 0.589057 | 0.001406 | 0.001210 | 0.001309 |
| zero_mat_test.test | RUN | 0.257533 | 0.891548 | 0.868601 | 0.001378 | 0.001184 | 0.001191 |
| zero_quat_test.test | RUN | 0.198357 | 0.449691 | 0.540053 | 0.001171 | 0.001212 | 0.001203 |
| identity_mat_test.test | RUN | 0.241180 | 0.665016 | 0.743697 | 0.001254 | 0.001047 | 0.001355 |
| identity_quat_test.test | RUN | 0.207275 | 0.435529 | 0.562672 | 0.001284 | 0.001351 | 0.001261 |
| col_test.test | RUN | 0.389298 | 1.409960 | 1.654550 | 0.001220 | 0.001358 | 0.001190 |
| col_mat_test.test | RUN | 0.253142 | 0.633814 | 0.768643 | 0.001230 | 0.001278 | 0.001343 |
| neg_col_test.test | RUN | 0.284997 | 0.883470 | 0.991330 | 0.001397 | 0.001266 | 0.001378 |
| neg_row_test.test | RUN | 0.292795 | 0.885584 | 0.995640 | 0.001400 | 0.001320 | 0.001106 |
| del_col_test.test | RUN | 0.297549 | 0.985187 | 1.018512 | 0.001324 | 0.001273 | 0.001237 |
| del_row_test.test | RUN | 0.299397 | 0.970227 | 1.019573 | 0.001436 | 0.001391 | 0.001220 |
| del_row_col_test.test | RUN | 0.423381 | 1.825141 | 1.868608 | 0.001447 | 0.001202 | 0.001152 |
| swap_cols_test.test | RUN | 0.532649 | 2.448383 | 2.295246 | 0.001454 | 0.001231 | 0.001260 |
| swap_rows_test.test | RUN | 0.576746 | 2.533607 | 2.324808 | 0.001420 | 0.001078 | 0.001216 |
| diag_test.test | RUN | 0.260974 | 0.646155 | 0.889279 | 0.001034 | 0.001271 | 0.001202 |
| diag_mat_test.test | RUN | 0.260148 | 0.637673 | 0.793565 | 0.001214 | 0.001321 | 0.001362 |
| row_test.test | RUN | 0.391423 | 1.389365 | 1.628124 | 0.001250 | 0.001267 | 0.001247 |
| row_mat_test.test | RUN | 0.249628 | 0.620376 | 0.759723 | 0.001251 | 0.001214 | 0.001255 |
| transpose_test.test | RUN | 0.301595 | 0.957453 | 1.049538 | 0.001189 | 0.001264 | 0.001299 |
| translation_test.test | RUN | 0.232429 | 0.595285 | 0.767140 | 0.001143 | 0.001341 | 0.001281 |
| translation_mat_test.test | RUN | 0.256605 | 0.596413 | 0.832312 | 0.001464 | 0.001242 | 0.001169 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.086561 | 0.172696 | 0.220993 | — | — | — |
| swizzle2_test2.test | RUN | 0.108624 | 0.259666 | 0.317707 | 0.001181 | 0.001181 | 0.001026 |
| swizzle2_test3.test | RUN | 0.106324 | 0.255617 | 0.315855 | 0.001193 | 0.001087 | 0.001133 |
| swizzle2_test4.test | RUN | 0.107616 | 0.256460 | 0.314787 | 0.001147 | 0.001230 | 0.001519 |
| swizzle2_test.test | RUN | 0.343003 | 0.705321 | 1.003838 | 0.001343 | 0.001214 | 0.001136 |
| swizzle3_test2.test | RUN | 0.120476 | 0.278987 | 0.347219 | 0.001182 | 0.001134 | 0.001423 |
| swizzle3_test3.test | RUN | 0.119712 | 0.272943 | 0.346857 | 0.001378 | 0.001295 | 0.001231 |
| swizzle3_test4.test | RUN | 0.121828 | 0.271767 | 0.357287 | 0.001175 | 0.001171 | 0.001182 |
| swizzle3_test.test | RUN | 0.336658 | 0.714476 | 0.977574 | 0.001284 | 0.001237 | 0.001289 |
| swizzle4_test2.test | RUN | 0.202799 | 0.383916 | 0.558627 | 0.001331 | 0.001383 | 0.001175 |
| swizzle4_test3.test | RUN | 0.198721 | 0.388133 | 0.558776 | 0.001167 | 0.001261 | 0.001408 |
| swizzle4_test4.test | RUN | 0.203504 | 0.396598 | 0.561436 | 0.001198 | 0.001275 | 0.001281 |
| swizzle4_test.test | RUN | 0.346208 | 0.777891 | 1.027786 | 0.001268 | 0.001205 | 0.001323 |
| deduce_scalar_test.test | COMPILE | 0.018065 | 0.038246 | 0.054402 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.129142 | 0.293238 | 0.375400 | 0.001155 | 0.001179 | 0.001235 |
| deduce_scalar_mv_test.test | RUN | 0.154463 | 0.345175 | 0.446429 | 0.001244 | 0.001204 | 0.001222 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014074 | 0.023838 | 0.042735 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014718 | 0.033616 | 0.048427 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015013 | 0.031141 | 0.049603 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.016373 | 0.032577 | 0.045190 | — | — | — |
| interop_test.test | RUN | 0.160549 | 0.432662 | 0.641612 | 0.000494 | 0.000534 | 0.000907 |
| transform_test.test | RUN | 0.306523 | 0.574102 | 0.901630 | 0.000929 | 0.000851 | 0.000924 |
| projection_test.test | RUN | 0.188696 | 0.467320 | 0.507802 | 0.000965 | 0.000788 | 0.000908 |
| scalar_traits_test.test | COMPILE | 0.015778 | 0.033396 | 0.050816 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.971× | 0.971×, 0.971× | 0.986× |
| clang | 1.020× | 1.019×, 1.022× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000804s | 0.000802s | 0.000805s | byte equality observed |
| access_q_test.test | 10 | 0.000783s | 0.000768s | 0.000816s | byte equality observed |
| access_v_test.test | 10 | 0.000790s | 0.000787s | 0.000791s | byte equality observed |
| assign_test.test | 10 | 0.000796s | 0.000790s | 0.000814s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000831s | 0.000827s | 0.000803s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000810s | 0.000800s | 0.000811s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000797s | 0.000783s | 0.000771s | byte equality observed |
| col_mat_test.test | 10 | 0.000792s | 0.000813s | 0.000820s | byte equality observed |
| col_test.test | 10 | 0.000806s | 0.000813s | 0.000809s | byte equality observed |
| conjugate_test.test | 10 | 0.000801s | 0.000833s | 0.000793s | byte equality observed |
| convert_to_test.test | 10 | 0.000807s | 0.000833s | 0.000803s | byte equality observed |
| cross_test.test | 10 | 0.000803s | 0.000835s | 0.000798s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000832s | 0.000759s | 0.000800s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000827s | 0.000779s | 0.000820s | byte equality observed |
| del_col_test.test | 10 | 0.000791s | 0.000765s | 0.000799s | byte equality observed |
| del_row_col_test.test | 10 | 0.000807s | 0.000799s | 0.000797s | byte equality observed |
| del_row_test.test | 10 | 0.000806s | 0.000807s | 0.000805s | byte equality observed |
| determinant_test.test | 10 | 0.000810s | 0.000800s | 0.000796s | byte equality observed |
| diag_mat_test.test | 10 | 0.000799s | 0.000825s | 0.000792s | byte equality observed |
| diag_test.test | 10 | 0.000790s | 0.000803s | 0.000790s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000801s | 0.000806s | 0.000804s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000832s | 0.000831s | 0.000784s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000815s | 0.000789s | 0.000806s | byte equality observed |
| div_ms_test.test | 10 | 0.000786s | 0.000788s | 0.000805s | byte equality observed |
| div_qs_test.test | 10 | 0.000796s | 0.000775s | 0.000819s | byte equality observed |
| div_vs_test.test | 10 | 0.000808s | 0.000811s | 0.000833s | byte equality observed |
| dot_qq_test.test | 10 | 0.000806s | 0.000775s | 0.000824s | byte equality observed |
| dot_vv_test.test | 10 | 0.000806s | 0.000786s | 0.000801s | byte equality observed |
| eq_mm_test.test | 10 | 0.000815s | 0.000817s | 0.000799s | byte equality observed |
| eq_qq_test.test | 10 | 0.000796s | 0.000788s | 0.000775s | byte equality observed |
| eq_vv_test.test | 10 | 0.000797s | 0.000782s | 0.000788s | byte equality observed |
| identity_mat_test.test | 10 | 0.000793s | 0.000772s | 0.000776s | byte equality observed |
| identity_quat_test.test | 10 | 0.000810s | 0.000790s | 0.000783s | byte equality observed |
| interop_test.test | 10 | 0.000367s | 0.000365s | 0.000768s | byte equality observed |
| inverse_m_test.test | 10 | 0.000830s | 0.000852s | 0.000846s | byte equality observed |
| inverse_q_test.test | 10 | 0.000798s | 0.000806s | 0.000809s | byte equality observed |
| mag_q_test.test | 10 | 0.000792s | 0.000813s | 0.000792s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000781s | 0.000807s | 0.000770s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000771s | 0.000796s | 0.000776s | byte equality observed |
| mag_v_test.test | 10 | 0.000780s | 0.000788s | 0.000796s | byte equality observed |
| mat_index_test.test | 10 | 0.000813s | 0.000813s | 0.000802s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000809s | 0.000831s | 0.000816s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000786s | 0.000793s | 0.000781s | byte equality observed |
| math_test.test | 10 | 0.001185s | 0.001145s | 0.001064s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000785s | 0.000806s | 0.000802s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000781s | 0.000772s | 0.000820s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000800s | 0.000804s | 0.000800s | byte equality observed |
| minus_m_test.test | 10 | 0.000792s | 0.000803s | 0.000796s | byte equality observed |
| minus_mm_test.test | 10 | 0.000799s | 0.000823s | 0.000798s | byte equality observed |
| minus_q_test.test | 10 | 0.000792s | 0.000810s | 0.000797s | byte equality observed |
| minus_qq_test.test | 10 | 0.000794s | 0.000791s | 0.000817s | byte equality observed |
| minus_v_test.test | 10 | 0.000789s | 0.000780s | 0.000836s | byte equality observed |
| minus_vv_test.test | 10 | 0.000799s | 0.000788s | 0.000830s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000773s | 0.000806s | 0.000819s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000795s | 0.000783s | 0.000796s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000804s | 0.000793s | 0.000812s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000776s | 0.000772s | 0.000801s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000784s | 0.000804s | 0.000814s | byte equality observed |
| mul_mm_test.test | 10 | 0.000809s | 0.000806s | 0.000789s | byte equality observed |
| mul_ms_test.test | 10 | 0.000804s | 0.000817s | 0.000782s | byte equality observed |
| mul_mv_test.test | 10 | 0.000804s | 0.000765s | 0.000820s | byte equality observed |
| mul_qq_test.test | 10 | 0.000800s | 0.000810s | 0.000795s | byte equality observed |
| mul_qs_test.test | 10 | 0.000774s | 0.000791s | 0.000778s | byte equality observed |
| mul_qv_test.test | 10 | 0.000800s | 0.000801s | 0.000780s | byte equality observed |
| mul_sm_test.test | 10 | 0.000796s | 0.000796s | 0.000797s | byte equality observed |
| mul_sv_test.test | 10 | 0.000806s | 0.000794s | 0.000782s | byte equality observed |
| mul_vm_test.test | 10 | 0.000822s | 0.000769s | 0.000783s | byte equality observed |
| mul_vs_test.test | 10 | 0.000817s | 0.000776s | 0.000790s | byte equality observed |
| neg_col_test.test | 10 | 0.000788s | 0.000831s | 0.000828s | byte equality observed |
| neg_row_test.test | 10 | 0.000814s | 0.000804s | 0.000830s | byte equality observed |
| normalize_q_test.test | 10 | 0.000794s | 0.000800s | 0.000789s | byte equality observed |
| normalize_v_test.test | 10 | 0.000816s | 0.000782s | 0.000814s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000785s | 0.000784s | 0.000819s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000791s | 0.000790s | 0.000829s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000800s | 0.000796s | 0.000785s | byte equality observed |
| plus_mm_test.test | 10 | 0.000803s | 0.000791s | 0.000783s | byte equality observed |
| plus_qq_test.test | 10 | 0.000775s | 0.000771s | 0.000790s | byte equality observed |
| plus_vv_test.test | 10 | 0.000791s | 0.000783s | 0.000789s | byte equality observed |
| projection_test.test | 10 | 0.000783s | 0.000777s | 0.000786s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000790s | 0.000799s | 0.000810s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000768s | 0.000785s | 0.000781s | byte equality observed |
| rot_mat_test.test | 1 | 0.023432s | 0.021595s | 0.026420s | byte equality observed |
| rot_quat_test.test | 10 | 0.000730s | 0.000738s | 0.000753s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000738s | 0.000738s | 0.000757s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000785s | 0.000844s | 0.000787s | byte equality observed |
| roty_mat_test.test | 10 | 0.000804s | 0.000827s | 0.000829s | byte equality observed |
| roty_quat_test.test | 10 | 0.000781s | 0.000845s | 0.000850s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000812s | 0.000844s | 0.000848s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000817s | 0.000832s | 0.000806s | byte equality observed |
| row_mat_test.test | 10 | 0.000784s | 0.000788s | 0.000802s | byte equality observed |
| row_test.test | 10 | 0.000796s | 0.000784s | 0.000815s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000783s | 0.000784s | 0.000818s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000803s | 0.000780s | 0.000828s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000800s | 0.000774s | 0.000805s | byte equality observed |
| slerp_test.test | 2 | 0.011053s | 0.009362s | 0.010193s | byte equality observed |
| swap_cols_test.test | 10 | 0.000721s | 0.000735s | 0.000698s | byte equality observed |
| swap_rows_test.test | 10 | 0.000764s | 0.000741s | 0.000711s | byte equality observed |
| swizzle2_test.test | 10 | 0.000794s | 0.000787s | 0.000789s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000808s | 0.000803s | 0.000788s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000791s | 0.000784s | 0.000791s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000770s | 0.000782s | 0.000799s | byte equality observed |
| swizzle3_test.test | 10 | 0.000827s | 0.000831s | 0.000800s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000812s | 0.000798s | 0.000794s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000803s | 0.000780s | 0.000810s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000800s | 0.000790s | 0.000812s | byte equality observed |
| swizzle4_test.test | 10 | 0.000801s | 0.000803s | 0.000824s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000795s | 0.000833s | 0.000805s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000795s | 0.000795s | 0.000789s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000797s | 0.000803s | 0.000813s | byte equality observed |
| to_string_test.test | 10 | 0.000822s | 0.000824s | 0.000839s | byte equality observed |
| transform_test.test | 10 | 0.000824s | 0.000792s | 0.000797s | byte equality observed |
| translation_mat_test.test | 10 | 0.000786s | 0.000777s | 0.000835s | byte equality observed |
| translation_test.test | 10 | 0.000794s | 0.000778s | 0.000842s | byte equality observed |
| transpose_test.test | 10 | 0.000798s | 0.000783s | 0.000816s | byte equality observed |
| vec_index_test.test | 10 | 0.000800s | 0.000828s | 0.000810s | byte equality observed |
| vec_register_test.test | 10 | 0.000826s | 0.000807s | 0.000796s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000833s | 0.000804s | 0.000802s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000813s | 0.000791s | 0.000776s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000792s | 0.000763s | 0.000789s | byte equality observed |
| zero_mat_test.test | 10 | 0.000796s | 0.000788s | 0.000790s | byte equality observed |
| zero_quat_test.test | 10 | 0.000809s | 0.000797s | 0.000801s | byte equality observed |
| zero_vec_test.test | 10 | 0.000791s | 0.000755s | 0.000800s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
