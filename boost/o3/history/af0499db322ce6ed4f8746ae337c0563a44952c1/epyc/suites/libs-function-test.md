# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.193442 | 1.133347 | 0.977562 | 0.001080 | 0.001493 | 0.001454 |
| function_test_no_rtti.test | RUN | 0.192429 | 1.115865 | 0.976508 | 0.001187 | 0.001366 | 0.001286 |
| function_n_test.test | RUN | 0.184692 | 0.929541 | 0.790740 | 0.001365 | 0.001604 | 0.001579 |
| allocator_test.test | RUN | 0.151704 | 0.523100 | 0.533188 | 0.001526 | 0.001566 | 0.001529 |
| stateless_test.test | RUN | 0.117688 | 0.282397 | 0.372645 | 0.001262 | 0.001435 | 0.001442 |
| lambda_test.test | RUN | 0.252801 | 0.685259 | 0.753143 | 0.001551 | 0.001495 | 0.001405 |
| function_test_fail1.test | COMPILE_FAIL | 0.090498 | 0.193713 | 0.231597 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.090868 | 0.194124 | 0.231604 | — | — | — |
| function_30.test | COMPILE | 0.094760 | 0.200021 | 0.247812 | — | — | — |
| function_30_repeat.test | COMPILE | 0.094100 | 0.210774 | 0.246563 | — | — | — |
| function_arith_cxx98.test | RUN | 0.129210 | 0.345804 | 0.371612 | 0.001552 | 0.001320 | 0.001500 |
| function_arith_portable.test | RUN | 0.126337 | 0.325880 | 0.347063 | 0.001531 | 0.001190 | 0.001596 |
| sum_avg_cxx98.test | RUN | 0.121144 | 0.283368 | 0.333595 | 0.001154 | 0.001555 | 0.001401 |
| sum_avg_portable.test | RUN | 0.122386 | 0.260880 | 0.311564 | 0.001472 | 0.001525 | 0.001475 |
| mem_fun_cxx98.test | RUN | 0.133125 | 0.405831 | 0.429562 | 0.001530 | 0.001384 | 0.001405 |
| mem_fun_portable.test | RUN | 0.128616 | 0.363485 | 0.405421 | 0.001262 | 0.001536 | 0.001502 |
| std_bind_cxx98.test | RUN | 0.124329 | 0.343904 | 0.367713 | 0.001364 | 0.001242 | 0.001345 |
| std_bind_portable.test | RUN | 0.122649 | 0.302648 | 0.343010 | 0.001450 | 0.001545 | 0.001453 |
| function_ref_cxx98.test | RUN | 0.119046 | 0.280514 | 0.341022 | 0.001410 | 0.001428 | 0.001214 |
| function_ref_portable.test | RUN | 0.115227 | 0.250024 | 0.322644 | 0.001382 | 0.001314 | 0.001335 |
| contains_test.test | RUN | 0.155442 | 0.522125 | 0.522278 | 0.001375 | 0.002757 | 0.001207 |
| contains2_test.test | RUN | 0.148596 | 0.381157 | 0.412820 | 0.001515 | 0.001519 | 0.001490 |
| nothrow_swap.test | RUN | 0.134513 | 0.377219 | 0.380544 | 0.001398 | 0.001600 | 0.001343 |
| rvalues_test.test | RUN | 0.147911 | 0.444748 | 0.439109 | 0.001520 | 0.001377 | 0.001389 |
| function_typeof_test.test | COMPILE | 0.098029 | 0.196792 | 0.243955 | — | — | — |
| result_arg_types_test.test | RUN | 0.136030 | 0.303142 | 0.408174 | 0.001273 | 0.001356 | 0.001266 |
| result_arg_n_types_test.test | RUN | 0.142892 | 0.339595 | 0.476560 | 0.001373 | 0.001604 | 0.001501 |
| test_bad_function_call_shared.test | RUN | 0.114069 | 0.282111 | 0.345688 | 0.001294 | 0.001770 | 0.001400 |
| test_bad_function_call_static.test | RUN | 0.120068 | 0.278843 | 0.338553 | 0.001179 | 0.001441 | 0.001259 |
| mixed_cxxstd_shared.test | RUN | 0.126354 | 0.303893 | 0.408559 | 0.001527 | 0.002824 | 0.001366 |
| mixed_cxxstd_static.test | RUN | 0.166856 | 0.260914 | 0.392905 | 0.001468 | 0.003738 | 0.001398 |
| mixed_cxxstd_shared_0x.test | RUN | 0.164459 | 0.399452 | 0.385629 | 0.001897 | 0.001422 | 0.001676 |
| mixed_cxxstd_static_0x.test | RUN | 0.129591 | 0.342148 | 0.385324 | 0.001430 | 0.001588 | 0.001424 |
| mixed_cxxstd_shared_14.test | RUN | 0.125051 | 0.344742 | 0.374907 | 0.001578 | 0.001686 | 0.001286 |
| mixed_cxxstd_static_14.test | RUN | 0.126401 | 0.340695 | 0.383525 | 0.001542 | 0.001672 | 0.001464 |
| return_function_shared.test | RUN | 0.123515 | 0.351057 | 0.371272 | 0.001538 | 0.001792 | 0.001602 |
| return_function_static.test | RUN | 0.123066 | 0.344088 | 0.379793 | 0.001486 | 0.001470 | 0.001492 |
| return_function_shared_0x.test | RUN | 0.123387 | 0.351806 | 0.353411 | 0.002862 | 0.001638 | 0.001654 |
| return_function_static_0x.test | RUN | 0.158210 | 0.341944 | 0.380054 | 0.001475 | 0.001545 | 0.001282 |
| return_function_shared_14.test | RUN | 0.157753 | 0.343864 | 0.370429 | 0.001523 | 0.001772 | 0.001433 |
| return_function_static_14.test | RUN | 0.122909 | 0.341457 | 0.369542 | 0.001361 | 0.001566 | 0.001521 |
| quick.test | RUN | 0.128952 | 0.337010 | 0.361226 | 0.001451 | 0.001424 | 0.001520 |
| issue_42.test | COMPILE | 0.100017 | 0.226604 | 0.261686 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.156538 | 0.462576 | 0.553213 | 0.001376 | 0.001537 | 0.001088 |
| contains_test_no_rtti.test | RUN | 0.144402 | 0.540980 | 0.520588 | 0.001105 | 0.001215 | 0.001198 |
| contains2_test_no_rtti.test | RUN | 0.130633 | 0.385475 | 0.407826 | 0.001211 | 0.001271 | 0.001376 |
| contains3_test.test | RUN | 0.128130 | 0.316225 | 0.357801 | 0.001135 | 0.001331 | 0.001377 |
| contains3_test_no_rtti.test | RUN | 0.095647 | 0.250272 | 0.232135 | 0.001080 | 0.001090 | 0.001077 |
| issue_53.test | COMPILE | 0.087531 | 0.167418 | 0.176530 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.999×, 0.998× | 1.022× |
| clang | 0.983×† | 0.954×, 1.011× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000871s | 0.000876s | 0.000871s | byte equality observed |
| contains2_test.test | 10 | 0.000873s | 0.000870s | 0.000868s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000854s | 0.000888s | 0.000874s | byte equality observed |
| contains3_test.test | 10 | 0.000862s | 0.000872s | 0.000873s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000884s | 0.000888s | 0.000893s | byte equality observed |
| contains_test.test | 10 | 0.000880s | 0.000866s | 0.000883s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000909s | 0.000862s | 0.000871s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000861s | 0.000854s | 0.000878s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000878s | 0.000869s | 0.000879s | byte equality observed |
| function_arith_portable.test | 10 | 0.000901s | 0.000882s | 0.000878s | byte equality observed |
| function_n_test.test | 10 | 0.000892s | 0.000874s | 0.000876s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000861s | 0.000855s | 0.000846s | byte equality observed |
| function_ref_portable.test | 10 | 0.000858s | 0.000847s | 0.000862s | byte equality observed |
| function_test.test | 10 | 0.000919s | 0.000918s | 0.000907s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000932s | 0.000902s | 0.000907s | byte equality observed |
| lambda_test.test | 10 | 0.000880s | 0.000867s | 0.000871s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000891s | 0.000861s | 0.000863s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000903s | 0.000850s | 0.000875s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000951s | 0.000940s | 0.000979s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000971s | 0.000944s | 0.000970s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000953s | 0.000947s | 0.000957s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000855s | 0.000865s | 0.000881s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000868s | 0.000857s | 0.000878s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000853s | 0.000871s | 0.000878s | byte equality observed |
| nothrow_swap.test | 10 | 0.000874s | 0.000882s | 0.000886s | byte equality observed |
| quick.test | 10 | 0.000873s | 0.000879s | 0.000848s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000868s | 0.000846s | 0.000866s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000872s | 0.000858s | 0.000878s | byte equality observed |
| return_function_shared.test | 10 | 0.000947s | 0.000941s | 0.000975s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000932s | 0.000958s | 0.000951s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000956s | 0.000963s | 0.000952s | byte equality observed |
| return_function_static.test | 10 | 0.000880s | 0.000900s | 0.000868s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000868s | 0.000862s | 0.000892s | byte equality observed |
| return_function_static_14.test | 10 | 0.000885s | 0.000868s | 0.000862s | byte equality observed |
| rvalues_test.test | 10 | 0.000878s | 0.000861s | 0.000874s | byte equality observed |
| stateless_test.test | 10 | 0.000852s | 0.000899s | 0.000878s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000857s | 0.000846s | 0.000860s | byte equality observed |
| std_bind_portable.test | 10 | 0.000860s | 0.000845s | 0.000840s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000847s | 0.000843s | 0.000850s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000842s | 0.000853s | 0.000860s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000972s | 0.000956s | 0.000990s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000881s | 0.000867s | 0.000878s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
