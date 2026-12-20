# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.349191 | 0.887571 | 1.248897 | 0.002533 | 0.002571 | 0.002594 |
| mat_traits_array_test.test | RUN | 0.275560 | 0.906153 | 0.977398 | 0.001562 | 0.001630 | 0.001793 |
| mat_traits_std_array_test.test | RUN | 0.285053 | 0.697362 | 0.998283 | 0.001890 | 0.001711 | 0.001664 |
| vec_traits_array_test.test | RUN | 0.236089 | 0.683023 | 0.841753 | 0.001665 | 0.001950 | 0.001526 |
| vec_traits_gnuc_test.test | RUN | 0.441254 | 0.882112 | 1.662896 | 0.001709 | 0.002065 | 0.002005 |
| vec_traits_std_array_test.test | RUN | 0.240716 | 0.545493 | 0.814941 | 0.001812 | 0.001912 | 0.001686 |
| quat_traits_array_test.test | RUN | 0.232948 | 0.739169 | 0.814734 | 0.001795 | 0.002029 | 0.001685 |
| quat_traits_std_array_test.test | RUN | 0.232237 | 0.553464 | 0.829449 | 0.001710 | 0.001833 | 0.001895 |
| access_m_test.test | RUN | 0.375742 | 1.360252 | 1.876414 | 0.001836 | 0.001989 | 0.001590 |
| access_m_fail1.test | COMPILE_FAIL | 0.033835 | 0.060612 | 0.134215 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.037308 | 0.058874 | 0.132494 | — | — | — |
| access_q_test.test | RUN | 0.313766 | 0.663505 | 1.017607 | 0.001817 | 0.001833 | 0.002198 |
| access_q_fail.test | COMPILE_FAIL | 0.028760 | 0.050479 | 0.096387 | — | — | — |
| access_v_test.test | RUN | 0.315360 | 0.719510 | 1.074259 | 0.001700 | 0.002168 | 0.002070 |
| access_v_fail1.test | COMPILE_FAIL | 0.025597 | 0.042925 | 0.087698 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.023885 | 0.044091 | 0.088480 | — | — | — |
| assign_test.test | RUN | 0.474464 | 1.136584 | 1.827113 | 0.001575 | 0.002066 | 0.002082 |
| to_string_test.test | RUN | 0.551328 | 1.819384 | 10.360320 | 0.001764 | 0.001950 | 0.002088 |
| cmp_vv_test.test | RUN | 0.378023 | 0.883861 | 1.296896 | 0.001680 | 0.001728 | 0.002022 |
| cross_test.test | RUN | 0.383556 | 0.837189 | 1.344533 | 0.001828 | 0.001922 | 0.001832 |
| div_eq_vs_test.test | RUN | 0.354659 | 0.752012 | 1.237577 | 0.002046 | 0.001847 | 0.002020 |
| div_vs_test.test | RUN | 0.369369 | 0.936932 | 1.370988 | 0.001770 | 0.002121 | 0.001901 |
| dot_vv_test.test | RUN | 0.356981 | 0.877433 | 1.191952 | 0.001788 | 0.002202 | 0.001940 |
| eq_vv_test.test | RUN | 0.388408 | 0.927154 | 1.402910 | 0.001876 | 0.001666 | 0.001788 |
| mag_v_test.test | RUN | 0.358197 | 0.778177 | 1.248164 | 0.001843 | 0.001703 | 0.001714 |
| mag_sqr_v_test.test | RUN | 0.353170 | 0.792735 | 1.169519 | 0.001680 | 0.002076 | 0.001974 |
| minus_v_test.test | RUN | 0.363020 | 0.907133 | 1.296682 | 0.001754 | 0.002137 | 0.001896 |
| minus_eq_vv_test.test | RUN | 0.366912 | 0.843847 | 1.198772 | 0.001944 | 0.002002 | 0.001903 |
| minus_vv_test.test | RUN | 0.380102 | 0.958417 | 1.352921 | 0.001793 | 0.001880 | 0.001962 |
| mul_eq_vs_test.test | RUN | 0.355253 | 0.785437 | 1.283176 | 0.001882 | 0.002016 | 0.001766 |
| mul_vs_test.test | RUN | 0.386717 | 0.935420 | 1.395684 | 0.001790 | 0.002134 | 0.001980 |
| mul_sv_test.test | RUN | 0.395747 | 0.945799 | 1.305856 | 0.001846 | 0.002038 | 0.001796 |
| mul_vm_test.test | RUN | 0.508355 | 1.685485 | 2.115133 | 0.001659 | 0.001905 | 0.001917 |
| normalize_v_test.test | RUN | 0.373239 | 1.142101 | 1.404960 | 0.001773 | 0.001880 | 0.001844 |
| plus_eq_vv_test.test | RUN | 0.364170 | 0.896251 | 1.206061 | 0.001674 | 0.002044 | 0.001788 |
| plus_vv_test.test | RUN | 0.387582 | 0.942885 | 1.318841 | 0.001849 | 0.002097 | 0.001889 |
| scalar_cast_v_test.test | RUN | 0.355816 | 0.708090 | 1.141816 | 0.002039 | 0.002003 | 0.001706 |
| vec_index_test.test | RUN | 0.298868 | 0.723523 | 1.032293 | 0.001831 | 0.001469 | 0.001954 |
| vec_register_test.test | RUN | 0.198897 | 0.634139 | 0.752646 | 0.001918 | 0.001720 | 0.001666 |
| cmp_mm_test.test | RUN | 0.607418 | 2.027397 | 2.553214 | 0.002038 | 0.002226 | 0.001976 |
| determinant_test.test | RUN | 0.404078 | 1.044043 | 1.512162 | 0.001824 | 0.001974 | 0.001865 |
| div_eq_ms_test.test | RUN | 0.418745 | 0.976584 | 1.666198 | 0.001879 | 0.001850 | 0.002100 |
| div_ms_test.test | RUN | 0.489039 | 1.538053 | 1.988757 | 0.002044 | 0.002172 | 0.001868 |
| eq_mm_test.test | RUN | 0.590626 | 1.916314 | 2.474496 | 0.001874 | 0.001824 | 0.001736 |
| minus_m_test.test | RUN | 0.482497 | 1.519503 | 1.967421 | 0.001948 | 0.002022 | 0.001977 |
| minus_eq_mm_test.test | RUN | 0.458752 | 1.412574 | 1.791280 | 0.001908 | 0.001865 | 0.001652 |
| minus_mm_test.test | RUN | 0.495487 | 1.786344 | 2.136716 | 0.002121 | 0.002080 | 0.002082 |
| mul_eq_mm_test.test | RUN | 0.443227 | 1.328145 | 1.632675 | 0.001923 | 0.001836 | 0.002044 |
| mul_eq_ms_test.test | RUN | 0.416199 | 0.988146 | 1.670221 | 0.001922 | 0.001674 | 0.002048 |
| mul_mm_test.test | RUN | 0.633568 | 2.913801 | 2.725790 | 0.001976 | 0.001706 | 0.001940 |
| mul_ms_test.test | RUN | 0.502543 | 1.568727 | 2.177382 | 0.001856 | 0.001996 | 0.002036 |
| mul_sm_test.test | RUN | 0.494035 | 1.530012 | 2.000194 | 0.001880 | 0.001994 | 0.001952 |
| mul_mv_test.test | RUN | 0.527235 | 1.659615 | 2.097670 | 0.002107 | 0.001807 | 0.002064 |
| inverse_m_test.test | RUN | 0.654549 | 2.964462 | 2.768957 | 0.002132 | 0.001904 | 0.001829 |
| plus_eq_mm_test.test | RUN | 0.474944 | 1.395117 | 1.818768 | 0.001915 | 0.002121 | 0.001834 |
| plus_mm_test.test | RUN | 0.500144 | 1.802045 | 2.167510 | 0.001895 | 0.001904 | 0.002024 |
| scalar_cast_m_test.test | RUN | 0.400538 | 0.836799 | 1.386752 | 0.002068 | 0.002068 | 0.002087 |
| mat_index_test.test | RUN | 0.329979 | 0.760627 | 1.111436 | 0.001792 | 0.001929 | 0.002022 |
| cmp_qq_test.test | RUN | 0.345271 | 0.736726 | 1.130518 | 0.001912 | 0.002114 | 0.001821 |
| conjugate_test.test | RUN | 0.342032 | 0.757103 | 1.151977 | 0.001816 | 0.001913 | 0.001976 |
| normalize_q_test.test | RUN | 0.370379 | 0.808704 | 1.207134 | 0.001694 | 0.001755 | 0.002036 |
| div_eq_qs_test.test | RUN | 0.344752 | 0.722256 | 1.177203 | 0.001842 | 0.001972 | 0.002060 |
| div_qs_test.test | RUN | 0.358059 | 0.760912 | 1.189504 | 0.001884 | 0.002177 | 0.001883 |
| dot_qq_test.test | RUN | 0.362087 | 0.724342 | 1.202138 | 0.001898 | 0.001992 | 0.001754 |
| eq_qq_test.test | RUN | 0.348971 | 0.763675 | 1.159047 | 0.002149 | 0.002076 | 0.002094 |
| inverse_q_test.test | RUN | 0.422253 | 0.996171 | 1.453870 | 0.002004 | 0.001904 | 0.002086 |
| mag_q_test.test | RUN | 0.347287 | 0.731600 | 1.216231 | 0.002086 | 0.002114 | 0.001868 |
| mag_sqr_q_test.test | RUN | 0.356647 | 0.728748 | 1.186210 | 0.001949 | 0.001972 | 0.001820 |
| minus_q_test.test | RUN | 0.334801 | 0.735624 | 1.175664 | 0.001647 | 0.002283 | 0.002048 |
| minus_eq_qq_test.test | RUN | 0.340929 | 0.750207 | 1.181773 | 0.001980 | 0.002134 | 0.002102 |
| minus_qq_test.test | RUN | 0.353248 | 0.745501 | 1.212766 | 0.002044 | 0.001820 | 0.001964 |
| mul_eq_qs_test.test | RUN | 0.343915 | 0.696696 | 1.216096 | 0.001766 | 0.002080 | 0.001805 |
| mul_qs_test.test | RUN | 0.338846 | 0.723096 | 1.166866 | 0.001933 | 0.002032 | 0.002122 |
| mul_qv_test.test | RUN | 0.437725 | 1.008798 | 1.564878 | 0.002314 | 0.002066 | 0.002061 |
| mul_qq_test.test | RUN | 0.417249 | 1.053954 | 1.534159 | 0.002016 | 0.001834 | 0.001738 |
| mul_eq_qq_test.test | RUN | 0.426291 | 1.028495 | 1.524943 | 0.001824 | 0.002224 | 0.002098 |
| plus_eq_qq_test.test | RUN | 0.358027 | 0.741599 | 1.146423 | 0.001989 | 0.002514 | 0.002034 |
| plus_qq_test.test | RUN | 0.351472 | 0.756060 | 1.184336 | 0.001932 | 0.001888 | 0.002042 |
| scalar_cast_q_test.test | RUN | 0.345008 | 0.694466 | 1.198146 | 0.001756 | 0.002092 | 0.001810 |
| slerp_test.test | RUN | 0.378015 | 1.467101 | 1.365490 | 0.022511 | 0.019849 | 0.021179 |
| convert_to_test.test | RUN | 0.515950 | 1.318815 | 2.149194 | 0.002066 | 0.002049 | 0.001962 |
| rot_mat_test.test | RUN | 0.862426 | 5.816256 | 6.067362 | 0.071569 | 0.052122 | 0.049970 |
| rot_quat_test.test | RUN | 0.445123 | 1.194051 | 1.504033 | 0.002004 | 0.002066 | 0.001922 |
| rotx_mat_test.test | RUN | 0.452175 | 1.588010 | 1.934955 | 0.001990 | 0.002229 | 0.002004 |
| rotx_quat_test.test | RUN | 0.438331 | 1.057451 | 1.447300 | 0.001830 | 0.001956 | 0.001923 |
| roty_mat_test.test | RUN | 0.458234 | 1.567213 | 1.951178 | 0.001953 | 0.002036 | 0.001963 |
| roty_quat_test.test | RUN | 0.435550 | 1.042780 | 1.433766 | 0.002134 | 0.002092 | 0.002024 |
| rotz_mat_test.test | RUN | 0.467330 | 1.779573 | 1.816154 | 0.002085 | 0.002034 | 0.002053 |
| rotz_quat_test.test | RUN | 0.429413 | 1.031540 | 1.446582 | 0.001812 | 0.002081 | 0.001852 |
| zero_vec_test.test | RUN | 0.366430 | 0.897507 | 1.210719 | 0.002104 | 0.001673 | 0.001585 |
| zero_mat_test.test | RUN | 0.443955 | 1.455298 | 1.755376 | 0.001912 | 0.001683 | 0.001701 |
| zero_quat_test.test | RUN | 0.343521 | 0.736531 | 1.138252 | 0.002035 | 0.002006 | 0.001620 |
| identity_mat_test.test | RUN | 0.412221 | 1.081873 | 1.541032 | 0.001841 | 0.001888 | 0.001991 |
| identity_quat_test.test | RUN | 0.344211 | 0.722499 | 1.210917 | 0.001918 | 0.002132 | 0.001820 |
| col_test.test | RUN | 0.687991 | 2.318174 | 3.160539 | 0.001946 | 0.002206 | 0.002006 |
| col_mat_test.test | RUN | 0.435310 | 1.020939 | 1.563495 | 0.001617 | 0.002052 | 0.002084 |
| neg_col_test.test | RUN | 0.522170 | 1.416196 | 2.013752 | 0.001724 | 0.002087 | 0.002167 |
| neg_row_test.test | RUN | 0.499347 | 1.503442 | 2.027156 | 0.002062 | 0.001889 | 0.002118 |
| del_col_test.test | RUN | 0.502255 | 1.574511 | 2.012979 | 0.002166 | 0.002094 | 0.002116 |
| del_row_test.test | RUN | 0.515882 | 1.587284 | 2.050003 | 0.002002 | 0.002126 | 0.002072 |
| del_row_col_test.test | RUN | 0.717207 | 2.983289 | 3.895453 | 0.001998 | 0.002106 | 0.001982 |
| swap_cols_test.test | RUN | 0.888801 | 4.000005 | 4.732544 | 0.001975 | 0.002282 | 0.001970 |
| swap_rows_test.test | RUN | 0.927243 | 4.207600 | 4.626382 | 0.002073 | 0.001955 | 0.002028 |
| diag_test.test | RUN | 0.438699 | 1.086044 | 1.770708 | 0.002090 | 0.002114 | 0.001704 |
| diag_mat_test.test | RUN | 0.473322 | 1.102119 | 1.484172 | 0.001980 | 0.002098 | 0.001980 |
| row_test.test | RUN | 0.673150 | 2.315989 | 3.207957 | 0.001706 | 0.001992 | 0.001848 |
| row_mat_test.test | RUN | 0.463291 | 1.003793 | 1.481135 | 0.001962 | 0.002006 | 0.001892 |
| transpose_test.test | RUN | 0.512910 | 1.565298 | 2.070550 | 0.001806 | 0.002027 | 0.001893 |
| translation_test.test | RUN | 0.406933 | 0.975974 | 1.554520 | 0.001838 | 0.001772 | 0.002140 |
| translation_mat_test.test | RUN | 0.459685 | 1.018480 | 1.664952 | 0.001931 | 0.001912 | 0.001740 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.156775 | 0.281593 | 0.461632 | — | — | — |
| swizzle2_test2.test | RUN | 0.187331 | 0.422231 | 0.622777 | 0.001789 | 0.001946 | 0.001950 |
| swizzle2_test3.test | RUN | 0.194225 | 0.433080 | 0.625970 | 0.001674 | 0.001992 | 0.001796 |
| swizzle2_test4.test | RUN | 0.190250 | 0.413826 | 0.650250 | 0.001748 | 0.002044 | 0.001381 |
| swizzle2_test.test | RUN | 0.598697 | 1.232077 | 2.196942 | 0.001980 | 0.002036 | 0.002085 |
| swizzle3_test2.test | RUN | 0.212934 | 0.459695 | 0.740173 | 0.001945 | 0.001942 | 0.002002 |
| swizzle3_test3.test | RUN | 0.210996 | 0.456910 | 0.724138 | 0.001706 | 0.001868 | 0.001780 |
| swizzle3_test4.test | RUN | 0.215920 | 0.477474 | 0.722264 | 0.001872 | 0.001864 | 0.001760 |
| swizzle3_test.test | RUN | 0.590061 | 1.222853 | 2.232667 | 0.001927 | 0.001657 | 0.001988 |
| swizzle4_test2.test | RUN | 0.356337 | 0.668734 | 1.316975 | 0.001850 | 0.002262 | 0.001613 |
| swizzle4_test3.test | RUN | 0.365607 | 0.669575 | 1.249159 | 0.001853 | 0.001905 | 0.001996 |
| swizzle4_test4.test | RUN | 0.359824 | 0.703499 | 1.242206 | 0.001924 | 0.001720 | 0.001743 |
| swizzle4_test.test | RUN | 0.607155 | 1.345338 | 2.262439 | 0.001821 | 0.002167 | 0.001945 |
| deduce_scalar_test.test | COMPILE | 0.029878 | 0.060299 | 0.105529 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.229492 | 0.515284 | 0.791377 | 0.001686 | 0.001886 | 0.001579 |
| deduce_scalar_mv_test.test | RUN | 0.275626 | 0.568525 | 0.973222 | 0.001670 | 0.002110 | 0.002008 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.024570 | 0.039948 | 0.072600 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.027183 | 0.056147 | 0.082717 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.024947 | 0.056277 | 0.081020 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.026167 | 0.058050 | 0.082847 | — | — | — |
| interop_test.test | RUN | 0.282307 | 0.747893 | 1.390547 | 0.000931 | 0.000927 | 0.001361 |
| transform_test.test | RUN | 0.469147 | 1.056308 | 1.936927 | 0.001475 | 0.001586 | 0.001493 |
| projection_test.test | RUN | 0.350590 | 0.840325 | 1.044322 | 0.001456 | 0.001428 | 0.001418 |
| scalar_traits_test.test | COMPILE | 0.028558 | 0.058934 | 0.096535 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.902× | 0.903×, 0.900× | 1.015× |
| clang | 0.984× | 0.994×, 0.973× | 0.973× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001199s | 0.001197s | 0.001215s | byte equality observed |
| access_q_test.test | 10 | 0.001211s | 0.001203s | 0.001215s | byte equality observed |
| access_v_test.test | 10 | 0.001219s | 0.001211s | 0.001193s | byte equality observed |
| assign_test.test | 10 | 0.001216s | 0.001206s | 0.001194s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001237s | 0.001252s | 0.001217s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001184s | 0.001207s | 0.001216s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001197s | 0.001209s | 0.001226s | byte equality observed |
| col_mat_test.test | 10 | 0.001211s | 0.001273s | 0.001248s | byte equality observed |
| col_test.test | 10 | 0.001228s | 0.001256s | 0.001253s | byte equality observed |
| conjugate_test.test | 10 | 0.001196s | 0.001202s | 0.001213s | byte equality observed |
| convert_to_test.test | 10 | 0.001214s | 0.001205s | 0.001239s | byte equality observed |
| cross_test.test | 10 | 0.001215s | 0.001213s | 0.001245s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001248s | 0.001194s | 0.001269s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001237s | 0.001201s | 0.001230s | byte equality observed |
| del_col_test.test | 10 | 0.001255s | 0.001172s | 0.001253s | byte equality observed |
| del_row_col_test.test | 10 | 0.001214s | 0.001200s | 0.001222s | byte equality observed |
| del_row_test.test | 10 | 0.001227s | 0.001242s | 0.001266s | byte equality observed |
| determinant_test.test | 10 | 0.001275s | 0.001259s | 0.001233s | byte equality observed |
| diag_mat_test.test | 10 | 0.001222s | 0.001252s | 0.001205s | byte equality observed |
| diag_test.test | 10 | 0.001219s | 0.001196s | 0.001222s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001226s | 0.001236s | 0.001210s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001237s | 0.001258s | 0.001271s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001221s | 0.001236s | 0.001207s | byte equality observed |
| div_ms_test.test | 10 | 0.001243s | 0.001217s | 0.001236s | byte equality observed |
| div_qs_test.test | 10 | 0.001204s | 0.001236s | 0.001178s | byte equality observed |
| div_vs_test.test | 10 | 0.001213s | 0.001234s | 0.001205s | byte equality observed |
| dot_qq_test.test | 10 | 0.001240s | 0.001199s | 0.001199s | byte equality observed |
| dot_vv_test.test | 10 | 0.001226s | 0.001220s | 0.001185s | byte equality observed |
| eq_mm_test.test | 10 | 0.001244s | 0.001234s | 0.001252s | byte equality observed |
| eq_qq_test.test | 10 | 0.001203s | 0.001206s | 0.001252s | byte equality observed |
| eq_vv_test.test | 10 | 0.001226s | 0.001244s | 0.001198s | byte equality observed |
| identity_mat_test.test | 10 | 0.001282s | 0.001214s | 0.001236s | byte equality observed |
| identity_quat_test.test | 10 | 0.001220s | 0.001219s | 0.001174s | byte equality observed |
| interop_test.test | 10 | 0.000581s | 0.000588s | 0.001226s | byte equality observed |
| inverse_m_test.test | 10 | 0.001277s | 0.001281s | 0.001245s | byte equality observed |
| inverse_q_test.test | 10 | 0.001200s | 0.001194s | 0.001212s | byte equality observed |
| mag_q_test.test | 7 | 0.001221s | 0.001255s | 0.001192s | byte equality observed |
| mag_sqr_q_test.test | 9 | 0.001219s | 0.001209s | 0.001204s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001227s | 0.001236s | 0.001222s | byte equality observed |
| mag_v_test.test | 10 | 0.001218s | 0.001204s | 0.001249s | byte equality observed |
| mat_index_test.test | 10 | 0.001238s | 0.001184s | 0.001251s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001240s | 0.001189s | 0.001226s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001197s | 0.001216s | 0.001221s | byte equality observed |
| math_test.test | 10 | 0.001834s | 0.001751s | 0.001596s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001179s | 0.001185s | 0.001214s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001247s | 0.001185s | 0.001276s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001258s | 0.001213s | 0.001203s | byte equality observed |
| minus_m_test.test | 10 | 0.001205s | 0.001217s | 0.001219s | byte equality observed |
| minus_mm_test.test | 10 | 0.001252s | 0.001196s | 0.001207s | byte equality observed |
| minus_q_test.test | 10 | 0.001211s | 0.001217s | 0.001235s | byte equality observed |
| minus_qq_test.test | 10 | 0.001213s | 0.001202s | 0.001239s | byte equality observed |
| minus_v_test.test | 10 | 0.001209s | 0.001208s | 0.001245s | byte equality observed |
| minus_vv_test.test | 10 | 0.001243s | 0.001208s | 0.001227s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001256s | 0.001227s | 0.001243s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001235s | 0.001262s | 0.001229s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001255s | 0.001222s | 0.001263s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001267s | 0.001241s | 0.001206s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001211s | 0.001216s | 0.001196s | byte equality observed |
| mul_mm_test.test | 10 | 0.001230s | 0.001211s | 0.001230s | byte equality observed |
| mul_ms_test.test | 10 | 0.001264s | 0.001233s | 0.001206s | byte equality observed |
| mul_mv_test.test | 10 | 0.001223s | 0.001231s | 0.001233s | byte equality observed |
| mul_qq_test.test | 10 | 0.001251s | 0.001250s | 0.001230s | byte equality observed |
| mul_qs_test.test | 10 | 0.001223s | 0.001231s | 0.001238s | byte equality observed |
| mul_qv_test.test | 10 | 0.001229s | 0.001257s | 0.001235s | byte equality observed |
| mul_sm_test.test | 10 | 0.001262s | 0.001186s | 0.001202s | byte equality observed |
| mul_sv_test.test | 10 | 0.001200s | 0.001205s | 0.001243s | byte equality observed |
| mul_vm_test.test | 10 | 0.001230s | 0.001184s | 0.001226s | byte equality observed |
| mul_vs_test.test | 10 | 0.001234s | 0.001196s | 0.001201s | byte equality observed |
| neg_col_test.test | 10 | 0.001226s | 0.001191s | 0.001209s | byte equality observed |
| neg_row_test.test | 10 | 0.001212s | 0.001231s | 0.001194s | byte equality observed |
| normalize_q_test.test | 10 | 0.001244s | 0.001248s | 0.001191s | byte equality observed |
| normalize_v_test.test | 10 | 0.001240s | 0.001227s | 0.001189s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001201s | 0.001222s | 0.001221s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001249s | 0.001200s | 0.001205s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001231s | 0.001206s | 0.001189s | byte equality observed |
| plus_mm_test.test | 10 | 0.001236s | 0.001202s | 0.001243s | byte equality observed |
| plus_qq_test.test | 10 | 0.001215s | 0.001207s | 0.001184s | byte equality observed |
| plus_vv_test.test | 10 | 0.001209s | 0.001188s | 0.001236s | byte equality observed |
| projection_test.test | 10 | 0.001245s | 0.001274s | 0.001212s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001243s | 0.001206s | 0.001230s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001193s | 0.001203s | 0.001142s | byte equality observed |
| rot_mat_test.test | 1 | 0.047355s | 0.031079s | 0.038843s | byte equality observed |
| rot_quat_test.test | 10 | 0.001134s | 0.001149s | 0.001199s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001146s | 0.001176s | 0.001378s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001138s | 0.001251s | 0.001438s | byte equality observed |
| roty_mat_test.test | 10 | 0.001281s | 0.001230s | 0.001442s | byte equality observed |
| roty_quat_test.test | 10 | 0.001238s | 0.001226s | 0.001421s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001248s | 0.001235s | 0.001490s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001235s | 0.001202s | 0.001459s | byte equality observed |
| row_mat_test.test | 10 | 0.001236s | 0.001207s | 0.001413s | byte equality observed |
| row_test.test | 10 | 0.001237s | 0.001274s | 0.001442s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001280s | 0.001180s | 0.001426s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001240s | 0.001232s | 0.001433s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001145s | 0.001203s | 0.001418s | byte equality observed |
| slerp_test.test | 2 | 0.016701s | 0.014193s | 0.019028s | byte equality observed |
| swap_cols_test.test | 10 | 0.001151s | 0.001102s | 0.001375s | byte equality observed |
| swap_rows_test.test | 10 | 0.001203s | 0.001193s | 0.001381s | byte equality observed |
| swizzle2_test.test | 10 | 0.001301s | 0.001231s | 0.001406s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001308s | 0.001199s | 0.001446s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001250s | 0.001250s | 0.001465s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001305s | 0.001236s | 0.001445s | byte equality observed |
| swizzle3_test.test | 10 | 0.001333s | 0.001254s | 0.001429s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001351s | 0.001313s | 0.001438s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001385s | 0.001261s | 0.001409s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001381s | 0.001290s | 0.001448s | byte equality observed |
| swizzle4_test.test | 10 | 0.001419s | 0.001366s | 0.001502s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001425s | 0.001340s | 0.001447s | byte equality observed |
| swizzle4_test3.test | 9 | 0.001462s | 0.001341s | 0.001439s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001431s | 0.001329s | 0.001422s | byte equality observed |
| to_string_test.test | 8 | 0.001481s | 0.001349s | 0.001458s | byte equality observed |
| transform_test.test | 10 | 0.001451s | 0.001328s | 0.001449s | byte equality observed |
| translation_mat_test.test | 10 | 0.001433s | 0.001340s | 0.001417s | byte equality observed |
| translation_test.test | 9 | 0.001472s | 0.001399s | 0.001450s | byte equality observed |
| transpose_test.test | 10 | 0.001446s | 0.001396s | 0.001439s | byte equality observed |
| vec_index_test.test | 10 | 0.001465s | 0.001441s | 0.001430s | byte equality observed |
| vec_register_test.test | 10 | 0.001450s | 0.001444s | 0.001442s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001429s | 0.001441s | 0.001461s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001444s | 0.001477s | 0.001464s | byte equality observed |
| vec_traits_std_array_test.test | 8 | 0.001482s | 0.001396s | 0.001437s | byte equality observed |
| zero_mat_test.test | 9 | 0.001399s | 0.001472s | 0.001452s | byte equality observed |
| zero_quat_test.test | 10 | 0.001452s | 0.001426s | 0.001437s | byte equality observed |
| zero_vec_test.test | 10 | 0.001430s | 0.001466s | 0.001441s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
