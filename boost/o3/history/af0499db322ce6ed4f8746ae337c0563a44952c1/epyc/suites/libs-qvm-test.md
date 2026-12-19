# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.183544 | 0.463216 | 0.512221 | 0.001725 | 0.001634 | 0.001689 |
| mat_traits_array_test.test | RUN | 0.142874 | 0.457703 | 0.403432 | 0.001455 | 0.001405 | 0.001227 |
| mat_traits_std_array_test.test | RUN | 0.144988 | 0.361015 | 0.403922 | 0.001350 | 0.001477 | 0.001350 |
| vec_traits_array_test.test | RUN | 0.126927 | 0.361000 | 0.351349 | 0.001259 | 0.001266 | 0.001202 |
| vec_traits_gnuc_test.test | RUN | 0.239358 | 0.447962 | 0.644824 | 0.001495 | 0.001389 | 0.001390 |
| vec_traits_std_array_test.test | RUN | 0.129411 | 0.283309 | 0.343952 | 0.001375 | 0.001358 | 0.001470 |
| quat_traits_array_test.test | RUN | 0.128699 | 0.383194 | 0.337181 | 0.001287 | 0.001347 | 0.001221 |
| quat_traits_std_array_test.test | RUN | 0.127944 | 0.284781 | 0.346435 | 0.001146 | 0.001332 | 0.001540 |
| access_m_test.test | RUN | 0.209178 | 0.671470 | 0.767534 | 0.001397 | 0.001521 | 0.001282 |
| access_m_fail1.test | COMPILE_FAIL | 0.020706 | 0.030170 | 0.055953 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019837 | 0.028788 | 0.053415 | — | — | — |
| access_q_test.test | RUN | 0.177354 | 0.357083 | 0.446463 | 0.001350 | 0.001311 | 0.001620 |
| access_q_fail.test | COMPILE_FAIL | 0.016224 | 0.025031 | 0.047322 | — | — | — |
| access_v_test.test | RUN | 0.174769 | 0.354359 | 0.454977 | 0.001506 | 0.001378 | 0.001504 |
| access_v_fail1.test | COMPILE_FAIL | 0.014480 | 0.022216 | 0.042489 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014403 | 0.023370 | 0.045173 | — | — | — |
| assign_test.test | RUN | 0.258445 | 0.580628 | 0.828630 | 0.001611 | 0.001592 | 0.001400 |
| to_string_test.test | RUN | 0.288993 | 0.922239 | 4.766842 | 0.001063 | 0.001619 | 0.001603 |
| cmp_vv_test.test | RUN | 0.209469 | 0.475729 | 0.564727 | 0.001458 | 0.001494 | 0.001406 |
| cross_test.test | RUN | 0.211882 | 0.443577 | 0.572481 | 0.001094 | 0.001513 | 0.001220 |
| div_eq_vs_test.test | RUN | 0.194151 | 0.390067 | 0.545003 | 0.001459 | 0.001326 | 0.001214 |
| div_vs_test.test | RUN | 0.197953 | 0.498853 | 0.561343 | 0.001468 | 0.001704 | 0.001197 |
| dot_vv_test.test | RUN | 0.205897 | 0.435289 | 0.544227 | 0.001257 | 0.001466 | 0.001309 |
| eq_vv_test.test | RUN | 0.206278 | 0.492655 | 0.571606 | 0.001262 | 0.001430 | 0.001408 |
| mag_v_test.test | RUN | 0.195525 | 0.415019 | 0.517125 | 0.001595 | 0.001503 | 0.001194 |
| mag_sqr_v_test.test | RUN | 0.194717 | 0.415053 | 0.516812 | 0.001502 | 0.001501 | 0.001166 |
| minus_v_test.test | RUN | 0.202248 | 0.475999 | 0.556360 | 0.001188 | 0.001539 | 0.001209 |
| minus_eq_vv_test.test | RUN | 0.197111 | 0.485117 | 0.540887 | 0.001313 | 0.001461 | 0.001488 |
| minus_vv_test.test | RUN | 0.215347 | 0.509956 | 0.552532 | 0.001556 | 0.001612 | 0.001211 |
| mul_eq_vs_test.test | RUN | 0.207888 | 0.400946 | 0.539563 | 0.001414 | 0.001627 | 0.001404 |
| mul_vs_test.test | RUN | 0.215236 | 0.506926 | 0.565913 | 0.001272 | 0.001592 | 0.001333 |
| mul_sv_test.test | RUN | 0.212828 | 0.502719 | 0.584703 | 0.001146 | 0.001601 | 0.001200 |
| mul_vm_test.test | RUN | 0.276043 | 0.881536 | 0.917908 | 0.001131 | 0.001402 | 0.001288 |
| normalize_v_test.test | RUN | 0.206598 | 0.617671 | 0.604438 | 0.001254 | 0.001572 | 0.001369 |
| plus_eq_vv_test.test | RUN | 0.195529 | 0.480640 | 0.515458 | 0.001430 | 0.001494 | 0.001584 |
| plus_vv_test.test | RUN | 0.204258 | 0.503042 | 0.599879 | 0.001248 | 0.001622 | 0.001327 |
| scalar_cast_v_test.test | RUN | 0.194084 | 0.375364 | 0.507010 | 0.001394 | 0.001540 | 0.001480 |
| vec_index_test.test | RUN | 0.170376 | 0.369109 | 0.479537 | 0.001457 | 0.001400 | 0.001347 |
| vec_register_test.test | RUN | 0.114420 | 0.336545 | 0.359583 | 0.001606 | 0.001342 | 0.001243 |
| cmp_mm_test.test | RUN | 0.326819 | 1.071044 | 1.157265 | 0.001544 | 0.001694 | 0.001303 |
| determinant_test.test | RUN | 0.225183 | 0.565324 | 0.624393 | 0.001282 | 0.001432 | 0.001537 |
| div_eq_ms_test.test | RUN | 0.232268 | 0.532716 | 0.711279 | 0.001356 | 0.001338 | 0.001504 |
| div_ms_test.test | RUN | 0.266823 | 0.829096 | 0.876169 | 0.002893 | 0.001564 | 0.001249 |
| eq_mm_test.test | RUN | 0.351844 | 0.999062 | 1.101273 | 0.001764 | 0.001523 | 0.001314 |
| minus_m_test.test | RUN | 0.305943 | 0.809065 | 0.845734 | 0.001443 | 0.001499 | 0.001332 |
| minus_eq_mm_test.test | RUN | 0.278484 | 0.750146 | 0.789067 | 0.001364 | 0.001455 | 0.001475 |
| minus_mm_test.test | RUN | 0.281197 | 0.942316 | 0.912883 | 0.001528 | 0.001638 | 0.001437 |
| mul_eq_mm_test.test | RUN | 0.237931 | 0.701167 | 0.724158 | 0.001600 | 0.001098 | 0.001379 |
| mul_eq_ms_test.test | RUN | 0.234319 | 0.516330 | 0.732015 | 0.001355 | 0.001479 | 0.001433 |
| mul_mm_test.test | RUN | 0.316372 | 1.536416 | 1.162151 | 0.001571 | 0.001442 | 0.001353 |
| mul_ms_test.test | RUN | 0.270129 | 0.844224 | 0.916514 | 0.001370 | 0.001550 | 0.001524 |
| mul_sm_test.test | RUN | 0.272833 | 0.807397 | 0.895431 | 0.001591 | 0.001489 | 0.001304 |
| mul_mv_test.test | RUN | 0.285318 | 0.862406 | 0.907641 | 0.001514 | 0.001327 | 0.001463 |
| inverse_m_test.test | RUN | 0.366339 | 1.637205 | 1.271587 | 0.001556 | 0.001622 | 0.001586 |
| plus_eq_mm_test.test | RUN | 0.263359 | 0.785408 | 0.792326 | 0.001496 | 0.001580 | 0.001524 |
| plus_mm_test.test | RUN | 0.287887 | 0.959552 | 0.910180 | 0.001477 | 0.001424 | 0.001432 |
| scalar_cast_m_test.test | RUN | 0.227190 | 0.437525 | 0.578750 | 0.001500 | 0.001654 | 0.001458 |
| mat_index_test.test | RUN | 0.181155 | 0.421610 | 0.494103 | 0.001431 | 0.001504 | 0.001618 |
| cmp_qq_test.test | RUN | 0.197264 | 0.391156 | 0.466856 | 0.001650 | 0.001556 | 0.001478 |
| conjugate_test.test | RUN | 0.235399 | 0.401005 | 0.507991 | 0.001658 | 0.001588 | 0.001522 |
| normalize_q_test.test | RUN | 0.231189 | 0.441004 | 0.512873 | 0.001638 | 0.001397 | 0.001274 |
| div_eq_qs_test.test | RUN | 0.205358 | 0.392276 | 0.473919 | 0.001446 | 0.001451 | 0.001324 |
| div_qs_test.test | RUN | 0.198080 | 0.397779 | 0.500102 | 0.001479 | 0.001267 | 0.001415 |
| dot_qq_test.test | RUN | 0.200854 | 0.393328 | 0.508152 | 0.001496 | 0.001263 | 0.001542 |
| eq_qq_test.test | RUN | 0.202154 | 0.357583 | 0.498898 | 0.001445 | 0.001395 | 0.001386 |
| inverse_q_test.test | RUN | 0.246613 | 0.409774 | 0.605995 | 0.001673 | 0.001584 | 0.001514 |
| mag_q_test.test | RUN | 0.194029 | 0.389032 | 0.492906 | 0.001405 | 0.001374 | 0.001465 |
| mag_sqr_q_test.test | RUN | 0.196330 | 0.388470 | 0.502056 | 0.001524 | 0.001362 | 0.001514 |
| minus_q_test.test | RUN | 0.195139 | 0.394187 | 0.485269 | 0.001460 | 0.001250 | 0.001497 |
| minus_eq_qq_test.test | RUN | 0.200210 | 0.409846 | 0.470236 | 0.001532 | 0.001454 | 0.001480 |
| minus_qq_test.test | RUN | 0.202929 | 0.408124 | 0.496477 | 0.001468 | 0.001275 | 0.001302 |
| mul_eq_qs_test.test | RUN | 0.193508 | 0.385924 | 0.484203 | 0.001409 | 0.001301 | 0.001520 |
| mul_qs_test.test | RUN | 0.198502 | 0.404270 | 0.503684 | 0.001463 | 0.001222 | 0.001584 |
| mul_qv_test.test | RUN | 0.239015 | 0.556415 | 0.655701 | 0.001643 | 0.001118 | 0.001518 |
| mul_qq_test.test | RUN | 0.225960 | 0.507206 | 0.618321 | 0.001526 | 0.001134 | 0.001565 |
| mul_eq_qq_test.test | RUN | 0.240452 | 0.423801 | 0.608545 | 0.001498 | 0.001201 | 0.001514 |
| plus_eq_qq_test.test | RUN | 0.199136 | 0.399560 | 0.506776 | 0.001412 | 0.001418 | 0.001362 |
| plus_qq_test.test | RUN | 0.203452 | 0.398544 | 0.515501 | 0.001576 | 0.001392 | 0.001482 |
| scalar_cast_q_test.test | RUN | 0.196131 | 0.355076 | 0.481257 | 0.001459 | 0.001602 | 0.001518 |
| slerp_test.test | RUN | 0.212553 | 0.706826 | 0.590772 | 0.013374 | 0.011508 | 0.012466 |
| convert_to_test.test | RUN | 0.277678 | 0.671409 | 0.907800 | 0.001523 | 0.001421 | 0.001419 |
| rot_mat_test.test | RUN | 0.396429 | 3.062215 | 2.857531 | 0.039362 | 0.029535 | 0.028062 |
| rot_quat_test.test | RUN | 0.225092 | 0.634046 | 0.644613 | 0.001595 | 0.001567 | 0.001484 |
| rotx_mat_test.test | RUN | 0.250100 | 0.833566 | 0.840188 | 0.001564 | 0.001611 | 0.001467 |
| rotx_quat_test.test | RUN | 0.234909 | 0.555124 | 0.608352 | 0.001397 | 0.001546 | 0.001515 |
| roty_mat_test.test | RUN | 0.254257 | 0.828313 | 0.828058 | 0.001640 | 0.001567 | 0.001543 |
| roty_quat_test.test | RUN | 0.225376 | 0.546142 | 0.596847 | 0.001372 | 0.001553 | 0.001517 |
| rotz_mat_test.test | RUN | 0.251347 | 0.932830 | 0.851955 | 0.001488 | 0.001304 | 0.001614 |
| rotz_quat_test.test | RUN | 0.229503 | 0.531120 | 0.622052 | 0.001390 | 0.001395 | 0.001294 |
| zero_vec_test.test | RUN | 0.198162 | 0.433358 | 0.524990 | 0.001552 | 0.001535 | 0.001559 |
| zero_mat_test.test | RUN | 0.239393 | 0.748310 | 0.718329 | 0.001273 | 0.001648 | 0.001437 |
| zero_quat_test.test | RUN | 0.191862 | 0.387453 | 0.476866 | 0.001343 | 0.001522 | 0.001391 |
| identity_mat_test.test | RUN | 0.230713 | 0.562222 | 0.617668 | 0.001457 | 0.001375 | 0.001382 |
| identity_quat_test.test | RUN | 0.197691 | 0.381818 | 0.479946 | 0.001538 | 0.001540 | 0.001595 |
| col_test.test | RUN | 0.346896 | 1.172976 | 1.422242 | 0.001390 | 0.001658 | 0.001527 |
| col_mat_test.test | RUN | 0.242733 | 0.539583 | 0.671118 | 0.001436 | 0.001605 | 0.001488 |
| neg_col_test.test | RUN | 0.258903 | 0.749937 | 0.856415 | 0.001462 | 0.001624 | 0.001428 |
| neg_row_test.test | RUN | 0.277472 | 0.773138 | 0.849858 | 0.001549 | 0.001486 | 0.001515 |
| del_col_test.test | RUN | 0.325550 | 0.827150 | 0.873927 | 0.002338 | 0.001642 | 0.001511 |
| del_row_test.test | RUN | 0.323288 | 0.800372 | 0.879758 | 0.001572 | 0.001743 | 0.001491 |
| del_row_col_test.test | RUN | 0.453283 | 1.514214 | 1.586318 | 0.002616 | 0.001468 | 0.001502 |
| swap_cols_test.test | RUN | 0.520536 | 2.008304 | 1.968814 | 0.001508 | 0.001594 | 0.001532 |
| swap_rows_test.test | RUN | 0.531260 | 2.124662 | 1.971252 | 0.001673 | 0.001582 | 0.001618 |
| diag_test.test | RUN | 0.275637 | 0.558206 | 0.751334 | 0.001505 | 0.001461 | 0.001494 |
| diag_mat_test.test | RUN | 0.245238 | 0.548208 | 0.685237 | 0.001486 | 0.001384 | 0.001315 |
| row_test.test | RUN | 0.342275 | 1.174763 | 1.362690 | 0.001357 | 0.001556 | 0.001421 |
| row_mat_test.test | RUN | 0.239241 | 0.525311 | 0.670946 | 0.001429 | 0.001429 | 0.001516 |
| transpose_test.test | RUN | 0.275556 | 0.803927 | 0.875026 | 0.001434 | 0.001688 | 0.001335 |
| translation_test.test | RUN | 0.224404 | 0.515940 | 0.661680 | 0.001413 | 0.001680 | 0.001268 |
| translation_mat_test.test | RUN | 0.250741 | 0.556626 | 0.728169 | 0.001559 | 0.001217 | 0.001443 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.090541 | 0.163981 | 0.199112 | — | — | — |
| swizzle2_test2.test | RUN | 0.108666 | 0.249378 | 0.276027 | 0.001245 | 0.001070 | 0.001436 |
| swizzle2_test3.test | RUN | 0.101806 | 0.238861 | 0.272582 | 0.001261 | 0.001572 | 0.001378 |
| swizzle2_test4.test | RUN | 0.102648 | 0.243069 | 0.287540 | 0.001094 | 0.001608 | 0.001114 |
| swizzle2_test.test | RUN | 0.326770 | 0.646841 | 0.868269 | 0.001558 | 0.001611 | 0.001496 |
| swizzle3_test2.test | RUN | 0.116500 | 0.249772 | 0.301206 | 0.001200 | 0.001563 | 0.001695 |
| swizzle3_test3.test | RUN | 0.115205 | 0.250263 | 0.306646 | 0.001127 | 0.001590 | 0.001413 |
| swizzle3_test4.test | RUN | 0.115813 | 0.256339 | 0.303595 | 0.001477 | 0.001702 | 0.001265 |
| swizzle3_test.test | RUN | 0.319098 | 0.648577 | 0.876454 | 0.001308 | 0.001346 | 0.001474 |
| swizzle4_test2.test | RUN | 0.195082 | 0.358162 | 0.489345 | 0.001458 | 0.001596 | 0.001517 |
| swizzle4_test3.test | RUN | 0.193538 | 0.358162 | 0.492868 | 0.001420 | 0.001519 | 0.001236 |
| swizzle4_test4.test | RUN | 0.199152 | 0.350690 | 0.486871 | 0.001395 | 0.001487 | 0.001574 |
| swizzle4_test.test | RUN | 0.319330 | 0.705876 | 0.903244 | 0.001370 | 0.001460 | 0.001482 |
| deduce_scalar_test.test | COMPILE | 0.016660 | 0.034955 | 0.053418 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.124040 | 0.269882 | 0.326238 | 0.001382 | 0.001406 | 0.001286 |
| deduce_scalar_mv_test.test | RUN | 0.149188 | 0.312027 | 0.403562 | 0.001391 | 0.001426 | 0.001508 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013995 | 0.023363 | 0.041514 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.015078 | 0.032529 | 0.044451 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015012 | 0.030166 | 0.043960 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.014194 | 0.032569 | 0.043530 | — | — | — |
| interop_test.test | RUN | 0.146100 | 0.374366 | 0.551790 | 0.000687 | 0.000669 | 0.001451 |
| transform_test.test | RUN | 0.265413 | 0.495180 | 0.771886 | 0.001065 | 0.001084 | 0.001059 |
| projection_test.test | RUN | 0.194511 | 0.439394 | 0.462314 | 0.001159 | 0.001230 | 0.001133 |
| scalar_traits_test.test | COMPILE | 0.015448 | 0.031423 | 0.049479 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.962× | 0.940×, 0.985× | 0.989× |
| clang | 0.951× | 0.949×, 0.952× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000866s | 0.000844s | 0.000883s | byte equality observed |
| access_q_test.test | 10 | 0.000881s | 0.000842s | 0.000866s | byte equality observed |
| access_v_test.test | 10 | 0.000874s | 0.000847s | 0.000857s | byte equality observed |
| assign_test.test | 10 | 0.000868s | 0.000858s | 0.000861s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000860s | 0.000859s | 0.000862s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000863s | 0.000850s | 0.000869s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000869s | 0.000858s | 0.000859s | byte equality observed |
| col_mat_test.test | 10 | 0.000873s | 0.000882s | 0.000883s | byte equality observed |
| col_test.test | 10 | 0.000868s | 0.000882s | 0.000881s | byte equality observed |
| conjugate_test.test | 10 | 0.000861s | 0.000866s | 0.000884s | byte equality observed |
| convert_to_test.test | 10 | 0.000870s | 0.000878s | 0.000877s | byte equality observed |
| cross_test.test | 10 | 0.000859s | 0.000840s | 0.000857s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000865s | 0.000852s | 0.000841s | byte equality observed |
| deduce_scalar_mv_test.test | 9 | 0.000861s | 0.000841s | 0.000856s | byte equality observed |
| del_col_test.test | 10 | 0.000872s | 0.000839s | 0.000871s | byte equality observed |
| del_row_col_test.test | 10 | 0.000869s | 0.000840s | 0.000869s | byte equality observed |
| del_row_test.test | 10 | 0.000850s | 0.000862s | 0.000866s | byte equality observed |
| determinant_test.test | 10 | 0.000875s | 0.000861s | 0.000864s | byte equality observed |
| diag_mat_test.test | 10 | 0.000856s | 0.000850s | 0.000877s | byte equality observed |
| diag_test.test | 10 | 0.000869s | 0.000879s | 0.000876s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000863s | 0.000854s | 0.000865s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000863s | 0.000867s | 0.000858s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000859s | 0.000843s | 0.000882s | byte equality observed |
| div_ms_test.test | 10 | 0.000846s | 0.000856s | 0.000847s | byte equality observed |
| div_qs_test.test | 10 | 0.000854s | 0.000861s | 0.000857s | byte equality observed |
| div_vs_test.test | 10 | 0.000858s | 0.000859s | 0.000874s | byte equality observed |
| dot_qq_test.test | 10 | 0.000845s | 0.000865s | 0.000856s | byte equality observed |
| dot_vv_test.test | 10 | 0.000843s | 0.000846s | 0.000858s | byte equality observed |
| eq_mm_test.test | 10 | 0.000852s | 0.000866s | 0.000857s | byte equality observed |
| eq_qq_test.test | 10 | 0.000859s | 0.000861s | 0.000859s | byte equality observed |
| eq_vv_test.test | 10 | 0.000844s | 0.000870s | 0.000876s | byte equality observed |
| identity_mat_test.test | 10 | 0.000849s | 0.000868s | 0.000872s | byte equality observed |
| identity_quat_test.test | 10 | 0.000876s | 0.000880s | 0.000873s | byte equality observed |
| interop_test.test | 10 | 0.000406s | 0.000406s | 0.000869s | byte equality observed |
| inverse_m_test.test | 10 | 0.000908s | 0.000902s | 0.000909s | byte equality observed |
| inverse_q_test.test | 10 | 0.000875s | 0.000877s | 0.000853s | byte equality observed |
| mag_q_test.test | 10 | 0.000853s | 0.000862s | 0.000864s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000858s | 0.000869s | 0.000863s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000862s | 0.000861s | 0.000874s | byte equality observed |
| mag_v_test.test | 10 | 0.000865s | 0.000853s | 0.000865s | byte equality observed |
| mat_index_test.test | 10 | 0.000888s | 0.000860s | 0.000866s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000864s | 0.000861s | 0.000884s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000839s | 0.000861s | 0.000853s | byte equality observed |
| math_test.test | 10 | 0.001276s | 0.001246s | 0.001129s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000844s | 0.000869s | 0.000852s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000849s | 0.000868s | 0.000866s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000838s | 0.000863s | 0.000874s | byte equality observed |
| minus_m_test.test | 10 | 0.000834s | 0.000863s | 0.000864s | byte equality observed |
| minus_mm_test.test | 10 | 0.000837s | 0.000871s | 0.000867s | byte equality observed |
| minus_q_test.test | 10 | 0.000845s | 0.000881s | 0.000871s | byte equality observed |
| minus_qq_test.test | 10 | 0.000867s | 0.000867s | 0.000868s | byte equality observed |
| minus_v_test.test | 10 | 0.000847s | 0.000852s | 0.000906s | byte equality observed |
| minus_vv_test.test | 10 | 0.000856s | 0.000871s | 0.000885s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000873s | 0.000858s | 0.000856s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000884s | 0.000863s | 0.000884s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000876s | 0.000879s | 0.000883s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000876s | 0.000868s | 0.000875s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000878s | 0.000867s | 0.000881s | byte equality observed |
| mul_mm_test.test | 10 | 0.000896s | 0.000879s | 0.000873s | byte equality observed |
| mul_ms_test.test | 10 | 0.000891s | 0.000861s | 0.000879s | byte equality observed |
| mul_mv_test.test | 10 | 0.000873s | 0.000868s | 0.000876s | byte equality observed |
| mul_qq_test.test | 10 | 0.000884s | 0.000867s | 0.000890s | byte equality observed |
| mul_qs_test.test | 10 | 0.000852s | 0.000865s | 0.000857s | byte equality observed |
| mul_qv_test.test | 10 | 0.000877s | 0.000896s | 0.000880s | byte equality observed |
| mul_sm_test.test | 10 | 0.000873s | 0.000882s | 0.000880s | byte equality observed |
| mul_sv_test.test | 10 | 0.000856s | 0.000876s | 0.000866s | byte equality observed |
| mul_vm_test.test | 10 | 0.000869s | 0.000896s | 0.000862s | byte equality observed |
| mul_vs_test.test | 10 | 0.000854s | 0.000888s | 0.000868s | byte equality observed |
| neg_col_test.test | 10 | 0.000876s | 0.000860s | 0.000863s | byte equality observed |
| neg_row_test.test | 10 | 0.000864s | 0.000896s | 0.000852s | byte equality observed |
| normalize_q_test.test | 10 | 0.000863s | 0.000887s | 0.000878s | byte equality observed |
| normalize_v_test.test | 10 | 0.000872s | 0.000887s | 0.000850s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000867s | 0.000866s | 0.000851s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000846s | 0.000856s | 0.000882s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000859s | 0.000861s | 0.000862s | byte equality observed |
| plus_mm_test.test | 10 | 0.000871s | 0.000851s | 0.000864s | byte equality observed |
| plus_qq_test.test | 10 | 0.000855s | 0.000862s | 0.000866s | byte equality observed |
| plus_vv_test.test | 10 | 0.000874s | 0.000871s | 0.000859s | byte equality observed |
| projection_test.test | 10 | 0.000876s | 0.000860s | 0.000872s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000881s | 0.000879s | 0.000870s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000847s | 0.000854s | 0.000831s | byte equality observed |
| rot_mat_test.test | 1 | 0.026180s | 0.020890s | 0.019414s | byte equality observed |
| rot_quat_test.test | 10 | 0.000846s | 0.000837s | 0.000822s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000851s | 0.000885s | 0.000901s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000861s | 0.000893s | 0.000870s | byte equality observed |
| roty_mat_test.test | 10 | 0.000874s | 0.000872s | 0.000883s | byte equality observed |
| roty_quat_test.test | 10 | 0.000851s | 0.000880s | 0.000870s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000877s | 0.000883s | 0.000876s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000864s | 0.000872s | 0.000880s | byte equality observed |
| row_mat_test.test | 10 | 0.000855s | 0.000886s | 0.000886s | byte equality observed |
| row_test.test | 10 | 0.000871s | 0.000886s | 0.000877s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000859s | 0.000860s | 0.000881s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000863s | 0.000863s | 0.000866s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000854s | 0.000840s | 0.000833s | byte equality observed |
| slerp_test.test | 3 | 0.009294s | 0.008245s | 0.008819s | byte equality observed |
| swap_cols_test.test | 10 | 0.000820s | 0.000825s | 0.000843s | byte equality observed |
| swap_rows_test.test | 10 | 0.000852s | 0.000879s | 0.000893s | byte equality observed |
| swizzle2_test.test | 10 | 0.000881s | 0.000892s | 0.000868s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000862s | 0.000905s | 0.000904s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000858s | 0.000880s | 0.000899s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000871s | 0.000890s | 0.000899s | byte equality observed |
| swizzle3_test.test | 10 | 0.000863s | 0.000868s | 0.000875s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000854s | 0.000871s | 0.000903s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000861s | 0.000860s | 0.000878s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000874s | 0.000862s | 0.000897s | byte equality observed |
| swizzle4_test.test | 10 | 0.000853s | 0.000854s | 0.000864s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000863s | 0.000845s | 0.000847s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000884s | 0.000870s | 0.000895s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000877s | 0.000851s | 0.000887s | byte equality observed |
| to_string_test.test | 10 | 0.000932s | 0.000908s | 0.000952s | byte equality observed |
| transform_test.test | 10 | 0.000902s | 0.000866s | 0.000882s | byte equality observed |
| translation_mat_test.test | 10 | 0.000851s | 0.000873s | 0.000894s | byte equality observed |
| translation_test.test | 10 | 0.000861s | 0.000871s | 0.000866s | byte equality observed |
| transpose_test.test | 10 | 0.000842s | 0.000866s | 0.000872s | byte equality observed |
| vec_index_test.test | 10 | 0.000855s | 0.000865s | 0.000871s | byte equality observed |
| vec_register_test.test | 10 | 0.000870s | 0.000859s | 0.000884s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000864s | 0.000866s | 0.000871s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000875s | 0.000858s | 0.000878s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000874s | 0.000876s | 0.000858s | byte equality observed |
| zero_mat_test.test | 10 | 0.000887s | 0.000883s | 0.000877s | byte equality observed |
| zero_quat_test.test | 10 | 0.000870s | 0.000893s | 0.000850s | byte equality observed |
| zero_vec_test.test | 10 | 0.000886s | 0.000876s | 0.000873s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
