# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.258403 | 0.647074 | 0.804208 | 0.001751 | 0.002138 | 0.002303 |
| mat_traits_array_test.test | RUN | 0.203569 | 0.633645 | 0.631290 | 0.001284 | 0.001432 | 0.001415 |
| mat_traits_std_array_test.test | RUN | 0.204836 | 0.488789 | 0.629544 | 0.001649 | 0.001434 | 0.001248 |
| vec_traits_array_test.test | RUN | 0.175517 | 0.508806 | 0.535962 | 0.001572 | 0.001686 | 0.001328 |
| vec_traits_gnuc_test.test | RUN | 0.325734 | 0.638336 | 1.062293 | 0.001530 | 0.001744 | 0.001668 |
| vec_traits_std_array_test.test | RUN | 0.178078 | 0.403832 | 0.537578 | 0.001304 | 0.001634 | 0.001432 |
| quat_traits_array_test.test | RUN | 0.175280 | 0.518843 | 0.531497 | 0.001397 | 0.001550 | 0.001639 |
| quat_traits_std_array_test.test | RUN | 0.169553 | 0.400988 | 0.523463 | 0.001606 | 0.001549 | 0.001873 |
| access_m_test.test | RUN | 0.277511 | 0.966947 | 1.165783 | 0.001774 | 0.001819 | 0.001684 |
| access_m_fail1.test | COMPILE_FAIL | 0.027436 | 0.041494 | 0.077085 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.026915 | 0.043097 | 0.077425 | — | — | — |
| access_q_test.test | RUN | 0.232005 | 0.512739 | 0.703647 | 0.001584 | 0.001738 | 0.001950 |
| access_q_fail.test | COMPILE_FAIL | 0.021213 | 0.033601 | 0.069507 | — | — | — |
| access_v_test.test | RUN | 0.231704 | 0.508791 | 0.687774 | 0.001497 | 0.001918 | 0.001744 |
| access_v_fail1.test | COMPILE_FAIL | 0.018210 | 0.029750 | 0.063189 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.018831 | 0.032367 | 0.059383 | — | — | — |
| assign_test.test | RUN | 0.342115 | 0.826369 | 1.202930 | 0.001726 | 0.001834 | 0.001795 |
| to_string_test.test | RUN | 0.403691 | 1.298059 | 6.982111 | 0.001505 | 0.001723 | 0.001924 |
| cmp_vv_test.test | RUN | 0.289110 | 0.660011 | 0.836142 | 0.001783 | 0.001878 | 0.001844 |
| cross_test.test | RUN | 0.284328 | 0.620063 | 0.859140 | 0.001600 | 0.001941 | 0.001592 |
| div_eq_vs_test.test | RUN | 0.258868 | 0.552222 | 0.819777 | 0.001855 | 0.001672 | 0.001872 |
| div_vs_test.test | RUN | 0.275827 | 0.659178 | 0.868399 | 0.001639 | 0.001806 | 0.001618 |
| dot_vv_test.test | RUN | 0.267544 | 0.615239 | 0.783345 | 0.001662 | 0.001935 | 0.001802 |
| eq_vv_test.test | RUN | 0.289402 | 0.694728 | 0.893507 | 0.001501 | 0.001908 | 0.001542 |
| mag_v_test.test | RUN | 0.274414 | 0.556089 | 0.747310 | 0.001808 | 0.001763 | 0.001476 |
| mag_sqr_v_test.test | RUN | 0.268722 | 0.559481 | 0.798778 | 0.001627 | 0.001944 | 0.001714 |
| minus_v_test.test | RUN | 0.270060 | 0.656159 | 0.861952 | 0.001545 | 0.001902 | 0.001473 |
| minus_eq_vv_test.test | RUN | 0.273309 | 0.638526 | 0.790093 | 0.001523 | 0.001946 | 0.001731 |
| minus_vv_test.test | RUN | 0.283948 | 0.703541 | 0.889016 | 0.001685 | 0.001603 | 0.001787 |
| mul_eq_vs_test.test | RUN | 0.265003 | 0.564258 | 0.785261 | 0.001612 | 0.001838 | 0.001648 |
| mul_vs_test.test | RUN | 0.276450 | 0.720033 | 0.899808 | 0.001580 | 0.001964 | 0.001656 |
| mul_sv_test.test | RUN | 0.290072 | 0.713677 | 0.905376 | 0.001564 | 0.002054 | 0.001742 |
| mul_vm_test.test | RUN | 0.375248 | 1.234391 | 1.384994 | 0.001476 | 0.001825 | 0.001778 |
| normalize_v_test.test | RUN | 0.281552 | 0.867654 | 0.921325 | 0.001642 | 0.001778 | 0.001379 |
| plus_eq_vv_test.test | RUN | 0.265464 | 0.644031 | 0.770862 | 0.001485 | 0.001805 | 0.001752 |
| plus_vv_test.test | RUN | 0.279764 | 0.720188 | 0.859179 | 0.001485 | 0.001936 | 0.001589 |
| scalar_cast_v_test.test | RUN | 0.257732 | 0.515673 | 0.756336 | 0.001593 | 0.001878 | 0.001858 |
| vec_index_test.test | RUN | 0.227774 | 0.534331 | 0.674415 | 0.001723 | 0.001912 | 0.001446 |
| vec_register_test.test | RUN | 0.148868 | 0.486223 | 0.507366 | 0.001826 | 0.001700 | 0.001926 |
| cmp_mm_test.test | RUN | 0.462632 | 1.504077 | 1.752596 | 0.001804 | 0.002029 | 0.001826 |
| determinant_test.test | RUN | 0.305722 | 0.785803 | 1.004033 | 0.001673 | 0.001844 | 0.001912 |
| div_eq_ms_test.test | RUN | 0.314029 | 0.748625 | 1.124618 | 0.001777 | 0.001794 | 0.001709 |
| div_ms_test.test | RUN | 0.356573 | 1.132849 | 1.340359 | 0.001640 | 0.001932 | 0.001766 |
| eq_mm_test.test | RUN | 0.444312 | 1.426562 | 1.656781 | 0.001528 | 0.001811 | 0.001883 |
| minus_m_test.test | RUN | 0.356593 | 1.143335 | 1.262618 | 0.001618 | 0.001711 | 0.001818 |
| minus_eq_mm_test.test | RUN | 0.333855 | 1.072560 | 1.217898 | 0.001499 | 0.001768 | 0.001520 |
| minus_mm_test.test | RUN | 0.369925 | 1.361333 | 1.421629 | 0.001645 | 0.001928 | 0.001858 |
| mul_eq_mm_test.test | RUN | 0.339075 | 0.989062 | 1.077080 | 0.001742 | 0.001708 | 0.001836 |
| mul_eq_ms_test.test | RUN | 0.356344 | 0.728323 | 1.074904 | 0.001441 | 0.001708 | 0.001754 |
| mul_mm_test.test | RUN | 0.483346 | 2.128990 | 1.761273 | 0.001682 | 0.001740 | 0.001617 |
| mul_ms_test.test | RUN | 0.387964 | 1.173942 | 1.362725 | 0.001554 | 0.001847 | 0.001826 |
| mul_sm_test.test | RUN | 0.369547 | 1.155283 | 1.340923 | 0.001832 | 0.001748 | 0.001881 |
| mul_mv_test.test | RUN | 0.387431 | 1.265857 | 1.398235 | 0.001660 | 0.001853 | 0.001716 |
| inverse_m_test.test | RUN | 0.494682 | 2.251433 | 1.893842 | 0.001972 | 0.001682 | 0.001754 |
| plus_eq_mm_test.test | RUN | 0.342844 | 1.072133 | 1.165224 | 0.001714 | 0.001868 | 0.001942 |
| plus_mm_test.test | RUN | 0.374678 | 1.316885 | 1.388490 | 0.001635 | 0.001980 | 0.001500 |
| scalar_cast_m_test.test | RUN | 0.293790 | 0.631615 | 0.851968 | 0.001559 | 0.001671 | 0.002001 |
| mat_index_test.test | RUN | 0.244382 | 0.582327 | 0.749026 | 0.001746 | 0.001772 | 0.001830 |
| cmp_qq_test.test | RUN | 0.259693 | 0.542184 | 0.774470 | 0.001808 | 0.001807 | 0.001556 |
| conjugate_test.test | RUN | 0.258953 | 0.560690 | 0.793661 | 0.001556 | 0.001908 | 0.001412 |
| normalize_q_test.test | RUN | 0.261767 | 0.624213 | 0.802457 | 0.001490 | 0.001754 | 0.001490 |
| div_eq_qs_test.test | RUN | 0.254103 | 0.531867 | 0.779026 | 0.001628 | 0.001757 | 0.001766 |
| div_qs_test.test | RUN | 0.256143 | 0.561811 | 0.789837 | 0.001777 | 0.001630 | 0.001698 |
| dot_qq_test.test | RUN | 0.259691 | 0.533632 | 0.795769 | 0.001498 | 0.001859 | 0.001474 |
| eq_qq_test.test | RUN | 0.260760 | 0.561689 | 0.783365 | 0.001566 | 0.001822 | 0.001815 |
| inverse_q_test.test | RUN | 0.310830 | 0.748560 | 1.000664 | 0.001710 | 0.002008 | 0.001756 |
| mag_q_test.test | RUN | 0.258565 | 0.548802 | 0.733108 | 0.001738 | 0.001944 | 0.002032 |
| mag_sqr_q_test.test | RUN | 0.253112 | 0.564716 | 0.742478 | 0.001732 | 0.001980 | 0.001865 |
| minus_q_test.test | RUN | 0.253187 | 0.551401 | 0.745359 | 0.001543 | 0.001845 | 0.001859 |
| minus_eq_qq_test.test | RUN | 0.254916 | 0.539670 | 0.754359 | 0.001726 | 0.001808 | 0.001860 |
| minus_qq_test.test | RUN | 0.256109 | 0.570971 | 0.752544 | 0.001762 | 0.001718 | 0.001865 |
| mul_eq_qs_test.test | RUN | 0.250664 | 0.510993 | 0.768449 | 0.001748 | 0.002042 | 0.001598 |
| mul_qs_test.test | RUN | 0.261378 | 0.535860 | 0.764508 | 0.001578 | 0.001864 | 0.001760 |
| mul_qv_test.test | RUN | 0.327082 | 0.761673 | 1.009684 | 0.001771 | 0.001644 | 0.001837 |
| mul_qq_test.test | RUN | 0.309288 | 0.774335 | 0.949159 | 0.001745 | 0.001943 | 0.001775 |
| mul_eq_qq_test.test | RUN | 0.309385 | 0.791252 | 0.937147 | 0.001565 | 0.001765 | 0.001526 |
| plus_eq_qq_test.test | RUN | 0.256259 | 0.565060 | 0.774127 | 0.001896 | 0.001793 | 0.001564 |
| plus_qq_test.test | RUN | 0.265200 | 0.554786 | 0.763809 | 0.001722 | 0.001801 | 0.001822 |
| scalar_cast_q_test.test | RUN | 0.255022 | 0.512309 | 0.780190 | 0.001739 | 0.001854 | 0.001833 |
| slerp_test.test | RUN | 0.277816 | 1.056269 | 0.911858 | 0.018148 | 0.014327 | 0.015537 |
| convert_to_test.test | RUN | 0.367943 | 0.941205 | 1.426465 | 0.001754 | 0.001862 | 0.002118 |
| rot_mat_test.test | RUN | 0.618829 | 4.273492 | 4.337844 | 0.053231 | 0.038732 | 0.035150 |
| rot_quat_test.test | RUN | 0.317742 | 0.887927 | 1.025148 | 0.001822 | 0.001916 | 0.001771 |
| rotx_mat_test.test | RUN | 0.331849 | 1.156972 | 1.338481 | 0.001734 | 0.001890 | 0.001937 |
| rotx_quat_test.test | RUN | 0.305554 | 0.775622 | 0.947884 | 0.001492 | 0.001882 | 0.001741 |
| roty_mat_test.test | RUN | 0.337312 | 1.164941 | 1.307060 | 0.001822 | 0.001965 | 0.001863 |
| roty_quat_test.test | RUN | 0.304967 | 0.718912 | 0.885859 | 0.001706 | 0.001950 | 0.001906 |
| rotz_mat_test.test | RUN | 0.348211 | 1.327961 | 1.341354 | 0.001530 | 0.001956 | 0.001826 |
| rotz_quat_test.test | RUN | 0.303186 | 0.762653 | 0.901918 | 0.001545 | 0.001772 | 0.001722 |
| zero_vec_test.test | RUN | 0.264132 | 0.672801 | 0.745523 | 0.001778 | 0.001660 | 0.001818 |
| zero_mat_test.test | RUN | 0.329191 | 1.060923 | 1.136621 | 0.001795 | 0.001871 | 0.001808 |
| zero_quat_test.test | RUN | 0.254261 | 0.551156 | 0.723695 | 0.001540 | 0.001911 | 0.001727 |
| identity_mat_test.test | RUN | 0.306176 | 0.812493 | 0.976183 | 0.001576 | 0.001856 | 0.001654 |
| identity_quat_test.test | RUN | 0.264285 | 0.522023 | 0.737036 | 0.001750 | 0.001981 | 0.001802 |
| col_test.test | RUN | 0.484598 | 1.681993 | 2.115918 | 0.001526 | 0.001960 | 0.001926 |
| col_mat_test.test | RUN | 0.311115 | 0.773496 | 1.007607 | 0.001761 | 0.001901 | 0.001780 |
| neg_col_test.test | RUN | 0.364141 | 1.069308 | 1.323699 | 0.001618 | 0.001900 | 0.001516 |
| neg_row_test.test | RUN | 0.358953 | 1.098212 | 1.277164 | 0.001768 | 0.001895 | 0.001761 |
| del_col_test.test | RUN | 0.366669 | 1.170912 | 1.329025 | 0.001784 | 0.001889 | 0.001988 |
| del_row_test.test | RUN | 0.374291 | 1.162836 | 1.314141 | 0.001821 | 0.002044 | 0.001820 |
| del_row_col_test.test | RUN | 0.525125 | 2.212664 | 2.559351 | 0.001800 | 0.001852 | 0.001728 |
| swap_cols_test.test | RUN | 0.615289 | 2.977920 | 3.034461 | 0.001798 | 0.001714 | 0.001860 |
| swap_rows_test.test | RUN | 0.657132 | 3.083223 | 3.152547 | 0.001526 | 0.001840 | 0.001952 |
| diag_test.test | RUN | 0.327814 | 0.782364 | 1.163874 | 0.001837 | 0.001682 | 0.001716 |
| diag_mat_test.test | RUN | 0.328839 | 0.791345 | 1.030471 | 0.001652 | 0.001747 | 0.001668 |
| row_test.test | RUN | 0.485323 | 1.704184 | 2.101238 | 0.001519 | 0.001678 | 0.001879 |
| row_mat_test.test | RUN | 0.325448 | 0.808288 | 1.031044 | 0.001487 | 0.001740 | 0.001791 |
| transpose_test.test | RUN | 0.363496 | 1.147282 | 1.346286 | 0.001588 | 0.001566 | 0.001777 |
| translation_test.test | RUN | 0.291781 | 0.717961 | 1.025435 | 0.001631 | 0.001924 | 0.001478 |
| translation_mat_test.test | RUN | 0.326384 | 0.743966 | 1.097068 | 0.001557 | 0.001596 | 0.001569 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.114719 | 0.214239 | 0.326646 | — | — | — |
| swizzle2_test2.test | RUN | 0.136378 | 0.306102 | 0.425236 | 0.001650 | 0.001964 | 0.001744 |
| swizzle2_test3.test | RUN | 0.137621 | 0.323103 | 0.427894 | 0.001520 | 0.001602 | 0.001534 |
| swizzle2_test4.test | RUN | 0.141399 | 0.305770 | 0.429718 | 0.001570 | 0.001890 | 0.001439 |
| swizzle2_test.test | RUN | 0.439701 | 0.866364 | 1.392513 | 0.001778 | 0.001925 | 0.001794 |
| swizzle3_test2.test | RUN | 0.154347 | 0.331472 | 0.480358 | 0.001732 | 0.001760 | 0.001758 |
| swizzle3_test3.test | RUN | 0.157749 | 0.331339 | 0.482064 | 0.001589 | 0.001557 | 0.001430 |
| swizzle3_test4.test | RUN | 0.155374 | 0.345343 | 0.476132 | 0.001270 | 0.001878 | 0.001381 |
| swizzle3_test.test | RUN | 0.429190 | 0.898813 | 1.349259 | 0.001610 | 0.001600 | 0.001849 |
| swizzle4_test2.test | RUN | 0.256024 | 0.489257 | 0.821862 | 0.001795 | 0.001988 | 0.001826 |
| swizzle4_test3.test | RUN | 0.255017 | 0.475111 | 0.826821 | 0.001465 | 0.001736 | 0.001565 |
| swizzle4_test4.test | RUN | 0.265462 | 0.498369 | 0.817165 | 0.001708 | 0.001835 | 0.001786 |
| swizzle4_test.test | RUN | 0.436759 | 0.959641 | 1.417230 | 0.001868 | 0.001760 | 0.001783 |
| deduce_scalar_test.test | COMPILE | 0.023470 | 0.049670 | 0.079757 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.169208 | 0.369878 | 0.480609 | 0.001803 | 0.001842 | 0.001780 |
| deduce_scalar_mv_test.test | RUN | 0.198255 | 0.425209 | 0.573657 | 0.001633 | 0.001778 | 0.001896 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.018353 | 0.031884 | 0.059488 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.018804 | 0.043539 | 0.067458 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.019888 | 0.044170 | 0.064445 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.020830 | 0.041854 | 0.069612 | — | — | — |
| interop_test.test | RUN | 0.207895 | 0.489429 | 0.741055 | 0.000823 | 0.000637 | 0.001332 |
| transform_test.test | RUN | 0.383828 | 0.731711 | 1.186312 | 0.001292 | 0.001414 | 0.001245 |
| projection_test.test | RUN | 0.247337 | 0.621406 | 0.816776 | 0.001415 | 0.001438 | 0.001350 |
| scalar_traits_test.test | COMPILE | 0.020658 | 0.043222 | 0.069146 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.903×† | 0.882×, 0.923× | 0.943× |
| clang | 0.922× | 0.902×, 0.943× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001112s | 0.001148s | 0.001117s | byte equality observed |
| access_q_test.test | 10 | 0.001088s | 0.001102s | 0.001149s | byte equality observed |
| access_v_test.test | 10 | 0.001115s | 0.001128s | 0.001143s | byte equality observed |
| assign_test.test | 10 | 0.001115s | 0.001087s | 0.001099s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001138s | 0.001096s | 0.001130s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001095s | 0.001086s | 0.001109s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001131s | 0.001121s | 0.001149s | byte equality observed |
| col_mat_test.test | 10 | 0.001114s | 0.001086s | 0.001121s | byte equality observed |
| col_test.test | 10 | 0.001099s | 0.001113s | 0.001112s | byte equality observed |
| conjugate_test.test | 10 | 0.001105s | 0.001076s | 0.001113s | byte equality observed |
| convert_to_test.test | 10 | 0.001123s | 0.001124s | 0.001140s | byte equality observed |
| cross_test.test | 10 | 0.001096s | 0.001138s | 0.001140s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001107s | 0.001100s | 0.001112s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001080s | 0.001051s | 0.001129s | byte equality observed |
| del_col_test.test | 10 | 0.001132s | 0.001052s | 0.001137s | byte equality observed |
| del_row_col_test.test | 10 | 0.001129s | 0.001065s | 0.001137s | byte equality observed |
| del_row_test.test | 10 | 0.001113s | 0.001133s | 0.001122s | byte equality observed |
| determinant_test.test | 10 | 0.001115s | 0.001097s | 0.001156s | byte equality observed |
| diag_mat_test.test | 10 | 0.001115s | 0.001134s | 0.001123s | byte equality observed |
| diag_test.test | 10 | 0.001115s | 0.001132s | 0.001125s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001110s | 0.001115s | 0.001097s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001110s | 0.001080s | 0.001181s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001111s | 0.001057s | 0.001126s | byte equality observed |
| div_ms_test.test | 10 | 0.001112s | 0.001101s | 0.001143s | byte equality observed |
| div_qs_test.test | 10 | 0.001105s | 0.001117s | 0.001142s | byte equality observed |
| div_vs_test.test | 10 | 0.001124s | 0.001128s | 0.001124s | byte equality observed |
| dot_qq_test.test | 10 | 0.001103s | 0.001152s | 0.001130s | byte equality observed |
| dot_vv_test.test | 10 | 0.001130s | 0.001117s | 0.001135s | byte equality observed |
| eq_mm_test.test | 10 | 0.001125s | 0.001106s | 0.001125s | byte equality observed |
| eq_qq_test.test | 10 | 0.001129s | 0.001126s | 0.001068s | byte equality observed |
| eq_vv_test.test | 10 | 0.001118s | 0.001118s | 0.001142s | byte equality observed |
| identity_mat_test.test | 10 | 0.001126s | 0.001079s | 0.001123s | byte equality observed |
| identity_quat_test.test | 10 | 0.001117s | 0.001122s | 0.001089s | byte equality observed |
| interop_test.test | 10 | 0.000514s | 0.000516s | 0.001096s | byte equality observed |
| inverse_m_test.test | 10 | 0.001189s | 0.001160s | 0.001164s | byte equality observed |
| inverse_q_test.test | 10 | 0.001125s | 0.001130s | 0.001142s | byte equality observed |
| mag_q_test.test | 10 | 0.001120s | 0.001124s | 0.001170s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001106s | 0.001139s | 0.001151s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001087s | 0.001082s | 0.001147s | byte equality observed |
| mag_v_test.test | 10 | 0.001120s | 0.001120s | 0.001138s | byte equality observed |
| mat_index_test.test | 10 | 0.001115s | 0.001022s | 0.001144s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001122s | 0.001122s | 0.001106s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001135s | 0.001108s | 0.001137s | byte equality observed |
| math_test.test | 10 | 0.001657s | 0.001654s | 0.001499s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001120s | 0.001071s | 0.001130s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001084s | 0.001058s | 0.001098s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001124s | 0.001125s | 0.001119s | byte equality observed |
| minus_m_test.test | 10 | 0.001084s | 0.001026s | 0.001153s | byte equality observed |
| minus_mm_test.test | 10 | 0.001139s | 0.001117s | 0.001162s | byte equality observed |
| minus_q_test.test | 10 | 0.001144s | 0.001126s | 0.001135s | byte equality observed |
| minus_qq_test.test | 10 | 0.001119s | 0.001134s | 0.001124s | byte equality observed |
| minus_v_test.test | 10 | 0.001120s | 0.001111s | 0.001123s | byte equality observed |
| minus_vv_test.test | 10 | 0.001128s | 0.001065s | 0.001141s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001119s | 0.001118s | 0.001140s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001112s | 0.001078s | 0.001145s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001130s | 0.001123s | 0.001151s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001087s | 0.001119s | 0.001134s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001104s | 0.001128s | 0.001117s | byte equality observed |
| mul_mm_test.test | 10 | 0.001128s | 0.001132s | 0.001141s | byte equality observed |
| mul_ms_test.test | 10 | 0.001052s | 0.001130s | 0.001130s | byte equality observed |
| mul_mv_test.test | 10 | 0.001135s | 0.001119s | 0.001104s | byte equality observed |
| mul_qq_test.test | 10 | 0.001132s | 0.001120s | 0.001153s | byte equality observed |
| mul_qs_test.test | 10 | 0.001123s | 0.001103s | 0.001088s | byte equality observed |
| mul_qv_test.test | 10 | 0.001125s | 0.001134s | 0.001118s | byte equality observed |
| mul_sm_test.test | 10 | 0.001128s | 0.001052s | 0.001114s | byte equality observed |
| mul_sv_test.test | 10 | 0.001127s | 0.001124s | 0.001134s | byte equality observed |
| mul_vm_test.test | 10 | 0.001109s | 0.001121s | 0.001106s | byte equality observed |
| mul_vs_test.test | 10 | 0.001114s | 0.001138s | 0.001104s | byte equality observed |
| neg_col_test.test | 10 | 0.001137s | 0.001158s | 0.001111s | byte equality observed |
| neg_row_test.test | 10 | 0.001116s | 0.001121s | 0.001144s | byte equality observed |
| normalize_q_test.test | 10 | 0.001135s | 0.001112s | 0.001121s | byte equality observed |
| normalize_v_test.test | 10 | 0.001131s | 0.001132s | 0.001121s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001101s | 0.001127s | 0.001132s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001126s | 0.001129s | 0.001133s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001133s | 0.001122s | 0.001134s | byte equality observed |
| plus_mm_test.test | 10 | 0.001124s | 0.001133s | 0.001122s | byte equality observed |
| plus_qq_test.test | 10 | 0.001110s | 0.001112s | 0.001132s | byte equality observed |
| plus_vv_test.test | 10 | 0.001106s | 0.001134s | 0.001128s | byte equality observed |
| projection_test.test | 10 | 0.001141s | 0.001117s | 0.001140s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001104s | 0.001121s | 0.001111s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001083s | 0.001099s | 0.001140s | byte equality observed |
| rot_mat_test.test | 1 | 0.046058s | 0.029374s | 0.033160s | byte equality observed |
| rot_quat_test.test | 10 | 0.001124s | 0.001128s | 0.001134s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001165s | 0.001121s | 0.001165s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001104s | 0.001120s | 0.001114s | byte equality observed |
| roty_mat_test.test | 10 | 0.001139s | 0.001127s | 0.001150s | byte equality observed |
| roty_quat_test.test | 10 | 0.001130s | 0.001092s | 0.001146s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001139s | 0.001154s | 0.001149s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001153s | 0.001104s | 0.001174s | byte equality observed |
| row_mat_test.test | 10 | 0.001114s | 0.001057s | 0.001152s | byte equality observed |
| row_test.test | 10 | 0.001111s | 0.001110s | 0.001142s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001121s | 0.001121s | 0.001119s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001086s | 0.001092s | 0.001101s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001102s | 0.001057s | 0.001121s | byte equality observed |
| slerp_test.test | 2 | 0.016530s | 0.011947s | 0.013879s | byte equality observed |
| swap_cols_test.test | 10 | 0.001125s | 0.001086s | 0.001109s | byte equality observed |
| swap_rows_test.test | 10 | 0.001133s | 0.001067s | 0.001104s | byte equality observed |
| swizzle2_test.test | 10 | 0.001117s | 0.001112s | 0.001120s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001117s | 0.001119s | 0.001138s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001103s | 0.001058s | 0.001147s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001128s | 0.001076s | 0.001129s | byte equality observed |
| swizzle3_test.test | 10 | 0.001129s | 0.001129s | 0.001116s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001118s | 0.001128s | 0.001128s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001110s | 0.001142s | 0.001121s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001122s | 0.001122s | 0.001145s | byte equality observed |
| swizzle4_test.test | 10 | 0.001109s | 0.001133s | 0.001144s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001124s | 0.001112s | 0.001131s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001134s | 0.001063s | 0.001138s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001118s | 0.001137s | 0.001133s | byte equality observed |
| to_string_test.test | 10 | 0.001166s | 0.001151s | 0.001165s | byte equality observed |
| transform_test.test | 10 | 0.001124s | 0.001055s | 0.001134s | byte equality observed |
| translation_mat_test.test | 10 | 0.001114s | 0.001128s | 0.001132s | byte equality observed |
| translation_test.test | 10 | 0.001119s | 0.001117s | 0.001153s | byte equality observed |
| transpose_test.test | 10 | 0.001112s | 0.001064s | 0.001142s | byte equality observed |
| vec_index_test.test | 10 | 0.001114s | 0.001093s | 0.001161s | byte equality observed |
| vec_register_test.test | 10 | 0.001113s | 0.001113s | 0.001133s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001094s | 0.001087s | 0.001124s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001118s | 0.001076s | 0.001108s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001126s | 0.001053s | 0.001124s | byte equality observed |
| zero_mat_test.test | 10 | 0.001113s | 0.001031s | 0.001113s | byte equality observed |
| zero_quat_test.test | 10 | 0.001121s | 0.001115s | 0.001132s | byte equality observed |
| zero_vec_test.test | 10 | 0.001123s | 0.001104s | 0.001121s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
