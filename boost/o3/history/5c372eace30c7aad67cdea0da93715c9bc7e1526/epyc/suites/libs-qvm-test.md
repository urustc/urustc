# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.197724 | 0.494865 | 0.513195 | 0.001846 | 0.001794 | 0.001893 |
| mat_traits_array_test.test | RUN | 0.154835 | 0.481501 | 0.400458 | 0.001236 | 0.001359 | 0.001278 |
| mat_traits_std_array_test.test | RUN | 0.154829 | 0.378450 | 0.402968 | 0.001369 | 0.001456 | 0.001453 |
| vec_traits_array_test.test | RUN | 0.132411 | 0.383164 | 0.349545 | 0.001302 | 0.001458 | 0.001258 |
| vec_traits_gnuc_test.test | RUN | 0.241528 | 0.462698 | 0.651943 | 0.001534 | 0.001421 | 0.001484 |
| vec_traits_std_array_test.test | RUN | 0.132089 | 0.297722 | 0.347312 | 0.001436 | 0.001468 | 0.001450 |
| quat_traits_array_test.test | RUN | 0.130575 | 0.392080 | 0.341093 | 0.001168 | 0.001240 | 0.001267 |
| quat_traits_std_array_test.test | RUN | 0.131750 | 0.305828 | 0.338467 | 0.001354 | 0.001415 | 0.001483 |
| access_m_test.test | RUN | 0.213586 | 0.684998 | 0.774005 | 0.001438 | 0.001659 | 0.001596 |
| access_m_fail1.test | COMPILE_FAIL | 0.020734 | 0.031696 | 0.058911 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020383 | 0.031580 | 0.055631 | — | — | — |
| access_q_test.test | RUN | 0.181968 | 0.368225 | 0.486492 | 0.001442 | 0.001338 | 0.001392 |
| access_q_fail.test | COMPILE_FAIL | 0.016583 | 0.025508 | 0.047347 | — | — | — |
| access_v_test.test | RUN | 0.178340 | 0.387781 | 0.474502 | 0.001472 | 0.001622 | 0.001269 |
| access_v_fail1.test | COMPILE_FAIL | 0.014659 | 0.024302 | 0.043563 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014840 | 0.023802 | 0.043281 | — | — | — |
| assign_test.test | RUN | 0.261033 | 0.609793 | 0.812563 | 0.001406 | 0.001648 | 0.001500 |
| to_string_test.test | RUN | 0.314081 | 0.974174 | 4.962316 | 0.001440 | 0.001554 | 0.001595 |
| cmp_vv_test.test | RUN | 0.212695 | 0.491458 | 0.567298 | 0.001511 | 0.001537 | 0.001425 |
| cross_test.test | RUN | 0.217945 | 0.466442 | 0.542460 | 0.001293 | 0.001478 | 0.001777 |
| div_eq_vs_test.test | RUN | 0.200157 | 0.418913 | 0.548108 | 0.001385 | 0.001493 | 0.001513 |
| div_vs_test.test | RUN | 0.212418 | 0.524714 | 0.575093 | 0.001412 | 0.001577 | 0.001401 |
| dot_vv_test.test | RUN | 0.199056 | 0.461608 | 0.527542 | 0.001624 | 0.001423 | 0.001395 |
| eq_vv_test.test | RUN | 0.215476 | 0.521262 | 0.613881 | 0.001349 | 0.001533 | 0.001571 |
| mag_v_test.test | RUN | 0.200054 | 0.437441 | 0.511765 | 0.001683 | 0.001723 | 0.001278 |
| mag_sqr_v_test.test | RUN | 0.207130 | 0.427601 | 0.523156 | 0.001571 | 0.001635 | 0.001246 |
| minus_v_test.test | RUN | 0.207148 | 0.494918 | 0.547303 | 0.001428 | 0.001622 | 0.001431 |
| minus_eq_vv_test.test | RUN | 0.209439 | 0.489465 | 0.550283 | 0.001491 | 0.001607 | 0.001407 |
| minus_vv_test.test | RUN | 0.214456 | 0.513494 | 0.585180 | 0.001579 | 0.001626 | 0.001320 |
| mul_eq_vs_test.test | RUN | 0.199221 | 0.426065 | 0.549610 | 0.001490 | 0.001591 | 0.001567 |
| mul_vs_test.test | RUN | 0.216260 | 0.530162 | 0.567483 | 0.001393 | 0.001719 | 0.001336 |
| mul_sv_test.test | RUN | 0.216091 | 0.532419 | 0.585039 | 0.001490 | 0.001613 | 0.001327 |
| mul_vm_test.test | RUN | 0.288439 | 0.917744 | 0.928763 | 0.001364 | 0.001381 | 0.001430 |
| normalize_v_test.test | RUN | 0.214894 | 0.651678 | 0.573752 | 0.001696 | 0.001401 | 0.001537 |
| plus_eq_vv_test.test | RUN | 0.204256 | 0.480628 | 0.563952 | 0.001479 | 0.001501 | 0.001639 |
| plus_vv_test.test | RUN | 0.216594 | 0.531584 | 0.567002 | 0.001350 | 0.001740 | 0.001487 |
| scalar_cast_v_test.test | RUN | 0.191610 | 0.398191 | 0.492505 | 0.001387 | 0.001590 | 0.001279 |
| vec_index_test.test | RUN | 0.169356 | 0.395080 | 0.454983 | 0.001342 | 0.001349 | 0.001266 |
| vec_register_test.test | RUN | 0.113943 | 0.354063 | 0.326474 | 0.001543 | 0.001144 | 0.001585 |
| cmp_mm_test.test | RUN | 0.329940 | 1.133033 | 1.148081 | 0.001900 | 0.001280 | 0.001612 |
| determinant_test.test | RUN | 0.230817 | 0.573309 | 0.617035 | 0.001596 | 0.001349 | 0.001630 |
| div_eq_ms_test.test | RUN | 0.238710 | 0.535855 | 0.723435 | 0.001410 | 0.001452 | 0.001603 |
| div_ms_test.test | RUN | 0.272344 | 0.862384 | 0.869384 | 0.001535 | 0.001578 | 0.001504 |
| eq_mm_test.test | RUN | 0.313826 | 1.060481 | 1.104109 | 0.001579 | 0.001285 | 0.001488 |
| minus_m_test.test | RUN | 0.270654 | 0.844630 | 0.835701 | 0.001210 | 0.001589 | 0.001204 |
| minus_eq_mm_test.test | RUN | 0.257219 | 0.796359 | 0.783241 | 0.001527 | 0.001512 | 0.001584 |
| minus_mm_test.test | RUN | 0.282646 | 1.006051 | 0.924520 | 0.001634 | 0.001693 | 0.001535 |
| mul_eq_mm_test.test | RUN | 0.244643 | 0.726333 | 0.688329 | 0.001681 | 0.001261 | 0.001423 |
| mul_eq_ms_test.test | RUN | 0.232507 | 0.535125 | 0.697112 | 0.001564 | 0.001566 | 0.001400 |
| mul_mm_test.test | RUN | 0.348294 | 1.637634 | 1.155046 | 0.001560 | 0.001638 | 0.001332 |
| mul_ms_test.test | RUN | 0.277734 | 0.876301 | 0.890727 | 0.001407 | 0.001605 | 0.001395 |
| mul_sm_test.test | RUN | 0.290701 | 0.841747 | 0.876665 | 0.001700 | 0.001581 | 0.001685 |
| mul_mv_test.test | RUN | 0.289818 | 0.920915 | 0.918961 | 0.001403 | 0.001619 | 0.001631 |
| inverse_m_test.test | RUN | 0.379649 | 1.674588 | 1.304896 | 0.001595 | 0.001540 | 0.001640 |
| plus_eq_mm_test.test | RUN | 0.261706 | 0.780847 | 0.792018 | 0.001584 | 0.001662 | 0.001737 |
| plus_mm_test.test | RUN | 0.283873 | 1.014364 | 0.927063 | 0.001658 | 0.001594 | 0.001352 |
| scalar_cast_m_test.test | RUN | 0.224623 | 0.453769 | 0.598055 | 0.001493 | 0.001600 | 0.001553 |
| mat_index_test.test | RUN | 0.184917 | 0.441069 | 0.507875 | 0.001538 | 0.001561 | 0.001660 |
| cmp_qq_test.test | RUN | 0.192473 | 0.418660 | 0.521610 | 0.001646 | 0.001506 | 0.001508 |
| conjugate_test.test | RUN | 0.194701 | 0.411404 | 0.531021 | 0.001582 | 0.001670 | 0.001561 |
| normalize_q_test.test | RUN | 0.200188 | 0.459010 | 0.551683 | 0.001556 | 0.001558 | 0.001374 |
| div_eq_qs_test.test | RUN | 0.194582 | 0.397551 | 0.510868 | 0.001556 | 0.001342 | 0.001124 |
| div_qs_test.test | RUN | 0.198915 | 0.423767 | 0.492533 | 0.001477 | 0.001588 | 0.001555 |
| dot_qq_test.test | RUN | 0.197746 | 0.401594 | 0.495975 | 0.001572 | 0.001722 | 0.001639 |
| eq_qq_test.test | RUN | 0.197950 | 0.418120 | 0.507661 | 0.001541 | 0.001522 | 0.001678 |
| inverse_q_test.test | RUN | 0.235724 | 0.552354 | 0.638464 | 0.001615 | 0.001412 | 0.001572 |
| mag_q_test.test | RUN | 0.196346 | 0.416596 | 0.469963 | 0.001576 | 0.001629 | 0.001658 |
| mag_sqr_q_test.test | RUN | 0.198126 | 0.417472 | 0.494104 | 0.001440 | 0.001692 | 0.001604 |
| minus_q_test.test | RUN | 0.195432 | 0.414528 | 0.490867 | 0.001582 | 0.001536 | 0.001549 |
| minus_eq_qq_test.test | RUN | 0.195721 | 0.419370 | 0.496736 | 0.001706 | 0.001528 | 0.001532 |
| minus_qq_test.test | RUN | 0.200130 | 0.414690 | 0.512664 | 0.001389 | 0.001515 | 0.001604 |
| mul_eq_qs_test.test | RUN | 0.196826 | 0.393238 | 0.491763 | 0.001516 | 0.001686 | 0.001546 |
| mul_qs_test.test | RUN | 0.195729 | 0.413019 | 0.495708 | 0.001587 | 0.001682 | 0.001578 |
| mul_qv_test.test | RUN | 0.238419 | 0.561943 | 0.602889 | 0.001682 | 0.001719 | 0.001591 |
| mul_qq_test.test | RUN | 0.228223 | 0.585408 | 0.630293 | 0.001558 | 0.001592 | 0.001559 |
| mul_eq_qq_test.test | RUN | 0.229332 | 0.578454 | 0.611458 | 0.001726 | 0.001645 | 0.001582 |
| plus_eq_qq_test.test | RUN | 0.196500 | 0.412023 | 0.489389 | 0.001466 | 0.001465 | 0.001338 |
| plus_qq_test.test | RUN | 0.200235 | 0.424737 | 0.485748 | 0.001602 | 0.001620 | 0.001194 |
| scalar_cast_q_test.test | RUN | 0.201885 | 0.391210 | 0.468584 | 0.001448 | 0.001478 | 0.001652 |
| slerp_test.test | RUN | 0.210309 | 0.785390 | 0.562022 | 0.014679 | 0.012347 | 0.012745 |
| convert_to_test.test | RUN | 0.287097 | 0.722542 | 0.904472 | 0.001768 | 0.001526 | 0.001414 |
| rot_mat_test.test | RUN | 0.441136 | 3.270821 | 2.946819 | 0.035353 | 0.031379 | 0.028164 |
| rot_quat_test.test | RUN | 0.237295 | 0.686741 | 0.599985 | 0.001719 | 0.001727 | 0.001561 |
| rotx_mat_test.test | RUN | 0.258679 | 0.879450 | 0.822688 | 0.001340 | 0.001583 | 0.001630 |
| rotx_quat_test.test | RUN | 0.231060 | 0.567142 | 0.592954 | 0.001578 | 0.001631 | 0.001573 |
| roty_mat_test.test | RUN | 0.259607 | 0.886389 | 0.846969 | 0.001688 | 0.001663 | 0.001693 |
| roty_quat_test.test | RUN | 0.242346 | 0.566081 | 0.578645 | 0.001439 | 0.001672 | 0.001520 |
| rotz_mat_test.test | RUN | 0.257766 | 0.994287 | 0.921865 | 0.001427 | 0.001420 | 0.001584 |
| rotz_quat_test.test | RUN | 0.231822 | 0.568431 | 0.608726 | 0.001330 | 0.001510 | 0.001462 |
| zero_vec_test.test | RUN | 0.199806 | 0.490567 | 0.527715 | 0.001648 | 0.001506 | 0.001536 |
| zero_mat_test.test | RUN | 0.243891 | 0.795239 | 0.711560 | 0.001351 | 0.001365 | 0.001464 |
| zero_quat_test.test | RUN | 0.189937 | 0.404277 | 0.490464 | 0.001468 | 0.001386 | 0.001303 |
| identity_mat_test.test | RUN | 0.226551 | 0.611253 | 0.621329 | 0.001220 | 0.001659 | 0.001489 |
| identity_quat_test.test | RUN | 0.191718 | 0.404591 | 0.489645 | 0.001532 | 0.001643 | 0.001288 |
| col_test.test | RUN | 0.357446 | 1.243091 | 1.395189 | 0.001582 | 0.001682 | 0.001513 |
| col_mat_test.test | RUN | 0.243777 | 0.563643 | 0.664788 | 0.001476 | 0.001687 | 0.001614 |
| neg_col_test.test | RUN | 0.267016 | 0.784518 | 0.848488 | 0.001344 | 0.001664 | 0.001408 |
| neg_row_test.test | RUN | 0.277836 | 0.815397 | 0.834055 | 0.001623 | 0.001611 | 0.001338 |
| del_col_test.test | RUN | 0.275646 | 0.883171 | 0.879828 | 0.001720 | 0.001687 | 0.001614 |
| del_row_test.test | RUN | 0.278755 | 0.865192 | 0.863003 | 0.001728 | 0.001700 | 0.001512 |
| del_row_col_test.test | RUN | 0.383233 | 1.604213 | 1.635943 | 0.001665 | 0.001550 | 0.001708 |
| swap_cols_test.test | RUN | 0.474025 | 2.160728 | 1.991580 | 0.001461 | 0.001660 | 0.001616 |
| swap_rows_test.test | RUN | 0.493296 | 2.229762 | 1.976137 | 0.001396 | 0.001612 | 0.001577 |
| diag_test.test | RUN | 0.245650 | 0.598888 | 0.745814 | 0.001523 | 0.001545 | 0.001537 |
| diag_mat_test.test | RUN | 0.257835 | 0.575532 | 0.663175 | 0.001641 | 0.001589 | 0.001526 |
| row_test.test | RUN | 0.356899 | 1.235451 | 1.349381 | 0.001331 | 0.001413 | 0.001552 |
| row_mat_test.test | RUN | 0.247018 | 0.579711 | 0.646039 | 0.001618 | 0.001667 | 0.001584 |
| transpose_test.test | RUN | 0.285505 | 0.842130 | 0.842748 | 0.001455 | 0.001576 | 0.001130 |
| translation_test.test | RUN | 0.225989 | 0.541037 | 0.654526 | 0.001544 | 0.001495 | 0.001386 |
| translation_mat_test.test | RUN | 0.248731 | 0.564274 | 0.698591 | 0.001578 | 0.001573 | 0.001091 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.085802 | 0.156563 | 0.190435 | — | — | — |
| swizzle2_test2.test | RUN | 0.106042 | 0.234805 | 0.266371 | 0.001413 | 0.001708 | 0.001220 |
| swizzle2_test3.test | RUN | 0.104165 | 0.246399 | 0.265092 | 0.001427 | 0.001450 | 0.001407 |
| swizzle2_test4.test | RUN | 0.103278 | 0.236617 | 0.264291 | 0.001191 | 0.001751 | 0.001220 |
| swizzle2_test.test | RUN | 0.321602 | 0.640235 | 0.804664 | 0.001521 | 0.001460 | 0.001520 |
| swizzle3_test2.test | RUN | 0.116064 | 0.253784 | 0.291458 | 0.001450 | 0.001608 | 0.001464 |
| swizzle3_test3.test | RUN | 0.113203 | 0.252233 | 0.292749 | 0.001088 | 0.001643 | 0.001262 |
| swizzle3_test4.test | RUN | 0.113301 | 0.247463 | 0.285517 | 0.001466 | 0.001479 | 0.001133 |
| swizzle3_test.test | RUN | 0.324271 | 0.653097 | 0.801138 | 0.001411 | 0.001354 | 0.001490 |
| swizzle4_test2.test | RUN | 0.187761 | 0.356000 | 0.442048 | 0.001294 | 0.001679 | 0.001354 |
| swizzle4_test3.test | RUN | 0.187794 | 0.356738 | 0.454231 | 0.001252 | 0.001369 | 0.001273 |
| swizzle4_test4.test | RUN | 0.197747 | 0.365741 | 0.462055 | 0.001484 | 0.001298 | 0.001502 |
| swizzle4_test.test | RUN | 0.323938 | 0.717620 | 0.885139 | 0.001397 | 0.001572 | 0.001468 |
| deduce_scalar_test.test | COMPILE | 0.017996 | 0.037000 | 0.049844 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.128071 | 0.284111 | 0.305512 | 0.001594 | 0.001442 | 0.001387 |
| deduce_scalar_mv_test.test | RUN | 0.150915 | 0.309534 | 0.370407 | 0.001380 | 0.001412 | 0.001363 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014168 | 0.023949 | 0.039806 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.016099 | 0.033238 | 0.046572 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015270 | 0.033875 | 0.044725 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015632 | 0.032309 | 0.044357 | — | — | — |
| interop_test.test | RUN | 0.131432 | 0.388476 | 0.449617 | 0.000530 | 0.000717 | 0.001112 |
| transform_test.test | RUN | 0.305861 | 0.529568 | 0.720551 | 0.001120 | 0.001124 | 0.001069 |
| projection_test.test | RUN | 0.203663 | 0.475356 | 0.501000 | 0.001274 | 0.001242 | 0.001111 |
| scalar_traits_test.test | COMPILE | 0.016211 | 0.034302 | 0.044759 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.965× | 0.943×, 0.987× | 0.952× |
| clang | 0.963× | 0.985×, 0.941× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 9 | 0.000891s | 0.000940s | 0.000873s | byte equality observed |
| access_q_test.test | 10 | 0.000892s | 0.000936s | 0.000895s | byte equality observed |
| access_v_test.test | 10 | 0.000895s | 0.000918s | 0.000874s | byte equality observed |
| assign_test.test | 10 | 0.000888s | 0.000916s | 0.000875s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000908s | 0.000966s | 0.000914s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000909s | 0.000950s | 0.000873s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000883s | 0.000965s | 0.000897s | byte equality observed |
| col_mat_test.test | 10 | 0.000901s | 0.000935s | 0.000892s | byte equality observed |
| col_test.test | 10 | 0.000914s | 0.000940s | 0.000871s | byte equality observed |
| conjugate_test.test | 10 | 0.000902s | 0.000935s | 0.000884s | byte equality observed |
| convert_to_test.test | 10 | 0.000892s | 0.000929s | 0.000884s | byte equality observed |
| cross_test.test | 10 | 0.000892s | 0.000926s | 0.000857s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000904s | 0.000971s | 0.000899s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000903s | 0.000965s | 0.000868s | byte equality observed |
| del_col_test.test | 10 | 0.000900s | 0.000940s | 0.000881s | byte equality observed |
| del_row_col_test.test | 10 | 0.000911s | 0.000971s | 0.000895s | byte equality observed |
| del_row_test.test | 10 | 0.000926s | 0.000961s | 0.000882s | byte equality observed |
| determinant_test.test | 10 | 0.000939s | 0.000956s | 0.000909s | byte equality observed |
| diag_mat_test.test | 10 | 0.000900s | 0.000944s | 0.000873s | byte equality observed |
| diag_test.test | 10 | 0.000886s | 0.000918s | 0.000899s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000903s | 0.000914s | 0.000915s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000888s | 0.000920s | 0.000887s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000899s | 0.000938s | 0.000877s | byte equality observed |
| div_ms_test.test | 10 | 0.000914s | 0.000953s | 0.000894s | byte equality observed |
| div_qs_test.test | 10 | 0.000908s | 0.000955s | 0.000880s | byte equality observed |
| div_vs_test.test | 10 | 0.000897s | 0.000959s | 0.000876s | byte equality observed |
| dot_qq_test.test | 10 | 0.000886s | 0.000949s | 0.000858s | byte equality observed |
| dot_vv_test.test | 10 | 0.000886s | 0.000959s | 0.000891s | byte equality observed |
| eq_mm_test.test | 10 | 0.000910s | 0.000945s | 0.000868s | byte equality observed |
| eq_qq_test.test | 10 | 0.000889s | 0.000936s | 0.000876s | byte equality observed |
| eq_vv_test.test | 10 | 0.000874s | 0.000946s | 0.000850s | byte equality observed |
| identity_mat_test.test | 10 | 0.000893s | 0.000932s | 0.000875s | byte equality observed |
| identity_quat_test.test | 10 | 0.000902s | 0.000964s | 0.000881s | byte equality observed |
| interop_test.test | 10 | 0.000428s | 0.000448s | 0.000876s | byte equality observed |
| inverse_m_test.test | 10 | 0.000957s | 0.000976s | 0.000918s | byte equality observed |
| inverse_q_test.test | 10 | 0.000900s | 0.000955s | 0.000874s | byte equality observed |
| mag_q_test.test | 10 | 0.000891s | 0.000965s | 0.000913s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000904s | 0.000947s | 0.000885s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000909s | 0.000932s | 0.000867s | byte equality observed |
| mag_v_test.test | 10 | 0.000906s | 0.000933s | 0.000875s | byte equality observed |
| mat_index_test.test | 10 | 0.000907s | 0.000929s | 0.000886s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000906s | 0.000935s | 0.000876s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000907s | 0.000926s | 0.000859s | byte equality observed |
| math_test.test | 10 | 0.001370s | 0.001372s | 0.001154s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000907s | 0.000936s | 0.000873s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000922s | 0.000942s | 0.000878s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000912s | 0.000957s | 0.000871s | byte equality observed |
| minus_m_test.test | 10 | 0.000886s | 0.000937s | 0.000875s | byte equality observed |
| minus_mm_test.test | 10 | 0.000903s | 0.000927s | 0.000888s | byte equality observed |
| minus_q_test.test | 10 | 0.000888s | 0.000901s | 0.000883s | byte equality observed |
| minus_qq_test.test | 10 | 0.000901s | 0.000915s | 0.000869s | byte equality observed |
| minus_v_test.test | 10 | 0.000895s | 0.000927s | 0.000888s | byte equality observed |
| minus_vv_test.test | 10 | 0.000912s | 0.000922s | 0.000888s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000900s | 0.000934s | 0.000913s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000899s | 0.000929s | 0.000911s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000901s | 0.000945s | 0.000871s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000891s | 0.000917s | 0.000896s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000895s | 0.000915s | 0.000881s | byte equality observed |
| mul_mm_test.test | 10 | 0.000924s | 0.000937s | 0.000865s | byte equality observed |
| mul_ms_test.test | 10 | 0.000900s | 0.000949s | 0.000863s | byte equality observed |
| mul_mv_test.test | 10 | 0.000914s | 0.000937s | 0.000860s | byte equality observed |
| mul_qq_test.test | 10 | 0.000910s | 0.000925s | 0.000875s | byte equality observed |
| mul_qs_test.test | 10 | 0.000897s | 0.000923s | 0.000876s | byte equality observed |
| mul_qv_test.test | 10 | 0.000911s | 0.000950s | 0.000879s | byte equality observed |
| mul_sm_test.test | 10 | 0.000891s | 0.000944s | 0.000897s | byte equality observed |
| mul_sv_test.test | 10 | 0.000888s | 0.000941s | 0.000858s | byte equality observed |
| mul_vm_test.test | 10 | 0.000883s | 0.000922s | 0.000881s | byte equality observed |
| mul_vs_test.test | 10 | 0.000886s | 0.000920s | 0.000861s | byte equality observed |
| neg_col_test.test | 10 | 0.000916s | 0.000916s | 0.000873s | byte equality observed |
| neg_row_test.test | 10 | 0.000917s | 0.000914s | 0.000866s | byte equality observed |
| normalize_q_test.test | 10 | 0.000909s | 0.000929s | 0.000873s | byte equality observed |
| normalize_v_test.test | 10 | 0.000911s | 0.000923s | 0.000898s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000901s | 0.000930s | 0.000912s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000888s | 0.000906s | 0.000868s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000884s | 0.000924s | 0.000864s | byte equality observed |
| plus_mm_test.test | 10 | 0.000899s | 0.000919s | 0.000878s | byte equality observed |
| plus_qq_test.test | 10 | 0.000913s | 0.000921s | 0.000868s | byte equality observed |
| plus_vv_test.test | 10 | 0.000884s | 0.000921s | 0.000865s | byte equality observed |
| projection_test.test | 10 | 0.000897s | 0.000922s | 0.000867s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000913s | 0.000933s | 0.000874s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000870s | 0.000935s | 0.000884s | byte equality observed |
| rot_mat_test.test | 1 | 0.025680s | 0.021664s | 0.019153s | byte equality observed |
| rot_quat_test.test | 10 | 0.000874s | 0.000961s | 0.000876s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000899s | 0.000945s | 0.000907s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000910s | 0.000982s | 0.000914s | byte equality observed |
| roty_mat_test.test | 10 | 0.000925s | 0.000962s | 0.000921s | byte equality observed |
| roty_quat_test.test | 10 | 0.000930s | 0.000940s | 0.000893s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000929s | 0.000966s | 0.000907s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000926s | 0.000929s | 0.000910s | byte equality observed |
| row_mat_test.test | 10 | 0.000904s | 0.000957s | 0.000869s | byte equality observed |
| row_test.test | 10 | 0.000933s | 0.000931s | 0.000881s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000894s | 0.000927s | 0.000879s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000902s | 0.000919s | 0.000867s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000869s | 0.000915s | 0.000852s | byte equality observed |
| slerp_test.test | 3 | 0.009684s | 0.008493s | 0.008703s | byte equality observed |
| swap_cols_test.test | 10 | 0.000900s | 0.000910s | 0.000855s | byte equality observed |
| swap_rows_test.test | 10 | 0.000900s | 0.000937s | 0.000872s | byte equality observed |
| swizzle2_test.test | 10 | 0.000899s | 0.000922s | 0.000855s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000899s | 0.000949s | 0.000865s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000883s | 0.000924s | 0.000871s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000880s | 0.000931s | 0.000876s | byte equality observed |
| swizzle3_test.test | 10 | 0.000894s | 0.000921s | 0.000875s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000903s | 0.000923s | 0.000889s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000892s | 0.000936s | 0.000877s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000882s | 0.000926s | 0.000874s | byte equality observed |
| swizzle4_test.test | 10 | 0.000918s | 0.000931s | 0.000887s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000909s | 0.000961s | 0.000900s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000919s | 0.000929s | 0.000882s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000905s | 0.000931s | 0.000911s | byte equality observed |
| to_string_test.test | 10 | 0.000931s | 0.000978s | 0.000949s | byte equality observed |
| transform_test.test | 10 | 0.000884s | 0.000930s | 0.000913s | byte equality observed |
| translation_mat_test.test | 10 | 0.000874s | 0.000915s | 0.000915s | byte equality observed |
| translation_test.test | 10 | 0.000906s | 0.000951s | 0.000887s | byte equality observed |
| transpose_test.test | 10 | 0.000909s | 0.000928s | 0.000898s | byte equality observed |
| vec_index_test.test | 10 | 0.000899s | 0.000936s | 0.000908s | byte equality observed |
| vec_register_test.test | 10 | 0.000884s | 0.000925s | 0.000911s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000901s | 0.000949s | 0.000892s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000899s | 0.000933s | 0.000898s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000894s | 0.000909s | 0.000894s | byte equality observed |
| zero_mat_test.test | 10 | 0.000900s | 0.000947s | 0.000900s | byte equality observed |
| zero_quat_test.test | 10 | 0.000901s | 0.000931s | 0.000869s | byte equality observed |
| zero_vec_test.test | 10 | 0.000887s | 0.000952s | 0.000866s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
