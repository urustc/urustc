# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.259855 | 0.748720 | 0.788571 | 0.001710 | 0.002060 | 0.001949 |
| mat_traits_array_test.test | RUN | 0.202584 | 0.743432 | 0.619673 | 0.001570 | 0.001377 | 0.001451 |
| mat_traits_std_array_test.test | RUN | 0.205958 | 0.564271 | 0.628975 | 0.001369 | 0.001541 | 0.001292 |
| vec_traits_array_test.test | RUN | 0.182233 | 0.562816 | 0.532775 | 0.001094 | 0.001415 | 0.001329 |
| vec_traits_gnuc_test.test | RUN | 0.331650 | 0.685818 | 0.988522 | 0.001533 | 0.001502 | 0.001439 |
| vec_traits_std_array_test.test | RUN | 0.176958 | 0.455436 | 0.524825 | 0.001362 | 0.001508 | 0.001466 |
| quat_traits_array_test.test | RUN | 0.174281 | 0.586383 | 0.520334 | 0.001364 | 0.001478 | 0.001424 |
| quat_traits_std_array_test.test | RUN | 0.174639 | 0.432444 | 0.509614 | 0.001297 | 0.001563 | 0.001382 |
| access_m_test.test | RUN | 0.279293 | 1.083703 | 1.178961 | 0.001614 | 0.001536 | 0.001372 |
| access_m_fail1.test | COMPILE_FAIL | 0.026947 | 0.044955 | 0.069789 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.026449 | 0.044880 | 0.076038 | — | — | — |
| access_q_test.test | RUN | 0.233806 | 0.556316 | 0.668477 | 0.001475 | 0.001468 | 0.001580 |
| access_q_fail.test | COMPILE_FAIL | 0.021341 | 0.035863 | 0.061827 | — | — | — |
| access_v_test.test | RUN | 0.231333 | 0.562995 | 0.676345 | 0.001370 | 0.001592 | 0.001428 |
| access_v_fail1.test | COMPILE_FAIL | 0.017670 | 0.032623 | 0.053617 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.019354 | 0.034243 | 0.056132 | — | — | — |
| assign_test.test | RUN | 0.355951 | 0.921060 | 1.262470 | 0.001459 | 0.001530 | 0.001538 |
| to_string_test.test | RUN | 0.436895 | 1.505091 | 7.408781 | 0.001480 | 0.001626 | 0.001519 |
| cmp_vv_test.test | RUN | 0.289694 | 0.730124 | 0.838366 | 0.001581 | 0.001671 | 0.001522 |
| cross_test.test | RUN | 0.289347 | 0.684468 | 0.824821 | 0.001294 | 0.001487 | 0.001419 |
| div_eq_vs_test.test | RUN | 0.264056 | 0.617073 | 0.812970 | 0.001413 | 0.001448 | 0.001491 |
| div_vs_test.test | RUN | 0.282090 | 0.750233 | 0.859677 | 0.001071 | 0.001466 | 0.001384 |
| dot_vv_test.test | RUN | 0.271841 | 0.676048 | 0.803830 | 0.001378 | 0.001519 | 0.001500 |
| eq_vv_test.test | RUN | 0.296904 | 0.773613 | 0.900241 | 0.001603 | 0.001570 | 0.001470 |
| mag_v_test.test | RUN | 0.262282 | 0.642076 | 0.746100 | 0.001399 | 0.001668 | 0.001416 |
| mag_sqr_v_test.test | RUN | 0.268436 | 0.620141 | 0.775183 | 0.001318 | 0.001560 | 0.001378 |
| minus_v_test.test | RUN | 0.269458 | 0.741966 | 0.850618 | 0.001324 | 0.001479 | 0.001456 |
| minus_eq_vv_test.test | RUN | 0.271013 | 0.703075 | 0.832113 | 0.001455 | 0.001511 | 0.001391 |
| minus_vv_test.test | RUN | 0.278722 | 0.760947 | 0.848411 | 0.001518 | 0.001327 | 0.001405 |
| mul_eq_vs_test.test | RUN | 0.268126 | 0.608982 | 0.827479 | 0.001459 | 0.001379 | 0.001651 |
| mul_vs_test.test | RUN | 0.285636 | 0.765385 | 0.852346 | 0.001444 | 0.001662 | 0.001369 |
| mul_sv_test.test | RUN | 0.282466 | 0.786787 | 0.881546 | 0.001591 | 0.001488 | 0.001522 |
| mul_vm_test.test | RUN | 0.396711 | 1.378489 | 1.347940 | 0.001334 | 0.001469 | 0.001426 |
| normalize_v_test.test | RUN | 0.291179 | 0.951731 | 0.828598 | 0.001486 | 0.001647 | 0.001396 |
| plus_eq_vv_test.test | RUN | 0.267967 | 0.734986 | 0.825070 | 0.001501 | 0.001379 | 0.001353 |
| plus_vv_test.test | RUN | 0.285476 | 0.780304 | 0.817130 | 0.001443 | 0.001462 | 0.001334 |
| scalar_cast_v_test.test | RUN | 0.258096 | 0.582249 | 0.722203 | 0.001488 | 0.001306 | 0.001466 |
| vec_index_test.test | RUN | 0.228249 | 0.582197 | 0.658172 | 0.001384 | 0.001557 | 0.001416 |
| vec_register_test.test | RUN | 0.149642 | 0.535555 | 0.493532 | 0.001574 | 0.001558 | 0.001458 |
| cmp_mm_test.test | RUN | 0.489053 | 1.692855 | 1.772123 | 0.001509 | 0.001242 | 0.001522 |
| determinant_test.test | RUN | 0.312674 | 0.867020 | 0.939231 | 0.001469 | 0.001612 | 0.001464 |
| div_eq_ms_test.test | RUN | 0.323751 | 0.790178 | 1.080678 | 0.001387 | 0.001399 | 0.001367 |
| div_ms_test.test | RUN | 0.362957 | 1.282493 | 1.288321 | 0.001445 | 0.001441 | 0.001619 |
| eq_mm_test.test | RUN | 0.463779 | 1.567668 | 1.696023 | 0.001501 | 0.001545 | 0.001440 |
| minus_m_test.test | RUN | 0.364898 | 1.251529 | 1.285787 | 0.001345 | 0.001548 | 0.001252 |
| minus_eq_mm_test.test | RUN | 0.349156 | 1.158190 | 1.167993 | 0.001390 | 0.001563 | 0.001389 |
| minus_mm_test.test | RUN | 0.393823 | 1.461933 | 1.411259 | 0.001319 | 0.001612 | 0.001419 |
| mul_eq_mm_test.test | RUN | 0.318762 | 1.084158 | 1.046495 | 0.001525 | 0.001543 | 0.001486 |
| mul_eq_ms_test.test | RUN | 0.313703 | 0.796261 | 1.074519 | 0.001389 | 0.001532 | 0.001463 |
| mul_mm_test.test | RUN | 0.482934 | 2.426100 | 1.757511 | 0.001389 | 0.001564 | 0.001410 |
| mul_ms_test.test | RUN | 0.370097 | 1.283751 | 1.351971 | 0.001409 | 0.001581 | 0.001454 |
| mul_sm_test.test | RUN | 0.373860 | 1.287996 | 1.327907 | 0.001491 | 0.001442 | 0.001520 |
| mul_mv_test.test | RUN | 0.384462 | 1.391016 | 1.336387 | 0.001436 | 0.001595 | 0.001459 |
| inverse_m_test.test | RUN | 0.520152 | 2.513871 | 1.920005 | 0.001577 | 0.001514 | 0.001426 |
| plus_eq_mm_test.test | RUN | 0.337458 | 1.148536 | 1.185881 | 0.001433 | 0.001442 | 0.001450 |
| plus_mm_test.test | RUN | 0.376410 | 1.476029 | 1.399293 | 0.001382 | 0.001414 | 0.001338 |
| scalar_cast_m_test.test | RUN | 0.294919 | 0.654613 | 0.849171 | 0.001631 | 0.001595 | 0.001536 |
| mat_index_test.test | RUN | 0.237455 | 0.625505 | 0.754356 | 0.001438 | 0.001462 | 0.001576 |
| cmp_qq_test.test | RUN | 0.256779 | 0.584864 | 0.715543 | 0.001458 | 0.001383 | 0.001482 |
| conjugate_test.test | RUN | 0.256711 | 0.594026 | 0.759452 | 0.001565 | 0.001568 | 0.001402 |
| normalize_q_test.test | RUN | 0.258071 | 0.666730 | 0.786113 | 0.001474 | 0.001672 | 0.001358 |
| div_eq_qs_test.test | RUN | 0.250558 | 0.566826 | 0.717509 | 0.001341 | 0.001523 | 0.001379 |
| div_qs_test.test | RUN | 0.257662 | 0.609974 | 0.751901 | 0.001674 | 0.001470 | 0.001529 |
| dot_qq_test.test | RUN | 0.257490 | 0.578631 | 0.765758 | 0.001507 | 0.001621 | 0.001357 |
| eq_qq_test.test | RUN | 0.258045 | 0.619698 | 0.750073 | 0.001321 | 0.001560 | 0.001393 |
| inverse_q_test.test | RUN | 0.321911 | 0.806730 | 0.941203 | 0.001477 | 0.001391 | 0.001524 |
| mag_q_test.test | RUN | 0.262465 | 0.607360 | 0.728747 | 0.001635 | 0.001430 | 0.001469 |
| mag_sqr_q_test.test | RUN | 0.264661 | 0.594412 | 0.731812 | 0.001531 | 0.001673 | 0.001314 |
| minus_q_test.test | RUN | 0.260703 | 0.607545 | 0.760000 | 0.001372 | 0.001532 | 0.001454 |
| minus_eq_qq_test.test | RUN | 0.259009 | 0.601660 | 0.718871 | 0.001342 | 0.001454 | 0.001445 |
| minus_qq_test.test | RUN | 0.258416 | 0.616989 | 0.755122 | 0.001492 | 0.001417 | 0.001422 |
| mul_eq_qs_test.test | RUN | 0.252048 | 0.567045 | 0.732011 | 0.002086 | 0.001392 | 0.001452 |
| mul_qs_test.test | RUN | 0.251575 | 0.610995 | 0.731157 | 0.001244 | 0.001688 | 0.001367 |
| mul_qv_test.test | RUN | 0.323436 | 0.826988 | 0.945586 | 0.001359 | 0.001389 | 0.001490 |
| mul_qq_test.test | RUN | 0.314671 | 0.846426 | 0.942614 | 0.001467 | 0.001494 | 0.001394 |
| mul_eq_qq_test.test | RUN | 0.311436 | 0.843032 | 0.932263 | 0.001309 | 0.001636 | 0.001411 |
| plus_eq_qq_test.test | RUN | 0.259917 | 0.587035 | 0.731451 | 0.001503 | 0.001546 | 0.001398 |
| plus_qq_test.test | RUN | 0.257113 | 0.612632 | 0.745787 | 0.001330 | 0.001596 | 0.001530 |
| scalar_cast_q_test.test | RUN | 0.261911 | 0.566474 | 0.725250 | 0.001481 | 0.001573 | 0.001463 |
| slerp_test.test | RUN | 0.277415 | 1.175045 | 0.900636 | 0.018984 | 0.017474 | 0.018483 |
| convert_to_test.test | RUN | 0.379300 | 1.076689 | 1.423666 | 0.001424 | 0.001335 | 0.001602 |
| rot_mat_test.test | RUN | 0.703888 | 4.994331 | 4.466470 | 0.042615 | 0.040661 | 0.046724 |
| rot_quat_test.test | RUN | 0.331206 | 1.006377 | 0.986965 | 0.001484 | 0.001608 | 0.001546 |
| rotx_mat_test.test | RUN | 0.341864 | 1.286706 | 1.318688 | 0.001684 | 0.001574 | 0.001522 |
| rotx_quat_test.test | RUN | 0.308463 | 0.829819 | 0.906659 | 0.001477 | 0.001561 | 0.001379 |
| roty_mat_test.test | RUN | 0.333601 | 1.308819 | 1.232978 | 0.001640 | 0.001631 | 0.001555 |
| roty_quat_test.test | RUN | 0.320017 | 0.842048 | 0.930598 | 0.001397 | 0.001567 | 0.001446 |
| rotz_mat_test.test | RUN | 0.362752 | 1.464241 | 1.381567 | 0.001510 | 0.001496 | 0.001375 |
| rotz_quat_test.test | RUN | 0.327896 | 0.832998 | 0.856407 | 0.001498 | 0.001598 | 0.001471 |
| zero_vec_test.test | RUN | 0.268091 | 0.727487 | 0.770384 | 0.001532 | 0.001497 | 0.001455 |
| zero_mat_test.test | RUN | 0.329356 | 1.187945 | 1.058852 | 0.001436 | 0.001437 | 0.001405 |
| zero_quat_test.test | RUN | 0.256943 | 0.589725 | 0.715581 | 0.001369 | 0.001550 | 0.001409 |
| identity_mat_test.test | RUN | 0.305358 | 0.872781 | 0.953154 | 0.001294 | 0.001502 | 0.001366 |
| identity_quat_test.test | RUN | 0.255722 | 0.568698 | 0.721433 | 0.001416 | 0.001483 | 0.001554 |
| col_test.test | RUN | 0.487589 | 1.816643 | 2.097197 | 0.001451 | 0.001404 | 0.001396 |
| col_mat_test.test | RUN | 0.322715 | 0.803586 | 0.986913 | 0.001343 | 0.001410 | 0.001495 |
| neg_col_test.test | RUN | 0.357644 | 1.154807 | 1.270192 | 0.001455 | 0.001512 | 0.001480 |
| neg_row_test.test | RUN | 0.373695 | 1.172756 | 1.272679 | 0.001361 | 0.001519 | 0.001255 |
| del_col_test.test | RUN | 0.384903 | 1.317657 | 1.330249 | 0.001554 | 0.001398 | 0.001438 |
| del_row_test.test | RUN | 0.381684 | 1.247059 | 1.317580 | 0.001460 | 0.001711 | 0.001519 |
| del_row_col_test.test | RUN | 0.549970 | 2.433974 | 2.454024 | 0.001540 | 0.001468 | 0.001452 |
| swap_cols_test.test | RUN | 0.686028 | 3.220207 | 3.011455 | 0.001552 | 0.001588 | 0.001470 |
| swap_rows_test.test | RUN | 0.713885 | 3.427086 | 3.002171 | 0.001491 | 0.001432 | 0.001506 |
| diag_test.test | RUN | 0.334413 | 0.861389 | 1.116144 | 0.001396 | 0.001400 | 0.001410 |
| diag_mat_test.test | RUN | 0.325491 | 0.854854 | 0.998018 | 0.001435 | 0.001558 | 0.001377 |
| row_test.test | RUN | 0.500242 | 1.847083 | 2.071689 | 0.001509 | 0.001519 | 0.001555 |
| row_mat_test.test | RUN | 0.314089 | 0.808416 | 0.990690 | 0.001530 | 0.001451 | 0.001417 |
| transpose_test.test | RUN | 0.389567 | 1.264586 | 1.342433 | 0.001383 | 0.001569 | 0.001435 |
| translation_test.test | RUN | 0.306994 | 0.781924 | 0.995359 | 0.001449 | 0.001528 | 0.001496 |
| translation_mat_test.test | RUN | 0.332372 | 0.792945 | 1.067975 | 0.001485 | 0.001439 | 0.001359 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.114007 | 0.231313 | 0.278277 | — | — | — |
| swizzle2_test2.test | RUN | 0.136413 | 0.337670 | 0.415108 | 0.001598 | 0.001489 | 0.001442 |
| swizzle2_test3.test | RUN | 0.136133 | 0.327187 | 0.407540 | 0.001373 | 0.001352 | 0.001416 |
| swizzle2_test4.test | RUN | 0.136705 | 0.335154 | 0.391160 | 0.001421 | 0.001567 | 0.001453 |
| swizzle2_test.test | RUN | 0.437124 | 0.918935 | 1.282442 | 0.001552 | 0.001449 | 0.001462 |
| swizzle3_test2.test | RUN | 0.154210 | 0.342545 | 0.449170 | 0.001546 | 0.001543 | 0.001471 |
| swizzle3_test3.test | RUN | 0.152848 | 0.354420 | 0.449254 | 0.001444 | 0.001472 | 0.001343 |
| swizzle3_test4.test | RUN | 0.156079 | 0.353609 | 0.448749 | 0.001373 | 0.001555 | 0.001505 |
| swizzle3_test.test | RUN | 0.442534 | 0.947624 | 1.265367 | 0.001324 | 0.001290 | 0.001354 |
| swizzle4_test2.test | RUN | 0.259603 | 0.511700 | 0.755204 | 0.001416 | 0.001551 | 0.001414 |
| swizzle4_test3.test | RUN | 0.258244 | 0.514567 | 0.756859 | 0.001357 | 0.001550 | 0.001445 |
| swizzle4_test4.test | RUN | 0.270341 | 0.532258 | 0.719578 | 0.001353 | 0.001470 | 0.001433 |
| swizzle4_test.test | RUN | 0.437599 | 1.040312 | 1.308201 | 0.001428 | 0.001462 | 0.001462 |
| deduce_scalar_test.test | COMPILE | 0.022327 | 0.053739 | 0.069356 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.169306 | 0.406491 | 0.481312 | 0.001516 | 0.001638 | 0.001440 |
| deduce_scalar_mv_test.test | RUN | 0.205076 | 0.462988 | 0.556187 | 0.001538 | 0.001465 | 0.001399 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.018606 | 0.033406 | 0.055597 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.019968 | 0.044662 | 0.058123 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.019333 | 0.043137 | 0.059000 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.018944 | 0.043255 | 0.058267 | — | — | — |
| interop_test.test | RUN | 0.180952 | 0.591464 | 0.827513 | 0.000520 | 0.000602 | 0.001497 |
| transform_test.test | RUN | 0.397576 | 0.849188 | 1.108067 | 0.001033 | 0.001125 | 0.001108 |
| projection_test.test | RUN | 0.277519 | 0.563275 | 0.712436 | 0.001307 | 0.001201 | 0.001040 |
| scalar_traits_test.test | COMPILE | 0.020870 | 0.045699 | 0.065371 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.987×, 1.002× | 0.980× |
| clang | 1.018× | 1.008×, 1.028× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000964s | 0.000948s | 0.000984s | byte equality observed |
| access_q_test.test | 10 | 0.000986s | 0.000953s | 0.000990s | byte equality observed |
| access_v_test.test | 10 | 0.000991s | 0.001010s | 0.001003s | byte equality observed |
| assign_test.test | 10 | 0.000975s | 0.000999s | 0.001012s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000986s | 0.000976s | 0.000977s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000984s | 0.000963s | 0.001016s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000977s | 0.000963s | 0.001000s | byte equality observed |
| col_mat_test.test | 10 | 0.000966s | 0.000991s | 0.001002s | byte equality observed |
| col_test.test | 10 | 0.000949s | 0.000968s | 0.000995s | byte equality observed |
| conjugate_test.test | 10 | 0.000962s | 0.000977s | 0.001022s | byte equality observed |
| convert_to_test.test | 10 | 0.000997s | 0.001018s | 0.001023s | byte equality observed |
| cross_test.test | 10 | 0.000966s | 0.000991s | 0.000982s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000981s | 0.000971s | 0.000956s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000982s | 0.000969s | 0.000975s | byte equality observed |
| del_col_test.test | 10 | 0.000977s | 0.001018s | 0.001016s | byte equality observed |
| del_row_col_test.test | 10 | 0.000987s | 0.000977s | 0.001003s | byte equality observed |
| del_row_test.test | 10 | 0.000976s | 0.000972s | 0.001011s | byte equality observed |
| determinant_test.test | 10 | 0.001017s | 0.001005s | 0.001003s | byte equality observed |
| diag_mat_test.test | 10 | 0.000983s | 0.000992s | 0.000984s | byte equality observed |
| diag_test.test | 10 | 0.000987s | 0.000969s | 0.000982s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001008s | 0.001006s | 0.000972s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000972s | 0.001003s | 0.000991s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000995s | 0.000972s | 0.000960s | byte equality observed |
| div_ms_test.test | 10 | 0.001006s | 0.001032s | 0.000996s | byte equality observed |
| div_qs_test.test | 10 | 0.000960s | 0.000977s | 0.000986s | byte equality observed |
| div_vs_test.test | 10 | 0.001003s | 0.001005s | 0.000996s | byte equality observed |
| dot_qq_test.test | 10 | 0.001021s | 0.000989s | 0.000986s | byte equality observed |
| dot_vv_test.test | 10 | 0.000974s | 0.001021s | 0.001009s | byte equality observed |
| eq_mm_test.test | 10 | 0.001008s | 0.000996s | 0.001020s | byte equality observed |
| eq_qq_test.test | 10 | 0.000987s | 0.000987s | 0.000998s | byte equality observed |
| eq_vv_test.test | 10 | 0.000995s | 0.001002s | 0.000978s | byte equality observed |
| identity_mat_test.test | 10 | 0.000979s | 0.001011s | 0.000936s | byte equality observed |
| identity_quat_test.test | 10 | 0.000977s | 0.000999s | 0.000991s | byte equality observed |
| interop_test.test | 10 | 0.000448s | 0.000443s | 0.000953s | byte equality observed |
| inverse_m_test.test | 10 | 0.001051s | 0.001056s | 0.001065s | byte equality observed |
| inverse_q_test.test | 10 | 0.001012s | 0.001046s | 0.001026s | byte equality observed |
| mag_q_test.test | 10 | 0.001032s | 0.000975s | 0.001008s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001011s | 0.000978s | 0.001009s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001007s | 0.001038s | 0.000979s | byte equality observed |
| mag_v_test.test | 10 | 0.000996s | 0.001024s | 0.000966s | byte equality observed |
| mat_index_test.test | 10 | 0.001016s | 0.001033s | 0.000971s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000975s | 0.001008s | 0.000999s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000976s | 0.000966s | 0.000995s | byte equality observed |
| math_test.test | 10 | 0.001508s | 0.001462s | 0.001340s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001014s | 0.000948s | 0.000981s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000966s | 0.001016s | 0.001034s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000997s | 0.000979s | 0.000992s | byte equality observed |
| minus_m_test.test | 10 | 0.001001s | 0.000967s | 0.001006s | byte equality observed |
| minus_mm_test.test | 10 | 0.000976s | 0.000974s | 0.000992s | byte equality observed |
| minus_q_test.test | 10 | 0.000978s | 0.000931s | 0.000967s | byte equality observed |
| minus_qq_test.test | 10 | 0.000986s | 0.000958s | 0.001012s | byte equality observed |
| minus_v_test.test | 10 | 0.001001s | 0.000945s | 0.000960s | byte equality observed |
| minus_vv_test.test | 10 | 0.000986s | 0.000949s | 0.001004s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000969s | 0.000951s | 0.000998s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000972s | 0.000945s | 0.000987s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001033s | 0.001003s | 0.000987s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000977s | 0.000972s | 0.000997s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000960s | 0.000942s | 0.001004s | byte equality observed |
| mul_mm_test.test | 10 | 0.000989s | 0.000969s | 0.000997s | byte equality observed |
| mul_ms_test.test | 10 | 0.000954s | 0.000994s | 0.000975s | byte equality observed |
| mul_mv_test.test | 10 | 0.000991s | 0.000984s | 0.000975s | byte equality observed |
| mul_qq_test.test | 10 | 0.000976s | 0.001044s | 0.001036s | byte equality observed |
| mul_qs_test.test | 10 | 0.000975s | 0.000995s | 0.001027s | byte equality observed |
| mul_qv_test.test | 10 | 0.001001s | 0.000976s | 0.001040s | byte equality observed |
| mul_sm_test.test | 10 | 0.000943s | 0.000962s | 0.000978s | byte equality observed |
| mul_sv_test.test | 10 | 0.000960s | 0.000991s | 0.000975s | byte equality observed |
| mul_vm_test.test | 10 | 0.000965s | 0.000979s | 0.001019s | byte equality observed |
| mul_vs_test.test | 10 | 0.000984s | 0.000986s | 0.000997s | byte equality observed |
| neg_col_test.test | 10 | 0.000966s | 0.000972s | 0.000982s | byte equality observed |
| neg_row_test.test | 10 | 0.000946s | 0.000962s | 0.000960s | byte equality observed |
| normalize_q_test.test | 10 | 0.000942s | 0.000982s | 0.000999s | byte equality observed |
| normalize_v_test.test | 10 | 0.000969s | 0.000978s | 0.000964s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000949s | 0.001010s | 0.000971s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000964s | 0.001016s | 0.000965s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000958s | 0.000952s | 0.000970s | byte equality observed |
| plus_mm_test.test | 10 | 0.000972s | 0.000978s | 0.000973s | byte equality observed |
| plus_qq_test.test | 10 | 0.000977s | 0.000978s | 0.000975s | byte equality observed |
| plus_vv_test.test | 10 | 0.000966s | 0.000990s | 0.000981s | byte equality observed |
| projection_test.test | 10 | 0.000962s | 0.000999s | 0.000970s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000957s | 0.000969s | 0.001020s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000922s | 0.000919s | 0.000951s | byte equality observed |
| rot_mat_test.test | 1 | 0.029351s | 0.029223s | 0.032651s | byte equality observed |
| rot_quat_test.test | 10 | 0.000910s | 0.000905s | 0.000927s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000939s | 0.000969s | 0.000919s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000978s | 0.001018s | 0.001016s | byte equality observed |
| roty_mat_test.test | 10 | 0.001000s | 0.000978s | 0.000994s | byte equality observed |
| roty_quat_test.test | 10 | 0.001000s | 0.001011s | 0.001003s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001003s | 0.000998s | 0.001037s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000992s | 0.001031s | 0.001016s | byte equality observed |
| row_mat_test.test | 10 | 0.000973s | 0.001021s | 0.001006s | byte equality observed |
| row_test.test | 10 | 0.000980s | 0.001021s | 0.000979s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000975s | 0.000975s | 0.000968s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000956s | 0.001027s | 0.000974s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000946s | 0.000942s | 0.000964s | byte equality observed |
| slerp_test.test | 2 | 0.013795s | 0.012400s | 0.012846s | byte equality observed |
| swap_cols_test.test | 10 | 0.000896s | 0.000936s | 0.000889s | byte equality observed |
| swap_rows_test.test | 10 | 0.000934s | 0.000970s | 0.000940s | byte equality observed |
| swizzle2_test.test | 10 | 0.000978s | 0.000978s | 0.000958s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000973s | 0.001011s | 0.001018s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000991s | 0.001006s | 0.001041s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000979s | 0.000988s | 0.000991s | byte equality observed |
| swizzle3_test.test | 10 | 0.000993s | 0.001000s | 0.000982s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000979s | 0.000987s | 0.000964s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000986s | 0.000994s | 0.000958s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000981s | 0.001017s | 0.000996s | byte equality observed |
| swizzle4_test.test | 10 | 0.000987s | 0.001003s | 0.000975s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000986s | 0.000984s | 0.000969s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000999s | 0.000981s | 0.000962s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001010s | 0.001013s | 0.000992s | byte equality observed |
| to_string_test.test | 10 | 0.001002s | 0.001067s | 0.001043s | byte equality observed |
| transform_test.test | 10 | 0.000987s | 0.000971s | 0.000970s | byte equality observed |
| translation_mat_test.test | 10 | 0.000979s | 0.001018s | 0.000958s | byte equality observed |
| translation_test.test | 10 | 0.000968s | 0.000997s | 0.001045s | byte equality observed |
| transpose_test.test | 10 | 0.000963s | 0.001029s | 0.001025s | byte equality observed |
| vec_index_test.test | 10 | 0.000991s | 0.000971s | 0.000959s | byte equality observed |
| vec_register_test.test | 10 | 0.000975s | 0.001017s | 0.001048s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000995s | 0.001009s | 0.001039s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000941s | 0.001045s | 0.001026s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000979s | 0.000966s | 0.001096s | byte equality observed |
| zero_mat_test.test | 10 | 0.000964s | 0.000971s | 0.001061s | byte equality observed |
| zero_quat_test.test | 10 | 0.000958s | 0.000966s | 0.001025s | byte equality observed |
| zero_vec_test.test | 10 | 0.000978s | 0.000960s | 0.001063s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
