# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.279110 | 1.512564 | 1.255584 | 0.001558 | 0.001501 | 0.001273 |
| function_test_no_rtti.test | RUN | 0.276032 | 1.512960 | 1.257052 | 0.001410 | 0.001429 | 0.001436 |
| function_n_test.test | RUN | 0.265532 | 1.236215 | 1.045119 | 0.001522 | 0.001890 | 0.001576 |
| allocator_test.test | RUN | 0.210590 | 0.687223 | 0.685047 | 0.001834 | 0.001624 | 0.001483 |
| stateless_test.test | RUN | 0.152191 | 0.367022 | 0.441413 | 0.001464 | 0.001355 | 0.001452 |
| lambda_test.test | RUN | 0.329070 | 0.912226 | 0.939991 | 0.001479 | 0.001450 | 0.001512 |
| function_test_fail1.test | COMPILE_FAIL | 0.112580 | 0.251987 | 0.294618 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.116014 | 0.245510 | 0.296946 | — | — | — |
| function_30.test | COMPILE | 0.117119 | 0.251762 | 0.309067 | — | — | — |
| function_30_repeat.test | COMPILE | 0.120585 | 0.261911 | 0.313100 | — | — | — |
| function_arith_cxx98.test | RUN | 0.156785 | 0.442290 | 0.474090 | 0.001708 | 0.001425 | 0.001497 |
| function_arith_portable.test | RUN | 0.155657 | 0.414582 | 0.451420 | 0.001561 | 0.001378 | 0.001556 |
| sum_avg_cxx98.test | RUN | 0.150858 | 0.359472 | 0.417614 | 0.001459 | 0.001333 | 0.001366 |
| sum_avg_portable.test | RUN | 0.153144 | 0.334556 | 0.410024 | 0.001430 | 0.001530 | 0.001343 |
| mem_fun_cxx98.test | RUN | 0.172653 | 0.517307 | 0.537590 | 0.001399 | 0.001345 | 0.001762 |
| mem_fun_portable.test | RUN | 0.170438 | 0.462569 | 0.510992 | 0.001366 | 0.001325 | 0.001265 |
| std_bind_cxx98.test | RUN | 0.160972 | 0.430003 | 0.466095 | 0.001500 | 0.001636 | 0.001584 |
| std_bind_portable.test | RUN | 0.161825 | 0.405523 | 0.437782 | 0.001684 | 0.001476 | 0.001532 |
| function_ref_cxx98.test | RUN | 0.151741 | 0.351898 | 0.432646 | 0.001300 | 0.001658 | 0.001330 |
| function_ref_portable.test | RUN | 0.149716 | 0.320027 | 0.411252 | 0.001493 | 0.001479 | 0.001318 |
| contains_test.test | RUN | 0.193671 | 0.702228 | 0.661760 | 0.001482 | 0.001516 | 0.001399 |
| contains2_test.test | RUN | 0.172712 | 0.511432 | 0.513376 | 0.001327 | 0.001642 | 0.001241 |
| nothrow_swap.test | RUN | 0.163520 | 0.477904 | 0.507220 | 0.001798 | 0.001373 | 0.001355 |
| rvalues_test.test | RUN | 0.188319 | 0.577441 | 0.581031 | 0.001633 | 0.001694 | 0.001342 |
| function_typeof_test.test | COMPILE | 0.123378 | 0.256450 | 0.304639 | — | — | — |
| result_arg_types_test.test | RUN | 0.169840 | 0.398543 | 0.513369 | 0.001596 | 0.001578 | 0.001368 |
| result_arg_n_types_test.test | RUN | 0.190656 | 0.432474 | 0.610471 | 0.001124 | 0.001674 | 0.001578 |
| test_bad_function_call_shared.test | RUN | 0.155082 | 0.369985 | 0.425725 | 0.001740 | 0.001747 | 0.001719 |
| test_bad_function_call_static.test | RUN | 0.158136 | 0.365075 | 0.431171 | 0.001256 | 0.001619 | 0.001381 |
| mixed_cxxstd_shared.test | RUN | 0.171272 | 0.440159 | 0.492916 | 0.001500 | 0.001391 | 0.001810 |
| mixed_cxxstd_static.test | RUN | 0.159183 | 0.437555 | 0.480830 | 0.001594 | 0.001413 | 0.001484 |
| mixed_cxxstd_shared_0x.test | RUN | 0.163674 | 0.447856 | 0.493228 | 0.001380 | 0.001776 | 0.001774 |
| mixed_cxxstd_static_0x.test | RUN | 0.161860 | 0.433272 | 0.474466 | 0.001529 | 0.001404 | 0.001613 |
| mixed_cxxstd_shared_14.test | RUN | 0.167831 | 0.432435 | 0.492752 | 0.001966 | 0.001473 | 0.001500 |
| mixed_cxxstd_static_14.test | RUN | 0.159729 | 0.437262 | 0.477646 | 0.001464 | 0.001543 | 0.001614 |
| return_function_shared.test | RUN | 0.167900 | 0.436341 | 0.469933 | 0.001613 | 0.001593 | 0.001530 |
| return_function_static.test | RUN | 0.156122 | 0.439961 | 0.476612 | 0.001570 | 0.001402 | 0.001368 |
| return_function_shared_0x.test | RUN | 0.156424 | 0.440603 | 0.451151 | 0.001526 | 0.001838 | 0.001670 |
| return_function_static_0x.test | RUN | 0.159706 | 0.438923 | 0.487848 | 0.001454 | 0.001479 | 0.001405 |
| return_function_shared_14.test | RUN | 0.163353 | 0.434657 | 0.475805 | 0.001444 | 0.001514 | 0.001632 |
| return_function_static_14.test | RUN | 0.166376 | 0.445314 | 0.467556 | 0.001461 | 0.001745 | 0.001677 |
| quick.test | RUN | 0.162076 | 0.453031 | 0.464085 | 0.001433 | 0.001616 | 0.001496 |
| issue_42.test | COMPILE | 0.123353 | 0.279866 | 0.323627 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.212730 | 0.618331 | 0.691425 | 0.001300 | 0.001400 | 0.001450 |
| contains_test_no_rtti.test | RUN | 0.191412 | 0.690948 | 0.665460 | 0.001490 | 0.001526 | 0.001363 |
| contains2_test_no_rtti.test | RUN | 0.169006 | 0.512373 | 0.522909 | 0.001391 | 0.001539 | 0.001239 |
| contains3_test.test | RUN | 0.160908 | 0.392818 | 0.451267 | 0.001345 | 0.001772 | 0.001230 |
| contains3_test_no_rtti.test | RUN | 0.110685 | 0.328516 | 0.325094 | 0.001206 | 0.001078 | 0.001128 |
| issue_53.test | COMPILE | 0.099044 | 0.208048 | 0.226294 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.982×, 1.007× | 0.999× |
| clang | 0.984× | 0.976×, 0.992× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000891s | 0.000903s | 0.000868s | byte equality observed |
| contains2_test.test | 10 | 0.000883s | 0.000884s | 0.000883s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000881s | 0.000893s | 0.000891s | byte equality observed |
| contains3_test.test | 10 | 0.000877s | 0.000866s | 0.000877s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000871s | 0.000878s | 0.000862s | byte equality observed |
| contains_test.test | 10 | 0.000868s | 0.000891s | 0.000864s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000904s | 0.000897s | 0.000870s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000882s | 0.000900s | 0.000897s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000895s | 0.000893s | 0.000894s | byte equality observed |
| function_arith_portable.test | 10 | 0.000882s | 0.000921s | 0.000910s | byte equality observed |
| function_n_test.test | 10 | 0.000894s | 0.000899s | 0.000893s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000859s | 0.000876s | 0.000866s | byte equality observed |
| function_ref_portable.test | 10 | 0.000877s | 0.000863s | 0.000862s | byte equality observed |
| function_test.test | 10 | 0.000919s | 0.000927s | 0.000933s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000930s | 0.000910s | 0.000914s | byte equality observed |
| lambda_test.test | 10 | 0.000902s | 0.000900s | 0.000862s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000880s | 0.000898s | 0.000872s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000886s | 0.000878s | 0.000866s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000952s | 0.000929s | 0.000955s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000946s | 0.000927s | 0.000936s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000937s | 0.000937s | 0.000948s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000877s | 0.000883s | 0.000876s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000879s | 0.000884s | 0.000883s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000879s | 0.000880s | 0.000901s | byte equality observed |
| nothrow_swap.test | 10 | 0.000882s | 0.000888s | 0.000858s | byte equality observed |
| quick.test | 10 | 0.000887s | 0.000864s | 0.000896s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000890s | 0.000855s | 0.000867s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000864s | 0.000874s | 0.000876s | byte equality observed |
| return_function_shared.test | 10 | 0.000951s | 0.000928s | 0.000938s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000953s | 0.000950s | 0.000943s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000950s | 0.000941s | 0.000930s | byte equality observed |
| return_function_static.test | 10 | 0.000872s | 0.000867s | 0.000884s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000894s | 0.000879s | 0.000865s | byte equality observed |
| return_function_static_14.test | 10 | 0.000889s | 0.000867s | 0.000858s | byte equality observed |
| rvalues_test.test | 10 | 0.000899s | 0.000895s | 0.000856s | byte equality observed |
| stateless_test.test | 10 | 0.000887s | 0.000872s | 0.000861s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000876s | 0.000858s | 0.000870s | byte equality observed |
| std_bind_portable.test | 10 | 0.000868s | 0.000858s | 0.000898s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000879s | 0.000847s | 0.000837s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000872s | 0.000871s | 0.000865s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000976s | 0.000932s | 0.000948s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000925s | 0.000876s | 0.000900s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
