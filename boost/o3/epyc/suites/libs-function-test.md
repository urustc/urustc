# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.235220 | 1.173616 | 0.988248 | 0.001383 | 0.001714 | 0.001266 |
| function_test_no_rtti.test | RUN | 0.229509 | 1.182038 | 0.978775 | 0.001519 | 0.001305 | 0.001437 |
| function_n_test.test | RUN | 0.219327 | 0.960075 | 0.813667 | 0.001513 | 0.001713 | 0.001582 |
| allocator_test.test | RUN | 0.169984 | 0.546390 | 0.554212 | 0.001756 | 0.001648 | 0.001643 |
| stateless_test.test | RUN | 0.130703 | 0.307929 | 0.346541 | 0.001601 | 0.001518 | 0.001740 |
| lambda_test.test | RUN | 0.279280 | 0.723249 | 0.766566 | 0.001742 | 0.001528 | 0.001386 |
| function_test_fail1.test | COMPILE_FAIL | 0.098514 | 0.195042 | 0.225856 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.106298 | 0.200670 | 0.237321 | — | — | — |
| function_30.test | COMPILE | 0.104255 | 0.211905 | 0.243338 | — | — | — |
| function_30_repeat.test | COMPILE | 0.104257 | 0.209973 | 0.250037 | — | — | — |
| function_arith_cxx98.test | RUN | 0.141669 | 0.371382 | 0.386922 | 0.001748 | 0.001419 | 0.001462 |
| function_arith_portable.test | RUN | 0.137172 | 0.340716 | 0.374788 | 0.001248 | 0.001483 | 0.001536 |
| sum_avg_cxx98.test | RUN | 0.135095 | 0.304990 | 0.351776 | 0.001485 | 0.001542 | 0.001583 |
| sum_avg_portable.test | RUN | 0.135722 | 0.326892 | 0.344910 | 0.001714 | 0.001709 | 0.001610 |
| mem_fun_cxx98.test | RUN | 0.147805 | 0.488176 | 0.429176 | 0.001630 | 0.001229 | 0.001537 |
| mem_fun_portable.test | RUN | 0.146197 | 0.440536 | 0.418607 | 0.001292 | 0.001381 | 0.001474 |
| std_bind_cxx98.test | RUN | 0.140132 | 0.361880 | 0.386861 | 0.001540 | 0.001336 | 0.001400 |
| std_bind_portable.test | RUN | 0.138086 | 0.325577 | 0.359399 | 0.001672 | 0.001763 | 0.001554 |
| function_ref_cxx98.test | RUN | 0.131599 | 0.332004 | 0.355630 | 0.001616 | 0.001266 | 0.001754 |
| function_ref_portable.test | RUN | 0.130087 | 0.308605 | 0.319133 | 0.001751 | 0.001551 | 0.001555 |
| contains_test.test | RUN | 0.161673 | 0.597380 | 0.529399 | 0.001495 | 0.001547 | 0.001704 |
| contains2_test.test | RUN | 0.159795 | 0.411035 | 0.404767 | 0.001796 | 0.001523 | 0.001608 |
| nothrow_swap.test | RUN | 0.141811 | 0.374992 | 0.390412 | 0.001674 | 0.001486 | 0.001703 |
| rvalues_test.test | RUN | 0.155335 | 0.450013 | 0.457906 | 0.001681 | 0.001455 | 0.001670 |
| function_typeof_test.test | COMPILE | 0.104481 | 0.207355 | 0.251218 | — | — | — |
| result_arg_types_test.test | RUN | 0.146209 | 0.321135 | 0.450141 | 0.001685 | 0.001604 | 0.001586 |
| result_arg_n_types_test.test | RUN | 0.162881 | 0.350132 | 0.552410 | 0.001679 | 0.001506 | 0.001683 |
| test_bad_function_call_shared.test | RUN | 0.137111 | 0.290883 | 0.412759 | 0.001650 | 0.001782 | 0.001803 |
| test_bad_function_call_static.test | RUN | 0.133959 | 0.291333 | 0.338170 | 0.001403 | 0.001555 | 0.001359 |
| mixed_cxxstd_shared.test | RUN | 0.147974 | 0.348843 | 0.416510 | 0.001568 | 0.001629 | 0.001480 |
| mixed_cxxstd_static.test | RUN | 0.139227 | 0.345669 | 0.406575 | 0.001632 | 0.001382 | 0.001588 |
| mixed_cxxstd_shared_0x.test | RUN | 0.139467 | 0.352106 | 0.409782 | 0.001863 | 0.001818 | 0.001585 |
| mixed_cxxstd_static_0x.test | RUN | 0.140983 | 0.337574 | 0.401355 | 0.001674 | 0.001686 | 0.001582 |
| mixed_cxxstd_shared_14.test | RUN | 0.144877 | 0.351514 | 0.394710 | 0.001665 | 0.001862 | 0.001810 |
| mixed_cxxstd_static_14.test | RUN | 0.144269 | 0.354945 | 0.398495 | 0.001600 | 0.001694 | 0.001749 |
| return_function_shared.test | RUN | 0.134033 | 0.351394 | 0.381950 | 0.001961 | 0.001661 | 0.001815 |
| return_function_static.test | RUN | 0.131695 | 0.356266 | 0.382034 | 0.001539 | 0.001494 | 0.001387 |
| return_function_shared_0x.test | RUN | 0.141618 | 0.356171 | 0.403405 | 0.001591 | 0.001856 | 0.001576 |
| return_function_static_0x.test | RUN | 0.138505 | 0.355842 | 0.394487 | 0.001706 | 0.001514 | 0.001706 |
| return_function_shared_14.test | RUN | 0.139525 | 0.361868 | 0.371514 | 0.001916 | 0.001828 | 0.001814 |
| return_function_static_14.test | RUN | 0.137289 | 0.350331 | 0.406812 | 0.001472 | 0.001627 | 0.001673 |
| quick.test | RUN | 0.136938 | 0.366065 | 0.369930 | 0.001701 | 0.001418 | 0.001420 |
| issue_42.test | COMPILE | 0.112774 | 0.235621 | 0.258575 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.176028 | 0.480614 | 0.585907 | 0.001499 | 0.001523 | 0.001588 |
| contains_test_no_rtti.test | RUN | 0.165148 | 0.553059 | 0.552199 | 0.001233 | 0.001228 | 0.001280 |
| contains2_test_no_rtti.test | RUN | 0.147157 | 0.397618 | 0.425002 | 0.001266 | 0.001558 | 0.001162 |
| contains3_test.test | RUN | 0.145258 | 0.308709 | 0.378198 | 0.001362 | 0.001343 | 0.001361 |
| contains3_test_no_rtti.test | RUN | 0.110428 | 0.265293 | 0.251356 | 0.001355 | 0.001271 | 0.001199 |
| issue_53.test | COMPILE | 0.101386 | 0.184825 | 0.192193 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.028×† | 1.030×, 1.027× | 1.071× |
| clang | 0.980× | 0.963×, 0.997× | 0.987× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000902s | 0.000955s | 0.000866s | byte equality observed |
| contains2_test.test | 10 | 0.000910s | 0.000958s | 0.000868s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000945s | 0.000961s | 0.000880s | byte equality observed |
| contains3_test.test | 10 | 0.000905s | 0.000940s | 0.000879s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000925s | 0.000972s | 0.000886s | byte equality observed |
| contains_test.test | 10 | 0.000900s | 0.000959s | 0.000880s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000933s | 0.000937s | 0.000862s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000909s | 0.000941s | 0.000879s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000941s | 0.000974s | 0.000891s | byte equality observed |
| function_arith_portable.test | 10 | 0.000928s | 0.000978s | 0.000865s | byte equality observed |
| function_n_test.test | 10 | 0.000920s | 0.000948s | 0.000860s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000869s | 0.000917s | 0.000872s | byte equality observed |
| function_ref_portable.test | 10 | 0.000886s | 0.000927s | 0.000856s | byte equality observed |
| function_test.test | 10 | 0.000954s | 0.000988s | 0.000914s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000951s | 0.001012s | 0.000932s | byte equality observed |
| lambda_test.test | 10 | 0.000911s | 0.000981s | 0.000875s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000911s | 0.000936s | 0.000875s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000903s | 0.000952s | 0.000866s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000981s | 0.001036s | 0.000983s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000994s | 0.001026s | 0.000971s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000988s | 0.001045s | 0.000969s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000886s | 0.000919s | 0.000880s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000904s | 0.000931s | 0.000863s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000898s | 0.000929s | 0.000878s | byte equality observed |
| nothrow_swap.test | 10 | 0.000907s | 0.000969s | 0.000880s | byte equality observed |
| quick.test | 10 | 0.000908s | 0.000970s | 0.000876s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000901s | 0.000936s | 0.000862s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000882s | 0.000948s | 0.000870s | byte equality observed |
| return_function_shared.test | 10 | 0.000970s | 0.001083s | 0.000943s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000977s | 0.001057s | 0.000959s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000968s | 0.001027s | 0.000963s | byte equality observed |
| return_function_static.test | 10 | 0.000888s | 0.000952s | 0.000883s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000927s | 0.000957s | 0.000882s | byte equality observed |
| return_function_static_14.test | 10 | 0.000910s | 0.000974s | 0.000885s | byte equality observed |
| rvalues_test.test | 10 | 0.000911s | 0.000969s | 0.000875s | byte equality observed |
| stateless_test.test | 10 | 0.000900s | 0.000958s | 0.000891s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000885s | 0.000928s | 0.000834s | byte equality observed |
| std_bind_portable.test | 10 | 0.000889s | 0.000933s | 0.000852s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000863s | 0.000946s | 0.000841s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000875s | 0.000911s | 0.000863s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001005s | 0.001051s | 0.000981s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000924s | 0.000971s | 0.000883s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
