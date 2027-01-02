# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.227291 | 1.350128 | 0.973384 | 0.001460 | 0.001665 | 0.001544 |
| function_test_no_rtti.test | RUN | 0.224259 | 1.310490 | 0.979642 | 0.001339 | 0.001876 | 0.001360 |
| function_n_test.test | RUN | 0.209632 | 1.095133 | 0.829655 | 0.001404 | 0.001778 | 0.001442 |
| allocator_test.test | RUN | 0.165037 | 0.609895 | 0.556846 | 0.001598 | 0.002099 | 0.001614 |
| stateless_test.test | RUN | 0.129459 | 0.346323 | 0.347732 | 0.001500 | 0.001606 | 0.001542 |
| lambda_test.test | RUN | 0.275948 | 0.797515 | 0.743115 | 0.001580 | 0.001477 | 0.001512 |
| function_test_fail1.test | COMPILE_FAIL | 0.098849 | 0.219525 | 0.219365 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.099656 | 0.224321 | 0.233017 | — | — | — |
| function_30.test | COMPILE | 0.104040 | 0.231421 | 0.236075 | — | — | — |
| function_30_repeat.test | COMPILE | 0.103617 | 0.228310 | 0.247299 | — | — | — |
| function_arith_cxx98.test | RUN | 0.137989 | 0.410729 | 0.369825 | 0.001590 | 0.001447 | 0.001617 |
| function_arith_portable.test | RUN | 0.133478 | 0.377232 | 0.348081 | 0.001261 | 0.001236 | 0.001220 |
| sum_avg_cxx98.test | RUN | 0.134569 | 0.335013 | 0.321519 | 0.001486 | 0.001733 | 0.001639 |
| sum_avg_portable.test | RUN | 0.132532 | 0.306085 | 0.322472 | 0.001668 | 0.001719 | 0.001555 |
| mem_fun_cxx98.test | RUN | 0.145853 | 0.476178 | 0.418163 | 0.001681 | 0.001433 | 0.001898 |
| mem_fun_portable.test | RUN | 0.141860 | 0.427630 | 0.407917 | 0.001354 | 0.001724 | 0.001398 |
| std_bind_cxx98.test | RUN | 0.136164 | 0.398572 | 0.370559 | 0.001338 | 0.001578 | 0.001513 |
| std_bind_portable.test | RUN | 0.137578 | 0.366894 | 0.345976 | 0.001692 | 0.001988 | 0.001666 |
| function_ref_cxx98.test | RUN | 0.127483 | 0.333485 | 0.348122 | 0.001605 | 0.001665 | 0.001564 |
| function_ref_portable.test | RUN | 0.124620 | 0.307537 | 0.343130 | 0.001628 | 0.001384 | 0.001551 |
| contains_test.test | RUN | 0.158932 | 0.627263 | 0.506330 | 0.001404 | 0.001734 | 0.001640 |
| contains2_test.test | RUN | 0.146676 | 0.466028 | 0.415097 | 0.001647 | 0.001768 | 0.001618 |
| nothrow_swap.test | RUN | 0.138205 | 0.425598 | 0.388158 | 0.001539 | 0.001646 | 0.001626 |
| rvalues_test.test | RUN | 0.152747 | 0.518654 | 0.446750 | 0.001756 | 0.001780 | 0.001716 |
| function_typeof_test.test | COMPILE | 0.102585 | 0.232840 | 0.234171 | — | — | — |
| result_arg_types_test.test | RUN | 0.145655 | 0.359508 | 0.420371 | 0.001552 | 0.001925 | 0.001479 |
| result_arg_n_types_test.test | RUN | 0.160623 | 0.394221 | 0.509694 | 0.001440 | 0.001728 | 0.001545 |
| test_bad_function_call_shared.test | RUN | 0.130178 | 0.324840 | 0.357422 | 0.001911 | 0.001913 | 0.001547 |
| test_bad_function_call_static.test | RUN | 0.134596 | 0.333045 | 0.361241 | 0.001417 | 0.001720 | 0.001634 |
| mixed_cxxstd_shared.test | RUN | 0.133521 | 0.407613 | 0.368130 | 0.001786 | 0.001522 | 0.001450 |
| mixed_cxxstd_static.test | RUN | 0.140472 | 0.396613 | 0.388410 | 0.001651 | 0.001611 | 0.001416 |
| mixed_cxxstd_shared_0x.test | RUN | 0.138768 | 0.402691 | 0.395761 | 0.001654 | 0.001950 | 0.001799 |
| mixed_cxxstd_static_0x.test | RUN | 0.135397 | 0.391178 | 0.385752 | 0.001446 | 0.001758 | 0.001581 |
| mixed_cxxstd_shared_14.test | RUN | 0.142979 | 0.387560 | 0.383366 | 0.001994 | 0.001647 | 0.001694 |
| mixed_cxxstd_static_14.test | RUN | 0.139891 | 0.400375 | 0.385200 | 0.001680 | 0.002153 | 0.001601 |
| return_function_shared.test | RUN | 0.136563 | 0.402585 | 0.384892 | 0.001502 | 0.001805 | 0.001584 |
| return_function_static.test | RUN | 0.137553 | 0.399634 | 0.384886 | 0.001524 | 0.001587 | 0.001330 |
| return_function_shared_0x.test | RUN | 0.137831 | 0.400480 | 0.360295 | 0.001761 | 0.001879 | 0.001568 |
| return_function_static_0x.test | RUN | 0.141354 | 0.405081 | 0.384826 | 0.001560 | 0.001837 | 0.001568 |
| return_function_shared_14.test | RUN | 0.142014 | 0.413978 | 0.380923 | 0.001786 | 0.001868 | 0.001574 |
| return_function_static_14.test | RUN | 0.133509 | 0.397746 | 0.377818 | 0.001465 | 0.001950 | 0.002118 |
| quick.test | RUN | 0.137937 | 0.404876 | 0.380668 | 0.001506 | 0.001780 | 0.001615 |
| issue_42.test | COMPILE | 0.112741 | 0.259953 | 0.267370 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.182074 | 0.548839 | 0.553764 | 0.001610 | 0.001742 | 0.001271 |
| contains_test_no_rtti.test | RUN | 0.160054 | 0.618739 | 0.536913 | 0.001452 | 0.001598 | 0.001256 |
| contains2_test_no_rtti.test | RUN | 0.147763 | 0.467329 | 0.426060 | 0.001420 | 0.001471 | 0.001246 |
| contains3_test.test | RUN | 0.139056 | 0.348033 | 0.366671 | 0.001286 | 0.001802 | 0.001148 |
| contains3_test_no_rtti.test | RUN | 0.096698 | 0.286638 | 0.250902 | 0.001273 | 0.001428 | 0.001041 |
| issue_53.test | COMPILE | 0.083166 | 0.206587 | 0.173618 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.027×† | 1.055×, 1.000× | 0.977× |
| clang | 1.037× | 1.058×, 1.016× | 1.033× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000927s | 0.000878s | 0.000915s | byte equality observed |
| contains2_test.test | 10 | 0.000917s | 0.000881s | 0.000933s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000931s | 0.000884s | 0.000926s | byte equality observed |
| contains3_test.test | 10 | 0.000908s | 0.000865s | 0.000927s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000893s | 0.000865s | 0.000943s | byte equality observed |
| contains_test.test | 10 | 0.000896s | 0.000893s | 0.000955s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000907s | 0.000883s | 0.000925s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000894s | 0.000906s | 0.000934s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000919s | 0.000927s | 0.000951s | byte equality observed |
| function_arith_portable.test | 10 | 0.000913s | 0.000907s | 0.000932s | byte equality observed |
| function_n_test.test | 10 | 0.000890s | 0.000911s | 0.000955s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000874s | 0.000889s | 0.000918s | byte equality observed |
| function_ref_portable.test | 10 | 0.000866s | 0.000866s | 0.000938s | byte equality observed |
| function_test.test | 10 | 0.000958s | 0.000961s | 0.001003s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000949s | 0.000944s | 0.001017s | byte equality observed |
| lambda_test.test | 10 | 0.000906s | 0.000907s | 0.000924s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000893s | 0.000914s | 0.000970s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000893s | 0.000922s | 0.000937s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000954s | 0.000999s | 0.001025s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000981s | 0.000983s | 0.001015s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000968s | 0.000980s | 0.001012s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000905s | 0.000910s | 0.000921s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000911s | 0.000894s | 0.000940s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000909s | 0.000914s | 0.000949s | byte equality observed |
| nothrow_swap.test | 10 | 0.000914s | 0.000884s | 0.000925s | byte equality observed |
| quick.test | 10 | 0.000902s | 0.000879s | 0.000921s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000904s | 0.000879s | 0.000933s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000901s | 0.000897s | 0.000912s | byte equality observed |
| return_function_shared.test | 10 | 0.000987s | 0.000959s | 0.001003s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000969s | 0.000989s | 0.001022s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000983s | 0.000956s | 0.000998s | byte equality observed |
| return_function_static.test | 10 | 0.000891s | 0.000917s | 0.000923s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000895s | 0.000886s | 0.000918s | byte equality observed |
| return_function_static_14.test | 10 | 0.000908s | 0.000930s | 0.000909s | byte equality observed |
| rvalues_test.test | 10 | 0.000887s | 0.000888s | 0.000936s | byte equality observed |
| stateless_test.test | 10 | 0.000897s | 0.000880s | 0.000911s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000867s | 0.000869s | 0.000907s | byte equality observed |
| std_bind_portable.test | 10 | 0.000865s | 0.000879s | 0.000897s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000871s | 0.000859s | 0.000885s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000859s | 0.000865s | 0.000891s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000991s | 0.001007s | 0.001053s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000908s | 0.000914s | 0.000947s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
