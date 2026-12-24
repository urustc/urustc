# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.479360 | 22.416435 | 17.949824 | 0.014850 | 0.017484 | 0.012396 |
| regress_u.test | RUN | 3.660949 | 23.215583 | 18.093602 | 0.013462 | 0.016923 | 0.012519 |
| c_traits.test | RUN | 3.510902 | 21.922806 | 17.459916 | 0.010151 | 0.014730 | 0.010429 |
| c_traits_u.test | RUN | 3.715796 | 22.994674 | 17.726253 | 0.010871 | 0.016104 | 0.010564 |
| test1.test | RUN | 1.357552 | 5.785919 | 5.499781 | 0.003792 | 0.003997 | 0.003883 |
| test2.test | RUN | 1.755677 | 8.078881 | 7.784771 | 0.003654 | 0.004061 | 0.003887 |
| test3.test | RUN | 1.741800 | 8.205620 | 7.920337 | 0.003862 | 0.004140 | 0.003671 |
| test4.test | RUN | 1.551234 | 6.719137 | 6.569113 | 0.003744 | 0.004034 | 0.004038 |
| test5.test | RUN | 1.637885 | 7.200025 | 7.132652 | 0.003626 | 0.003846 | 0.004072 |
| test6.test | RUN | 1.478510 | 6.116529 | 5.973084 | 0.003510 | 0.004136 | 0.003453 |
| test7.test | RUN | 1.452300 | 6.277407 | 6.123537 | 0.003676 | 0.004031 | 0.004036 |
| test8.test | RUN | 1.412088 | 6.082858 | 5.941714 | 0.003522 | 0.003797 | 0.003757 |
| test9.test | RUN | 1.551050 | 6.603713 | 6.707271 | 0.003926 | 0.003995 | 0.004030 |
| test10.test | RUN | 1.494883 | 6.277557 | 6.222609 | 0.003599 | 0.003862 | 0.004014 |
| test11.test | RUN | 1.455636 | 5.988014 | 6.128402 | 0.003615 | 0.003998 | 0.003191 |
| test1u.test | RUN | 1.352599 | 5.652686 | 5.314102 | 0.003713 | 0.003880 | 0.003985 |
| test2u.test | RUN | 1.819218 | 8.418156 | 8.231866 | 0.003892 | 0.004022 | 0.004088 |
| test3u.test | RUN | 1.793946 | 8.563848 | 8.435211 | 0.003837 | 0.003862 | 0.003624 |
| test4u.test | RUN | 1.560853 | 6.691261 | 6.687159 | 0.004086 | 0.004099 | 0.004020 |
| test5u.test | RUN | 1.684669 | 7.476014 | 7.368345 | 0.003838 | 0.004296 | 0.003998 |
| test6u.test | RUN | 1.558758 | 6.140677 | 6.313367 | 0.003795 | 0.004018 | 0.003997 |
| test7u.test | RUN | 1.496964 | 6.426406 | 6.432178 | 0.003740 | 0.004132 | 0.003824 |
| test8u.test | RUN | 1.428724 | 6.075294 | 5.968394 | 0.003515 | 0.003850 | 0.004022 |
| test9u.test | RUN | 1.529819 | 6.520540 | 6.805009 | 0.003639 | 0.004206 | 0.003957 |
| test10u.test | RUN | 1.546102 | 6.142683 | 6.238956 | 0.003744 | 0.003814 | 0.003625 |
| test11u.test | RUN | 1.517718 | 6.199191 | 6.492335 | 0.003678 | 0.004041 | 0.003874 |
| misc1.test | RUN | 2.745649 | 15.449848 | 13.446051 | 0.005176 | 0.005032 | 0.005083 |
| misc2.test | RUN | 2.656181 | 14.802367 | 12.988663 | 0.004453 | 0.004702 | 0.004703 |
| test_format.test | RUN | 2.819756 | 18.053428 | 14.781640 | 0.003899 | 0.004222 | 0.004201 |
| test_cycles.test | RUN | 1.324982 | 5.561955 | 5.074238 | 0.003869 | 0.004353 | 0.003985 |
| test_non_char.test | RUN | 2.346597 | 12.519416 | 11.365635 | 0.004001 | 0.004156 | 0.004237 |
| test_static.test | RUN | 1.203997 | 5.129180 | 4.343286 | 0.003987 | 0.003460 | 0.003570 |
| test_actions.test | RUN | 2.783627 | 15.141862 | 13.706769 | 0.005297 | 0.005621 | 0.005432 |
| test_assert.test | RUN | 1.703450 | 6.622565 | 6.399359 | 0.004084 | 0.004020 | 0.004305 |
| test_assert_with_placeholder.test | RUN | 1.595879 | 5.949283 | 5.890054 | 0.003632 | 0.003593 | 0.003707 |
| test_symbols.test | RUN | 2.950840 | 14.704258 | 15.511495 | 0.005472 | 0.005046 | 0.005684 |
| test_dynamic.test | RUN | 1.913239 | 9.936595 | 8.908242 | 0.003919 | 0.003570 | 0.003884 |
| test_dynamic_grammar.test | RUN | 2.002660 | 10.613699 | 9.179268 | 0.003975 | 0.004383 | 0.004435 |
| test_skip.test | RUN | 2.299115 | 10.880273 | 10.534675 | 0.003904 | 0.003948 | 0.003792 |
| multiple_defs.test | LINK | 3.754744 | 19.599919 | 17.620349 | — | — | — |
| test_basic_regex.test | COMPILE | 0.853818 | 1.687639 | 2.370942 | — | — | — |
| test_match_results.test | COMPILE | 0.574380 | 1.178096 | 1.629123 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.577805 | 1.167912 | 1.657766 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.834555 | 1.855122 | 2.447879 | — | — | — |
| test_regex_constants.test | COMPILE | 0.048597 | 0.081963 | 0.089030 | — | — | — |
| test_regex_error.test | COMPILE | 0.310494 | 0.622762 | 0.874371 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.571010 | 1.154036 | 1.583079 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.835624 | 1.809974 | 2.070643 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.543660 | 1.136561 | 1.518821 | — | — | — |
| test_regex_traits.test | COMPILE | 0.335131 | 0.625004 | 0.872274 | — | — | — |
| test_sub_match.test | COMPILE | 0.245441 | 0.498101 | 0.605868 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.101× | 1.108×, 1.094× | 1.004× |
| clang | 0.956× | 0.947×, 0.964× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.009326s | 0.013641s | 0.008787s | byte equality observed |
| c_traits_u.test | 2 | 0.010398s | 0.014098s | 0.009403s | byte equality observed |
| misc1.test | 6 | 0.003469s | 0.003489s | 0.003371s | byte equality observed |
| misc2.test | 6 | 0.003125s | 0.002991s | 0.003071s | byte equality observed |
| regress.test | 2 | 0.013058s | 0.015900s | 0.010745s | byte equality observed |
| regress_u.test | 2 | 0.013125s | 0.015727s | 0.011071s | byte equality observed |
| test1.test | 7 | 0.002785s | 0.002730s | 0.002718s | byte equality observed |
| test10.test | 8 | 0.002704s | 0.002657s | 0.002656s | byte equality observed |
| test10u.test | 8 | 0.002704s | 0.002639s | 0.002666s | byte equality observed |
| test11.test | 8 | 0.002666s | 0.002738s | 0.002691s | byte equality observed |
| test11u.test | 8 | 0.002745s | 0.002694s | 0.002663s | byte equality observed |
| test1u.test | 8 | 0.002723s | 0.002725s | 0.002681s | byte equality observed |
| test2.test | 7 | 0.002755s | 0.002799s | 0.002747s | byte equality observed |
| test2u.test | 7 | 0.002735s | 0.002833s | 0.002736s | byte equality observed |
| test3.test | 7 | 0.002796s | 0.002855s | 0.002776s | byte equality observed |
| test3u.test | 7 | 0.002779s | 0.002843s | 0.002750s | byte equality observed |
| test4.test | 8 | 0.002712s | 0.002751s | 0.002689s | byte equality observed |
| test4u.test | 8 | 0.002753s | 0.002744s | 0.002744s | byte equality observed |
| test5.test | 8 | 0.002732s | 0.002837s | 0.002723s | byte equality observed |
| test5u.test | 8 | 0.002719s | 0.002839s | 0.002670s | byte equality observed |
| test6.test | 8 | 0.002745s | 0.002721s | 0.002701s | byte equality observed |
| test6u.test | 8 | 0.002704s | 0.002725s | 0.002669s | byte equality observed |
| test7.test | 8 | 0.002751s | 0.002727s | 0.002661s | byte equality observed |
| test7u.test | 8 | 0.002695s | 0.002753s | 0.002673s | byte equality observed |
| test8.test | 8 | 0.002674s | 0.002729s | 0.002675s | byte equality observed |
| test8u.test | 8 | 0.002730s | 0.002809s | 0.002652s | byte equality observed |
| test9.test | 8 | 0.002694s | 0.002722s | 0.002680s | byte equality observed |
| test9u.test | 8 | 0.002707s | 0.002765s | 0.002728s | byte equality observed |
| test_actions.test | 6 | 0.003587s | 0.003619s | 0.003559s | byte equality observed |
| test_assert.test | 7 | 0.002916s | 0.002921s | 0.002911s | byte equality observed |
| test_assert_with_placeholder.test | 8 | 0.002654s | 0.002691s | 0.002679s | byte equality observed |
| test_cycles.test | 8 | 0.002767s | 0.002646s | 0.002713s | byte equality observed |
| test_dynamic.test | 7 | 0.002691s | 0.002712s | 0.002708s | byte equality observed |
| test_dynamic_grammar.test | 7 | 0.002950s | 0.002903s | 0.002881s | byte equality observed |
| test_format.test | 8 | 0.002800s | 0.002840s | 0.002764s | byte equality observed |
| test_non_char.test | 8 | 0.002792s | 0.002852s | 0.002805s | byte equality observed |
| test_skip.test | 8 | 0.002712s | 0.002684s | 0.002680s | byte equality observed |
| test_static.test | 8 | 0.002606s | 0.002492s | 0.002647s | byte equality observed |
| test_symbols.test | 6 | 0.003236s | 0.003241s | 0.003324s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
