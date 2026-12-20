# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.254561 | 0.653474 | 0.802859 | 0.002073 | 0.002150 | 0.002209 |
| mat_traits_array_test.test | RUN | 0.198524 | 0.658177 | 0.612476 | 0.001408 | 0.001291 | 0.001670 |
| mat_traits_std_array_test.test | RUN | 0.198580 | 0.505756 | 0.646971 | 0.001529 | 0.001594 | 0.001423 |
| vec_traits_array_test.test | RUN | 0.174067 | 0.500168 | 0.528825 | 0.001476 | 0.001651 | 0.001350 |
| vec_traits_gnuc_test.test | RUN | 0.324214 | 0.625864 | 1.092104 | 0.001601 | 0.001753 | 0.001598 |
| vec_traits_std_array_test.test | RUN | 0.174308 | 0.396011 | 0.542146 | 0.001477 | 0.001616 | 0.001483 |
| quat_traits_array_test.test | RUN | 0.171673 | 0.530073 | 0.538442 | 0.001460 | 0.001641 | 0.001438 |
| quat_traits_std_array_test.test | RUN | 0.173126 | 0.408534 | 0.546914 | 0.001453 | 0.001658 | 0.001414 |
| access_m_test.test | RUN | 0.268024 | 0.964601 | 1.160746 | 0.001391 | 0.001874 | 0.001662 |
| access_m_fail1.test | COMPILE_FAIL | 0.026477 | 0.042541 | 0.070299 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.026335 | 0.044310 | 0.082301 | — | — | — |
| access_q_test.test | RUN | 0.231056 | 0.490605 | 0.699774 | 0.001755 | 0.001762 | 0.001832 |
| access_q_fail.test | COMPILE_FAIL | 0.020244 | 0.032776 | 0.068150 | — | — | — |
| access_v_test.test | RUN | 0.227640 | 0.516196 | 0.690779 | 0.001340 | 0.001712 | 0.001651 |
| access_v_fail1.test | COMPILE_FAIL | 0.018357 | 0.032826 | 0.063794 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.018248 | 0.032553 | 0.059198 | — | — | — |
| assign_test.test | RUN | 0.336426 | 0.794379 | 1.213412 | 0.001495 | 0.001836 | 0.001777 |
| to_string_test.test | RUN | 0.407843 | 1.307452 | 7.090502 | 0.001438 | 0.001864 | 0.001930 |
| cmp_vv_test.test | RUN | 0.280089 | 0.668044 | 0.837488 | 0.001347 | 0.001708 | 0.001923 |
| cross_test.test | RUN | 0.283100 | 0.586735 | 0.876636 | 0.001640 | 0.001933 | 0.001575 |
| div_eq_vs_test.test | RUN | 0.261510 | 0.561846 | 0.823530 | 0.001718 | 0.001764 | 0.001849 |
| div_vs_test.test | RUN | 0.272002 | 0.684259 | 0.876592 | 0.001392 | 0.001748 | 0.001765 |
| dot_vv_test.test | RUN | 0.262952 | 0.619535 | 0.782432 | 0.001564 | 0.001799 | 0.001369 |
| eq_vv_test.test | RUN | 0.282718 | 0.695908 | 0.898850 | 0.001500 | 0.001510 | 0.001594 |
| mag_v_test.test | RUN | 0.262458 | 0.591039 | 0.792805 | 0.001580 | 0.001518 | 0.001464 |
| mag_sqr_v_test.test | RUN | 0.260971 | 0.561745 | 0.746677 | 0.001608 | 0.001800 | 0.001480 |
| minus_v_test.test | RUN | 0.267070 | 0.655526 | 0.810897 | 0.001322 | 0.001698 | 0.001755 |
| minus_eq_vv_test.test | RUN | 0.265243 | 0.644715 | 0.864805 | 0.001475 | 0.001694 | 0.001792 |
| minus_vv_test.test | RUN | 0.274075 | 0.694685 | 0.904813 | 0.001600 | 0.001790 | 0.001586 |
| mul_eq_vs_test.test | RUN | 0.265822 | 0.544761 | 0.826590 | 0.001418 | 0.001711 | 0.001590 |
| mul_vs_test.test | RUN | 0.277972 | 0.695907 | 0.854640 | 0.001549 | 0.001846 | 0.001528 |
| mul_sv_test.test | RUN | 0.272263 | 0.674106 | 0.887259 | 0.001273 | 0.001863 | 0.001643 |
| mul_vm_test.test | RUN | 0.382994 | 1.196272 | 1.272451 | 0.001604 | 0.001549 | 0.001808 |
| normalize_v_test.test | RUN | 0.287560 | 0.851577 | 0.917822 | 0.001636 | 0.001769 | 0.001738 |
| plus_eq_vv_test.test | RUN | 0.268962 | 0.632563 | 0.865012 | 0.001212 | 0.001717 | 0.001554 |
| plus_vv_test.test | RUN | 0.279515 | 0.695651 | 0.864812 | 0.001476 | 0.001845 | 0.001441 |
| scalar_cast_v_test.test | RUN | 0.257786 | 0.523441 | 0.798218 | 0.001481 | 0.001730 | 0.001624 |
| vec_index_test.test | RUN | 0.224718 | 0.520047 | 0.711330 | 0.001681 | 0.001546 | 0.001430 |
| vec_register_test.test | RUN | 0.147711 | 0.481669 | 0.511855 | 0.001740 | 0.001778 | 0.001594 |
| cmp_mm_test.test | RUN | 0.450844 | 1.502057 | 1.749854 | 0.001767 | 0.001506 | 0.001782 |
| determinant_test.test | RUN | 0.298170 | 0.764833 | 0.990404 | 0.001787 | 0.001469 | 0.001788 |
| div_eq_ms_test.test | RUN | 0.309010 | 0.715132 | 1.118587 | 0.001816 | 0.001662 | 0.001722 |
| div_ms_test.test | RUN | 0.354817 | 1.126820 | 1.339945 | 0.001714 | 0.001523 | 0.001752 |
| eq_mm_test.test | RUN | 0.432665 | 1.356795 | 1.639694 | 0.001744 | 0.001872 | 0.001665 |
| minus_m_test.test | RUN | 0.353134 | 1.096314 | 1.282839 | 0.001666 | 0.001818 | 0.001816 |
| minus_eq_mm_test.test | RUN | 0.329326 | 1.031208 | 1.195217 | 0.001505 | 0.001775 | 0.001565 |
| minus_mm_test.test | RUN | 0.371226 | 1.298148 | 1.366613 | 0.001744 | 0.001877 | 0.001798 |
| mul_eq_mm_test.test | RUN | 0.305404 | 0.962067 | 1.074918 | 0.001798 | 0.001384 | 0.001778 |
| mul_eq_ms_test.test | RUN | 0.307754 | 0.712731 | 1.069362 | 0.001793 | 0.001455 | 0.001877 |
| mul_mm_test.test | RUN | 0.461055 | 2.119876 | 1.736548 | 0.001594 | 0.001698 | 0.001602 |
| mul_ms_test.test | RUN | 0.358764 | 1.153302 | 1.414114 | 0.001506 | 0.001785 | 0.001814 |
| mul_sm_test.test | RUN | 0.368314 | 1.126662 | 1.359883 | 0.001682 | 0.001594 | 0.001977 |
| mul_mv_test.test | RUN | 0.385257 | 1.194646 | 1.374243 | 0.001692 | 0.001630 | 0.001825 |
| inverse_m_test.test | RUN | 0.480733 | 2.154466 | 1.929361 | 0.001812 | 0.001773 | 0.001770 |
| plus_eq_mm_test.test | RUN | 0.334770 | 1.032385 | 1.133305 | 0.001752 | 0.001817 | 0.001708 |
| plus_mm_test.test | RUN | 0.369102 | 1.302854 | 1.442914 | 0.001763 | 0.001868 | 0.001592 |
| scalar_cast_m_test.test | RUN | 0.288350 | 0.592826 | 0.897703 | 0.001632 | 0.001798 | 0.001877 |
| mat_index_test.test | RUN | 0.234128 | 0.568712 | 0.730303 | 0.001722 | 0.001716 | 0.001626 |
| cmp_qq_test.test | RUN | 0.262322 | 0.520721 | 0.740811 | 0.001566 | 0.001714 | 0.001749 |
| conjugate_test.test | RUN | 0.251869 | 0.558833 | 0.761540 | 0.001654 | 0.001790 | 0.001650 |
| normalize_q_test.test | RUN | 0.260946 | 0.590484 | 0.781156 | 0.001584 | 0.001714 | 0.001596 |
| div_eq_qs_test.test | RUN | 0.254939 | 0.516496 | 0.737505 | 0.001635 | 0.001548 | 0.001777 |
| div_qs_test.test | RUN | 0.258985 | 0.560469 | 0.748290 | 0.001682 | 0.001852 | 0.001603 |
| dot_qq_test.test | RUN | 0.253767 | 0.529917 | 0.754762 | 0.001530 | 0.001840 | 0.001676 |
| eq_qq_test.test | RUN | 0.261193 | 0.571896 | 0.758265 | 0.001538 | 0.001843 | 0.001758 |
| inverse_q_test.test | RUN | 0.306371 | 0.719471 | 0.953073 | 0.001785 | 0.001739 | 0.001697 |
| mag_q_test.test | RUN | 0.257758 | 0.542972 | 0.734027 | 0.001601 | 0.001815 | 0.001754 |
| mag_sqr_q_test.test | RUN | 0.263652 | 0.540992 | 0.743808 | 0.001532 | 0.001882 | 0.001817 |
| minus_q_test.test | RUN | 0.261269 | 0.539797 | 0.739215 | 0.001688 | 0.001708 | 0.001864 |
| minus_eq_qq_test.test | RUN | 0.260997 | 0.556177 | 0.765274 | 0.001693 | 0.001766 | 0.001746 |
| minus_qq_test.test | RUN | 0.250995 | 0.556215 | 0.750344 | 0.001644 | 0.001754 | 0.001605 |
| mul_eq_qs_test.test | RUN | 0.259634 | 0.508996 | 0.748589 | 0.001586 | 0.001814 | 0.001609 |
| mul_qs_test.test | RUN | 0.261729 | 0.531437 | 0.795336 | 0.001723 | 0.001748 | 0.001946 |
| mul_qv_test.test | RUN | 0.313919 | 0.759464 | 1.002027 | 0.001840 | 0.001916 | 0.001762 |
| mul_qq_test.test | RUN | 0.304840 | 0.762035 | 0.916198 | 0.001645 | 0.001674 | 0.001512 |
| mul_eq_qq_test.test | RUN | 0.306556 | 0.729165 | 0.977304 | 0.001752 | 0.001589 | 0.001602 |
| plus_eq_qq_test.test | RUN | 0.260334 | 0.541111 | 0.780725 | 0.001772 | 0.001692 | 0.001580 |
| plus_qq_test.test | RUN | 0.262091 | 0.533968 | 0.715218 | 0.001760 | 0.001843 | 0.001821 |
| scalar_cast_q_test.test | RUN | 0.263730 | 0.501034 | 0.764815 | 0.001703 | 0.001657 | 0.001722 |
| slerp_test.test | RUN | 0.280607 | 1.045653 | 0.930311 | 0.018091 | 0.014582 | 0.015754 |
| convert_to_test.test | RUN | 0.377612 | 0.942851 | 1.348810 | 0.001773 | 0.001691 | 0.002010 |
| rot_mat_test.test | RUN | 0.618410 | 4.201856 | 4.286198 | 0.054081 | 0.038422 | 0.035624 |
| rot_quat_test.test | RUN | 0.311000 | 0.881930 | 1.016238 | 0.001444 | 0.001838 | 0.001836 |
| rotx_mat_test.test | RUN | 0.331250 | 1.145408 | 1.246752 | 0.001710 | 0.001836 | 0.001717 |
| rotx_quat_test.test | RUN | 0.310281 | 0.743540 | 0.913903 | 0.001572 | 0.001811 | 0.001678 |
| roty_mat_test.test | RUN | 0.337030 | 1.144946 | 1.275183 | 0.001716 | 0.001858 | 0.001712 |
| roty_quat_test.test | RUN | 0.302746 | 0.742093 | 0.830193 | 0.001637 | 0.001808 | 0.001717 |
| rotz_mat_test.test | RUN | 0.334642 | 1.284113 | 1.305273 | 0.001618 | 0.001620 | 0.001904 |
| rotz_quat_test.test | RUN | 0.307251 | 0.756009 | 0.856871 | 0.001572 | 0.001710 | 0.001466 |
| zero_vec_test.test | RUN | 0.261111 | 0.638712 | 0.760881 | 0.001677 | 0.001563 | 0.001439 |
| zero_mat_test.test | RUN | 0.322470 | 1.050111 | 1.140981 | 0.001702 | 0.001797 | 0.001596 |
| zero_quat_test.test | RUN | 0.255919 | 0.528125 | 0.772134 | 0.001494 | 0.001614 | 0.001434 |
| identity_mat_test.test | RUN | 0.297880 | 0.802695 | 0.980631 | 0.001562 | 0.001660 | 0.001349 |
| identity_quat_test.test | RUN | 0.256787 | 0.511053 | 0.784209 | 0.001695 | 0.001800 | 0.001706 |
| col_test.test | RUN | 0.465682 | 1.624586 | 2.172203 | 0.001592 | 0.001762 | 0.001704 |
| col_mat_test.test | RUN | 0.317503 | 0.728281 | 1.045576 | 0.001620 | 0.001860 | 0.001870 |
| neg_col_test.test | RUN | 0.353551 | 1.062288 | 1.330216 | 0.001740 | 0.001806 | 0.001688 |
| neg_row_test.test | RUN | 0.369626 | 1.045033 | 1.325684 | 0.001688 | 0.001407 | 0.001371 |
| del_col_test.test | RUN | 0.377490 | 1.153262 | 1.311611 | 0.001837 | 0.001932 | 0.001920 |
| del_row_test.test | RUN | 0.365868 | 1.139049 | 1.362894 | 0.001653 | 0.001882 | 0.001780 |
| del_row_col_test.test | RUN | 0.519452 | 2.156965 | 2.524863 | 0.001726 | 0.001857 | 0.001691 |
| swap_cols_test.test | RUN | 0.644246 | 2.915645 | 3.167662 | 0.001698 | 0.001629 | 0.001518 |
| swap_rows_test.test | RUN | 0.657101 | 3.054828 | 3.162331 | 0.001566 | 0.001534 | 0.001847 |
| diag_test.test | RUN | 0.316666 | 0.762508 | 1.072442 | 0.001737 | 0.001802 | 0.001820 |
| diag_mat_test.test | RUN | 0.334599 | 0.771797 | 0.990945 | 0.001637 | 0.001810 | 0.001572 |
| row_test.test | RUN | 0.473980 | 1.671831 | 2.134808 | 0.001608 | 0.001786 | 0.001658 |
| row_mat_test.test | RUN | 0.322403 | 0.725079 | 0.955256 | 0.001876 | 0.001768 | 0.002130 |
| transpose_test.test | RUN | 0.364780 | 1.133238 | 1.410601 | 0.001740 | 0.001820 | 0.001670 |
| translation_test.test | RUN | 0.294773 | 0.711089 | 1.026008 | 0.001379 | 0.001624 | 0.001290 |
| translation_mat_test.test | RUN | 0.333897 | 0.745517 | 1.098909 | 0.001680 | 0.001743 | 0.001713 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.114534 | 0.206083 | 0.336477 | — | — | — |
| swizzle2_test2.test | RUN | 0.139500 | 0.306141 | 0.409568 | 0.001324 | 0.001513 | 0.001714 |
| swizzle2_test3.test | RUN | 0.137638 | 0.318688 | 0.431639 | 0.001488 | 0.001726 | 0.001454 |
| swizzle2_test4.test | RUN | 0.141215 | 0.305024 | 0.410180 | 0.001410 | 0.001716 | 0.001287 |
| swizzle2_test.test | RUN | 0.428734 | 0.832282 | 1.396910 | 0.001672 | 0.001326 | 0.001626 |
| swizzle3_test2.test | RUN | 0.151469 | 0.323689 | 0.474549 | 0.001301 | 0.001852 | 0.001343 |
| swizzle3_test3.test | RUN | 0.149915 | 0.330860 | 0.474260 | 0.001625 | 0.001848 | 0.001363 |
| swizzle3_test4.test | RUN | 0.154200 | 0.323339 | 0.486185 | 0.001412 | 0.001715 | 0.001795 |
| swizzle3_test.test | RUN | 0.429870 | 0.871431 | 1.373937 | 0.001643 | 0.001820 | 0.001770 |
| swizzle4_test2.test | RUN | 0.253853 | 0.461943 | 0.814895 | 0.001606 | 0.001974 | 0.001818 |
| swizzle4_test3.test | RUN | 0.261137 | 0.489173 | 0.841341 | 0.001426 | 0.001604 | 0.001756 |
| swizzle4_test4.test | RUN | 0.261907 | 0.455718 | 0.805348 | 0.001655 | 0.001592 | 0.001757 |
| swizzle4_test.test | RUN | 0.434226 | 0.930854 | 1.416791 | 0.001548 | 0.001906 | 0.001878 |
| deduce_scalar_test.test | COMPILE | 0.021441 | 0.044282 | 0.073818 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.167222 | 0.353793 | 0.483821 | 0.001677 | 0.001776 | 0.001765 |
| deduce_scalar_mv_test.test | RUN | 0.199647 | 0.410209 | 0.601690 | 0.001644 | 0.001654 | 0.001830 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.017866 | 0.029976 | 0.059020 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.020503 | 0.041584 | 0.068683 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.018057 | 0.040714 | 0.065324 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.019699 | 0.040570 | 0.059771 | — | — | — |
| interop_test.test | RUN | 0.200319 | 0.518682 | 0.886632 | 0.000814 | 0.000833 | 0.001616 |
| transform_test.test | RUN | 0.354872 | 0.701603 | 1.066150 | 0.001252 | 0.001238 | 0.001329 |
| projection_test.test | RUN | 0.260086 | 0.600171 | 0.851241 | 0.001284 | 0.001422 | 0.001357 |
| scalar_traits_test.test | COMPILE | 0.020654 | 0.042756 | 0.070973 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.882×† | 0.853×, 0.911× | 1.089× |
| clang | 0.949×† | 0.984×, 0.914× | 0.919× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000993s | 0.000975s | 0.001006s | byte equality observed |
| access_q_test.test | 10 | 0.001006s | 0.000971s | 0.000988s | byte equality observed |
| access_v_test.test | 10 | 0.001014s | 0.000982s | 0.000985s | byte equality observed |
| assign_test.test | 10 | 0.000990s | 0.000985s | 0.000982s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000997s | 0.000972s | 0.000981s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000987s | 0.000971s | 0.000989s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000988s | 0.000968s | 0.001005s | byte equality observed |
| col_mat_test.test | 10 | 0.001012s | 0.000973s | 0.001001s | byte equality observed |
| col_test.test | 10 | 0.001007s | 0.000983s | 0.000980s | byte equality observed |
| conjugate_test.test | 10 | 0.000987s | 0.000989s | 0.000991s | byte equality observed |
| convert_to_test.test | 10 | 0.001020s | 0.000984s | 0.000984s | byte equality observed |
| cross_test.test | 10 | 0.000970s | 0.001003s | 0.001007s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001024s | 0.000971s | 0.000999s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000991s | 0.000985s | 0.000976s | byte equality observed |
| del_col_test.test | 10 | 0.000995s | 0.000990s | 0.000991s | byte equality observed |
| del_row_col_test.test | 10 | 0.001002s | 0.001021s | 0.001001s | byte equality observed |
| del_row_test.test | 10 | 0.000992s | 0.000979s | 0.001009s | byte equality observed |
| determinant_test.test | 10 | 0.001000s | 0.001012s | 0.000991s | byte equality observed |
| diag_mat_test.test | 10 | 0.000993s | 0.000990s | 0.001014s | byte equality observed |
| diag_test.test | 10 | 0.000964s | 0.000987s | 0.000985s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001006s | 0.000982s | 0.001015s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000993s | 0.000984s | 0.001008s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000992s | 0.000984s | 0.001035s | byte equality observed |
| div_ms_test.test | 10 | 0.001005s | 0.000987s | 0.001007s | byte equality observed |
| div_qs_test.test | 10 | 0.001002s | 0.000985s | 0.000956s | byte equality observed |
| div_vs_test.test | 10 | 0.000993s | 0.000989s | 0.000969s | byte equality observed |
| dot_qq_test.test | 10 | 0.000987s | 0.000979s | 0.001005s | byte equality observed |
| dot_vv_test.test | 10 | 0.001010s | 0.000960s | 0.000989s | byte equality observed |
| eq_mm_test.test | 10 | 0.001003s | 0.000989s | 0.001069s | byte equality observed |
| eq_qq_test.test | 10 | 0.000976s | 0.000973s | 0.000996s | byte equality observed |
| eq_vv_test.test | 10 | 0.001000s | 0.000979s | 0.001010s | byte equality observed |
| identity_mat_test.test | 10 | 0.000983s | 0.000969s | 0.000973s | byte equality observed |
| identity_quat_test.test | 10 | 0.001013s | 0.000995s | 0.000996s | byte equality observed |
| interop_test.test | 10 | 0.000478s | 0.000463s | 0.000986s | byte equality observed |
| inverse_m_test.test | 10 | 0.001035s | 0.001056s | 0.001042s | byte equality observed |
| inverse_q_test.test | 10 | 0.001028s | 0.000986s | 0.000990s | byte equality observed |
| mag_q_test.test | 10 | 0.000983s | 0.001004s | 0.001015s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000994s | 0.000990s | 0.001000s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000991s | 0.000999s | 0.000980s | byte equality observed |
| mag_v_test.test | 10 | 0.001013s | 0.001017s | 0.001022s | byte equality observed |
| mat_index_test.test | 10 | 0.001024s | 0.000990s | 0.001072s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001012s | 0.000995s | 0.001009s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000977s | 0.000985s | 0.000975s | byte equality observed |
| math_test.test | 10 | 0.001529s | 0.001465s | 0.001361s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000986s | 0.000977s | 0.000990s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000998s | 0.000984s | 0.000987s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000997s | 0.000983s | 0.000982s | byte equality observed |
| minus_m_test.test | 10 | 0.000991s | 0.001001s | 0.001002s | byte equality observed |
| minus_mm_test.test | 10 | 0.001012s | 0.000990s | 0.001026s | byte equality observed |
| minus_q_test.test | 10 | 0.001011s | 0.000982s | 0.001018s | byte equality observed |
| minus_qq_test.test | 10 | 0.001005s | 0.001015s | 0.001038s | byte equality observed |
| minus_v_test.test | 10 | 0.000975s | 0.000992s | 0.001062s | byte equality observed |
| minus_vv_test.test | 10 | 0.000999s | 0.000982s | 0.000999s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000985s | 0.000981s | 0.000998s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000984s | 0.000998s | 0.001012s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001006s | 0.001058s | 0.001045s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000992s | 0.001007s | 0.001025s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000991s | 0.000978s | 0.001017s | byte equality observed |
| mul_mm_test.test | 10 | 0.001005s | 0.000966s | 0.001032s | byte equality observed |
| mul_ms_test.test | 10 | 0.001028s | 0.000999s | 0.001018s | byte equality observed |
| mul_mv_test.test | 10 | 0.000999s | 0.000992s | 0.001046s | byte equality observed |
| mul_qq_test.test | 10 | 0.001043s | 0.000995s | 0.001034s | byte equality observed |
| mul_qs_test.test | 10 | 0.001006s | 0.000981s | 0.001020s | byte equality observed |
| mul_qv_test.test | 10 | 0.001008s | 0.000988s | 0.001014s | byte equality observed |
| mul_sm_test.test | 10 | 0.001019s | 0.000965s | 0.001067s | byte equality observed |
| mul_sv_test.test | 10 | 0.001012s | 0.000965s | 0.001077s | byte equality observed |
| mul_vm_test.test | 10 | 0.001004s | 0.001006s | 0.001027s | byte equality observed |
| mul_vs_test.test | 10 | 0.001022s | 0.000978s | 0.001054s | byte equality observed |
| neg_col_test.test | 10 | 0.001009s | 0.000981s | 0.001063s | byte equality observed |
| neg_row_test.test | 10 | 0.001038s | 0.000990s | 0.001049s | byte equality observed |
| normalize_q_test.test | 10 | 0.001013s | 0.000983s | 0.001062s | byte equality observed |
| normalize_v_test.test | 10 | 0.001031s | 0.000984s | 0.001063s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001040s | 0.001022s | 0.001057s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001023s | 0.000982s | 0.001045s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000996s | 0.001012s | 0.001082s | byte equality observed |
| plus_mm_test.test | 10 | 0.000988s | 0.000982s | 0.001041s | byte equality observed |
| plus_qq_test.test | 10 | 0.001025s | 0.000984s | 0.001053s | byte equality observed |
| plus_vv_test.test | 10 | 0.000993s | 0.000976s | 0.001082s | byte equality observed |
| projection_test.test | 10 | 0.001017s | 0.000988s | 0.001067s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001002s | 0.000994s | 0.001087s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000994s | 0.000950s | 0.001053s | byte equality observed |
| rot_mat_test.test | 1 | 0.037327s | 0.024869s | 0.028712s | byte equality observed |
| rot_quat_test.test | 10 | 0.000980s | 0.000950s | 0.001067s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000965s | 0.000982s | 0.001084s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000983s | 0.000999s | 0.001062s | byte equality observed |
| roty_mat_test.test | 10 | 0.001032s | 0.001007s | 0.001083s | byte equality observed |
| roty_quat_test.test | 10 | 0.001019s | 0.000978s | 0.001071s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001055s | 0.000986s | 0.001110s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001015s | 0.000972s | 0.001062s | byte equality observed |
| row_mat_test.test | 10 | 0.001024s | 0.000983s | 0.001056s | byte equality observed |
| row_test.test | 10 | 0.001007s | 0.000976s | 0.001078s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001022s | 0.000976s | 0.001078s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000991s | 0.000983s | 0.001102s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000987s | 0.000966s | 0.001045s | byte equality observed |
| slerp_test.test | 2 | 0.013582s | 0.011284s | 0.013225s | byte equality observed |
| swap_cols_test.test | 10 | 0.000955s | 0.000970s | 0.001057s | byte equality observed |
| swap_rows_test.test | 10 | 0.000981s | 0.000992s | 0.001066s | byte equality observed |
| swizzle2_test.test | 10 | 0.001003s | 0.001035s | 0.001062s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000994s | 0.000986s | 0.001023s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001036s | 0.001012s | 0.001071s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001003s | 0.001019s | 0.001051s | byte equality observed |
| swizzle3_test.test | 10 | 0.000995s | 0.001029s | 0.001075s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001021s | 0.001000s | 0.001041s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001001s | 0.000970s | 0.001068s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000991s | 0.000996s | 0.001076s | byte equality observed |
| swizzle4_test.test | 10 | 0.001000s | 0.000989s | 0.001042s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000985s | 0.000984s | 0.001069s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000994s | 0.000989s | 0.001075s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001027s | 0.001017s | 0.001063s | byte equality observed |
| to_string_test.test | 10 | 0.001019s | 0.001064s | 0.001088s | byte equality observed |
| transform_test.test | 10 | 0.001032s | 0.001002s | 0.001074s | byte equality observed |
| translation_mat_test.test | 10 | 0.000984s | 0.000985s | 0.001081s | byte equality observed |
| translation_test.test | 10 | 0.000986s | 0.001011s | 0.001084s | byte equality observed |
| transpose_test.test | 10 | 0.001005s | 0.000986s | 0.001067s | byte equality observed |
| vec_index_test.test | 10 | 0.001011s | 0.001013s | 0.001071s | byte equality observed |
| vec_register_test.test | 10 | 0.001021s | 0.000983s | 0.001066s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001021s | 0.000991s | 0.001068s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001009s | 0.000981s | 0.001072s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000977s | 0.001013s | 0.001089s | byte equality observed |
| zero_mat_test.test | 10 | 0.000996s | 0.000993s | 0.001037s | byte equality observed |
| zero_quat_test.test | 10 | 0.000999s | 0.001002s | 0.001045s | byte equality observed |
| zero_vec_test.test | 10 | 0.001014s | 0.001043s | 0.001075s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
