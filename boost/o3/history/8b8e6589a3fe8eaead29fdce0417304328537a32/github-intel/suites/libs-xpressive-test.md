# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.521907 | 16.854688 | 12.040954 | 0.008782 | 0.010387 | 0.007898 |
| regress_u.test | RUN | 2.625247 | 17.202337 | 12.454227 | 0.008898 | 0.010789 | 0.008310 |
| c_traits.test | RUN | 2.517078 | 16.596726 | 11.754080 | 0.006907 | 0.009044 | 0.006786 |
| c_traits_u.test | RUN | 2.598870 | 17.277768 | 12.153379 | 0.007395 | 0.009623 | 0.006975 |
| test1.test | RUN | 0.871555 | 4.089219 | 3.525261 | 0.002136 | 0.002323 | 0.001962 |
| test2.test | RUN | 1.167887 | 5.945839 | 5.082767 | 0.002049 | 0.002454 | 0.002106 |
| test3.test | RUN | 1.168277 | 6.054090 | 5.220486 | 0.001965 | 0.002238 | 0.001942 |
| test4.test | RUN | 1.021048 | 4.906351 | 4.274941 | 0.001993 | 0.002343 | 0.001977 |
| test5.test | RUN | 1.085624 | 5.298498 | 4.593585 | 0.001998 | 0.002167 | 0.001768 |
| test6.test | RUN | 0.972366 | 4.445755 | 3.902653 | 0.002169 | 0.002186 | 0.001968 |
| test7.test | RUN | 0.942341 | 4.600906 | 3.917664 | 0.001864 | 0.002163 | 0.001867 |
| test8.test | RUN | 0.919988 | 4.387249 | 3.738205 | 0.002011 | 0.002169 | 0.001884 |
| test9.test | RUN | 1.015985 | 4.801670 | 4.287887 | 0.002239 | 0.002371 | 0.001936 |
| test10.test | RUN | 0.980348 | 4.513186 | 3.949347 | 0.001985 | 0.002134 | 0.001958 |
| test11.test | RUN | 0.945970 | 4.365129 | 3.914682 | 0.001985 | 0.002218 | 0.002159 |
| test1u.test | RUN | 0.878005 | 4.121839 | 3.379684 | 0.002371 | 0.002277 | 0.001921 |
| test2u.test | RUN | 1.215593 | 6.112110 | 5.323769 | 0.002150 | 0.002219 | 0.002134 |
| test3u.test | RUN | 1.232934 | 6.326699 | 5.472260 | 0.001937 | 0.002380 | 0.001940 |
| test4u.test | RUN | 1.037372 | 4.863402 | 4.269335 | 0.002122 | 0.002394 | 0.001989 |
| test5u.test | RUN | 1.129027 | 5.403621 | 4.761892 | 0.002136 | 0.002361 | 0.001854 |
| test6u.test | RUN | 1.004864 | 4.502724 | 3.988722 | 0.002106 | 0.002233 | 0.001894 |
| test7u.test | RUN | 0.969775 | 4.712355 | 4.025135 | 0.002149 | 0.002308 | 0.001877 |
| test8u.test | RUN | 0.932043 | 4.372709 | 3.730270 | 0.002059 | 0.002377 | 0.002030 |
| test9u.test | RUN | 1.021150 | 4.736799 | 4.246666 | 0.001993 | 0.002357 | 0.001983 |
| test10u.test | RUN | 0.995241 | 4.518355 | 3.939662 | 0.002131 | 0.002346 | 0.002013 |
| test11u.test | RUN | 0.995025 | 4.498899 | 4.029495 | 0.002262 | 0.002177 | 0.002014 |
| misc1.test | RUN | 1.844591 | 11.598625 | 8.910535 | 0.002528 | 0.002595 | 0.002508 |
| misc2.test | RUN | 1.852198 | 10.886845 | 8.666465 | 0.002268 | 0.002526 | 0.002113 |
| test_format.test | RUN | 1.970034 | 13.498944 | 9.968374 | 0.002262 | 0.002335 | 0.002192 |
| test_cycles.test | RUN | 0.837136 | 3.967843 | 3.254151 | 0.001884 | 0.002217 | 0.002175 |
| test_non_char.test | RUN | 1.616349 | 9.302690 | 7.343708 | 0.002131 | 0.002294 | 0.002091 |
| test_static.test | RUN | 0.775614 | 3.573721 | 2.791132 | 0.002058 | 0.002051 | 0.001859 |
| test_actions.test | RUN | 1.883601 | 11.072802 | 9.055155 | 0.002458 | 0.002672 | 0.002574 |
| test_assert.test | RUN | 1.075946 | 4.707767 | 4.164881 | 0.002161 | 0.002280 | 0.002184 |
| test_assert_with_placeholder.test | RUN | 1.015772 | 4.243789 | 3.774068 | 0.001979 | 0.002214 | 0.001882 |
| test_symbols.test | RUN | 1.939368 | 10.742143 | 10.325997 | 0.002661 | 0.002594 | 0.002509 |
| test_dynamic.test | RUN | 1.316454 | 7.365643 | 5.949937 | 0.002120 | 0.002253 | 0.002228 |
| test_dynamic_grammar.test | RUN | 1.356295 | 7.832463 | 6.177625 | 0.002163 | 0.002519 | 0.002164 |
| test_skip.test | RUN | 1.532836 | 7.951765 | 7.023284 | 0.001975 | 0.002266 | 0.002080 |
| multiple_defs.test | LINK | 2.574725 | 14.593400 | 11.891593 | — | — | — |
| test_basic_regex.test | COMPILE | 0.507112 | 1.121852 | 1.484632 | — | — | — |
| test_match_results.test | COMPILE | 0.336524 | 0.753397 | 0.946109 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.341058 | 0.767088 | 0.968989 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.507439 | 1.233652 | 1.473903 | — | — | — |
| test_regex_constants.test | COMPILE | 0.026094 | 0.048904 | 0.052720 | — | — | — |
| test_regex_error.test | COMPILE | 0.182446 | 0.403821 | 0.522636 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.341613 | 0.759215 | 0.974445 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.473793 | 1.248033 | 1.415285 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.334046 | 0.762639 | 0.958115 | — | — | — |
| test_regex_traits.test | COMPILE | 0.197454 | 0.413151 | 0.506962 | — | — | — |
| test_sub_match.test | COMPILE | 0.155761 | 0.328685 | 0.399924 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.101× | 1.104×, 1.098× | 0.995× |
| clang | 0.978× | 0.964×, 0.992× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004771s | 0.006459s | 0.004934s | byte equality observed |
| c_traits_u.test | 3 | 0.005047s | 0.006710s | 0.005180s | byte equality observed |
| misc1.test | 9 | 0.001535s | 0.001525s | 0.001471s | byte equality observed |
| misc2.test | 7 | 0.001365s | 0.001357s | 0.001343s | byte equality observed |
| regress.test | 3 | 0.005793s | 0.007268s | 0.005419s | byte equality observed |
| regress_u.test | 3 | 0.006016s | 0.007418s | 0.005615s | byte equality observed |
| test1.test | 10 | 0.001249s | 0.001297s | 0.001244s | byte equality observed |
| test10.test | 10 | 0.001259s | 0.001273s | 0.001230s | byte equality observed |
| test10u.test | 10 | 0.001268s | 0.001259s | 0.001235s | byte equality observed |
| test11.test | 10 | 0.001244s | 0.001286s | 0.001250s | byte equality observed |
| test11u.test | 10 | 0.001271s | 0.001273s | 0.001231s | byte equality observed |
| test1u.test | 10 | 0.001264s | 0.001282s | 0.001220s | byte equality observed |
| test2.test | 10 | 0.001310s | 0.001302s | 0.001299s | byte equality observed |
| test2u.test | 9 | 0.001306s | 0.001328s | 0.001332s | byte equality observed |
| test3.test | 10 | 0.001296s | 0.001312s | 0.001275s | byte equality observed |
| test3u.test | 10 | 0.001292s | 0.001297s | 0.001276s | byte equality observed |
| test4.test | 10 | 0.001275s | 0.001281s | 0.001279s | byte equality observed |
| test4u.test | 10 | 0.001262s | 0.001254s | 0.001250s | byte equality observed |
| test5.test | 10 | 0.001276s | 0.001295s | 0.001269s | byte equality observed |
| test5u.test | 10 | 0.001254s | 0.001296s | 0.001254s | byte equality observed |
| test6.test | 10 | 0.001273s | 0.001275s | 0.001262s | byte equality observed |
| test6u.test | 10 | 0.001272s | 0.001289s | 0.001285s | byte equality observed |
| test7.test | 10 | 0.001268s | 0.001280s | 0.001261s | byte equality observed |
| test7u.test | 10 | 0.001270s | 0.001271s | 0.001259s | byte equality observed |
| test8.test | 10 | 0.001261s | 0.001285s | 0.001243s | byte equality observed |
| test8u.test | 10 | 0.001243s | 0.001264s | 0.001238s | byte equality observed |
| test9.test | 10 | 0.001268s | 0.001262s | 0.001244s | byte equality observed |
| test9u.test | 10 | 0.001270s | 0.001277s | 0.001251s | byte equality observed |
| test_actions.test | 8 | 0.001487s | 0.001491s | 0.001455s | byte equality observed |
| test_assert.test | 10 | 0.001321s | 0.001328s | 0.001321s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001240s | 0.001260s | 0.001194s | byte equality observed |
| test_cycles.test | 10 | 0.001280s | 0.001274s | 0.001268s | byte equality observed |
| test_dynamic.test | 10 | 0.001264s | 0.001258s | 0.001214s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001321s | 0.001332s | 0.001300s | byte equality observed |
| test_format.test | 10 | 0.001303s | 0.001301s | 0.001282s | byte equality observed |
| test_non_char.test | 10 | 0.001271s | 0.001286s | 0.001277s | byte equality observed |
| test_skip.test | 10 | 0.001245s | 0.001228s | 0.001242s | byte equality observed |
| test_static.test | 10 | 0.001218s | 0.001241s | 0.001210s | byte equality observed |
| test_symbols.test | 10 | 0.001451s | 0.001440s | 0.001436s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
