# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.320955 | 0.817747 | 1.018677 | 0.002605 | 0.002422 | 0.002662 |
| mat_traits_array_test.test | RUN | 0.255761 | 0.811920 | 0.789991 | 0.001553 | 0.001898 | 0.001951 |
| mat_traits_std_array_test.test | RUN | 0.255346 | 0.638801 | 0.824323 | 0.001826 | 0.001824 | 0.001623 |
| vec_traits_array_test.test | RUN | 0.216317 | 0.634055 | 0.680395 | 0.001806 | 0.001844 | 0.001704 |
| vec_traits_gnuc_test.test | RUN | 0.397388 | 0.785133 | 1.332522 | 0.001880 | 0.001960 | 0.001863 |
| vec_traits_std_array_test.test | RUN | 0.217346 | 0.492550 | 0.698161 | 0.001780 | 0.002002 | 0.001762 |
| quat_traits_array_test.test | RUN | 0.214779 | 0.672594 | 0.638771 | 0.001844 | 0.001896 | 0.001946 |
| quat_traits_std_array_test.test | RUN | 0.215028 | 0.506296 | 0.645447 | 0.001718 | 0.001914 | 0.002127 |
| access_m_test.test | RUN | 0.335743 | 1.211591 | 1.443975 | 0.001988 | 0.002012 | 0.002076 |
| access_m_fail1.test | COMPILE_FAIL | 0.033977 | 0.052516 | 0.115655 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.028252 | 0.054218 | 0.108567 | — | — | — |
| access_q_test.test | RUN | 0.285243 | 0.613096 | 0.884881 | 0.002023 | 0.002079 | 0.001921 |
| access_q_fail.test | COMPILE_FAIL | 0.025465 | 0.044227 | 0.087042 | — | — | — |
| access_v_test.test | RUN | 0.288305 | 0.646025 | 0.868183 | 0.001593 | 0.001996 | 0.001929 |
| access_v_fail1.test | COMPILE_FAIL | 0.022891 | 0.039156 | 0.077304 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.022414 | 0.040266 | 0.075966 | — | — | — |
| assign_test.test | RUN | 0.426923 | 0.999545 | 1.523518 | 0.002072 | 0.002144 | 0.002167 |
| to_string_test.test | RUN | 0.492231 | 1.623572 | 8.633296 | 0.001854 | 0.002093 | 0.002192 |
| cmp_vv_test.test | RUN | 0.345308 | 0.834343 | 1.107790 | 0.001775 | 0.002107 | 0.001800 |
| cross_test.test | RUN | 0.344265 | 0.736041 | 1.050391 | 0.001867 | 0.002128 | 0.002045 |
| div_eq_vs_test.test | RUN | 0.342053 | 0.682917 | 1.026462 | 0.001976 | 0.002158 | 0.002080 |
| div_vs_test.test | RUN | 0.353074 | 0.826486 | 1.099761 | 0.001834 | 0.002204 | 0.001776 |
| dot_vv_test.test | RUN | 0.343408 | 0.751150 | 0.992184 | 0.001470 | 0.001947 | 0.001970 |
| eq_vv_test.test | RUN | 0.357839 | 0.845512 | 1.064083 | 0.001782 | 0.001912 | 0.002054 |
| mag_v_test.test | RUN | 0.331377 | 0.698868 | 1.032285 | 0.002039 | 0.002106 | 0.001974 |
| mag_sqr_v_test.test | RUN | 0.331440 | 0.692558 | 1.035970 | 0.002060 | 0.002250 | 0.001756 |
| minus_v_test.test | RUN | 0.337211 | 0.803798 | 1.025774 | 0.001900 | 0.002167 | 0.002056 |
| minus_eq_vv_test.test | RUN | 0.338280 | 0.785806 | 1.086574 | 0.001784 | 0.002092 | 0.001946 |
| minus_vv_test.test | RUN | 0.345501 | 0.854156 | 1.134452 | 0.002172 | 0.001973 | 0.001754 |
| mul_eq_vs_test.test | RUN | 0.326659 | 0.695983 | 0.985106 | 0.002175 | 0.002117 | 0.002060 |
| mul_vs_test.test | RUN | 0.340324 | 0.851967 | 1.145946 | 0.001786 | 0.002187 | 0.001895 |
| mul_sv_test.test | RUN | 0.350747 | 0.853259 | 1.153322 | 0.001898 | 0.002212 | 0.002018 |
| mul_vm_test.test | RUN | 0.475439 | 1.500336 | 1.596217 | 0.001828 | 0.001942 | 0.001756 |
| normalize_v_test.test | RUN | 0.352792 | 1.048398 | 1.147514 | 0.001773 | 0.001892 | 0.001701 |
| plus_eq_vv_test.test | RUN | 0.333180 | 0.802640 | 1.087261 | 0.001845 | 0.001940 | 0.001604 |
| plus_vv_test.test | RUN | 0.361177 | 0.852862 | 1.065614 | 0.001934 | 0.002358 | 0.001831 |
| scalar_cast_v_test.test | RUN | 0.319049 | 0.637879 | 0.988180 | 0.001801 | 0.001878 | 0.001835 |
| vec_index_test.test | RUN | 0.280158 | 0.659200 | 0.900979 | 0.001788 | 0.001934 | 0.001798 |
| vec_register_test.test | RUN | 0.188327 | 0.573352 | 0.649286 | 0.002075 | 0.001907 | 0.001817 |
| cmp_mm_test.test | RUN | 0.564128 | 1.847865 | 2.214213 | 0.002078 | 0.001972 | 0.002215 |
| determinant_test.test | RUN | 0.373946 | 0.941743 | 1.238931 | 0.001800 | 0.001998 | 0.002194 |
| div_eq_ms_test.test | RUN | 0.388997 | 0.883095 | 1.409680 | 0.001788 | 0.001794 | 0.002034 |
| div_ms_test.test | RUN | 0.444218 | 1.407031 | 1.636718 | 0.002014 | 0.001754 | 0.002113 |
| eq_mm_test.test | RUN | 0.541952 | 1.702134 | 2.042082 | 0.001878 | 0.001933 | 0.001731 |
| minus_m_test.test | RUN | 0.439604 | 1.380594 | 1.617807 | 0.001897 | 0.001998 | 0.002008 |
| minus_eq_mm_test.test | RUN | 0.423153 | 1.280703 | 1.512596 | 0.001788 | 0.002033 | 0.002036 |
| minus_mm_test.test | RUN | 0.464854 | 1.613064 | 1.754495 | 0.002072 | 0.002190 | 0.002085 |
| mul_eq_mm_test.test | RUN | 0.400051 | 1.196334 | 1.331874 | 0.001982 | 0.001762 | 0.001824 |
| mul_eq_ms_test.test | RUN | 0.400501 | 0.890618 | 1.396975 | 0.002010 | 0.001993 | 0.002122 |
| mul_mm_test.test | RUN | 0.569203 | 2.644106 | 2.185148 | 0.001931 | 0.001902 | 0.002162 |
| mul_ms_test.test | RUN | 0.445438 | 1.422035 | 1.731028 | 0.001864 | 0.002106 | 0.002093 |
| mul_sm_test.test | RUN | 0.453762 | 1.397780 | 1.677695 | 0.001961 | 0.001734 | 0.002258 |
| mul_mv_test.test | RUN | 0.467639 | 1.504435 | 1.737758 | 0.002006 | 0.001942 | 0.002156 |
| inverse_m_test.test | RUN | 0.608067 | 2.744126 | 2.396940 | 0.002236 | 0.002150 | 0.002106 |
| plus_eq_mm_test.test | RUN | 0.420523 | 1.308317 | 1.449317 | 0.002052 | 0.002128 | 0.002182 |
| plus_mm_test.test | RUN | 0.466454 | 1.610343 | 1.761589 | 0.002096 | 0.002142 | 0.002176 |
| scalar_cast_m_test.test | RUN | 0.367810 | 0.746071 | 1.116025 | 0.002098 | 0.002157 | 0.002066 |
| mat_index_test.test | RUN | 0.303771 | 0.723216 | 0.987104 | 0.002038 | 0.002224 | 0.002090 |
| cmp_qq_test.test | RUN | 0.327418 | 0.663751 | 0.917551 | 0.002121 | 0.001856 | 0.002168 |
| conjugate_test.test | RUN | 0.315946 | 0.668227 | 0.950591 | 0.001958 | 0.002098 | 0.002190 |
| normalize_q_test.test | RUN | 0.330708 | 0.737572 | 0.992502 | 0.002162 | 0.002038 | 0.002188 |
| div_eq_qs_test.test | RUN | 0.324954 | 0.680345 | 0.940957 | 0.001802 | 0.002116 | 0.002140 |
| div_qs_test.test | RUN | 0.324076 | 0.703814 | 0.987019 | 0.002161 | 0.002094 | 0.002128 |
| dot_qq_test.test | RUN | 0.330121 | 0.669404 | 0.944474 | 0.002223 | 0.002167 | 0.002240 |
| eq_qq_test.test | RUN | 0.325414 | 0.706717 | 0.975393 | 0.001961 | 0.002176 | 0.002166 |
| inverse_q_test.test | RUN | 0.390482 | 0.922014 | 1.226537 | 0.001958 | 0.002168 | 0.002149 |
| mag_q_test.test | RUN | 0.327200 | 0.692038 | 0.939698 | 0.002072 | 0.002182 | 0.002148 |
| mag_sqr_q_test.test | RUN | 0.329195 | 0.675145 | 0.928754 | 0.002067 | 0.002160 | 0.002018 |
| minus_q_test.test | RUN | 0.321023 | 0.678601 | 0.960736 | 0.002100 | 0.002176 | 0.002148 |
| minus_eq_qq_test.test | RUN | 0.325777 | 0.689370 | 0.942511 | 0.001950 | 0.001938 | 0.001862 |
| minus_qq_test.test | RUN | 0.334318 | 0.711441 | 0.952202 | 0.002048 | 0.002070 | 0.002154 |
| mul_eq_qs_test.test | RUN | 0.321270 | 0.648493 | 0.931861 | 0.002106 | 0.002179 | 0.001931 |
| mul_qs_test.test | RUN | 0.323950 | 0.678468 | 0.961594 | 0.002048 | 0.002207 | 0.002055 |
| mul_qv_test.test | RUN | 0.396776 | 0.945830 | 1.232020 | 0.001954 | 0.002079 | 0.002248 |
| mul_qq_test.test | RUN | 0.387882 | 0.968367 | 1.207097 | 0.002070 | 0.001988 | 0.001836 |
| mul_eq_qq_test.test | RUN | 0.374759 | 0.936247 | 1.187526 | 0.001916 | 0.002084 | 0.001698 |
| plus_eq_qq_test.test | RUN | 0.315113 | 0.691110 | 0.976863 | 0.001889 | 0.002008 | 0.002104 |
| plus_qq_test.test | RUN | 0.317613 | 0.684726 | 0.966859 | 0.001966 | 0.002230 | 0.002112 |
| scalar_cast_q_test.test | RUN | 0.321027 | 0.643216 | 0.977406 | 0.002080 | 0.002136 | 0.002144 |
| slerp_test.test | RUN | 0.345521 | 1.312699 | 1.172023 | 0.022955 | 0.018850 | 0.020176 |
| convert_to_test.test | RUN | 0.459032 | 1.206481 | 1.744993 | 0.002090 | 0.001697 | 0.002231 |
| rot_mat_test.test | RUN | 0.769817 | 5.401032 | 5.143574 | 0.072432 | 0.049102 | 0.045751 |
| rot_quat_test.test | RUN | 0.389081 | 1.090178 | 1.287212 | 0.002219 | 0.002220 | 0.002192 |
| rotx_mat_test.test | RUN | 0.408660 | 1.462728 | 1.630037 | 0.002113 | 0.002210 | 0.002083 |
| rotx_quat_test.test | RUN | 0.384449 | 0.935964 | 1.155775 | 0.002100 | 0.002189 | 0.001974 |
| roty_mat_test.test | RUN | 0.428668 | 1.448444 | 1.601606 | 0.002119 | 0.002104 | 0.002096 |
| roty_quat_test.test | RUN | 0.379808 | 0.941678 | 1.181123 | 0.002092 | 0.002070 | 0.001968 |
| rotz_mat_test.test | RUN | 0.423524 | 1.650892 | 1.588414 | 0.001688 | 0.002094 | 0.002039 |
| rotz_quat_test.test | RUN | 0.377535 | 0.939855 | 1.168445 | 0.001816 | 0.001827 | 0.001830 |
| zero_vec_test.test | RUN | 0.328871 | 0.828291 | 1.003731 | 0.002082 | 0.001841 | 0.001732 |
| zero_mat_test.test | RUN | 0.402392 | 1.332568 | 1.361691 | 0.001795 | 0.002273 | 0.002106 |
| zero_quat_test.test | RUN | 0.317141 | 0.678896 | 0.979777 | 0.001874 | 0.002046 | 0.002108 |
| identity_mat_test.test | RUN | 0.372139 | 1.020868 | 1.230144 | 0.001784 | 0.002024 | 0.002133 |
| identity_quat_test.test | RUN | 0.321113 | 0.655108 | 0.943778 | 0.002020 | 0.002212 | 0.001954 |
| col_test.test | RUN | 0.606030 | 2.095696 | 2.653437 | 0.001842 | 0.002074 | 0.002123 |
| col_mat_test.test | RUN | 0.403368 | 0.970248 | 1.266835 | 0.002079 | 0.002156 | 0.002181 |
| neg_col_test.test | RUN | 0.453014 | 1.323085 | 1.679456 | 0.002040 | 0.002080 | 0.001723 |
| neg_row_test.test | RUN | 0.466498 | 1.351122 | 1.618794 | 0.002132 | 0.002008 | 0.002000 |
| del_col_test.test | RUN | 0.460798 | 1.459574 | 1.611241 | 0.002106 | 0.002227 | 0.002134 |
| del_row_test.test | RUN | 0.466304 | 1.453894 | 1.736535 | 0.002073 | 0.002262 | 0.002067 |
| del_row_col_test.test | RUN | 0.641977 | 2.782138 | 3.150968 | 0.002064 | 0.002154 | 0.001819 |
| swap_cols_test.test | RUN | 0.784015 | 3.667477 | 3.852774 | 0.001932 | 0.002110 | 0.001990 |
| swap_rows_test.test | RUN | 0.819395 | 3.862352 | 3.839061 | 0.002024 | 0.002174 | 0.002095 |
| diag_test.test | RUN | 0.407703 | 0.983328 | 1.367646 | 0.002085 | 0.002114 | 0.002268 |
| diag_mat_test.test | RUN | 0.421153 | 0.974417 | 1.355581 | 0.002122 | 0.001987 | 0.002041 |
| row_test.test | RUN | 0.602173 | 2.057339 | 2.704892 | 0.001940 | 0.002187 | 0.002142 |
| row_mat_test.test | RUN | 0.393435 | 0.938638 | 1.240936 | 0.002152 | 0.002067 | 0.002089 |
| transpose_test.test | RUN | 0.472193 | 1.425509 | 1.674009 | 0.001810 | 0.001994 | 0.001943 |
| translation_test.test | RUN | 0.363221 | 0.890983 | 1.289669 | 0.001967 | 0.002247 | 0.001754 |
| translation_mat_test.test | RUN | 0.414536 | 0.925433 | 1.360323 | 0.001832 | 0.002130 | 0.001662 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.140767 | 0.279263 | 0.414078 | — | — | — |
| swizzle2_test2.test | RUN | 0.175537 | 0.388266 | 0.522777 | 0.001866 | 0.001947 | 0.001643 |
| swizzle2_test3.test | RUN | 0.172741 | 0.406657 | 0.522529 | 0.001534 | 0.002136 | 0.001776 |
| swizzle2_test4.test | RUN | 0.175234 | 0.389379 | 0.507062 | 0.001752 | 0.002234 | 0.001863 |
| swizzle2_test.test | RUN | 0.553569 | 1.081660 | 1.743510 | 0.002130 | 0.002196 | 0.002106 |
| swizzle3_test2.test | RUN | 0.197218 | 0.416056 | 0.618588 | 0.002085 | 0.002233 | 0.002183 |
| swizzle3_test3.test | RUN | 0.194115 | 0.411378 | 0.593781 | 0.002249 | 0.002197 | 0.002056 |
| swizzle3_test4.test | RUN | 0.194212 | 0.417163 | 0.598848 | 0.001744 | 0.002202 | 0.001902 |
| swizzle3_test.test | RUN | 0.537586 | 1.087590 | 1.794492 | 0.001897 | 0.002157 | 0.002044 |
| swizzle4_test2.test | RUN | 0.330463 | 0.602116 | 1.050027 | 0.001902 | 0.002094 | 0.002181 |
| swizzle4_test3.test | RUN | 0.330364 | 0.608331 | 1.047523 | 0.001800 | 0.002026 | 0.001927 |
| swizzle4_test4.test | RUN | 0.332021 | 0.610024 | 0.931558 | 0.001858 | 0.002142 | 0.002062 |
| swizzle4_test.test | RUN | 0.547326 | 1.183273 | 1.870917 | 0.001942 | 0.002170 | 0.002168 |
| deduce_scalar_test.test | COMPILE | 0.027850 | 0.058890 | 0.094052 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.214584 | 0.462806 | 0.680008 | 0.002070 | 0.001852 | 0.001907 |
| deduce_scalar_mv_test.test | RUN | 0.256152 | 0.530462 | 0.751372 | 0.001884 | 0.001914 | 0.002122 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.023441 | 0.039417 | 0.068943 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.025084 | 0.052322 | 0.074364 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.023935 | 0.053587 | 0.075945 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.024860 | 0.050737 | 0.075513 | — | — | — |
| interop_test.test | RUN | 0.253276 | 0.586071 | 1.091355 | 0.000981 | 0.000786 | 0.001519 |
| transform_test.test | RUN | 0.439757 | 0.972415 | 1.651441 | 0.001545 | 0.001627 | 0.001446 |
| projection_test.test | RUN | 0.334399 | 0.759738 | 0.961381 | 0.001542 | 0.001689 | 0.001512 |
| scalar_traits_test.test | COMPILE | 0.025782 | 0.054433 | 0.083426 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.918× | 0.910×, 0.926× | 0.999× |
| clang | 0.979× | 0.955×, 1.002× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001253s | 0.001273s | 0.001256s | byte equality observed |
| access_q_test.test | 10 | 0.001316s | 0.001297s | 0.001240s | byte equality observed |
| access_v_test.test | 10 | 0.001283s | 0.001291s | 0.001270s | byte equality observed |
| assign_test.test | 10 | 0.001274s | 0.001279s | 0.001252s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001332s | 0.001287s | 0.001312s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001252s | 0.001305s | 0.001261s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001283s | 0.001286s | 0.001296s | byte equality observed |
| col_mat_test.test | 10 | 0.001267s | 0.001275s | 0.001314s | byte equality observed |
| col_test.test | 10 | 0.001286s | 0.001233s | 0.001251s | byte equality observed |
| conjugate_test.test | 10 | 0.001270s | 0.001247s | 0.001285s | byte equality observed |
| convert_to_test.test | 10 | 0.001286s | 0.001253s | 0.001265s | byte equality observed |
| cross_test.test | 10 | 0.001311s | 0.001272s | 0.001272s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001279s | 0.001286s | 0.001294s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001292s | 0.001259s | 0.001294s | byte equality observed |
| del_col_test.test | 10 | 0.001285s | 0.001310s | 0.001285s | byte equality observed |
| del_row_col_test.test | 10 | 0.001269s | 0.001260s | 0.001269s | byte equality observed |
| del_row_test.test | 10 | 0.001294s | 0.001258s | 0.001310s | byte equality observed |
| determinant_test.test | 10 | 0.001310s | 0.001276s | 0.001318s | byte equality observed |
| diag_mat_test.test | 10 | 0.001280s | 0.001299s | 0.001285s | byte equality observed |
| diag_test.test | 10 | 0.001269s | 0.001277s | 0.001299s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001259s | 0.001301s | 0.001285s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001271s | 0.001269s | 0.001326s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001291s | 0.001259s | 0.001275s | byte equality observed |
| div_ms_test.test | 10 | 0.001331s | 0.001298s | 0.001301s | byte equality observed |
| div_qs_test.test | 10 | 0.001263s | 0.001269s | 0.001289s | byte equality observed |
| div_vs_test.test | 10 | 0.001272s | 0.001241s | 0.001290s | byte equality observed |
| dot_qq_test.test | 10 | 0.001270s | 0.001286s | 0.001277s | byte equality observed |
| dot_vv_test.test | 10 | 0.001267s | 0.001249s | 0.001315s | byte equality observed |
| eq_mm_test.test | 10 | 0.001304s | 0.001252s | 0.001268s | byte equality observed |
| eq_qq_test.test | 10 | 0.001278s | 0.001246s | 0.001312s | byte equality observed |
| eq_vv_test.test | 10 | 0.001267s | 0.001248s | 0.001253s | byte equality observed |
| identity_mat_test.test | 10 | 0.001259s | 0.001290s | 0.001266s | byte equality observed |
| identity_quat_test.test | 10 | 0.001268s | 0.001288s | 0.001289s | byte equality observed |
| interop_test.test | 10 | 0.000612s | 0.000600s | 0.001248s | byte equality observed |
| inverse_m_test.test | 10 | 0.001350s | 0.001309s | 0.001369s | byte equality observed |
| inverse_q_test.test | 10 | 0.001302s | 0.001255s | 0.001265s | byte equality observed |
| mag_q_test.test | 10 | 0.001252s | 0.001243s | 0.001272s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001270s | 0.001217s | 0.001271s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001257s | 0.001276s | 0.001290s | byte equality observed |
| mag_v_test.test | 10 | 0.001268s | 0.001286s | 0.001262s | byte equality observed |
| mat_index_test.test | 10 | 0.001281s | 0.001293s | 0.001308s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001314s | 0.001274s | 0.001292s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001266s | 0.001274s | 0.001256s | byte equality observed |
| math_test.test | 9 | 0.001944s | 0.001887s | 0.001707s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001263s | 0.001261s | 0.001277s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001272s | 0.001265s | 0.001269s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001268s | 0.001264s | 0.001329s | byte equality observed |
| minus_m_test.test | 10 | 0.001271s | 0.001321s | 0.001281s | byte equality observed |
| minus_mm_test.test | 10 | 0.001276s | 0.001310s | 0.001330s | byte equality observed |
| minus_q_test.test | 10 | 0.001282s | 0.001282s | 0.001303s | byte equality observed |
| minus_qq_test.test | 10 | 0.001290s | 0.001277s | 0.001293s | byte equality observed |
| minus_v_test.test | 10 | 0.001272s | 0.001319s | 0.001280s | byte equality observed |
| minus_vv_test.test | 10 | 0.001263s | 0.001278s | 0.001269s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001287s | 0.001279s | 0.001284s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001260s | 0.001234s | 0.001263s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001271s | 0.001266s | 0.001265s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001274s | 0.001240s | 0.001276s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001258s | 0.001285s | 0.001289s | byte equality observed |
| mul_mm_test.test | 10 | 0.001286s | 0.001307s | 0.001311s | byte equality observed |
| mul_ms_test.test | 10 | 0.001296s | 0.001263s | 0.001289s | byte equality observed |
| mul_mv_test.test | 10 | 0.001300s | 0.001280s | 0.001296s | byte equality observed |
| mul_qq_test.test | 9 | 0.001284s | 0.001306s | 0.001270s | byte equality observed |
| mul_qs_test.test | 10 | 0.001339s | 0.001277s | 0.001300s | byte equality observed |
| mul_qv_test.test | 10 | 0.001265s | 0.001296s | 0.001331s | byte equality observed |
| mul_sm_test.test | 10 | 0.001250s | 0.001285s | 0.001310s | byte equality observed |
| mul_sv_test.test | 10 | 0.001261s | 0.001304s | 0.001296s | byte equality observed |
| mul_vm_test.test | 10 | 0.001269s | 0.001299s | 0.001351s | byte equality observed |
| mul_vs_test.test | 10 | 0.001277s | 0.001249s | 0.001370s | byte equality observed |
| neg_col_test.test | 10 | 0.001265s | 0.001270s | 0.001362s | byte equality observed |
| neg_row_test.test | 10 | 0.001287s | 0.001301s | 0.001415s | byte equality observed |
| normalize_q_test.test | 10 | 0.001278s | 0.001322s | 0.001440s | byte equality observed |
| normalize_v_test.test | 10 | 0.001269s | 0.001276s | 0.001400s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001259s | 0.001298s | 0.001387s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001253s | 0.001276s | 0.001440s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001282s | 0.001327s | 0.001464s | byte equality observed |
| plus_mm_test.test | 10 | 0.001296s | 0.001286s | 0.001463s | byte equality observed |
| plus_qq_test.test | 10 | 0.001247s | 0.001268s | 0.001430s | byte equality observed |
| plus_vv_test.test | 10 | 0.001270s | 0.001331s | 0.001464s | byte equality observed |
| projection_test.test | 7 | 0.001264s | 0.001285s | 0.001463s | byte equality observed |
| quat_traits_array_test.test | 9 | 0.001250s | 0.001309s | 0.001448s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001263s | 0.001254s | 0.001446s | byte equality observed |
| rot_mat_test.test | 1 | 0.047991s | 0.033465s | 0.044509s | byte equality observed |
| rot_quat_test.test | 10 | 0.001218s | 0.001205s | 0.001435s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001231s | 0.001275s | 0.001476s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001272s | 0.001302s | 0.001425s | byte equality observed |
| roty_mat_test.test | 10 | 0.001339s | 0.001302s | 0.001494s | byte equality observed |
| roty_quat_test.test | 10 | 0.001316s | 0.001316s | 0.001446s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001313s | 0.001365s | 0.001486s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001319s | 0.001334s | 0.001480s | byte equality observed |
| row_mat_test.test | 10 | 0.001291s | 0.001388s | 0.001472s | byte equality observed |
| row_test.test | 10 | 0.001357s | 0.001405s | 0.001467s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001387s | 0.001414s | 0.001463s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001394s | 0.001423s | 0.001461s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001414s | 0.001433s | 0.001448s | byte equality observed |
| slerp_test.test | 2 | 0.022034s | 0.017435s | 0.018925s | byte equality observed |
| swap_cols_test.test | 10 | 0.001427s | 0.001481s | 0.001445s | byte equality observed |
| swap_rows_test.test | 10 | 0.001419s | 0.001457s | 0.001421s | byte equality observed |
| swizzle2_test.test | 10 | 0.001435s | 0.001466s | 0.001418s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001464s | 0.001468s | 0.001485s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001459s | 0.001468s | 0.001462s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001465s | 0.001465s | 0.001454s | byte equality observed |
| swizzle3_test.test | 10 | 0.001443s | 0.001486s | 0.001434s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001449s | 0.001441s | 0.001439s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001486s | 0.001427s | 0.001448s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001464s | 0.001476s | 0.001473s | byte equality observed |
| swizzle4_test.test | 10 | 0.001452s | 0.001445s | 0.001482s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001464s | 0.001463s | 0.001475s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001472s | 0.001475s | 0.001462s | byte equality observed |
| swizzle4_test4.test | 8 | 0.001475s | 0.001463s | 0.001471s | byte equality observed |
| to_string_test.test | 10 | 0.001515s | 0.001506s | 0.001501s | byte equality observed |
| transform_test.test | 10 | 0.001488s | 0.001456s | 0.001471s | byte equality observed |
| translation_mat_test.test | 10 | 0.001473s | 0.001464s | 0.001484s | byte equality observed |
| translation_test.test | 10 | 0.001456s | 0.001494s | 0.001457s | byte equality observed |
| transpose_test.test | 10 | 0.001451s | 0.001438s | 0.001455s | byte equality observed |
| vec_index_test.test | 10 | 0.001462s | 0.001475s | 0.001458s | byte equality observed |
| vec_register_test.test | 10 | 0.001472s | 0.001456s | 0.001468s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001482s | 0.001460s | 0.001500s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001457s | 0.001455s | 0.001471s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001475s | 0.001478s | 0.001456s | byte equality observed |
| zero_mat_test.test | 10 | 0.001450s | 0.001443s | 0.001493s | byte equality observed |
| zero_quat_test.test | 10 | 0.001459s | 0.001481s | 0.001462s | byte equality observed |
| zero_vec_test.test | 10 | 0.001479s | 0.001452s | 0.001458s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
