# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.341670 | 0.881939 | 1.219869 | 0.002391 | 0.002458 | 0.002536 |
| mat_traits_array_test.test | RUN | 0.275695 | 0.890045 | 0.974486 | 0.001488 | 0.001720 | 0.001638 |
| mat_traits_std_array_test.test | RUN | 0.274725 | 0.707711 | 0.965205 | 0.001808 | 0.001755 | 0.001768 |
| vec_traits_array_test.test | RUN | 0.239157 | 0.703389 | 0.801341 | 0.001717 | 0.001844 | 0.001726 |
| vec_traits_gnuc_test.test | RUN | 0.439749 | 0.886042 | 1.596713 | 0.001665 | 0.001754 | 0.001778 |
| vec_traits_std_array_test.test | RUN | 0.237331 | 0.548777 | 0.757526 | 0.001701 | 0.002017 | 0.002026 |
| quat_traits_array_test.test | RUN | 0.233358 | 0.706175 | 0.832895 | 0.001664 | 0.001880 | 0.001952 |
| quat_traits_std_array_test.test | RUN | 0.229735 | 0.543614 | 0.769044 | 0.001668 | 0.001693 | 0.002037 |
| access_m_test.test | RUN | 0.375928 | 1.346352 | 1.806128 | 0.001699 | 0.002177 | 0.001900 |
| access_m_fail1.test | COMPILE_FAIL | 0.037118 | 0.062457 | 0.131674 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.034825 | 0.062094 | 0.125338 | — | — | — |
| access_q_test.test | RUN | 0.317117 | 0.665207 | 1.062162 | 0.001883 | 0.001976 | 0.001850 |
| access_q_fail.test | COMPILE_FAIL | 0.029186 | 0.044700 | 0.082503 | — | — | — |
| access_v_test.test | RUN | 0.307900 | 0.711335 | 1.060823 | 0.001864 | 0.002178 | 0.002098 |
| access_v_fail1.test | COMPILE_FAIL | 0.024294 | 0.044640 | 0.086113 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.026024 | 0.043927 | 0.085436 | — | — | — |
| assign_test.test | RUN | 0.462931 | 1.123727 | 1.906027 | 0.001826 | 0.002042 | 0.001813 |
| to_string_test.test | RUN | 0.542239 | 1.755495 | 9.964130 | 0.001759 | 0.002177 | 0.001758 |
| cmp_vv_test.test | RUN | 0.380254 | 0.883219 | 1.282579 | 0.001910 | 0.002120 | 0.001297 |
| cross_test.test | RUN | 0.378101 | 0.841458 | 1.321357 | 0.001606 | 0.001922 | 0.001820 |
| div_eq_vs_test.test | RUN | 0.351398 | 0.766054 | 1.251585 | 0.001942 | 0.001908 | 0.001996 |
| div_vs_test.test | RUN | 0.363671 | 0.921349 | 1.304570 | 0.001833 | 0.002060 | 0.001890 |
| dot_vv_test.test | RUN | 0.356409 | 0.815116 | 1.165849 | 0.001638 | 0.001995 | 0.001834 |
| eq_vv_test.test | RUN | 0.384118 | 0.931875 | 1.326187 | 0.001709 | 0.002144 | 0.001801 |
| mag_v_test.test | RUN | 0.354079 | 0.771804 | 1.213632 | 0.001745 | 0.002002 | 0.001625 |
| mag_sqr_v_test.test | RUN | 0.348984 | 0.751069 | 1.111145 | 0.001822 | 0.002128 | 0.001750 |
| minus_v_test.test | RUN | 0.355608 | 0.892196 | 1.226632 | 0.001694 | 0.001960 | 0.001806 |
| minus_eq_vv_test.test | RUN | 0.354953 | 0.924830 | 1.299694 | 0.001798 | 0.002098 | 0.001897 |
| minus_vv_test.test | RUN | 0.369225 | 0.977661 | 1.335028 | 0.002012 | 0.001786 | 0.001791 |
| mul_eq_vs_test.test | RUN | 0.355641 | 0.763518 | 1.231715 | 0.001648 | 0.002142 | 0.002055 |
| mul_vs_test.test | RUN | 0.372268 | 0.951511 | 1.345941 | 0.001730 | 0.002134 | 0.001606 |
| mul_sv_test.test | RUN | 0.383298 | 0.950194 | 1.275559 | 0.001794 | 0.002119 | 0.001950 |
| mul_vm_test.test | RUN | 0.497246 | 1.696081 | 2.053118 | 0.001766 | 0.002000 | 0.002056 |
| normalize_v_test.test | RUN | 0.376969 | 1.128527 | 1.398949 | 0.002008 | 0.001678 | 0.001942 |
| plus_eq_vv_test.test | RUN | 0.355821 | 0.888939 | 1.200182 | 0.001482 | 0.001867 | 0.001897 |
| plus_vv_test.test | RUN | 0.370063 | 0.936617 | 1.300033 | 0.001932 | 0.002135 | 0.001667 |
| scalar_cast_v_test.test | RUN | 0.338528 | 0.692944 | 1.139726 | 0.001824 | 0.001933 | 0.001456 |
| vec_index_test.test | RUN | 0.302258 | 0.708546 | 1.043503 | 0.001802 | 0.001917 | 0.002063 |
| vec_register_test.test | RUN | 0.199585 | 0.625472 | 0.758493 | 0.001784 | 0.001937 | 0.001700 |
| cmp_mm_test.test | RUN | 0.608146 | 2.027659 | 2.621789 | 0.001967 | 0.001986 | 0.001999 |
| determinant_test.test | RUN | 0.408821 | 1.042623 | 1.484208 | 0.001932 | 0.001868 | 0.001938 |
| div_eq_ms_test.test | RUN | 0.424168 | 0.958871 | 1.671292 | 0.002018 | 0.001560 | 0.002038 |
| div_ms_test.test | RUN | 0.476199 | 1.520931 | 1.969446 | 0.001956 | 0.001932 | 0.002133 |
| eq_mm_test.test | RUN | 0.586404 | 1.871448 | 2.424869 | 0.001894 | 0.001960 | 0.001628 |
| minus_m_test.test | RUN | 0.486718 | 1.499025 | 1.809996 | 0.001974 | 0.002147 | 0.002050 |
| minus_eq_mm_test.test | RUN | 0.461706 | 1.382346 | 1.743751 | 0.001700 | 0.001913 | 0.001630 |
| minus_mm_test.test | RUN | 0.487074 | 1.794120 | 2.105773 | 0.001890 | 0.001921 | 0.002000 |
| mul_eq_mm_test.test | RUN | 0.418012 | 1.295662 | 1.675566 | 0.001830 | 0.001890 | 0.001982 |
| mul_eq_ms_test.test | RUN | 0.415637 | 0.972131 | 1.657792 | 0.001839 | 0.001874 | 0.001965 |
| mul_mm_test.test | RUN | 0.623714 | 2.917055 | 2.541941 | 0.001673 | 0.002193 | 0.001846 |
| mul_ms_test.test | RUN | 0.499203 | 1.530702 | 2.054641 | 0.002003 | 0.001972 | 0.001925 |
| mul_sm_test.test | RUN | 0.488626 | 1.523659 | 2.116780 | 0.001792 | 0.001884 | 0.001666 |
| mul_mv_test.test | RUN | 0.510337 | 1.636102 | 2.029888 | 0.001972 | 0.001944 | 0.001943 |
| inverse_m_test.test | RUN | 0.637416 | 2.928561 | 2.716087 | 0.001986 | 0.001848 | 0.001878 |
| plus_eq_mm_test.test | RUN | 0.450585 | 1.374585 | 1.769672 | 0.001947 | 0.001879 | 0.001991 |
| plus_mm_test.test | RUN | 0.502322 | 1.773498 | 2.092015 | 0.001834 | 0.001946 | 0.001901 |
| scalar_cast_m_test.test | RUN | 0.399946 | 0.827898 | 1.366773 | 0.001788 | 0.001544 | 0.001982 |
| mat_index_test.test | RUN | 0.321656 | 0.759278 | 1.099143 | 0.001970 | 0.001887 | 0.002021 |
| cmp_qq_test.test | RUN | 0.357851 | 0.731648 | 1.076400 | 0.002114 | 0.001890 | 0.001923 |
| conjugate_test.test | RUN | 0.353326 | 0.727398 | 1.146883 | 0.001818 | 0.001844 | 0.001893 |
| normalize_q_test.test | RUN | 0.349092 | 0.799076 | 1.180874 | 0.001710 | 0.001784 | 0.001808 |
| div_eq_qs_test.test | RUN | 0.341005 | 0.725657 | 1.173716 | 0.001914 | 0.001920 | 0.001980 |
| div_qs_test.test | RUN | 0.338103 | 0.740492 | 1.179565 | 0.001962 | 0.001836 | 0.002016 |
| dot_qq_test.test | RUN | 0.347978 | 0.701460 | 1.165053 | 0.001906 | 0.002118 | 0.001980 |
| eq_qq_test.test | RUN | 0.349087 | 0.751880 | 1.171542 | 0.001695 | 0.001835 | 0.001908 |
| inverse_q_test.test | RUN | 0.411946 | 0.966873 | 1.462728 | 0.001939 | 0.001982 | 0.001942 |
| mag_q_test.test | RUN | 0.356626 | 0.749656 | 1.150152 | 0.002046 | 0.002022 | 0.001877 |
| mag_sqr_q_test.test | RUN | 0.341136 | 0.730612 | 1.130252 | 0.001856 | 0.002098 | 0.001742 |
| minus_q_test.test | RUN | 0.339113 | 0.732850 | 1.214156 | 0.001852 | 0.001961 | 0.001940 |
| minus_eq_qq_test.test | RUN | 0.354256 | 0.745085 | 1.152956 | 0.002014 | 0.002010 | 0.002009 |
| minus_qq_test.test | RUN | 0.353674 | 0.745229 | 1.214130 | 0.001926 | 0.002015 | 0.001665 |
| mul_eq_qs_test.test | RUN | 0.349583 | 0.699500 | 1.174223 | 0.001918 | 0.002088 | 0.001613 |
| mul_qs_test.test | RUN | 0.334623 | 0.729171 | 1.171570 | 0.001614 | 0.002084 | 0.001963 |
| mul_qv_test.test | RUN | 0.435105 | 1.014961 | 1.524722 | 0.001868 | 0.002052 | 0.001932 |
| mul_qq_test.test | RUN | 0.411200 | 1.020870 | 1.521386 | 0.001978 | 0.002188 | 0.001658 |
| mul_eq_qq_test.test | RUN | 0.405831 | 1.026478 | 1.457437 | 0.001782 | 0.002121 | 0.001637 |
| plus_eq_qq_test.test | RUN | 0.341625 | 0.725159 | 1.179247 | 0.001825 | 0.002066 | 0.001966 |
| plus_qq_test.test | RUN | 0.345776 | 0.730121 | 1.173299 | 0.001709 | 0.001858 | 0.001983 |
| scalar_cast_q_test.test | RUN | 0.347156 | 0.687104 | 1.189151 | 0.001961 | 0.001701 | 0.001888 |
| slerp_test.test | RUN | 0.362152 | 1.429365 | 1.389301 | 0.021241 | 0.019892 | 0.021145 |
| convert_to_test.test | RUN | 0.506599 | 1.299295 | 2.095007 | 0.001928 | 0.001940 | 0.001950 |
| rot_mat_test.test | RUN | 0.830787 | 5.748877 | 6.003015 | 0.071482 | 0.052797 | 0.050706 |
| rot_quat_test.test | RUN | 0.427782 | 1.181418 | 1.482761 | 0.001914 | 0.002118 | 0.001822 |
| rotx_mat_test.test | RUN | 0.456854 | 1.538988 | 1.934003 | 0.001786 | 0.001930 | 0.002036 |
| rotx_quat_test.test | RUN | 0.424437 | 1.018140 | 1.391054 | 0.001837 | 0.002018 | 0.001910 |
| roty_mat_test.test | RUN | 0.447673 | 1.591079 | 1.872566 | 0.002102 | 0.002106 | 0.001936 |
| roty_quat_test.test | RUN | 0.415437 | 1.003772 | 1.413658 | 0.001749 | 0.001966 | 0.001947 |
| rotz_mat_test.test | RUN | 0.457478 | 1.749779 | 1.791988 | 0.001779 | 0.002034 | 0.001832 |
| rotz_quat_test.test | RUN | 0.414360 | 1.039671 | 1.434972 | 0.001850 | 0.001957 | 0.001590 |
| zero_vec_test.test | RUN | 0.352801 | 0.871152 | 1.245704 | 0.002082 | 0.001930 | 0.001642 |
| zero_mat_test.test | RUN | 0.436299 | 1.418179 | 1.634196 | 0.001537 | 0.001865 | 0.001973 |
| zero_quat_test.test | RUN | 0.336589 | 0.718219 | 1.190113 | 0.001733 | 0.002021 | 0.002044 |
| identity_mat_test.test | RUN | 0.416960 | 1.067391 | 1.466607 | 0.001776 | 0.002080 | 0.001777 |
| identity_quat_test.test | RUN | 0.341671 | 0.696099 | 1.113961 | 0.002072 | 0.002088 | 0.001755 |
| col_test.test | RUN | 0.660338 | 2.242666 | 3.187350 | 0.001822 | 0.002015 | 0.002078 |
| col_mat_test.test | RUN | 0.429063 | 1.016196 | 1.532748 | 0.001761 | 0.002006 | 0.002026 |
| neg_col_test.test | RUN | 0.475165 | 1.410990 | 2.033637 | 0.002020 | 0.002000 | 0.001792 |
| neg_row_test.test | RUN | 0.506495 | 1.515351 | 1.979652 | 0.001982 | 0.001874 | 0.001865 |
| del_col_test.test | RUN | 0.503992 | 1.575145 | 1.986179 | 0.001825 | 0.002040 | 0.002054 |
| del_row_test.test | RUN | 0.503263 | 1.549629 | 2.020052 | 0.001974 | 0.001975 | 0.002056 |
| del_row_col_test.test | RUN | 0.731304 | 3.014963 | 3.835972 | 0.002022 | 0.002101 | 0.002000 |
| swap_cols_test.test | RUN | 0.873856 | 3.920766 | 4.600740 | 0.001946 | 0.001914 | 0.002006 |
| swap_rows_test.test | RUN | 0.889785 | 4.130006 | 4.553713 | 0.001966 | 0.001810 | 0.002048 |
| diag_test.test | RUN | 0.431271 | 1.068689 | 1.712445 | 0.001787 | 0.001957 | 0.001961 |
| diag_mat_test.test | RUN | 0.438659 | 1.022468 | 1.487241 | 0.001626 | 0.002108 | 0.002074 |
| row_test.test | RUN | 0.643776 | 2.250409 | 3.070451 | 0.001925 | 0.002075 | 0.002119 |
| row_mat_test.test | RUN | 0.434643 | 1.050123 | 1.542146 | 0.001826 | 0.002024 | 0.002066 |
| transpose_test.test | RUN | 0.500152 | 1.477531 | 2.034947 | 0.002032 | 0.002048 | 0.001792 |
| translation_test.test | RUN | 0.400753 | 0.957980 | 1.511699 | 0.001885 | 0.001746 | 0.001903 |
| translation_mat_test.test | RUN | 0.455525 | 0.984135 | 1.659395 | 0.001592 | 0.001752 | 0.001964 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.152014 | 0.311113 | 0.449270 | — | — | — |
| swizzle2_test2.test | RUN | 0.197795 | 0.413423 | 0.621554 | 0.001611 | 0.001954 | 0.001621 |
| swizzle2_test3.test | RUN | 0.185060 | 0.413603 | 0.619005 | 0.001707 | 0.002145 | 0.001577 |
| swizzle2_test4.test | RUN | 0.188050 | 0.415823 | 0.653715 | 0.001661 | 0.002047 | 0.001680 |
| swizzle2_test.test | RUN | 0.603922 | 1.174212 | 2.186642 | 0.001900 | 0.001923 | 0.002110 |
| swizzle3_test2.test | RUN | 0.207811 | 0.451949 | 0.736471 | 0.001971 | 0.002092 | 0.002029 |
| swizzle3_test3.test | RUN | 0.208305 | 0.457298 | 0.721751 | 0.001942 | 0.002026 | 0.001613 |
| swizzle3_test4.test | RUN | 0.213989 | 0.442953 | 0.704895 | 0.001630 | 0.002097 | 0.002084 |
| swizzle3_test.test | RUN | 0.608773 | 1.196276 | 2.160337 | 0.001774 | 0.001948 | 0.001966 |
| swizzle4_test2.test | RUN | 0.351442 | 0.651183 | 1.291468 | 0.001724 | 0.001974 | 0.002005 |
| swizzle4_test3.test | RUN | 0.350728 | 0.691776 | 1.247947 | 0.001682 | 0.001732 | 0.001883 |
| swizzle4_test4.test | RUN | 0.379645 | 0.700940 | 1.214958 | 0.001988 | 0.001854 | 0.001635 |
| swizzle4_test.test | RUN | 0.609944 | 1.323266 | 2.192718 | 0.001846 | 0.002157 | 0.002046 |
| deduce_scalar_test.test | COMPILE | 0.029119 | 0.062087 | 0.106284 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.229853 | 0.496836 | 0.761867 | 0.001908 | 0.001672 | 0.001887 |
| deduce_scalar_mv_test.test | RUN | 0.276133 | 0.574437 | 0.937492 | 0.001819 | 0.001888 | 0.001986 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.026228 | 0.043342 | 0.072281 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.024550 | 0.057093 | 0.086764 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.026215 | 0.052088 | 0.090007 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.026193 | 0.053421 | 0.083406 | — | — | — |
| interop_test.test | RUN | 0.242554 | 0.679363 | 1.407876 | 0.000675 | 0.000733 | 0.001885 |
| transform_test.test | RUN | 0.523150 | 1.091760 | 1.837445 | 0.001420 | 0.001603 | 0.001422 |
| projection_test.test | RUN | 0.354066 | 0.805941 | 1.045243 | 0.001415 | 0.001536 | 0.001342 |
| scalar_traits_test.test | COMPILE | 0.028934 | 0.056720 | 0.092800 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.919× | 0.911×, 0.927× | 1.008× |
| clang | 0.974× | 0.980×, 0.968× | 1.031× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001177s | 0.001186s | 0.001181s | byte equality observed |
| access_q_test.test | 10 | 0.001184s | 0.001164s | 0.001209s | byte equality observed |
| access_v_test.test | 10 | 0.001213s | 0.001200s | 0.001219s | byte equality observed |
| assign_test.test | 10 | 0.001221s | 0.001199s | 0.001207s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001232s | 0.001249s | 0.001267s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001207s | 0.001253s | 0.001229s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001224s | 0.001189s | 0.001245s | byte equality observed |
| col_mat_test.test | 10 | 0.001195s | 0.001234s | 0.001232s | byte equality observed |
| col_test.test | 10 | 0.001253s | 0.001234s | 0.001226s | byte equality observed |
| conjugate_test.test | 10 | 0.001201s | 0.001260s | 0.001212s | byte equality observed |
| convert_to_test.test | 10 | 0.001209s | 0.001224s | 0.001177s | byte equality observed |
| cross_test.test | 10 | 0.001207s | 0.001248s | 0.001192s | byte equality observed |
| deduce_scalar_mq_test.test | 9 | 0.001186s | 0.001251s | 0.001177s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001230s | 0.001203s | 0.001219s | byte equality observed |
| del_col_test.test | 10 | 0.001238s | 0.001226s | 0.001187s | byte equality observed |
| del_row_col_test.test | 10 | 0.001218s | 0.001233s | 0.001158s | byte equality observed |
| del_row_test.test | 10 | 0.001205s | 0.001223s | 0.001229s | byte equality observed |
| determinant_test.test | 10 | 0.001214s | 0.001254s | 0.001190s | byte equality observed |
| diag_mat_test.test | 9 | 0.001218s | 0.001203s | 0.001225s | byte equality observed |
| diag_test.test | 10 | 0.001236s | 0.001247s | 0.001202s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001211s | 0.001205s | 0.001203s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001190s | 0.001202s | 0.001253s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001212s | 0.001234s | 0.001217s | byte equality observed |
| div_ms_test.test | 10 | 0.001212s | 0.001218s | 0.001205s | byte equality observed |
| div_qs_test.test | 10 | 0.001222s | 0.001224s | 0.001223s | byte equality observed |
| div_vs_test.test | 10 | 0.001207s | 0.001205s | 0.001170s | byte equality observed |
| dot_qq_test.test | 10 | 0.001189s | 0.001215s | 0.001192s | byte equality observed |
| dot_vv_test.test | 10 | 0.001194s | 0.001202s | 0.001178s | byte equality observed |
| eq_mm_test.test | 10 | 0.001257s | 0.001256s | 0.001218s | byte equality observed |
| eq_qq_test.test | 10 | 0.001214s | 0.001196s | 0.001213s | byte equality observed |
| eq_vv_test.test | 10 | 0.001202s | 0.001236s | 0.001253s | byte equality observed |
| identity_mat_test.test | 10 | 0.001220s | 0.001220s | 0.001206s | byte equality observed |
| identity_quat_test.test | 10 | 0.001210s | 0.001180s | 0.001179s | byte equality observed |
| interop_test.test | 10 | 0.000567s | 0.000562s | 0.001141s | byte equality observed |
| inverse_m_test.test | 10 | 0.001280s | 0.001237s | 0.001230s | byte equality observed |
| inverse_q_test.test | 10 | 0.001190s | 0.001176s | 0.001196s | byte equality observed |
| mag_q_test.test | 10 | 0.001208s | 0.001233s | 0.001193s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001214s | 0.001220s | 0.001230s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001224s | 0.001185s | 0.001171s | byte equality observed |
| mag_v_test.test | 10 | 0.001236s | 0.001231s | 0.001187s | byte equality observed |
| mat_index_test.test | 10 | 0.001215s | 0.001205s | 0.001169s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001182s | 0.001204s | 0.001260s | byte equality observed |
| mat_traits_std_array_test.test | 7 | 0.001179s | 0.001197s | 0.001214s | byte equality observed |
| math_test.test | 9 | 0.001801s | 0.001773s | 0.001580s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001195s | 0.001180s | 0.001170s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001224s | 0.001206s | 0.001207s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001240s | 0.001247s | 0.001159s | byte equality observed |
| minus_m_test.test | 10 | 0.001188s | 0.001204s | 0.001184s | byte equality observed |
| minus_mm_test.test | 10 | 0.001201s | 0.001182s | 0.001184s | byte equality observed |
| minus_q_test.test | 10 | 0.001224s | 0.001204s | 0.001208s | byte equality observed |
| minus_qq_test.test | 10 | 0.001238s | 0.001257s | 0.001241s | byte equality observed |
| minus_v_test.test | 10 | 0.001205s | 0.001270s | 0.001229s | byte equality observed |
| minus_vv_test.test | 10 | 0.001209s | 0.001227s | 0.001230s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001216s | 0.001218s | 0.001253s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001221s | 0.001223s | 0.001228s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001202s | 0.001206s | 0.001207s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001253s | 0.001211s | 0.001186s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001249s | 0.001169s | 0.001184s | byte equality observed |
| mul_mm_test.test | 10 | 0.001215s | 0.001235s | 0.001261s | byte equality observed |
| mul_ms_test.test | 10 | 0.001220s | 0.001173s | 0.001199s | byte equality observed |
| mul_mv_test.test | 10 | 0.001195s | 0.001268s | 0.001173s | byte equality observed |
| mul_qq_test.test | 10 | 0.001220s | 0.001256s | 0.001234s | byte equality observed |
| mul_qs_test.test | 10 | 0.001200s | 0.001246s | 0.001193s | byte equality observed |
| mul_qv_test.test | 10 | 0.001218s | 0.001269s | 0.001262s | byte equality observed |
| mul_sm_test.test | 10 | 0.001224s | 0.001212s | 0.001218s | byte equality observed |
| mul_sv_test.test | 10 | 0.001237s | 0.001188s | 0.001216s | byte equality observed |
| mul_vm_test.test | 10 | 0.001229s | 0.001263s | 0.001217s | byte equality observed |
| mul_vs_test.test | 10 | 0.001173s | 0.001228s | 0.001152s | byte equality observed |
| neg_col_test.test | 10 | 0.001177s | 0.001211s | 0.001188s | byte equality observed |
| neg_row_test.test | 10 | 0.001223s | 0.001219s | 0.001223s | byte equality observed |
| normalize_q_test.test | 10 | 0.001201s | 0.001230s | 0.001199s | byte equality observed |
| normalize_v_test.test | 10 | 0.001231s | 0.001216s | 0.001227s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001230s | 0.001193s | 0.001239s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001204s | 0.001214s | 0.001232s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001226s | 0.001212s | 0.001232s | byte equality observed |
| plus_mm_test.test | 10 | 0.001202s | 0.001198s | 0.001193s | byte equality observed |
| plus_qq_test.test | 10 | 0.001239s | 0.001240s | 0.001178s | byte equality observed |
| plus_vv_test.test | 10 | 0.001202s | 0.001242s | 0.001194s | byte equality observed |
| projection_test.test | 10 | 0.001196s | 0.001234s | 0.001212s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001196s | 0.001263s | 0.001214s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001203s | 0.001192s | 0.001197s | byte equality observed |
| rot_mat_test.test | 1 | 0.045362s | 0.032857s | 0.031544s | byte equality observed |
| rot_quat_test.test | 10 | 0.001127s | 0.001124s | 0.001114s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001132s | 0.001136s | 0.001155s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001147s | 0.001232s | 0.001221s | byte equality observed |
| roty_mat_test.test | 10 | 0.001254s | 0.001278s | 0.001273s | byte equality observed |
| roty_quat_test.test | 10 | 0.001261s | 0.001252s | 0.001312s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001271s | 0.001222s | 0.001261s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001222s | 0.001235s | 0.001382s | byte equality observed |
| row_mat_test.test | 10 | 0.001192s | 0.001231s | 0.001369s | byte equality observed |
| row_test.test | 10 | 0.001235s | 0.001209s | 0.001332s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001198s | 0.001242s | 0.001394s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001229s | 0.001284s | 0.001373s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001139s | 0.001199s | 0.001386s | byte equality observed |
| slerp_test.test | 2 | 0.016707s | 0.013594s | 0.019358s | byte equality observed |
| swap_cols_test.test | 10 | 0.001117s | 0.001107s | 0.001380s | byte equality observed |
| swap_rows_test.test | 10 | 0.001164s | 0.001174s | 0.001383s | byte equality observed |
| swizzle2_test.test | 10 | 0.001210s | 0.001204s | 0.001344s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001214s | 0.001208s | 0.001435s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001249s | 0.001193s | 0.001425s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001198s | 0.001220s | 0.001391s | byte equality observed |
| swizzle3_test.test | 10 | 0.001215s | 0.001199s | 0.001437s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001207s | 0.001201s | 0.001413s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001224s | 0.001259s | 0.001409s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001236s | 0.001238s | 0.001419s | byte equality observed |
| swizzle4_test.test | 10 | 0.001202s | 0.001215s | 0.001421s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001197s | 0.001234s | 0.001390s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001233s | 0.001197s | 0.001433s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001197s | 0.001276s | 0.001423s | byte equality observed |
| to_string_test.test | 10 | 0.001280s | 0.001229s | 0.001506s | byte equality observed |
| transform_test.test | 10 | 0.001250s | 0.001255s | 0.001431s | byte equality observed |
| translation_mat_test.test | 10 | 0.001253s | 0.001259s | 0.001401s | byte equality observed |
| translation_test.test | 10 | 0.001276s | 0.001290s | 0.001399s | byte equality observed |
| transpose_test.test | 10 | 0.001297s | 0.001403s | 0.001404s | byte equality observed |
| vec_index_test.test | 10 | 0.001366s | 0.001370s | 0.001458s | byte equality observed |
| vec_register_test.test | 10 | 0.001422s | 0.001389s | 0.001422s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001401s | 0.001386s | 0.001430s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001416s | 0.001428s | 0.001433s | byte equality observed |
| vec_traits_std_array_test.test | 9 | 0.001419s | 0.001436s | 0.001443s | byte equality observed |
| zero_mat_test.test | 9 | 0.001455s | 0.001456s | 0.001470s | byte equality observed |
| zero_quat_test.test | 6 | 0.001418s | 0.001432s | 0.001413s | byte equality observed |
| zero_vec_test.test | 10 | 0.001417s | 0.001454s | 0.001410s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
