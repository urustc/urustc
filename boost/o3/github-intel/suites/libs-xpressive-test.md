# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.399494 | 16.502945 | 12.330344 | 0.008579 | 0.010394 | 0.008029 |
| regress_u.test | RUN | 2.545742 | 16.951381 | 12.623833 | 0.008822 | 0.010378 | 0.008461 |
| c_traits.test | RUN | 2.408568 | 16.297247 | 11.979270 | 0.007075 | 0.008613 | 0.006790 |
| c_traits_u.test | RUN | 2.586107 | 16.803250 | 12.491544 | 0.007629 | 0.009468 | 0.007182 |
| test1.test | RUN | 0.853505 | 3.982260 | 3.604623 | 0.001573 | 0.002111 | 0.001944 |
| test2.test | RUN | 1.154638 | 5.744201 | 5.187861 | 0.002140 | 0.002237 | 0.002051 |
| test3.test | RUN | 1.148111 | 5.855373 | 5.295450 | 0.001941 | 0.002113 | 0.002160 |
| test4.test | RUN | 1.001348 | 4.751223 | 4.312261 | 0.002032 | 0.002082 | 0.001994 |
| test5.test | RUN | 1.067991 | 5.122323 | 4.674521 | 0.001904 | 0.001982 | 0.001912 |
| test6.test | RUN | 0.952786 | 4.271849 | 3.949413 | 0.001904 | 0.002086 | 0.001928 |
| test7.test | RUN | 0.928767 | 4.431183 | 3.957082 | 0.002083 | 0.002053 | 0.002327 |
| test8.test | RUN | 0.918408 | 4.284466 | 3.799101 | 0.001820 | 0.002116 | 0.001961 |
| test9.test | RUN | 0.999665 | 4.658763 | 4.376412 | 0.001851 | 0.002220 | 0.002206 |
| test10.test | RUN | 0.983685 | 4.376565 | 3.984151 | 0.001744 | 0.002116 | 0.002122 |
| test11.test | RUN | 0.946547 | 4.246010 | 3.990949 | 0.001944 | 0.002237 | 0.001992 |
| test1u.test | RUN | 0.863294 | 4.007880 | 3.445265 | 0.002041 | 0.001979 | 0.002064 |
| test2u.test | RUN | 1.178912 | 5.964651 | 5.416581 | 0.002105 | 0.002131 | 0.002080 |
| test3u.test | RUN | 1.176828 | 6.158540 | 5.544922 | 0.001992 | 0.002075 | 0.002032 |
| test4u.test | RUN | 1.013967 | 4.692720 | 4.295462 | 0.002163 | 0.002163 | 0.001930 |
| test5u.test | RUN | 1.084545 | 5.228423 | 4.809036 | 0.001926 | 0.002245 | 0.002269 |
| test6u.test | RUN | 0.977042 | 4.340957 | 4.046598 | 0.002066 | 0.002135 | 0.002001 |
| test7u.test | RUN | 0.960448 | 4.594844 | 4.114843 | 0.002035 | 0.002176 | 0.002028 |
| test8u.test | RUN | 0.924025 | 4.248249 | 3.832026 | 0.001989 | 0.002029 | 0.001928 |
| test9u.test | RUN | 0.991900 | 4.614056 | 4.346914 | 0.001976 | 0.002031 | 0.002130 |
| test10u.test | RUN | 0.974076 | 4.315942 | 3.948787 | 0.002006 | 0.002202 | 0.002098 |
| test11u.test | RUN | 0.996879 | 4.357111 | 4.110240 | 0.002103 | 0.002185 | 0.001962 |
| misc1.test | RUN | 1.816842 | 11.204849 | 9.119012 | 0.002622 | 0.002485 | 0.002432 |
| misc2.test | RUN | 1.820588 | 10.720047 | 8.721260 | 0.002205 | 0.002325 | 0.002107 |
| test_format.test | RUN | 1.947301 | 13.300847 | 10.090125 | 0.001996 | 0.002146 | 0.002214 |
| test_cycles.test | RUN | 0.822587 | 3.906780 | 3.194388 | 0.002053 | 0.002019 | 0.002014 |
| test_non_char.test | RUN | 1.605536 | 9.202952 | 7.403489 | 0.002144 | 0.002231 | 0.002063 |
| test_static.test | RUN | 0.757306 | 3.582442 | 2.825039 | 0.002041 | 0.002014 | 0.002018 |
| test_actions.test | RUN | 1.926980 | 10.920014 | 9.244383 | 0.002525 | 0.002598 | 0.002406 |
| test_assert.test | RUN | 1.071891 | 4.590681 | 4.197468 | 0.002190 | 0.002125 | 0.002109 |
| test_assert_with_placeholder.test | RUN | 1.015759 | 4.188341 | 3.787735 | 0.002017 | 0.002142 | 0.001988 |
| test_symbols.test | RUN | 1.981572 | 10.548090 | 10.350560 | 0.002541 | 0.002705 | 0.002465 |
| test_dynamic.test | RUN | 1.271259 | 7.257404 | 5.942745 | 0.002057 | 0.002191 | 0.001971 |
| test_dynamic_grammar.test | RUN | 1.341044 | 7.691309 | 6.181608 | 0.002344 | 0.002336 | 0.002185 |
| test_skip.test | RUN | 1.497396 | 7.702278 | 7.051545 | 0.001934 | 0.002040 | 0.001928 |
| multiple_defs.test | LINK | 2.489328 | 14.235785 | 11.808501 | — | — | — |
| test_basic_regex.test | COMPILE | 0.504333 | 1.094559 | 1.468660 | — | — | — |
| test_match_results.test | COMPILE | 0.336389 | 0.740512 | 0.944538 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.338166 | 0.743579 | 0.964776 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.513889 | 1.190950 | 1.442535 | — | — | — |
| test_regex_constants.test | COMPILE | 0.026993 | 0.046756 | 0.051505 | — | — | — |
| test_regex_error.test | COMPILE | 0.184684 | 0.398494 | 0.516468 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.335707 | 0.755177 | 0.942527 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.500706 | 1.210989 | 1.327483 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.337135 | 0.751651 | 0.916240 | — | — | — |
| test_regex_traits.test | COMPILE | 0.193456 | 0.398419 | 0.502698 | — | — | — |
| test_sub_match.test | COMPILE | 0.157632 | 0.327681 | 0.387496 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.086× | 1.091×, 1.081× | 1.002× |
| clang | 0.965× | 0.966×, 0.964× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004843s | 0.006394s | 0.004712s | byte equality observed |
| c_traits_u.test | 3 | 0.005257s | 0.006707s | 0.005058s | byte equality observed |
| misc1.test | 10 | 0.001523s | 0.001549s | 0.001460s | byte equality observed |
| misc2.test | 10 | 0.001397s | 0.001378s | 0.001353s | byte equality observed |
| regress.test | 3 | 0.005871s | 0.007184s | 0.005344s | byte equality observed |
| regress_u.test | 3 | 0.006070s | 0.007424s | 0.005766s | byte equality observed |
| test1.test | 10 | 0.001274s | 0.001267s | 0.001219s | byte equality observed |
| test10.test | 10 | 0.001263s | 0.001290s | 0.001252s | byte equality observed |
| test10u.test | 10 | 0.001271s | 0.001224s | 0.001212s | byte equality observed |
| test11.test | 10 | 0.001256s | 0.001276s | 0.001251s | byte equality observed |
| test11u.test | 10 | 0.001277s | 0.001261s | 0.001205s | byte equality observed |
| test1u.test | 10 | 0.001292s | 0.001286s | 0.001255s | byte equality observed |
| test2.test | 10 | 0.001298s | 0.001332s | 0.001254s | byte equality observed |
| test2u.test | 10 | 0.001301s | 0.001342s | 0.001284s | byte equality observed |
| test3.test | 10 | 0.001296s | 0.001312s | 0.001279s | byte equality observed |
| test3u.test | 10 | 0.001315s | 0.001325s | 0.001277s | byte equality observed |
| test4.test | 10 | 0.001263s | 0.001280s | 0.001240s | byte equality observed |
| test4u.test | 10 | 0.001298s | 0.001293s | 0.001253s | byte equality observed |
| test5.test | 10 | 0.001287s | 0.001295s | 0.001219s | byte equality observed |
| test5u.test | 10 | 0.001311s | 0.001310s | 0.001266s | byte equality observed |
| test6.test | 10 | 0.001265s | 0.001302s | 0.001240s | byte equality observed |
| test6u.test | 10 | 0.001285s | 0.001314s | 0.001259s | byte equality observed |
| test7.test | 10 | 0.001266s | 0.001297s | 0.001232s | byte equality observed |
| test7u.test | 10 | 0.001271s | 0.001259s | 0.001259s | byte equality observed |
| test8.test | 9 | 0.001280s | 0.001262s | 0.001210s | byte equality observed |
| test8u.test | 8 | 0.001270s | 0.001287s | 0.001239s | byte equality observed |
| test9.test | 10 | 0.001288s | 0.001283s | 0.001215s | byte equality observed |
| test9u.test | 10 | 0.001283s | 0.001306s | 0.001238s | byte equality observed |
| test_actions.test | 10 | 0.001521s | 0.001536s | 0.001449s | byte equality observed |
| test_assert.test | 10 | 0.001347s | 0.001350s | 0.001343s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001269s | 0.001280s | 0.001236s | byte equality observed |
| test_cycles.test | 10 | 0.001269s | 0.001330s | 0.001236s | byte equality observed |
| test_dynamic.test | 10 | 0.001288s | 0.001239s | 0.001257s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001340s | 0.001342s | 0.001296s | byte equality observed |
| test_format.test | 10 | 0.001328s | 0.001334s | 0.001292s | byte equality observed |
| test_non_char.test | 8 | 0.001330s | 0.001329s | 0.001292s | byte equality observed |
| test_skip.test | 10 | 0.001270s | 0.001272s | 0.001247s | byte equality observed |
| test_static.test | 10 | 0.001231s | 0.001242s | 0.001220s | byte equality observed |
| test_symbols.test | 10 | 0.001462s | 0.001447s | 0.001430s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
