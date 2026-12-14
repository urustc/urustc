# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.670210 | 23.871224 | 19.970796 | 0.015361 | 0.019354 | 0.012034 |
| regress_u.test | RUN | 3.803762 | 24.280985 | 19.989624 | 0.014695 | 0.019038 | 0.014367 |
| c_traits.test | RUN | 3.679616 | 23.088450 | 19.188284 | 0.010809 | 0.015293 | 0.009189 |
| c_traits_u.test | RUN | 3.837245 | 24.318542 | 19.971903 | 0.013165 | 0.017940 | 0.012172 |
| test1.test | RUN | 1.392205 | 6.185271 | 6.228473 | 0.003143 | 0.003841 | 0.003817 |
| test2.test | RUN | 1.876766 | 8.736004 | 8.794393 | 0.003533 | 0.004336 | 0.004089 |
| test3.test | RUN | 1.883549 | 8.842505 | 9.050372 | 0.003731 | 0.004212 | 0.004230 |
| test4.test | RUN | 1.651129 | 7.069535 | 7.494741 | 0.003599 | 0.004036 | 0.003812 |
| test5.test | RUN | 1.748296 | 7.841483 | 8.118072 | 0.003599 | 0.003766 | 0.004079 |
| test6.test | RUN | 1.567573 | 6.532546 | 6.948123 | 0.003757 | 0.003655 | 0.003779 |
| test7.test | RUN | 1.542187 | 6.798909 | 6.893938 | 0.003463 | 0.003791 | 0.003779 |
| test8.test | RUN | 1.519980 | 6.570810 | 6.703719 | 0.003483 | 0.004136 | 0.004038 |
| test9.test | RUN | 1.646754 | 6.924568 | 7.528792 | 0.003874 | 0.003996 | 0.003333 |
| test10.test | RUN | 1.601089 | 6.621659 | 7.054636 | 0.003643 | 0.003976 | 0.003544 |
| test11.test | RUN | 1.576348 | 6.408171 | 6.922081 | 0.003657 | 0.003643 | 0.004006 |
| test1u.test | RUN | 1.442908 | 6.117204 | 6.096220 | 0.003713 | 0.004053 | 0.003590 |
| test2u.test | RUN | 1.913604 | 9.076584 | 9.131231 | 0.003839 | 0.003963 | 0.003416 |
| test3u.test | RUN | 1.902964 | 9.245119 | 9.308149 | 0.003535 | 0.004106 | 0.004040 |
| test4u.test | RUN | 1.642819 | 7.104598 | 7.607662 | 0.003673 | 0.004140 | 0.004108 |
| test5u.test | RUN | 1.781733 | 7.864194 | 8.378867 | 0.003716 | 0.004194 | 0.003896 |
| test6u.test | RUN | 1.661417 | 6.626022 | 7.247356 | 0.003799 | 0.003639 | 0.004024 |
| test7u.test | RUN | 1.604440 | 6.935069 | 7.233816 | 0.003544 | 0.004110 | 0.004012 |
| test8u.test | RUN | 1.514680 | 6.426045 | 6.837164 | 0.003544 | 0.004174 | 0.004077 |
| test9u.test | RUN | 1.636397 | 7.033189 | 7.589101 | 0.003895 | 0.004106 | 0.003815 |
| test10u.test | RUN | 1.629226 | 6.669952 | 7.139747 | 0.003885 | 0.003688 | 0.003929 |
| test11u.test | RUN | 1.683730 | 6.670780 | 7.342935 | 0.003655 | 0.003678 | 0.003888 |
| misc1.test | RUN | 2.852359 | 16.327462 | 15.157538 | 0.005138 | 0.005015 | 0.004830 |
| misc2.test | RUN | 2.881728 | 15.638282 | 14.341430 | 0.004371 | 0.004613 | 0.004545 |
| test_format.test | RUN | 2.993643 | 18.822923 | 16.866197 | 0.003976 | 0.003605 | 0.003880 |
| test_cycles.test | RUN | 1.379770 | 5.990293 | 5.781724 | 0.004038 | 0.003834 | 0.004127 |
| test_non_char.test | RUN | 2.514634 | 13.307064 | 12.764222 | 0.003759 | 0.004167 | 0.004236 |
| test_static.test | RUN | 1.266623 | 5.433085 | 5.149411 | 0.003541 | 0.003639 | 0.003447 |
| test_actions.test | RUN | 3.028013 | 16.056093 | 15.529416 | 0.004923 | 0.005323 | 0.005245 |
| test_assert.test | RUN | 1.834171 | 7.035486 | 7.413915 | 0.003962 | 0.003746 | 0.004306 |
| test_assert_with_placeholder.test | RUN | 1.725944 | 6.545809 | 6.814316 | 0.003623 | 0.003892 | 0.003880 |
| test_symbols.test | RUN | 3.134489 | 15.893469 | 17.699320 | 0.005635 | 0.005829 | 0.005405 |
| test_dynamic.test | RUN | 2.027750 | 10.591232 | 10.066566 | 0.003929 | 0.003805 | 0.003914 |
| test_dynamic_grammar.test | RUN | 2.098563 | 11.380142 | 10.445716 | 0.004097 | 0.004396 | 0.004202 |
| test_skip.test | RUN | 2.417997 | 11.612196 | 12.032178 | 0.003645 | 0.003759 | 0.003848 |
| multiple_defs.test | LINK | 3.960990 | 21.299652 | 20.150208 | — | — | — |
| test_basic_regex.test | COMPILE | 0.925685 | 1.886469 | 2.993006 | — | — | — |
| test_match_results.test | COMPILE | 0.619762 | 1.295485 | 1.995548 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.589744 | 1.304724 | 2.038489 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.915710 | 2.017020 | 2.865488 | — | — | — |
| test_regex_constants.test | COMPILE | 0.052663 | 0.085740 | 0.099339 | — | — | — |
| test_regex_error.test | COMPILE | 0.353471 | 0.695121 | 1.073134 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.611902 | 1.267024 | 1.897490 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.930560 | 1.974974 | 2.486291 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.576963 | 1.272069 | 1.680581 | — | — | — |
| test_regex_traits.test | COMPILE | 0.352182 | 0.646441 | 1.058147 | — | — | — |
| test_sub_match.test | COMPILE | 0.307206 | 0.416499 | 0.862067 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.106× | 1.108×, 1.104× | 0.994× |
| clang | 0.951× | 0.960×, 0.941× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.010359s | 0.014915s | 0.009313s | byte equality observed |
| c_traits_u.test | 2 | 0.011400s | 0.015795s | 0.010134s | byte equality observed |
| misc1.test | 7 | 0.003488s | 0.003422s | 0.003316s | byte equality observed |
| misc2.test | 8 | 0.003076s | 0.002938s | 0.003006s | byte equality observed |
| regress.test | 2 | 0.013315s | 0.016699s | 0.011655s | byte equality observed |
| regress_u.test | 2 | 0.013532s | 0.017618s | 0.012431s | byte equality observed |
| test1.test | 8 | 0.002671s | 0.002700s | 0.002648s | byte equality observed |
| test10.test | 9 | 0.002658s | 0.002651s | 0.002597s | byte equality observed |
| test10u.test | 8 | 0.002725s | 0.002695s | 0.002566s | byte equality observed |
| test11.test | 8 | 0.002674s | 0.002690s | 0.002578s | byte equality observed |
| test11u.test | 8 | 0.002664s | 0.002749s | 0.002618s | byte equality observed |
| test1u.test | 7 | 0.002691s | 0.002702s | 0.002649s | byte equality observed |
| test2.test | 8 | 0.002759s | 0.002811s | 0.002644s | byte equality observed |
| test2u.test | 9 | 0.002773s | 0.002726s | 0.002686s | byte equality observed |
| test3.test | 8 | 0.002721s | 0.002793s | 0.002675s | byte equality observed |
| test3u.test | 8 | 0.002771s | 0.002832s | 0.002688s | byte equality observed |
| test4.test | 8 | 0.002718s | 0.002687s | 0.002639s | byte equality observed |
| test4u.test | 8 | 0.002746s | 0.002670s | 0.002633s | byte equality observed |
| test5.test | 6 | 0.002670s | 0.002635s | 0.002643s | byte equality observed |
| test5u.test | 7 | 0.002694s | 0.002720s | 0.002670s | byte equality observed |
| test6.test | 8 | 0.002683s | 0.002637s | 0.002670s | byte equality observed |
| test6u.test | 8 | 0.002716s | 0.002683s | 0.002641s | byte equality observed |
| test7.test | 8 | 0.002664s | 0.002668s | 0.002610s | byte equality observed |
| test7u.test | 8 | 0.002701s | 0.002682s | 0.002621s | byte equality observed |
| test8.test | 8 | 0.002709s | 0.002633s | 0.002572s | byte equality observed |
| test8u.test | 9 | 0.002666s | 0.002650s | 0.002612s | byte equality observed |
| test9.test | 8 | 0.002692s | 0.002657s | 0.002619s | byte equality observed |
| test9u.test | 9 | 0.002712s | 0.002650s | 0.002658s | byte equality observed |
| test_actions.test | 7 | 0.003528s | 0.003525s | 0.003495s | byte equality observed |
| test_assert.test | 7 | 0.002870s | 0.002829s | 0.002820s | byte equality observed |
| test_assert_with_placeholder.test | 8 | 0.002681s | 0.002645s | 0.002585s | byte equality observed |
| test_cycles.test | 8 | 0.002635s | 0.002615s | 0.002677s | byte equality observed |
| test_dynamic.test | 8 | 0.002711s | 0.002591s | 0.002668s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002918s | 0.002835s | 0.002798s | byte equality observed |
| test_format.test | 8 | 0.002729s | 0.002788s | 0.002667s | byte equality observed |
| test_non_char.test | 8 | 0.002778s | 0.002777s | 0.002692s | byte equality observed |
| test_skip.test | 8 | 0.002629s | 0.002600s | 0.002571s | byte equality observed |
| test_static.test | 9 | 0.002404s | 0.002311s | 0.002417s | byte equality observed |
| test_symbols.test | 7 | 0.003114s | 0.003252s | 0.003075s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
