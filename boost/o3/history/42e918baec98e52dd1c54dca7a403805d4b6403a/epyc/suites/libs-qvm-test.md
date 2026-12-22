# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.256149 | 0.625898 | 0.781497 | 0.002125 | 0.001990 | 0.002186 |
| mat_traits_array_test.test | RUN | 0.205467 | 0.628905 | 0.618434 | 0.001556 | 0.001233 | 0.001316 |
| mat_traits_std_array_test.test | RUN | 0.205908 | 0.491328 | 0.610737 | 0.001541 | 0.001633 | 0.001503 |
| vec_traits_array_test.test | RUN | 0.175275 | 0.502043 | 0.520042 | 0.001477 | 0.001668 | 0.001352 |
| vec_traits_gnuc_test.test | RUN | 0.323507 | 0.584967 | 1.020646 | 0.001562 | 0.001467 | 0.001556 |
| vec_traits_std_array_test.test | RUN | 0.172559 | 0.383734 | 0.528977 | 0.001517 | 0.001699 | 0.001407 |
| quat_traits_array_test.test | RUN | 0.172885 | 0.515941 | 0.495919 | 0.001482 | 0.001538 | 0.001524 |
| quat_traits_std_array_test.test | RUN | 0.172399 | 0.398893 | 0.499690 | 0.001567 | 0.001498 | 0.001764 |
| access_m_test.test | RUN | 0.277691 | 0.935709 | 1.129199 | 0.001524 | 0.001783 | 0.001763 |
| access_m_fail1.test | COMPILE_FAIL | 0.026807 | 0.040082 | 0.086933 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.027670 | 0.040761 | 0.085913 | — | — | — |
| access_q_test.test | RUN | 0.232327 | 0.467361 | 0.673579 | 0.001702 | 0.001540 | 0.001721 |
| access_q_fail.test | COMPILE_FAIL | 0.020043 | 0.035011 | 0.067344 | — | — | — |
| access_v_test.test | RUN | 0.231277 | 0.504348 | 0.677209 | 0.001501 | 0.001640 | 0.001554 |
| access_v_fail1.test | COMPILE_FAIL | 0.018442 | 0.030460 | 0.059702 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.019013 | 0.031474 | 0.057210 | — | — | — |
| assign_test.test | RUN | 0.346949 | 0.781115 | 1.171832 | 0.001549 | 0.001712 | 0.001749 |
| to_string_test.test | RUN | 0.401631 | 1.283021 | 6.681761 | 0.001584 | 0.001681 | 0.001591 |
| cmp_vv_test.test | RUN | 0.279318 | 0.625180 | 0.850392 | 0.001698 | 0.001737 | 0.001674 |
| cross_test.test | RUN | 0.277326 | 0.623572 | 0.810714 | 0.001540 | 0.001668 | 0.001281 |
| div_eq_vs_test.test | RUN | 0.262318 | 0.552776 | 0.796818 | 0.001774 | 0.001832 | 0.001783 |
| div_vs_test.test | RUN | 0.271058 | 0.651450 | 0.843485 | 0.001626 | 0.001663 | 0.001498 |
| dot_vv_test.test | RUN | 0.263475 | 0.585447 | 0.762950 | 0.001590 | 0.001632 | 0.001415 |
| eq_vv_test.test | RUN | 0.284879 | 0.671965 | 0.842258 | 0.001461 | 0.001658 | 0.001571 |
| mag_v_test.test | RUN | 0.260741 | 0.544190 | 0.786119 | 0.001710 | 0.001757 | 0.001512 |
| mag_sqr_v_test.test | RUN | 0.263283 | 0.536413 | 0.790086 | 0.001680 | 0.001618 | 0.001508 |
| minus_v_test.test | RUN | 0.263899 | 0.622206 | 0.789529 | 0.001666 | 0.001785 | 0.001660 |
| minus_eq_vv_test.test | RUN | 0.269731 | 0.604257 | 0.824216 | 0.001487 | 0.001622 | 0.001639 |
| minus_vv_test.test | RUN | 0.279253 | 0.669588 | 0.875059 | 0.001809 | 0.001800 | 0.001718 |
| mul_eq_vs_test.test | RUN | 0.259910 | 0.549682 | 0.792307 | 0.001538 | 0.001788 | 0.001784 |
| mul_vs_test.test | RUN | 0.274060 | 0.650415 | 0.828078 | 0.001503 | 0.001759 | 0.001562 |
| mul_sv_test.test | RUN | 0.274540 | 0.657264 | 0.853113 | 0.001548 | 0.001713 | 0.001625 |
| mul_vm_test.test | RUN | 0.376856 | 1.164713 | 1.348598 | 0.001500 | 0.001603 | 0.001703 |
| normalize_v_test.test | RUN | 0.277667 | 0.818118 | 0.898151 | 0.001625 | 0.001676 | 0.001653 |
| plus_eq_vv_test.test | RUN | 0.262440 | 0.631317 | 0.752790 | 0.001734 | 0.001499 | 0.001412 |
| plus_vv_test.test | RUN | 0.278186 | 0.666202 | 0.824251 | 0.001549 | 0.001769 | 0.001416 |
| scalar_cast_v_test.test | RUN | 0.252289 | 0.497397 | 0.728821 | 0.001315 | 0.001485 | 0.001620 |
| vec_index_test.test | RUN | 0.222599 | 0.499897 | 0.664371 | 0.001234 | 0.001683 | 0.001658 |
| vec_register_test.test | RUN | 0.151223 | 0.458338 | 0.497665 | 0.001739 | 0.001583 | 0.001178 |
| cmp_mm_test.test | RUN | 0.453191 | 1.452928 | 1.692233 | 0.001888 | 0.001723 | 0.001667 |
| determinant_test.test | RUN | 0.310098 | 0.738656 | 0.938143 | 0.001527 | 0.001480 | 0.001618 |
| div_eq_ms_test.test | RUN | 0.311351 | 0.697604 | 1.087804 | 0.001736 | 0.001432 | 0.001688 |
| div_ms_test.test | RUN | 0.356347 | 1.093752 | 1.277786 | 0.001612 | 0.001616 | 0.001676 |
| eq_mm_test.test | RUN | 0.438175 | 1.323535 | 1.558746 | 0.001614 | 0.001602 | 0.001732 |
| minus_m_test.test | RUN | 0.355617 | 1.069499 | 1.230004 | 0.001532 | 0.001731 | 0.001561 |
| minus_eq_mm_test.test | RUN | 0.330800 | 0.992825 | 1.142290 | 0.001518 | 0.001760 | 0.001636 |
| minus_mm_test.test | RUN | 0.379023 | 1.263730 | 1.300158 | 0.001768 | 0.001801 | 0.001707 |
| mul_eq_mm_test.test | RUN | 0.318797 | 0.922970 | 1.015864 | 0.001646 | 0.001401 | 0.001720 |
| mul_eq_ms_test.test | RUN | 0.312236 | 0.692126 | 1.096534 | 0.001766 | 0.001789 | 0.001710 |
| mul_mm_test.test | RUN | 0.447364 | 2.080477 | 1.654307 | 0.001340 | 0.001544 | 0.001732 |
| mul_ms_test.test | RUN | 0.362328 | 1.100275 | 1.312468 | 0.001815 | 0.001725 | 0.001462 |
| mul_sm_test.test | RUN | 0.366781 | 1.100345 | 1.310969 | 0.001698 | 0.001654 | 0.001727 |
| mul_mv_test.test | RUN | 0.375748 | 1.180650 | 1.320378 | 0.001615 | 0.001678 | 0.001745 |
| inverse_m_test.test | RUN | 0.490018 | 2.126803 | 1.823042 | 0.001874 | 0.001739 | 0.001446 |
| plus_eq_mm_test.test | RUN | 0.340148 | 1.011711 | 1.134412 | 0.001737 | 0.001751 | 0.001757 |
| plus_mm_test.test | RUN | 0.370326 | 1.254337 | 1.362411 | 0.001596 | 0.001744 | 0.001611 |
| scalar_cast_m_test.test | RUN | 0.283693 | 0.584089 | 0.848248 | 0.001775 | 0.001732 | 0.001593 |
| mat_index_test.test | RUN | 0.241325 | 0.548181 | 0.739940 | 0.001759 | 0.001620 | 0.001654 |
| cmp_qq_test.test | RUN | 0.258097 | 0.520465 | 0.745609 | 0.001767 | 0.001810 | 0.001499 |
| conjugate_test.test | RUN | 0.257519 | 0.524006 | 0.766451 | 0.001732 | 0.001830 | 0.001495 |
| normalize_q_test.test | RUN | 0.261728 | 0.586509 | 0.761904 | 0.001686 | 0.001819 | 0.001388 |
| div_eq_qs_test.test | RUN | 0.263023 | 0.510654 | 0.737360 | 0.001679 | 0.001521 | 0.001615 |
| div_qs_test.test | RUN | 0.265212 | 0.542675 | 0.753931 | 0.001701 | 0.001773 | 0.001444 |
| dot_qq_test.test | RUN | 0.264104 | 0.506204 | 0.765794 | 0.001804 | 0.001785 | 0.001504 |
| eq_qq_test.test | RUN | 0.260676 | 0.543377 | 0.755922 | 0.001701 | 0.001716 | 0.001651 |
| inverse_q_test.test | RUN | 0.314004 | 0.695654 | 0.963143 | 0.001600 | 0.001505 | 0.001635 |
| mag_q_test.test | RUN | 0.260863 | 0.529440 | 0.721842 | 0.001764 | 0.001569 | 0.001448 |
| mag_sqr_q_test.test | RUN | 0.262291 | 0.534478 | 0.717706 | 0.001846 | 0.001847 | 0.001590 |
| minus_q_test.test | RUN | 0.257670 | 0.528440 | 0.756011 | 0.001579 | 0.001750 | 0.001710 |
| minus_eq_qq_test.test | RUN | 0.261777 | 0.522131 | 0.729414 | 0.001627 | 0.001619 | 0.001522 |
| minus_qq_test.test | RUN | 0.257013 | 0.553393 | 0.756120 | 0.001745 | 0.001746 | 0.001435 |
| mul_eq_qs_test.test | RUN | 0.254593 | 0.511097 | 0.743389 | 0.001725 | 0.001763 | 0.001550 |
| mul_qs_test.test | RUN | 0.253039 | 0.525932 | 0.729570 | 0.001563 | 0.001770 | 0.001674 |
| mul_qv_test.test | RUN | 0.315834 | 0.729084 | 0.969793 | 0.001723 | 0.001832 | 0.001677 |
| mul_qq_test.test | RUN | 0.307560 | 0.738222 | 0.939864 | 0.001746 | 0.001782 | 0.001673 |
| mul_eq_qq_test.test | RUN | 0.308031 | 0.746050 | 0.943233 | 0.001413 | 0.001738 | 0.001570 |
| plus_eq_qq_test.test | RUN | 0.257929 | 0.533028 | 0.720912 | 0.001741 | 0.001718 | 0.001732 |
| plus_qq_test.test | RUN | 0.259220 | 0.548474 | 0.745447 | 0.001704 | 0.001780 | 0.001617 |
| scalar_cast_q_test.test | RUN | 0.288742 | 0.517091 | 0.738921 | 0.001753 | 0.001832 | 0.001717 |
| slerp_test.test | RUN | 0.309563 | 1.007546 | 0.868909 | 0.018297 | 0.014090 | 0.015508 |
| convert_to_test.test | RUN | 0.393817 | 0.936659 | 1.347512 | 0.001758 | 0.001548 | 0.001686 |
| rot_mat_test.test | RUN | 0.622702 | 4.165468 | 3.986496 | 0.053525 | 0.039021 | 0.034878 |
| rot_quat_test.test | RUN | 0.316867 | 0.863877 | 0.928736 | 0.001884 | 0.001864 | 0.001748 |
| rotx_mat_test.test | RUN | 0.344873 | 1.135405 | 1.240863 | 0.001558 | 0.001867 | 0.001726 |
| rotx_quat_test.test | RUN | 0.312380 | 0.741261 | 0.884713 | 0.001486 | 0.001793 | 0.001581 |
| roty_mat_test.test | RUN | 0.334676 | 1.131467 | 1.260908 | 0.001825 | 0.001615 | 0.001708 |
| roty_quat_test.test | RUN | 0.302923 | 0.736744 | 0.896972 | 0.001620 | 0.001789 | 0.001826 |
| rotz_mat_test.test | RUN | 0.343808 | 1.262672 | 1.182254 | 0.001514 | 0.001529 | 0.001601 |
| rotz_quat_test.test | RUN | 0.305878 | 0.723006 | 0.918285 | 0.001523 | 0.001693 | 0.001701 |
| zero_vec_test.test | RUN | 0.270469 | 0.635299 | 0.805632 | 0.001740 | 0.001574 | 0.001587 |
| zero_mat_test.test | RUN | 0.325307 | 1.014110 | 1.048028 | 0.001442 | 0.001800 | 0.001683 |
| zero_quat_test.test | RUN | 0.252597 | 0.520036 | 0.749398 | 0.001779 | 0.001702 | 0.001537 |
| identity_mat_test.test | RUN | 0.300843 | 0.757491 | 0.973289 | 0.001640 | 0.001666 | 0.001653 |
| identity_quat_test.test | RUN | 0.262574 | 0.505845 | 0.711884 | 0.001772 | 0.001772 | 0.001470 |
| col_test.test | RUN | 0.477035 | 1.586659 | 2.086427 | 0.001526 | 0.001684 | 0.001690 |
| col_mat_test.test | RUN | 0.328582 | 0.740858 | 0.995985 | 0.001652 | 0.001720 | 0.001696 |
| neg_col_test.test | RUN | 0.364756 | 1.018111 | 1.259608 | 0.001485 | 0.001687 | 0.001648 |
| neg_row_test.test | RUN | 0.368621 | 1.048182 | 1.276646 | 0.001898 | 0.001676 | 0.001654 |
| del_col_test.test | RUN | 0.378036 | 1.125746 | 1.286590 | 0.001773 | 0.001768 | 0.001620 |
| del_row_test.test | RUN | 0.378802 | 1.122456 | 1.246159 | 0.001668 | 0.001838 | 0.001694 |
| del_row_col_test.test | RUN | 0.522358 | 2.121846 | 2.410446 | 0.001682 | 0.001686 | 0.001302 |
| swap_cols_test.test | RUN | 0.637300 | 2.831031 | 2.937768 | 0.001800 | 0.001706 | 0.001685 |
| swap_rows_test.test | RUN | 0.665846 | 2.984478 | 2.877254 | 0.001760 | 0.001566 | 0.001602 |
| diag_test.test | RUN | 0.317240 | 0.744119 | 1.132716 | 0.001579 | 0.001685 | 0.001601 |
| diag_mat_test.test | RUN | 0.327036 | 0.741460 | 0.975140 | 0.001616 | 0.001636 | 0.001632 |
| row_test.test | RUN | 0.476730 | 1.561707 | 1.993093 | 0.001739 | 0.001670 | 0.001658 |
| row_mat_test.test | RUN | 0.332900 | 0.705414 | 1.003443 | 0.001724 | 0.001486 | 0.001422 |
| transpose_test.test | RUN | 0.376043 | 1.091340 | 1.292108 | 0.001732 | 0.001664 | 0.001637 |
| translation_test.test | RUN | 0.302178 | 0.675947 | 0.959595 | 0.001757 | 0.001541 | 0.001413 |
| translation_mat_test.test | RUN | 0.332787 | 0.696683 | 1.062723 | 0.001769 | 0.001565 | 0.001266 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.112722 | 0.207661 | 0.270666 | — | — | — |
| swizzle2_test2.test | RUN | 0.140976 | 0.300225 | 0.411204 | 0.001619 | 0.001518 | 0.001288 |
| swizzle2_test3.test | RUN | 0.140289 | 0.301818 | 0.404652 | 0.001674 | 0.001624 | 0.001540 |
| swizzle2_test4.test | RUN | 0.141093 | 0.295368 | 0.412952 | 0.001486 | 0.001600 | 0.001592 |
| swizzle2_test.test | RUN | 0.435765 | 0.843038 | 1.340897 | 0.001734 | 0.001665 | 0.001686 |
| swizzle3_test2.test | RUN | 0.158895 | 0.320729 | 0.471204 | 0.001705 | 0.001805 | 0.001606 |
| swizzle3_test3.test | RUN | 0.154945 | 0.324213 | 0.459153 | 0.001498 | 0.001681 | 0.001510 |
| swizzle3_test4.test | RUN | 0.155511 | 0.322144 | 0.456223 | 0.001575 | 0.001633 | 0.001241 |
| swizzle3_test.test | RUN | 0.430540 | 0.858507 | 1.376492 | 0.001605 | 0.001486 | 0.001619 |
| swizzle4_test2.test | RUN | 0.265400 | 0.470595 | 0.800986 | 0.001647 | 0.001738 | 0.001225 |
| swizzle4_test3.test | RUN | 0.258550 | 0.475784 | 0.795405 | 0.001536 | 0.001508 | 0.001576 |
| swizzle4_test4.test | RUN | 0.260059 | 0.451596 | 0.817998 | 0.001669 | 0.001270 | 0.001573 |
| swizzle4_test.test | RUN | 0.439146 | 0.930416 | 1.360154 | 0.001723 | 0.001636 | 0.001661 |
| deduce_scalar_test.test | COMPILE | 0.022513 | 0.046312 | 0.071258 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.170136 | 0.347625 | 0.488985 | 0.001566 | 0.001510 | 0.001554 |
| deduce_scalar_mv_test.test | RUN | 0.204335 | 0.414964 | 0.605042 | 0.001542 | 0.001562 | 0.001516 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.017929 | 0.029612 | 0.049631 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.019296 | 0.041253 | 0.058919 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.020080 | 0.036944 | 0.055478 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.019348 | 0.038753 | 0.057748 | — | — | — |
| interop_test.test | RUN | 0.213063 | 0.507804 | 0.857619 | 0.000714 | 0.000523 | 0.001218 |
| transform_test.test | RUN | 0.397349 | 0.775383 | 1.205357 | 0.001318 | 0.001251 | 0.001193 |
| projection_test.test | RUN | 0.244232 | 0.483704 | 0.617365 | 0.001422 | 0.001324 | 0.001396 |
| scalar_traits_test.test | COMPILE | 0.020605 | 0.039567 | 0.063897 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.950×† | 0.904×, 0.996× | 0.994× |
| clang | 0.924×† | 0.920×, 0.929× | 1.063× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000968s | 0.000961s | 0.000960s | byte equality observed |
| access_q_test.test | 10 | 0.000972s | 0.000960s | 0.000958s | byte equality observed |
| access_v_test.test | 10 | 0.000966s | 0.000976s | 0.000982s | byte equality observed |
| assign_test.test | 10 | 0.000970s | 0.000958s | 0.000956s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000972s | 0.000988s | 0.000958s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000977s | 0.000966s | 0.000970s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000980s | 0.000968s | 0.000965s | byte equality observed |
| col_mat_test.test | 10 | 0.000970s | 0.000964s | 0.000996s | byte equality observed |
| col_test.test | 10 | 0.000977s | 0.001016s | 0.000971s | byte equality observed |
| conjugate_test.test | 10 | 0.000986s | 0.000966s | 0.000976s | byte equality observed |
| convert_to_test.test | 10 | 0.000992s | 0.000954s | 0.000997s | byte equality observed |
| cross_test.test | 10 | 0.000976s | 0.000990s | 0.000975s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000982s | 0.000973s | 0.000982s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000992s | 0.000982s | 0.000989s | byte equality observed |
| del_col_test.test | 10 | 0.000973s | 0.000994s | 0.000965s | byte equality observed |
| del_row_col_test.test | 10 | 0.000981s | 0.000977s | 0.000992s | byte equality observed |
| del_row_test.test | 10 | 0.000988s | 0.000984s | 0.000946s | byte equality observed |
| determinant_test.test | 10 | 0.000993s | 0.001005s | 0.000998s | byte equality observed |
| diag_mat_test.test | 10 | 0.000974s | 0.000960s | 0.000963s | byte equality observed |
| diag_test.test | 10 | 0.000984s | 0.001016s | 0.000982s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000961s | 0.000987s | 0.000982s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000955s | 0.000960s | 0.000968s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000958s | 0.000990s | 0.000959s | byte equality observed |
| div_ms_test.test | 10 | 0.000967s | 0.000999s | 0.000965s | byte equality observed |
| div_qs_test.test | 10 | 0.000983s | 0.000975s | 0.001007s | byte equality observed |
| div_vs_test.test | 10 | 0.000963s | 0.000997s | 0.000972s | byte equality observed |
| dot_qq_test.test | 10 | 0.000987s | 0.000996s | 0.000977s | byte equality observed |
| dot_vv_test.test | 10 | 0.000979s | 0.000984s | 0.001008s | byte equality observed |
| eq_mm_test.test | 10 | 0.001006s | 0.000987s | 0.000992s | byte equality observed |
| eq_qq_test.test | 10 | 0.000996s | 0.000984s | 0.000990s | byte equality observed |
| eq_vv_test.test | 10 | 0.000971s | 0.000994s | 0.000985s | byte equality observed |
| identity_mat_test.test | 10 | 0.000983s | 0.000996s | 0.000966s | byte equality observed |
| identity_quat_test.test | 10 | 0.001009s | 0.000987s | 0.000985s | byte equality observed |
| interop_test.test | 10 | 0.000461s | 0.000463s | 0.000960s | byte equality observed |
| inverse_m_test.test | 10 | 0.001058s | 0.001025s | 0.001005s | byte equality observed |
| inverse_q_test.test | 10 | 0.000984s | 0.001023s | 0.000956s | byte equality observed |
| mag_q_test.test | 10 | 0.000968s | 0.000969s | 0.000967s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000978s | 0.000965s | 0.000982s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000970s | 0.001014s | 0.000955s | byte equality observed |
| mag_v_test.test | 10 | 0.000963s | 0.000971s | 0.000965s | byte equality observed |
| mat_index_test.test | 10 | 0.000978s | 0.000958s | 0.000953s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000969s | 0.000951s | 0.000975s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000956s | 0.000967s | 0.000979s | byte equality observed |
| math_test.test | 10 | 0.001495s | 0.001445s | 0.001291s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000977s | 0.000959s | 0.000956s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000973s | 0.000977s | 0.000971s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000980s | 0.000969s | 0.000950s | byte equality observed |
| minus_m_test.test | 10 | 0.000975s | 0.001019s | 0.000967s | byte equality observed |
| minus_mm_test.test | 10 | 0.000989s | 0.000988s | 0.000981s | byte equality observed |
| minus_q_test.test | 10 | 0.000973s | 0.001008s | 0.000972s | byte equality observed |
| minus_qq_test.test | 10 | 0.000978s | 0.000970s | 0.000977s | byte equality observed |
| minus_v_test.test | 10 | 0.000978s | 0.000982s | 0.000968s | byte equality observed |
| minus_vv_test.test | 10 | 0.000968s | 0.001019s | 0.000967s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000972s | 0.000991s | 0.000964s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001007s | 0.000958s | 0.000977s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000973s | 0.001012s | 0.001001s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000981s | 0.000991s | 0.000988s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000991s | 0.000987s | 0.000990s | byte equality observed |
| mul_mm_test.test | 10 | 0.000982s | 0.001003s | 0.000988s | byte equality observed |
| mul_ms_test.test | 10 | 0.000989s | 0.000965s | 0.000998s | byte equality observed |
| mul_mv_test.test | 10 | 0.000965s | 0.000994s | 0.000973s | byte equality observed |
| mul_qq_test.test | 10 | 0.000968s | 0.001002s | 0.001002s | byte equality observed |
| mul_qs_test.test | 10 | 0.000955s | 0.000954s | 0.000960s | byte equality observed |
| mul_qv_test.test | 10 | 0.000969s | 0.001014s | 0.000979s | byte equality observed |
| mul_sm_test.test | 10 | 0.000963s | 0.000982s | 0.001002s | byte equality observed |
| mul_sv_test.test | 10 | 0.000984s | 0.001022s | 0.000966s | byte equality observed |
| mul_vm_test.test | 10 | 0.000967s | 0.001031s | 0.000984s | byte equality observed |
| mul_vs_test.test | 10 | 0.000972s | 0.001026s | 0.000959s | byte equality observed |
| neg_col_test.test | 10 | 0.000956s | 0.000999s | 0.000979s | byte equality observed |
| neg_row_test.test | 10 | 0.000968s | 0.000994s | 0.000977s | byte equality observed |
| normalize_q_test.test | 10 | 0.000997s | 0.001020s | 0.000968s | byte equality observed |
| normalize_v_test.test | 10 | 0.000986s | 0.000994s | 0.000998s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000975s | 0.001005s | 0.000998s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001003s | 0.001035s | 0.000988s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000976s | 0.000986s | 0.000987s | byte equality observed |
| plus_mm_test.test | 10 | 0.000966s | 0.000993s | 0.001010s | byte equality observed |
| plus_qq_test.test | 10 | 0.000980s | 0.001025s | 0.000999s | byte equality observed |
| plus_vv_test.test | 10 | 0.000976s | 0.001032s | 0.001000s | byte equality observed |
| projection_test.test | 10 | 0.000969s | 0.000992s | 0.000983s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000991s | 0.000984s | 0.000956s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000939s | 0.001000s | 0.000943s | byte equality observed |
| rot_mat_test.test | 1 | 0.038072s | 0.025562s | 0.026056s | byte equality observed |
| rot_quat_test.test | 10 | 0.000927s | 0.000953s | 0.000937s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000926s | 0.001002s | 0.000986s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000974s | 0.001020s | 0.001000s | byte equality observed |
| roty_mat_test.test | 10 | 0.001011s | 0.001016s | 0.000992s | byte equality observed |
| roty_quat_test.test | 10 | 0.000988s | 0.001020s | 0.001019s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000987s | 0.001015s | 0.000990s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000990s | 0.001013s | 0.000994s | byte equality observed |
| row_mat_test.test | 10 | 0.000970s | 0.001017s | 0.000971s | byte equality observed |
| row_test.test | 10 | 0.000973s | 0.001007s | 0.000989s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000971s | 0.001030s | 0.001007s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000987s | 0.001013s | 0.000976s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000952s | 0.000957s | 0.000946s | byte equality observed |
| slerp_test.test | 2 | 0.013152s | 0.011498s | 0.011639s | byte equality observed |
| swap_cols_test.test | 10 | 0.000933s | 0.000997s | 0.000931s | byte equality observed |
| swap_rows_test.test | 10 | 0.000950s | 0.000961s | 0.000956s | byte equality observed |
| swizzle2_test.test | 10 | 0.001004s | 0.000974s | 0.000967s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001004s | 0.000960s | 0.000964s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000980s | 0.001005s | 0.001000s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000986s | 0.001000s | 0.000984s | byte equality observed |
| swizzle3_test.test | 10 | 0.000970s | 0.000961s | 0.000978s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000972s | 0.000967s | 0.000985s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000992s | 0.001030s | 0.000999s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000999s | 0.001006s | 0.000998s | byte equality observed |
| swizzle4_test.test | 10 | 0.000981s | 0.000984s | 0.000986s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001004s | 0.000991s | 0.000974s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000972s | 0.000989s | 0.000974s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000981s | 0.001000s | 0.000976s | byte equality observed |
| to_string_test.test | 10 | 0.001006s | 0.001022s | 0.001014s | byte equality observed |
| transform_test.test | 10 | 0.001012s | 0.000986s | 0.000996s | byte equality observed |
| translation_mat_test.test | 10 | 0.000965s | 0.000959s | 0.000979s | byte equality observed |
| translation_test.test | 10 | 0.000980s | 0.001002s | 0.000991s | byte equality observed |
| transpose_test.test | 10 | 0.001005s | 0.001002s | 0.000981s | byte equality observed |
| vec_index_test.test | 10 | 0.000975s | 0.001028s | 0.000969s | byte equality observed |
| vec_register_test.test | 10 | 0.000975s | 0.001009s | 0.001011s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000983s | 0.001008s | 0.000996s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001009s | 0.000991s | 0.000980s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000975s | 0.000985s | 0.000992s | byte equality observed |
| zero_mat_test.test | 10 | 0.000984s | 0.000971s | 0.001006s | byte equality observed |
| zero_quat_test.test | 10 | 0.000972s | 0.000986s | 0.000990s | byte equality observed |
| zero_vec_test.test | 10 | 0.000967s | 0.001031s | 0.001021s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
