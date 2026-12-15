# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.348990 | 0.878882 | 1.202454 | 0.002599 | 0.002445 | 0.002674 |
| mat_traits_array_test.test | RUN | 0.276796 | 0.843325 | 0.950629 | 0.001926 | 0.001350 | 0.001482 |
| mat_traits_std_array_test.test | RUN | 0.270501 | 0.654972 | 1.001904 | 0.001941 | 0.001858 | 0.001616 |
| vec_traits_array_test.test | RUN | 0.243252 | 0.699686 | 0.821515 | 0.001668 | 0.001816 | 0.001717 |
| vec_traits_gnuc_test.test | RUN | 0.433438 | 0.878758 | 1.642502 | 0.002064 | 0.001862 | 0.002126 |
| vec_traits_std_array_test.test | RUN | 0.231198 | 0.535014 | 0.770605 | 0.001942 | 0.001989 | 0.001855 |
| quat_traits_array_test.test | RUN | 0.230633 | 0.736333 | 0.828231 | 0.001869 | 0.001778 | 0.001687 |
| quat_traits_std_array_test.test | RUN | 0.227653 | 0.550900 | 0.771942 | 0.001589 | 0.001954 | 0.002036 |
| access_m_test.test | RUN | 0.368268 | 1.352975 | 1.815820 | 0.001884 | 0.002036 | 0.001634 |
| access_m_fail1.test | COMPILE_FAIL | 0.036478 | 0.056284 | 0.130679 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.037214 | 0.061797 | 0.129938 | — | — | — |
| access_q_test.test | RUN | 0.314353 | 0.706460 | 0.980916 | 0.001608 | 0.002112 | 0.002110 |
| access_q_fail.test | COMPILE_FAIL | 0.027182 | 0.046780 | 0.094511 | — | — | — |
| access_v_test.test | RUN | 0.310396 | 0.707718 | 1.045914 | 0.001951 | 0.002139 | 0.001618 |
| access_v_fail1.test | COMPILE_FAIL | 0.024529 | 0.039067 | 0.088273 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.026761 | 0.044514 | 0.088626 | — | — | — |
| assign_test.test | RUN | 0.465918 | 1.129882 | 1.884711 | 0.001792 | 0.002106 | 0.002042 |
| to_string_test.test | RUN | 0.548608 | 1.810616 | 10.054332 | 0.001762 | 0.001969 | 0.002032 |
| cmp_vv_test.test | RUN | 0.382007 | 0.889332 | 1.326099 | 0.001716 | 0.002223 | 0.001870 |
| cross_test.test | RUN | 0.389520 | 0.854581 | 1.301254 | 0.001736 | 0.001947 | 0.001634 |
| div_eq_vs_test.test | RUN | 0.360933 | 0.739019 | 1.215112 | 0.001782 | 0.002134 | 0.001950 |
| div_vs_test.test | RUN | 0.371753 | 0.940503 | 1.366080 | 0.001827 | 0.001638 | 0.001849 |
| dot_vv_test.test | RUN | 0.349787 | 0.861946 | 1.283841 | 0.001813 | 0.001940 | 0.002020 |
| eq_vv_test.test | RUN | 0.381084 | 0.937453 | 1.340123 | 0.001746 | 0.001760 | 0.001686 |
| mag_v_test.test | RUN | 0.351751 | 0.796210 | 1.216343 | 0.001920 | 0.001778 | 0.001874 |
| mag_sqr_v_test.test | RUN | 0.351121 | 0.783326 | 1.117545 | 0.002014 | 0.002152 | 0.002109 |
| minus_v_test.test | RUN | 0.360307 | 0.911639 | 1.300412 | 0.001856 | 0.002164 | 0.001756 |
| minus_eq_vv_test.test | RUN | 0.358573 | 0.867382 | 1.281534 | 0.001703 | 0.002108 | 0.001927 |
| minus_vv_test.test | RUN | 0.362784 | 0.972106 | 1.230816 | 0.001734 | 0.002176 | 0.001852 |
| mul_eq_vs_test.test | RUN | 0.352014 | 0.766750 | 1.265187 | 0.002007 | 0.002122 | 0.001876 |
| mul_vs_test.test | RUN | 0.369448 | 0.945468 | 1.349794 | 0.001890 | 0.002286 | 0.001644 |
| mul_sv_test.test | RUN | 0.371101 | 0.934001 | 1.273212 | 0.001785 | 0.002260 | 0.001716 |
| mul_vm_test.test | RUN | 0.502391 | 1.708883 | 2.014362 | 0.001758 | 0.002355 | 0.001946 |
| normalize_v_test.test | RUN | 0.371968 | 1.191963 | 1.354266 | 0.001872 | 0.002180 | 0.001932 |
| plus_eq_vv_test.test | RUN | 0.357420 | 0.886172 | 1.220041 | 0.001555 | 0.002105 | 0.002034 |
| plus_vv_test.test | RUN | 0.373516 | 0.978024 | 1.299250 | 0.001736 | 0.002374 | 0.001702 |
| scalar_cast_v_test.test | RUN | 0.341436 | 0.716596 | 1.115141 | 0.001853 | 0.002206 | 0.001704 |
| vec_index_test.test | RUN | 0.297017 | 0.745888 | 1.040281 | 0.001673 | 0.001994 | 0.002023 |
| vec_register_test.test | RUN | 0.196988 | 0.666998 | 0.739514 | 0.002056 | 0.002016 | 0.001771 |
| cmp_mm_test.test | RUN | 0.562503 | 2.104479 | 2.526198 | 0.002044 | 0.001894 | 0.002087 |
| determinant_test.test | RUN | 0.407139 | 1.100222 | 1.482026 | 0.001921 | 0.002208 | 0.001806 |
| div_eq_ms_test.test | RUN | 0.418471 | 1.048652 | 1.660361 | 0.001725 | 0.002248 | 0.001988 |
| div_ms_test.test | RUN | 0.491074 | 1.579507 | 1.962714 | 0.002061 | 0.001768 | 0.002208 |
| eq_mm_test.test | RUN | 0.563277 | 1.901648 | 2.393028 | 0.002224 | 0.001868 | 0.001771 |
| minus_m_test.test | RUN | 0.470274 | 1.521305 | 1.882975 | 0.001898 | 0.002134 | 0.001847 |
| minus_eq_mm_test.test | RUN | 0.459301 | 1.403883 | 1.796166 | 0.001690 | 0.001718 | 0.001736 |
| minus_mm_test.test | RUN | 0.510476 | 1.782532 | 2.109663 | 0.001980 | 0.002127 | 0.002114 |
| mul_eq_mm_test.test | RUN | 0.432635 | 1.313515 | 1.573818 | 0.002430 | 0.001757 | 0.001866 |
| mul_eq_ms_test.test | RUN | 0.438518 | 0.974857 | 1.694448 | 0.002012 | 0.001891 | 0.001954 |
| mul_mm_test.test | RUN | 0.592167 | 2.900162 | 2.583827 | 0.001938 | 0.002033 | 0.001904 |
| mul_ms_test.test | RUN | 0.488821 | 1.536403 | 2.046335 | 0.001720 | 0.002013 | 0.002107 |
| mul_sm_test.test | RUN | 0.506049 | 1.513446 | 2.042812 | 0.001972 | 0.001747 | 0.002002 |
| mul_mv_test.test | RUN | 0.521638 | 1.645391 | 1.958095 | 0.001919 | 0.001706 | 0.002186 |
| inverse_m_test.test | RUN | 0.629335 | 2.955873 | 2.783641 | 0.002048 | 0.001796 | 0.001983 |
| plus_eq_mm_test.test | RUN | 0.456993 | 1.429260 | 1.838538 | 0.001750 | 0.002000 | 0.002119 |
| plus_mm_test.test | RUN | 0.511918 | 1.713506 | 2.061706 | 0.001842 | 0.001913 | 0.001784 |
| scalar_cast_m_test.test | RUN | 0.407096 | 0.751159 | 1.328222 | 0.001794 | 0.002217 | 0.001690 |
| mat_index_test.test | RUN | 0.311324 | 0.772348 | 1.083722 | 0.001916 | 0.001544 | 0.002225 |
| cmp_qq_test.test | RUN | 0.342402 | 0.719812 | 1.139977 | 0.002002 | 0.001894 | 0.002000 |
| conjugate_test.test | RUN | 0.339228 | 0.747628 | 1.169005 | 0.001875 | 0.001994 | 0.001903 |
| normalize_q_test.test | RUN | 0.345478 | 0.831899 | 1.174473 | 0.002044 | 0.001954 | 0.002215 |
| div_eq_qs_test.test | RUN | 0.348086 | 0.702698 | 1.151995 | 0.001910 | 0.001981 | 0.002054 |
| div_qs_test.test | RUN | 0.351379 | 0.760571 | 1.153254 | 0.002149 | 0.001896 | 0.002036 |
| dot_qq_test.test | RUN | 0.352658 | 0.721256 | 1.160414 | 0.002056 | 0.002184 | 0.002210 |
| eq_qq_test.test | RUN | 0.351752 | 0.789601 | 1.167081 | 0.001721 | 0.001970 | 0.002028 |
| inverse_q_test.test | RUN | 0.426368 | 0.966860 | 1.487174 | 0.002004 | 0.001731 | 0.002004 |
| mag_q_test.test | RUN | 0.356729 | 0.743739 | 1.066633 | 0.001916 | 0.001946 | 0.002080 |
| mag_sqr_q_test.test | RUN | 0.345929 | 0.746643 | 1.179987 | 0.002070 | 0.002194 | 0.001762 |
| minus_q_test.test | RUN | 0.343509 | 0.741204 | 1.201204 | 0.001874 | 0.001887 | 0.002151 |
| minus_eq_qq_test.test | RUN | 0.341475 | 0.742923 | 1.142600 | 0.001838 | 0.001741 | 0.002286 |
| minus_qq_test.test | RUN | 0.350857 | 0.756557 | 1.146292 | 0.002479 | 0.001794 | 0.002099 |
| mul_eq_qs_test.test | RUN | 0.345330 | 0.702513 | 1.163602 | 0.001898 | 0.002096 | 0.002389 |
| mul_qs_test.test | RUN | 0.344184 | 0.756305 | 1.196902 | 0.002022 | 0.001870 | 0.002690 |
| mul_qv_test.test | RUN | 0.426877 | 1.010504 | 1.500817 | 0.001955 | 0.001946 | 0.002168 |
| mul_qq_test.test | RUN | 0.412513 | 1.026177 | 1.475543 | 0.002027 | 0.001710 | 0.002060 |
| mul_eq_qq_test.test | RUN | 0.420437 | 1.014460 | 1.433311 | 0.002060 | 0.001752 | 0.001636 |
| plus_eq_qq_test.test | RUN | 0.345553 | 0.756440 | 1.182592 | 0.001878 | 0.002009 | 0.001714 |
| plus_qq_test.test | RUN | 0.356550 | 0.755156 | 1.150198 | 0.001986 | 0.002092 | 0.002058 |
| scalar_cast_q_test.test | RUN | 0.340117 | 0.713821 | 1.146002 | 0.001994 | 0.001789 | 0.002186 |
| slerp_test.test | RUN | 0.368003 | 1.402154 | 1.394220 | 0.024500 | 0.019797 | 0.021611 |
| convert_to_test.test | RUN | 0.512372 | 1.290894 | 2.120673 | 0.002096 | 0.001867 | 0.002253 |
| rot_mat_test.test | RUN | 0.718815 | 5.798213 | 5.969912 | 0.072554 | 0.053438 | 0.049309 |
| rot_quat_test.test | RUN | 0.427328 | 1.199162 | 1.503806 | 0.002108 | 0.002229 | 0.002158 |
| rotx_mat_test.test | RUN | 0.434343 | 1.553655 | 1.956142 | 0.001901 | 0.002183 | 0.001974 |
| rotx_quat_test.test | RUN | 0.408923 | 1.033525 | 1.365172 | 0.002112 | 0.002136 | 0.001922 |
| roty_mat_test.test | RUN | 0.451119 | 1.596695 | 1.924173 | 0.002112 | 0.002004 | 0.002130 |
| roty_quat_test.test | RUN | 0.427421 | 1.028183 | 1.366776 | 0.002050 | 0.002133 | 0.002117 |
| rotz_mat_test.test | RUN | 0.456685 | 1.778442 | 1.796992 | 0.002225 | 0.001962 | 0.001884 |
| rotz_quat_test.test | RUN | 0.423314 | 1.044815 | 1.443111 | 0.002062 | 0.001764 | 0.002112 |
| zero_vec_test.test | RUN | 0.354459 | 0.911390 | 1.249187 | 0.002090 | 0.002014 | 0.001634 |
| zero_mat_test.test | RUN | 0.434566 | 1.425821 | 1.649022 | 0.001877 | 0.001999 | 0.001797 |
| zero_quat_test.test | RUN | 0.357879 | 0.755740 | 1.121822 | 0.001789 | 0.002053 | 0.002052 |
| identity_mat_test.test | RUN | 0.413471 | 1.054032 | 1.497734 | 0.002088 | 0.001814 | 0.002061 |
| identity_quat_test.test | RUN | 0.340553 | 0.703577 | 1.199915 | 0.002024 | 0.002188 | 0.001895 |
| col_test.test | RUN | 0.661760 | 2.248030 | 3.170671 | 0.001907 | 0.002223 | 0.002078 |
| col_mat_test.test | RUN | 0.441908 | 1.001224 | 1.579683 | 0.002034 | 0.002311 | 0.002188 |
| neg_col_test.test | RUN | 0.489247 | 1.473267 | 2.004816 | 0.001509 | 0.002027 | 0.002066 |
| neg_row_test.test | RUN | 0.509166 | 1.457075 | 2.000418 | 0.002048 | 0.002110 | 0.002078 |
| del_col_test.test | RUN | 0.508295 | 1.592779 | 1.995523 | 0.001955 | 0.002138 | 0.002100 |
| del_row_test.test | RUN | 0.508044 | 1.566765 | 2.026563 | 0.002120 | 0.002178 | 0.002124 |
| del_row_col_test.test | RUN | 0.709754 | 2.993794 | 3.824410 | 0.001980 | 0.002100 | 0.001487 |
| swap_cols_test.test | RUN | 0.848545 | 3.978738 | 4.582048 | 0.002084 | 0.002141 | 0.001948 |
| swap_rows_test.test | RUN | 0.937117 | 4.178219 | 4.501552 | 0.002096 | 0.001862 | 0.001747 |
| diag_test.test | RUN | 0.458817 | 1.055384 | 1.685908 | 0.001881 | 0.002022 | 0.001844 |
| diag_mat_test.test | RUN | 0.439946 | 1.019763 | 1.650956 | 0.002562 | 0.001982 | 0.001713 |
| row_test.test | RUN | 0.685786 | 2.279123 | 3.239389 | 0.001916 | 0.002000 | 0.001955 |
| row_mat_test.test | RUN | 0.460261 | 0.984379 | 1.491247 | 0.002086 | 0.002096 | 0.002060 |
| transpose_test.test | RUN | 0.496516 | 1.538756 | 2.087363 | 0.002155 | 0.002110 | 0.002172 |
| translation_test.test | RUN | 0.409332 | 0.991341 | 1.493295 | 0.001882 | 0.001976 | 0.002147 |
| translation_mat_test.test | RUN | 0.444084 | 1.030405 | 1.627814 | 0.001777 | 0.001944 | 0.001794 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.150904 | 0.285873 | 0.446554 | — | — | — |
| swizzle2_test2.test | RUN | 0.187274 | 0.415097 | 0.623681 | 0.001756 | 0.002098 | 0.001952 |
| swizzle2_test3.test | RUN | 0.189331 | 0.420072 | 0.595157 | 0.001599 | 0.002025 | 0.001734 |
| swizzle2_test4.test | RUN | 0.193408 | 0.423727 | 0.611830 | 0.001713 | 0.002076 | 0.002292 |
| swizzle2_test.test | RUN | 0.581581 | 1.214432 | 2.123620 | 0.002084 | 0.002150 | 0.002166 |
| swizzle3_test2.test | RUN | 0.208540 | 0.451704 | 0.764208 | 0.001961 | 0.002182 | 0.001709 |
| swizzle3_test3.test | RUN | 0.206119 | 0.476946 | 0.720845 | 0.001623 | 0.002203 | 0.001703 |
| swizzle3_test4.test | RUN | 0.208933 | 0.465746 | 0.715081 | 0.001699 | 0.001940 | 0.002130 |
| swizzle3_test.test | RUN | 0.575361 | 1.226971 | 2.111316 | 0.001723 | 0.001967 | 0.002268 |
| swizzle4_test2.test | RUN | 0.351878 | 0.682434 | 1.310728 | 0.001892 | 0.002415 | 0.002248 |
| swizzle4_test3.test | RUN | 0.349788 | 0.663672 | 1.275513 | 0.001838 | 0.002100 | 0.002202 |
| swizzle4_test4.test | RUN | 0.347789 | 0.683239 | 1.253302 | 0.001959 | 0.002002 | 0.002097 |
| swizzle4_test.test | RUN | 0.592362 | 1.363564 | 2.204727 | 0.001882 | 0.002215 | 0.002081 |
| deduce_scalar_test.test | COMPILE | 0.030974 | 0.065704 | 0.106387 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.223473 | 0.511491 | 0.801284 | 0.002112 | 0.002151 | 0.001964 |
| deduce_scalar_mv_test.test | RUN | 0.268936 | 0.601850 | 0.881860 | 0.001844 | 0.002184 | 0.002141 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.024571 | 0.040302 | 0.085023 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.027137 | 0.057872 | 0.094693 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.024219 | 0.056461 | 0.089626 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.027672 | 0.051980 | 0.095053 | — | — | — |
| interop_test.test | RUN | 0.283138 | 0.745077 | 1.345037 | 0.000780 | 0.000972 | 0.001696 |
| transform_test.test | RUN | 0.467908 | 1.071330 | 1.721798 | 0.001356 | 0.001460 | 0.001485 |
| projection_test.test | RUN | 0.333764 | 0.748763 | 1.258066 | 0.001410 | 0.001525 | 0.001526 |
| scalar_traits_test.test | COMPILE | 0.027861 | 0.058282 | 0.096053 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.927× | 0.938×, 0.915× | 0.983× |
| clang | 1.026× | 1.032×, 1.020× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001206s | 0.001189s | 0.001183s | byte equality observed |
| access_q_test.test | 10 | 0.001192s | 0.001189s | 0.001189s | byte equality observed |
| access_v_test.test | 10 | 0.001231s | 0.001189s | 0.001223s | byte equality observed |
| assign_test.test | 10 | 0.001241s | 0.001272s | 0.001252s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001250s | 0.001227s | 0.001208s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001190s | 0.001229s | 0.001237s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001201s | 0.001201s | 0.001301s | byte equality observed |
| col_mat_test.test | 10 | 0.001240s | 0.001236s | 0.001224s | byte equality observed |
| col_test.test | 10 | 0.001230s | 0.001264s | 0.001228s | byte equality observed |
| conjugate_test.test | 10 | 0.001214s | 0.001222s | 0.001229s | byte equality observed |
| convert_to_test.test | 10 | 0.001246s | 0.001210s | 0.001254s | byte equality observed |
| cross_test.test | 10 | 0.001239s | 0.001225s | 0.001236s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001214s | 0.001245s | 0.001249s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001200s | 0.001260s | 0.001265s | byte equality observed |
| del_col_test.test | 10 | 0.001252s | 0.001234s | 0.001224s | byte equality observed |
| del_row_col_test.test | 10 | 0.001292s | 0.001253s | 0.001242s | byte equality observed |
| del_row_test.test | 10 | 0.001223s | 0.001248s | 0.001311s | byte equality observed |
| determinant_test.test | 10 | 0.001257s | 0.001251s | 0.001278s | byte equality observed |
| diag_mat_test.test | 10 | 0.001265s | 0.001225s | 0.001269s | byte equality observed |
| diag_test.test | 10 | 0.001203s | 0.001181s | 0.001287s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001183s | 0.001245s | 0.001207s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001222s | 0.001208s | 0.001191s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001233s | 0.001228s | 0.001203s | byte equality observed |
| div_ms_test.test | 10 | 0.001211s | 0.001214s | 0.001213s | byte equality observed |
| div_qs_test.test | 10 | 0.001228s | 0.001252s | 0.001230s | byte equality observed |
| div_vs_test.test | 10 | 0.001222s | 0.001257s | 0.001271s | byte equality observed |
| dot_qq_test.test | 10 | 0.001244s | 0.001205s | 0.001238s | byte equality observed |
| dot_vv_test.test | 10 | 0.001223s | 0.001214s | 0.001220s | byte equality observed |
| eq_mm_test.test | 10 | 0.001241s | 0.001199s | 0.001231s | byte equality observed |
| eq_qq_test.test | 10 | 0.001224s | 0.001200s | 0.001262s | byte equality observed |
| eq_vv_test.test | 10 | 0.001239s | 0.001249s | 0.001258s | byte equality observed |
| identity_mat_test.test | 10 | 0.001239s | 0.001228s | 0.001267s | byte equality observed |
| identity_quat_test.test | 10 | 0.001243s | 0.001232s | 0.001239s | byte equality observed |
| interop_test.test | 10 | 0.000574s | 0.000552s | 0.001216s | byte equality observed |
| inverse_m_test.test | 10 | 0.001266s | 0.001292s | 0.001288s | byte equality observed |
| inverse_q_test.test | 10 | 0.001281s | 0.001180s | 0.001213s | byte equality observed |
| mag_q_test.test | 10 | 0.001189s | 0.001173s | 0.001215s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001201s | 0.001221s | 0.001238s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001243s | 0.001222s | 0.001246s | byte equality observed |
| mag_v_test.test | 10 | 0.001226s | 0.001229s | 0.001227s | byte equality observed |
| mat_index_test.test | 10 | 0.001231s | 0.001286s | 0.001244s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001259s | 0.001240s | 0.001262s | byte equality observed |
| mat_traits_std_array_test.test | 7 | 0.001190s | 0.001191s | 0.001223s | byte equality observed |
| math_test.test | 7 | 0.001853s | 0.001768s | 0.001592s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001218s | 0.001213s | 0.001217s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001227s | 0.001229s | 0.001281s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001223s | 0.001220s | 0.001230s | byte equality observed |
| minus_m_test.test | 10 | 0.001253s | 0.001206s | 0.001271s | byte equality observed |
| minus_mm_test.test | 10 | 0.001231s | 0.001245s | 0.001222s | byte equality observed |
| minus_q_test.test | 10 | 0.001218s | 0.001214s | 0.001274s | byte equality observed |
| minus_qq_test.test | 10 | 0.001181s | 0.001227s | 0.001266s | byte equality observed |
| minus_v_test.test | 10 | 0.001222s | 0.001238s | 0.001256s | byte equality observed |
| minus_vv_test.test | 10 | 0.001196s | 0.001234s | 0.001233s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001227s | 0.001246s | 0.001248s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001196s | 0.001192s | 0.001262s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001192s | 0.001242s | 0.001236s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001244s | 0.001269s | 0.001212s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001176s | 0.001273s | 0.001209s | byte equality observed |
| mul_mm_test.test | 10 | 0.001256s | 0.001246s | 0.001210s | byte equality observed |
| mul_ms_test.test | 10 | 0.001208s | 0.001248s | 0.001242s | byte equality observed |
| mul_mv_test.test | 10 | 0.001212s | 0.001215s | 0.001256s | byte equality observed |
| mul_qq_test.test | 10 | 0.001216s | 0.001267s | 0.001264s | byte equality observed |
| mul_qs_test.test | 10 | 0.001189s | 0.001235s | 0.001217s | byte equality observed |
| mul_qv_test.test | 10 | 0.001211s | 0.001245s | 0.001294s | byte equality observed |
| mul_sm_test.test | 10 | 0.001225s | 0.001213s | 0.001296s | byte equality observed |
| mul_sv_test.test | 10 | 0.001233s | 0.001255s | 0.001252s | byte equality observed |
| mul_vm_test.test | 10 | 0.001202s | 0.001215s | 0.001288s | byte equality observed |
| mul_vs_test.test | 10 | 0.001235s | 0.001241s | 0.001293s | byte equality observed |
| neg_col_test.test | 10 | 0.001214s | 0.001223s | 0.001263s | byte equality observed |
| neg_row_test.test | 10 | 0.001224s | 0.001198s | 0.001265s | byte equality observed |
| normalize_q_test.test | 10 | 0.001222s | 0.001231s | 0.001242s | byte equality observed |
| normalize_v_test.test | 10 | 0.001262s | 0.001219s | 0.001255s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001206s | 0.001246s | 0.001265s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001228s | 0.001208s | 0.001245s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001255s | 0.001209s | 0.001274s | byte equality observed |
| plus_mm_test.test | 10 | 0.001211s | 0.001194s | 0.001305s | byte equality observed |
| plus_qq_test.test | 10 | 0.001228s | 0.001213s | 0.001375s | byte equality observed |
| plus_vv_test.test | 10 | 0.001252s | 0.001233s | 0.001403s | byte equality observed |
| projection_test.test | 10 | 0.001252s | 0.001265s | 0.001454s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001250s | 0.001245s | 0.001433s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001187s | 0.001187s | 0.001412s | byte equality observed |
| rot_mat_test.test | 1 | 0.047044s | 0.032698s | 0.046154s | byte equality observed |
| rot_quat_test.test | 10 | 0.001135s | 0.001128s | 0.001426s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001163s | 0.001166s | 0.001433s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001206s | 0.001212s | 0.001390s | byte equality observed |
| roty_mat_test.test | 10 | 0.001252s | 0.001309s | 0.001430s | byte equality observed |
| roty_quat_test.test | 10 | 0.001240s | 0.001262s | 0.001390s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001299s | 0.001308s | 0.001481s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001297s | 0.001221s | 0.001438s | byte equality observed |
| row_mat_test.test | 10 | 0.001237s | 0.001284s | 0.001439s | byte equality observed |
| row_test.test | 10 | 0.001248s | 0.001282s | 0.001419s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001247s | 0.001242s | 0.001411s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001272s | 0.001231s | 0.001432s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001208s | 0.001171s | 0.001394s | byte equality observed |
| slerp_test.test | 2 | 0.016707s | 0.013952s | 0.019392s | byte equality observed |
| swap_cols_test.test | 10 | 0.001148s | 0.001117s | 0.001393s | byte equality observed |
| swap_rows_test.test | 10 | 0.001176s | 0.001228s | 0.001412s | byte equality observed |
| swizzle2_test.test | 10 | 0.001277s | 0.001282s | 0.001408s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001286s | 0.001314s | 0.001394s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001328s | 0.001341s | 0.001414s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001330s | 0.001322s | 0.001446s | byte equality observed |
| swizzle3_test.test | 10 | 0.001358s | 0.001426s | 0.001419s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001393s | 0.001423s | 0.001433s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001395s | 0.001389s | 0.001419s | byte equality observed |
| swizzle3_test4.test | 9 | 0.001345s | 0.001434s | 0.001415s | byte equality observed |
| swizzle4_test.test | 10 | 0.001443s | 0.001449s | 0.001426s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001418s | 0.001414s | 0.001467s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001424s | 0.001402s | 0.001431s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001431s | 0.001435s | 0.001442s | byte equality observed |
| to_string_test.test | 10 | 0.001481s | 0.001452s | 0.001448s | byte equality observed |
| transform_test.test | 10 | 0.001438s | 0.001453s | 0.001450s | byte equality observed |
| translation_mat_test.test | 10 | 0.001414s | 0.001434s | 0.001497s | byte equality observed |
| translation_test.test | 10 | 0.001423s | 0.001453s | 0.001409s | byte equality observed |
| transpose_test.test | 10 | 0.001444s | 0.001432s | 0.001465s | byte equality observed |
| vec_index_test.test | 10 | 0.001449s | 0.001443s | 0.001445s | byte equality observed |
| vec_register_test.test | 10 | 0.001403s | 0.001431s | 0.001461s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001450s | 0.001445s | 0.001366s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001427s | 0.001437s | 0.001460s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001443s | 0.001420s | 0.001438s | byte equality observed |
| zero_mat_test.test | 10 | 0.001422s | 0.001428s | 0.001441s | byte equality observed |
| zero_quat_test.test | 10 | 0.001440s | 0.001435s | 0.001445s | byte equality observed |
| zero_vec_test.test | 10 | 0.001421s | 0.001444s | 0.001414s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
