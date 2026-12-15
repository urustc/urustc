# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.259084 | 0.644916 | 0.765982 | 0.002077 | 0.001937 | 0.002106 |
| mat_traits_array_test.test | RUN | 0.193521 | 0.653280 | 0.611252 | 0.001620 | 0.001726 | 0.001548 |
| mat_traits_std_array_test.test | RUN | 0.200653 | 0.492413 | 0.623462 | 0.001594 | 0.001553 | 0.001288 |
| vec_traits_array_test.test | RUN | 0.175997 | 0.487196 | 0.531103 | 0.001578 | 0.001670 | 0.001455 |
| vec_traits_gnuc_test.test | RUN | 0.318590 | 0.612521 | 1.020891 | 0.001626 | 0.001538 | 0.001747 |
| vec_traits_std_array_test.test | RUN | 0.170089 | 0.383527 | 0.519325 | 0.001600 | 0.001525 | 0.001592 |
| quat_traits_array_test.test | RUN | 0.167952 | 0.513156 | 0.518293 | 0.001552 | 0.001713 | 0.001484 |
| quat_traits_std_array_test.test | RUN | 0.172672 | 0.401473 | 0.531596 | 0.001462 | 0.001642 | 0.001644 |
| access_m_test.test | RUN | 0.266259 | 0.959272 | 1.131243 | 0.001501 | 0.001806 | 0.001581 |
| access_m_fail1.test | COMPILE_FAIL | 0.026416 | 0.042712 | 0.086487 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.025352 | 0.041539 | 0.086787 | — | — | — |
| access_q_test.test | RUN | 0.228987 | 0.493862 | 0.672482 | 0.001571 | 0.001653 | 0.001700 |
| access_q_fail.test | COMPILE_FAIL | 0.020345 | 0.034269 | 0.067902 | — | — | — |
| access_v_test.test | RUN | 0.227697 | 0.484625 | 0.666376 | 0.001449 | 0.001477 | 0.001501 |
| access_v_fail1.test | COMPILE_FAIL | 0.017838 | 0.029446 | 0.059780 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.017931 | 0.031453 | 0.058754 | — | — | — |
| assign_test.test | RUN | 0.345462 | 0.794092 | 1.176582 | 0.001840 | 0.001997 | 0.001769 |
| to_string_test.test | RUN | 0.389426 | 1.236366 | 6.826262 | 0.001429 | 0.001658 | 0.001800 |
| cmp_vv_test.test | RUN | 0.276065 | 0.654525 | 0.857246 | 0.001624 | 0.001740 | 0.001598 |
| cross_test.test | RUN | 0.278274 | 0.587158 | 0.809814 | 0.001333 | 0.001706 | 0.001711 |
| div_eq_vs_test.test | RUN | 0.261963 | 0.544579 | 0.814355 | 0.001731 | 0.001640 | 0.001872 |
| div_vs_test.test | RUN | 0.273717 | 0.656732 | 0.863806 | 0.001376 | 0.001736 | 0.001557 |
| dot_vv_test.test | RUN | 0.259532 | 0.589126 | 0.778052 | 0.001678 | 0.001709 | 0.001761 |
| eq_vv_test.test | RUN | 0.285098 | 0.659035 | 0.877474 | 0.001472 | 0.001742 | 0.001523 |
| mag_v_test.test | RUN | 0.258683 | 0.545680 | 0.734752 | 0.001761 | 0.001730 | 0.001542 |
| mag_sqr_v_test.test | RUN | 0.260430 | 0.544290 | 0.781596 | 0.001652 | 0.001784 | 0.001496 |
| minus_v_test.test | RUN | 0.268258 | 0.630271 | 0.837027 | 0.001271 | 0.001792 | 0.001262 |
| minus_eq_vv_test.test | RUN | 0.267429 | 0.616203 | 0.770311 | 0.001506 | 0.001666 | 0.001732 |
| minus_vv_test.test | RUN | 0.273928 | 0.665942 | 0.866704 | 0.001527 | 0.001565 | 0.001763 |
| mul_eq_vs_test.test | RUN | 0.253792 | 0.543449 | 0.772940 | 0.001648 | 0.001647 | 0.001606 |
| mul_vs_test.test | RUN | 0.262425 | 0.676927 | 0.867535 | 0.001313 | 0.001854 | 0.001679 |
| mul_sv_test.test | RUN | 0.273158 | 0.671996 | 0.879052 | 0.001503 | 0.001813 | 0.001737 |
| mul_vm_test.test | RUN | 0.368601 | 1.166608 | 1.254677 | 0.001339 | 0.001746 | 0.001748 |
| normalize_v_test.test | RUN | 0.275726 | 0.817904 | 0.877886 | 0.001499 | 0.001724 | 0.001628 |
| plus_eq_vv_test.test | RUN | 0.261742 | 0.611033 | 0.828688 | 0.001858 | 0.001788 | 0.001747 |
| plus_vv_test.test | RUN | 0.272239 | 0.675323 | 0.836303 | 0.001604 | 0.001856 | 0.001568 |
| scalar_cast_v_test.test | RUN | 0.253912 | 0.496000 | 0.734920 | 0.001611 | 0.001571 | 0.001114 |
| vec_index_test.test | RUN | 0.222460 | 0.506499 | 0.671103 | 0.001552 | 0.001720 | 0.001406 |
| vec_register_test.test | RUN | 0.148076 | 0.456189 | 0.507217 | 0.001667 | 0.001507 | 0.001534 |
| cmp_mm_test.test | RUN | 0.423142 | 1.445035 | 1.697892 | 0.001759 | 0.001469 | 0.001721 |
| determinant_test.test | RUN | 0.303196 | 0.762140 | 0.961676 | 0.001673 | 0.001850 | 0.001844 |
| div_eq_ms_test.test | RUN | 0.309002 | 0.690930 | 1.097940 | 0.001381 | 0.001578 | 0.001710 |
| div_ms_test.test | RUN | 0.358745 | 1.075865 | 1.311642 | 0.001757 | 0.001592 | 0.001817 |
| eq_mm_test.test | RUN | 0.420833 | 1.336227 | 1.588027 | 0.001851 | 0.001633 | 0.001537 |
| minus_m_test.test | RUN | 0.355615 | 1.075405 | 1.253278 | 0.001491 | 0.001754 | 0.001491 |
| minus_eq_mm_test.test | RUN | 0.338392 | 0.992176 | 1.170615 | 0.001431 | 0.001665 | 0.001618 |
| minus_mm_test.test | RUN | 0.368775 | 1.271631 | 1.338938 | 0.001699 | 0.001794 | 0.001776 |
| mul_eq_mm_test.test | RUN | 0.313482 | 0.936158 | 1.053843 | 0.001768 | 0.001618 | 0.001672 |
| mul_eq_ms_test.test | RUN | 0.310302 | 0.696074 | 1.093517 | 0.001663 | 0.001767 | 0.001717 |
| mul_mm_test.test | RUN | 0.422683 | 2.067127 | 1.680916 | 0.001807 | 0.001535 | 0.001693 |
| mul_ms_test.test | RUN | 0.363691 | 1.093405 | 1.292787 | 0.001646 | 0.001733 | 0.001169 |
| mul_sm_test.test | RUN | 0.354247 | 1.098859 | 1.355130 | 0.001744 | 0.001564 | 0.001599 |
| mul_mv_test.test | RUN | 0.371250 | 1.177355 | 1.363857 | 0.001667 | 0.001862 | 0.001754 |
| inverse_m_test.test | RUN | 0.465436 | 2.106021 | 1.865027 | 0.001764 | 0.001605 | 0.001311 |
| plus_eq_mm_test.test | RUN | 0.337335 | 0.994634 | 1.200410 | 0.001608 | 0.001786 | 0.001801 |
| plus_mm_test.test | RUN | 0.374499 | 1.273051 | 1.387888 | 0.001694 | 0.001658 | 0.001464 |
| scalar_cast_m_test.test | RUN | 0.301979 | 0.592979 | 0.899290 | 0.001793 | 0.001746 | 0.001726 |
| mat_index_test.test | RUN | 0.225036 | 0.549853 | 0.740133 | 0.001510 | 0.001749 | 0.001721 |
| cmp_qq_test.test | RUN | 0.255891 | 0.529876 | 0.710354 | 0.001717 | 0.001767 | 0.001581 |
| conjugate_test.test | RUN | 0.249354 | 0.529806 | 0.726604 | 0.001684 | 0.001797 | 0.001495 |
| normalize_q_test.test | RUN | 0.265163 | 0.588418 | 0.761982 | 0.001768 | 0.001679 | 0.001521 |
| div_eq_qs_test.test | RUN | 0.249841 | 0.515621 | 0.713110 | 0.001265 | 0.001352 | 0.001508 |
| div_qs_test.test | RUN | 0.250715 | 0.528355 | 0.733318 | 0.001714 | 0.001774 | 0.001701 |
| dot_qq_test.test | RUN | 0.254722 | 0.515251 | 0.731840 | 0.001686 | 0.001800 | 0.001322 |
| eq_qq_test.test | RUN | 0.260866 | 0.545410 | 0.747814 | 0.001754 | 0.001693 | 0.001740 |
| inverse_q_test.test | RUN | 0.301019 | 0.710163 | 0.955635 | 0.001702 | 0.001611 | 0.001702 |
| mag_q_test.test | RUN | 0.248329 | 0.518783 | 0.719383 | 0.001791 | 0.001464 | 0.001658 |
| mag_sqr_q_test.test | RUN | 0.257686 | 0.524537 | 0.734050 | 0.001656 | 0.001797 | 0.001521 |
| minus_q_test.test | RUN | 0.254994 | 0.525690 | 0.739153 | 0.001524 | 0.001787 | 0.001760 |
| minus_eq_qq_test.test | RUN | 0.260042 | 0.517934 | 0.716371 | 0.001682 | 0.001666 | 0.001781 |
| minus_qq_test.test | RUN | 0.253014 | 0.543627 | 0.752697 | 0.001601 | 0.001607 | 0.001515 |
| mul_eq_qs_test.test | RUN | 0.253848 | 0.500854 | 0.730710 | 0.001578 | 0.001854 | 0.001549 |
| mul_qs_test.test | RUN | 0.253192 | 0.526312 | 0.745181 | 0.001760 | 0.001807 | 0.001694 |
| mul_qv_test.test | RUN | 0.312332 | 0.728428 | 0.960692 | 0.001740 | 0.001831 | 0.001697 |
| mul_qq_test.test | RUN | 0.313604 | 0.735881 | 0.933132 | 0.001712 | 0.001525 | 0.001543 |
| mul_eq_qq_test.test | RUN | 0.303225 | 0.736217 | 0.911660 | 0.001572 | 0.001620 | 0.001651 |
| plus_eq_qq_test.test | RUN | 0.252778 | 0.515533 | 0.732986 | 0.001646 | 0.001675 | 0.001663 |
| plus_qq_test.test | RUN | 0.256452 | 0.534211 | 0.734896 | 0.001674 | 0.001432 | 0.001694 |
| scalar_cast_q_test.test | RUN | 0.256987 | 0.488164 | 0.720801 | 0.001721 | 0.001797 | 0.001452 |
| slerp_test.test | RUN | 0.274782 | 1.004966 | 0.869805 | 0.018900 | 0.014313 | 0.015524 |
| convert_to_test.test | RUN | 0.374332 | 0.930627 | 1.352139 | 0.001739 | 0.001731 | 0.001598 |
| rot_mat_test.test | RUN | 0.555029 | 4.158158 | 3.994061 | 0.053327 | 0.038728 | 0.035822 |
| rot_quat_test.test | RUN | 0.309544 | 0.852539 | 0.939684 | 0.001733 | 0.001834 | 0.001672 |
| rotx_mat_test.test | RUN | 0.340506 | 1.120223 | 1.249454 | 0.001615 | 0.001726 | 0.001725 |
| rotx_quat_test.test | RUN | 0.307729 | 0.725083 | 0.884161 | 0.001772 | 0.001713 | 0.001760 |
| roty_mat_test.test | RUN | 0.351358 | 1.105262 | 1.237571 | 0.001806 | 0.001832 | 0.001766 |
| roty_quat_test.test | RUN | 0.308086 | 0.737508 | 0.818376 | 0.001629 | 0.001805 | 0.001587 |
| rotz_mat_test.test | RUN | 0.359623 | 1.248843 | 1.292986 | 0.001675 | 0.001491 | 0.001772 |
| rotz_quat_test.test | RUN | 0.303811 | 0.722343 | 0.873733 | 0.001539 | 0.001684 | 0.001478 |
| zero_vec_test.test | RUN | 0.262000 | 0.624110 | 0.717096 | 0.001649 | 0.001580 | 0.001553 |
| zero_mat_test.test | RUN | 0.330529 | 1.016082 | 1.114190 | 0.001322 | 0.001482 | 0.001549 |
| zero_quat_test.test | RUN | 0.246671 | 0.534686 | 0.762559 | 0.001728 | 0.001625 | 0.001720 |
| identity_mat_test.test | RUN | 0.303210 | 0.755383 | 0.912862 | 0.001698 | 0.001656 | 0.001567 |
| identity_quat_test.test | RUN | 0.248788 | 0.507107 | 0.738335 | 0.001651 | 0.001820 | 0.001695 |
| col_test.test | RUN | 0.474815 | 1.581714 | 2.048847 | 0.001524 | 0.001709 | 0.001660 |
| col_mat_test.test | RUN | 0.312665 | 0.734124 | 0.999139 | 0.001583 | 0.001767 | 0.001732 |
| neg_col_test.test | RUN | 0.345768 | 1.011542 | 1.292650 | 0.001608 | 0.001755 | 0.001279 |
| neg_row_test.test | RUN | 0.360297 | 1.043177 | 1.247720 | 0.001608 | 0.001869 | 0.001761 |
| del_col_test.test | RUN | 0.365068 | 1.139508 | 1.286408 | 0.001776 | 0.001790 | 0.001652 |
| del_row_test.test | RUN | 0.364253 | 1.097906 | 1.283153 | 0.001734 | 0.001945 | 0.001694 |
| del_row_col_test.test | RUN | 0.511443 | 2.125687 | 2.470894 | 0.001768 | 0.001752 | 0.001738 |
| swap_cols_test.test | RUN | 0.614837 | 2.816597 | 2.963569 | 0.001792 | 0.001904 | 0.001764 |
| swap_rows_test.test | RUN | 0.681262 | 2.971139 | 2.976023 | 0.001597 | 0.001484 | 0.001804 |
| diag_test.test | RUN | 0.316379 | 0.763825 | 1.142193 | 0.001702 | 0.001789 | 0.001684 |
| diag_mat_test.test | RUN | 0.328189 | 0.745025 | 0.961211 | 0.001754 | 0.001712 | 0.001603 |
| row_test.test | RUN | 0.471595 | 1.578728 | 1.998190 | 0.001512 | 0.001828 | 0.001584 |
| row_mat_test.test | RUN | 0.323535 | 0.704636 | 0.941841 | 0.001568 | 0.001702 | 0.001550 |
| transpose_test.test | RUN | 0.369930 | 1.089581 | 1.323101 | 0.001299 | 0.001542 | 0.001667 |
| translation_test.test | RUN | 0.302734 | 0.682127 | 1.006419 | 0.001608 | 0.001612 | 0.001690 |
| translation_mat_test.test | RUN | 0.331740 | 0.696218 | 1.095764 | 0.001695 | 0.001479 | 0.001612 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.115531 | 0.212498 | 0.276772 | — | — | — |
| swizzle2_test2.test | RUN | 0.136881 | 0.297022 | 0.418174 | 0.001456 | 0.001718 | 0.001332 |
| swizzle2_test3.test | RUN | 0.138266 | 0.297554 | 0.385095 | 0.001355 | 0.001639 | 0.001241 |
| swizzle2_test4.test | RUN | 0.137428 | 0.297051 | 0.392587 | 0.001511 | 0.001745 | 0.001561 |
| swizzle2_test.test | RUN | 0.428764 | 0.842547 | 1.340977 | 0.001693 | 0.001693 | 0.001534 |
| swizzle3_test2.test | RUN | 0.157145 | 0.329924 | 0.474896 | 0.001777 | 0.001645 | 0.001566 |
| swizzle3_test3.test | RUN | 0.157680 | 0.315849 | 0.457150 | 0.001192 | 0.001580 | 0.001574 |
| swizzle3_test4.test | RUN | 0.159235 | 0.332443 | 0.463872 | 0.001562 | 0.001255 | 0.001347 |
| swizzle3_test.test | RUN | 0.430721 | 0.863663 | 1.327700 | 0.001489 | 0.001598 | 0.001732 |
| swizzle4_test2.test | RUN | 0.250222 | 0.471748 | 0.787852 | 0.001623 | 0.001836 | 0.001556 |
| swizzle4_test3.test | RUN | 0.260911 | 0.451601 | 0.810296 | 0.001368 | 0.001446 | 0.001762 |
| swizzle4_test4.test | RUN | 0.263706 | 0.452319 | 0.779786 | 0.001673 | 0.001762 | 0.001656 |
| swizzle4_test.test | RUN | 0.433983 | 0.931232 | 1.375241 | 0.001598 | 0.001640 | 0.001680 |
| deduce_scalar_test.test | COMPILE | 0.020567 | 0.047743 | 0.070759 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.170442 | 0.351651 | 0.469071 | 0.001729 | 0.001646 | 0.001642 |
| deduce_scalar_mv_test.test | RUN | 0.201323 | 0.404946 | 0.572952 | 0.001556 | 0.001607 | 0.001532 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.019307 | 0.030416 | 0.056932 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.019854 | 0.042255 | 0.064570 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.019387 | 0.041129 | 0.058604 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.020462 | 0.040734 | 0.055035 | — | — | — |
| interop_test.test | RUN | 0.184645 | 0.506081 | 0.858992 | 0.000595 | 0.000771 | 0.001027 |
| transform_test.test | RUN | 0.403818 | 0.684434 | 1.187366 | 0.001254 | 0.001236 | 0.001283 |
| projection_test.test | RUN | 0.265046 | 0.584361 | 0.693114 | 0.001301 | 0.001390 | 0.001543 |
| scalar_traits_test.test | COMPILE | 0.021220 | 0.041922 | 0.067369 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.961×† | 0.907×, 1.015× | 1.018× |
| clang | 0.884×† | 0.924×, 0.843× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000978s | 0.001001s | 0.000975s | byte equality observed |
| access_q_test.test | 10 | 0.000986s | 0.001014s | 0.000995s | byte equality observed |
| access_v_test.test | 10 | 0.000997s | 0.001025s | 0.000969s | byte equality observed |
| assign_test.test | 10 | 0.000977s | 0.000991s | 0.000981s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000990s | 0.001000s | 0.000974s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000975s | 0.001003s | 0.000999s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000979s | 0.001012s | 0.001006s | byte equality observed |
| col_mat_test.test | 10 | 0.001003s | 0.001030s | 0.000985s | byte equality observed |
| col_test.test | 10 | 0.001016s | 0.000986s | 0.000990s | byte equality observed |
| conjugate_test.test | 10 | 0.000984s | 0.000982s | 0.000973s | byte equality observed |
| convert_to_test.test | 10 | 0.000986s | 0.001012s | 0.000985s | byte equality observed |
| cross_test.test | 10 | 0.001015s | 0.000957s | 0.000987s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001014s | 0.001007s | 0.000990s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001009s | 0.001052s | 0.000987s | byte equality observed |
| del_col_test.test | 10 | 0.000993s | 0.001004s | 0.001037s | byte equality observed |
| del_row_col_test.test | 10 | 0.000998s | 0.000972s | 0.000997s | byte equality observed |
| del_row_test.test | 10 | 0.000972s | 0.000993s | 0.000978s | byte equality observed |
| determinant_test.test | 10 | 0.001011s | 0.001016s | 0.001041s | byte equality observed |
| diag_mat_test.test | 10 | 0.001000s | 0.001024s | 0.000992s | byte equality observed |
| diag_test.test | 10 | 0.000995s | 0.001002s | 0.000963s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000992s | 0.001028s | 0.001003s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000988s | 0.001022s | 0.000972s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001004s | 0.000984s | 0.000986s | byte equality observed |
| div_ms_test.test | 10 | 0.001008s | 0.001036s | 0.000998s | byte equality observed |
| div_qs_test.test | 10 | 0.000992s | 0.000997s | 0.000974s | byte equality observed |
| div_vs_test.test | 10 | 0.000971s | 0.001009s | 0.001013s | byte equality observed |
| dot_qq_test.test | 10 | 0.000974s | 0.001004s | 0.000966s | byte equality observed |
| dot_vv_test.test | 10 | 0.000986s | 0.001004s | 0.000966s | byte equality observed |
| eq_mm_test.test | 10 | 0.001007s | 0.001031s | 0.001010s | byte equality observed |
| eq_qq_test.test | 10 | 0.001010s | 0.001013s | 0.000982s | byte equality observed |
| eq_vv_test.test | 10 | 0.000985s | 0.000986s | 0.000994s | byte equality observed |
| identity_mat_test.test | 10 | 0.001011s | 0.000975s | 0.000977s | byte equality observed |
| identity_quat_test.test | 10 | 0.001003s | 0.000988s | 0.000990s | byte equality observed |
| interop_test.test | 10 | 0.000469s | 0.000462s | 0.000965s | byte equality observed |
| inverse_m_test.test | 10 | 0.001043s | 0.001021s | 0.001017s | byte equality observed |
| inverse_q_test.test | 10 | 0.001004s | 0.000991s | 0.000958s | byte equality observed |
| mag_q_test.test | 10 | 0.000984s | 0.000984s | 0.000953s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001007s | 0.000995s | 0.001014s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001007s | 0.000972s | 0.001001s | byte equality observed |
| mag_v_test.test | 10 | 0.001007s | 0.001010s | 0.000968s | byte equality observed |
| mat_index_test.test | 10 | 0.000992s | 0.000996s | 0.000991s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000979s | 0.001027s | 0.000982s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000991s | 0.000974s | 0.000981s | byte equality observed |
| math_test.test | 10 | 0.001512s | 0.001449s | 0.001301s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000969s | 0.000996s | 0.000988s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000997s | 0.001004s | 0.000987s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000988s | 0.001020s | 0.000982s | byte equality observed |
| minus_m_test.test | 10 | 0.001006s | 0.000978s | 0.000969s | byte equality observed |
| minus_mm_test.test | 10 | 0.001005s | 0.000988s | 0.000964s | byte equality observed |
| minus_q_test.test | 10 | 0.001003s | 0.000995s | 0.000975s | byte equality observed |
| minus_qq_test.test | 10 | 0.001009s | 0.001001s | 0.000971s | byte equality observed |
| minus_v_test.test | 10 | 0.000982s | 0.001009s | 0.000967s | byte equality observed |
| minus_vv_test.test | 10 | 0.000986s | 0.001033s | 0.001000s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000986s | 0.000958s | 0.000959s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000966s | 0.001010s | 0.000958s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001002s | 0.001012s | 0.000992s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000992s | 0.000997s | 0.000976s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000979s | 0.001017s | 0.000961s | byte equality observed |
| mul_mm_test.test | 10 | 0.000995s | 0.000988s | 0.000984s | byte equality observed |
| mul_ms_test.test | 10 | 0.000990s | 0.000997s | 0.000994s | byte equality observed |
| mul_mv_test.test | 10 | 0.000989s | 0.000989s | 0.000982s | byte equality observed |
| mul_qq_test.test | 10 | 0.000986s | 0.001043s | 0.001033s | byte equality observed |
| mul_qs_test.test | 10 | 0.000973s | 0.001012s | 0.001008s | byte equality observed |
| mul_qv_test.test | 10 | 0.000990s | 0.001045s | 0.000985s | byte equality observed |
| mul_sm_test.test | 10 | 0.000986s | 0.001005s | 0.001003s | byte equality observed |
| mul_sv_test.test | 10 | 0.000984s | 0.000987s | 0.000984s | byte equality observed |
| mul_vm_test.test | 10 | 0.000991s | 0.001040s | 0.001003s | byte equality observed |
| mul_vs_test.test | 10 | 0.001011s | 0.001002s | 0.000968s | byte equality observed |
| neg_col_test.test | 10 | 0.000975s | 0.000963s | 0.000986s | byte equality observed |
| neg_row_test.test | 10 | 0.000979s | 0.001003s | 0.001022s | byte equality observed |
| normalize_q_test.test | 10 | 0.000961s | 0.000992s | 0.000996s | byte equality observed |
| normalize_v_test.test | 10 | 0.000998s | 0.000989s | 0.001015s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000978s | 0.001004s | 0.000995s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000975s | 0.001009s | 0.000966s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000963s | 0.001001s | 0.000992s | byte equality observed |
| plus_mm_test.test | 10 | 0.000977s | 0.001000s | 0.000996s | byte equality observed |
| plus_qq_test.test | 10 | 0.001003s | 0.000983s | 0.000947s | byte equality observed |
| plus_vv_test.test | 10 | 0.001013s | 0.000985s | 0.000975s | byte equality observed |
| projection_test.test | 10 | 0.001002s | 0.000997s | 0.000987s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000967s | 0.000988s | 0.000996s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000949s | 0.000974s | 0.000973s | byte equality observed |
| rot_mat_test.test | 1 | 0.037493s | 0.024946s | 0.025700s | byte equality observed |
| rot_quat_test.test | 10 | 0.000933s | 0.000991s | 0.000944s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000959s | 0.001004s | 0.000979s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001019s | 0.001035s | 0.001003s | byte equality observed |
| roty_mat_test.test | 10 | 0.001004s | 0.000988s | 0.000997s | byte equality observed |
| roty_quat_test.test | 10 | 0.001007s | 0.000988s | 0.000995s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001014s | 0.001002s | 0.001025s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000995s | 0.000977s | 0.001025s | byte equality observed |
| row_mat_test.test | 10 | 0.001027s | 0.001023s | 0.000999s | byte equality observed |
| row_test.test | 10 | 0.000991s | 0.001036s | 0.001001s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001000s | 0.000995s | 0.001025s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000987s | 0.000972s | 0.001012s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000954s | 0.000948s | 0.000963s | byte equality observed |
| slerp_test.test | 2 | 0.013300s | 0.011325s | 0.011651s | byte equality observed |
| swap_cols_test.test | 10 | 0.000936s | 0.000929s | 0.000947s | byte equality observed |
| swap_rows_test.test | 10 | 0.000987s | 0.000953s | 0.001001s | byte equality observed |
| swizzle2_test.test | 10 | 0.001017s | 0.000991s | 0.000986s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000979s | 0.001000s | 0.000995s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000975s | 0.001010s | 0.000994s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000982s | 0.000972s | 0.001016s | byte equality observed |
| swizzle3_test.test | 10 | 0.000986s | 0.001000s | 0.001017s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000977s | 0.001014s | 0.000975s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000975s | 0.001008s | 0.001011s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000979s | 0.000998s | 0.000992s | byte equality observed |
| swizzle4_test.test | 10 | 0.001010s | 0.001004s | 0.000975s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000968s | 0.000999s | 0.001012s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000991s | 0.000977s | 0.000972s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000982s | 0.000989s | 0.001015s | byte equality observed |
| to_string_test.test | 10 | 0.001009s | 0.001058s | 0.001012s | byte equality observed |
| transform_test.test | 10 | 0.000981s | 0.000998s | 0.000994s | byte equality observed |
| translation_mat_test.test | 10 | 0.000987s | 0.000998s | 0.001018s | byte equality observed |
| translation_test.test | 10 | 0.000983s | 0.000998s | 0.000984s | byte equality observed |
| transpose_test.test | 10 | 0.000990s | 0.001000s | 0.001002s | byte equality observed |
| vec_index_test.test | 10 | 0.000989s | 0.001034s | 0.001029s | byte equality observed |
| vec_register_test.test | 10 | 0.001002s | 0.001021s | 0.001017s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001012s | 0.001016s | 0.000988s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000984s | 0.001018s | 0.001014s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000983s | 0.001007s | 0.001021s | byte equality observed |
| zero_mat_test.test | 10 | 0.001001s | 0.000989s | 0.000986s | byte equality observed |
| zero_quat_test.test | 10 | 0.001004s | 0.001006s | 0.001014s | byte equality observed |
| zero_vec_test.test | 10 | 0.001001s | 0.001076s | 0.000982s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
