# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.289432 | 0.784680 | 0.833904 | 0.002299 | 0.002078 | 0.002161 |
| mat_traits_array_test.test | RUN | 0.223359 | 0.764408 | 0.652719 | 0.001487 | 0.001493 | 0.001612 |
| mat_traits_std_array_test.test | RUN | 0.223290 | 0.586642 | 0.661981 | 0.001652 | 0.001511 | 0.001321 |
| vec_traits_array_test.test | RUN | 0.196503 | 0.601686 | 0.556099 | 0.001421 | 0.001805 | 0.001425 |
| vec_traits_gnuc_test.test | RUN | 0.354532 | 0.733271 | 1.041456 | 0.001672 | 0.001578 | 0.001506 |
| vec_traits_std_array_test.test | RUN | 0.195038 | 0.469710 | 0.544618 | 0.001664 | 0.001715 | 0.001494 |
| quat_traits_array_test.test | RUN | 0.193889 | 0.634632 | 0.535216 | 0.001648 | 0.001484 | 0.001370 |
| quat_traits_std_array_test.test | RUN | 0.192458 | 0.483125 | 0.535839 | 0.001502 | 0.001686 | 0.001581 |
| access_m_test.test | RUN | 0.304328 | 1.129213 | 1.262077 | 0.001694 | 0.001663 | 0.001429 |
| access_m_fail1.test | COMPILE_FAIL | 0.029592 | 0.049744 | 0.079353 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.029041 | 0.048156 | 0.076351 | — | — | — |
| access_q_test.test | RUN | 0.252276 | 0.570286 | 0.740777 | 0.001644 | 0.001674 | 0.001630 |
| access_q_fail.test | COMPILE_FAIL | 0.022380 | 0.037951 | 0.065703 | — | — | — |
| access_v_test.test | RUN | 0.250797 | 0.603987 | 0.735291 | 0.001500 | 0.001605 | 0.001586 |
| access_v_fail1.test | COMPILE_FAIL | 0.019247 | 0.035533 | 0.057872 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.020515 | 0.035709 | 0.058629 | — | — | — |
| assign_test.test | RUN | 0.379638 | 0.967344 | 1.343216 | 0.001615 | 0.001696 | 0.001678 |
| to_string_test.test | RUN | 0.462743 | 1.589096 | 7.859862 | 0.001596 | 0.001600 | 0.001533 |
| cmp_vv_test.test | RUN | 0.308465 | 0.772231 | 0.894554 | 0.001726 | 0.001698 | 0.001559 |
| cross_test.test | RUN | 0.303378 | 0.716884 | 0.872388 | 0.001452 | 0.001636 | 0.001464 |
| div_eq_vs_test.test | RUN | 0.289942 | 0.653713 | 0.852121 | 0.001613 | 0.001818 | 0.001720 |
| div_vs_test.test | RUN | 0.299123 | 0.817651 | 0.906462 | 0.001621 | 0.001594 | 0.001394 |
| dot_vv_test.test | RUN | 0.292017 | 0.742411 | 0.824106 | 0.001668 | 0.001655 | 0.001682 |
| eq_vv_test.test | RUN | 0.321728 | 0.815388 | 0.943735 | 0.001643 | 0.001516 | 0.001401 |
| mag_v_test.test | RUN | 0.290321 | 0.675617 | 0.817546 | 0.001754 | 0.001830 | 0.001503 |
| mag_sqr_v_test.test | RUN | 0.288423 | 0.668857 | 0.779113 | 0.001678 | 0.001756 | 0.001407 |
| minus_v_test.test | RUN | 0.287014 | 0.780546 | 0.862676 | 0.001566 | 0.001693 | 0.001574 |
| minus_eq_vv_test.test | RUN | 0.293067 | 0.751934 | 0.872524 | 0.001653 | 0.001514 | 0.001644 |
| minus_vv_test.test | RUN | 0.306860 | 0.823947 | 0.917619 | 0.001821 | 0.001573 | 0.001642 |
| mul_eq_vs_test.test | RUN | 0.289925 | 0.649762 | 0.830498 | 0.001499 | 0.001730 | 0.001720 |
| mul_vs_test.test | RUN | 0.303813 | 0.822914 | 0.929299 | 0.001424 | 0.001774 | 0.001656 |
| mul_sv_test.test | RUN | 0.306277 | 0.818078 | 0.927191 | 0.001696 | 0.001759 | 0.001538 |
| mul_vm_test.test | RUN | 0.420683 | 1.466482 | 1.437742 | 0.001650 | 0.001814 | 0.001592 |
| normalize_v_test.test | RUN | 0.313179 | 1.000120 | 0.942977 | 0.001572 | 0.001696 | 0.001715 |
| plus_eq_vv_test.test | RUN | 0.294979 | 0.756366 | 0.797718 | 0.001471 | 0.001699 | 0.001687 |
| plus_vv_test.test | RUN | 0.308946 | 0.810496 | 0.866550 | 0.001516 | 0.001798 | 0.001420 |
| scalar_cast_v_test.test | RUN | 0.280558 | 0.597426 | 0.780262 | 0.001401 | 0.001726 | 0.001610 |
| vec_index_test.test | RUN | 0.247557 | 0.611324 | 0.715597 | 0.001564 | 0.001787 | 0.001639 |
| vec_register_test.test | RUN | 0.164199 | 0.560903 | 0.516238 | 0.001602 | 0.001758 | 0.001675 |
| cmp_mm_test.test | RUN | 0.527066 | 1.792706 | 1.909139 | 0.001693 | 0.001737 | 0.001688 |
| determinant_test.test | RUN | 0.335069 | 0.910065 | 1.009097 | 0.001566 | 0.001777 | 0.001752 |
| div_eq_ms_test.test | RUN | 0.343298 | 0.844843 | 1.134623 | 0.001497 | 0.001575 | 0.001688 |
| div_ms_test.test | RUN | 0.398470 | 1.351915 | 1.394985 | 0.001557 | 0.001802 | 0.001638 |
| eq_mm_test.test | RUN | 0.502594 | 1.664903 | 1.784153 | 0.001560 | 0.001732 | 0.001570 |
| minus_m_test.test | RUN | 0.386793 | 1.328394 | 1.347740 | 0.001638 | 0.001673 | 0.001543 |
| minus_eq_mm_test.test | RUN | 0.379182 | 1.240606 | 1.234253 | 0.001419 | 0.001739 | 0.001739 |
| minus_mm_test.test | RUN | 0.420215 | 1.569992 | 1.482971 | 0.001649 | 0.001642 | 0.001687 |
| mul_eq_mm_test.test | RUN | 0.345904 | 1.151517 | 1.111574 | 0.001760 | 0.001451 | 0.001630 |
| mul_eq_ms_test.test | RUN | 0.340296 | 0.859029 | 1.145710 | 0.001462 | 0.001578 | 0.001718 |
| mul_mm_test.test | RUN | 0.516421 | 2.498260 | 1.889961 | 0.001476 | 0.001600 | 0.001658 |
| mul_ms_test.test | RUN | 0.404307 | 1.359671 | 1.410033 | 0.001657 | 0.001697 | 0.001653 |
| mul_sm_test.test | RUN | 0.405138 | 1.352528 | 1.418878 | 0.001767 | 0.001629 | 0.001510 |
| mul_mv_test.test | RUN | 0.426649 | 1.394611 | 1.445557 | 0.001670 | 0.001218 | 0.001730 |
| inverse_m_test.test | RUN | 0.562611 | 2.597966 | 2.035432 | 0.001836 | 0.001838 | 0.001541 |
| plus_eq_mm_test.test | RUN | 0.386312 | 1.228143 | 1.246539 | 0.001599 | 0.001765 | 0.001698 |
| plus_mm_test.test | RUN | 0.412700 | 1.557967 | 1.475948 | 0.001480 | 0.001773 | 0.001411 |
| scalar_cast_m_test.test | RUN | 0.321970 | 0.697552 | 0.915702 | 0.001665 | 0.001608 | 0.001657 |
| mat_index_test.test | RUN | 0.260450 | 0.671570 | 0.785855 | 0.001809 | 0.001597 | 0.001729 |
| cmp_qq_test.test | RUN | 0.283589 | 0.604945 | 0.756043 | 0.001708 | 0.001717 | 0.001611 |
| conjugate_test.test | RUN | 0.277653 | 0.636696 | 0.785520 | 0.001569 | 0.001720 | 0.001617 |
| normalize_q_test.test | RUN | 0.289744 | 0.712354 | 0.806393 | 0.001540 | 0.001734 | 0.001392 |
| div_eq_qs_test.test | RUN | 0.277519 | 0.596638 | 0.772206 | 0.001666 | 0.001656 | 0.001716 |
| div_qs_test.test | RUN | 0.282443 | 0.636019 | 0.783673 | 0.001681 | 0.001759 | 0.001674 |
| dot_qq_test.test | RUN | 0.281810 | 0.623121 | 0.789667 | 0.001569 | 0.001816 | 0.001602 |
| eq_qq_test.test | RUN | 0.286481 | 0.649893 | 0.797059 | 0.001561 | 0.001724 | 0.001521 |
| inverse_q_test.test | RUN | 0.348728 | 0.862112 | 0.998955 | 0.001656 | 0.001738 | 0.001500 |
| mag_q_test.test | RUN | 0.280568 | 0.630621 | 0.773095 | 0.001732 | 0.001575 | 0.001472 |
| mag_sqr_q_test.test | RUN | 0.283864 | 0.632011 | 0.763955 | 0.001647 | 0.001797 | 0.001760 |
| minus_q_test.test | RUN | 0.279971 | 0.639917 | 0.780514 | 0.001474 | 0.001774 | 0.001560 |
| minus_eq_qq_test.test | RUN | 0.281130 | 0.641014 | 0.788528 | 0.001703 | 0.001780 | 0.001498 |
| minus_qq_test.test | RUN | 0.282021 | 0.643897 | 0.786369 | 0.001765 | 0.001584 | 0.001409 |
| mul_eq_qs_test.test | RUN | 0.283018 | 0.605452 | 0.776059 | 0.001914 | 0.001766 | 0.001576 |
| mul_qs_test.test | RUN | 0.284448 | 0.632256 | 0.798089 | 0.001936 | 0.001743 | 0.001698 |
| mul_qv_test.test | RUN | 0.367066 | 0.870063 | 1.027927 | 0.001744 | 0.001696 | 0.001720 |
| mul_qq_test.test | RUN | 0.341251 | 0.877117 | 1.002273 | 0.001734 | 0.001512 | 0.001419 |
| mul_eq_qq_test.test | RUN | 0.337047 | 0.889863 | 0.984965 | 0.001519 | 0.001636 | 0.001670 |
| plus_eq_qq_test.test | RUN | 0.275913 | 0.631629 | 0.786613 | 0.001599 | 0.001623 | 0.001540 |
| plus_qq_test.test | RUN | 0.282471 | 0.645960 | 0.817833 | 0.001517 | 0.001565 | 0.001620 |
| scalar_cast_q_test.test | RUN | 0.279381 | 0.590078 | 0.797937 | 0.001732 | 0.001654 | 0.001661 |
| slerp_test.test | RUN | 0.304710 | 1.240467 | 0.949357 | 0.020488 | 0.017722 | 0.018750 |
| convert_to_test.test | RUN | 0.415803 | 1.126379 | 1.476480 | 0.001726 | 0.001691 | 0.001698 |
| rot_mat_test.test | RUN | 0.751799 | 5.311265 | 4.823018 | 0.044959 | 0.044569 | 0.047686 |
| rot_quat_test.test | RUN | 0.345674 | 1.050984 | 1.060093 | 0.001858 | 0.001766 | 0.001784 |
| rotx_mat_test.test | RUN | 0.379477 | 1.388787 | 1.377827 | 0.001536 | 0.001763 | 0.001732 |
| rotx_quat_test.test | RUN | 0.346873 | 0.879571 | 0.973078 | 0.001542 | 0.001692 | 0.001752 |
| roty_mat_test.test | RUN | 0.378894 | 1.386783 | 1.338490 | 0.002098 | 0.001846 | 0.001638 |
| roty_quat_test.test | RUN | 0.342080 | 0.882756 | 0.992888 | 0.001869 | 0.001643 | 0.001800 |
| rotz_mat_test.test | RUN | 0.382050 | 1.565516 | 1.477036 | 0.001550 | 0.001682 | 0.001643 |
| rotz_quat_test.test | RUN | 0.338166 | 0.894502 | 0.919898 | 0.001708 | 0.001590 | 0.001651 |
| zero_vec_test.test | RUN | 0.294972 | 0.760380 | 0.818343 | 0.001743 | 0.001815 | 0.001682 |
| zero_mat_test.test | RUN | 0.353410 | 1.273449 | 1.182123 | 0.001611 | 0.001604 | 0.001625 |
| zero_quat_test.test | RUN | 0.275560 | 0.631337 | 0.738794 | 0.001699 | 0.001746 | 0.001563 |
| identity_mat_test.test | RUN | 0.326978 | 0.954192 | 1.011735 | 0.001552 | 0.001608 | 0.001629 |
| identity_quat_test.test | RUN | 0.289172 | 0.606973 | 0.790850 | 0.001631 | 0.001760 | 0.001704 |
| col_test.test | RUN | 0.529936 | 1.885912 | 2.277231 | 0.001580 | 0.001594 | 0.001528 |
| col_mat_test.test | RUN | 0.348823 | 0.882312 | 1.042189 | 0.001714 | 0.001767 | 0.001618 |
| neg_col_test.test | RUN | 0.393200 | 1.234966 | 1.359891 | 0.001678 | 0.001770 | 0.001638 |
| neg_row_test.test | RUN | 0.401312 | 1.275608 | 1.374685 | 0.001670 | 0.001667 | 0.001709 |
| del_col_test.test | RUN | 0.409199 | 1.255330 | 1.390863 | 0.001851 | 0.001801 | 0.001620 |
| del_row_test.test | RUN | 0.410864 | 1.262585 | 1.391486 | 0.001723 | 0.001728 | 0.001714 |
| del_row_col_test.test | RUN | 0.584643 | 2.573483 | 2.601510 | 0.001778 | 0.001641 | 0.001598 |
| swap_cols_test.test | RUN | 0.715796 | 3.456279 | 3.237205 | 0.001724 | 0.001761 | 0.001703 |
| swap_rows_test.test | RUN | 0.747629 | 3.619678 | 3.275012 | 0.001756 | 0.001802 | 0.001749 |
| diag_test.test | RUN | 0.361444 | 0.934160 | 1.227331 | 0.001734 | 0.001676 | 0.001659 |
| diag_mat_test.test | RUN | 0.357845 | 0.899214 | 1.074004 | 0.001725 | 0.001787 | 0.001500 |
| row_test.test | RUN | 0.542767 | 1.974768 | 2.223721 | 0.001696 | 0.001780 | 0.001780 |
| row_mat_test.test | RUN | 0.347917 | 0.876754 | 1.040709 | 0.001790 | 0.001793 | 0.001718 |
| transpose_test.test | RUN | 0.409029 | 1.324253 | 1.430965 | 0.001602 | 0.001525 | 0.001536 |
| translation_test.test | RUN | 0.330852 | 0.824714 | 1.072268 | 0.001740 | 0.001158 | 0.001660 |
| translation_mat_test.test | RUN | 0.362087 | 0.857453 | 1.130336 | 0.001713 | 0.001548 | 0.001542 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.123736 | 0.237366 | 0.315091 | — | — | — |
| swizzle2_test2.test | RUN | 0.149914 | 0.358633 | 0.425888 | 0.001623 | 0.001624 | 0.001740 |
| swizzle2_test3.test | RUN | 0.149276 | 0.351603 | 0.427127 | 0.001419 | 0.001555 | 0.001516 |
| swizzle2_test4.test | RUN | 0.151504 | 0.361958 | 0.429193 | 0.001506 | 0.001640 | 0.001424 |
| swizzle2_test.test | RUN | 0.482417 | 0.999965 | 1.353357 | 0.001681 | 0.001478 | 0.001742 |
| swizzle3_test2.test | RUN | 0.169920 | 0.383988 | 0.476424 | 0.001628 | 0.001772 | 0.001638 |
| swizzle3_test3.test | RUN | 0.169088 | 0.394104 | 0.476364 | 0.001544 | 0.001497 | 0.001494 |
| swizzle3_test4.test | RUN | 0.168058 | 0.388527 | 0.477764 | 0.001413 | 0.001591 | 0.001490 |
| swizzle3_test.test | RUN | 0.467529 | 1.020188 | 1.359726 | 0.001727 | 0.001700 | 0.001668 |
| swizzle4_test2.test | RUN | 0.279252 | 0.561530 | 0.772967 | 0.001666 | 0.001519 | 0.001616 |
| swizzle4_test3.test | RUN | 0.275357 | 0.568628 | 0.781722 | 0.001515 | 0.001614 | 0.001448 |
| swizzle4_test4.test | RUN | 0.281951 | 0.562260 | 0.738878 | 0.001614 | 0.001574 | 0.001641 |
| swizzle4_test.test | RUN | 0.475039 | 1.109126 | 1.405070 | 0.001386 | 0.001764 | 0.001682 |
| deduce_scalar_test.test | COMPILE | 0.024235 | 0.053793 | 0.074074 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.186022 | 0.424893 | 0.497218 | 0.001811 | 0.001782 | 0.001526 |
| deduce_scalar_mv_test.test | RUN | 0.223764 | 0.491792 | 0.636163 | 0.001661 | 0.001604 | 0.001600 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.019812 | 0.035228 | 0.054389 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.022248 | 0.047311 | 0.065741 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.020533 | 0.043806 | 0.063758 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.021644 | 0.046624 | 0.061496 | — | — | — |
| interop_test.test | RUN | 0.222992 | 0.605360 | 0.883906 | 0.000774 | 0.000587 | 0.001630 |
| transform_test.test | RUN | 0.396937 | 0.897883 | 1.233960 | 0.001268 | 0.001241 | 0.001187 |
| projection_test.test | RUN | 0.258054 | 0.693578 | 0.704053 | 0.001267 | 0.001284 | 0.001297 |
| scalar_traits_test.test | COMPILE | 0.022325 | 0.048884 | 0.067673 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.971×† | 1.017×, 0.925× | 0.947× |
| clang | 1.075× | 1.075×, 1.076× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001042s | 0.001048s | 0.001049s | byte equality observed |
| access_q_test.test | 10 | 0.001048s | 0.001068s | 0.001055s | byte equality observed |
| access_v_test.test | 10 | 0.001057s | 0.001028s | 0.001076s | byte equality observed |
| assign_test.test | 10 | 0.001075s | 0.001048s | 0.001110s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001077s | 0.001068s | 0.001073s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001045s | 0.001065s | 0.001089s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001105s | 0.001061s | 0.001082s | byte equality observed |
| col_mat_test.test | 10 | 0.001060s | 0.001067s | 0.001060s | byte equality observed |
| col_test.test | 10 | 0.001073s | 0.001039s | 0.001070s | byte equality observed |
| conjugate_test.test | 10 | 0.001065s | 0.001023s | 0.001098s | byte equality observed |
| convert_to_test.test | 10 | 0.001078s | 0.001068s | 0.001102s | byte equality observed |
| cross_test.test | 10 | 0.001081s | 0.001052s | 0.001089s | byte equality observed |
| deduce_scalar_mq_test.test | 8 | 0.001044s | 0.001040s | 0.001070s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001106s | 0.001068s | 0.001069s | byte equality observed |
| del_col_test.test | 10 | 0.001024s | 0.001070s | 0.001066s | byte equality observed |
| del_row_col_test.test | 10 | 0.001035s | 0.001084s | 0.001049s | byte equality observed |
| del_row_test.test | 10 | 0.001043s | 0.001047s | 0.001075s | byte equality observed |
| determinant_test.test | 10 | 0.001073s | 0.001062s | 0.001116s | byte equality observed |
| diag_mat_test.test | 10 | 0.001058s | 0.001094s | 0.001046s | byte equality observed |
| diag_test.test | 10 | 0.001048s | 0.001062s | 0.001041s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001051s | 0.001040s | 0.001083s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001036s | 0.001056s | 0.001059s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001043s | 0.001050s | 0.001056s | byte equality observed |
| div_ms_test.test | 10 | 0.001054s | 0.001092s | 0.001100s | byte equality observed |
| div_qs_test.test | 10 | 0.001041s | 0.001041s | 0.001053s | byte equality observed |
| div_vs_test.test | 10 | 0.001045s | 0.001016s | 0.001082s | byte equality observed |
| dot_qq_test.test | 10 | 0.001052s | 0.001030s | 0.001040s | byte equality observed |
| dot_vv_test.test | 10 | 0.001068s | 0.001077s | 0.001070s | byte equality observed |
| eq_mm_test.test | 10 | 0.001035s | 0.001038s | 0.001101s | byte equality observed |
| eq_qq_test.test | 10 | 0.001052s | 0.001090s | 0.001054s | byte equality observed |
| eq_vv_test.test | 10 | 0.001056s | 0.001028s | 0.001042s | byte equality observed |
| identity_mat_test.test | 10 | 0.001040s | 0.001041s | 0.001063s | byte equality observed |
| identity_quat_test.test | 10 | 0.001047s | 0.001029s | 0.001060s | byte equality observed |
| interop_test.test | 10 | 0.000483s | 0.000453s | 0.001045s | byte equality observed |
| inverse_m_test.test | 10 | 0.001124s | 0.001106s | 0.001095s | byte equality observed |
| inverse_q_test.test | 10 | 0.001050s | 0.001058s | 0.001062s | byte equality observed |
| mag_q_test.test | 10 | 0.001062s | 0.001051s | 0.001064s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001041s | 0.001041s | 0.001074s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001063s | 0.001058s | 0.001057s | byte equality observed |
| mag_v_test.test | 10 | 0.001044s | 0.001067s | 0.001090s | byte equality observed |
| mat_index_test.test | 10 | 0.001055s | 0.001041s | 0.001097s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001083s | 0.001039s | 0.001069s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001033s | 0.001030s | 0.001049s | byte equality observed |
| math_test.test | 10 | 0.001595s | 0.001508s | 0.001372s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001050s | 0.001054s | 0.001027s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001041s | 0.001036s | 0.001036s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001038s | 0.001035s | 0.001007s | byte equality observed |
| minus_m_test.test | 10 | 0.001070s | 0.001082s | 0.001069s | byte equality observed |
| minus_mm_test.test | 10 | 0.001053s | 0.001045s | 0.001051s | byte equality observed |
| minus_q_test.test | 10 | 0.001073s | 0.001056s | 0.001119s | byte equality observed |
| minus_qq_test.test | 10 | 0.001092s | 0.001070s | 0.001050s | byte equality observed |
| minus_v_test.test | 10 | 0.001056s | 0.001071s | 0.001074s | byte equality observed |
| minus_vv_test.test | 10 | 0.001068s | 0.001057s | 0.001046s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001039s | 0.001039s | 0.001115s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001080s | 0.001046s | 0.001110s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001090s | 0.001033s | 0.001102s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001073s | 0.001029s | 0.001092s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001056s | 0.001034s | 0.001102s | byte equality observed |
| mul_mm_test.test | 10 | 0.001050s | 0.001061s | 0.001141s | byte equality observed |
| mul_ms_test.test | 10 | 0.001043s | 0.001052s | 0.001100s | byte equality observed |
| mul_mv_test.test | 10 | 0.001092s | 0.001060s | 0.001113s | byte equality observed |
| mul_qq_test.test | 10 | 0.001071s | 0.001027s | 0.001140s | byte equality observed |
| mul_qs_test.test | 10 | 0.001035s | 0.001016s | 0.001138s | byte equality observed |
| mul_qv_test.test | 10 | 0.001056s | 0.001083s | 0.001129s | byte equality observed |
| mul_sm_test.test | 10 | 0.001046s | 0.001022s | 0.001146s | byte equality observed |
| mul_sv_test.test | 10 | 0.001029s | 0.001060s | 0.001132s | byte equality observed |
| mul_vm_test.test | 10 | 0.001083s | 0.001042s | 0.001163s | byte equality observed |
| mul_vs_test.test | 10 | 0.001039s | 0.001033s | 0.001163s | byte equality observed |
| neg_col_test.test | 10 | 0.001045s | 0.001004s | 0.001184s | byte equality observed |
| neg_row_test.test | 10 | 0.001063s | 0.001062s | 0.001205s | byte equality observed |
| normalize_q_test.test | 10 | 0.001069s | 0.001041s | 0.001187s | byte equality observed |
| normalize_v_test.test | 10 | 0.001069s | 0.001085s | 0.001161s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001046s | 0.001031s | 0.001182s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001034s | 0.001020s | 0.001186s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001083s | 0.001036s | 0.001208s | byte equality observed |
| plus_mm_test.test | 10 | 0.001030s | 0.001112s | 0.001207s | byte equality observed |
| plus_qq_test.test | 10 | 0.001046s | 0.001067s | 0.001198s | byte equality observed |
| plus_vv_test.test | 10 | 0.001029s | 0.001072s | 0.001181s | byte equality observed |
| projection_test.test | 10 | 0.001069s | 0.001025s | 0.001191s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001035s | 0.001047s | 0.001193s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001018s | 0.000976s | 0.001174s | byte equality observed |
| rot_mat_test.test | 1 | 0.031044s | 0.031531s | 0.042554s | byte equality observed |
| rot_quat_test.test | 10 | 0.001003s | 0.000958s | 0.001224s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001064s | 0.001010s | 0.001215s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001118s | 0.001039s | 0.001129s | byte equality observed |
| roty_mat_test.test | 10 | 0.001135s | 0.001072s | 0.001160s | byte equality observed |
| roty_quat_test.test | 10 | 0.001163s | 0.001108s | 0.001200s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001187s | 0.001055s | 0.001237s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001148s | 0.001068s | 0.001215s | byte equality observed |
| row_mat_test.test | 10 | 0.001123s | 0.001088s | 0.001206s | byte equality observed |
| row_test.test | 10 | 0.001135s | 0.001067s | 0.001210s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001121s | 0.001123s | 0.001202s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001136s | 0.001105s | 0.001207s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001089s | 0.001047s | 0.001204s | byte equality observed |
| slerp_test.test | 2 | 0.016981s | 0.013080s | 0.017428s | byte equality observed |
| swap_cols_test.test | 10 | 0.001090s | 0.000984s | 0.001219s | byte equality observed |
| swap_rows_test.test | 10 | 0.001111s | 0.001083s | 0.001196s | byte equality observed |
| swizzle2_test.test | 10 | 0.001137s | 0.001081s | 0.001200s | byte equality observed |
| swizzle2_test2.test | 9 | 0.001165s | 0.001073s | 0.001212s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001114s | 0.001145s | 0.001167s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001126s | 0.001045s | 0.001227s | byte equality observed |
| swizzle3_test.test | 10 | 0.001130s | 0.001035s | 0.001229s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001094s | 0.001056s | 0.001215s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001107s | 0.001038s | 0.001213s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001109s | 0.001125s | 0.001202s | byte equality observed |
| swizzle4_test.test | 10 | 0.001135s | 0.001139s | 0.001188s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001130s | 0.001121s | 0.001208s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001082s | 0.001130s | 0.001209s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001157s | 0.001132s | 0.001190s | byte equality observed |
| to_string_test.test | 10 | 0.001142s | 0.001188s | 0.001252s | byte equality observed |
| transform_test.test | 10 | 0.001119s | 0.001156s | 0.001179s | byte equality observed |
| translation_mat_test.test | 10 | 0.001106s | 0.001138s | 0.001209s | byte equality observed |
| translation_test.test | 10 | 0.001141s | 0.001121s | 0.001201s | byte equality observed |
| transpose_test.test | 10 | 0.001121s | 0.001119s | 0.001184s | byte equality observed |
| vec_index_test.test | 10 | 0.001155s | 0.001160s | 0.001192s | byte equality observed |
| vec_register_test.test | 10 | 0.001141s | 0.001149s | 0.001206s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001131s | 0.001122s | 0.001192s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001108s | 0.001145s | 0.001198s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001115s | 0.001122s | 0.001186s | byte equality observed |
| zero_mat_test.test | 10 | 0.001134s | 0.001189s | 0.001203s | byte equality observed |
| zero_quat_test.test | 10 | 0.001101s | 0.001127s | 0.001208s | byte equality observed |
| zero_vec_test.test | 10 | 0.001162s | 0.001126s | 0.001199s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
