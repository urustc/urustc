# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.372334 | 0.903139 | 1.241596 | 0.002599 | 0.002538 | 0.002763 |
| mat_traits_array_test.test | RUN | 0.291163 | 0.912264 | 0.983807 | 0.001866 | 0.001653 | 0.002060 |
| mat_traits_std_array_test.test | RUN | 0.297065 | 0.716096 | 0.980975 | 0.001883 | 0.002082 | 0.001756 |
| vec_traits_array_test.test | RUN | 0.252085 | 0.702720 | 0.856175 | 0.001767 | 0.002237 | 0.001949 |
| vec_traits_gnuc_test.test | RUN | 0.451704 | 0.898400 | 1.673515 | 0.001834 | 0.001954 | 0.001939 |
| vec_traits_std_array_test.test | RUN | 0.247080 | 0.551091 | 0.834339 | 0.002158 | 0.001924 | 0.001836 |
| quat_traits_array_test.test | RUN | 0.242407 | 0.727449 | 0.831465 | 0.001780 | 0.002230 | 0.001651 |
| quat_traits_std_array_test.test | RUN | 0.246352 | 0.574016 | 0.860315 | 0.001768 | 0.002036 | 0.002116 |
| access_m_test.test | RUN | 0.390500 | 1.351807 | 1.827695 | 0.001886 | 0.002158 | 0.002083 |
| access_m_fail1.test | COMPILE_FAIL | 0.039398 | 0.062768 | 0.137823 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.037911 | 0.058834 | 0.131954 | — | — | — |
| access_q_test.test | RUN | 0.329114 | 0.686953 | 1.082453 | 0.002218 | 0.001978 | 0.001897 |
| access_q_fail.test | COMPILE_FAIL | 0.029422 | 0.049926 | 0.100851 | — | — | — |
| access_v_test.test | RUN | 0.331746 | 0.732492 | 1.074464 | 0.001795 | 0.001989 | 0.001896 |
| access_v_fail1.test | COMPILE_FAIL | 0.025822 | 0.044696 | 0.089985 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.024066 | 0.046178 | 0.088760 | — | — | — |
| assign_test.test | RUN | 0.497592 | 1.147751 | 1.954392 | 0.001845 | 0.002296 | 0.002250 |
| to_string_test.test | RUN | 0.568185 | 1.800383 | 10.567200 | 0.001742 | 0.001984 | 0.002224 |
| cmp_vv_test.test | RUN | 0.401241 | 0.932493 | 1.327909 | 0.001926 | 0.001998 | 0.002084 |
| cross_test.test | RUN | 0.395006 | 0.826790 | 1.355828 | 0.001828 | 0.002183 | 0.001893 |
| div_eq_vs_test.test | RUN | 0.370779 | 0.785340 | 1.295075 | 0.002040 | 0.002138 | 0.002169 |
| div_vs_test.test | RUN | 0.382834 | 0.919104 | 1.315571 | 0.001758 | 0.002173 | 0.001936 |
| dot_vv_test.test | RUN | 0.373887 | 0.857424 | 1.280748 | 0.001726 | 0.002014 | 0.002062 |
| eq_vv_test.test | RUN | 0.402647 | 0.965343 | 1.385153 | 0.001920 | 0.002214 | 0.002013 |
| mag_v_test.test | RUN | 0.370316 | 0.780381 | 1.141281 | 0.001890 | 0.002071 | 0.001688 |
| mag_sqr_v_test.test | RUN | 0.367176 | 0.786857 | 1.235933 | 0.001798 | 0.002124 | 0.002079 |
| minus_v_test.test | RUN | 0.376363 | 0.900847 | 1.366171 | 0.001758 | 0.002209 | 0.001843 |
| minus_eq_vv_test.test | RUN | 0.375480 | 0.889473 | 1.207844 | 0.001846 | 0.002066 | 0.002140 |
| minus_vv_test.test | RUN | 0.384718 | 0.961005 | 1.382582 | 0.001933 | 0.002134 | 0.002250 |
| mul_eq_vs_test.test | RUN | 0.370778 | 0.773600 | 1.294218 | 0.001567 | 0.002043 | 0.002168 |
| mul_vs_test.test | RUN | 0.385197 | 0.956483 | 1.320913 | 0.001837 | 0.002104 | 0.002152 |
| mul_sv_test.test | RUN | 0.395174 | 0.954231 | 1.339508 | 0.001806 | 0.002226 | 0.002078 |
| mul_vm_test.test | RUN | 0.528595 | 1.685575 | 2.121826 | 0.001794 | 0.002214 | 0.002140 |
| normalize_v_test.test | RUN | 0.394919 | 1.181878 | 1.299071 | 0.002074 | 0.002228 | 0.002102 |
| plus_eq_vv_test.test | RUN | 0.375774 | 0.887783 | 1.329009 | 0.001837 | 0.002058 | 0.001993 |
| plus_vv_test.test | RUN | 0.394342 | 0.970405 | 1.327810 | 0.001958 | 0.002182 | 0.002064 |
| scalar_cast_v_test.test | RUN | 0.361592 | 0.718679 | 1.145680 | 0.001789 | 0.001966 | 0.002033 |
| vec_index_test.test | RUN | 0.315611 | 0.719580 | 1.037325 | 0.001834 | 0.002138 | 0.002182 |
| vec_register_test.test | RUN | 0.208346 | 0.660332 | 0.738240 | 0.002009 | 0.002030 | 0.002140 |
| cmp_mm_test.test | RUN | 0.628216 | 2.051119 | 2.622320 | 0.002090 | 0.002290 | 0.001996 |
| determinant_test.test | RUN | 0.416704 | 1.063779 | 1.469334 | 0.002067 | 0.002056 | 0.002138 |
| div_eq_ms_test.test | RUN | 0.444521 | 1.012695 | 1.710542 | 0.001725 | 0.002218 | 0.002122 |
| div_ms_test.test | RUN | 0.502076 | 1.561229 | 1.997982 | 0.002220 | 0.002250 | 0.001854 |
| eq_mm_test.test | RUN | 0.619018 | 1.910235 | 2.487660 | 0.001998 | 0.001894 | 0.002016 |
| minus_m_test.test | RUN | 0.501007 | 1.531231 | 1.955773 | 0.002172 | 0.002244 | 0.001821 |
| minus_eq_mm_test.test | RUN | 0.487321 | 1.408589 | 1.884338 | 0.001799 | 0.002252 | 0.001918 |
| minus_mm_test.test | RUN | 0.518964 | 1.817757 | 2.164967 | 0.002235 | 0.002320 | 0.002032 |
| mul_eq_mm_test.test | RUN | 0.470281 | 1.347004 | 1.672713 | 0.001992 | 0.001848 | 0.001936 |
| mul_eq_ms_test.test | RUN | 0.469604 | 1.014221 | 1.690913 | 0.002068 | 0.001896 | 0.002074 |
| mul_mm_test.test | RUN | 0.665017 | 2.972750 | 2.640749 | 0.002318 | 0.002089 | 0.002181 |
| mul_ms_test.test | RUN | 0.535535 | 1.625053 | 2.114520 | 0.002002 | 0.002313 | 0.001914 |
| mul_sm_test.test | RUN | 0.541706 | 1.573919 | 2.137405 | 0.001998 | 0.002031 | 0.001881 |
| mul_mv_test.test | RUN | 0.553116 | 1.704883 | 2.156917 | 0.002065 | 0.002296 | 0.002168 |
| inverse_m_test.test | RUN | 0.668262 | 3.003590 | 2.821696 | 0.002190 | 0.001798 | 0.002002 |
| plus_eq_mm_test.test | RUN | 0.473207 | 1.432131 | 1.871922 | 0.001958 | 0.002078 | 0.002046 |
| plus_mm_test.test | RUN | 0.530763 | 1.823331 | 2.132736 | 0.001992 | 0.002048 | 0.002038 |
| scalar_cast_m_test.test | RUN | 0.419652 | 0.853510 | 1.425218 | 0.002086 | 0.002137 | 0.001919 |
| mat_index_test.test | RUN | 0.324349 | 0.796891 | 1.145595 | 0.001883 | 0.001878 | 0.002067 |
| cmp_qq_test.test | RUN | 0.361242 | 0.752268 | 1.127055 | 0.002068 | 0.002032 | 0.002070 |
| conjugate_test.test | RUN | 0.361774 | 0.765843 | 1.184010 | 0.001900 | 0.002202 | 0.002074 |
| normalize_q_test.test | RUN | 0.369901 | 0.859743 | 1.191542 | 0.001941 | 0.001913 | 0.002160 |
| div_eq_qs_test.test | RUN | 0.358792 | 0.715012 | 1.193934 | 0.001830 | 0.001794 | 0.002086 |
| div_qs_test.test | RUN | 0.350962 | 0.745982 | 1.247056 | 0.002080 | 0.001980 | 0.001851 |
| dot_qq_test.test | RUN | 0.366605 | 0.733183 | 1.166247 | 0.002052 | 0.002156 | 0.001658 |
| eq_qq_test.test | RUN | 0.366440 | 0.775518 | 1.195469 | 0.001994 | 0.002294 | 0.002172 |
| inverse_q_test.test | RUN | 0.430753 | 1.015368 | 1.489815 | 0.002032 | 0.002206 | 0.002092 |
| mag_q_test.test | RUN | 0.358925 | 0.749334 | 1.212010 | 0.002216 | 0.002127 | 0.001694 |
| mag_sqr_q_test.test | RUN | 0.369647 | 0.740864 | 1.193683 | 0.001927 | 0.002173 | 0.001757 |
| minus_q_test.test | RUN | 0.354810 | 0.762831 | 1.173908 | 0.001856 | 0.002174 | 0.002141 |
| minus_eq_qq_test.test | RUN | 0.369777 | 0.749846 | 1.194845 | 0.001781 | 0.002142 | 0.002186 |
| minus_qq_test.test | RUN | 0.364948 | 0.787983 | 1.224420 | 0.002135 | 0.002168 | 0.001924 |
| mul_eq_qs_test.test | RUN | 0.362313 | 0.704557 | 1.177929 | 0.002139 | 0.001986 | 0.001972 |
| mul_qs_test.test | RUN | 0.354943 | 0.761907 | 1.132589 | 0.001882 | 0.002247 | 0.001943 |
| mul_qv_test.test | RUN | 0.450759 | 1.065669 | 1.501131 | 0.001910 | 0.002090 | 0.002155 |
| mul_qq_test.test | RUN | 0.422773 | 1.047553 | 1.506534 | 0.002166 | 0.001927 | 0.002095 |
| mul_eq_qq_test.test | RUN | 0.424715 | 1.060749 | 1.504877 | 0.001714 | 0.002209 | 0.001779 |
| plus_eq_qq_test.test | RUN | 0.355218 | 0.773635 | 1.153055 | 0.001899 | 0.002224 | 0.001744 |
| plus_qq_test.test | RUN | 0.356054 | 0.782328 | 1.206399 | 0.002105 | 0.002347 | 0.002065 |
| scalar_cast_q_test.test | RUN | 0.356348 | 0.715331 | 1.174713 | 0.002154 | 0.002176 | 0.002310 |
| slerp_test.test | RUN | 0.376147 | 1.464706 | 1.408250 | 0.024865 | 0.020073 | 0.021452 |
| convert_to_test.test | RUN | 0.527813 | 1.354334 | 2.125480 | 0.002180 | 0.001842 | 0.002020 |
| rot_mat_test.test | RUN | 0.866091 | 5.905366 | 6.235526 | 0.070133 | 0.054337 | 0.050453 |
| rot_quat_test.test | RUN | 0.427166 | 1.215288 | 1.524091 | 0.002186 | 0.002266 | 0.001820 |
| rotx_mat_test.test | RUN | 0.456001 | 1.615479 | 1.964161 | 0.001745 | 0.002094 | 0.002110 |
| rotx_quat_test.test | RUN | 0.427826 | 1.042263 | 1.476052 | 0.002196 | 0.002102 | 0.002100 |
| roty_mat_test.test | RUN | 0.469623 | 1.616014 | 1.942723 | 0.002213 | 0.002271 | 0.002138 |
| roty_quat_test.test | RUN | 0.438532 | 1.041680 | 1.454427 | 0.002068 | 0.002106 | 0.002122 |
| rotz_mat_test.test | RUN | 0.478926 | 1.806097 | 1.838405 | 0.001822 | 0.002076 | 0.002220 |
| rotz_quat_test.test | RUN | 0.452758 | 1.071576 | 1.400082 | 0.002179 | 0.002022 | 0.002014 |
| zero_vec_test.test | RUN | 0.365773 | 0.893156 | 1.264642 | 0.002071 | 0.001984 | 0.002124 |
| zero_mat_test.test | RUN | 0.469689 | 1.463928 | 1.692494 | 0.002095 | 0.002160 | 0.002133 |
| zero_quat_test.test | RUN | 0.341251 | 0.764926 | 1.172420 | 0.002071 | 0.002012 | 0.002240 |
| identity_mat_test.test | RUN | 0.432273 | 1.076940 | 1.537438 | 0.001891 | 0.002126 | 0.001994 |
| identity_quat_test.test | RUN | 0.364507 | 0.725463 | 1.142256 | 0.002328 | 0.002315 | 0.002116 |
| col_test.test | RUN | 0.683125 | 2.287042 | 3.308107 | 0.002038 | 0.002134 | 0.002159 |
| col_mat_test.test | RUN | 0.465364 | 1.062171 | 1.534280 | 0.001577 | 0.002169 | 0.002212 |
| neg_col_test.test | RUN | 0.515259 | 1.470812 | 2.029314 | 0.001684 | 0.002066 | 0.001922 |
| neg_row_test.test | RUN | 0.518422 | 1.488759 | 2.007301 | 0.002108 | 0.002118 | 0.001752 |
| del_col_test.test | RUN | 0.530309 | 1.610152 | 2.042010 | 0.002203 | 0.002217 | 0.002110 |
| del_row_test.test | RUN | 0.523326 | 1.609456 | 2.070467 | 0.002078 | 0.002353 | 0.002147 |
| del_row_col_test.test | RUN | 0.749206 | 3.061509 | 3.941162 | 0.002086 | 0.002098 | 0.001963 |
| swap_cols_test.test | RUN | 0.893943 | 4.073568 | 4.764805 | 0.002072 | 0.002023 | 0.002082 |
| swap_rows_test.test | RUN | 0.943567 | 4.262104 | 4.663248 | 0.002095 | 0.002296 | 0.002056 |
| diag_test.test | RUN | 0.468924 | 1.098719 | 1.677813 | 0.002210 | 0.002262 | 0.001799 |
| diag_mat_test.test | RUN | 0.453960 | 1.084494 | 1.698592 | 0.002112 | 0.001883 | 0.002194 |
| row_test.test | RUN | 0.687322 | 2.258648 | 3.384814 | 0.001737 | 0.002085 | 0.001986 |
| row_mat_test.test | RUN | 0.450821 | 1.022427 | 1.472721 | 0.002139 | 0.001848 | 0.002064 |
| transpose_test.test | RUN | 0.526239 | 1.582065 | 2.047868 | 0.001814 | 0.002016 | 0.002002 |
| translation_test.test | RUN | 0.406228 | 0.996828 | 1.571357 | 0.001956 | 0.002108 | 0.002070 |
| translation_mat_test.test | RUN | 0.470812 | 1.053462 | 1.744898 | 0.001914 | 0.001947 | 0.002012 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.157839 | 0.298628 | 0.517894 | — | — | — |
| swizzle2_test2.test | RUN | 0.204963 | 0.431181 | 0.594794 | 0.001734 | 0.001806 | 0.002044 |
| swizzle2_test3.test | RUN | 0.189739 | 0.440877 | 0.608521 | 0.001760 | 0.002054 | 0.002016 |
| swizzle2_test4.test | RUN | 0.190869 | 0.431500 | 0.606353 | 0.001806 | 0.002120 | 0.001930 |
| swizzle2_test.test | RUN | 0.619808 | 1.232185 | 2.177698 | 0.002102 | 0.002214 | 0.002086 |
| swizzle3_test2.test | RUN | 0.218942 | 0.465209 | 0.719561 | 0.001667 | 0.002248 | 0.002002 |
| swizzle3_test3.test | RUN | 0.214112 | 0.471457 | 0.750598 | 0.002054 | 0.002232 | 0.001786 |
| swizzle3_test4.test | RUN | 0.212878 | 0.447993 | 0.702935 | 0.001726 | 0.002114 | 0.002094 |
| swizzle3_test.test | RUN | 0.604039 | 1.252490 | 2.109770 | 0.002060 | 0.002043 | 0.002144 |
| swizzle4_test2.test | RUN | 0.368848 | 0.684279 | 1.279901 | 0.001788 | 0.002227 | 0.002080 |
| swizzle4_test3.test | RUN | 0.363291 | 0.711699 | 1.309384 | 0.002034 | 0.002124 | 0.001950 |
| swizzle4_test4.test | RUN | 0.363325 | 0.668668 | 1.260756 | 0.002094 | 0.002018 | 0.002268 |
| swizzle4_test.test | RUN | 0.617994 | 1.353432 | 2.339501 | 0.002160 | 0.002198 | 0.002193 |
| deduce_scalar_test.test | COMPILE | 0.031172 | 0.066284 | 0.108661 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.233870 | 0.523452 | 0.772868 | 0.001959 | 0.001955 | 0.002101 |
| deduce_scalar_mv_test.test | RUN | 0.285315 | 0.580289 | 0.875417 | 0.001720 | 0.001958 | 0.002087 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.025470 | 0.039668 | 0.085192 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.025423 | 0.057389 | 0.092823 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.026751 | 0.058094 | 0.091325 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.027739 | 0.058165 | 0.091252 | — | — | — |
| interop_test.test | RUN | 0.299354 | 0.654006 | 1.396244 | 0.001090 | 0.000776 | 0.001906 |
| transform_test.test | RUN | 0.531008 | 1.085249 | 1.968340 | 0.001963 | 0.001618 | 0.001568 |
| projection_test.test | RUN | 0.339391 | 0.792960 | 1.260997 | 0.001606 | 0.001557 | 0.001607 |
| scalar_traits_test.test | COMPILE | 0.028887 | 0.059789 | 0.098170 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.928×† | 0.952×, 0.905× | 0.955× |
| clang | 0.975× | 0.974×, 0.977× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001250s | 0.001236s | 0.001245s | byte equality observed |
| access_q_test.test | 10 | 0.001238s | 0.001205s | 0.001265s | byte equality observed |
| access_v_test.test | 10 | 0.001275s | 0.001271s | 0.001226s | byte equality observed |
| assign_test.test | 10 | 0.001255s | 0.001265s | 0.001259s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001279s | 0.001238s | 0.001257s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001256s | 0.001241s | 0.001305s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001246s | 0.001224s | 0.001297s | byte equality observed |
| col_mat_test.test | 10 | 0.001291s | 0.001246s | 0.001232s | byte equality observed |
| col_test.test | 10 | 0.001242s | 0.001234s | 0.001232s | byte equality observed |
| conjugate_test.test | 10 | 0.001269s | 0.001273s | 0.001254s | byte equality observed |
| convert_to_test.test | 10 | 0.001247s | 0.001254s | 0.001256s | byte equality observed |
| cross_test.test | 10 | 0.001268s | 0.001247s | 0.001271s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001262s | 0.001228s | 0.001236s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001295s | 0.001222s | 0.001294s | byte equality observed |
| del_col_test.test | 10 | 0.001273s | 0.001297s | 0.001275s | byte equality observed |
| del_row_col_test.test | 10 | 0.001263s | 0.001220s | 0.001250s | byte equality observed |
| del_row_test.test | 10 | 0.001250s | 0.001276s | 0.001292s | byte equality observed |
| determinant_test.test | 10 | 0.001301s | 0.001299s | 0.001252s | byte equality observed |
| diag_mat_test.test | 10 | 0.001278s | 0.001271s | 0.001223s | byte equality observed |
| diag_test.test | 10 | 0.001268s | 0.001276s | 0.001225s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001246s | 0.001255s | 0.001229s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001284s | 0.001226s | 0.001227s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001250s | 0.001249s | 0.001276s | byte equality observed |
| div_ms_test.test | 10 | 0.001276s | 0.001260s | 0.001226s | byte equality observed |
| div_qs_test.test | 10 | 0.001240s | 0.001243s | 0.001226s | byte equality observed |
| div_vs_test.test | 10 | 0.001270s | 0.001276s | 0.001285s | byte equality observed |
| dot_qq_test.test | 10 | 0.001260s | 0.001271s | 0.001267s | byte equality observed |
| dot_vv_test.test | 10 | 0.001224s | 0.001243s | 0.001226s | byte equality observed |
| eq_mm_test.test | 10 | 0.001265s | 0.001293s | 0.001232s | byte equality observed |
| eq_qq_test.test | 10 | 0.001224s | 0.001305s | 0.001269s | byte equality observed |
| eq_vv_test.test | 10 | 0.001253s | 0.001244s | 0.001226s | byte equality observed |
| identity_mat_test.test | 10 | 0.001263s | 0.001294s | 0.001268s | byte equality observed |
| identity_quat_test.test | 10 | 0.001246s | 0.001280s | 0.001212s | byte equality observed |
| interop_test.test | 10 | 0.000586s | 0.000581s | 0.001204s | byte equality observed |
| inverse_m_test.test | 10 | 0.001323s | 0.001314s | 0.001262s | byte equality observed |
| inverse_q_test.test | 10 | 0.001278s | 0.001259s | 0.001283s | byte equality observed |
| mag_q_test.test | 9 | 0.001254s | 0.001276s | 0.001258s | byte equality observed |
| mag_sqr_q_test.test | 9 | 0.001259s | 0.001221s | 0.001264s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001261s | 0.001251s | 0.001214s | byte equality observed |
| mag_v_test.test | 10 | 0.001262s | 0.001267s | 0.001185s | byte equality observed |
| mat_index_test.test | 10 | 0.001241s | 0.001271s | 0.001249s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001296s | 0.001294s | 0.001254s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001233s | 0.001215s | 0.001245s | byte equality observed |
| math_test.test | 10 | 0.001862s | 0.001796s | 0.001612s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001223s | 0.001275s | 0.001224s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001251s | 0.001293s | 0.001242s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001232s | 0.001253s | 0.001265s | byte equality observed |
| minus_m_test.test | 10 | 0.001229s | 0.001277s | 0.001322s | byte equality observed |
| minus_mm_test.test | 10 | 0.001265s | 0.001239s | 0.001258s | byte equality observed |
| minus_q_test.test | 9 | 0.001257s | 0.001224s | 0.001242s | byte equality observed |
| minus_qq_test.test | 9 | 0.001250s | 0.001207s | 0.001260s | byte equality observed |
| minus_v_test.test | 10 | 0.001238s | 0.001216s | 0.001240s | byte equality observed |
| minus_vv_test.test | 8 | 0.001279s | 0.001196s | 0.001172s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001241s | 0.001211s | 0.001222s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001268s | 0.001238s | 0.001198s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001260s | 0.001252s | 0.001229s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001259s | 0.001286s | 0.001351s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001249s | 0.001261s | 0.001325s | byte equality observed |
| mul_mm_test.test | 10 | 0.001238s | 0.001256s | 0.001364s | byte equality observed |
| mul_ms_test.test | 10 | 0.001214s | 0.001226s | 0.001317s | byte equality observed |
| mul_mv_test.test | 10 | 0.001242s | 0.001243s | 0.001433s | byte equality observed |
| mul_qq_test.test | 10 | 0.001253s | 0.001257s | 0.001447s | byte equality observed |
| mul_qs_test.test | 10 | 0.001257s | 0.001263s | 0.001427s | byte equality observed |
| mul_qv_test.test | 10 | 0.001271s | 0.001220s | 0.001452s | byte equality observed |
| mul_sm_test.test | 10 | 0.001271s | 0.001245s | 0.001448s | byte equality observed |
| mul_sv_test.test | 10 | 0.001252s | 0.001206s | 0.001499s | byte equality observed |
| mul_vm_test.test | 9 | 0.001238s | 0.001257s | 0.001472s | byte equality observed |
| mul_vs_test.test | 10 | 0.001232s | 0.001278s | 0.001464s | byte equality observed |
| neg_col_test.test | 10 | 0.001292s | 0.001258s | 0.001482s | byte equality observed |
| neg_row_test.test | 10 | 0.001232s | 0.001250s | 0.001459s | byte equality observed |
| normalize_q_test.test | 10 | 0.001249s | 0.001274s | 0.001468s | byte equality observed |
| normalize_v_test.test | 10 | 0.001247s | 0.001256s | 0.001486s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001292s | 0.001296s | 0.001465s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001230s | 0.001234s | 0.001465s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001229s | 0.001227s | 0.001442s | byte equality observed |
| plus_mm_test.test | 10 | 0.001270s | 0.001251s | 0.001490s | byte equality observed |
| plus_qq_test.test | 10 | 0.001307s | 0.001313s | 0.001468s | byte equality observed |
| plus_vv_test.test | 10 | 0.001277s | 0.001332s | 0.001481s | byte equality observed |
| projection_test.test | 10 | 0.001304s | 0.001292s | 0.001492s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001275s | 0.001337s | 0.001450s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001284s | 0.001339s | 0.001453s | byte equality observed |
| rot_mat_test.test | 1 | 0.055816s | 0.048466s | 0.046275s | byte equality observed |
| rot_quat_test.test | 10 | 0.001273s | 0.001335s | 0.001426s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001278s | 0.001386s | 0.001422s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001406s | 0.001400s | 0.001430s | byte equality observed |
| roty_mat_test.test | 10 | 0.001427s | 0.001481s | 0.001434s | byte equality observed |
| roty_quat_test.test | 10 | 0.001430s | 0.001470s | 0.001481s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001480s | 0.001508s | 0.001505s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001458s | 0.001442s | 0.001509s | byte equality observed |
| row_mat_test.test | 10 | 0.001465s | 0.001455s | 0.001471s | byte equality observed |
| row_test.test | 10 | 0.001477s | 0.001473s | 0.001481s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001473s | 0.001451s | 0.001483s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001429s | 0.001450s | 0.001456s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001432s | 0.001427s | 0.001429s | byte equality observed |
| slerp_test.test | 2 | 0.023184s | 0.018583s | 0.019229s | byte equality observed |
| swap_cols_test.test | 10 | 0.001426s | 0.001429s | 0.001442s | byte equality observed |
| swap_rows_test.test | 10 | 0.001398s | 0.001401s | 0.001414s | byte equality observed |
| swizzle2_test.test | 10 | 0.001401s | 0.001445s | 0.001469s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001453s | 0.001439s | 0.001491s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001476s | 0.001481s | 0.001487s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001484s | 0.001423s | 0.001477s | byte equality observed |
| swizzle3_test.test | 10 | 0.001479s | 0.001463s | 0.001488s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001457s | 0.001487s | 0.001481s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001480s | 0.001458s | 0.001494s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001479s | 0.001471s | 0.001496s | byte equality observed |
| swizzle4_test.test | 10 | 0.001479s | 0.001459s | 0.001441s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001475s | 0.001470s | 0.001482s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001461s | 0.001441s | 0.001487s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001482s | 0.001456s | 0.001467s | byte equality observed |
| to_string_test.test | 10 | 0.001501s | 0.001516s | 0.001525s | byte equality observed |
| transform_test.test | 10 | 0.001481s | 0.001468s | 0.001488s | byte equality observed |
| translation_mat_test.test | 10 | 0.001463s | 0.001451s | 0.001496s | byte equality observed |
| translation_test.test | 10 | 0.001463s | 0.001474s | 0.001473s | byte equality observed |
| transpose_test.test | 10 | 0.001471s | 0.001474s | 0.001482s | byte equality observed |
| vec_index_test.test | 10 | 0.001466s | 0.001446s | 0.001501s | byte equality observed |
| vec_register_test.test | 10 | 0.001484s | 0.001505s | 0.001510s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001446s | 0.001464s | 0.001506s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001466s | 0.001466s | 0.001494s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001476s | 0.001463s | 0.001482s | byte equality observed |
| zero_mat_test.test | 10 | 0.001480s | 0.001482s | 0.001483s | byte equality observed |
| zero_quat_test.test | 10 | 0.001465s | 0.001471s | 0.001483s | byte equality observed |
| zero_vec_test.test | 10 | 0.001480s | 0.001496s | 0.001496s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
