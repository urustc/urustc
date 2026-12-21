# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.347343 | 0.875077 | 1.239536 | 0.002549 | 0.002395 | 0.002704 |
| mat_traits_array_test.test | RUN | 0.281020 | 0.895749 | 0.979381 | 0.001834 | 0.001720 | 0.001502 |
| mat_traits_std_array_test.test | RUN | 0.280886 | 0.714302 | 0.961675 | 0.001494 | 0.001834 | 0.001815 |
| vec_traits_array_test.test | RUN | 0.237266 | 0.694434 | 0.845705 | 0.001846 | 0.001804 | 0.001892 |
| vec_traits_gnuc_test.test | RUN | 0.452005 | 0.887857 | 1.694605 | 0.001764 | 0.001782 | 0.002013 |
| vec_traits_std_array_test.test | RUN | 0.239607 | 0.540634 | 0.843336 | 0.001765 | 0.001874 | 0.001918 |
| quat_traits_array_test.test | RUN | 0.236163 | 0.735248 | 0.786385 | 0.001774 | 0.001766 | 0.001898 |
| quat_traits_std_array_test.test | RUN | 0.234285 | 0.552505 | 0.781701 | 0.001874 | 0.001752 | 0.002021 |
| access_m_test.test | RUN | 0.377010 | 1.363679 | 1.795941 | 0.001772 | 0.002172 | 0.001789 |
| access_m_fail1.test | COMPILE_FAIL | 0.033829 | 0.060399 | 0.111945 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.036414 | 0.064443 | 0.133021 | — | — | — |
| access_q_test.test | RUN | 0.313098 | 0.674950 | 1.067298 | 0.002071 | 0.001866 | 0.001796 |
| access_q_fail.test | COMPILE_FAIL | 0.028237 | 0.045123 | 0.097652 | — | — | — |
| access_v_test.test | RUN | 0.316648 | 0.721099 | 1.074718 | 0.001769 | 0.002075 | 0.002106 |
| access_v_fail1.test | COMPILE_FAIL | 0.025205 | 0.044182 | 0.088172 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.023731 | 0.045198 | 0.084885 | — | — | — |
| assign_test.test | RUN | 0.467498 | 1.121927 | 1.946361 | 0.001826 | 0.002152 | 0.001703 |
| to_string_test.test | RUN | 0.558990 | 1.781524 | 10.143678 | 0.001838 | 0.002086 | 0.002073 |
| cmp_vv_test.test | RUN | 0.393232 | 0.947019 | 1.348106 | 0.001843 | 0.001880 | 0.001904 |
| cross_test.test | RUN | 0.392254 | 0.862211 | 1.298982 | 0.001912 | 0.002225 | 0.002302 |
| div_eq_vs_test.test | RUN | 0.363745 | 0.784179 | 1.297725 | 0.001919 | 0.002055 | 0.001986 |
| div_vs_test.test | RUN | 0.371654 | 0.956964 | 1.379185 | 0.001776 | 0.002286 | 0.002108 |
| dot_vv_test.test | RUN | 0.368778 | 0.834793 | 1.189810 | 0.001687 | 0.002008 | 0.001890 |
| eq_vv_test.test | RUN | 0.399153 | 0.959427 | 1.387571 | 0.001644 | 0.002100 | 0.001921 |
| mag_v_test.test | RUN | 0.356055 | 0.803073 | 1.263715 | 0.001957 | 0.002150 | 0.001767 |
| mag_sqr_v_test.test | RUN | 0.355637 | 0.761459 | 1.154247 | 0.001780 | 0.002124 | 0.001762 |
| minus_v_test.test | RUN | 0.364487 | 0.897030 | 1.354268 | 0.001720 | 0.002142 | 0.001588 |
| minus_eq_vv_test.test | RUN | 0.361694 | 0.888574 | 1.326540 | 0.001699 | 0.002030 | 0.001896 |
| minus_vv_test.test | RUN | 0.373224 | 0.920633 | 1.252985 | 0.001791 | 0.001958 | 0.001822 |
| mul_eq_vs_test.test | RUN | 0.355239 | 0.772493 | 1.306798 | 0.001802 | 0.002097 | 0.001561 |
| mul_vs_test.test | RUN | 0.373004 | 0.939569 | 1.285817 | 0.001986 | 0.002196 | 0.001690 |
| mul_sv_test.test | RUN | 0.372585 | 0.931064 | 1.395813 | 0.001851 | 0.002112 | 0.002224 |
| mul_vm_test.test | RUN | 0.511108 | 1.689184 | 2.038098 | 0.001844 | 0.002028 | 0.002080 |
| normalize_v_test.test | RUN | 0.381833 | 1.169102 | 1.277932 | 0.001855 | 0.001908 | 0.002092 |
| plus_eq_vv_test.test | RUN | 0.360244 | 0.875390 | 1.333251 | 0.001757 | 0.001921 | 0.002149 |
| plus_vv_test.test | RUN | 0.384460 | 0.949516 | 1.349987 | 0.001770 | 0.002175 | 0.001759 |
| scalar_cast_v_test.test | RUN | 0.353216 | 0.704330 | 1.215928 | 0.001943 | 0.001932 | 0.001778 |
| vec_index_test.test | RUN | 0.306952 | 0.713961 | 1.006379 | 0.001772 | 0.001980 | 0.001548 |
| vec_register_test.test | RUN | 0.204243 | 0.636098 | 0.763516 | 0.002138 | 0.002177 | 0.001810 |
| cmp_mm_test.test | RUN | 0.626753 | 2.066337 | 2.657654 | 0.002082 | 0.002021 | 0.002016 |
| determinant_test.test | RUN | 0.417435 | 1.047440 | 1.487909 | 0.002105 | 0.002142 | 0.002020 |
| div_eq_ms_test.test | RUN | 0.420066 | 0.987402 | 1.679542 | 0.001819 | 0.001738 | 0.001868 |
| div_ms_test.test | RUN | 0.491697 | 1.556680 | 2.028134 | 0.001977 | 0.001860 | 0.002128 |
| eq_mm_test.test | RUN | 0.604233 | 1.785314 | 2.420860 | 0.001868 | 0.002008 | 0.001595 |
| minus_m_test.test | RUN | 0.486416 | 1.395428 | 1.930668 | 0.001803 | 0.002053 | 0.002076 |
| minus_eq_mm_test.test | RUN | 0.462213 | 1.398439 | 1.820453 | 0.001715 | 0.002238 | 0.001769 |
| minus_mm_test.test | RUN | 0.512110 | 1.796330 | 2.088596 | 0.002023 | 0.002186 | 0.002070 |
| mul_eq_mm_test.test | RUN | 0.423333 | 1.339302 | 1.617255 | 0.001484 | 0.001861 | 0.002061 |
| mul_eq_ms_test.test | RUN | 0.426198 | 0.958999 | 1.699652 | 0.001995 | 0.002164 | 0.002038 |
| mul_mm_test.test | RUN | 0.620747 | 2.934152 | 2.633104 | 0.002056 | 0.002120 | 0.001827 |
| mul_ms_test.test | RUN | 0.502563 | 1.561940 | 2.093404 | 0.002096 | 0.002030 | 0.001973 |
| mul_sm_test.test | RUN | 0.495251 | 1.549654 | 2.101217 | 0.001962 | 0.001980 | 0.002105 |
| mul_mv_test.test | RUN | 0.534316 | 1.686623 | 2.107482 | 0.001837 | 0.001908 | 0.002118 |
| inverse_m_test.test | RUN | 0.678717 | 2.983370 | 2.793909 | 0.002123 | 0.001848 | 0.001826 |
| plus_eq_mm_test.test | RUN | 0.455959 | 1.415977 | 1.805108 | 0.001904 | 0.001891 | 0.002016 |
| plus_mm_test.test | RUN | 0.514337 | 1.826325 | 2.155182 | 0.001854 | 0.002079 | 0.001917 |
| scalar_cast_m_test.test | RUN | 0.412010 | 0.853780 | 1.351296 | 0.001726 | 0.002008 | 0.001792 |
| mat_index_test.test | RUN | 0.318130 | 0.768255 | 1.208094 | 0.001997 | 0.002078 | 0.002072 |
| cmp_qq_test.test | RUN | 0.349061 | 0.731185 | 1.117646 | 0.002078 | 0.001827 | 0.001992 |
| conjugate_test.test | RUN | 0.343907 | 0.727204 | 1.171540 | 0.002028 | 0.002234 | 0.001852 |
| normalize_q_test.test | RUN | 0.358908 | 0.829308 | 1.224852 | 0.001771 | 0.001893 | 0.001755 |
| div_eq_qs_test.test | RUN | 0.343719 | 0.729202 | 1.185364 | 0.001803 | 0.001838 | 0.001963 |
| div_qs_test.test | RUN | 0.348821 | 0.741186 | 1.189309 | 0.002116 | 0.001779 | 0.002110 |
| dot_qq_test.test | RUN | 0.350918 | 0.724158 | 1.217587 | 0.001821 | 0.002219 | 0.001983 |
| eq_qq_test.test | RUN | 0.357119 | 0.763895 | 1.195030 | 0.001858 | 0.002204 | 0.001925 |
| inverse_q_test.test | RUN | 0.421096 | 1.000144 | 1.526241 | 0.001817 | 0.001967 | 0.002084 |
| mag_q_test.test | RUN | 0.347753 | 0.735603 | 1.144781 | 0.002108 | 0.001906 | 0.002104 |
| mag_sqr_q_test.test | RUN | 0.349562 | 0.746543 | 1.173984 | 0.001933 | 0.002062 | 0.002032 |
| minus_q_test.test | RUN | 0.351849 | 0.775738 | 1.207964 | 0.001841 | 0.001902 | 0.002056 |
| minus_eq_qq_test.test | RUN | 0.357090 | 0.742727 | 1.169348 | 0.001812 | 0.001739 | 0.002069 |
| minus_qq_test.test | RUN | 0.351724 | 0.766798 | 1.155824 | 0.002042 | 0.001940 | 0.001640 |
| mul_eq_qs_test.test | RUN | 0.345362 | 0.706413 | 1.200504 | 0.001780 | 0.002214 | 0.002058 |
| mul_qs_test.test | RUN | 0.336646 | 0.754216 | 1.234311 | 0.002074 | 0.002160 | 0.002082 |
| mul_qv_test.test | RUN | 0.442127 | 1.031940 | 1.574396 | 0.002024 | 0.001910 | 0.002056 |
| mul_qq_test.test | RUN | 0.406356 | 1.057388 | 1.521054 | 0.002012 | 0.001924 | 0.001885 |
| mul_eq_qq_test.test | RUN | 0.417308 | 1.045639 | 1.454440 | 0.001717 | 0.001996 | 0.001886 |
| plus_eq_qq_test.test | RUN | 0.344820 | 0.774087 | 1.213426 | 0.001966 | 0.002077 | 0.002095 |
| plus_qq_test.test | RUN | 0.353706 | 0.774256 | 1.202903 | 0.001966 | 0.002086 | 0.001921 |
| scalar_cast_q_test.test | RUN | 0.353312 | 0.708567 | 1.172907 | 0.002094 | 0.002034 | 0.001842 |
| slerp_test.test | RUN | 0.383311 | 1.456866 | 1.403060 | 0.024838 | 0.020521 | 0.021034 |
| convert_to_test.test | RUN | 0.515873 | 1.322175 | 2.133338 | 0.001876 | 0.002094 | 0.002194 |
| rot_mat_test.test | RUN | 0.864027 | 5.859196 | 6.188540 | 0.070247 | 0.054660 | 0.050277 |
| rot_quat_test.test | RUN | 0.418132 | 1.245439 | 1.519961 | 0.002058 | 0.002216 | 0.002038 |
| rotx_mat_test.test | RUN | 0.437304 | 1.615667 | 1.925448 | 0.001828 | 0.002052 | 0.002014 |
| rotx_quat_test.test | RUN | 0.426771 | 1.033170 | 1.384260 | 0.002114 | 0.002110 | 0.002033 |
| roty_mat_test.test | RUN | 0.461556 | 1.604447 | 1.908554 | 0.002120 | 0.002289 | 0.002011 |
| roty_quat_test.test | RUN | 0.425136 | 1.041435 | 1.431054 | 0.001998 | 0.002040 | 0.002144 |
| rotz_mat_test.test | RUN | 0.474874 | 1.796311 | 1.809165 | 0.001816 | 0.001958 | 0.001932 |
| rotz_quat_test.test | RUN | 0.439299 | 1.065993 | 1.430638 | 0.002052 | 0.002154 | 0.001778 |
| zero_vec_test.test | RUN | 0.382678 | 0.900374 | 1.298619 | 0.002088 | 0.001791 | 0.001910 |
| zero_mat_test.test | RUN | 0.453508 | 1.475356 | 1.621470 | 0.001766 | 0.002226 | 0.002134 |
| zero_quat_test.test | RUN | 0.356705 | 0.780270 | 1.186906 | 0.002148 | 0.002072 | 0.002028 |
| identity_mat_test.test | RUN | 0.429852 | 1.087053 | 1.518979 | 0.001954 | 0.002246 | 0.002130 |
| identity_quat_test.test | RUN | 0.360046 | 0.727034 | 1.149898 | 0.002072 | 0.002278 | 0.001958 |
| col_test.test | RUN | 0.655193 | 2.347182 | 3.252050 | 0.001965 | 0.002068 | 0.002114 |
| col_mat_test.test | RUN | 0.438460 | 1.050358 | 1.502201 | 0.001757 | 0.002332 | 0.002124 |
| neg_col_test.test | RUN | 0.496376 | 1.522076 | 2.017805 | 0.001938 | 0.002119 | 0.002082 |
| neg_row_test.test | RUN | 0.498446 | 1.501441 | 2.031777 | 0.001851 | 0.002217 | 0.001944 |
| del_col_test.test | RUN | 0.510150 | 1.652941 | 2.030714 | 0.002082 | 0.002232 | 0.002044 |
| del_row_test.test | RUN | 0.507850 | 1.612737 | 2.048992 | 0.001970 | 0.002328 | 0.002050 |
| del_row_col_test.test | RUN | 0.717745 | 3.063282 | 3.852733 | 0.002013 | 0.002154 | 0.002002 |
| swap_cols_test.test | RUN | 0.883323 | 4.144678 | 4.627769 | 0.002026 | 0.002155 | 0.002093 |
| swap_rows_test.test | RUN | 0.899110 | 4.289560 | 4.546929 | 0.001861 | 0.002047 | 0.002031 |
| diag_test.test | RUN | 0.436405 | 1.071495 | 1.796695 | 0.002101 | 0.002039 | 0.001812 |
| diag_mat_test.test | RUN | 0.465412 | 1.074024 | 1.502300 | 0.002038 | 0.002004 | 0.002016 |
| row_test.test | RUN | 0.670108 | 2.297759 | 3.210394 | 0.001929 | 0.002312 | 0.002045 |
| row_mat_test.test | RUN | 0.445117 | 0.999730 | 1.508290 | 0.002210 | 0.001911 | 0.002064 |
| transpose_test.test | RUN | 0.516249 | 1.598178 | 2.072560 | 0.002000 | 0.002010 | 0.002098 |
| translation_test.test | RUN | 0.400629 | 1.001093 | 1.526179 | 0.002124 | 0.001989 | 0.001762 |
| translation_mat_test.test | RUN | 0.453673 | 1.024502 | 1.629387 | 0.001647 | 0.001724 | 0.001698 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.156275 | 0.304810 | 0.512590 | — | — | — |
| swizzle2_test2.test | RUN | 0.196604 | 0.422494 | 0.604537 | 0.002219 | 0.001820 | 0.002091 |
| swizzle2_test3.test | RUN | 0.188905 | 0.432019 | 0.596693 | 0.001874 | 0.002004 | 0.001816 |
| swizzle2_test4.test | RUN | 0.193611 | 0.422458 | 0.674867 | 0.001830 | 0.001834 | 0.002202 |
| swizzle2_test.test | RUN | 0.590415 | 1.196347 | 2.140055 | 0.002027 | 0.001964 | 0.002134 |
| swizzle3_test2.test | RUN | 0.212981 | 0.462851 | 0.738375 | 0.001822 | 0.001878 | 0.001716 |
| swizzle3_test3.test | RUN | 0.216509 | 0.463163 | 0.721620 | 0.001780 | 0.002204 | 0.001706 |
| swizzle3_test4.test | RUN | 0.216640 | 0.451578 | 0.738608 | 0.001695 | 0.002148 | 0.002282 |
| swizzle3_test.test | RUN | 0.596746 | 1.248356 | 2.208533 | 0.001746 | 0.001639 | 0.001780 |
| swizzle4_test2.test | RUN | 0.361352 | 0.664147 | 1.304500 | 0.001876 | 0.002120 | 0.002102 |
| swizzle4_test3.test | RUN | 0.361068 | 0.680029 | 1.260036 | 0.001712 | 0.001978 | 0.002105 |
| swizzle4_test4.test | RUN | 0.373486 | 0.701469 | 1.305534 | 0.002069 | 0.001893 | 0.002080 |
| swizzle4_test.test | RUN | 0.629123 | 1.342990 | 2.131353 | 0.002006 | 0.002202 | 0.002068 |
| deduce_scalar_test.test | COMPILE | 0.030683 | 0.064214 | 0.110633 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.231298 | 0.516085 | 0.807188 | 0.001898 | 0.001863 | 0.002022 |
| deduce_scalar_mv_test.test | RUN | 0.277545 | 0.568326 | 0.932241 | 0.001773 | 0.001922 | 0.002024 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.026653 | 0.038801 | 0.085015 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.029076 | 0.057463 | 0.093432 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.027935 | 0.055789 | 0.092476 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.025875 | 0.055997 | 0.094384 | — | — | — |
| interop_test.test | RUN | 0.293767 | 0.683482 | 1.407800 | 0.000871 | 0.000972 | 0.002048 |
| transform_test.test | RUN | 0.534237 | 1.058899 | 1.642525 | 0.001691 | 0.001602 | 0.001472 |
| projection_test.test | RUN | 0.308109 | 0.770128 | 1.238009 | 0.001654 | 0.001498 | 0.001486 |
| scalar_traits_test.test | COMPILE | 0.028058 | 0.059360 | 0.097107 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.920×† | 0.902×, 0.938× | 0.943× |
| clang | 1.021× | 1.015×, 1.026× | 1.022× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001233s | 0.001252s | 0.001238s | byte equality observed |
| access_q_test.test | 10 | 0.001205s | 0.001207s | 0.001245s | byte equality observed |
| access_v_test.test | 10 | 0.001266s | 0.001203s | 0.001264s | byte equality observed |
| assign_test.test | 10 | 0.001214s | 0.001194s | 0.001264s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001234s | 0.001227s | 0.001258s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001227s | 0.001225s | 0.001205s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001253s | 0.001193s | 0.001225s | byte equality observed |
| col_mat_test.test | 10 | 0.001243s | 0.001215s | 0.001299s | byte equality observed |
| col_test.test | 10 | 0.001231s | 0.001283s | 0.001204s | byte equality observed |
| conjugate_test.test | 10 | 0.001231s | 0.001279s | 0.001255s | byte equality observed |
| convert_to_test.test | 10 | 0.001222s | 0.001243s | 0.001236s | byte equality observed |
| cross_test.test | 10 | 0.001251s | 0.001246s | 0.001253s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001221s | 0.001263s | 0.001257s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001241s | 0.001255s | 0.001229s | byte equality observed |
| del_col_test.test | 10 | 0.001286s | 0.001194s | 0.001278s | byte equality observed |
| del_row_col_test.test | 10 | 0.001235s | 0.001243s | 0.001228s | byte equality observed |
| del_row_test.test | 10 | 0.001214s | 0.001276s | 0.001212s | byte equality observed |
| determinant_test.test | 10 | 0.001246s | 0.001262s | 0.001288s | byte equality observed |
| diag_mat_test.test | 10 | 0.001238s | 0.001233s | 0.001297s | byte equality observed |
| diag_test.test | 10 | 0.001215s | 0.001227s | 0.001238s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001221s | 0.001232s | 0.001223s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001244s | 0.001280s | 0.001216s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001228s | 0.001216s | 0.001202s | byte equality observed |
| div_ms_test.test | 10 | 0.001237s | 0.001225s | 0.001210s | byte equality observed |
| div_qs_test.test | 10 | 0.001224s | 0.001267s | 0.001281s | byte equality observed |
| div_vs_test.test | 10 | 0.001224s | 0.001225s | 0.001257s | byte equality observed |
| dot_qq_test.test | 10 | 0.001239s | 0.001235s | 0.001257s | byte equality observed |
| dot_vv_test.test | 10 | 0.001253s | 0.001250s | 0.001249s | byte equality observed |
| eq_mm_test.test | 8 | 0.001241s | 0.001277s | 0.001247s | byte equality observed |
| eq_qq_test.test | 10 | 0.001215s | 0.001233s | 0.001261s | byte equality observed |
| eq_vv_test.test | 10 | 0.001231s | 0.001210s | 0.001289s | byte equality observed |
| identity_mat_test.test | 10 | 0.001198s | 0.001201s | 0.001214s | byte equality observed |
| identity_quat_test.test | 10 | 0.001228s | 0.001230s | 0.001200s | byte equality observed |
| interop_test.test | 10 | 0.000580s | 0.000590s | 0.001161s | byte equality observed |
| inverse_m_test.test | 10 | 0.001299s | 0.001260s | 0.001273s | byte equality observed |
| inverse_q_test.test | 10 | 0.001201s | 0.001210s | 0.001253s | byte equality observed |
| mag_q_test.test | 10 | 0.001244s | 0.001251s | 0.001263s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001246s | 0.001264s | 0.001219s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001247s | 0.001244s | 0.001235s | byte equality observed |
| mag_v_test.test | 10 | 0.001241s | 0.001221s | 0.001303s | byte equality observed |
| mat_index_test.test | 10 | 0.001216s | 0.001208s | 0.001225s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001244s | 0.001262s | 0.001247s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001197s | 0.001207s | 0.001204s | byte equality observed |
| math_test.test | 10 | 0.001842s | 0.001771s | 0.001603s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001222s | 0.001231s | 0.001184s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001242s | 0.001234s | 0.001174s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001244s | 0.001240s | 0.001181s | byte equality observed |
| minus_m_test.test | 10 | 0.001233s | 0.001246s | 0.001237s | byte equality observed |
| minus_mm_test.test | 10 | 0.001272s | 0.001242s | 0.001256s | byte equality observed |
| minus_q_test.test | 10 | 0.001244s | 0.001225s | 0.001254s | byte equality observed |
| minus_qq_test.test | 10 | 0.001263s | 0.001198s | 0.001214s | byte equality observed |
| minus_v_test.test | 10 | 0.001237s | 0.001199s | 0.001215s | byte equality observed |
| minus_vv_test.test | 9 | 0.001231s | 0.001191s | 0.001222s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001219s | 0.001240s | 0.001248s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001181s | 0.001263s | 0.001216s | byte equality observed |
| mul_eq_qq_test.test | 9 | 0.001224s | 0.001239s | 0.001199s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001195s | 0.001211s | 0.001237s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001186s | 0.001212s | 0.001184s | byte equality observed |
| mul_mm_test.test | 10 | 0.001230s | 0.001258s | 0.001224s | byte equality observed |
| mul_ms_test.test | 10 | 0.001241s | 0.001240s | 0.001260s | byte equality observed |
| mul_mv_test.test | 10 | 0.001233s | 0.001225s | 0.001269s | byte equality observed |
| mul_qq_test.test | 10 | 0.001228s | 0.001242s | 0.001273s | byte equality observed |
| mul_qs_test.test | 10 | 0.001255s | 0.001220s | 0.001298s | byte equality observed |
| mul_qv_test.test | 10 | 0.001219s | 0.001196s | 0.001282s | byte equality observed |
| mul_sm_test.test | 10 | 0.001198s | 0.001253s | 0.001242s | byte equality observed |
| mul_sv_test.test | 10 | 0.001201s | 0.001202s | 0.001231s | byte equality observed |
| mul_vm_test.test | 9 | 0.001259s | 0.001231s | 0.001280s | byte equality observed |
| mul_vs_test.test | 10 | 0.001214s | 0.001290s | 0.001268s | byte equality observed |
| neg_col_test.test | 10 | 0.001188s | 0.001213s | 0.001231s | byte equality observed |
| neg_row_test.test | 10 | 0.001196s | 0.001280s | 0.001243s | byte equality observed |
| normalize_q_test.test | 10 | 0.001254s | 0.001243s | 0.001369s | byte equality observed |
| normalize_v_test.test | 10 | 0.001208s | 0.001222s | 0.001273s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001236s | 0.001260s | 0.001262s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001229s | 0.001213s | 0.001298s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001308s | 0.001211s | 0.001352s | byte equality observed |
| plus_mm_test.test | 10 | 0.001214s | 0.001220s | 0.001435s | byte equality observed |
| plus_qq_test.test | 10 | 0.001206s | 0.001247s | 0.001431s | byte equality observed |
| plus_vv_test.test | 10 | 0.001246s | 0.001221s | 0.001393s | byte equality observed |
| projection_test.test | 10 | 0.001222s | 0.001204s | 0.001390s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001220s | 0.001245s | 0.001377s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001198s | 0.001184s | 0.001371s | byte equality observed |
| rot_mat_test.test | 1 | 0.046417s | 0.034673s | 0.046675s | byte equality observed |
| rot_quat_test.test | 10 | 0.001123s | 0.001115s | 0.001382s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001134s | 0.001141s | 0.001376s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001154s | 0.001287s | 0.001381s | byte equality observed |
| roty_mat_test.test | 10 | 0.001284s | 0.001264s | 0.001433s | byte equality observed |
| roty_quat_test.test | 10 | 0.001256s | 0.001305s | 0.001428s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001271s | 0.001278s | 0.001512s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001216s | 0.001210s | 0.001472s | byte equality observed |
| row_mat_test.test | 10 | 0.001260s | 0.001260s | 0.001446s | byte equality observed |
| row_test.test | 10 | 0.001227s | 0.001261s | 0.001448s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001230s | 0.001310s | 0.001477s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001289s | 0.001260s | 0.001383s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001188s | 0.001205s | 0.001370s | byte equality observed |
| slerp_test.test | 2 | 0.020673s | 0.015304s | 0.019812s | byte equality observed |
| swap_cols_test.test | 10 | 0.001290s | 0.001213s | 0.001398s | byte equality observed |
| swap_rows_test.test | 10 | 0.001351s | 0.001280s | 0.001393s | byte equality observed |
| swizzle2_test.test | 10 | 0.001401s | 0.001336s | 0.001388s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001428s | 0.001321s | 0.001422s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001400s | 0.001348s | 0.001395s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001428s | 0.001368s | 0.001453s | byte equality observed |
| swizzle3_test.test | 10 | 0.001439s | 0.001406s | 0.001445s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001444s | 0.001368s | 0.001425s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001429s | 0.001424s | 0.001428s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001460s | 0.001397s | 0.001432s | byte equality observed |
| swizzle4_test.test | 10 | 0.001440s | 0.001411s | 0.001431s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001461s | 0.001391s | 0.001456s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001479s | 0.001444s | 0.001450s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001442s | 0.001433s | 0.001425s | byte equality observed |
| to_string_test.test | 10 | 0.001487s | 0.001483s | 0.001479s | byte equality observed |
| transform_test.test | 10 | 0.001448s | 0.001407s | 0.001485s | byte equality observed |
| translation_mat_test.test | 10 | 0.001425s | 0.001434s | 0.001431s | byte equality observed |
| translation_test.test | 10 | 0.001437s | 0.001442s | 0.001436s | byte equality observed |
| transpose_test.test | 10 | 0.001459s | 0.001441s | 0.001477s | byte equality observed |
| vec_index_test.test | 10 | 0.001419s | 0.001406s | 0.001473s | byte equality observed |
| vec_register_test.test | 10 | 0.001449s | 0.001424s | 0.001459s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001427s | 0.001435s | 0.001456s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001428s | 0.001439s | 0.001455s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001485s | 0.001452s | 0.001480s | byte equality observed |
| zero_mat_test.test | 10 | 0.001453s | 0.001448s | 0.001453s | byte equality observed |
| zero_quat_test.test | 10 | 0.001444s | 0.001444s | 0.001472s | byte equality observed |
| zero_vec_test.test | 10 | 0.001440s | 0.001444s | 0.001468s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
