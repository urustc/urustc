# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.296115 | 0.837034 | 0.944710 | 0.002052 | 0.002108 | 0.002080 |
| mat_traits_array_test.test | RUN | 0.238014 | 0.849735 | 0.733789 | 0.001640 | 0.001486 | 0.001450 |
| mat_traits_std_array_test.test | RUN | 0.236942 | 0.658650 | 0.748067 | 0.001518 | 0.001576 | 0.001390 |
| vec_traits_array_test.test | RUN | 0.209534 | 0.643869 | 0.624219 | 0.001386 | 0.001706 | 0.001561 |
| vec_traits_gnuc_test.test | RUN | 0.388117 | 0.814023 | 1.263932 | 0.001432 | 0.001694 | 0.001535 |
| vec_traits_std_array_test.test | RUN | 0.206727 | 0.499256 | 0.622392 | 0.001680 | 0.001514 | 0.001616 |
| quat_traits_array_test.test | RUN | 0.205100 | 0.680834 | 0.607598 | 0.001409 | 0.001393 | 0.001538 |
| quat_traits_std_array_test.test | RUN | 0.203091 | 0.508949 | 0.615289 | 0.001450 | 0.001454 | 0.001386 |
| access_m_test.test | RUN | 0.321611 | 1.265127 | 1.430461 | 0.001523 | 0.001640 | 0.001482 |
| access_m_fail1.test | COMPILE_FAIL | 0.030882 | 0.054272 | 0.090078 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.031863 | 0.054044 | 0.094635 | — | — | — |
| access_q_test.test | RUN | 0.267077 | 0.619871 | 0.830576 | 0.001603 | 0.001498 | 0.001609 |
| access_q_fail.test | COMPILE_FAIL | 0.023904 | 0.041279 | 0.072231 | — | — | — |
| access_v_test.test | RUN | 0.265260 | 0.657215 | 0.830985 | 0.001395 | 0.001608 | 0.001637 |
| access_v_fail1.test | COMPILE_FAIL | 0.020462 | 0.037605 | 0.066769 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.021454 | 0.037998 | 0.064429 | — | — | — |
| assign_test.test | RUN | 0.403214 | 1.025585 | 1.464532 | 0.001453 | 0.001698 | 0.001618 |
| to_string_test.test | RUN | 0.485828 | 1.697802 | 8.772294 | 0.001401 | 0.001760 | 0.001609 |
| cmp_vv_test.test | RUN | 0.328017 | 0.833007 | 1.003885 | 0.001610 | 0.001526 | 0.001568 |
| cross_test.test | RUN | 0.324065 | 0.747976 | 0.995722 | 0.001414 | 0.001726 | 0.001508 |
| div_eq_vs_test.test | RUN | 0.303274 | 0.701964 | 0.960992 | 0.001446 | 0.001653 | 0.001604 |
| div_vs_test.test | RUN | 0.320347 | 0.853781 | 1.028454 | 0.001654 | 0.001721 | 0.001499 |
| dot_vv_test.test | RUN | 0.311466 | 0.767783 | 0.954562 | 0.001487 | 0.001660 | 0.001644 |
| eq_vv_test.test | RUN | 0.339442 | 0.869894 | 1.053175 | 0.001655 | 0.001627 | 0.001630 |
| mag_v_test.test | RUN | 0.313294 | 0.713086 | 0.928532 | 0.001644 | 0.001516 | 0.001664 |
| mag_sqr_v_test.test | RUN | 0.305748 | 0.705248 | 0.909848 | 0.001910 | 0.001649 | 0.001539 |
| minus_v_test.test | RUN | 0.321843 | 0.820241 | 1.000897 | 0.001626 | 0.001690 | 0.001377 |
| minus_eq_vv_test.test | RUN | 0.305922 | 0.800427 | 0.978644 | 0.001486 | 0.001752 | 0.001575 |
| minus_vv_test.test | RUN | 0.325715 | 0.866658 | 1.027378 | 0.001622 | 0.001678 | 0.001443 |
| mul_eq_vs_test.test | RUN | 0.306428 | 0.708674 | 0.954510 | 0.001452 | 0.001657 | 0.001649 |
| mul_vs_test.test | RUN | 0.321348 | 0.855061 | 1.035990 | 0.001442 | 0.001668 | 0.001682 |
| mul_sv_test.test | RUN | 0.325737 | 0.860543 | 1.037315 | 0.001521 | 0.001653 | 0.001395 |
| mul_vm_test.test | RUN | 0.450837 | 1.542787 | 1.582351 | 0.001566 | 0.001632 | 0.001629 |
| normalize_v_test.test | RUN | 0.331645 | 1.056295 | 1.050550 | 0.001737 | 0.001577 | 0.001519 |
| plus_eq_vv_test.test | RUN | 0.314870 | 0.819316 | 0.983696 | 0.001486 | 0.001486 | 0.001593 |
| plus_vv_test.test | RUN | 0.326096 | 0.875834 | 1.010979 | 0.001444 | 0.001707 | 0.001583 |
| scalar_cast_v_test.test | RUN | 0.299825 | 0.653779 | 0.858672 | 0.001486 | 0.001620 | 0.001567 |
| vec_index_test.test | RUN | 0.262490 | 0.661802 | 0.800014 | 0.001486 | 0.001577 | 0.001624 |
| vec_register_test.test | RUN | 0.175731 | 0.599576 | 0.599987 | 0.001626 | 0.001506 | 0.001662 |
| cmp_mm_test.test | RUN | 0.555439 | 1.921022 | 2.134886 | 0.001647 | 0.001620 | 0.001570 |
| determinant_test.test | RUN | 0.364567 | 0.965482 | 1.138059 | 0.001556 | 0.001721 | 0.001654 |
| div_eq_ms_test.test | RUN | 0.358662 | 0.902611 | 1.291331 | 0.001436 | 0.001525 | 0.001648 |
| div_ms_test.test | RUN | 0.429440 | 1.442019 | 1.573506 | 0.001744 | 0.001388 | 0.001721 |
| eq_mm_test.test | RUN | 0.516493 | 1.768192 | 2.008549 | 0.001524 | 0.001656 | 0.001606 |
| minus_m_test.test | RUN | 0.412641 | 1.417687 | 1.540735 | 0.001397 | 0.001636 | 0.001589 |
| minus_eq_mm_test.test | RUN | 0.396706 | 1.314739 | 1.418713 | 0.001404 | 0.001639 | 0.001646 |
| minus_mm_test.test | RUN | 0.435895 | 1.673882 | 1.679681 | 0.001597 | 0.001655 | 0.001687 |
| mul_eq_mm_test.test | RUN | 0.367242 | 1.231607 | 1.267208 | 0.001628 | 0.001558 | 0.001636 |
| mul_eq_ms_test.test | RUN | 0.364859 | 0.903317 | 1.299076 | 0.001552 | 0.001673 | 0.001520 |
| mul_mm_test.test | RUN | 0.550565 | 2.747256 | 2.127297 | 0.001525 | 0.001652 | 0.001651 |
| mul_ms_test.test | RUN | 0.436783 | 1.456370 | 1.646088 | 0.001476 | 0.001643 | 0.001692 |
| mul_sm_test.test | RUN | 0.428307 | 1.440867 | 1.623577 | 0.001686 | 0.001574 | 0.001665 |
| mul_mv_test.test | RUN | 0.441307 | 1.556900 | 1.644132 | 0.001623 | 0.001592 | 0.001606 |
| inverse_m_test.test | RUN | 0.589074 | 2.797486 | 2.263381 | 0.001794 | 0.001539 | 0.001467 |
| plus_eq_mm_test.test | RUN | 0.394051 | 1.318118 | 1.437435 | 0.001612 | 0.001629 | 0.001674 |
| plus_mm_test.test | RUN | 0.440950 | 1.693152 | 1.657859 | 0.001525 | 0.001629 | 0.001592 |
| scalar_cast_m_test.test | RUN | 0.339140 | 0.755283 | 1.048905 | 0.001597 | 0.001607 | 0.001669 |
| mat_index_test.test | RUN | 0.275993 | 0.709343 | 0.900348 | 0.001641 | 0.001393 | 0.001633 |
| cmp_qq_test.test | RUN | 0.298640 | 0.666551 | 0.873859 | 0.001685 | 0.001561 | 0.001640 |
| conjugate_test.test | RUN | 0.294262 | 0.676514 | 0.908948 | 0.001472 | 0.001674 | 0.001628 |
| normalize_q_test.test | RUN | 0.303658 | 0.755765 | 0.944930 | 0.001404 | 0.001489 | 0.001526 |
| div_eq_qs_test.test | RUN | 0.294367 | 0.643060 | 0.888853 | 0.001503 | 0.001561 | 0.001580 |
| div_qs_test.test | RUN | 0.298371 | 0.693260 | 0.907352 | 0.001699 | 0.001538 | 0.001658 |
| dot_qq_test.test | RUN | 0.297122 | 0.659301 | 0.917031 | 0.001452 | 0.001678 | 0.001683 |
| eq_qq_test.test | RUN | 0.301583 | 0.699900 | 0.894515 | 0.001482 | 0.001666 | 0.001347 |
| inverse_q_test.test | RUN | 0.356811 | 0.921497 | 1.153196 | 0.001467 | 0.001632 | 0.001394 |
| mag_q_test.test | RUN | 0.298271 | 0.689097 | 0.902175 | 0.001634 | 0.001650 | 0.001563 |
| mag_sqr_q_test.test | RUN | 0.301458 | 0.685540 | 0.896030 | 0.001590 | 0.001699 | 0.001656 |
| minus_q_test.test | RUN | 0.291427 | 0.680823 | 0.908888 | 0.001392 | 0.001674 | 0.001608 |
| minus_eq_qq_test.test | RUN | 0.301683 | 0.680440 | 0.907539 | 0.001570 | 0.001547 | 0.001571 |
| minus_qq_test.test | RUN | 0.301360 | 0.701749 | 0.917291 | 0.001651 | 0.001806 | 0.001350 |
| mul_eq_qs_test.test | RUN | 0.296607 | 0.642457 | 0.887081 | 0.001632 | 0.001659 | 0.001678 |
| mul_qs_test.test | RUN | 0.293193 | 0.683886 | 0.899312 | 0.001501 | 0.001663 | 0.001587 |
| mul_qv_test.test | RUN | 0.369070 | 0.938128 | 1.183056 | 0.001539 | 0.001590 | 0.001416 |
| mul_qq_test.test | RUN | 0.351508 | 0.955223 | 1.139942 | 0.001605 | 0.001700 | 0.001392 |
| mul_eq_qq_test.test | RUN | 0.351376 | 0.949219 | 1.133561 | 0.001443 | 0.001641 | 0.001642 |
| plus_eq_qq_test.test | RUN | 0.294770 | 0.693045 | 0.907401 | 0.001595 | 0.001235 | 0.001610 |
| plus_qq_test.test | RUN | 0.300731 | 0.700537 | 0.921247 | 0.001570 | 0.001442 | 0.001597 |
| scalar_cast_q_test.test | RUN | 0.297408 | 0.660565 | 0.905757 | 0.001701 | 0.001557 | 0.001421 |
| slerp_test.test | RUN | 0.321317 | 1.319943 | 1.081022 | 0.023148 | 0.020319 | 0.021482 |
| convert_to_test.test | RUN | 0.437500 | 1.223503 | 1.664979 | 0.001630 | 0.001642 | 0.001481 |
| rot_mat_test.test | RUN | 0.768447 | 5.607522 | 5.336656 | 0.052824 | 0.051669 | 0.053315 |
| rot_quat_test.test | RUN | 0.359120 | 1.130907 | 1.181364 | 0.001675 | 0.001630 | 0.001678 |
| rotx_mat_test.test | RUN | 0.396352 | 1.469035 | 1.548531 | 0.001674 | 0.001726 | 0.001616 |
| rotx_quat_test.test | RUN | 0.356632 | 0.954392 | 1.108355 | 0.001544 | 0.001698 | 0.001727 |
| roty_mat_test.test | RUN | 0.394116 | 1.489144 | 1.536185 | 0.001822 | 0.001650 | 0.001628 |
| roty_quat_test.test | RUN | 0.360952 | 0.953106 | 1.107542 | 0.001745 | 0.001736 | 0.001648 |
| rotz_mat_test.test | RUN | 0.404954 | 1.692031 | 1.636051 | 0.001517 | 0.001646 | 0.001554 |
| rotz_quat_test.test | RUN | 0.359521 | 0.955876 | 1.050317 | 0.001681 | 0.001597 | 0.001584 |
| zero_vec_test.test | RUN | 0.304791 | 0.837230 | 0.931344 | 0.001613 | 0.001507 | 0.001587 |
| zero_mat_test.test | RUN | 0.381554 | 1.365598 | 1.344768 | 0.001579 | 0.001695 | 0.001610 |
| zero_quat_test.test | RUN | 0.295670 | 0.678266 | 0.844076 | 0.001273 | 0.001738 | 0.001533 |
| identity_mat_test.test | RUN | 0.348137 | 1.012976 | 1.149614 | 0.001485 | 0.001664 | 0.001567 |
| identity_quat_test.test | RUN | 0.294764 | 0.667599 | 0.890370 | 0.001682 | 0.001703 | 0.001600 |
| col_test.test | RUN | 0.578500 | 2.104507 | 2.573483 | 0.001560 | 0.001670 | 0.001646 |
| col_mat_test.test | RUN | 0.377204 | 0.951407 | 1.174412 | 0.001746 | 0.001714 | 0.001605 |
| neg_col_test.test | RUN | 0.420467 | 1.328103 | 1.536636 | 0.001554 | 0.001752 | 0.001628 |
| neg_row_test.test | RUN | 0.431159 | 1.353156 | 1.561021 | 0.001613 | 0.001623 | 0.001600 |
| del_col_test.test | RUN | 0.436593 | 1.489891 | 1.568589 | 0.001677 | 0.001630 | 0.001584 |
| del_row_test.test | RUN | 0.433739 | 1.469931 | 1.573599 | 0.001689 | 0.001708 | 0.001617 |
| del_row_col_test.test | RUN | 0.624495 | 2.802491 | 3.003567 | 0.001654 | 0.001694 | 0.001630 |
| swap_cols_test.test | RUN | 0.761975 | 3.793752 | 3.683878 | 0.001641 | 0.001666 | 0.001616 |
| swap_rows_test.test | RUN | 0.796253 | 3.987422 | 3.685538 | 0.001602 | 0.001601 | 0.001595 |
| diag_test.test | RUN | 0.378943 | 0.981676 | 1.352543 | 0.001621 | 0.001567 | 0.001532 |
| diag_mat_test.test | RUN | 0.390888 | 0.985286 | 1.214196 | 0.001573 | 0.001544 | 0.001639 |
| row_test.test | RUN | 0.574655 | 2.106819 | 2.536718 | 0.001571 | 0.001613 | 0.001351 |
| row_mat_test.test | RUN | 0.377278 | 0.920717 | 1.194850 | 0.001706 | 0.001675 | 0.001628 |
| transpose_test.test | RUN | 0.441514 | 1.420595 | 1.578203 | 0.001532 | 0.001452 | 0.001525 |
| translation_test.test | RUN | 0.348652 | 0.902501 | 1.183210 | 0.001448 | 0.001714 | 0.001559 |
| translation_mat_test.test | RUN | 0.393742 | 0.924324 | 1.286363 | 0.001524 | 0.001575 | 0.001621 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.130985 | 0.258671 | 0.366161 | — | — | — |
| swizzle2_test2.test | RUN | 0.158551 | 0.387655 | 0.477803 | 0.001477 | 0.001596 | 0.001487 |
| swizzle2_test3.test | RUN | 0.162281 | 0.392208 | 0.489036 | 0.001380 | 0.001505 | 0.001527 |
| swizzle2_test4.test | RUN | 0.158404 | 0.385970 | 0.473515 | 0.001533 | 0.001696 | 0.001606 |
| swizzle2_test.test | RUN | 0.520097 | 1.096565 | 1.602738 | 0.001658 | 0.001668 | 0.001660 |
| swizzle3_test2.test | RUN | 0.180013 | 0.418087 | 0.532277 | 0.001767 | 0.001653 | 0.001630 |
| swizzle3_test3.test | RUN | 0.182366 | 0.411226 | 0.539989 | 0.001606 | 0.001476 | 0.001651 |
| swizzle3_test4.test | RUN | 0.177607 | 0.413311 | 0.539360 | 0.001514 | 0.001591 | 0.001618 |
| swizzle3_test.test | RUN | 0.505736 | 1.127266 | 1.642338 | 0.001579 | 0.001601 | 0.001622 |
| swizzle4_test2.test | RUN | 0.308895 | 0.615690 | 0.934502 | 0.001581 | 0.001668 | 0.001598 |
| swizzle4_test3.test | RUN | 0.308352 | 0.623496 | 0.955003 | 0.001399 | 0.001460 | 0.001622 |
| swizzle4_test4.test | RUN | 0.308848 | 0.611115 | 0.906035 | 0.001636 | 0.001303 | 0.001603 |
| swizzle4_test.test | RUN | 0.511156 | 1.245973 | 1.703128 | 0.001320 | 0.001667 | 0.001583 |
| deduce_scalar_test.test | COMPILE | 0.026059 | 0.058161 | 0.081246 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.197208 | 0.459258 | 0.588134 | 0.001424 | 0.001716 | 0.001482 |
| deduce_scalar_mv_test.test | RUN | 0.234924 | 0.513005 | 0.687991 | 0.001472 | 0.001385 | 0.001644 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.021391 | 0.036271 | 0.061844 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.022621 | 0.048579 | 0.071437 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.019987 | 0.047994 | 0.069157 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.022925 | 0.049411 | 0.068745 | — | — | — |
| interop_test.test | RUN | 0.246892 | 0.623327 | 0.934436 | 0.000667 | 0.000544 | 0.001125 |
| transform_test.test | RUN | 0.433583 | 0.911752 | 1.383142 | 0.001147 | 0.001194 | 0.001174 |
| projection_test.test | RUN | 0.261241 | 0.707573 | 0.943734 | 0.001196 | 0.001156 | 0.001157 |
| scalar_traits_test.test | COMPILE | 0.024121 | 0.051114 | 0.073265 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.950× | 0.946×, 0.954× | 1.001× |
| clang | 0.987× | 0.994×, 0.981× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000972s | 0.000966s | 0.000951s | byte equality observed |
| access_q_test.test | 10 | 0.001006s | 0.001019s | 0.000953s | byte equality observed |
| access_v_test.test | 10 | 0.000954s | 0.000982s | 0.000969s | byte equality observed |
| assign_test.test | 10 | 0.000978s | 0.000999s | 0.000949s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001004s | 0.000956s | 0.000978s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000976s | 0.000969s | 0.000965s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001001s | 0.001010s | 0.000942s | byte equality observed |
| col_mat_test.test | 10 | 0.000965s | 0.000967s | 0.001002s | byte equality observed |
| col_test.test | 10 | 0.000995s | 0.001011s | 0.001005s | byte equality observed |
| conjugate_test.test | 10 | 0.000976s | 0.000975s | 0.000983s | byte equality observed |
| convert_to_test.test | 10 | 0.000980s | 0.000983s | 0.000960s | byte equality observed |
| cross_test.test | 10 | 0.001000s | 0.000975s | 0.001009s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000969s | 0.000977s | 0.001003s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000981s | 0.000976s | 0.000986s | byte equality observed |
| del_col_test.test | 10 | 0.000991s | 0.000975s | 0.000986s | byte equality observed |
| del_row_col_test.test | 10 | 0.000969s | 0.000967s | 0.000983s | byte equality observed |
| del_row_test.test | 10 | 0.001007s | 0.000977s | 0.000977s | byte equality observed |
| determinant_test.test | 10 | 0.001028s | 0.001000s | 0.001055s | byte equality observed |
| diag_mat_test.test | 10 | 0.000976s | 0.001018s | 0.000992s | byte equality observed |
| diag_test.test | 10 | 0.000991s | 0.000967s | 0.000992s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000981s | 0.000987s | 0.000995s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000967s | 0.000968s | 0.001030s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000988s | 0.000997s | 0.000979s | byte equality observed |
| div_ms_test.test | 10 | 0.000965s | 0.000978s | 0.000976s | byte equality observed |
| div_qs_test.test | 10 | 0.000964s | 0.000964s | 0.000983s | byte equality observed |
| div_vs_test.test | 10 | 0.000996s | 0.000976s | 0.000974s | byte equality observed |
| dot_qq_test.test | 10 | 0.001012s | 0.000988s | 0.000968s | byte equality observed |
| dot_vv_test.test | 10 | 0.000972s | 0.000977s | 0.000969s | byte equality observed |
| eq_mm_test.test | 10 | 0.001005s | 0.000999s | 0.000991s | byte equality observed |
| eq_qq_test.test | 10 | 0.000993s | 0.000980s | 0.000980s | byte equality observed |
| eq_vv_test.test | 10 | 0.000965s | 0.000984s | 0.000965s | byte equality observed |
| identity_mat_test.test | 10 | 0.000989s | 0.000942s | 0.000992s | byte equality observed |
| identity_quat_test.test | 10 | 0.000979s | 0.000998s | 0.000953s | byte equality observed |
| interop_test.test | 10 | 0.000449s | 0.000435s | 0.000972s | byte equality observed |
| inverse_m_test.test | 10 | 0.001019s | 0.001042s | 0.000986s | byte equality observed |
| inverse_q_test.test | 10 | 0.000994s | 0.001070s | 0.000931s | byte equality observed |
| mag_q_test.test | 10 | 0.000981s | 0.001003s | 0.000943s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000995s | 0.000969s | 0.000944s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001006s | 0.000972s | 0.000962s | byte equality observed |
| mag_v_test.test | 10 | 0.000966s | 0.000965s | 0.000982s | byte equality observed |
| mat_index_test.test | 10 | 0.000978s | 0.000974s | 0.000962s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000999s | 0.000962s | 0.000971s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000961s | 0.000952s | 0.000993s | byte equality observed |
| math_test.test | 10 | 0.001466s | 0.001438s | 0.001289s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000951s | 0.000948s | 0.000949s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000978s | 0.000979s | 0.001016s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000992s | 0.000968s | 0.000979s | byte equality observed |
| minus_m_test.test | 10 | 0.000955s | 0.000958s | 0.000963s | byte equality observed |
| minus_mm_test.test | 10 | 0.000996s | 0.000976s | 0.000978s | byte equality observed |
| minus_q_test.test | 10 | 0.000985s | 0.000974s | 0.000960s | byte equality observed |
| minus_qq_test.test | 10 | 0.000976s | 0.000959s | 0.000947s | byte equality observed |
| minus_v_test.test | 10 | 0.000981s | 0.000970s | 0.000952s | byte equality observed |
| minus_vv_test.test | 10 | 0.000992s | 0.001011s | 0.001012s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000983s | 0.000998s | 0.000993s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001007s | 0.000962s | 0.000958s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000994s | 0.000983s | 0.000991s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000932s | 0.001006s | 0.000973s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000969s | 0.000965s | 0.000963s | byte equality observed |
| mul_mm_test.test | 10 | 0.000960s | 0.001008s | 0.000950s | byte equality observed |
| mul_ms_test.test | 10 | 0.000962s | 0.000968s | 0.000967s | byte equality observed |
| mul_mv_test.test | 10 | 0.000966s | 0.000947s | 0.000961s | byte equality observed |
| mul_qq_test.test | 10 | 0.000969s | 0.000993s | 0.000992s | byte equality observed |
| mul_qs_test.test | 10 | 0.001007s | 0.001005s | 0.000982s | byte equality observed |
| mul_qv_test.test | 10 | 0.001020s | 0.000993s | 0.000994s | byte equality observed |
| mul_sm_test.test | 10 | 0.000974s | 0.000974s | 0.001016s | byte equality observed |
| mul_sv_test.test | 10 | 0.000968s | 0.000995s | 0.001015s | byte equality observed |
| mul_vm_test.test | 10 | 0.000983s | 0.000978s | 0.001004s | byte equality observed |
| mul_vs_test.test | 10 | 0.000975s | 0.000980s | 0.000990s | byte equality observed |
| neg_col_test.test | 10 | 0.000963s | 0.000954s | 0.000978s | byte equality observed |
| neg_row_test.test | 10 | 0.000971s | 0.000983s | 0.001009s | byte equality observed |
| normalize_q_test.test | 10 | 0.001005s | 0.000999s | 0.000973s | byte equality observed |
| normalize_v_test.test | 10 | 0.000991s | 0.000965s | 0.000990s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000987s | 0.000961s | 0.001008s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001002s | 0.000959s | 0.000958s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000958s | 0.000984s | 0.000974s | byte equality observed |
| plus_mm_test.test | 10 | 0.000979s | 0.000972s | 0.000940s | byte equality observed |
| plus_qq_test.test | 10 | 0.001006s | 0.000989s | 0.000976s | byte equality observed |
| plus_vv_test.test | 10 | 0.000985s | 0.000965s | 0.000976s | byte equality observed |
| projection_test.test | 10 | 0.000989s | 0.001000s | 0.001005s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000976s | 0.000954s | 0.000988s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000943s | 0.000969s | 0.000909s | byte equality observed |
| rot_mat_test.test | 1 | 0.037009s | 0.029406s | 0.033983s | byte equality observed |
| rot_quat_test.test | 10 | 0.000910s | 0.000914s | 0.000922s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000919s | 0.000936s | 0.000928s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000967s | 0.000981s | 0.000994s | byte equality observed |
| roty_mat_test.test | 10 | 0.001012s | 0.000995s | 0.001012s | byte equality observed |
| roty_quat_test.test | 10 | 0.001046s | 0.000988s | 0.001000s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000995s | 0.001012s | 0.000992s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001003s | 0.000996s | 0.001021s | byte equality observed |
| row_mat_test.test | 10 | 0.000993s | 0.000935s | 0.001001s | byte equality observed |
| row_test.test | 10 | 0.001003s | 0.000970s | 0.001014s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000976s | 0.000983s | 0.000973s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000968s | 0.000988s | 0.000996s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000951s | 0.000980s | 0.000998s | byte equality observed |
| slerp_test.test | 2 | 0.016622s | 0.014155s | 0.016406s | byte equality observed |
| swap_cols_test.test | 10 | 0.000911s | 0.000902s | 0.000901s | byte equality observed |
| swap_rows_test.test | 10 | 0.000905s | 0.000935s | 0.000923s | byte equality observed |
| swizzle2_test.test | 7 | 0.000924s | 0.000985s | 0.000951s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000979s | 0.000990s | 0.001004s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000957s | 0.000971s | 0.000953s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001034s | 0.000999s | 0.000962s | byte equality observed |
| swizzle3_test.test | 10 | 0.000994s | 0.000961s | 0.000998s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000976s | 0.000983s | 0.000966s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001006s | 0.000997s | 0.000951s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001003s | 0.001018s | 0.000984s | byte equality observed |
| swizzle4_test.test | 10 | 0.000991s | 0.001008s | 0.001013s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000992s | 0.000943s | 0.000974s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000994s | 0.000996s | 0.001004s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001001s | 0.000987s | 0.000951s | byte equality observed |
| to_string_test.test | 10 | 0.000996s | 0.001027s | 0.000993s | byte equality observed |
| transform_test.test | 10 | 0.000982s | 0.001009s | 0.000984s | byte equality observed |
| translation_mat_test.test | 10 | 0.000956s | 0.001009s | 0.001003s | byte equality observed |
| translation_test.test | 10 | 0.000965s | 0.000983s | 0.000970s | byte equality observed |
| transpose_test.test | 10 | 0.000991s | 0.000958s | 0.000974s | byte equality observed |
| vec_index_test.test | 10 | 0.000955s | 0.001001s | 0.000993s | byte equality observed |
| vec_register_test.test | 10 | 0.000964s | 0.000982s | 0.000958s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000979s | 0.000997s | 0.000956s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000988s | 0.000975s | 0.000987s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000980s | 0.001011s | 0.000960s | byte equality observed |
| zero_mat_test.test | 10 | 0.000989s | 0.001007s | 0.000964s | byte equality observed |
| zero_quat_test.test | 10 | 0.000989s | 0.000993s | 0.001000s | byte equality observed |
| zero_vec_test.test | 10 | 0.000971s | 0.000977s | 0.000957s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
