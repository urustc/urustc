# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.343877 | 0.885304 | 1.209895 | 0.002476 | 0.002469 | 0.002618 |
| mat_traits_array_test.test | RUN | 0.274379 | 0.899068 | 0.969331 | 0.001611 | 0.001948 | 0.001536 |
| mat_traits_std_array_test.test | RUN | 0.277768 | 0.703660 | 0.997726 | 0.001797 | 0.001887 | 0.001508 |
| vec_traits_array_test.test | RUN | 0.240875 | 0.694104 | 0.845375 | 0.001880 | 0.001823 | 0.001741 |
| vec_traits_gnuc_test.test | RUN | 0.436679 | 0.879593 | 1.673615 | 0.001874 | 0.001802 | 0.001954 |
| vec_traits_std_array_test.test | RUN | 0.234210 | 0.543355 | 0.846634 | 0.001860 | 0.001792 | 0.001730 |
| quat_traits_array_test.test | RUN | 0.232787 | 0.726555 | 0.766798 | 0.001821 | 0.001768 | 0.002078 |
| quat_traits_std_array_test.test | RUN | 0.229379 | 0.565716 | 0.789996 | 0.001702 | 0.001770 | 0.002031 |
| access_m_test.test | RUN | 0.375761 | 1.357300 | 1.801422 | 0.001816 | 0.002116 | 0.001746 |
| access_m_fail1.test | COMPILE_FAIL | 0.036506 | 0.058383 | 0.132466 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.038583 | 0.057932 | 0.134219 | — | — | — |
| access_q_test.test | RUN | 0.314530 | 0.687474 | 1.009882 | 0.001814 | 0.002186 | 0.001951 |
| access_q_fail.test | COMPILE_FAIL | 0.027669 | 0.050045 | 0.099568 | — | — | — |
| access_v_test.test | RUN | 0.310050 | 0.693377 | 1.087275 | 0.001680 | 0.001897 | 0.001675 |
| access_v_fail1.test | COMPILE_FAIL | 0.024775 | 0.038979 | 0.088832 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.025961 | 0.043677 | 0.086671 | — | — | — |
| assign_test.test | RUN | 0.463827 | 1.105250 | 1.880183 | 0.001850 | 0.002141 | 0.002121 |
| to_string_test.test | RUN | 0.545781 | 1.779605 | 10.134937 | 0.001873 | 0.002074 | 0.002124 |
| cmp_vv_test.test | RUN | 0.382621 | 0.911765 | 1.326651 | 0.001820 | 0.001984 | 0.001846 |
| cross_test.test | RUN | 0.379153 | 0.812818 | 1.356261 | 0.002010 | 0.002212 | 0.001677 |
| div_eq_vs_test.test | RUN | 0.352806 | 0.771556 | 1.233346 | 0.002018 | 0.002056 | 0.001985 |
| div_vs_test.test | RUN | 0.367344 | 0.899071 | 1.387379 | 0.001759 | 0.002070 | 0.001664 |
| dot_vv_test.test | RUN | 0.353444 | 0.822745 | 1.276060 | 0.001872 | 0.002096 | 0.001804 |
| eq_vv_test.test | RUN | 0.389097 | 0.944866 | 1.300530 | 0.001873 | 0.001964 | 0.002052 |
| mag_v_test.test | RUN | 0.353652 | 0.770275 | 1.266308 | 0.001778 | 0.002126 | 0.002090 |
| mag_sqr_v_test.test | RUN | 0.355224 | 0.771611 | 1.274472 | 0.001760 | 0.002202 | 0.001822 |
| minus_v_test.test | RUN | 0.357927 | 0.885484 | 1.311875 | 0.002012 | 0.002095 | 0.001962 |
| minus_eq_vv_test.test | RUN | 0.366145 | 0.869550 | 1.221120 | 0.001916 | 0.002004 | 0.001926 |
| minus_vv_test.test | RUN | 0.370531 | 0.936540 | 1.340884 | 0.002011 | 0.002125 | 0.002140 |
| mul_eq_vs_test.test | RUN | 0.357178 | 0.780691 | 1.190447 | 0.001844 | 0.002109 | 0.001867 |
| mul_vs_test.test | RUN | 0.372140 | 0.927405 | 1.392306 | 0.001790 | 0.002194 | 0.001974 |
| mul_sv_test.test | RUN | 0.371635 | 0.919798 | 1.390943 | 0.001587 | 0.002092 | 0.002112 |
| mul_vm_test.test | RUN | 0.519794 | 1.691428 | 1.909556 | 0.001550 | 0.001963 | 0.001700 |
| normalize_v_test.test | RUN | 0.372911 | 1.135686 | 1.394040 | 0.001746 | 0.001973 | 0.001797 |
| plus_eq_vv_test.test | RUN | 0.352996 | 0.851329 | 1.313242 | 0.002074 | 0.002022 | 0.001861 |
| plus_vv_test.test | RUN | 0.392968 | 0.948504 | 1.297234 | 0.001978 | 0.002146 | 0.001457 |
| scalar_cast_v_test.test | RUN | 0.348063 | 0.716411 | 1.197687 | 0.001718 | 0.002109 | 0.001745 |
| vec_index_test.test | RUN | 0.302902 | 0.711068 | 1.052034 | 0.001909 | 0.001823 | 0.001742 |
| vec_register_test.test | RUN | 0.199122 | 0.634267 | 0.781368 | 0.002118 | 0.001955 | 0.001736 |
| cmp_mm_test.test | RUN | 0.576055 | 2.026759 | 2.593393 | 0.002012 | 0.002129 | 0.002138 |
| determinant_test.test | RUN | 0.400579 | 1.072797 | 1.503400 | 0.002115 | 0.001896 | 0.002166 |
| div_eq_ms_test.test | RUN | 0.429180 | 0.972989 | 1.694954 | 0.002070 | 0.001786 | 0.001905 |
| div_ms_test.test | RUN | 0.491943 | 1.541145 | 1.985302 | 0.002020 | 0.001934 | 0.002044 |
| eq_mm_test.test | RUN | 0.541588 | 1.887339 | 2.394462 | 0.002150 | 0.001849 | 0.001950 |
| minus_m_test.test | RUN | 0.484771 | 1.514176 | 1.933542 | 0.001927 | 0.002134 | 0.001942 |
| minus_eq_mm_test.test | RUN | 0.463305 | 1.385673 | 1.756237 | 0.001821 | 0.001903 | 0.002031 |
| minus_mm_test.test | RUN | 0.511223 | 1.807397 | 2.144869 | 0.001922 | 0.002093 | 0.002010 |
| mul_eq_mm_test.test | RUN | 0.437801 | 1.314456 | 1.650628 | 0.001970 | 0.001936 | 0.002132 |
| mul_eq_ms_test.test | RUN | 0.418893 | 0.966960 | 1.668639 | 0.001996 | 0.002068 | 0.002075 |
| mul_mm_test.test | RUN | 0.589910 | 2.933641 | 2.643889 | 0.001936 | 0.001910 | 0.001959 |
| mul_ms_test.test | RUN | 0.490944 | 1.550466 | 2.109918 | 0.001938 | 0.001982 | 0.002046 |
| mul_sm_test.test | RUN | 0.501534 | 1.541287 | 1.991088 | 0.002020 | 0.002082 | 0.002159 |
| mul_mv_test.test | RUN | 0.509666 | 1.658232 | 2.164542 | 0.001952 | 0.002100 | 0.002077 |
| inverse_m_test.test | RUN | 0.641281 | 2.944993 | 2.787261 | 0.002150 | 0.002189 | 0.002239 |
| plus_eq_mm_test.test | RUN | 0.472406 | 1.392643 | 1.768375 | 0.002087 | 0.002098 | 0.002132 |
| plus_mm_test.test | RUN | 0.514221 | 1.789373 | 2.081488 | 0.002126 | 0.001978 | 0.002067 |
| scalar_cast_m_test.test | RUN | 0.389259 | 0.842141 | 1.369475 | 0.001915 | 0.002117 | 0.001842 |
| mat_index_test.test | RUN | 0.317451 | 0.764273 | 1.170244 | 0.001848 | 0.001966 | 0.002151 |
| cmp_qq_test.test | RUN | 0.348224 | 0.734999 | 1.152829 | 0.002159 | 0.001774 | 0.001852 |
| conjugate_test.test | RUN | 0.347265 | 0.728484 | 1.152296 | 0.001880 | 0.001896 | 0.001902 |
| normalize_q_test.test | RUN | 0.357448 | 0.818840 | 1.216298 | 0.001926 | 0.001829 | 0.002028 |
| div_eq_qs_test.test | RUN | 0.351290 | 0.697004 | 1.150479 | 0.001825 | 0.002222 | 0.002098 |
| div_qs_test.test | RUN | 0.351702 | 0.767171 | 1.214996 | 0.002060 | 0.001801 | 0.001832 |
| dot_qq_test.test | RUN | 0.337730 | 0.716639 | 1.228378 | 0.001832 | 0.002144 | 0.002030 |
| eq_qq_test.test | RUN | 0.356574 | 0.764141 | 1.212555 | 0.001860 | 0.001764 | 0.002052 |
| inverse_q_test.test | RUN | 0.416289 | 1.008464 | 1.476269 | 0.001823 | 0.002162 | 0.001896 |
| mag_q_test.test | RUN | 0.337180 | 0.763645 | 1.196931 | 0.001891 | 0.001856 | 0.001816 |
| mag_sqr_q_test.test | RUN | 0.337588 | 0.755128 | 1.178739 | 0.001940 | 0.002110 | 0.001726 |
| minus_q_test.test | RUN | 0.343365 | 0.726488 | 1.148070 | 0.001768 | 0.001828 | 0.002097 |
| minus_eq_qq_test.test | RUN | 0.343038 | 0.746793 | 1.180522 | 0.001939 | 0.002008 | 0.002051 |
| minus_qq_test.test | RUN | 0.353031 | 0.767035 | 1.223455 | 0.001862 | 0.002123 | 0.001472 |
| mul_eq_qs_test.test | RUN | 0.342395 | 0.716065 | 1.175149 | 0.002113 | 0.001913 | 0.001906 |
| mul_qs_test.test | RUN | 0.347259 | 0.742535 | 1.170468 | 0.001886 | 0.002200 | 0.002016 |
| mul_qv_test.test | RUN | 0.427052 | 1.028094 | 1.549372 | 0.001941 | 0.002179 | 0.002082 |
| mul_qq_test.test | RUN | 0.421007 | 1.043345 | 1.504004 | 0.001742 | 0.001966 | 0.001651 |
| mul_eq_qq_test.test | RUN | 0.414734 | 1.055388 | 1.473672 | 0.002078 | 0.002008 | 0.001868 |
| plus_eq_qq_test.test | RUN | 0.353428 | 0.730724 | 1.172405 | 0.001650 | 0.001994 | 0.001878 |
| plus_qq_test.test | RUN | 0.349655 | 0.757469 | 1.196023 | 0.001831 | 0.002145 | 0.002046 |
| scalar_cast_q_test.test | RUN | 0.345651 | 0.703518 | 1.180163 | 0.001749 | 0.002209 | 0.002206 |
| slerp_test.test | RUN | 0.372377 | 1.426187 | 1.431170 | 0.024004 | 0.020209 | 0.021123 |
| convert_to_test.test | RUN | 0.502269 | 1.325177 | 2.105070 | 0.002012 | 0.002220 | 0.002082 |
| rot_mat_test.test | RUN | 0.757482 | 5.818932 | 6.018565 | 0.070394 | 0.053684 | 0.050418 |
| rot_quat_test.test | RUN | 0.426875 | 1.180844 | 1.518553 | 0.002024 | 0.002190 | 0.002118 |
| rotx_mat_test.test | RUN | 0.453978 | 1.569363 | 1.982528 | 0.001570 | 0.002144 | 0.001865 |
| rotx_quat_test.test | RUN | 0.414340 | 1.041471 | 1.466443 | 0.001951 | 0.002222 | 0.002176 |
| roty_mat_test.test | RUN | 0.461273 | 1.556442 | 1.838570 | 0.002068 | 0.002158 | 0.001870 |
| roty_quat_test.test | RUN | 0.425053 | 1.016320 | 1.470693 | 0.002016 | 0.002254 | 0.002090 |
| rotz_mat_test.test | RUN | 0.481252 | 1.797296 | 2.041410 | 0.001940 | 0.001737 | 0.002114 |
| rotz_quat_test.test | RUN | 0.422161 | 1.015839 | 1.317637 | 0.001986 | 0.001984 | 0.001916 |
| zero_vec_test.test | RUN | 0.355363 | 0.880883 | 1.189296 | 0.001864 | 0.001901 | 0.001955 |
| zero_mat_test.test | RUN | 0.440636 | 1.452017 | 1.752765 | 0.001808 | 0.001871 | 0.001817 |
| zero_quat_test.test | RUN | 0.346025 | 0.769115 | 1.110420 | 0.001818 | 0.001786 | 0.001936 |
| identity_mat_test.test | RUN | 0.403889 | 1.057634 | 1.512363 | 0.001884 | 0.001837 | 0.002049 |
| identity_quat_test.test | RUN | 0.345797 | 0.726753 | 1.142746 | 0.001945 | 0.002186 | 0.002099 |
| col_test.test | RUN | 0.644730 | 2.259890 | 3.189724 | 0.001724 | 0.002040 | 0.002025 |
| col_mat_test.test | RUN | 0.434713 | 1.012063 | 1.583726 | 0.002012 | 0.002100 | 0.002144 |
| neg_col_test.test | RUN | 0.475029 | 1.426373 | 2.004276 | 0.001980 | 0.002073 | 0.002158 |
| neg_row_test.test | RUN | 0.484955 | 1.439387 | 2.047585 | 0.002080 | 0.002094 | 0.002038 |
| del_col_test.test | RUN | 0.499571 | 1.579662 | 1.997309 | 0.002090 | 0.001944 | 0.002110 |
| del_row_test.test | RUN | 0.508629 | 1.539553 | 2.036695 | 0.001985 | 0.002164 | 0.002116 |
| del_row_col_test.test | RUN | 0.696335 | 3.016228 | 3.833914 | 0.002033 | 0.002217 | 0.001806 |
| swap_cols_test.test | RUN | 0.866100 | 3.919653 | 4.710909 | 0.001802 | 0.002241 | 0.001946 |
| swap_rows_test.test | RUN | 0.927226 | 4.125102 | 4.596661 | 0.002187 | 0.002134 | 0.002094 |
| diag_test.test | RUN | 0.434948 | 1.078022 | 1.671781 | 0.001939 | 0.002136 | 0.002020 |
| diag_mat_test.test | RUN | 0.442592 | 1.075382 | 1.679758 | 0.001957 | 0.002172 | 0.002058 |
| row_test.test | RUN | 0.645113 | 2.260693 | 3.206414 | 0.001820 | 0.002034 | 0.002188 |
| row_mat_test.test | RUN | 0.439736 | 0.985363 | 1.474737 | 0.001956 | 0.001947 | 0.002108 |
| transpose_test.test | RUN | 0.524303 | 1.538705 | 2.079721 | 0.001722 | 0.001886 | 0.002072 |
| translation_test.test | RUN | 0.426065 | 0.998305 | 1.506225 | 0.001854 | 0.002098 | 0.001727 |
| translation_mat_test.test | RUN | 0.438144 | 1.014061 | 1.655444 | 0.001751 | 0.002006 | 0.001806 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.152539 | 0.285445 | 0.453911 | — | — | — |
| swizzle2_test2.test | RUN | 0.190680 | 0.406464 | 0.629224 | 0.001804 | 0.002130 | 0.001504 |
| swizzle2_test3.test | RUN | 0.185449 | 0.405617 | 0.615532 | 0.001784 | 0.001705 | 0.001768 |
| swizzle2_test4.test | RUN | 0.185988 | 0.415135 | 0.628895 | 0.001821 | 0.002162 | 0.002046 |
| swizzle2_test.test | RUN | 0.598536 | 1.189918 | 2.171472 | 0.002032 | 0.002268 | 0.002093 |
| swizzle3_test2.test | RUN | 0.212884 | 0.458050 | 0.752894 | 0.001849 | 0.001883 | 0.001931 |
| swizzle3_test3.test | RUN | 0.208117 | 0.448881 | 0.705714 | 0.001840 | 0.002076 | 0.001691 |
| swizzle3_test4.test | RUN | 0.212759 | 0.437150 | 0.719489 | 0.001654 | 0.002060 | 0.002069 |
| swizzle3_test.test | RUN | 0.575218 | 1.193416 | 2.208734 | 0.001838 | 0.002133 | 0.002108 |
| swizzle4_test2.test | RUN | 0.358352 | 0.667355 | 1.306329 | 0.001804 | 0.002122 | 0.002033 |
| swizzle4_test3.test | RUN | 0.356043 | 0.690281 | 1.276857 | 0.001728 | 0.001787 | 0.002088 |
| swizzle4_test4.test | RUN | 0.367167 | 0.654091 | 1.208720 | 0.001944 | 0.001879 | 0.002079 |
| swizzle4_test.test | RUN | 0.596257 | 1.339657 | 2.262513 | 0.001880 | 0.001903 | 0.001950 |
| deduce_scalar_test.test | COMPILE | 0.030938 | 0.061425 | 0.108618 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.229269 | 0.493197 | 0.778037 | 0.001954 | 0.002060 | 0.001708 |
| deduce_scalar_mv_test.test | RUN | 0.272792 | 0.569836 | 0.990011 | 0.001864 | 0.001928 | 0.001964 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.026029 | 0.041940 | 0.066582 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.025160 | 0.057211 | 0.083155 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.025139 | 0.056549 | 0.082634 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.025841 | 0.058425 | 0.082846 | — | — | — |
| interop_test.test | RUN | 0.285594 | 0.718234 | 1.421375 | 0.000916 | 0.000938 | 0.002106 |
| transform_test.test | RUN | 0.477846 | 0.915918 | 1.817450 | 0.001437 | 0.001347 | 0.001421 |
| projection_test.test | RUN | 0.364087 | 0.805851 | 1.045228 | 0.001531 | 0.001389 | 0.001429 |
| scalar_traits_test.test | COMPILE | 0.028509 | 0.058184 | 0.097425 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.929× | 0.921×, 0.938× | 1.022× |
| clang | 1.014× | 1.008×, 1.019× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001222s | 0.001202s | 0.001231s | byte equality observed |
| access_q_test.test | 10 | 0.001200s | 0.001249s | 0.001248s | byte equality observed |
| access_v_test.test | 10 | 0.001214s | 0.001280s | 0.001211s | byte equality observed |
| assign_test.test | 10 | 0.001239s | 0.001211s | 0.001235s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001227s | 0.001197s | 0.001197s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001248s | 0.001149s | 0.001277s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001223s | 0.001174s | 0.001241s | byte equality observed |
| col_mat_test.test | 10 | 0.001177s | 0.001176s | 0.001164s | byte equality observed |
| col_test.test | 10 | 0.001210s | 0.001239s | 0.001214s | byte equality observed |
| conjugate_test.test | 10 | 0.001207s | 0.001220s | 0.001212s | byte equality observed |
| convert_to_test.test | 10 | 0.001223s | 0.001225s | 0.001204s | byte equality observed |
| cross_test.test | 10 | 0.001231s | 0.001211s | 0.001184s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001232s | 0.001213s | 0.001231s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001249s | 0.001208s | 0.001225s | byte equality observed |
| del_col_test.test | 10 | 0.001237s | 0.001206s | 0.001232s | byte equality observed |
| del_row_col_test.test | 10 | 0.001279s | 0.001268s | 0.001243s | byte equality observed |
| del_row_test.test | 10 | 0.001248s | 0.001185s | 0.001251s | byte equality observed |
| determinant_test.test | 10 | 0.001243s | 0.001227s | 0.001231s | byte equality observed |
| diag_mat_test.test | 10 | 0.001193s | 0.001211s | 0.001207s | byte equality observed |
| diag_test.test | 10 | 0.001201s | 0.001231s | 0.001191s | byte equality observed |
| div_eq_ms_test.test | 8 | 0.001214s | 0.001250s | 0.001215s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001235s | 0.001252s | 0.001249s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001204s | 0.001262s | 0.001268s | byte equality observed |
| div_ms_test.test | 10 | 0.001243s | 0.001249s | 0.001244s | byte equality observed |
| div_qs_test.test | 10 | 0.001190s | 0.001235s | 0.001261s | byte equality observed |
| div_vs_test.test | 10 | 0.001246s | 0.001230s | 0.001222s | byte equality observed |
| dot_qq_test.test | 10 | 0.001255s | 0.001208s | 0.001195s | byte equality observed |
| dot_vv_test.test | 10 | 0.001235s | 0.001200s | 0.001262s | byte equality observed |
| eq_mm_test.test | 10 | 0.001226s | 0.001262s | 0.001246s | byte equality observed |
| eq_qq_test.test | 10 | 0.001198s | 0.001197s | 0.001190s | byte equality observed |
| eq_vv_test.test | 10 | 0.001196s | 0.001287s | 0.001201s | byte equality observed |
| identity_mat_test.test | 9 | 0.001218s | 0.001202s | 0.001262s | byte equality observed |
| identity_quat_test.test | 10 | 0.001238s | 0.001212s | 0.001204s | byte equality observed |
| interop_test.test | 10 | 0.000588s | 0.000587s | 0.001203s | byte equality observed |
| inverse_m_test.test | 10 | 0.001291s | 0.001285s | 0.001257s | byte equality observed |
| inverse_q_test.test | 10 | 0.001201s | 0.001193s | 0.001221s | byte equality observed |
| mag_q_test.test | 10 | 0.001218s | 0.001199s | 0.001180s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001224s | 0.001222s | 0.001201s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001215s | 0.001218s | 0.001240s | byte equality observed |
| mag_v_test.test | 10 | 0.001209s | 0.001214s | 0.001237s | byte equality observed |
| mat_index_test.test | 10 | 0.001256s | 0.001286s | 0.001178s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001214s | 0.001217s | 0.001216s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001185s | 0.001191s | 0.001195s | byte equality observed |
| math_test.test | 9 | 0.001831s | 0.001762s | 0.001604s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001210s | 0.001178s | 0.001186s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001218s | 0.001223s | 0.001190s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001258s | 0.001206s | 0.001223s | byte equality observed |
| minus_m_test.test | 10 | 0.001227s | 0.001212s | 0.001220s | byte equality observed |
| minus_mm_test.test | 10 | 0.001252s | 0.001175s | 0.001193s | byte equality observed |
| minus_q_test.test | 10 | 0.001180s | 0.001220s | 0.001205s | byte equality observed |
| minus_qq_test.test | 10 | 0.001208s | 0.001216s | 0.001262s | byte equality observed |
| minus_v_test.test | 10 | 0.001231s | 0.001183s | 0.001260s | byte equality observed |
| minus_vv_test.test | 10 | 0.001210s | 0.001223s | 0.001185s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001240s | 0.001227s | 0.001255s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001220s | 0.001198s | 0.001256s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001258s | 0.001243s | 0.001201s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001200s | 0.001206s | 0.001211s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001201s | 0.001269s | 0.001213s | byte equality observed |
| mul_mm_test.test | 10 | 0.001225s | 0.001202s | 0.001265s | byte equality observed |
| mul_ms_test.test | 10 | 0.001243s | 0.001222s | 0.001203s | byte equality observed |
| mul_mv_test.test | 10 | 0.001226s | 0.001218s | 0.001210s | byte equality observed |
| mul_qq_test.test | 10 | 0.001212s | 0.001243s | 0.001272s | byte equality observed |
| mul_qs_test.test | 10 | 0.001241s | 0.001230s | 0.001208s | byte equality observed |
| mul_qv_test.test | 10 | 0.001298s | 0.001239s | 0.001199s | byte equality observed |
| mul_sm_test.test | 10 | 0.001212s | 0.001239s | 0.001193s | byte equality observed |
| mul_sv_test.test | 10 | 0.001191s | 0.001218s | 0.001227s | byte equality observed |
| mul_vm_test.test | 10 | 0.001221s | 0.001264s | 0.001267s | byte equality observed |
| mul_vs_test.test | 10 | 0.001214s | 0.001234s | 0.001242s | byte equality observed |
| neg_col_test.test | 10 | 0.001247s | 0.001235s | 0.001217s | byte equality observed |
| neg_row_test.test | 10 | 0.001202s | 0.001247s | 0.001283s | byte equality observed |
| normalize_q_test.test | 10 | 0.001239s | 0.001225s | 0.001287s | byte equality observed |
| normalize_v_test.test | 10 | 0.001212s | 0.001289s | 0.001235s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001224s | 0.001225s | 0.001275s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001232s | 0.001262s | 0.001208s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001216s | 0.001183s | 0.001264s | byte equality observed |
| plus_mm_test.test | 10 | 0.001221s | 0.001186s | 0.001275s | byte equality observed |
| plus_qq_test.test | 10 | 0.001215s | 0.001229s | 0.001266s | byte equality observed |
| plus_vv_test.test | 10 | 0.001236s | 0.001194s | 0.001260s | byte equality observed |
| projection_test.test | 10 | 0.001238s | 0.001225s | 0.001325s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001226s | 0.001212s | 0.001387s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001163s | 0.001146s | 0.001399s | byte equality observed |
| rot_mat_test.test | 1 | 0.045393s | 0.033263s | 0.045717s | byte equality observed |
| rot_quat_test.test | 10 | 0.001130s | 0.001116s | 0.001395s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001150s | 0.001213s | 0.001402s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001191s | 0.001195s | 0.001399s | byte equality observed |
| roty_mat_test.test | 10 | 0.001253s | 0.001211s | 0.001426s | byte equality observed |
| roty_quat_test.test | 10 | 0.001261s | 0.001311s | 0.001423s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001230s | 0.001273s | 0.001446s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001201s | 0.001237s | 0.001443s | byte equality observed |
| row_mat_test.test | 10 | 0.001204s | 0.001220s | 0.001440s | byte equality observed |
| row_test.test | 10 | 0.001242s | 0.001230s | 0.001427s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001259s | 0.001201s | 0.001430s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001239s | 0.001208s | 0.001382s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001176s | 0.001163s | 0.001374s | byte equality observed |
| slerp_test.test | 2 | 0.016620s | 0.014186s | 0.019845s | byte equality observed |
| swap_cols_test.test | 10 | 0.001114s | 0.001120s | 0.001379s | byte equality observed |
| swap_rows_test.test | 10 | 0.001164s | 0.001205s | 0.001376s | byte equality observed |
| swizzle2_test.test | 10 | 0.001263s | 0.001215s | 0.001397s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001244s | 0.001248s | 0.001412s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001296s | 0.001301s | 0.001434s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001399s | 0.001339s | 0.001433s | byte equality observed |
| swizzle3_test.test | 10 | 0.001371s | 0.001288s | 0.001429s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001424s | 0.001325s | 0.001415s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001410s | 0.001313s | 0.001424s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001420s | 0.001398s | 0.001404s | byte equality observed |
| swizzle4_test.test | 10 | 0.001465s | 0.001353s | 0.001436s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001452s | 0.001410s | 0.001440s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001472s | 0.001405s | 0.001427s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001478s | 0.001452s | 0.001436s | byte equality observed |
| to_string_test.test | 10 | 0.001507s | 0.001495s | 0.001486s | byte equality observed |
| transform_test.test | 10 | 0.001485s | 0.001437s | 0.001488s | byte equality observed |
| translation_mat_test.test | 10 | 0.001405s | 0.001428s | 0.001435s | byte equality observed |
| translation_test.test | 10 | 0.001429s | 0.001460s | 0.001443s | byte equality observed |
| transpose_test.test | 10 | 0.001450s | 0.001418s | 0.001443s | byte equality observed |
| vec_index_test.test | 10 | 0.001459s | 0.001424s | 0.001468s | byte equality observed |
| vec_register_test.test | 10 | 0.001448s | 0.001388s | 0.001451s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001422s | 0.001467s | 0.001449s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001461s | 0.001435s | 0.001424s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001405s | 0.001431s | 0.001430s | byte equality observed |
| zero_mat_test.test | 10 | 0.001427s | 0.001456s | 0.001471s | byte equality observed |
| zero_quat_test.test | 10 | 0.001448s | 0.001424s | 0.001429s | byte equality observed |
| zero_vec_test.test | 10 | 0.001454s | 0.001435s | 0.001448s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
