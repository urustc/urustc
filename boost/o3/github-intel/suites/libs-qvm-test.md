# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.235746 | 0.638036 | 0.671685 | 0.001876 | 0.001892 | 0.001751 |
| mat_traits_array_test.test | RUN | 0.183314 | 0.638863 | 0.515606 | 0.001455 | 0.001445 | 0.001466 |
| mat_traits_std_array_test.test | RUN | 0.183414 | 0.478759 | 0.501110 | 0.001477 | 0.001609 | 0.001563 |
| vec_traits_array_test.test | RUN | 0.157283 | 0.490330 | 0.434651 | 0.001446 | 0.001493 | 0.001366 |
| vec_traits_gnuc_test.test | RUN | 0.288055 | 0.586889 | 0.834285 | 0.001707 | 0.001602 | 0.001305 |
| vec_traits_std_array_test.test | RUN | 0.157933 | 0.379378 | 0.441440 | 0.001425 | 0.001472 | 0.001273 |
| quat_traits_array_test.test | RUN | 0.156469 | 0.511906 | 0.422810 | 0.001419 | 0.001485 | 0.001328 |
| quat_traits_std_array_test.test | RUN | 0.154132 | 0.383383 | 0.426209 | 0.001240 | 0.001706 | 0.001583 |
| access_m_test.test | RUN | 0.249750 | 0.904797 | 0.968832 | 0.001575 | 0.001694 | 0.001387 |
| access_m_fail1.test | COMPILE_FAIL | 0.023849 | 0.038649 | 0.064105 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.023098 | 0.039720 | 0.066490 | — | — | — |
| access_q_test.test | RUN | 0.213605 | 0.467575 | 0.589052 | 0.001474 | 0.001597 | 0.001652 |
| access_q_fail.test | COMPILE_FAIL | 0.017588 | 0.032032 | 0.056450 | — | — | — |
| access_v_test.test | RUN | 0.209223 | 0.491633 | 0.588512 | 0.001464 | 0.001551 | 0.001449 |
| access_v_fail1.test | COMPILE_FAIL | 0.015882 | 0.029299 | 0.049617 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.015510 | 0.029332 | 0.049991 | — | — | — |
| assign_test.test | RUN | 0.317875 | 0.773161 | 1.018037 | 0.001515 | 0.001711 | 0.001508 |
| to_string_test.test | RUN | 0.374079 | 1.298007 | 6.224706 | 0.001189 | 0.001692 | 0.001710 |
| cmp_vv_test.test | RUN | 0.266504 | 0.629438 | 0.718391 | 0.001400 | 0.001374 | 0.001295 |
| cross_test.test | RUN | 0.246680 | 0.568806 | 0.707012 | 0.001512 | 0.001778 | 0.001506 |
| div_eq_vs_test.test | RUN | 0.233929 | 0.522395 | 0.693591 | 0.001514 | 0.001692 | 0.001475 |
| div_vs_test.test | RUN | 0.245587 | 0.657562 | 0.720355 | 0.001407 | 0.001735 | 0.001411 |
| dot_vv_test.test | RUN | 0.240523 | 0.586666 | 0.666496 | 0.001489 | 0.001622 | 0.001398 |
| eq_vv_test.test | RUN | 0.261776 | 0.657919 | 0.748984 | 0.001395 | 0.001562 | 0.001407 |
| mag_v_test.test | RUN | 0.239432 | 0.539917 | 0.654865 | 0.001407 | 0.001756 | 0.001332 |
| mag_sqr_v_test.test | RUN | 0.235335 | 0.537042 | 0.631894 | 0.001541 | 0.001433 | 0.001320 |
| minus_v_test.test | RUN | 0.244798 | 0.627336 | 0.712019 | 0.001488 | 0.001743 | 0.001546 |
| minus_eq_vv_test.test | RUN | 0.235381 | 0.613048 | 0.675762 | 0.001388 | 0.001754 | 0.001552 |
| minus_vv_test.test | RUN | 0.248934 | 0.670485 | 0.727506 | 0.001585 | 0.001340 | 0.001292 |
| mul_eq_vs_test.test | RUN | 0.231903 | 0.542224 | 0.686219 | 0.001577 | 0.001511 | 0.001454 |
| mul_vs_test.test | RUN | 0.243997 | 0.674654 | 0.731227 | 0.001385 | 0.001786 | 0.001375 |
| mul_sv_test.test | RUN | 0.245380 | 0.665578 | 0.720707 | 0.001337 | 0.001835 | 0.001348 |
| mul_vm_test.test | RUN | 0.351980 | 1.172825 | 1.142457 | 0.001366 | 0.001475 | 0.001466 |
| normalize_v_test.test | RUN | 0.251869 | 0.801678 | 0.711252 | 0.001363 | 0.001678 | 0.001484 |
| plus_eq_vv_test.test | RUN | 0.238642 | 0.622987 | 0.691665 | 0.001404 | 0.001711 | 0.001345 |
| plus_vv_test.test | RUN | 0.246607 | 0.664087 | 0.712188 | 0.001350 | 0.001672 | 0.001237 |
| scalar_cast_v_test.test | RUN | 0.224867 | 0.491033 | 0.625950 | 0.001304 | 0.001410 | 0.001467 |
| vec_index_test.test | RUN | 0.198121 | 0.501095 | 0.570229 | 0.001326 | 0.001565 | 0.001363 |
| vec_register_test.test | RUN | 0.133620 | 0.443861 | 0.433930 | 0.001672 | 0.001552 | 0.001466 |
| cmp_mm_test.test | RUN | 0.442317 | 1.448978 | 1.520245 | 0.001642 | 0.001238 | 0.001458 |
| determinant_test.test | RUN | 0.273038 | 0.729061 | 0.820211 | 0.001797 | 0.001386 | 0.001489 |
| div_eq_ms_test.test | RUN | 0.275487 | 0.683634 | 0.909239 | 0.001513 | 0.001420 | 0.001452 |
| div_ms_test.test | RUN | 0.331393 | 1.098602 | 1.116162 | 0.001553 | 0.001812 | 0.001300 |
| eq_mm_test.test | RUN | 0.406459 | 1.337305 | 1.412952 | 0.001462 | 0.001643 | 0.001604 |
| minus_m_test.test | RUN | 0.323716 | 1.067026 | 1.067681 | 0.001540 | 0.001482 | 0.001549 |
| minus_eq_mm_test.test | RUN | 0.302065 | 0.991557 | 1.010527 | 0.001335 | 0.001694 | 0.001484 |
| minus_mm_test.test | RUN | 0.331109 | 1.263504 | 1.180115 | 0.001566 | 0.001763 | 0.001437 |
| mul_eq_mm_test.test | RUN | 0.287203 | 0.928463 | 0.886911 | 0.001529 | 0.001546 | 0.001395 |
| mul_eq_ms_test.test | RUN | 0.284022 | 0.671319 | 0.899231 | 0.001307 | 0.001513 | 0.001297 |
| mul_mm_test.test | RUN | 0.428327 | 2.070216 | 1.454963 | 0.001499 | 0.001645 | 0.001581 |
| mul_ms_test.test | RUN | 0.337746 | 1.098161 | 1.135309 | 0.001584 | 0.001718 | 0.001320 |
| mul_sm_test.test | RUN | 0.338391 | 1.094624 | 1.123112 | 0.001542 | 0.001488 | 0.001454 |
| mul_mv_test.test | RUN | 0.357738 | 1.173610 | 1.145747 | 0.001525 | 0.001444 | 0.001340 |
| inverse_m_test.test | RUN | 0.483873 | 2.164284 | 1.644506 | 0.001839 | 0.001770 | 0.001587 |
| plus_eq_mm_test.test | RUN | 0.315302 | 0.996783 | 1.019459 | 0.001520 | 0.001695 | 0.001611 |
| plus_mm_test.test | RUN | 0.345679 | 1.270241 | 1.193596 | 0.001720 | 0.001621 | 0.001263 |
| scalar_cast_m_test.test | RUN | 0.270262 | 0.558908 | 0.762084 | 0.001361 | 0.001539 | 0.001505 |
| mat_index_test.test | RUN | 0.222569 | 0.540095 | 0.629730 | 0.001509 | 0.001544 | 0.001505 |
| cmp_qq_test.test | RUN | 0.230296 | 0.516115 | 0.601688 | 0.001706 | 0.001683 | 0.001355 |
| conjugate_test.test | RUN | 0.230207 | 0.534468 | 0.621210 | 0.001369 | 0.001801 | 0.001221 |
| normalize_q_test.test | RUN | 0.239660 | 0.591366 | 0.648041 | 0.001582 | 0.001453 | 0.001424 |
| div_eq_qs_test.test | RUN | 0.228761 | 0.512691 | 0.634520 | 0.001426 | 0.001388 | 0.001565 |
| div_qs_test.test | RUN | 0.242343 | 0.534533 | 0.621774 | 0.001699 | 0.001608 | 0.001487 |
| dot_qq_test.test | RUN | 0.236028 | 0.508856 | 0.654568 | 0.001859 | 0.001533 | 0.001611 |
| eq_qq_test.test | RUN | 0.236811 | 0.533685 | 0.661346 | 0.001423 | 0.001592 | 0.001307 |
| inverse_q_test.test | RUN | 0.312958 | 0.697343 | 0.811736 | 0.001516 | 0.001524 | 0.001490 |
| mag_q_test.test | RUN | 0.264996 | 0.526215 | 0.618296 | 0.001520 | 0.001458 | 0.001377 |
| mag_sqr_q_test.test | RUN | 0.229024 | 0.509457 | 0.633993 | 0.001644 | 0.001702 | 0.001200 |
| minus_q_test.test | RUN | 0.227045 | 0.515451 | 0.641302 | 0.001360 | 0.001314 | 0.001341 |
| minus_eq_qq_test.test | RUN | 0.233515 | 0.515730 | 0.622901 | 0.001646 | 0.001746 | 0.001359 |
| minus_qq_test.test | RUN | 0.234380 | 0.544272 | 0.634643 | 0.001526 | 0.001758 | 0.001320 |
| mul_eq_qs_test.test | RUN | 0.225904 | 0.481436 | 0.622313 | 0.001488 | 0.001735 | 0.001458 |
| mul_qs_test.test | RUN | 0.225230 | 0.530920 | 0.633251 | 0.001464 | 0.001452 | 0.001358 |
| mul_qv_test.test | RUN | 0.284095 | 0.713654 | 0.809160 | 0.001606 | 0.001538 | 0.001417 |
| mul_qq_test.test | RUN | 0.282982 | 0.716904 | 0.788385 | 0.001702 | 0.001616 | 0.001200 |
| mul_eq_qq_test.test | RUN | 0.284054 | 0.716392 | 0.785869 | 0.001368 | 0.001566 | 0.001297 |
| plus_eq_qq_test.test | RUN | 0.233762 | 0.514333 | 0.627531 | 0.001394 | 0.001756 | 0.001539 |
| plus_qq_test.test | RUN | 0.228859 | 0.525503 | 0.630587 | 0.001704 | 0.001613 | 0.001608 |
| scalar_cast_q_test.test | RUN | 0.229723 | 0.488199 | 0.618947 | 0.001711 | 0.001454 | 0.001385 |
| slerp_test.test | RUN | 0.247838 | 1.017002 | 0.758327 | 0.016341 | 0.014370 | 0.014411 |
| convert_to_test.test | RUN | 0.349713 | 0.921232 | 1.171409 | 0.001696 | 0.001558 | 0.001363 |
| rot_mat_test.test | RUN | 0.661250 | 4.233719 | 3.687478 | 0.034561 | 0.035450 | 0.036902 |
| rot_quat_test.test | RUN | 0.302006 | 0.843089 | 0.828975 | 0.001636 | 0.001730 | 0.001600 |
| rotx_mat_test.test | RUN | 0.329392 | 1.100462 | 1.090599 | 0.001554 | 0.001744 | 0.001305 |
| rotx_quat_test.test | RUN | 0.291988 | 0.718379 | 0.779207 | 0.001311 | 0.001820 | 0.001381 |
| roty_mat_test.test | RUN | 0.312561 | 1.133858 | 1.047420 | 0.001758 | 0.001542 | 0.001656 |
| roty_quat_test.test | RUN | 0.293530 | 0.720127 | 0.800879 | 0.001555 | 0.001762 | 0.001356 |
| rotz_mat_test.test | RUN | 0.314266 | 1.230896 | 1.167891 | 0.001449 | 0.001406 | 0.001626 |
| rotz_quat_test.test | RUN | 0.275417 | 0.713161 | 0.743128 | 0.001496 | 0.001351 | 0.001396 |
| zero_vec_test.test | RUN | 0.241784 | 0.625428 | 0.668378 | 0.001724 | 0.001772 | 0.001497 |
| zero_mat_test.test | RUN | 0.302688 | 1.010661 | 0.967254 | 0.001661 | 0.001495 | 0.001559 |
| zero_quat_test.test | RUN | 0.225362 | 0.508236 | 0.591564 | 0.001724 | 0.001533 | 0.001599 |
| identity_mat_test.test | RUN | 0.275122 | 0.750997 | 0.815291 | 0.001412 | 0.001476 | 0.001500 |
| identity_quat_test.test | RUN | 0.235980 | 0.501564 | 0.612055 | 0.001489 | 0.001713 | 0.001248 |
| col_test.test | RUN | 0.453919 | 1.608047 | 1.772903 | 0.001456 | 0.001482 | 0.001498 |
| col_mat_test.test | RUN | 0.292871 | 0.721505 | 0.825184 | 0.001632 | 0.001830 | 0.001359 |
| neg_col_test.test | RUN | 0.326000 | 1.009333 | 1.075481 | 0.001515 | 0.001656 | 0.001477 |
| neg_row_test.test | RUN | 0.340310 | 1.006954 | 1.062365 | 0.001640 | 0.001760 | 0.001474 |
| del_col_test.test | RUN | 0.339993 | 1.119708 | 1.127704 | 0.001712 | 0.001816 | 0.001616 |
| del_row_test.test | RUN | 0.339482 | 1.098945 | 1.127337 | 0.001447 | 0.001653 | 0.001329 |
| del_row_col_test.test | RUN | 0.487544 | 2.045822 | 2.078245 | 0.001686 | 0.001706 | 0.001495 |
| swap_cols_test.test | RUN | 0.593603 | 2.748570 | 2.562257 | 0.001708 | 0.001685 | 0.001606 |
| swap_rows_test.test | RUN | 0.633240 | 2.878905 | 2.597376 | 0.001714 | 0.001734 | 0.001456 |
| diag_test.test | RUN | 0.297522 | 0.731155 | 0.987096 | 0.001666 | 0.001482 | 0.001504 |
| diag_mat_test.test | RUN | 0.301097 | 0.736848 | 0.844269 | 0.001542 | 0.001857 | 0.001468 |
| row_test.test | RUN | 0.456558 | 1.594632 | 1.780184 | 0.001646 | 0.001771 | 0.001542 |
| row_mat_test.test | RUN | 0.296203 | 0.699968 | 0.830464 | 0.001684 | 0.001636 | 0.001389 |
| transpose_test.test | RUN | 0.352879 | 1.076241 | 1.121887 | 0.001492 | 0.001736 | 0.001282 |
| translation_test.test | RUN | 0.280349 | 0.680001 | 0.848901 | 0.001358 | 0.001750 | 0.001365 |
| translation_mat_test.test | RUN | 0.299212 | 0.678173 | 0.910217 | 0.001426 | 0.001480 | 0.001482 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.102000 | 0.197764 | 0.244025 | — | — | — |
| swizzle2_test2.test | RUN | 0.119073 | 0.294999 | 0.348570 | 0.001367 | 0.001291 | 0.001591 |
| swizzle2_test3.test | RUN | 0.119100 | 0.292131 | 0.332208 | 0.001138 | 0.001386 | 0.001353 |
| swizzle2_test4.test | RUN | 0.125353 | 0.294269 | 0.342121 | 0.001423 | 0.001772 | 0.001367 |
| swizzle2_test.test | RUN | 0.386143 | 0.795845 | 1.076958 | 0.001581 | 0.001294 | 0.001425 |
| swizzle3_test2.test | RUN | 0.135288 | 0.317456 | 0.375135 | 0.001416 | 0.001685 | 0.001337 |
| swizzle3_test3.test | RUN | 0.135307 | 0.312115 | 0.370641 | 0.001262 | 0.001564 | 0.001336 |
| swizzle3_test4.test | RUN | 0.136312 | 0.313600 | 0.379222 | 0.001343 | 0.001437 | 0.001283 |
| swizzle3_test.test | RUN | 0.377898 | 0.816694 | 1.084729 | 0.001335 | 0.001495 | 0.001425 |
| swizzle4_test2.test | RUN | 0.224156 | 0.442194 | 0.608750 | 0.001544 | 0.001812 | 0.001468 |
| swizzle4_test3.test | RUN | 0.224236 | 0.442054 | 0.623196 | 0.001494 | 0.001568 | 0.001585 |
| swizzle4_test4.test | RUN | 0.222136 | 0.445062 | 0.604268 | 0.001306 | 0.001308 | 0.001306 |
| swizzle4_test.test | RUN | 0.394171 | 0.889037 | 1.118952 | 0.001378 | 0.001747 | 0.001302 |
| deduce_scalar_test.test | COMPILE | 0.019049 | 0.042549 | 0.059409 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.151835 | 0.340785 | 0.415526 | 0.001397 | 0.001542 | 0.001483 |
| deduce_scalar_mv_test.test | RUN | 0.187590 | 0.391978 | 0.496418 | 0.001419 | 0.001406 | 0.001560 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.015608 | 0.027307 | 0.047152 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.016755 | 0.038507 | 0.055621 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.017248 | 0.037150 | 0.054528 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.016893 | 0.037321 | 0.055270 | — | — | — |
| interop_test.test | RUN | 0.184088 | 0.454629 | 0.594906 | 0.000711 | 0.000541 | 0.000981 |
| transform_test.test | RUN | 0.352714 | 0.736084 | 0.987107 | 0.001286 | 0.001236 | 0.001086 |
| projection_test.test | RUN | 0.217274 | 0.557306 | 0.642137 | 0.001124 | 0.001219 | 0.001336 |
| scalar_traits_test.test | COMPILE | 0.017910 | 0.039958 | 0.057119 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.971×, 0.970× | 0.987× |
| clang | 1.013× | 1.011×, 1.015× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000877s | 0.000868s | 0.000876s | byte equality observed |
| access_q_test.test | 10 | 0.000882s | 0.000858s | 0.000883s | byte equality observed |
| access_v_test.test | 10 | 0.000879s | 0.000861s | 0.000864s | byte equality observed |
| assign_test.test | 10 | 0.000875s | 0.000877s | 0.000887s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000915s | 0.000891s | 0.000893s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000898s | 0.000854s | 0.000870s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000873s | 0.000869s | 0.000889s | byte equality observed |
| col_mat_test.test | 10 | 0.000873s | 0.000853s | 0.000863s | byte equality observed |
| col_test.test | 10 | 0.000873s | 0.000864s | 0.000870s | byte equality observed |
| conjugate_test.test | 10 | 0.000877s | 0.000878s | 0.000894s | byte equality observed |
| convert_to_test.test | 10 | 0.000891s | 0.000881s | 0.000883s | byte equality observed |
| cross_test.test | 10 | 0.000866s | 0.000889s | 0.000883s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000908s | 0.000864s | 0.000888s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000892s | 0.000883s | 0.000861s | byte equality observed |
| del_col_test.test | 10 | 0.000881s | 0.000877s | 0.000871s | byte equality observed |
| del_row_col_test.test | 10 | 0.000877s | 0.000895s | 0.000866s | byte equality observed |
| del_row_test.test | 10 | 0.000860s | 0.000894s | 0.000876s | byte equality observed |
| determinant_test.test | 10 | 0.000900s | 0.000896s | 0.000882s | byte equality observed |
| diag_mat_test.test | 10 | 0.000873s | 0.000883s | 0.000860s | byte equality observed |
| diag_test.test | 10 | 0.000876s | 0.000874s | 0.000874s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000882s | 0.000868s | 0.000884s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000869s | 0.000898s | 0.000887s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000874s | 0.000881s | 0.000878s | byte equality observed |
| div_ms_test.test | 10 | 0.000883s | 0.000888s | 0.000866s | byte equality observed |
| div_qs_test.test | 10 | 0.000889s | 0.000884s | 0.000875s | byte equality observed |
| div_vs_test.test | 10 | 0.000885s | 0.000873s | 0.000870s | byte equality observed |
| dot_qq_test.test | 10 | 0.000863s | 0.000875s | 0.000876s | byte equality observed |
| dot_vv_test.test | 10 | 0.000878s | 0.000866s | 0.000891s | byte equality observed |
| eq_mm_test.test | 10 | 0.000903s | 0.000878s | 0.000872s | byte equality observed |
| eq_qq_test.test | 10 | 0.000875s | 0.000874s | 0.000875s | byte equality observed |
| eq_vv_test.test | 10 | 0.000876s | 0.000861s | 0.000878s | byte equality observed |
| identity_mat_test.test | 10 | 0.000873s | 0.000866s | 0.000874s | byte equality observed |
| identity_quat_test.test | 10 | 0.000895s | 0.000874s | 0.000898s | byte equality observed |
| interop_test.test | 10 | 0.000400s | 0.000405s | 0.000864s | byte equality observed |
| inverse_m_test.test | 10 | 0.000941s | 0.000912s | 0.000922s | byte equality observed |
| inverse_q_test.test | 10 | 0.000894s | 0.000923s | 0.000872s | byte equality observed |
| mag_q_test.test | 10 | 0.000866s | 0.000891s | 0.000868s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000870s | 0.000890s | 0.000863s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000881s | 0.000870s | 0.000883s | byte equality observed |
| mag_v_test.test | 10 | 0.000878s | 0.000898s | 0.000861s | byte equality observed |
| mat_index_test.test | 10 | 0.000873s | 0.000861s | 0.000867s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000873s | 0.000880s | 0.000896s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000880s | 0.000872s | 0.000874s | byte equality observed |
| math_test.test | 10 | 0.001315s | 0.001293s | 0.001156s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000884s | 0.000873s | 0.000864s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000859s | 0.000868s | 0.000884s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000886s | 0.000866s | 0.000868s | byte equality observed |
| minus_m_test.test | 10 | 0.000868s | 0.000871s | 0.000882s | byte equality observed |
| minus_mm_test.test | 10 | 0.000879s | 0.000867s | 0.000879s | byte equality observed |
| minus_q_test.test | 10 | 0.000867s | 0.000862s | 0.000883s | byte equality observed |
| minus_qq_test.test | 10 | 0.000883s | 0.000862s | 0.000843s | byte equality observed |
| minus_v_test.test | 10 | 0.000870s | 0.000877s | 0.000861s | byte equality observed |
| minus_vv_test.test | 10 | 0.000866s | 0.000866s | 0.000866s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000873s | 0.000866s | 0.000865s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000888s | 0.000858s | 0.000867s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000895s | 0.000879s | 0.000881s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000876s | 0.000877s | 0.000874s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000869s | 0.000864s | 0.000891s | byte equality observed |
| mul_mm_test.test | 10 | 0.000903s | 0.000874s | 0.000858s | byte equality observed |
| mul_ms_test.test | 10 | 0.000870s | 0.000865s | 0.000874s | byte equality observed |
| mul_mv_test.test | 10 | 0.000880s | 0.000860s | 0.000869s | byte equality observed |
| mul_qq_test.test | 10 | 0.000880s | 0.000880s | 0.000898s | byte equality observed |
| mul_qs_test.test | 10 | 0.000868s | 0.000875s | 0.000902s | byte equality observed |
| mul_qv_test.test | 10 | 0.000888s | 0.000871s | 0.000886s | byte equality observed |
| mul_sm_test.test | 10 | 0.000880s | 0.000850s | 0.000873s | byte equality observed |
| mul_sv_test.test | 10 | 0.000878s | 0.000854s | 0.000881s | byte equality observed |
| mul_vm_test.test | 10 | 0.000881s | 0.000874s | 0.000879s | byte equality observed |
| mul_vs_test.test | 10 | 0.000896s | 0.000878s | 0.000886s | byte equality observed |
| neg_col_test.test | 10 | 0.000894s | 0.000874s | 0.000889s | byte equality observed |
| neg_row_test.test | 10 | 0.000874s | 0.000864s | 0.000874s | byte equality observed |
| normalize_q_test.test | 10 | 0.000883s | 0.000897s | 0.000881s | byte equality observed |
| normalize_v_test.test | 10 | 0.000894s | 0.000905s | 0.000893s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000889s | 0.000878s | 0.000900s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000879s | 0.000870s | 0.000880s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000867s | 0.000873s | 0.000869s | byte equality observed |
| plus_mm_test.test | 10 | 0.000885s | 0.000859s | 0.000900s | byte equality observed |
| plus_qq_test.test | 10 | 0.000873s | 0.000876s | 0.000858s | byte equality observed |
| plus_vv_test.test | 10 | 0.000880s | 0.000892s | 0.000862s | byte equality observed |
| projection_test.test | 10 | 0.000885s | 0.000882s | 0.000851s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000873s | 0.000877s | 0.000874s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000850s | 0.000878s | 0.000851s | byte equality observed |
| rot_mat_test.test | 1 | 0.025559s | 0.023457s | 0.028477s | byte equality observed |
| rot_quat_test.test | 10 | 0.000826s | 0.000851s | 0.000857s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000880s | 0.000887s | 0.000866s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000889s | 0.000880s | 0.000891s | byte equality observed |
| roty_mat_test.test | 10 | 0.000899s | 0.000896s | 0.000894s | byte equality observed |
| roty_quat_test.test | 10 | 0.000891s | 0.000894s | 0.000904s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000940s | 0.000901s | 0.000887s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000908s | 0.000913s | 0.000884s | byte equality observed |
| row_mat_test.test | 10 | 0.000887s | 0.000888s | 0.000865s | byte equality observed |
| row_test.test | 10 | 0.000885s | 0.000887s | 0.000870s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000868s | 0.000862s | 0.000858s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000885s | 0.000856s | 0.000891s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000826s | 0.000842s | 0.000841s | byte equality observed |
| slerp_test.test | 2 | 0.011994s | 0.010263s | 0.010780s | byte equality observed |
| swap_cols_test.test | 10 | 0.000839s | 0.000834s | 0.000827s | byte equality observed |
| swap_rows_test.test | 10 | 0.000874s | 0.000892s | 0.000896s | byte equality observed |
| swizzle2_test.test | 10 | 0.000901s | 0.000895s | 0.000873s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000880s | 0.000863s | 0.000895s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000859s | 0.000887s | 0.000888s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000862s | 0.000894s | 0.000879s | byte equality observed |
| swizzle3_test.test | 10 | 0.000881s | 0.000864s | 0.000889s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000857s | 0.000887s | 0.000866s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000891s | 0.000889s | 0.000876s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000880s | 0.000883s | 0.000859s | byte equality observed |
| swizzle4_test.test | 6 | 0.000882s | 0.000852s | 0.000884s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000864s | 0.000872s | 0.000854s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000875s | 0.000876s | 0.000873s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000858s | 0.000864s | 0.000872s | byte equality observed |
| to_string_test.test | 10 | 0.000911s | 0.000895s | 0.000902s | byte equality observed |
| transform_test.test | 10 | 0.000886s | 0.000876s | 0.000876s | byte equality observed |
| translation_mat_test.test | 10 | 0.000861s | 0.000884s | 0.000869s | byte equality observed |
| translation_test.test | 10 | 0.000864s | 0.000874s | 0.000871s | byte equality observed |
| transpose_test.test | 10 | 0.000879s | 0.000866s | 0.000862s | byte equality observed |
| vec_index_test.test | 10 | 0.000874s | 0.000896s | 0.000875s | byte equality observed |
| vec_register_test.test | 10 | 0.000869s | 0.000881s | 0.000866s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000885s | 0.000860s | 0.000882s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000870s | 0.000872s | 0.000876s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000867s | 0.000860s | 0.000867s | byte equality observed |
| zero_mat_test.test | 10 | 0.000872s | 0.000879s | 0.000871s | byte equality observed |
| zero_quat_test.test | 10 | 0.000872s | 0.000880s | 0.000865s | byte equality observed |
| zero_vec_test.test | 10 | 0.000874s | 0.000877s | 0.000877s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
