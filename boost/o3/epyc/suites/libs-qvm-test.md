# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.253914 | 0.628616 | 0.782616 | 0.001652 | 0.001992 | 0.002078 |
| mat_traits_array_test.test | RUN | 0.200240 | 0.615432 | 0.620370 | 0.001252 | 0.001456 | 0.001339 |
| mat_traits_std_array_test.test | RUN | 0.202654 | 0.481064 | 0.611088 | 0.001736 | 0.001532 | 0.001534 |
| vec_traits_array_test.test | RUN | 0.179287 | 0.499006 | 0.523456 | 0.001576 | 0.001588 | 0.001414 |
| vec_traits_gnuc_test.test | RUN | 0.326586 | 0.613395 | 1.053254 | 0.001556 | 0.001482 | 0.001559 |
| vec_traits_std_array_test.test | RUN | 0.174821 | 0.396414 | 0.529310 | 0.001744 | 0.001438 | 0.001606 |
| quat_traits_array_test.test | RUN | 0.172802 | 0.511449 | 0.492419 | 0.001249 | 0.001468 | 0.001690 |
| quat_traits_std_array_test.test | RUN | 0.171605 | 0.395911 | 0.501322 | 0.001515 | 0.001505 | 0.001690 |
| access_m_test.test | RUN | 0.276843 | 0.936428 | 1.170231 | 0.001578 | 0.001795 | 0.001491 |
| access_m_fail1.test | COMPILE_FAIL | 0.026566 | 0.040857 | 0.076473 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.026590 | 0.042495 | 0.079814 | — | — | — |
| access_q_test.test | RUN | 0.232326 | 0.494501 | 0.645154 | 0.001748 | 0.001623 | 0.001701 |
| access_q_fail.test | COMPILE_FAIL | 0.021257 | 0.033165 | 0.066202 | — | — | — |
| access_v_test.test | RUN | 0.225088 | 0.492829 | 0.668328 | 0.001327 | 0.001580 | 0.001324 |
| access_v_fail1.test | COMPILE_FAIL | 0.018347 | 0.028874 | 0.060937 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.018962 | 0.031202 | 0.061227 | — | — | — |
| assign_test.test | RUN | 0.341561 | 0.798881 | 1.185558 | 0.001407 | 0.001761 | 0.001765 |
| to_string_test.test | RUN | 0.399870 | 1.295569 | 6.713580 | 0.001368 | 0.001744 | 0.001480 |
| cmp_vv_test.test | RUN | 0.280746 | 0.644660 | 0.841989 | 0.001287 | 0.001724 | 0.001458 |
| cross_test.test | RUN | 0.277493 | 0.572480 | 0.811970 | 0.001630 | 0.001782 | 0.001570 |
| div_eq_vs_test.test | RUN | 0.265238 | 0.537196 | 0.798641 | 0.001608 | 0.001780 | 0.001768 |
| div_vs_test.test | RUN | 0.271979 | 0.646759 | 0.862806 | 0.001424 | 0.001794 | 0.001680 |
| dot_vv_test.test | RUN | 0.260732 | 0.583156 | 0.771102 | 0.001612 | 0.001575 | 0.001709 |
| eq_vv_test.test | RUN | 0.281601 | 0.668097 | 0.867829 | 0.001462 | 0.001504 | 0.001689 |
| mag_v_test.test | RUN | 0.258216 | 0.562168 | 0.727588 | 0.001485 | 0.001746 | 0.001189 |
| mag_sqr_v_test.test | RUN | 0.259500 | 0.534944 | 0.776713 | 0.001572 | 0.001787 | 0.001718 |
| minus_v_test.test | RUN | 0.262032 | 0.628212 | 0.783797 | 0.001536 | 0.001675 | 0.001568 |
| minus_eq_vv_test.test | RUN | 0.261539 | 0.622432 | 0.816486 | 0.001457 | 0.001680 | 0.001436 |
| minus_vv_test.test | RUN | 0.272029 | 0.674490 | 0.861301 | 0.001591 | 0.001693 | 0.001728 |
| mul_eq_vs_test.test | RUN | 0.259102 | 0.528807 | 0.799510 | 0.001650 | 0.001681 | 0.001631 |
| mul_vs_test.test | RUN | 0.270389 | 0.666886 | 0.822699 | 0.001484 | 0.001808 | 0.001412 |
| mul_sv_test.test | RUN | 0.271416 | 0.665607 | 0.859231 | 0.001460 | 0.001772 | 0.001728 |
| mul_vm_test.test | RUN | 0.373212 | 1.162964 | 1.248563 | 0.001480 | 0.001862 | 0.001463 |
| normalize_v_test.test | RUN | 0.277277 | 0.805853 | 0.866597 | 0.001512 | 0.001704 | 0.001481 |
| plus_eq_vv_test.test | RUN | 0.260617 | 0.626920 | 0.819247 | 0.001297 | 0.001494 | 0.001691 |
| plus_vv_test.test | RUN | 0.275890 | 0.659999 | 0.864772 | 0.001378 | 0.001656 | 0.001393 |
| scalar_cast_v_test.test | RUN | 0.251266 | 0.510592 | 0.774312 | 0.001488 | 0.001504 | 0.001463 |
| vec_index_test.test | RUN | 0.224302 | 0.514311 | 0.666998 | 0.001485 | 0.001666 | 0.001647 |
| vec_register_test.test | RUN | 0.148668 | 0.450932 | 0.498477 | 0.001746 | 0.001629 | 0.001507 |
| cmp_mm_test.test | RUN | 0.450008 | 1.446908 | 1.664589 | 0.001809 | 0.001671 | 0.001658 |
| determinant_test.test | RUN | 0.303570 | 0.738379 | 0.952294 | 0.001724 | 0.001540 | 0.001683 |
| div_eq_ms_test.test | RUN | 0.311111 | 0.695124 | 1.058686 | 0.001414 | 0.001646 | 0.001656 |
| div_ms_test.test | RUN | 0.354106 | 1.102030 | 1.278629 | 0.001634 | 0.001206 | 0.001556 |
| eq_mm_test.test | RUN | 0.414441 | 1.332684 | 1.595967 | 0.001765 | 0.001610 | 0.001542 |
| minus_m_test.test | RUN | 0.341306 | 1.085755 | 1.250615 | 0.001451 | 0.001510 | 0.001460 |
| minus_eq_mm_test.test | RUN | 0.327062 | 0.997191 | 1.155326 | 0.001700 | 0.001406 | 0.001368 |
| minus_mm_test.test | RUN | 0.358614 | 1.264614 | 1.389373 | 0.001657 | 0.001796 | 0.001816 |
| mul_eq_mm_test.test | RUN | 0.316551 | 0.952592 | 1.014098 | 0.001962 | 0.001675 | 0.001702 |
| mul_eq_ms_test.test | RUN | 0.315818 | 0.700750 | 1.096309 | 0.001668 | 0.001700 | 0.001732 |
| mul_mm_test.test | RUN | 0.464801 | 2.042309 | 1.734297 | 0.001703 | 0.001598 | 0.001716 |
| mul_ms_test.test | RUN | 0.356718 | 1.096718 | 1.276446 | 0.001533 | 0.001792 | 0.001722 |
| mul_sm_test.test | RUN | 0.361814 | 1.096498 | 1.281122 | 0.001765 | 0.001682 | 0.001737 |
| mul_mv_test.test | RUN | 0.376223 | 1.189855 | 1.345618 | 0.001696 | 0.001700 | 0.001716 |
| inverse_m_test.test | RUN | 0.477006 | 2.116383 | 1.826921 | 0.001766 | 0.001866 | 0.001471 |
| plus_eq_mm_test.test | RUN | 0.330150 | 1.018874 | 1.141634 | 0.001719 | 0.001690 | 0.001707 |
| plus_mm_test.test | RUN | 0.374351 | 1.258935 | 1.361964 | 0.001776 | 0.001679 | 0.001370 |
| scalar_cast_m_test.test | RUN | 0.287417 | 0.580513 | 0.833648 | 0.001579 | 0.001734 | 0.001647 |
| mat_index_test.test | RUN | 0.232544 | 0.542401 | 0.713957 | 0.001609 | 0.001484 | 0.001764 |
| cmp_qq_test.test | RUN | 0.255828 | 0.521560 | 0.749855 | 0.001570 | 0.001501 | 0.001622 |
| conjugate_test.test | RUN | 0.248539 | 0.524049 | 0.765281 | 0.001696 | 0.001768 | 0.001620 |
| normalize_q_test.test | RUN | 0.258036 | 0.590686 | 0.756422 | 0.001759 | 0.001538 | 0.001765 |
| div_eq_qs_test.test | RUN | 0.250260 | 0.514430 | 0.755539 | 0.001681 | 0.001656 | 0.001722 |
| div_qs_test.test | RUN | 0.257397 | 0.532308 | 0.744304 | 0.001634 | 0.001600 | 0.001579 |
| dot_qq_test.test | RUN | 0.249621 | 0.517509 | 0.725021 | 0.001804 | 0.001828 | 0.001494 |
| eq_qq_test.test | RUN | 0.261358 | 0.547740 | 0.751815 | 0.001583 | 0.001742 | 0.001695 |
| inverse_q_test.test | RUN | 0.312504 | 0.716344 | 0.947563 | 0.001672 | 0.001774 | 0.001698 |
| mag_q_test.test | RUN | 0.253643 | 0.532751 | 0.718586 | 0.001588 | 0.001726 | 0.001668 |
| mag_sqr_q_test.test | RUN | 0.253334 | 0.522339 | 0.724370 | 0.001654 | 0.001786 | 0.001535 |
| minus_q_test.test | RUN | 0.253390 | 0.531444 | 0.733997 | 0.001706 | 0.001684 | 0.001684 |
| minus_eq_qq_test.test | RUN | 0.250288 | 0.535626 | 0.739609 | 0.001586 | 0.001590 | 0.001695 |
| minus_qq_test.test | RUN | 0.251874 | 0.535352 | 0.737176 | 0.001607 | 0.001650 | 0.001636 |
| mul_eq_qs_test.test | RUN | 0.250813 | 0.505443 | 0.714423 | 0.001681 | 0.001732 | 0.001644 |
| mul_qs_test.test | RUN | 0.253465 | 0.524045 | 0.740799 | 0.001740 | 0.001783 | 0.001659 |
| mul_qv_test.test | RUN | 0.309674 | 0.724728 | 0.957395 | 0.001746 | 0.001737 | 0.001724 |
| mul_qq_test.test | RUN | 0.305595 | 0.730137 | 0.919850 | 0.001728 | 0.001795 | 0.001356 |
| mul_eq_qq_test.test | RUN | 0.299483 | 0.732946 | 0.917050 | 0.001658 | 0.001680 | 0.001571 |
| plus_eq_qq_test.test | RUN | 0.252916 | 0.516385 | 0.754181 | 0.001673 | 0.001550 | 0.001632 |
| plus_qq_test.test | RUN | 0.256045 | 0.533144 | 0.740511 | 0.001657 | 0.001773 | 0.001754 |
| scalar_cast_q_test.test | RUN | 0.250129 | 0.493616 | 0.764376 | 0.001564 | 0.001800 | 0.001510 |
| slerp_test.test | RUN | 0.274382 | 1.010970 | 0.880698 | 0.018073 | 0.014840 | 0.015707 |
| convert_to_test.test | RUN | 0.371322 | 0.918727 | 1.376477 | 0.001843 | 0.001679 | 0.001622 |
| rot_mat_test.test | RUN | 0.613753 | 4.144435 | 3.998055 | 0.053662 | 0.039398 | 0.035319 |
| rot_quat_test.test | RUN | 0.311080 | 0.857026 | 0.967098 | 0.001770 | 0.001826 | 0.001742 |
| rotx_mat_test.test | RUN | 0.332433 | 1.125899 | 1.248112 | 0.001636 | 0.001731 | 0.001750 |
| rotx_quat_test.test | RUN | 0.308944 | 0.725587 | 0.895868 | 0.001818 | 0.001701 | 0.001625 |
| roty_mat_test.test | RUN | 0.341389 | 1.123831 | 1.210834 | 0.001680 | 0.001762 | 0.001665 |
| roty_quat_test.test | RUN | 0.309623 | 0.724070 | 0.950268 | 0.001655 | 0.001747 | 0.001590 |
| rotz_mat_test.test | RUN | 0.337739 | 1.252821 | 1.308115 | 0.001826 | 0.001762 | 0.001730 |
| rotz_quat_test.test | RUN | 0.304691 | 0.740555 | 0.872165 | 0.001564 | 0.001560 | 0.001634 |
| zero_vec_test.test | RUN | 0.261651 | 0.637155 | 0.726364 | 0.001748 | 0.001547 | 0.001472 |
| zero_mat_test.test | RUN | 0.322181 | 1.012871 | 1.045392 | 0.001367 | 0.001713 | 0.001722 |
| zero_quat_test.test | RUN | 0.252575 | 0.525864 | 0.760100 | 0.001527 | 0.001580 | 0.001492 |
| identity_mat_test.test | RUN | 0.301619 | 0.766735 | 0.955172 | 0.001647 | 0.001641 | 0.001349 |
| identity_quat_test.test | RUN | 0.260049 | 0.498410 | 0.709568 | 0.001727 | 0.001816 | 0.001694 |
| col_test.test | RUN | 0.469466 | 1.620854 | 2.096478 | 0.001704 | 0.001706 | 0.001694 |
| col_mat_test.test | RUN | 0.319182 | 0.745048 | 1.013864 | 0.001556 | 0.001773 | 0.001630 |
| neg_col_test.test | RUN | 0.349410 | 1.013291 | 1.280597 | 0.001486 | 0.001675 | 0.001497 |
| neg_row_test.test | RUN | 0.360796 | 1.026526 | 1.269423 | 0.001674 | 0.001688 | 0.001560 |
| del_col_test.test | RUN | 0.368494 | 1.127116 | 1.270446 | 0.001743 | 0.001812 | 0.001611 |
| del_row_test.test | RUN | 0.356300 | 1.111684 | 1.314729 | 0.001526 | 0.001774 | 0.001748 |
| del_row_col_test.test | RUN | 0.515825 | 2.122337 | 2.401334 | 0.001760 | 0.001776 | 0.001732 |
| swap_cols_test.test | RUN | 0.632267 | 2.821954 | 2.983798 | 0.001684 | 0.001689 | 0.001674 |
| swap_rows_test.test | RUN | 0.651993 | 2.967736 | 2.894976 | 0.001542 | 0.001688 | 0.001682 |
| diag_test.test | RUN | 0.322593 | 0.765558 | 1.040146 | 0.001621 | 0.001740 | 0.001751 |
| diag_mat_test.test | RUN | 0.325426 | 0.740976 | 1.027883 | 0.001728 | 0.001545 | 0.001721 |
| row_test.test | RUN | 0.475504 | 1.593877 | 2.103265 | 0.001615 | 0.001795 | 0.001626 |
| row_mat_test.test | RUN | 0.314563 | 0.706123 | 0.947994 | 0.001789 | 0.001637 | 0.001690 |
| transpose_test.test | RUN | 0.374885 | 1.095464 | 1.311972 | 0.001540 | 0.001638 | 0.001503 |
| translation_test.test | RUN | 0.290143 | 0.678838 | 0.961925 | 0.001623 | 0.001699 | 0.001584 |
| translation_mat_test.test | RUN | 0.321037 | 0.702697 | 1.040244 | 0.001561 | 0.001517 | 0.001490 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.113117 | 0.214655 | 0.274599 | — | — | — |
| swizzle2_test2.test | RUN | 0.137043 | 0.306415 | 0.422249 | 0.001542 | 0.001675 | 0.001631 |
| swizzle2_test3.test | RUN | 0.141539 | 0.301288 | 0.409683 | 0.001495 | 0.001494 | 0.001690 |
| swizzle2_test4.test | RUN | 0.133805 | 0.294837 | 0.407385 | 0.001256 | 0.001804 | 0.001539 |
| swizzle2_test.test | RUN | 0.433682 | 0.830350 | 1.370651 | 0.001657 | 0.001597 | 0.001654 |
| swizzle3_test2.test | RUN | 0.153447 | 0.317055 | 0.460974 | 0.001741 | 0.001642 | 0.001466 |
| swizzle3_test3.test | RUN | 0.151007 | 0.325756 | 0.476384 | 0.001470 | 0.001516 | 0.001473 |
| swizzle3_test4.test | RUN | 0.153543 | 0.308648 | 0.458816 | 0.001552 | 0.001548 | 0.001563 |
| swizzle3_test.test | RUN | 0.428978 | 0.843895 | 1.362563 | 0.001565 | 0.001406 | 0.001778 |
| swizzle4_test2.test | RUN | 0.257149 | 0.453155 | 0.790392 | 0.001464 | 0.001767 | 0.001734 |
| swizzle4_test3.test | RUN | 0.254727 | 0.483698 | 0.822395 | 0.001538 | 0.001485 | 0.001646 |
| swizzle4_test4.test | RUN | 0.264822 | 0.449801 | 0.777536 | 0.001578 | 0.001354 | 0.001768 |
| swizzle4_test.test | RUN | 0.432897 | 0.928397 | 1.402747 | 0.001640 | 0.001578 | 0.001631 |
| deduce_scalar_test.test | COMPILE | 0.022092 | 0.044723 | 0.075605 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.168158 | 0.349880 | 0.450166 | 0.001508 | 0.001841 | 0.001552 |
| deduce_scalar_mv_test.test | RUN | 0.197633 | 0.411184 | 0.560673 | 0.001563 | 0.001626 | 0.001670 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.018021 | 0.030952 | 0.053285 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.020294 | 0.041560 | 0.064476 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.019540 | 0.039449 | 0.065147 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.020066 | 0.039658 | 0.062015 | — | — | — |
| interop_test.test | RUN | 0.205632 | 0.507770 | 0.745050 | 0.000748 | 0.000760 | 0.001618 |
| transform_test.test | RUN | 0.380464 | 0.673351 | 1.140741 | 0.001259 | 0.001217 | 0.001206 |
| projection_test.test | RUN | 0.243688 | 0.584787 | 0.764655 | 0.001388 | 0.001303 | 0.001243 |
| scalar_traits_test.test | COMPILE | 0.020437 | 0.041842 | 0.069053 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.905×† | 0.965×, 0.845× | 1.088× |
| clang | 0.929× | 0.931×, 0.927× | 0.973× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000981s | 0.000959s | 0.000976s | byte equality observed |
| access_q_test.test | 10 | 0.000988s | 0.000957s | 0.001001s | byte equality observed |
| access_v_test.test | 10 | 0.000981s | 0.000996s | 0.000993s | byte equality observed |
| assign_test.test | 10 | 0.000991s | 0.000977s | 0.000986s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001022s | 0.000997s | 0.000977s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000980s | 0.000994s | 0.001006s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000990s | 0.001000s | 0.001002s | byte equality observed |
| col_mat_test.test | 10 | 0.001011s | 0.000983s | 0.000973s | byte equality observed |
| col_test.test | 10 | 0.000983s | 0.000998s | 0.000965s | byte equality observed |
| conjugate_test.test | 10 | 0.000979s | 0.001027s | 0.000994s | byte equality observed |
| convert_to_test.test | 10 | 0.000984s | 0.000995s | 0.000977s | byte equality observed |
| cross_test.test | 10 | 0.001016s | 0.001003s | 0.000983s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000986s | 0.000996s | 0.000981s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001033s | 0.000993s | 0.000978s | byte equality observed |
| del_col_test.test | 10 | 0.000994s | 0.000999s | 0.001010s | byte equality observed |
| del_row_col_test.test | 10 | 0.000991s | 0.001030s | 0.000991s | byte equality observed |
| del_row_test.test | 10 | 0.000992s | 0.001004s | 0.001001s | byte equality observed |
| determinant_test.test | 10 | 0.001037s | 0.000993s | 0.001013s | byte equality observed |
| diag_mat_test.test | 10 | 0.001015s | 0.000983s | 0.001005s | byte equality observed |
| diag_test.test | 10 | 0.000976s | 0.000995s | 0.000984s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000977s | 0.000978s | 0.000995s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000970s | 0.001030s | 0.000981s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000972s | 0.000997s | 0.001009s | byte equality observed |
| div_ms_test.test | 10 | 0.000983s | 0.000997s | 0.000965s | byte equality observed |
| div_qs_test.test | 10 | 0.000988s | 0.000982s | 0.000985s | byte equality observed |
| div_vs_test.test | 10 | 0.000978s | 0.000990s | 0.000972s | byte equality observed |
| dot_qq_test.test | 10 | 0.000986s | 0.001003s | 0.000963s | byte equality observed |
| dot_vv_test.test | 10 | 0.001009s | 0.000978s | 0.000961s | byte equality observed |
| eq_mm_test.test | 10 | 0.000998s | 0.001007s | 0.000972s | byte equality observed |
| eq_qq_test.test | 10 | 0.000992s | 0.000993s | 0.000996s | byte equality observed |
| eq_vv_test.test | 10 | 0.000991s | 0.000977s | 0.000978s | byte equality observed |
| identity_mat_test.test | 10 | 0.001015s | 0.000981s | 0.000971s | byte equality observed |
| identity_quat_test.test | 10 | 0.000984s | 0.000987s | 0.001005s | byte equality observed |
| interop_test.test | 10 | 0.000473s | 0.000466s | 0.000962s | byte equality observed |
| inverse_m_test.test | 10 | 0.001022s | 0.001033s | 0.001020s | byte equality observed |
| inverse_q_test.test | 10 | 0.000992s | 0.000975s | 0.000979s | byte equality observed |
| mag_q_test.test | 10 | 0.001004s | 0.000988s | 0.000991s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001002s | 0.001013s | 0.000997s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000984s | 0.000994s | 0.001014s | byte equality observed |
| mag_v_test.test | 10 | 0.000983s | 0.001011s | 0.001009s | byte equality observed |
| mat_index_test.test | 10 | 0.001002s | 0.000985s | 0.000971s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000970s | 0.000995s | 0.000963s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000982s | 0.000973s | 0.000969s | byte equality observed |
| math_test.test | 10 | 0.001510s | 0.001448s | 0.001302s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000982s | 0.000976s | 0.000983s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001019s | 0.000985s | 0.000989s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000978s | 0.001003s | 0.000986s | byte equality observed |
| minus_m_test.test | 10 | 0.001004s | 0.000995s | 0.000984s | byte equality observed |
| minus_mm_test.test | 10 | 0.000974s | 0.000965s | 0.000967s | byte equality observed |
| minus_q_test.test | 10 | 0.001017s | 0.001002s | 0.000983s | byte equality observed |
| minus_qq_test.test | 10 | 0.001001s | 0.000978s | 0.000979s | byte equality observed |
| minus_v_test.test | 10 | 0.000961s | 0.000986s | 0.000984s | byte equality observed |
| minus_vv_test.test | 10 | 0.000963s | 0.000970s | 0.000971s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000994s | 0.000974s | 0.000982s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000987s | 0.001003s | 0.000985s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001006s | 0.001029s | 0.000985s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000981s | 0.001017s | 0.000967s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001007s | 0.001015s | 0.000981s | byte equality observed |
| mul_mm_test.test | 10 | 0.000994s | 0.001077s | 0.000982s | byte equality observed |
| mul_ms_test.test | 10 | 0.000976s | 0.001000s | 0.001001s | byte equality observed |
| mul_mv_test.test | 10 | 0.001000s | 0.001013s | 0.000958s | byte equality observed |
| mul_qq_test.test | 10 | 0.001009s | 0.000999s | 0.000976s | byte equality observed |
| mul_qs_test.test | 10 | 0.000979s | 0.001015s | 0.000954s | byte equality observed |
| mul_qv_test.test | 10 | 0.000999s | 0.001020s | 0.001011s | byte equality observed |
| mul_sm_test.test | 10 | 0.000987s | 0.001023s | 0.001012s | byte equality observed |
| mul_sv_test.test | 10 | 0.001000s | 0.001011s | 0.000996s | byte equality observed |
| mul_vm_test.test | 10 | 0.000980s | 0.001022s | 0.000982s | byte equality observed |
| mul_vs_test.test | 10 | 0.001008s | 0.001039s | 0.000978s | byte equality observed |
| neg_col_test.test | 10 | 0.000984s | 0.001068s | 0.000968s | byte equality observed |
| neg_row_test.test | 10 | 0.000976s | 0.001025s | 0.000981s | byte equality observed |
| normalize_q_test.test | 10 | 0.001021s | 0.000990s | 0.001009s | byte equality observed |
| normalize_v_test.test | 10 | 0.000998s | 0.001026s | 0.000976s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001002s | 0.001011s | 0.000978s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000984s | 0.001005s | 0.000985s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000996s | 0.001021s | 0.000994s | byte equality observed |
| plus_mm_test.test | 10 | 0.000992s | 0.001048s | 0.000977s | byte equality observed |
| plus_qq_test.test | 10 | 0.000983s | 0.000991s | 0.001004s | byte equality observed |
| plus_vv_test.test | 10 | 0.001007s | 0.000997s | 0.001002s | byte equality observed |
| projection_test.test | 10 | 0.000993s | 0.001008s | 0.000989s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001004s | 0.000971s | 0.000973s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000957s | 0.000967s | 0.000980s | byte equality observed |
| rot_mat_test.test | 1 | 0.036155s | 0.024234s | 0.025606s | byte equality observed |
| rot_quat_test.test | 10 | 0.000969s | 0.000998s | 0.000940s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000974s | 0.001028s | 0.000981s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001026s | 0.001060s | 0.000989s | byte equality observed |
| roty_mat_test.test | 10 | 0.001039s | 0.001028s | 0.001023s | byte equality observed |
| roty_quat_test.test | 10 | 0.001030s | 0.001016s | 0.000994s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001020s | 0.001054s | 0.001020s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001018s | 0.001043s | 0.001010s | byte equality observed |
| row_mat_test.test | 10 | 0.000977s | 0.000991s | 0.000985s | byte equality observed |
| row_test.test | 10 | 0.000990s | 0.001029s | 0.000981s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000991s | 0.001010s | 0.000985s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000999s | 0.001004s | 0.000982s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000983s | 0.001000s | 0.000955s | byte equality observed |
| slerp_test.test | 2 | 0.013104s | 0.010904s | 0.011482s | byte equality observed |
| swap_cols_test.test | 10 | 0.000944s | 0.000954s | 0.000941s | byte equality observed |
| swap_rows_test.test | 10 | 0.000968s | 0.001009s | 0.000961s | byte equality observed |
| swizzle2_test.test | 10 | 0.001003s | 0.000992s | 0.000958s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000986s | 0.001010s | 0.000967s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000985s | 0.001015s | 0.000978s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000989s | 0.001015s | 0.000967s | byte equality observed |
| swizzle3_test.test | 10 | 0.000989s | 0.001011s | 0.000948s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000961s | 0.000976s | 0.000972s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001014s | 0.000997s | 0.001018s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001009s | 0.000982s | 0.001007s | byte equality observed |
| swizzle4_test.test | 10 | 0.001014s | 0.001031s | 0.000965s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001008s | 0.001045s | 0.000977s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000985s | 0.001058s | 0.000982s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000976s | 0.001115s | 0.000970s | byte equality observed |
| to_string_test.test | 10 | 0.001008s | 0.001018s | 0.001005s | byte equality observed |
| transform_test.test | 10 | 0.001000s | 0.001040s | 0.000972s | byte equality observed |
| translation_mat_test.test | 10 | 0.000972s | 0.000980s | 0.000976s | byte equality observed |
| translation_test.test | 10 | 0.000989s | 0.001003s | 0.000993s | byte equality observed |
| transpose_test.test | 10 | 0.000986s | 0.001001s | 0.000990s | byte equality observed |
| vec_index_test.test | 10 | 0.000969s | 0.000972s | 0.000979s | byte equality observed |
| vec_register_test.test | 10 | 0.000963s | 0.000997s | 0.000968s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000974s | 0.000964s | 0.001004s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000980s | 0.000992s | 0.000974s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000980s | 0.000983s | 0.000989s | byte equality observed |
| zero_mat_test.test | 10 | 0.001004s | 0.000977s | 0.000993s | byte equality observed |
| zero_quat_test.test | 10 | 0.000992s | 0.000973s | 0.000991s | byte equality observed |
| zero_vec_test.test | 10 | 0.000978s | 0.001010s | 0.000988s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
