# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.255278 | 0.643067 | 0.759023 | 0.002153 | 0.002048 | 0.002128 |
| mat_traits_array_test.test | RUN | 0.197749 | 0.647717 | 0.602380 | 0.001886 | 0.001700 | 0.001331 |
| mat_traits_std_array_test.test | RUN | 0.202414 | 0.499426 | 0.609147 | 0.001536 | 0.001593 | 0.001364 |
| vec_traits_array_test.test | RUN | 0.174476 | 0.488681 | 0.532972 | 0.001589 | 0.001801 | 0.001442 |
| vec_traits_gnuc_test.test | RUN | 0.317610 | 0.621113 | 1.064796 | 0.001608 | 0.001579 | 0.001746 |
| vec_traits_std_array_test.test | RUN | 0.175071 | 0.389059 | 0.518369 | 0.001717 | 0.001784 | 0.001506 |
| quat_traits_array_test.test | RUN | 0.172512 | 0.525162 | 0.498799 | 0.001521 | 0.001646 | 0.001540 |
| quat_traits_std_array_test.test | RUN | 0.171493 | 0.394706 | 0.510692 | 0.001416 | 0.001583 | 0.001742 |
| access_m_test.test | RUN | 0.272867 | 0.950844 | 1.133757 | 0.001783 | 0.001719 | 0.001666 |
| access_m_fail1.test | COMPILE_FAIL | 0.027351 | 0.041380 | 0.076462 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.026768 | 0.042004 | 0.074925 | — | — | — |
| access_q_test.test | RUN | 0.226842 | 0.473031 | 0.686180 | 0.001531 | 0.001798 | 0.001718 |
| access_q_fail.test | COMPILE_FAIL | 0.020551 | 0.035102 | 0.067981 | — | — | — |
| access_v_test.test | RUN | 0.230528 | 0.504767 | 0.682518 | 0.001566 | 0.001631 | 0.001621 |
| access_v_fail1.test | COMPILE_FAIL | 0.018385 | 0.031013 | 0.061594 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.018946 | 0.031528 | 0.056938 | — | — | — |
| assign_test.test | RUN | 0.341588 | 0.805024 | 1.175542 | 0.001571 | 0.001848 | 0.001650 |
| to_string_test.test | RUN | 0.390240 | 1.276568 | 6.663296 | 0.001442 | 0.001716 | 0.001355 |
| cmp_vv_test.test | RUN | 0.283208 | 0.637314 | 0.814215 | 0.001535 | 0.001712 | 0.001546 |
| cross_test.test | RUN | 0.274299 | 0.595013 | 0.853236 | 0.001506 | 0.001826 | 0.001550 |
| div_eq_vs_test.test | RUN | 0.259325 | 0.545288 | 0.805798 | 0.001561 | 0.001754 | 0.001533 |
| div_vs_test.test | RUN | 0.273358 | 0.676761 | 0.846642 | 0.001269 | 0.001882 | 0.001642 |
| dot_vv_test.test | RUN | 0.258493 | 0.614321 | 0.757194 | 0.001569 | 0.001649 | 0.001708 |
| eq_vv_test.test | RUN | 0.280914 | 0.653366 | 0.871851 | 0.001462 | 0.001681 | 0.001502 |
| mag_v_test.test | RUN | 0.262251 | 0.551538 | 0.724483 | 0.001642 | 0.001816 | 0.001347 |
| mag_sqr_v_test.test | RUN | 0.254418 | 0.551326 | 0.771924 | 0.001422 | 0.001834 | 0.001598 |
| minus_v_test.test | RUN | 0.259962 | 0.629669 | 0.835815 | 0.001530 | 0.001707 | 0.001441 |
| minus_eq_vv_test.test | RUN | 0.262733 | 0.618531 | 0.763325 | 0.001468 | 0.001900 | 0.001576 |
| minus_vv_test.test | RUN | 0.268212 | 0.667105 | 0.862055 | 0.001812 | 0.001706 | 0.001718 |
| mul_eq_vs_test.test | RUN | 0.255780 | 0.549815 | 0.792382 | 0.001662 | 0.001800 | 0.001735 |
| mul_vs_test.test | RUN | 0.260953 | 0.668293 | 0.820687 | 0.001407 | 0.001818 | 0.001612 |
| mul_sv_test.test | RUN | 0.271493 | 0.675724 | 0.850892 | 0.001600 | 0.001814 | 0.001760 |
| mul_vm_test.test | RUN | 0.373815 | 1.178852 | 1.324510 | 0.001515 | 0.001650 | 0.001658 |
| normalize_v_test.test | RUN | 0.273786 | 0.831812 | 0.900327 | 0.001520 | 0.001758 | 0.001700 |
| plus_eq_vv_test.test | RUN | 0.264794 | 0.612242 | 0.752370 | 0.001729 | 0.001416 | 0.001453 |
| plus_vv_test.test | RUN | 0.276332 | 0.683286 | 0.837725 | 0.001308 | 0.001864 | 0.001564 |
| scalar_cast_v_test.test | RUN | 0.253383 | 0.507310 | 0.725682 | 0.001520 | 0.001778 | 0.001514 |
| vec_index_test.test | RUN | 0.219944 | 0.512588 | 0.655555 | 0.001486 | 0.001718 | 0.001761 |
| vec_register_test.test | RUN | 0.144324 | 0.465930 | 0.500528 | 0.001537 | 0.001627 | 0.001245 |
| cmp_mm_test.test | RUN | 0.419067 | 1.464962 | 1.685533 | 0.001723 | 0.001670 | 0.001762 |
| determinant_test.test | RUN | 0.297412 | 0.752768 | 0.960549 | 0.001357 | 0.001620 | 0.001395 |
| div_eq_ms_test.test | RUN | 0.312105 | 0.720875 | 1.063239 | 0.001615 | 0.001653 | 0.001630 |
| div_ms_test.test | RUN | 0.348172 | 1.101093 | 1.311990 | 0.001698 | 0.001790 | 0.001534 |
| eq_mm_test.test | RUN | 0.418248 | 1.352675 | 1.580630 | 0.001843 | 0.001744 | 0.001606 |
| minus_m_test.test | RUN | 0.347889 | 1.080663 | 1.239148 | 0.001602 | 0.001785 | 0.001732 |
| minus_eq_mm_test.test | RUN | 0.332127 | 1.013742 | 1.148319 | 0.001498 | 0.001800 | 0.001527 |
| minus_mm_test.test | RUN | 0.370635 | 1.299811 | 1.323050 | 0.001734 | 0.001832 | 0.001734 |
| mul_eq_mm_test.test | RUN | 0.314308 | 0.946312 | 1.036873 | 0.001764 | 0.001816 | 0.001690 |
| mul_eq_ms_test.test | RUN | 0.310995 | 0.702308 | 1.031214 | 0.001673 | 0.001577 | 0.001640 |
| mul_mm_test.test | RUN | 0.428633 | 2.095367 | 1.677545 | 0.001584 | 0.001666 | 0.001347 |
| mul_ms_test.test | RUN | 0.358292 | 1.107755 | 1.326354 | 0.001789 | 0.001766 | 0.001632 |
| mul_sm_test.test | RUN | 0.358794 | 1.096447 | 1.322212 | 0.001698 | 0.001511 | 0.001649 |
| mul_mv_test.test | RUN | 0.369994 | 1.190003 | 1.348190 | 0.001708 | 0.001731 | 0.001604 |
| inverse_m_test.test | RUN | 0.473617 | 2.128989 | 1.795849 | 0.001904 | 0.001786 | 0.001349 |
| plus_eq_mm_test.test | RUN | 0.336013 | 1.031485 | 1.183902 | 0.001775 | 0.001758 | 0.001578 |
| plus_mm_test.test | RUN | 0.378359 | 1.263238 | 1.329752 | 0.001503 | 0.001614 | 0.001654 |
| scalar_cast_m_test.test | RUN | 0.304994 | 0.579721 | 0.884794 | 0.001770 | 0.001803 | 0.001588 |
| mat_index_test.test | RUN | 0.239535 | 0.548258 | 0.708753 | 0.001568 | 0.001780 | 0.001654 |
| cmp_qq_test.test | RUN | 0.259972 | 0.525156 | 0.699872 | 0.001766 | 0.001831 | 0.001372 |
| conjugate_test.test | RUN | 0.261054 | 0.531969 | 0.740553 | 0.001760 | 0.001837 | 0.001569 |
| normalize_q_test.test | RUN | 0.270368 | 0.589088 | 0.764841 | 0.001760 | 0.001715 | 0.001509 |
| div_eq_qs_test.test | RUN | 0.251046 | 0.522254 | 0.731336 | 0.001501 | 0.001669 | 0.001679 |
| div_qs_test.test | RUN | 0.257950 | 0.528538 | 0.773586 | 0.001718 | 0.001866 | 0.001481 |
| dot_qq_test.test | RUN | 0.252767 | 0.517979 | 0.746028 | 0.001803 | 0.001848 | 0.001502 |
| eq_qq_test.test | RUN | 0.259246 | 0.536788 | 0.764931 | 0.001718 | 0.001806 | 0.001807 |
| inverse_q_test.test | RUN | 0.301393 | 0.724777 | 0.985466 | 0.001710 | 0.001821 | 0.001704 |
| mag_q_test.test | RUN | 0.263656 | 0.533734 | 0.718038 | 0.001658 | 0.001580 | 0.001675 |
| mag_sqr_q_test.test | RUN | 0.255892 | 0.526811 | 0.715782 | 0.001767 | 0.001891 | 0.001469 |
| minus_q_test.test | RUN | 0.252200 | 0.532049 | 0.741009 | 0.001718 | 0.001860 | 0.001723 |
| minus_eq_qq_test.test | RUN | 0.250698 | 0.526094 | 0.716407 | 0.001672 | 0.001695 | 0.001779 |
| minus_qq_test.test | RUN | 0.254734 | 0.545615 | 0.778209 | 0.001701 | 0.001592 | 0.001560 |
| mul_eq_qs_test.test | RUN | 0.251898 | 0.507606 | 0.730496 | 0.001762 | 0.001850 | 0.001726 |
| mul_qs_test.test | RUN | 0.247174 | 0.531336 | 0.702002 | 0.001744 | 0.001846 | 0.001678 |
| mul_qv_test.test | RUN | 0.316581 | 0.732831 | 0.966639 | 0.001667 | 0.001405 | 0.001641 |
| mul_qq_test.test | RUN | 0.304508 | 0.721675 | 0.925367 | 0.001678 | 0.001806 | 0.001644 |
| mul_eq_qq_test.test | RUN | 0.306121 | 0.739374 | 0.918622 | 0.001703 | 0.001800 | 0.001279 |
| plus_eq_qq_test.test | RUN | 0.256211 | 0.529042 | 0.754291 | 0.001794 | 0.001672 | 0.001395 |
| plus_qq_test.test | RUN | 0.253579 | 0.530027 | 0.741813 | 0.001651 | 0.001642 | 0.001682 |
| scalar_cast_q_test.test | RUN | 0.247833 | 0.497490 | 0.755514 | 0.001624 | 0.001784 | 0.001667 |
| slerp_test.test | RUN | 0.267867 | 1.009268 | 0.869277 | 0.017697 | 0.014700 | 0.015641 |
| convert_to_test.test | RUN | 0.366113 | 0.942985 | 1.331246 | 0.001785 | 0.001741 | 0.001714 |
| rot_mat_test.test | RUN | 0.519178 | 4.195361 | 3.978867 | 0.055983 | 0.038902 | 0.035291 |
| rot_quat_test.test | RUN | 0.313073 | 0.850002 | 0.976406 | 0.001668 | 0.001888 | 0.001688 |
| rotx_mat_test.test | RUN | 0.326965 | 1.124664 | 1.251180 | 0.001590 | 0.001732 | 0.001746 |
| rotx_quat_test.test | RUN | 0.305605 | 0.732498 | 0.901442 | 0.001847 | 0.001875 | 0.001790 |
| roty_mat_test.test | RUN | 0.329100 | 1.145517 | 1.218754 | 0.001698 | 0.001846 | 0.001694 |
| roty_quat_test.test | RUN | 0.302247 | 0.736848 | 0.802515 | 0.002042 | 0.001766 | 0.001438 |
| rotz_mat_test.test | RUN | 0.334300 | 1.283662 | 1.307177 | 0.001490 | 0.001759 | 0.001671 |
| rotz_quat_test.test | RUN | 0.299374 | 0.740323 | 0.876951 | 0.001679 | 0.001546 | 0.001648 |
| zero_vec_test.test | RUN | 0.254595 | 0.632875 | 0.728769 | 0.001805 | 0.001383 | 0.001470 |
| zero_mat_test.test | RUN | 0.316889 | 1.037512 | 1.089005 | 0.001535 | 0.001925 | 0.001547 |
| zero_quat_test.test | RUN | 0.247024 | 0.539897 | 0.727374 | 0.001611 | 0.001764 | 0.001658 |
| identity_mat_test.test | RUN | 0.297848 | 0.759845 | 0.946344 | 0.001600 | 0.001708 | 0.001787 |
| identity_quat_test.test | RUN | 0.248698 | 0.519133 | 0.719880 | 0.001672 | 0.001836 | 0.001736 |
| col_test.test | RUN | 0.468970 | 1.605256 | 2.107249 | 0.001596 | 0.001735 | 0.001623 |
| col_mat_test.test | RUN | 0.315197 | 0.732414 | 0.950734 | 0.001756 | 0.001818 | 0.001742 |
| neg_col_test.test | RUN | 0.351364 | 1.063723 | 1.296974 | 0.001497 | 0.001839 | 0.001773 |
| neg_row_test.test | RUN | 0.356984 | 1.057615 | 1.239061 | 0.001671 | 0.001810 | 0.001553 |
| del_col_test.test | RUN | 0.363097 | 1.142580 | 1.321306 | 0.001848 | 0.001824 | 0.001804 |
| del_row_test.test | RUN | 0.371153 | 1.129586 | 1.292801 | 0.001744 | 0.001840 | 0.001747 |
| del_row_col_test.test | RUN | 0.514854 | 2.156712 | 2.483173 | 0.001738 | 0.001898 | 0.001670 |
| swap_cols_test.test | RUN | 0.621914 | 2.846703 | 3.013691 | 0.001858 | 0.001719 | 0.001748 |
| swap_rows_test.test | RUN | 0.679115 | 3.018181 | 2.952057 | 0.001416 | 0.001942 | 0.001728 |
| diag_test.test | RUN | 0.312802 | 0.770237 | 1.135653 | 0.001714 | 0.001810 | 0.001576 |
| diag_mat_test.test | RUN | 0.320832 | 0.761357 | 0.981357 | 0.001707 | 0.001678 | 0.001752 |
| row_test.test | RUN | 0.464349 | 1.598268 | 1.939373 | 0.001756 | 0.001858 | 0.001443 |
| row_mat_test.test | RUN | 0.311463 | 0.718921 | 0.976281 | 0.001445 | 0.001724 | 0.001639 |
| transpose_test.test | RUN | 0.361290 | 1.107890 | 1.313731 | 0.001628 | 0.001844 | 0.001643 |
| translation_test.test | RUN | 0.300965 | 0.678571 | 0.950363 | 0.001697 | 0.001806 | 0.001436 |
| translation_mat_test.test | RUN | 0.323680 | 0.717679 | 1.034027 | 0.001791 | 0.001527 | 0.001699 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.113187 | 0.217736 | 0.271983 | — | — | — |
| swizzle2_test2.test | RUN | 0.136309 | 0.299020 | 0.388836 | 0.001522 | 0.001694 | 0.001725 |
| swizzle2_test3.test | RUN | 0.138055 | 0.308596 | 0.417250 | 0.001297 | 0.001847 | 0.001389 |
| swizzle2_test4.test | RUN | 0.138905 | 0.290520 | 0.392397 | 0.001464 | 0.001824 | 0.001538 |
| swizzle2_test.test | RUN | 0.430071 | 0.835313 | 1.342428 | 0.001748 | 0.001778 | 0.001750 |
| swizzle3_test2.test | RUN | 0.154327 | 0.326916 | 0.479498 | 0.001710 | 0.001827 | 0.001743 |
| swizzle3_test3.test | RUN | 0.151990 | 0.315198 | 0.451297 | 0.001302 | 0.001658 | 0.001606 |
| swizzle3_test4.test | RUN | 0.154285 | 0.317114 | 0.457046 | 0.001570 | 0.001829 | 0.001663 |
| swizzle3_test.test | RUN | 0.427316 | 0.858984 | 1.373783 | 0.001574 | 0.001740 | 0.001500 |
| swizzle4_test2.test | RUN | 0.257627 | 0.459587 | 0.796328 | 0.001701 | 0.001830 | 0.001541 |
| swizzle4_test3.test | RUN | 0.257048 | 0.468105 | 0.791439 | 0.001720 | 0.001612 | 0.001671 |
| swizzle4_test4.test | RUN | 0.292593 | 0.492377 | 0.827951 | 0.001722 | 0.001613 | 0.001644 |
| swizzle4_test.test | RUN | 0.442881 | 0.931159 | 1.358651 | 0.001602 | 0.001700 | 0.001678 |
| deduce_scalar_test.test | COMPILE | 0.022362 | 0.045803 | 0.074770 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.166067 | 0.347535 | 0.473057 | 0.001671 | 0.001728 | 0.001568 |
| deduce_scalar_mv_test.test | RUN | 0.198203 | 0.416848 | 0.607142 | 0.001546 | 0.001754 | 0.001700 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.017837 | 0.029362 | 0.049063 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.019038 | 0.041579 | 0.056645 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.018861 | 0.040791 | 0.056795 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.019933 | 0.037725 | 0.056280 | — | — | — |
| interop_test.test | RUN | 0.203652 | 0.505182 | 0.865528 | 0.000713 | 0.000807 | 0.001568 |
| transform_test.test | RUN | 0.399990 | 0.756223 | 1.221641 | 0.001287 | 0.001297 | 0.001247 |
| projection_test.test | RUN | 0.215500 | 0.500555 | 0.606592 | 0.001364 | 0.001391 | 0.001137 |
| scalar_traits_test.test | COMPILE | 0.020428 | 0.042339 | 0.066719 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.912× | 0.913×, 0.910× | 0.993× |
| clang | 0.911× | 0.912×, 0.910× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000977s | 0.000974s | 0.000984s | byte equality observed |
| access_q_test.test | 10 | 0.000962s | 0.000999s | 0.000997s | byte equality observed |
| access_v_test.test | 10 | 0.000964s | 0.000979s | 0.000955s | byte equality observed |
| assign_test.test | 10 | 0.000958s | 0.000988s | 0.000966s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000984s | 0.001013s | 0.000995s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000956s | 0.000982s | 0.000966s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000983s | 0.000949s | 0.000972s | byte equality observed |
| col_mat_test.test | 10 | 0.000973s | 0.000970s | 0.000976s | byte equality observed |
| col_test.test | 10 | 0.000966s | 0.000997s | 0.000986s | byte equality observed |
| conjugate_test.test | 10 | 0.000968s | 0.000970s | 0.000996s | byte equality observed |
| convert_to_test.test | 10 | 0.001007s | 0.000961s | 0.000975s | byte equality observed |
| cross_test.test | 10 | 0.000975s | 0.000969s | 0.000975s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001019s | 0.001000s | 0.000967s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001016s | 0.000987s | 0.000962s | byte equality observed |
| del_col_test.test | 10 | 0.000980s | 0.000961s | 0.000980s | byte equality observed |
| del_row_col_test.test | 10 | 0.000985s | 0.001003s | 0.000968s | byte equality observed |
| del_row_test.test | 10 | 0.000987s | 0.001002s | 0.000969s | byte equality observed |
| determinant_test.test | 10 | 0.000972s | 0.000975s | 0.000976s | byte equality observed |
| diag_mat_test.test | 10 | 0.000963s | 0.000971s | 0.000956s | byte equality observed |
| diag_test.test | 10 | 0.000955s | 0.000964s | 0.000960s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000943s | 0.000998s | 0.000972s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000975s | 0.000963s | 0.000977s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000969s | 0.000979s | 0.000976s | byte equality observed |
| div_ms_test.test | 10 | 0.000978s | 0.000993s | 0.000970s | byte equality observed |
| div_qs_test.test | 10 | 0.000964s | 0.000963s | 0.000993s | byte equality observed |
| div_vs_test.test | 10 | 0.000966s | 0.000977s | 0.000985s | byte equality observed |
| dot_qq_test.test | 10 | 0.000978s | 0.000963s | 0.000951s | byte equality observed |
| dot_vv_test.test | 10 | 0.000976s | 0.000951s | 0.000959s | byte equality observed |
| eq_mm_test.test | 10 | 0.000983s | 0.000983s | 0.000973s | byte equality observed |
| eq_qq_test.test | 10 | 0.000973s | 0.001006s | 0.000962s | byte equality observed |
| eq_vv_test.test | 10 | 0.000958s | 0.000988s | 0.000961s | byte equality observed |
| identity_mat_test.test | 10 | 0.000962s | 0.000974s | 0.000953s | byte equality observed |
| identity_quat_test.test | 10 | 0.000979s | 0.001011s | 0.000983s | byte equality observed |
| interop_test.test | 10 | 0.000463s | 0.000454s | 0.000960s | byte equality observed |
| inverse_m_test.test | 10 | 0.001032s | 0.001023s | 0.001012s | byte equality observed |
| inverse_q_test.test | 10 | 0.000990s | 0.000983s | 0.000991s | byte equality observed |
| mag_q_test.test | 10 | 0.000963s | 0.000957s | 0.000986s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000972s | 0.000938s | 0.000961s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000965s | 0.000969s | 0.000976s | byte equality observed |
| mag_v_test.test | 10 | 0.000968s | 0.000972s | 0.000964s | byte equality observed |
| mat_index_test.test | 10 | 0.000987s | 0.000947s | 0.000947s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000990s | 0.000941s | 0.000961s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000960s | 0.000964s | 0.000971s | byte equality observed |
| math_test.test | 8 | 0.001491s | 0.001424s | 0.001301s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000978s | 0.000979s | 0.000966s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000991s | 0.000955s | 0.000983s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000967s | 0.000980s | 0.000963s | byte equality observed |
| minus_m_test.test | 10 | 0.000999s | 0.000980s | 0.000960s | byte equality observed |
| minus_mm_test.test | 10 | 0.000984s | 0.001007s | 0.000957s | byte equality observed |
| minus_q_test.test | 10 | 0.000984s | 0.000999s | 0.000976s | byte equality observed |
| minus_qq_test.test | 10 | 0.000970s | 0.000983s | 0.000988s | byte equality observed |
| minus_v_test.test | 10 | 0.000980s | 0.000987s | 0.001009s | byte equality observed |
| minus_vv_test.test | 10 | 0.000999s | 0.000996s | 0.000964s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000974s | 0.001005s | 0.000979s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001000s | 0.000978s | 0.000985s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000984s | 0.001010s | 0.000984s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000978s | 0.000990s | 0.000966s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000958s | 0.000987s | 0.000973s | byte equality observed |
| mul_mm_test.test | 10 | 0.000981s | 0.000989s | 0.001021s | byte equality observed |
| mul_ms_test.test | 10 | 0.000972s | 0.000982s | 0.000973s | byte equality observed |
| mul_mv_test.test | 10 | 0.000957s | 0.000977s | 0.000982s | byte equality observed |
| mul_qq_test.test | 10 | 0.000963s | 0.001022s | 0.000985s | byte equality observed |
| mul_qs_test.test | 10 | 0.000974s | 0.000971s | 0.000953s | byte equality observed |
| mul_qv_test.test | 10 | 0.000989s | 0.001001s | 0.000988s | byte equality observed |
| mul_sm_test.test | 10 | 0.000959s | 0.000972s | 0.000978s | byte equality observed |
| mul_sv_test.test | 10 | 0.000974s | 0.001005s | 0.000965s | byte equality observed |
| mul_vm_test.test | 10 | 0.000963s | 0.000988s | 0.000961s | byte equality observed |
| mul_vs_test.test | 10 | 0.000956s | 0.001008s | 0.000972s | byte equality observed |
| neg_col_test.test | 10 | 0.000959s | 0.001006s | 0.001007s | byte equality observed |
| neg_row_test.test | 10 | 0.000969s | 0.000995s | 0.000996s | byte equality observed |
| normalize_q_test.test | 10 | 0.000981s | 0.000994s | 0.000977s | byte equality observed |
| normalize_v_test.test | 10 | 0.000993s | 0.000996s | 0.000972s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000968s | 0.000981s | 0.000960s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000983s | 0.001024s | 0.000994s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000960s | 0.000970s | 0.001012s | byte equality observed |
| plus_mm_test.test | 10 | 0.000969s | 0.000982s | 0.000979s | byte equality observed |
| plus_qq_test.test | 10 | 0.000987s | 0.000987s | 0.000981s | byte equality observed |
| plus_vv_test.test | 10 | 0.000958s | 0.000970s | 0.000971s | byte equality observed |
| projection_test.test | 10 | 0.000996s | 0.000959s | 0.000985s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000991s | 0.000955s | 0.000970s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000941s | 0.000959s | 0.000954s | byte equality observed |
| rot_mat_test.test | 1 | 0.038621s | 0.024637s | 0.025569s | byte equality observed |
| rot_quat_test.test | 10 | 0.000922s | 0.000948s | 0.000938s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000921s | 0.000973s | 0.000968s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000975s | 0.000980s | 0.000985s | byte equality observed |
| roty_mat_test.test | 10 | 0.000998s | 0.000982s | 0.001011s | byte equality observed |
| roty_quat_test.test | 10 | 0.000994s | 0.000994s | 0.000987s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001027s | 0.001000s | 0.001005s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000959s | 0.000988s | 0.000996s | byte equality observed |
| row_mat_test.test | 10 | 0.000968s | 0.000986s | 0.000971s | byte equality observed |
| row_test.test | 10 | 0.000952s | 0.000994s | 0.000995s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000971s | 0.000970s | 0.000982s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000963s | 0.000963s | 0.000996s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000965s | 0.000928s | 0.000952s | byte equality observed |
| slerp_test.test | 2 | 0.013342s | 0.011267s | 0.011583s | byte equality observed |
| swap_cols_test.test | 10 | 0.000928s | 0.000927s | 0.000941s | byte equality observed |
| swap_rows_test.test | 10 | 0.000971s | 0.000967s | 0.000978s | byte equality observed |
| swizzle2_test.test | 10 | 0.000974s | 0.000968s | 0.000987s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000972s | 0.000985s | 0.000977s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000959s | 0.000958s | 0.000997s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000997s | 0.000961s | 0.000997s | byte equality observed |
| swizzle3_test.test | 10 | 0.000967s | 0.000978s | 0.000998s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000958s | 0.000939s | 0.000993s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000976s | 0.000956s | 0.000984s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000958s | 0.000971s | 0.000967s | byte equality observed |
| swizzle4_test.test | 10 | 0.000963s | 0.000934s | 0.000977s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000958s | 0.000951s | 0.001015s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000944s | 0.000972s | 0.001031s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000978s | 0.000956s | 0.001002s | byte equality observed |
| to_string_test.test | 10 | 0.001004s | 0.001011s | 0.001005s | byte equality observed |
| transform_test.test | 10 | 0.000994s | 0.000971s | 0.000987s | byte equality observed |
| translation_mat_test.test | 10 | 0.000972s | 0.000992s | 0.000985s | byte equality observed |
| translation_test.test | 10 | 0.001001s | 0.000990s | 0.000996s | byte equality observed |
| transpose_test.test | 10 | 0.000972s | 0.000994s | 0.000984s | byte equality observed |
| vec_index_test.test | 10 | 0.000967s | 0.000959s | 0.000980s | byte equality observed |
| vec_register_test.test | 10 | 0.000967s | 0.000960s | 0.000976s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000985s | 0.000981s | 0.000968s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000962s | 0.001008s | 0.001006s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000996s | 0.000994s | 0.000982s | byte equality observed |
| zero_mat_test.test | 10 | 0.000976s | 0.000984s | 0.000954s | byte equality observed |
| zero_quat_test.test | 10 | 0.000967s | 0.001007s | 0.000996s | byte equality observed |
| zero_vec_test.test | 10 | 0.000960s | 0.000973s | 0.000978s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
