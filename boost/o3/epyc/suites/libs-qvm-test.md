# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.254678 | 0.636194 | 0.772621 | 0.002002 | 0.002160 | 0.002179 |
| mat_traits_array_test.test | RUN | 0.200598 | 0.644124 | 0.620319 | 0.001408 | 0.001230 | 0.001591 |
| mat_traits_std_array_test.test | RUN | 0.201060 | 0.507809 | 0.626847 | 0.001661 | 0.001710 | 0.001374 |
| vec_traits_array_test.test | RUN | 0.173446 | 0.503191 | 0.534743 | 0.001499 | 0.001298 | 0.001336 |
| vec_traits_gnuc_test.test | RUN | 0.322381 | 0.617631 | 1.049568 | 0.001737 | 0.001721 | 0.001752 |
| vec_traits_std_array_test.test | RUN | 0.177029 | 0.389735 | 0.506171 | 0.001623 | 0.001691 | 0.001469 |
| quat_traits_array_test.test | RUN | 0.174719 | 0.525010 | 0.528194 | 0.001544 | 0.001416 | 0.001548 |
| quat_traits_std_array_test.test | RUN | 0.171903 | 0.399355 | 0.504546 | 0.001489 | 0.001486 | 0.001715 |
| access_m_test.test | RUN | 0.275358 | 0.948709 | 1.181424 | 0.001704 | 0.001725 | 0.001426 |
| access_m_fail1.test | COMPILE_FAIL | 0.027289 | 0.040775 | 0.090189 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.027229 | 0.041857 | 0.083769 | — | — | — |
| access_q_test.test | RUN | 0.227931 | 0.478574 | 0.645492 | 0.001714 | 0.001699 | 0.001816 |
| access_q_fail.test | COMPILE_FAIL | 0.020490 | 0.033295 | 0.067596 | — | — | — |
| access_v_test.test | RUN | 0.236495 | 0.507997 | 0.686621 | 0.001310 | 0.001773 | 0.001607 |
| access_v_fail1.test | COMPILE_FAIL | 0.018510 | 0.030548 | 0.062262 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.019598 | 0.031552 | 0.060491 | — | — | — |
| assign_test.test | RUN | 0.342784 | 0.789655 | 1.211990 | 0.001560 | 0.001892 | 0.001753 |
| to_string_test.test | RUN | 0.407879 | 1.279267 | 6.819945 | 0.001592 | 0.001896 | 0.001816 |
| cmp_vv_test.test | RUN | 0.291769 | 0.651706 | 0.857510 | 0.001434 | 0.001712 | 0.001423 |
| cross_test.test | RUN | 0.279442 | 0.588131 | 0.861230 | 0.001602 | 0.001724 | 0.001438 |
| div_eq_vs_test.test | RUN | 0.260169 | 0.558237 | 0.789606 | 0.001752 | 0.001831 | 0.001718 |
| div_vs_test.test | RUN | 0.271540 | 0.663361 | 0.897389 | 0.001713 | 0.001844 | 0.001401 |
| dot_vv_test.test | RUN | 0.263710 | 0.602887 | 0.842884 | 0.001492 | 0.001684 | 0.001520 |
| eq_vv_test.test | RUN | 0.284682 | 0.663267 | 0.848083 | 0.001487 | 0.001787 | 0.001714 |
| mag_v_test.test | RUN | 0.263009 | 0.557545 | 0.804862 | 0.001761 | 0.001447 | 0.001424 |
| mag_sqr_v_test.test | RUN | 0.260768 | 0.549180 | 0.806738 | 0.001522 | 0.001724 | 0.001486 |
| minus_v_test.test | RUN | 0.268660 | 0.627388 | 0.787153 | 0.001542 | 0.001868 | 0.001696 |
| minus_eq_vv_test.test | RUN | 0.264210 | 0.622128 | 0.846243 | 0.001369 | 0.001593 | 0.001681 |
| minus_vv_test.test | RUN | 0.277324 | 0.662552 | 0.888263 | 0.001818 | 0.001516 | 0.001694 |
| mul_eq_vs_test.test | RUN | 0.266006 | 0.561280 | 0.787713 | 0.001553 | 0.001804 | 0.001715 |
| mul_vs_test.test | RUN | 0.276017 | 0.672086 | 0.890040 | 0.001376 | 0.001534 | 0.001606 |
| mul_sv_test.test | RUN | 0.272312 | 0.682141 | 0.896248 | 0.001516 | 0.001772 | 0.001602 |
| mul_vm_test.test | RUN | 0.384608 | 1.199646 | 1.236807 | 0.001370 | 0.001708 | 0.001237 |
| normalize_v_test.test | RUN | 0.278926 | 0.819785 | 0.900655 | 0.001488 | 0.001618 | 0.001474 |
| plus_eq_vv_test.test | RUN | 0.272137 | 0.646850 | 0.843641 | 0.001542 | 0.001483 | 0.001402 |
| plus_vv_test.test | RUN | 0.275118 | 0.681716 | 0.868791 | 0.001362 | 0.001866 | 0.001702 |
| scalar_cast_v_test.test | RUN | 0.255895 | 0.505347 | 0.731227 | 0.001569 | 0.001704 | 0.001376 |
| vec_index_test.test | RUN | 0.224998 | 0.510072 | 0.695718 | 0.001716 | 0.001613 | 0.001326 |
| vec_register_test.test | RUN | 0.145918 | 0.463551 | 0.502824 | 0.001460 | 0.001594 | 0.001386 |
| cmp_mm_test.test | RUN | 0.445522 | 1.448782 | 1.722161 | 0.001780 | 0.001672 | 0.001759 |
| determinant_test.test | RUN | 0.305967 | 0.747472 | 0.983742 | 0.001661 | 0.001346 | 0.001450 |
| div_eq_ms_test.test | RUN | 0.312411 | 0.712751 | 1.093074 | 0.001564 | 0.001743 | 0.001788 |
| div_ms_test.test | RUN | 0.354005 | 1.099696 | 1.350287 | 0.001514 | 0.001864 | 0.001867 |
| eq_mm_test.test | RUN | 0.434115 | 1.344455 | 1.608508 | 0.001910 | 0.001786 | 0.001818 |
| minus_m_test.test | RUN | 0.351649 | 1.069709 | 1.292318 | 0.001653 | 0.001701 | 0.001750 |
| minus_eq_mm_test.test | RUN | 0.337443 | 1.011112 | 1.167977 | 0.001652 | 0.001682 | 0.001682 |
| minus_mm_test.test | RUN | 0.376207 | 1.275518 | 1.344415 | 0.001775 | 0.001800 | 0.001729 |
| mul_eq_mm_test.test | RUN | 0.316649 | 0.950845 | 1.053758 | 0.001825 | 0.001620 | 0.001793 |
| mul_eq_ms_test.test | RUN | 0.312996 | 0.681703 | 1.048210 | 0.001766 | 0.001632 | 0.001798 |
| mul_mm_test.test | RUN | 0.459880 | 2.076883 | 1.705970 | 0.001600 | 0.001743 | 0.001644 |
| mul_ms_test.test | RUN | 0.371569 | 1.103803 | 1.341670 | 0.001751 | 0.001786 | 0.001707 |
| mul_sm_test.test | RUN | 0.363401 | 1.102984 | 1.302537 | 0.001770 | 0.001540 | 0.001822 |
| mul_mv_test.test | RUN | 0.382003 | 1.191929 | 1.339644 | 0.001664 | 0.001656 | 0.001828 |
| inverse_m_test.test | RUN | 0.499760 | 2.133300 | 1.828028 | 0.001640 | 0.001643 | 0.001353 |
| plus_eq_mm_test.test | RUN | 0.338620 | 1.008814 | 1.194499 | 0.001776 | 0.001733 | 0.001771 |
| plus_mm_test.test | RUN | 0.385428 | 1.278355 | 1.366106 | 0.001766 | 0.001775 | 0.001775 |
| scalar_cast_m_test.test | RUN | 0.304804 | 0.595073 | 0.871669 | 0.001750 | 0.001960 | 0.001539 |
| mat_index_test.test | RUN | 0.243776 | 0.561760 | 0.751155 | 0.001816 | 0.001740 | 0.001842 |
| cmp_qq_test.test | RUN | 0.261167 | 0.508367 | 0.669550 | 0.001706 | 0.001804 | 0.001772 |
| conjugate_test.test | RUN | 0.277687 | 0.524767 | 0.763051 | 0.001761 | 0.001854 | 0.001751 |
| normalize_q_test.test | RUN | 0.304201 | 0.596335 | 0.772731 | 0.001766 | 0.001398 | 0.001702 |
| div_eq_qs_test.test | RUN | 0.282576 | 0.502776 | 0.693231 | 0.001565 | 0.001605 | 0.001774 |
| div_qs_test.test | RUN | 0.256891 | 0.539951 | 0.786105 | 0.001608 | 0.001798 | 0.001557 |
| dot_qq_test.test | RUN | 0.262427 | 0.506264 | 0.766413 | 0.001816 | 0.001822 | 0.001779 |
| eq_qq_test.test | RUN | 0.261857 | 0.554930 | 0.758294 | 0.001658 | 0.001620 | 0.001776 |
| inverse_q_test.test | RUN | 0.314693 | 0.710933 | 0.950482 | 0.001642 | 0.001457 | 0.001790 |
| mag_q_test.test | RUN | 0.262953 | 0.521848 | 0.744129 | 0.001768 | 0.001581 | 0.001479 |
| mag_sqr_q_test.test | RUN | 0.260573 | 0.526554 | 0.741092 | 0.001760 | 0.001834 | 0.001744 |
| minus_q_test.test | RUN | 0.261369 | 0.518891 | 0.734949 | 0.001712 | 0.001686 | 0.001812 |
| minus_eq_qq_test.test | RUN | 0.261542 | 0.549700 | 0.744720 | 0.001735 | 0.001713 | 0.002040 |
| minus_qq_test.test | RUN | 0.273296 | 0.564452 | 0.786057 | 0.001771 | 0.001503 | 0.001735 |
| mul_eq_qs_test.test | RUN | 0.252792 | 0.500635 | 0.787709 | 0.001654 | 0.001663 | 0.001740 |
| mul_qs_test.test | RUN | 0.265036 | 0.552147 | 0.716254 | 0.001718 | 0.001826 | 0.001709 |
| mul_qv_test.test | RUN | 0.312925 | 0.719725 | 0.964197 | 0.001755 | 0.001759 | 0.001768 |
| mul_qq_test.test | RUN | 0.307662 | 0.733370 | 0.938276 | 0.001835 | 0.001562 | 0.001706 |
| mul_eq_qq_test.test | RUN | 0.309952 | 0.759738 | 0.928256 | 0.001536 | 0.001773 | 0.001727 |
| plus_eq_qq_test.test | RUN | 0.251512 | 0.531056 | 0.758207 | 0.001588 | 0.001644 | 0.001794 |
| plus_qq_test.test | RUN | 0.259104 | 0.535810 | 0.725943 | 0.001778 | 0.001871 | 0.001738 |
| scalar_cast_q_test.test | RUN | 0.262788 | 0.503368 | 0.748415 | 0.001654 | 0.001640 | 0.001695 |
| slerp_test.test | RUN | 0.281208 | 1.006523 | 0.863331 | 0.018248 | 0.014573 | 0.015581 |
| convert_to_test.test | RUN | 0.412964 | 0.949478 | 1.415479 | 0.001766 | 0.001657 | 0.001845 |
| rot_mat_test.test | RUN | 0.662958 | 4.195120 | 4.115037 | 0.053088 | 0.037560 | 0.035389 |
| rot_quat_test.test | RUN | 0.313832 | 0.857190 | 0.986174 | 0.001673 | 0.001736 | 0.001795 |
| rotx_mat_test.test | RUN | 0.332968 | 1.126884 | 1.282941 | 0.001715 | 0.001788 | 0.001872 |
| rotx_quat_test.test | RUN | 0.296058 | 0.731822 | 0.913329 | 0.001528 | 0.001862 | 0.001762 |
| roty_mat_test.test | RUN | 0.328364 | 1.133654 | 1.261133 | 0.001702 | 0.001832 | 0.001880 |
| roty_quat_test.test | RUN | 0.304873 | 0.725627 | 0.820917 | 0.001828 | 0.001862 | 0.001769 |
| rotz_mat_test.test | RUN | 0.341013 | 1.259272 | 1.305394 | 0.001773 | 0.001399 | 0.001804 |
| rotz_quat_test.test | RUN | 0.302911 | 0.725968 | 0.888423 | 0.001492 | 0.001796 | 0.001734 |
| zero_vec_test.test | RUN | 0.265583 | 0.633773 | 0.724253 | 0.002166 | 0.001704 | 0.001459 |
| zero_mat_test.test | RUN | 0.319690 | 1.018538 | 1.071768 | 0.001450 | 0.001288 | 0.001697 |
| zero_quat_test.test | RUN | 0.250908 | 0.523897 | 0.747967 | 0.001742 | 0.001538 | 0.001663 |
| identity_mat_test.test | RUN | 0.312443 | 0.774666 | 0.951717 | 0.001642 | 0.001449 | 0.001752 |
| identity_quat_test.test | RUN | 0.248180 | 0.510917 | 0.728352 | 0.001782 | 0.001870 | 0.001552 |
| col_test.test | RUN | 0.467431 | 1.620616 | 2.106460 | 0.001554 | 0.001735 | 0.001781 |
| col_mat_test.test | RUN | 0.313764 | 0.716849 | 0.994499 | 0.001752 | 0.001842 | 0.001800 |
| neg_col_test.test | RUN | 0.348646 | 1.041600 | 1.315352 | 0.001739 | 0.001782 | 0.001791 |
| neg_row_test.test | RUN | 0.356143 | 1.045536 | 1.271827 | 0.001751 | 0.001812 | 0.001541 |
| del_col_test.test | RUN | 0.380682 | 1.153605 | 1.305595 | 0.001551 | 0.001778 | 0.001804 |
| del_row_test.test | RUN | 0.381281 | 1.117109 | 1.291822 | 0.001795 | 0.001852 | 0.001755 |
| del_row_col_test.test | RUN | 0.530617 | 2.129221 | 2.492095 | 0.001795 | 0.001756 | 0.001700 |
| swap_cols_test.test | RUN | 0.652200 | 2.866391 | 3.043539 | 0.001708 | 0.001846 | 0.001588 |
| swap_rows_test.test | RUN | 0.669944 | 2.998445 | 2.992436 | 0.001628 | 0.001656 | 0.001696 |
| diag_test.test | RUN | 0.326109 | 0.761995 | 1.166760 | 0.001627 | 0.001728 | 0.001548 |
| diag_mat_test.test | RUN | 0.320413 | 0.741748 | 0.970874 | 0.001835 | 0.001814 | 0.001802 |
| row_test.test | RUN | 0.472319 | 1.628502 | 2.023607 | 0.001652 | 0.001848 | 0.001725 |
| row_mat_test.test | RUN | 0.323137 | 0.756885 | 1.008893 | 0.001788 | 0.001585 | 0.001662 |
| transpose_test.test | RUN | 0.369755 | 1.089432 | 1.313276 | 0.001587 | 0.001653 | 0.001508 |
| translation_test.test | RUN | 0.299228 | 0.691203 | 0.972556 | 0.001707 | 0.001701 | 0.001794 |
| translation_mat_test.test | RUN | 0.343166 | 0.702053 | 1.057242 | 0.001387 | 0.001581 | 0.001706 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.116902 | 0.214757 | 0.294359 | — | — | — |
| swizzle2_test2.test | RUN | 0.140634 | 0.296604 | 0.405198 | 0.001301 | 0.001735 | 0.001588 |
| swizzle2_test3.test | RUN | 0.145902 | 0.299519 | 0.420718 | 0.001534 | 0.001552 | 0.001710 |
| swizzle2_test4.test | RUN | 0.141187 | 0.301689 | 0.404370 | 0.001766 | 0.001832 | 0.001449 |
| swizzle2_test.test | RUN | 0.437832 | 0.849790 | 1.372278 | 0.001806 | 0.001677 | 0.001779 |
| swizzle3_test2.test | RUN | 0.156288 | 0.327400 | 0.478898 | 0.001753 | 0.001714 | 0.001575 |
| swizzle3_test3.test | RUN | 0.155282 | 0.319539 | 0.442863 | 0.001618 | 0.001486 | 0.001852 |
| swizzle3_test4.test | RUN | 0.159833 | 0.336869 | 0.446596 | 0.001820 | 0.001634 | 0.001825 |
| swizzle3_test.test | RUN | 0.438437 | 0.849059 | 1.425538 | 0.001713 | 0.001598 | 0.001746 |
| swizzle4_test2.test | RUN | 0.264824 | 0.455921 | 0.772769 | 0.001601 | 0.001847 | 0.001782 |
| swizzle4_test3.test | RUN | 0.262450 | 0.473411 | 0.820515 | 0.001646 | 0.001580 | 0.001843 |
| swizzle4_test4.test | RUN | 0.259805 | 0.473310 | 0.802377 | 0.001788 | 0.001426 | 0.001707 |
| swizzle4_test.test | RUN | 0.437143 | 0.934546 | 1.332576 | 0.001592 | 0.001740 | 0.001760 |
| deduce_scalar_test.test | COMPILE | 0.021495 | 0.044843 | 0.076327 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.168819 | 0.350569 | 0.473475 | 0.001453 | 0.001742 | 0.001835 |
| deduce_scalar_mv_test.test | RUN | 0.201882 | 0.421662 | 0.568076 | 0.001640 | 0.001503 | 0.001754 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.018266 | 0.030649 | 0.056340 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.020438 | 0.041403 | 0.064043 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.018789 | 0.038707 | 0.066003 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.020539 | 0.040221 | 0.067459 | — | — | — |
| interop_test.test | RUN | 0.205504 | 0.512144 | 0.851572 | 0.000821 | 0.000614 | 0.001343 |
| transform_test.test | RUN | 0.358344 | 0.785623 | 0.980300 | 0.001340 | 0.001286 | 0.001209 |
| projection_test.test | RUN | 0.275988 | 0.499660 | 0.803960 | 0.001463 | 0.001336 | 0.001080 |
| scalar_traits_test.test | COMPILE | 0.021054 | 0.042480 | 0.068947 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.843×† | 0.888×, 0.798× | 1.131× |
| clang | 0.928×† | 0.866×, 0.990× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001029s | 0.000979s | 0.000983s | byte equality observed |
| access_q_test.test | 10 | 0.001001s | 0.000986s | 0.000975s | byte equality observed |
| access_v_test.test | 10 | 0.001018s | 0.001047s | 0.001038s | byte equality observed |
| assign_test.test | 10 | 0.000992s | 0.000972s | 0.001004s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001033s | 0.001021s | 0.001043s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000979s | 0.001040s | 0.001015s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000961s | 0.000997s | 0.000994s | byte equality observed |
| col_mat_test.test | 10 | 0.000995s | 0.001018s | 0.000963s | byte equality observed |
| col_test.test | 10 | 0.001018s | 0.001040s | 0.000987s | byte equality observed |
| conjugate_test.test | 10 | 0.001035s | 0.001006s | 0.000992s | byte equality observed |
| convert_to_test.test | 10 | 0.001002s | 0.001003s | 0.001014s | byte equality observed |
| cross_test.test | 10 | 0.000977s | 0.000996s | 0.001022s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000992s | 0.000966s | 0.000974s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001015s | 0.000981s | 0.000996s | byte equality observed |
| del_col_test.test | 10 | 0.001001s | 0.001001s | 0.000967s | byte equality observed |
| del_row_col_test.test | 10 | 0.001012s | 0.000981s | 0.001045s | byte equality observed |
| del_row_test.test | 10 | 0.000989s | 0.001014s | 0.001071s | byte equality observed |
| determinant_test.test | 10 | 0.001026s | 0.000985s | 0.001058s | byte equality observed |
| diag_mat_test.test | 10 | 0.000994s | 0.000976s | 0.001038s | byte equality observed |
| diag_test.test | 10 | 0.001021s | 0.001021s | 0.001087s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000976s | 0.001001s | 0.001028s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000997s | 0.000982s | 0.001061s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001034s | 0.001022s | 0.001032s | byte equality observed |
| div_ms_test.test | 10 | 0.001027s | 0.000995s | 0.001015s | byte equality observed |
| div_qs_test.test | 10 | 0.000999s | 0.001025s | 0.001061s | byte equality observed |
| div_vs_test.test | 10 | 0.000990s | 0.000998s | 0.001061s | byte equality observed |
| dot_qq_test.test | 10 | 0.001023s | 0.000995s | 0.000993s | byte equality observed |
| dot_vv_test.test | 10 | 0.001026s | 0.001034s | 0.000994s | byte equality observed |
| eq_mm_test.test | 10 | 0.001042s | 0.000985s | 0.001046s | byte equality observed |
| eq_qq_test.test | 10 | 0.000977s | 0.001004s | 0.001034s | byte equality observed |
| eq_vv_test.test | 10 | 0.000983s | 0.000985s | 0.001051s | byte equality observed |
| identity_mat_test.test | 9 | 0.001002s | 0.000996s | 0.001023s | byte equality observed |
| identity_quat_test.test | 10 | 0.001070s | 0.001014s | 0.001027s | byte equality observed |
| interop_test.test | 10 | 0.000470s | 0.000466s | 0.001004s | byte equality observed |
| inverse_m_test.test | 10 | 0.001082s | 0.001032s | 0.001108s | byte equality observed |
| inverse_q_test.test | 10 | 0.001044s | 0.001014s | 0.000984s | byte equality observed |
| mag_q_test.test | 10 | 0.001014s | 0.001002s | 0.001025s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001045s | 0.001021s | 0.000955s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001060s | 0.001004s | 0.001028s | byte equality observed |
| mag_v_test.test | 10 | 0.001015s | 0.001010s | 0.001048s | byte equality observed |
| mat_index_test.test | 10 | 0.001048s | 0.000998s | 0.001051s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001072s | 0.001033s | 0.000987s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001044s | 0.000983s | 0.001028s | byte equality observed |
| math_test.test | 10 | 0.001610s | 0.001447s | 0.001387s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001057s | 0.001015s | 0.001074s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001048s | 0.000983s | 0.001063s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001039s | 0.001005s | 0.001050s | byte equality observed |
| minus_m_test.test | 10 | 0.001054s | 0.000990s | 0.001051s | byte equality observed |
| minus_mm_test.test | 10 | 0.001044s | 0.001008s | 0.001040s | byte equality observed |
| minus_q_test.test | 10 | 0.001002s | 0.001014s | 0.001043s | byte equality observed |
| minus_qq_test.test | 10 | 0.001008s | 0.000972s | 0.001031s | byte equality observed |
| minus_v_test.test | 10 | 0.000967s | 0.001024s | 0.001074s | byte equality observed |
| minus_vv_test.test | 10 | 0.000985s | 0.001007s | 0.001017s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001009s | 0.000985s | 0.001056s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000981s | 0.000990s | 0.001046s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001084s | 0.000997s | 0.001098s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001066s | 0.001028s | 0.001027s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001069s | 0.000996s | 0.001036s | byte equality observed |
| mul_mm_test.test | 10 | 0.001093s | 0.000996s | 0.001027s | byte equality observed |
| mul_ms_test.test | 10 | 0.001077s | 0.000993s | 0.001069s | byte equality observed |
| mul_mv_test.test | 10 | 0.001055s | 0.001021s | 0.001038s | byte equality observed |
| mul_qq_test.test | 10 | 0.001137s | 0.000991s | 0.001083s | byte equality observed |
| mul_qs_test.test | 10 | 0.001089s | 0.000987s | 0.001058s | byte equality observed |
| mul_qv_test.test | 10 | 0.001125s | 0.001030s | 0.001053s | byte equality observed |
| mul_sm_test.test | 10 | 0.001097s | 0.000980s | 0.001075s | byte equality observed |
| mul_sv_test.test | 10 | 0.001080s | 0.001055s | 0.001018s | byte equality observed |
| mul_vm_test.test | 10 | 0.001073s | 0.000980s | 0.001033s | byte equality observed |
| mul_vs_test.test | 10 | 0.001104s | 0.001022s | 0.001042s | byte equality observed |
| neg_col_test.test | 10 | 0.001066s | 0.000999s | 0.001047s | byte equality observed |
| neg_row_test.test | 10 | 0.001071s | 0.000996s | 0.001059s | byte equality observed |
| normalize_q_test.test | 10 | 0.001100s | 0.001021s | 0.001096s | byte equality observed |
| normalize_v_test.test | 10 | 0.001074s | 0.001023s | 0.001055s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001059s | 0.000993s | 0.001090s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001105s | 0.001017s | 0.001060s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001068s | 0.001015s | 0.001074s | byte equality observed |
| plus_mm_test.test | 10 | 0.001074s | 0.001004s | 0.001052s | byte equality observed |
| plus_qq_test.test | 10 | 0.001101s | 0.001009s | 0.001048s | byte equality observed |
| plus_vv_test.test | 10 | 0.001102s | 0.000988s | 0.001044s | byte equality observed |
| projection_test.test | 10 | 0.001100s | 0.000964s | 0.001064s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001071s | 0.000978s | 0.001050s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001062s | 0.000961s | 0.001022s | byte equality observed |
| rot_mat_test.test | 1 | 0.046883s | 0.025940s | 0.027891s | byte equality observed |
| rot_quat_test.test | 10 | 0.001075s | 0.000938s | 0.001072s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001096s | 0.000977s | 0.001009s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001085s | 0.001054s | 0.001021s | byte equality observed |
| roty_mat_test.test | 10 | 0.001105s | 0.000996s | 0.001089s | byte equality observed |
| roty_quat_test.test | 10 | 0.001081s | 0.001002s | 0.001090s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001098s | 0.001006s | 0.001070s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001118s | 0.000979s | 0.001042s | byte equality observed |
| row_mat_test.test | 10 | 0.001100s | 0.000959s | 0.001066s | byte equality observed |
| row_test.test | 10 | 0.001084s | 0.000967s | 0.001046s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001089s | 0.001017s | 0.001056s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001036s | 0.000969s | 0.001063s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001038s | 0.000993s | 0.000969s | byte equality observed |
| slerp_test.test | 2 | 0.013123s | 0.011381s | 0.012562s | byte equality observed |
| swap_cols_test.test | 10 | 0.001039s | 0.000974s | 0.001017s | byte equality observed |
| swap_rows_test.test | 10 | 0.000997s | 0.000977s | 0.000981s | byte equality observed |
| swizzle2_test.test | 10 | 0.001049s | 0.001012s | 0.001019s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001026s | 0.001023s | 0.001023s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001117s | 0.000991s | 0.000999s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001108s | 0.001010s | 0.001042s | byte equality observed |
| swizzle3_test.test | 10 | 0.001104s | 0.000994s | 0.001059s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001097s | 0.001010s | 0.001046s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001110s | 0.001001s | 0.001074s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001101s | 0.001012s | 0.001054s | byte equality observed |
| swizzle4_test.test | 10 | 0.001125s | 0.001006s | 0.001039s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001044s | 0.000972s | 0.001061s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001090s | 0.001013s | 0.001045s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001103s | 0.000980s | 0.001034s | byte equality observed |
| to_string_test.test | 10 | 0.001119s | 0.001036s | 0.001076s | byte equality observed |
| transform_test.test | 10 | 0.001134s | 0.000994s | 0.001053s | byte equality observed |
| translation_mat_test.test | 10 | 0.001008s | 0.000969s | 0.001105s | byte equality observed |
| translation_test.test | 10 | 0.001045s | 0.000993s | 0.001083s | byte equality observed |
| transpose_test.test | 10 | 0.001039s | 0.001006s | 0.001100s | byte equality observed |
| vec_index_test.test | 10 | 0.001070s | 0.001019s | 0.001096s | byte equality observed |
| vec_register_test.test | 10 | 0.001123s | 0.000976s | 0.001096s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001094s | 0.001027s | 0.001130s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001141s | 0.001010s | 0.001108s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001118s | 0.001013s | 0.001081s | byte equality observed |
| zero_mat_test.test | 10 | 0.001114s | 0.001006s | 0.001118s | byte equality observed |
| zero_quat_test.test | 10 | 0.001106s | 0.000981s | 0.001096s | byte equality observed |
| zero_vec_test.test | 10 | 0.001104s | 0.000992s | 0.001093s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
