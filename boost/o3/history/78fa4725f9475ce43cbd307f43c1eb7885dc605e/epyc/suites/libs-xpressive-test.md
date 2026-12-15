# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.567556 | 23.687630 | 19.966509 | 0.014958 | 0.019336 | 0.013577 |
| regress_u.test | RUN | 3.644053 | 24.138617 | 20.277658 | 0.014982 | 0.018519 | 0.013747 |
| c_traits.test | RUN | 3.571899 | 23.116426 | 19.611355 | 0.011311 | 0.016121 | 0.011129 |
| c_traits_u.test | RUN | 3.680544 | 24.013329 | 19.680168 | 0.012742 | 0.018173 | 0.011834 |
| test1.test | RUN | 1.389414 | 6.208981 | 6.218780 | 0.003634 | 0.004381 | 0.003793 |
| test2.test | RUN | 1.894742 | 8.755253 | 8.717924 | 0.003710 | 0.004030 | 0.003970 |
| test3.test | RUN | 1.871977 | 8.776207 | 8.996856 | 0.003632 | 0.003774 | 0.003620 |
| test4.test | RUN | 1.648831 | 7.164557 | 7.432782 | 0.003745 | 0.004022 | 0.003830 |
| test5.test | RUN | 1.732098 | 7.627087 | 7.834379 | 0.003821 | 0.003797 | 0.004122 |
| test6.test | RUN | 1.559649 | 6.577332 | 6.758844 | 0.003520 | 0.003678 | 0.003520 |
| test7.test | RUN | 1.516609 | 6.856156 | 6.886709 | 0.003507 | 0.003991 | 0.003851 |
| test8.test | RUN | 1.496333 | 6.550329 | 6.680331 | 0.003463 | 0.003897 | 0.003767 |
| test9.test | RUN | 1.620143 | 6.979116 | 7.550960 | 0.003911 | 0.004222 | 0.004061 |
| test10.test | RUN | 1.608738 | 6.785879 | 6.856198 | 0.003926 | 0.004049 | 0.004184 |
| test11.test | RUN | 1.553411 | 6.480593 | 6.991028 | 0.003420 | 0.004107 | 0.003451 |
| test1u.test | RUN | 1.453000 | 6.066851 | 6.036576 | 0.003603 | 0.003829 | 0.004024 |
| test2u.test | RUN | 1.945648 | 9.133866 | 9.318639 | 0.003867 | 0.003728 | 0.004136 |
| test3u.test | RUN | 1.937845 | 9.316888 | 9.329206 | 0.003598 | 0.003809 | 0.003890 |
| test4u.test | RUN | 1.673859 | 7.138337 | 7.580473 | 0.003662 | 0.003954 | 0.004057 |
| test5u.test | RUN | 1.776386 | 7.914081 | 8.451773 | 0.003980 | 0.004147 | 0.004081 |
| test6u.test | RUN | 1.649170 | 6.570265 | 7.199470 | 0.003955 | 0.003898 | 0.004014 |
| test7u.test | RUN | 1.569146 | 7.005886 | 7.259492 | 0.003480 | 0.004129 | 0.003563 |
| test8u.test | RUN | 1.487752 | 6.572697 | 6.876867 | 0.003533 | 0.004144 | 0.004036 |
| test9u.test | RUN | 1.620866 | 7.000937 | 7.528929 | 0.003654 | 0.004308 | 0.004068 |
| test10u.test | RUN | 1.633932 | 6.744527 | 7.099019 | 0.003766 | 0.003697 | 0.003906 |
| test11u.test | RUN | 1.594450 | 6.614782 | 7.309242 | 0.004099 | 0.003921 | 0.003948 |
| misc1.test | RUN | 2.817367 | 16.514775 | 15.086079 | 0.005229 | 0.004954 | 0.005043 |
| misc2.test | RUN | 2.835070 | 15.609013 | 14.592066 | 0.004293 | 0.004816 | 0.004566 |
| test_format.test | RUN | 2.917380 | 19.057846 | 16.439054 | 0.003936 | 0.004304 | 0.003992 |
| test_cycles.test | RUN | 1.387840 | 5.960840 | 5.806021 | 0.003776 | 0.003989 | 0.003857 |
| test_non_char.test | RUN | 2.433523 | 13.316590 | 12.734807 | 0.003826 | 0.004265 | 0.003430 |
| test_static.test | RUN | 1.300590 | 5.447981 | 4.989711 | 0.003858 | 0.003537 | 0.003870 |
| test_actions.test | RUN | 2.985175 | 16.066356 | 15.640810 | 0.005146 | 0.005711 | 0.005536 |
| test_assert.test | RUN | 1.807710 | 7.045734 | 7.394648 | 0.003793 | 0.004471 | 0.004204 |
| test_assert_with_placeholder.test | RUN | 1.668741 | 6.562273 | 6.740459 | 0.003814 | 0.003644 | 0.004124 |
| test_symbols.test | RUN | 3.089584 | 16.024552 | 17.264216 | 0.005552 | 0.005264 | 0.005528 |
| test_dynamic.test | RUN | 2.000638 | 10.663290 | 9.974275 | 0.003927 | 0.003840 | 0.003709 |
| test_dynamic_grammar.test | RUN | 2.061067 | 11.512396 | 10.645515 | 0.004074 | 0.004453 | 0.004368 |
| test_skip.test | RUN | 2.395746 | 11.634753 | 12.290256 | 0.003660 | 0.003833 | 0.004022 |
| multiple_defs.test | LINK | 3.909217 | 20.968915 | 20.247248 | — | — | — |
| test_basic_regex.test | COMPILE | 0.898769 | 1.837607 | 2.913410 | — | — | — |
| test_match_results.test | COMPILE | 0.629370 | 1.329304 | 1.869483 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.591483 | 1.258764 | 2.006519 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.908010 | 1.949192 | 2.968893 | — | — | — |
| test_regex_constants.test | COMPILE | 0.046098 | 0.085948 | 0.100305 | — | — | — |
| test_regex_error.test | COMPILE | 0.344817 | 0.639720 | 1.037529 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.589449 | 1.173569 | 1.898512 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.900265 | 1.911124 | 2.432427 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.599194 | 1.222569 | 1.917364 | — | — | — |
| test_regex_traits.test | COMPILE | 0.358915 | 0.669578 | 1.043103 | — | — | — |
| test_sub_match.test | COMPILE | 0.260356 | 0.381695 | 0.798674 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.115× | 1.125×, 1.105× | 0.989× |
| clang | 0.936× | 0.941×, 0.930× | 0.974× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.010111s | 0.014724s | 0.009530s | byte equality observed |
| c_traits_u.test | 2 | 0.011515s | 0.015139s | 0.009587s | byte equality observed |
| misc1.test | 7 | 0.003484s | 0.003341s | 0.003433s | byte equality observed |
| misc2.test | 7 | 0.003058s | 0.002945s | 0.002989s | byte equality observed |
| regress.test | 2 | 0.013556s | 0.017252s | 0.010839s | byte equality observed |
| regress_u.test | 2 | 0.013470s | 0.017209s | 0.012155s | byte equality observed |
| test1.test | 8 | 0.002709s | 0.002657s | 0.002639s | byte equality observed |
| test10.test | 8 | 0.002702s | 0.002586s | 0.002561s | byte equality observed |
| test10u.test | 8 | 0.002695s | 0.002607s | 0.002588s | byte equality observed |
| test11.test | 8 | 0.002602s | 0.002670s | 0.002616s | byte equality observed |
| test11u.test | 9 | 0.002638s | 0.002579s | 0.002649s | byte equality observed |
| test1u.test | 8 | 0.002716s | 0.002702s | 0.002605s | byte equality observed |
| test2.test | 8 | 0.002759s | 0.002777s | 0.002679s | byte equality observed |
| test2u.test | 8 | 0.002740s | 0.002731s | 0.002688s | byte equality observed |
| test3.test | 8 | 0.002713s | 0.002801s | 0.002638s | byte equality observed |
| test3u.test | 8 | 0.002710s | 0.002786s | 0.002686s | byte equality observed |
| test4.test | 8 | 0.002631s | 0.002698s | 0.002717s | byte equality observed |
| test4u.test | 8 | 0.002696s | 0.002700s | 0.002631s | byte equality observed |
| test5.test | 8 | 0.002712s | 0.002783s | 0.002628s | byte equality observed |
| test5u.test | 8 | 0.002712s | 0.002725s | 0.002634s | byte equality observed |
| test6.test | 9 | 0.002679s | 0.002674s | 0.002615s | byte equality observed |
| test6u.test | 8 | 0.002668s | 0.002690s | 0.002626s | byte equality observed |
| test7.test | 8 | 0.002699s | 0.002649s | 0.002565s | byte equality observed |
| test7u.test | 8 | 0.002686s | 0.002729s | 0.002629s | byte equality observed |
| test8.test | 8 | 0.002682s | 0.002672s | 0.002661s | byte equality observed |
| test8u.test | 8 | 0.002686s | 0.002625s | 0.002651s | byte equality observed |
| test9.test | 8 | 0.002681s | 0.002708s | 0.002657s | byte equality observed |
| test9u.test | 8 | 0.002735s | 0.002726s | 0.002549s | byte equality observed |
| test_actions.test | 6 | 0.003617s | 0.003592s | 0.003483s | byte equality observed |
| test_assert.test | 7 | 0.002914s | 0.002855s | 0.002857s | byte equality observed |
| test_assert_with_placeholder.test | 8 | 0.002660s | 0.002597s | 0.002635s | byte equality observed |
| test_cycles.test | 6 | 0.002700s | 0.002644s | 0.002651s | byte equality observed |
| test_dynamic.test | 8 | 0.002702s | 0.002640s | 0.002699s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002873s | 0.002865s | 0.002786s | byte equality observed |
| test_format.test | 8 | 0.002794s | 0.002717s | 0.002708s | byte equality observed |
| test_non_char.test | 8 | 0.002826s | 0.002732s | 0.002758s | byte equality observed |
| test_skip.test | 8 | 0.002659s | 0.002522s | 0.002600s | byte equality observed |
| test_static.test | 9 | 0.002453s | 0.002383s | 0.002329s | byte equality observed |
| test_symbols.test | 7 | 0.003139s | 0.003250s | 0.003049s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
