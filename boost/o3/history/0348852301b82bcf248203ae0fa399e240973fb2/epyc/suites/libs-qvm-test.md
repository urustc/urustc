# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.196418 | 0.553791 | 0.544656 | 0.002010 | 0.001904 | 0.002055 |
| mat_traits_array_test.test | RUN | 0.157462 | 0.544439 | 0.420291 | 0.001229 | 0.001458 | 0.001549 |
| mat_traits_std_array_test.test | RUN | 0.157997 | 0.421049 | 0.422285 | 0.001602 | 0.001481 | 0.001160 |
| vec_traits_array_test.test | RUN | 0.141485 | 0.422275 | 0.371802 | 0.001273 | 0.001553 | 0.001305 |
| vec_traits_gnuc_test.test | RUN | 0.246942 | 0.506909 | 0.685394 | 0.001542 | 0.001544 | 0.001505 |
| vec_traits_std_array_test.test | RUN | 0.138944 | 0.331082 | 0.349545 | 0.001466 | 0.001658 | 0.001503 |
| quat_traits_array_test.test | RUN | 0.133069 | 0.444011 | 0.354236 | 0.001378 | 0.001587 | 0.001640 |
| quat_traits_std_array_test.test | RUN | 0.136542 | 0.336174 | 0.345017 | 0.001390 | 0.001383 | 0.001559 |
| access_m_test.test | RUN | 0.209926 | 0.776654 | 0.799100 | 0.001357 | 0.001956 | 0.001318 |
| access_m_fail1.test | COMPILE_FAIL | 0.020525 | 0.035518 | 0.055913 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020347 | 0.033637 | 0.054312 | — | — | — |
| access_q_test.test | RUN | 0.178695 | 0.413087 | 0.481340 | 0.001550 | 0.001589 | 0.001511 |
| access_q_fail.test | COMPILE_FAIL | 0.016167 | 0.028175 | 0.049646 | — | — | — |
| access_v_test.test | RUN | 0.177844 | 0.430215 | 0.478297 | 0.001380 | 0.001772 | 0.001404 |
| access_v_fail1.test | COMPILE_FAIL | 0.014533 | 0.026531 | 0.044922 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014679 | 0.027281 | 0.044922 | — | — | — |
| assign_test.test | RUN | 0.258545 | 0.664195 | 0.851385 | 0.001686 | 0.001858 | 0.001507 |
| to_string_test.test | RUN | 0.321662 | 1.138701 | 5.048106 | 0.001462 | 0.003142 | 0.001676 |
| cmp_vv_test.test | RUN | 0.220785 | 0.550667 | 0.570501 | 0.001502 | 0.001719 | 0.001262 |
| cross_test.test | RUN | 0.213139 | 0.495275 | 0.567460 | 0.001455 | 0.001667 | 0.001657 |
| div_eq_vs_test.test | RUN | 0.207426 | 0.465508 | 0.574744 | 0.001426 | 0.001560 | 0.001342 |
| div_vs_test.test | RUN | 0.210458 | 0.579595 | 0.594328 | 0.001472 | 0.001789 | 0.001349 |
| dot_vv_test.test | RUN | 0.198893 | 0.524693 | 0.557023 | 0.001608 | 0.001539 | 0.001638 |
| eq_vv_test.test | RUN | 0.216111 | 0.578384 | 0.631690 | 0.001392 | 0.001769 | 0.001562 |
| mag_v_test.test | RUN | 0.209188 | 0.469214 | 0.548650 | 0.001685 | 0.001529 | 0.001375 |
| mag_sqr_v_test.test | RUN | 0.210479 | 0.467476 | 0.525638 | 0.001598 | 0.001792 | 0.001331 |
| minus_v_test.test | RUN | 0.217811 | 0.547121 | 0.580544 | 0.001336 | 0.001882 | 0.001451 |
| minus_eq_vv_test.test | RUN | 0.209396 | 0.539415 | 0.570220 | 0.001342 | 0.001549 | 0.001628 |
| minus_vv_test.test | RUN | 0.213709 | 0.577807 | 0.581086 | 0.001729 | 0.001527 | 0.001635 |
| mul_eq_vs_test.test | RUN | 0.202272 | 0.469208 | 0.538289 | 0.001539 | 0.001606 | 0.001481 |
| mul_vs_test.test | RUN | 0.216658 | 0.577444 | 0.581094 | 0.001393 | 0.001736 | 0.001306 |
| mul_sv_test.test | RUN | 0.218653 | 0.590083 | 0.579240 | 0.001370 | 0.001828 | 0.001390 |
| mul_vm_test.test | RUN | 0.298647 | 1.017784 | 0.853604 | 0.001394 | 0.001398 | 0.001638 |
| normalize_v_test.test | RUN | 0.220110 | 0.721102 | 0.608058 | 0.001430 | 0.001801 | 0.001540 |
| plus_eq_vv_test.test | RUN | 0.212146 | 0.534093 | 0.566073 | 0.001555 | 0.001608 | 0.001367 |
| plus_vv_test.test | RUN | 0.220792 | 0.593387 | 0.586416 | 0.001149 | 0.001832 | 0.001504 |
| scalar_cast_v_test.test | RUN | 0.198990 | 0.433170 | 0.486761 | 0.001366 | 0.001670 | 0.001613 |
| vec_index_test.test | RUN | 0.178502 | 0.447771 | 0.451463 | 0.001273 | 0.001675 | 0.001435 |
| vec_register_test.test | RUN | 0.116854 | 0.399697 | 0.320346 | 0.001656 | 0.001507 | 0.001679 |
| cmp_mm_test.test | RUN | 0.337711 | 1.271189 | 1.176968 | 0.001646 | 0.001866 | 0.001245 |
| determinant_test.test | RUN | 0.233315 | 0.669559 | 0.638117 | 0.001581 | 0.001786 | 0.001677 |
| div_eq_ms_test.test | RUN | 0.239410 | 0.655821 | 0.717989 | 0.001530 | 0.001562 | 0.001726 |
| div_ms_test.test | RUN | 0.274001 | 0.970202 | 0.897169 | 0.001432 | 0.001914 | 0.001562 |
| eq_mm_test.test | RUN | 0.320669 | 1.122371 | 1.140228 | 0.001767 | 0.001960 | 0.001583 |
| minus_m_test.test | RUN | 0.282960 | 0.904737 | 0.853925 | 0.001560 | 0.001834 | 0.001530 |
| minus_eq_mm_test.test | RUN | 0.257096 | 0.853483 | 0.821446 | 0.001450 | 0.001603 | 0.001503 |
| minus_mm_test.test | RUN | 0.286821 | 1.050651 | 0.959363 | 0.001828 | 0.001766 | 0.001605 |
| mul_eq_mm_test.test | RUN | 0.252713 | 0.796565 | 0.696052 | 0.001764 | 0.001682 | 0.001720 |
| mul_eq_ms_test.test | RUN | 0.242790 | 0.580865 | 0.751286 | 0.001561 | 0.001518 | 0.001744 |
| mul_mm_test.test | RUN | 0.354195 | 1.758853 | 1.220703 | 0.001773 | 0.001664 | 0.001570 |
| mul_ms_test.test | RUN | 0.300892 | 0.931626 | 0.910575 | 0.001410 | 0.001779 | 0.001617 |
| mul_sm_test.test | RUN | 0.306516 | 0.916260 | 0.890963 | 0.001748 | 0.001391 | 0.001660 |
| mul_mv_test.test | RUN | 0.310285 | 1.019521 | 0.943679 | 0.001671 | 0.001526 | 0.002328 |
| inverse_m_test.test | RUN | 0.394986 | 1.837105 | 1.309416 | 0.001643 | 0.001531 | 0.001748 |
| plus_eq_mm_test.test | RUN | 0.268045 | 0.843519 | 0.784709 | 0.001651 | 0.001880 | 0.001686 |
| plus_mm_test.test | RUN | 0.295411 | 1.110600 | 0.936106 | 0.001750 | 0.001844 | 0.001664 |
| scalar_cast_m_test.test | RUN | 0.232367 | 0.501289 | 0.584301 | 0.001549 | 0.001806 | 0.001289 |
| mat_index_test.test | RUN | 0.181961 | 0.461137 | 0.522981 | 0.001428 | 0.001719 | 0.001667 |
| cmp_qq_test.test | RUN | 0.194767 | 0.441375 | 0.504758 | 0.001588 | 0.001738 | 0.001596 |
| conjugate_test.test | RUN | 0.196919 | 0.444547 | 0.525045 | 0.001683 | 0.001728 | 0.001340 |
| normalize_q_test.test | RUN | 0.203398 | 0.497235 | 0.525846 | 0.001361 | 0.001544 | 0.001726 |
| div_eq_qs_test.test | RUN | 0.194584 | 0.431295 | 0.502265 | 0.001659 | 0.001698 | 0.001750 |
| div_qs_test.test | RUN | 0.201735 | 0.451109 | 0.574901 | 0.001600 | 0.001760 | 0.001701 |
| dot_qq_test.test | RUN | 0.199415 | 0.436523 | 0.574600 | 0.001602 | 0.001670 | 0.001410 |
| eq_qq_test.test | RUN | 0.201545 | 0.452126 | 0.551911 | 0.001570 | 0.001762 | 0.001592 |
| inverse_q_test.test | RUN | 0.235022 | 0.609368 | 0.673078 | 0.001455 | 0.001528 | 0.001722 |
| mag_q_test.test | RUN | 0.206960 | 0.448069 | 0.510918 | 0.001718 | 0.001623 | 0.001625 |
| mag_sqr_q_test.test | RUN | 0.208473 | 0.459447 | 0.481316 | 0.001757 | 0.001854 | 0.001287 |
| minus_q_test.test | RUN | 0.205989 | 0.465139 | 0.507737 | 0.001610 | 0.001402 | 0.001658 |
| minus_eq_qq_test.test | RUN | 0.207623 | 0.435438 | 0.479515 | 0.001407 | 0.001578 | 0.001622 |
| minus_qq_test.test | RUN | 0.203089 | 0.439884 | 0.505787 | 0.001568 | 0.001575 | 0.001489 |
| mul_eq_qs_test.test | RUN | 0.200136 | 0.407649 | 0.501632 | 0.001709 | 0.001878 | 0.001327 |
| mul_qs_test.test | RUN | 0.201198 | 0.438860 | 0.494028 | 0.001640 | 0.001800 | 0.001577 |
| mul_qv_test.test | RUN | 0.251491 | 0.578417 | 0.647619 | 0.001613 | 0.001688 | 0.001714 |
| mul_qq_test.test | RUN | 0.235621 | 0.612725 | 0.616752 | 0.001647 | 0.001543 | 0.001580 |
| mul_eq_qq_test.test | RUN | 0.233347 | 0.609651 | 0.611054 | 0.001588 | 0.001446 | 0.001334 |
| plus_eq_qq_test.test | RUN | 0.198473 | 0.432988 | 0.498536 | 0.001560 | 0.001589 | 0.001416 |
| plus_qq_test.test | RUN | 0.202668 | 0.452734 | 0.497968 | 0.001687 | 0.001734 | 0.001646 |
| scalar_cast_q_test.test | RUN | 0.203174 | 0.416838 | 0.509317 | 0.001538 | 0.001758 | 0.001466 |
| slerp_test.test | RUN | 0.222250 | 0.899714 | 0.612093 | 0.014008 | 0.012061 | 0.012837 |
| convert_to_test.test | RUN | 0.294202 | 0.790851 | 0.924970 | 0.001758 | 0.001688 | 0.001673 |
| rot_mat_test.test | RUN | 0.444256 | 3.493193 | 3.002403 | 0.037755 | 0.032176 | 0.027784 |
| rot_quat_test.test | RUN | 0.252378 | 0.732316 | 0.655126 | 0.001703 | 0.001860 | 0.001659 |
| rotx_mat_test.test | RUN | 0.272839 | 0.952110 | 0.865479 | 0.001450 | 0.001777 | 0.001656 |
| rotx_quat_test.test | RUN | 0.246272 | 0.621891 | 0.612160 | 0.001838 | 0.001801 | 0.001465 |
| roty_mat_test.test | RUN | 0.269331 | 0.962926 | 0.868871 | 0.001614 | 0.001765 | 0.001604 |
| roty_quat_test.test | RUN | 0.241891 | 0.632994 | 0.613544 | 0.001521 | 0.001773 | 0.001677 |
| rotz_mat_test.test | RUN | 0.272329 | 1.073089 | 0.851725 | 0.001482 | 0.001824 | 0.001684 |
| rotz_quat_test.test | RUN | 0.260262 | 0.650584 | 0.639421 | 0.001743 | 0.001848 | 0.001529 |
| zero_vec_test.test | RUN | 0.211620 | 0.547314 | 0.553871 | 0.001371 | 0.001742 | 0.001283 |
| zero_mat_test.test | RUN | 0.250707 | 0.896394 | 0.721273 | 0.001418 | 0.001838 | 0.001617 |
| zero_quat_test.test | RUN | 0.198077 | 0.474692 | 0.504168 | 0.001415 | 0.001719 | 0.001618 |
| identity_mat_test.test | RUN | 0.234852 | 0.671253 | 0.639635 | 0.001792 | 0.001796 | 0.001504 |
| identity_quat_test.test | RUN | 0.211117 | 0.469761 | 0.489482 | 0.001699 | 0.001733 | 0.001580 |
| col_test.test | RUN | 0.379464 | 1.392172 | 1.425512 | 0.001780 | 0.001919 | 0.001675 |
| col_mat_test.test | RUN | 0.271371 | 0.638562 | 0.671033 | 0.001729 | 0.001737 | 0.001594 |
| neg_col_test.test | RUN | 0.292090 | 0.887656 | 0.859024 | 0.001912 | 0.001870 | 0.001284 |
| neg_row_test.test | RUN | 0.302223 | 0.916398 | 0.875519 | 0.001847 | 0.001718 | 0.001498 |
| del_col_test.test | RUN | 0.307886 | 0.982543 | 0.915118 | 0.001686 | 0.001914 | 0.001671 |
| del_row_test.test | RUN | 0.312346 | 0.959396 | 0.899505 | 0.001784 | 0.001908 | 0.001598 |
| del_row_col_test.test | RUN | 0.417069 | 1.808598 | 1.723177 | 0.001790 | 0.001946 | 0.001665 |
| swap_cols_test.test | RUN | 0.514276 | 2.419167 | 2.097659 | 0.001386 | 0.001933 | 0.001708 |
| swap_rows_test.test | RUN | 0.512933 | 2.540513 | 2.178809 | 0.001675 | 0.001694 | 0.001584 |
| diag_test.test | RUN | 0.253816 | 0.676223 | 0.830765 | 0.001451 | 0.001793 | 0.001608 |
| diag_mat_test.test | RUN | 0.258870 | 0.650080 | 0.686525 | 0.001467 | 0.002003 | 0.001718 |
| row_test.test | RUN | 0.360341 | 1.400695 | 1.431737 | 0.001520 | 0.001881 | 0.001605 |
| row_mat_test.test | RUN | 0.245487 | 0.627182 | 0.675773 | 0.001501 | 0.001558 | 0.001698 |
| transpose_test.test | RUN | 0.283702 | 0.933122 | 0.945203 | 0.001518 | 0.001795 | 0.001421 |
| translation_test.test | RUN | 0.229394 | 0.623803 | 0.708837 | 0.001494 | 0.001568 | 0.001520 |
| translation_mat_test.test | RUN | 0.252130 | 0.633192 | 0.758005 | 0.001443 | 0.001502 | 0.001580 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.086862 | 0.176274 | 0.220674 | — | — | — |
| swizzle2_test2.test | RUN | 0.108160 | 0.275953 | 0.289540 | 0.001312 | 0.001724 | 0.001620 |
| swizzle2_test3.test | RUN | 0.108650 | 0.285814 | 0.294563 | 0.001324 | 0.001850 | 0.001514 |
| swizzle2_test4.test | RUN | 0.114733 | 0.261305 | 0.298824 | 0.001529 | 0.001621 | 0.001519 |
| swizzle2_test.test | RUN | 0.332486 | 0.698151 | 0.909487 | 0.001644 | 0.001795 | 0.001700 |
| swizzle3_test2.test | RUN | 0.117700 | 0.276087 | 0.319199 | 0.001424 | 0.001943 | 0.001719 |
| swizzle3_test3.test | RUN | 0.116269 | 0.275290 | 0.320387 | 0.001565 | 0.001725 | 0.001531 |
| swizzle3_test4.test | RUN | 0.119412 | 0.288316 | 0.312679 | 0.001534 | 0.001810 | 0.001510 |
| swizzle3_test.test | RUN | 0.326002 | 0.725008 | 0.899807 | 0.001466 | 0.001672 | 0.001580 |
| swizzle4_test2.test | RUN | 0.196344 | 0.404072 | 0.528038 | 0.001551 | 0.001938 | 0.001628 |
| swizzle4_test3.test | RUN | 0.196001 | 0.394366 | 0.519922 | 0.001509 | 0.001704 | 0.001407 |
| swizzle4_test4.test | RUN | 0.199624 | 0.404019 | 0.532870 | 0.001359 | 0.001638 | 0.001622 |
| swizzle4_test.test | RUN | 0.326480 | 0.769273 | 0.925361 | 0.001334 | 0.001768 | 0.001639 |
| deduce_scalar_test.test | COMPILE | 0.017791 | 0.040289 | 0.056496 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.129006 | 0.306981 | 0.344574 | 0.001684 | 0.001582 | 0.001636 |
| deduce_scalar_mv_test.test | RUN | 0.155438 | 0.348785 | 0.404317 | 0.001550 | 0.001881 | 0.001676 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014036 | 0.025768 | 0.041988 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.016688 | 0.036131 | 0.051708 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.016032 | 0.035919 | 0.048258 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015348 | 0.033962 | 0.048805 | — | — | — |
| interop_test.test | RUN | 0.130085 | 0.410234 | 0.573208 | 0.000555 | 0.000694 | 0.001398 |
| transform_test.test | RUN | 0.288252 | 0.624716 | 0.788486 | 0.001097 | 0.001220 | 0.001127 |
| projection_test.test | RUN | 0.202875 | 0.498000 | 0.474556 | 0.001206 | 0.001408 | 0.001284 |
| scalar_traits_test.test | COMPILE | 0.015815 | 0.035881 | 0.049986 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993×† | 1.023×, 0.963× | 0.983× |
| clang | 0.967× | 0.950×, 0.983× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000910s | 0.000894s | 0.000944s | byte equality observed |
| access_q_test.test | 10 | 0.000889s | 0.000878s | 0.000925s | byte equality observed |
| access_v_test.test | 10 | 0.000902s | 0.000893s | 0.000922s | byte equality observed |
| assign_test.test | 10 | 0.000887s | 0.000886s | 0.000929s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000906s | 0.000887s | 0.000935s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000893s | 0.000856s | 0.000923s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000883s | 0.000874s | 0.000931s | byte equality observed |
| col_mat_test.test | 10 | 0.000906s | 0.000868s | 0.000924s | byte equality observed |
| col_test.test | 10 | 0.000919s | 0.000925s | 0.000900s | byte equality observed |
| conjugate_test.test | 10 | 0.000902s | 0.000874s | 0.000915s | byte equality observed |
| convert_to_test.test | 10 | 0.000899s | 0.000887s | 0.000914s | byte equality observed |
| cross_test.test | 10 | 0.000886s | 0.000867s | 0.000920s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000907s | 0.000893s | 0.000911s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000893s | 0.000868s | 0.000938s | byte equality observed |
| del_col_test.test | 10 | 0.000888s | 0.000889s | 0.000921s | byte equality observed |
| del_row_col_test.test | 10 | 0.000907s | 0.000904s | 0.000942s | byte equality observed |
| del_row_test.test | 10 | 0.000905s | 0.000890s | 0.000933s | byte equality observed |
| determinant_test.test | 10 | 0.000919s | 0.000902s | 0.000939s | byte equality observed |
| diag_mat_test.test | 10 | 0.000881s | 0.000883s | 0.000927s | byte equality observed |
| diag_test.test | 10 | 0.000891s | 0.000881s | 0.000931s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000895s | 0.000895s | 0.000911s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000874s | 0.000875s | 0.000920s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000910s | 0.000879s | 0.000938s | byte equality observed |
| div_ms_test.test | 10 | 0.000889s | 0.000890s | 0.000918s | byte equality observed |
| div_qs_test.test | 10 | 0.000875s | 0.000885s | 0.000899s | byte equality observed |
| div_vs_test.test | 10 | 0.000874s | 0.000872s | 0.000932s | byte equality observed |
| dot_qq_test.test | 10 | 0.000883s | 0.000878s | 0.000913s | byte equality observed |
| dot_vv_test.test | 10 | 0.000871s | 0.000868s | 0.000916s | byte equality observed |
| eq_mm_test.test | 10 | 0.000889s | 0.000896s | 0.000928s | byte equality observed |
| eq_qq_test.test | 10 | 0.000890s | 0.000874s | 0.000920s | byte equality observed |
| eq_vv_test.test | 10 | 0.000882s | 0.000882s | 0.000922s | byte equality observed |
| identity_mat_test.test | 10 | 0.000880s | 0.000912s | 0.000926s | byte equality observed |
| identity_quat_test.test | 10 | 0.000876s | 0.000871s | 0.000919s | byte equality observed |
| interop_test.test | 10 | 0.000417s | 0.000411s | 0.000909s | byte equality observed |
| inverse_m_test.test | 10 | 0.000930s | 0.000893s | 0.000974s | byte equality observed |
| inverse_q_test.test | 10 | 0.000883s | 0.000866s | 0.000926s | byte equality observed |
| mag_q_test.test | 10 | 0.000867s | 0.000868s | 0.000922s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000870s | 0.000856s | 0.000917s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000877s | 0.000885s | 0.000907s | byte equality observed |
| mag_v_test.test | 10 | 0.000894s | 0.000909s | 0.000920s | byte equality observed |
| mat_index_test.test | 10 | 0.000897s | 0.000914s | 0.000922s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000899s | 0.000895s | 0.000917s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000898s | 0.000878s | 0.000922s | byte equality observed |
| math_test.test | 10 | 0.001370s | 0.001287s | 0.001219s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000904s | 0.000879s | 0.000921s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000887s | 0.000896s | 0.000912s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000904s | 0.000887s | 0.000918s | byte equality observed |
| minus_m_test.test | 10 | 0.000870s | 0.000885s | 0.000907s | byte equality observed |
| minus_mm_test.test | 10 | 0.000889s | 0.000881s | 0.000924s | byte equality observed |
| minus_q_test.test | 10 | 0.000890s | 0.000883s | 0.000924s | byte equality observed |
| minus_qq_test.test | 10 | 0.000883s | 0.000906s | 0.000911s | byte equality observed |
| minus_v_test.test | 10 | 0.000883s | 0.000890s | 0.000909s | byte equality observed |
| minus_vv_test.test | 10 | 0.000904s | 0.000891s | 0.000920s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000895s | 0.000906s | 0.000904s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000889s | 0.000900s | 0.000937s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000911s | 0.000894s | 0.000985s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000883s | 0.000893s | 0.000928s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000897s | 0.000887s | 0.000928s | byte equality observed |
| mul_mm_test.test | 10 | 0.000887s | 0.000890s | 0.000931s | byte equality observed |
| mul_ms_test.test | 10 | 0.000931s | 0.000863s | 0.000923s | byte equality observed |
| mul_mv_test.test | 10 | 0.000876s | 0.000906s | 0.000919s | byte equality observed |
| mul_qq_test.test | 10 | 0.000901s | 0.000889s | 0.000951s | byte equality observed |
| mul_qs_test.test | 10 | 0.000892s | 0.000891s | 0.000941s | byte equality observed |
| mul_qv_test.test | 10 | 0.000889s | 0.000886s | 0.000947s | byte equality observed |
| mul_sm_test.test | 10 | 0.000900s | 0.000899s | 0.000938s | byte equality observed |
| mul_sv_test.test | 10 | 0.000894s | 0.000892s | 0.000927s | byte equality observed |
| mul_vm_test.test | 10 | 0.000895s | 0.000884s | 0.000938s | byte equality observed |
| mul_vs_test.test | 10 | 0.000898s | 0.000882s | 0.000918s | byte equality observed |
| neg_col_test.test | 10 | 0.000892s | 0.000876s | 0.000932s | byte equality observed |
| neg_row_test.test | 10 | 0.000895s | 0.000875s | 0.000915s | byte equality observed |
| normalize_q_test.test | 10 | 0.000896s | 0.000886s | 0.000911s | byte equality observed |
| normalize_v_test.test | 10 | 0.000893s | 0.000893s | 0.000928s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000904s | 0.000885s | 0.000912s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000883s | 0.000877s | 0.000907s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000900s | 0.000890s | 0.000919s | byte equality observed |
| plus_mm_test.test | 10 | 0.000883s | 0.000869s | 0.000978s | byte equality observed |
| plus_qq_test.test | 10 | 0.000899s | 0.000885s | 0.000925s | byte equality observed |
| plus_vv_test.test | 10 | 0.000907s | 0.000892s | 0.000935s | byte equality observed |
| projection_test.test | 10 | 0.000911s | 0.000895s | 0.000921s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000885s | 0.000888s | 0.000922s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000877s | 0.000858s | 0.000913s | byte equality observed |
| rot_mat_test.test | 1 | 0.025076s | 0.021510s | 0.019255s | byte equality observed |
| rot_quat_test.test | 10 | 0.000875s | 0.000861s | 0.000906s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000899s | 0.000911s | 0.000961s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000896s | 0.000907s | 0.000937s | byte equality observed |
| roty_mat_test.test | 10 | 0.000914s | 0.000916s | 0.000951s | byte equality observed |
| roty_quat_test.test | 10 | 0.000893s | 0.000924s | 0.000946s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000899s | 0.000920s | 0.000956s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000913s | 0.000885s | 0.000923s | byte equality observed |
| row_mat_test.test | 10 | 0.000901s | 0.000901s | 0.000950s | byte equality observed |
| row_test.test | 10 | 0.000893s | 0.000920s | 0.000913s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000888s | 0.000958s | 0.000947s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000878s | 0.000878s | 0.000939s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000866s | 0.000900s | 0.000906s | byte equality observed |
| slerp_test.test | 3 | 0.009773s | 0.008311s | 0.009181s | byte equality observed |
| swap_cols_test.test | 10 | 0.000903s | 0.000963s | 0.000915s | byte equality observed |
| swap_rows_test.test | 10 | 0.000894s | 0.000895s | 0.000942s | byte equality observed |
| swizzle2_test.test | 10 | 0.000902s | 0.000899s | 0.000934s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000887s | 0.000878s | 0.000956s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000896s | 0.000868s | 0.000931s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000882s | 0.000874s | 0.000943s | byte equality observed |
| swizzle3_test.test | 10 | 0.000909s | 0.000905s | 0.000958s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000915s | 0.000879s | 0.000935s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000880s | 0.000909s | 0.000924s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000886s | 0.000893s | 0.000944s | byte equality observed |
| swizzle4_test.test | 10 | 0.000921s | 0.000878s | 0.000941s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000875s | 0.000883s | 0.000925s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000882s | 0.000886s | 0.000917s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000880s | 0.000882s | 0.000963s | byte equality observed |
| to_string_test.test | 10 | 0.000935s | 0.000917s | 0.000970s | byte equality observed |
| transform_test.test | 10 | 0.000873s | 0.000863s | 0.000946s | byte equality observed |
| translation_mat_test.test | 10 | 0.000875s | 0.000894s | 0.000938s | byte equality observed |
| translation_test.test | 10 | 0.000873s | 0.000878s | 0.000938s | byte equality observed |
| transpose_test.test | 10 | 0.000892s | 0.000895s | 0.000934s | byte equality observed |
| vec_index_test.test | 10 | 0.000887s | 0.000884s | 0.000937s | byte equality observed |
| vec_register_test.test | 10 | 0.000873s | 0.000902s | 0.000953s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000883s | 0.000889s | 0.000944s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000903s | 0.000899s | 0.000929s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000888s | 0.000894s | 0.000932s | byte equality observed |
| zero_mat_test.test | 10 | 0.000891s | 0.000891s | 0.000930s | byte equality observed |
| zero_quat_test.test | 10 | 0.000871s | 0.000900s | 0.000926s | byte equality observed |
| zero_vec_test.test | 10 | 0.000896s | 0.000872s | 0.000915s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
