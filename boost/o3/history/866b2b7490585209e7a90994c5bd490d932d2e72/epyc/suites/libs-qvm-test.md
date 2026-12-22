# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.346197 | 0.898176 | 1.169452 | 0.002624 | 0.002344 | 0.002352 |
| mat_traits_array_test.test | RUN | 0.281447 | 0.903448 | 0.928431 | 0.001657 | 0.001988 | 0.001649 |
| mat_traits_std_array_test.test | RUN | 0.276526 | 0.720670 | 0.984835 | 0.001844 | 0.001766 | 0.001560 |
| vec_traits_array_test.test | RUN | 0.242688 | 0.693189 | 0.801888 | 0.001771 | 0.001839 | 0.001837 |
| vec_traits_gnuc_test.test | RUN | 0.437001 | 0.875008 | 1.599185 | 0.001891 | 0.002070 | 0.001682 |
| vec_traits_std_array_test.test | RUN | 0.240660 | 0.540282 | 0.777906 | 0.001928 | 0.002040 | 0.001671 |
| quat_traits_array_test.test | RUN | 0.235713 | 0.699081 | 0.792824 | 0.001850 | 0.001676 | 0.001607 |
| quat_traits_std_array_test.test | RUN | 0.235859 | 0.538881 | 0.819241 | 0.001754 | 0.001788 | 0.001868 |
| access_m_test.test | RUN | 0.374429 | 1.316761 | 1.777272 | 0.001846 | 0.002098 | 0.001716 |
| access_m_fail1.test | COMPILE_FAIL | 0.037862 | 0.061220 | 0.124714 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.037689 | 0.057100 | 0.125534 | — | — | — |
| access_q_test.test | RUN | 0.316921 | 0.675458 | 0.962526 | 0.002028 | 0.001776 | 0.001921 |
| access_q_fail.test | COMPILE_FAIL | 0.028076 | 0.049115 | 0.093914 | — | — | — |
| access_v_test.test | RUN | 0.310765 | 0.726634 | 1.001507 | 0.001799 | 0.002055 | 0.001714 |
| access_v_fail1.test | COMPILE_FAIL | 0.025061 | 0.044132 | 0.085640 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.025206 | 0.044315 | 0.084847 | — | — | — |
| assign_test.test | RUN | 0.468018 | 1.105493 | 1.781974 | 0.001822 | 0.002112 | 0.001904 |
| to_string_test.test | RUN | 0.561498 | 1.747088 | 9.891632 | 0.001525 | 0.002034 | 0.002016 |
| cmp_vv_test.test | RUN | 0.393235 | 0.915435 | 1.288457 | 0.001941 | 0.002040 | 0.001749 |
| cross_test.test | RUN | 0.383322 | 0.835107 | 1.289686 | 0.001955 | 0.002005 | 0.001592 |
| div_eq_vs_test.test | RUN | 0.351385 | 0.760418 | 1.203243 | 0.001882 | 0.002104 | 0.001714 |
| div_vs_test.test | RUN | 0.369532 | 0.921909 | 1.341817 | 0.001826 | 0.002148 | 0.001645 |
| dot_vv_test.test | RUN | 0.361789 | 0.832688 | 1.255234 | 0.002056 | 0.001910 | 0.001645 |
| eq_vv_test.test | RUN | 0.375358 | 0.906329 | 1.275838 | 0.001711 | 0.001937 | 0.001915 |
| mag_v_test.test | RUN | 0.354220 | 0.771116 | 1.143178 | 0.001928 | 0.001772 | 0.001671 |
| mag_sqr_v_test.test | RUN | 0.352436 | 0.746903 | 1.140852 | 0.001706 | 0.002046 | 0.001582 |
| minus_v_test.test | RUN | 0.361193 | 0.882773 | 1.187185 | 0.001829 | 0.002146 | 0.001918 |
| minus_eq_vv_test.test | RUN | 0.352549 | 0.860710 | 1.256124 | 0.001810 | 0.002146 | 0.001700 |
| minus_vv_test.test | RUN | 0.371266 | 0.942254 | 1.313516 | 0.001878 | 0.001846 | 0.001726 |
| mul_eq_vs_test.test | RUN | 0.353800 | 0.749465 | 1.185263 | 0.002002 | 0.002154 | 0.001855 |
| mul_vs_test.test | RUN | 0.368940 | 0.938486 | 1.354698 | 0.001742 | 0.002202 | 0.001824 |
| mul_sv_test.test | RUN | 0.366609 | 0.929877 | 1.359503 | 0.001724 | 0.002238 | 0.001665 |
| mul_vm_test.test | RUN | 0.510889 | 1.653674 | 1.844682 | 0.001634 | 0.001682 | 0.001649 |
| normalize_v_test.test | RUN | 0.373296 | 1.135272 | 1.359261 | 0.001864 | 0.001970 | 0.001382 |
| plus_eq_vv_test.test | RUN | 0.361236 | 0.896887 | 1.288924 | 0.001966 | 0.001734 | 0.001700 |
| plus_vv_test.test | RUN | 0.364532 | 0.935012 | 1.308455 | 0.001469 | 0.002119 | 0.001908 |
| scalar_cast_v_test.test | RUN | 0.345786 | 0.693032 | 1.085667 | 0.001802 | 0.001978 | 0.001584 |
| vec_index_test.test | RUN | 0.304752 | 0.703675 | 1.046984 | 0.001984 | 0.001918 | 0.001642 |
| vec_register_test.test | RUN | 0.201393 | 0.642872 | 0.750735 | 0.001802 | 0.001746 | 0.001636 |
| cmp_mm_test.test | RUN | 0.614412 | 2.008558 | 2.546482 | 0.001940 | 0.001816 | 0.002058 |
| determinant_test.test | RUN | 0.423002 | 1.056493 | 1.415572 | 0.001899 | 0.002018 | 0.002018 |
| div_eq_ms_test.test | RUN | 0.433158 | 0.959321 | 1.639621 | 0.002053 | 0.001605 | 0.001886 |
| div_ms_test.test | RUN | 0.490959 | 1.478798 | 1.956920 | 0.002200 | 0.002152 | 0.002039 |
| eq_mm_test.test | RUN | 0.606978 | 1.875985 | 2.404897 | 0.002105 | 0.001881 | 0.001804 |
| minus_m_test.test | RUN | 0.484461 | 1.503562 | 1.855275 | 0.001922 | 0.002113 | 0.002048 |
| minus_eq_mm_test.test | RUN | 0.463623 | 1.396392 | 1.751894 | 0.001767 | 0.001690 | 0.001635 |
| minus_mm_test.test | RUN | 0.494949 | 1.802889 | 2.079071 | 0.002049 | 0.002150 | 0.002094 |
| mul_eq_mm_test.test | RUN | 0.429627 | 1.306763 | 1.576728 | 0.002009 | 0.001931 | 0.001983 |
| mul_eq_ms_test.test | RUN | 0.424114 | 0.969129 | 1.674932 | 0.001844 | 0.002008 | 0.001865 |
| mul_mm_test.test | RUN | 0.614701 | 2.900821 | 2.542446 | 0.002100 | 0.001860 | 0.002032 |
| mul_ms_test.test | RUN | 0.507514 | 1.535586 | 2.008366 | 0.002493 | 0.002136 | 0.001876 |
| mul_sm_test.test | RUN | 0.499226 | 1.533360 | 2.013509 | 0.002027 | 0.001931 | 0.002027 |
| mul_mv_test.test | RUN | 0.519257 | 1.674412 | 2.000963 | 0.002019 | 0.001743 | 0.001932 |
| inverse_m_test.test | RUN | 0.673315 | 2.955725 | 2.700823 | 0.002098 | 0.001899 | 0.001899 |
| plus_eq_mm_test.test | RUN | 0.442696 | 1.417824 | 1.736588 | 0.001946 | 0.002034 | 0.001920 |
| plus_mm_test.test | RUN | 0.498512 | 1.763005 | 2.071866 | 0.002071 | 0.001918 | 0.001844 |
| scalar_cast_m_test.test | RUN | 0.395210 | 0.805626 | 1.320908 | 0.001792 | 0.002067 | 0.001817 |
| mat_index_test.test | RUN | 0.326042 | 0.760351 | 1.105140 | 0.002026 | 0.001925 | 0.001932 |
| cmp_qq_test.test | RUN | 0.350586 | 0.711886 | 1.104682 | 0.002031 | 0.001701 | 0.001585 |
| conjugate_test.test | RUN | 0.347724 | 0.727287 | 1.108728 | 0.001984 | 0.002079 | 0.001578 |
| normalize_q_test.test | RUN | 0.355780 | 0.808522 | 1.202782 | 0.002082 | 0.001751 | 0.001914 |
| div_eq_qs_test.test | RUN | 0.341203 | 0.687178 | 1.104004 | 0.002059 | 0.001928 | 0.002099 |
| div_qs_test.test | RUN | 0.343032 | 0.738088 | 1.165870 | 0.002193 | 0.002016 | 0.001776 |
| dot_qq_test.test | RUN | 0.352776 | 0.681356 | 1.187292 | 0.002180 | 0.002052 | 0.002012 |
| eq_qq_test.test | RUN | 0.354452 | 0.737155 | 1.141433 | 0.001983 | 0.002028 | 0.001998 |
| inverse_q_test.test | RUN | 0.416034 | 0.972800 | 1.457645 | 0.001959 | 0.002109 | 0.001938 |
| mag_q_test.test | RUN | 0.348911 | 0.730643 | 1.154109 | 0.001895 | 0.001949 | 0.001571 |
| mag_sqr_q_test.test | RUN | 0.346921 | 0.725308 | 1.154120 | 0.002142 | 0.002048 | 0.001579 |
| minus_q_test.test | RUN | 0.350663 | 0.715318 | 1.122648 | 0.002054 | 0.002078 | 0.001934 |
| minus_eq_qq_test.test | RUN | 0.345856 | 0.709923 | 1.116061 | 0.001958 | 0.001912 | 0.001907 |
| minus_qq_test.test | RUN | 0.347396 | 0.741130 | 1.175803 | 0.002116 | 0.002070 | 0.001802 |
| mul_eq_qs_test.test | RUN | 0.344779 | 0.685739 | 1.165351 | 0.002156 | 0.002114 | 0.001790 |
| mul_qs_test.test | RUN | 0.349022 | 0.720748 | 1.159696 | 0.002042 | 0.002070 | 0.001917 |
| mul_qv_test.test | RUN | 0.429932 | 0.993410 | 1.519888 | 0.001988 | 0.001904 | 0.002024 |
| mul_qq_test.test | RUN | 0.425280 | 1.009795 | 1.461822 | 0.002030 | 0.002044 | 0.001741 |
| mul_eq_qq_test.test | RUN | 0.431170 | 1.007165 | 1.393758 | 0.001915 | 0.002067 | 0.001586 |
| plus_eq_qq_test.test | RUN | 0.343051 | 0.732691 | 1.108072 | 0.001926 | 0.001825 | 0.001907 |
| plus_qq_test.test | RUN | 0.355083 | 0.722665 | 1.141260 | 0.001922 | 0.002034 | 0.001955 |
| scalar_cast_q_test.test | RUN | 0.347764 | 0.674659 | 1.125839 | 0.002143 | 0.002014 | 0.001994 |
| slerp_test.test | RUN | 0.369816 | 1.389542 | 1.300923 | 0.024747 | 0.019896 | 0.021183 |
| convert_to_test.test | RUN | 0.503862 | 1.287252 | 2.034831 | 0.002223 | 0.001909 | 0.001887 |
| rot_mat_test.test | RUN | 0.857339 | 5.708626 | 5.897049 | 0.070645 | 0.053805 | 0.050174 |
| rot_quat_test.test | RUN | 0.422037 | 1.184753 | 1.484765 | 0.002076 | 0.002213 | 0.001972 |
| rotx_mat_test.test | RUN | 0.431891 | 1.569041 | 1.897018 | 0.001697 | 0.002028 | 0.002010 |
| rotx_quat_test.test | RUN | 0.419219 | 1.025029 | 1.372527 | 0.001902 | 0.001954 | 0.002003 |
| roty_mat_test.test | RUN | 0.463907 | 1.553392 | 1.735665 | 0.002122 | 0.001951 | 0.001882 |
| roty_quat_test.test | RUN | 0.417702 | 0.997235 | 1.397079 | 0.001998 | 0.002059 | 0.001944 |
| rotz_mat_test.test | RUN | 0.474666 | 1.737518 | 1.975999 | 0.001900 | 0.001924 | 0.002051 |
| rotz_quat_test.test | RUN | 0.419153 | 0.972328 | 1.241960 | 0.002016 | 0.001996 | 0.001971 |
| zero_vec_test.test | RUN | 0.361054 | 0.868895 | 1.148998 | 0.002050 | 0.001988 | 0.001982 |
| zero_mat_test.test | RUN | 0.455366 | 1.418541 | 1.666912 | 0.001845 | 0.001802 | 0.002049 |
| zero_quat_test.test | RUN | 0.357624 | 0.704115 | 1.176227 | 0.001813 | 0.001708 | 0.001861 |
| identity_mat_test.test | RUN | 0.419574 | 1.087206 | 1.422493 | 0.002094 | 0.001762 | 0.001979 |
| identity_quat_test.test | RUN | 0.342460 | 0.688736 | 1.134099 | 0.001962 | 0.002061 | 0.002006 |
| col_test.test | RUN | 0.664398 | 2.216724 | 3.177797 | 0.001781 | 0.001625 | 0.002048 |
| col_mat_test.test | RUN | 0.444985 | 0.985838 | 1.559430 | 0.001869 | 0.002000 | 0.002035 |
| neg_col_test.test | RUN | 0.511484 | 1.395341 | 1.955687 | 0.001514 | 0.002034 | 0.002068 |
| neg_row_test.test | RUN | 0.503845 | 1.451604 | 1.942327 | 0.001978 | 0.001780 | 0.002016 |
| del_col_test.test | RUN | 0.518927 | 1.564191 | 1.946747 | 0.002148 | 0.001950 | 0.001954 |
| del_row_test.test | RUN | 0.509782 | 1.533971 | 2.009157 | 0.002046 | 0.002022 | 0.002056 |
| del_row_col_test.test | RUN | 0.729987 | 2.905155 | 3.707643 | 0.002010 | 0.002014 | 0.001608 |
| swap_cols_test.test | RUN | 0.857354 | 3.855932 | 4.444382 | 0.001812 | 0.002080 | 0.001866 |
| swap_rows_test.test | RUN | 0.907224 | 4.092786 | 4.437166 | 0.001787 | 0.002129 | 0.001982 |
| diag_test.test | RUN | 0.429322 | 1.061739 | 1.646548 | 0.002012 | 0.001978 | 0.001942 |
| diag_mat_test.test | RUN | 0.451550 | 1.044875 | 1.639465 | 0.001885 | 0.001785 | 0.001943 |
| row_test.test | RUN | 0.678470 | 2.175127 | 3.147296 | 0.001785 | 0.001939 | 0.002144 |
| row_mat_test.test | RUN | 0.465139 | 0.948678 | 1.457039 | 0.001920 | 0.001807 | 0.002069 |
| transpose_test.test | RUN | 0.502478 | 1.511949 | 2.018721 | 0.001760 | 0.001667 | 0.002010 |
| translation_test.test | RUN | 0.403555 | 0.963305 | 1.496424 | 0.001702 | 0.001969 | 0.002058 |
| translation_mat_test.test | RUN | 0.448065 | 0.982934 | 1.645516 | 0.001843 | 0.001818 | 0.002038 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.153246 | 0.268187 | 0.474853 | — | — | — |
| swizzle2_test2.test | RUN | 0.185303 | 0.399631 | 0.640311 | 0.002050 | 0.001943 | 0.001880 |
| swizzle2_test3.test | RUN | 0.191942 | 0.401849 | 0.593866 | 0.001728 | 0.001774 | 0.002036 |
| swizzle2_test4.test | RUN | 0.185169 | 0.399495 | 0.602049 | 0.001714 | 0.001937 | 0.001976 |
| swizzle2_test.test | RUN | 0.597629 | 1.159063 | 2.104620 | 0.002058 | 0.001957 | 0.001813 |
| swizzle3_test2.test | RUN | 0.212009 | 0.439707 | 0.679264 | 0.001940 | 0.002122 | 0.001946 |
| swizzle3_test3.test | RUN | 0.211959 | 0.447286 | 0.734953 | 0.001756 | 0.001967 | 0.002117 |
| swizzle3_test4.test | RUN | 0.210062 | 0.422797 | 0.687486 | 0.001932 | 0.001956 | 0.001848 |
| swizzle3_test.test | RUN | 0.586058 | 1.176573 | 2.049275 | 0.001844 | 0.001926 | 0.002055 |
| swizzle4_test2.test | RUN | 0.351764 | 0.642233 | 1.237809 | 0.001891 | 0.001972 | 0.002076 |
| swizzle4_test3.test | RUN | 0.348629 | 0.682042 | 1.244325 | 0.001742 | 0.001911 | 0.001846 |
| swizzle4_test4.test | RUN | 0.371859 | 0.632721 | 1.231726 | 0.002050 | 0.001875 | 0.001864 |
| swizzle4_test.test | RUN | 0.602941 | 1.307771 | 2.255018 | 0.001856 | 0.001970 | 0.001938 |
| deduce_scalar_test.test | COMPILE | 0.027542 | 0.060350 | 0.106905 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.226512 | 0.495402 | 0.698197 | 0.001788 | 0.001905 | 0.002044 |
| deduce_scalar_mv_test.test | RUN | 0.276021 | 0.547378 | 0.966170 | 0.001967 | 0.001900 | 0.002102 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.025089 | 0.037442 | 0.072080 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.028661 | 0.056020 | 0.085758 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.025387 | 0.054285 | 0.082313 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.024600 | 0.051084 | 0.085881 | — | — | — |
| interop_test.test | RUN | 0.281421 | 0.613112 | 1.269696 | 0.000873 | 0.000595 | 0.001387 |
| transform_test.test | RUN | 0.488826 | 1.016693 | 1.838943 | 0.001634 | 0.001464 | 0.001312 |
| projection_test.test | RUN | 0.356928 | 0.766340 | 1.185575 | 0.001516 | 0.001413 | 0.001420 |
| scalar_traits_test.test | COMPILE | 0.028365 | 0.058311 | 0.090971 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.926× | 0.941×, 0.910× | 0.998× |
| clang | 0.995×† | 0.965×, 1.026× | 1.082× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001188s | 0.001224s | 0.001172s | byte equality observed |
| access_q_test.test | 10 | 0.001228s | 0.001238s | 0.001284s | byte equality observed |
| access_v_test.test | 10 | 0.001218s | 0.001197s | 0.001248s | byte equality observed |
| assign_test.test | 10 | 0.001201s | 0.001212s | 0.001249s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001238s | 0.001205s | 0.001269s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001233s | 0.001209s | 0.001220s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001216s | 0.001216s | 0.001179s | byte equality observed |
| col_mat_test.test | 10 | 0.001219s | 0.001266s | 0.001229s | byte equality observed |
| col_test.test | 10 | 0.001230s | 0.001216s | 0.001245s | byte equality observed |
| conjugate_test.test | 10 | 0.001192s | 0.001245s | 0.001215s | byte equality observed |
| convert_to_test.test | 10 | 0.001212s | 0.001263s | 0.001242s | byte equality observed |
| cross_test.test | 10 | 0.001234s | 0.001254s | 0.001236s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001241s | 0.001248s | 0.001233s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001241s | 0.001263s | 0.001260s | byte equality observed |
| del_col_test.test | 10 | 0.001274s | 0.001257s | 0.001251s | byte equality observed |
| del_row_col_test.test | 10 | 0.001218s | 0.001207s | 0.001235s | byte equality observed |
| del_row_test.test | 10 | 0.001205s | 0.001186s | 0.001264s | byte equality observed |
| determinant_test.test | 10 | 0.001255s | 0.001217s | 0.001268s | byte equality observed |
| diag_mat_test.test | 10 | 0.001223s | 0.001219s | 0.001267s | byte equality observed |
| diag_test.test | 8 | 0.001219s | 0.001259s | 0.001225s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001230s | 0.001238s | 0.001222s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001203s | 0.001218s | 0.001217s | byte equality observed |
| div_eq_vs_test.test | 7 | 0.001207s | 0.001269s | 0.001221s | byte equality observed |
| div_ms_test.test | 10 | 0.001195s | 0.001243s | 0.001240s | byte equality observed |
| div_qs_test.test | 10 | 0.001195s | 0.001235s | 0.001178s | byte equality observed |
| div_vs_test.test | 10 | 0.001218s | 0.001213s | 0.001177s | byte equality observed |
| dot_qq_test.test | 10 | 0.001206s | 0.001230s | 0.001224s | byte equality observed |
| dot_vv_test.test | 10 | 0.001230s | 0.001253s | 0.001243s | byte equality observed |
| eq_mm_test.test | 10 | 0.001204s | 0.001202s | 0.001214s | byte equality observed |
| eq_qq_test.test | 10 | 0.001238s | 0.001212s | 0.001263s | byte equality observed |
| eq_vv_test.test | 10 | 0.001191s | 0.001198s | 0.001244s | byte equality observed |
| identity_mat_test.test | 10 | 0.001197s | 0.001192s | 0.001218s | byte equality observed |
| identity_quat_test.test | 10 | 0.001206s | 0.001223s | 0.001217s | byte equality observed |
| interop_test.test | 10 | 0.000589s | 0.000567s | 0.001200s | byte equality observed |
| inverse_m_test.test | 10 | 0.001303s | 0.001249s | 0.001281s | byte equality observed |
| inverse_q_test.test | 10 | 0.001210s | 0.001236s | 0.001232s | byte equality observed |
| mag_q_test.test | 10 | 0.001203s | 0.001239s | 0.001191s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001237s | 0.001275s | 0.001257s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001204s | 0.001266s | 0.001244s | byte equality observed |
| mag_v_test.test | 10 | 0.001237s | 0.001240s | 0.001246s | byte equality observed |
| mat_index_test.test | 10 | 0.001216s | 0.001191s | 0.001252s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001249s | 0.001164s | 0.001216s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001180s | 0.001184s | 0.001193s | byte equality observed |
| math_test.test | 9 | 0.001868s | 0.001780s | 0.001624s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001173s | 0.001183s | 0.001203s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001253s | 0.001197s | 0.001170s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001227s | 0.001218s | 0.001236s | byte equality observed |
| minus_m_test.test | 10 | 0.001211s | 0.001219s | 0.001222s | byte equality observed |
| minus_mm_test.test | 10 | 0.001238s | 0.001233s | 0.001210s | byte equality observed |
| minus_q_test.test | 10 | 0.001258s | 0.001248s | 0.001187s | byte equality observed |
| minus_qq_test.test | 10 | 0.001238s | 0.001238s | 0.001233s | byte equality observed |
| minus_v_test.test | 10 | 0.001210s | 0.001248s | 0.001212s | byte equality observed |
| minus_vv_test.test | 10 | 0.001214s | 0.001211s | 0.001202s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001282s | 0.001216s | 0.001210s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001242s | 0.001235s | 0.001249s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001229s | 0.001225s | 0.001265s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001183s | 0.001209s | 0.001216s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001215s | 0.001287s | 0.001273s | byte equality observed |
| mul_mm_test.test | 10 | 0.001217s | 0.001230s | 0.001237s | byte equality observed |
| mul_ms_test.test | 10 | 0.001249s | 0.001258s | 0.001273s | byte equality observed |
| mul_mv_test.test | 10 | 0.001198s | 0.001205s | 0.001248s | byte equality observed |
| mul_qq_test.test | 10 | 0.001219s | 0.001222s | 0.001235s | byte equality observed |
| mul_qs_test.test | 10 | 0.001204s | 0.001205s | 0.001245s | byte equality observed |
| mul_qv_test.test | 10 | 0.001222s | 0.001250s | 0.001264s | byte equality observed |
| mul_sm_test.test | 10 | 0.001223s | 0.001220s | 0.001312s | byte equality observed |
| mul_sv_test.test | 10 | 0.001245s | 0.001199s | 0.001297s | byte equality observed |
| mul_vm_test.test | 8 | 0.001226s | 0.001195s | 0.001308s | byte equality observed |
| mul_vs_test.test | 10 | 0.001198s | 0.001228s | 0.001324s | byte equality observed |
| neg_col_test.test | 10 | 0.001220s | 0.001184s | 0.001312s | byte equality observed |
| neg_row_test.test | 10 | 0.001203s | 0.001247s | 0.001306s | byte equality observed |
| normalize_q_test.test | 10 | 0.001233s | 0.001237s | 0.001302s | byte equality observed |
| normalize_v_test.test | 10 | 0.001222s | 0.001256s | 0.001361s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001221s | 0.001224s | 0.001273s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001237s | 0.001215s | 0.001318s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001253s | 0.001253s | 0.001333s | byte equality observed |
| plus_mm_test.test | 10 | 0.001220s | 0.001213s | 0.001359s | byte equality observed |
| plus_qq_test.test | 10 | 0.001256s | 0.001215s | 0.001345s | byte equality observed |
| plus_vv_test.test | 10 | 0.001254s | 0.001202s | 0.001344s | byte equality observed |
| projection_test.test | 10 | 0.001235s | 0.001201s | 0.001327s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001221s | 0.001253s | 0.001342s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001200s | 0.001180s | 0.001315s | byte equality observed |
| rot_mat_test.test | 1 | 0.045800s | 0.034463s | 0.039345s | byte equality observed |
| rot_quat_test.test | 10 | 0.001136s | 0.001114s | 0.001286s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001129s | 0.001159s | 0.001263s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001203s | 0.001267s | 0.001296s | byte equality observed |
| roty_mat_test.test | 10 | 0.001267s | 0.001250s | 0.001317s | byte equality observed |
| roty_quat_test.test | 10 | 0.001235s | 0.001243s | 0.001330s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001257s | 0.001254s | 0.001368s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001276s | 0.001238s | 0.001352s | byte equality observed |
| row_mat_test.test | 10 | 0.001250s | 0.001211s | 0.001350s | byte equality observed |
| row_test.test | 10 | 0.001275s | 0.001212s | 0.001367s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001275s | 0.001217s | 0.001352s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001232s | 0.001256s | 0.001311s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001183s | 0.001203s | 0.001314s | byte equality observed |
| slerp_test.test | 2 | 0.016750s | 0.013782s | 0.017049s | byte equality observed |
| swap_cols_test.test | 10 | 0.001124s | 0.001110s | 0.001219s | byte equality observed |
| swap_rows_test.test | 10 | 0.001207s | 0.001172s | 0.001254s | byte equality observed |
| swizzle2_test.test | 10 | 0.001220s | 0.001261s | 0.001346s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001226s | 0.001205s | 0.001348s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001228s | 0.001256s | 0.001455s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001238s | 0.001218s | 0.001426s | byte equality observed |
| swizzle3_test.test | 10 | 0.001300s | 0.001175s | 0.001415s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001208s | 0.001190s | 0.001409s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001214s | 0.001316s | 0.001445s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001254s | 0.001362s | 0.001386s | byte equality observed |
| swizzle4_test.test | 10 | 0.001237s | 0.001365s | 0.001458s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001230s | 0.001378s | 0.001430s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001272s | 0.001383s | 0.001426s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001286s | 0.001455s | 0.001450s | byte equality observed |
| to_string_test.test | 10 | 0.001331s | 0.001541s | 0.001494s | byte equality observed |
| transform_test.test | 10 | 0.001379s | 0.001404s | 0.001441s | byte equality observed |
| translation_mat_test.test | 10 | 0.001334s | 0.001430s | 0.001395s | byte equality observed |
| translation_test.test | 10 | 0.001383s | 0.001449s | 0.001418s | byte equality observed |
| transpose_test.test | 10 | 0.001324s | 0.001369s | 0.001443s | byte equality observed |
| vec_index_test.test | 10 | 0.001341s | 0.001429s | 0.001424s | byte equality observed |
| vec_register_test.test | 8 | 0.001341s | 0.001413s | 0.001495s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001340s | 0.001427s | 0.001448s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001346s | 0.001410s | 0.001446s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001341s | 0.001440s | 0.001452s | byte equality observed |
| zero_mat_test.test | 10 | 0.001341s | 0.001443s | 0.001432s | byte equality observed |
| zero_quat_test.test | 10 | 0.001397s | 0.001367s | 0.001466s | byte equality observed |
| zero_vec_test.test | 10 | 0.001327s | 0.001411s | 0.001460s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
