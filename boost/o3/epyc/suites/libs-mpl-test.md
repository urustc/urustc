# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.257844 | 0.837409 | 0.759272 | — | — | — |
| largest_int.test | COMPILE | 0.103427 | 0.235010 | 0.276263 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012415 | 0.033601 | 0.033701 | — | — | — |
| template_arity.test | COMPILE | 0.102088 | 0.235792 | 0.270166 | — | — | — |
| is_seq.test | COMPILE | 0.004538 | 0.012790 | 0.023721 | — | — | — |
| token_equal.test | COMPILE | 0.004740 | 0.012171 | 0.024246 | — | — | — |
| advance.test | COMPILE | 0.114120 | 0.263495 | 0.304030 | — | — | — |
| always.test | COMPILE | 0.119154 | 0.262840 | 0.319844 | — | — | — |
| apply.test | COMPILE | 0.127583 | 0.272629 | 0.355867 | — | — | — |
| apply_wrap.test | COMPILE | 0.113071 | 0.255854 | 0.263096 | — | — | — |
| arithmetic.test | COMPILE | 0.119863 | 0.284610 | 0.294750 | — | — | — |
| as_sequence.test | COMPILE | 0.135350 | 0.302361 | 0.309724 | — | — | — |
| assert.test | COMPILE | 0.030466 | 0.060969 | 0.063300 | — | — | — |
| at.test | COMPILE | 0.141257 | 0.287375 | 0.304613 | — | — | — |
| back.test | COMPILE | 0.138159 | 0.274556 | 0.308305 | — | — | — |
| bind.test | COMPILE | 0.138744 | 0.260953 | 0.287969 | — | — | — |
| bitwise.test | COMPILE | 0.140585 | 0.272519 | 0.301974 | — | — | — |
| bool.test | RUN | 0.113114 | 0.248300 | 0.272570 | 0.001505 | 0.001785 | 0.001410 |
| comparison.test | COMPILE | 0.119949 | 0.271229 | 0.300882 | — | — | — |
| contains.test | COMPILE | 0.143726 | 0.327728 | 0.355977 | — | — | — |
| copy.test | COMPILE | 0.170918 | 0.395501 | 0.418337 | — | — | — |
| copy_if.test | COMPILE | 0.149427 | 0.355566 | 0.374284 | — | — | — |
| count.test | COMPILE | 0.142118 | 0.332195 | 0.349883 | — | — | — |
| count_if.test | COMPILE | 0.143331 | 0.338645 | 0.394339 | — | — | — |
| deque.test | COMPILE | 0.141766 | 0.329571 | 0.375587 | — | — | — |
| distance.test | COMPILE | 0.137835 | 0.287258 | 0.341779 | — | — | — |
| empty.test | COMPILE | 0.122249 | 0.258542 | 0.306581 | — | — | — |
| equal.test | COMPILE | 0.143131 | 0.306221 | 0.337425 | — | — | — |
| erase.test | COMPILE | 0.163907 | 0.357754 | 0.401278 | — | — | — |
| erase_range.test | COMPILE | 0.156768 | 0.358348 | 0.379765 | — | — | — |
| eval_if.test | COMPILE | 0.116935 | 0.253177 | 0.284435 | — | — | — |
| filter_view.test | COMPILE | 0.157179 | 0.345456 | 0.370371 | — | — | — |
| find.test | COMPILE | 0.158640 | 0.340206 | 0.362391 | — | — | — |
| find_if.test | COMPILE | 0.153915 | 0.338865 | 0.366132 | — | — | — |
| fold.test | COMPILE | 0.155587 | 0.353327 | 0.392221 | — | — | — |
| for_each.test | RUN | 0.234821 | 0.516705 | 0.604656 | 0.001888 | 0.001950 | 0.001742 |
| front.test | COMPILE | 0.122805 | 0.288400 | 0.312351 | — | — | — |
| get_tag_def.test | COMPILE | 0.114972 | 0.236959 | 0.265563 | — | — | — |
| has_xxx.test | COMPILE | 0.121456 | 0.262058 | 0.299368 | — | — | — |
| identity.test | COMPILE | 0.147730 | 0.276297 | 0.291099 | — | — | — |
| if.test | COMPILE | 0.118743 | 0.238927 | 0.277095 | — | — | — |
| index_of.test | COMPILE | 0.143480 | 0.310028 | 0.358749 | — | — | — |
| inherit.test | COMPILE | 0.116739 | 0.246346 | 0.286816 | — | — | — |
| insert.test | COMPILE | 0.161291 | 0.374695 | 0.415616 | — | — | — |
| insert_range.test | COMPILE | 0.219549 | 0.496063 | 0.602171 | — | — | — |
| int.test | RUN | 0.119212 | 0.270540 | 0.310568 | 0.001551 | 0.001733 | 0.001350 |
| char.test | RUN | 0.116262 | 0.271015 | 0.301559 | 0.001531 | 0.001315 | 0.001667 |
| char_unsigned.test | RUN | 0.114145 | 0.274370 | 0.307116 | 0.001509 | 0.001555 | 0.001825 |
| integral_c.test | RUN | 0.118738 | 0.336631 | 0.388931 | 0.001785 | 0.001727 | 0.001687 |
| integral_c_unsigned.test | RUN | 0.115743 | 0.332743 | 0.378946 | 0.001668 | 0.001712 | 0.001458 |
| is_placeholder.test | COMPILE | 0.110072 | 0.240240 | 0.265966 | — | — | — |
| is_sequence.test | COMPILE | 0.130118 | 0.297114 | 0.328638 | — | — | — |
| iterator_tags.test | COMPILE | 0.107372 | 0.261102 | 0.291471 | — | — | — |
| joint_view.test | COMPILE | 0.132734 | 0.336868 | 0.385216 | — | — | — |
| lambda.test | COMPILE | 0.125334 | 0.302950 | 0.364283 | — | — | — |
| lambda_args.test | COMPILE | 0.122629 | 0.294514 | 0.363001 | — | — | — |
| list.test | COMPILE | 0.129752 | 0.313440 | 0.346965 | — | — | — |
| list_c.test | COMPILE | 0.133119 | 0.307694 | 0.365245 | — | — | — |
| logical.test | COMPILE | 0.107655 | 0.250236 | 0.280049 | — | — | — |
| lower_bound.test | COMPILE | 0.134620 | 0.310995 | 0.360737 | — | — | — |
| map.test | COMPILE | 0.156074 | 0.402611 | 0.447940 | — | — | — |
| max_element.test | COMPILE | 0.131487 | 0.306513 | 0.336925 | — | — | — |
| min_max.test | COMPILE | 0.117530 | 0.268204 | 0.300564 | — | — | — |
| multiset.test | COMPILE | 0.141575 | 0.341271 | 0.376627 | — | — | — |
| next.test | COMPILE | 0.109382 | 0.264229 | 0.276708 | — | — | — |
| no_has_xxx.test | COMPILE | 0.119992 | 0.265343 | 0.307487 | — | — | — |
| numeric_ops.test | COMPILE | 0.122716 | 0.306702 | 0.337780 | — | — | — |
| pair_view.test | COMPILE | 0.154693 | 0.335758 | 0.371185 | — | — | — |
| partition.test | COMPILE | 0.156937 | 0.378152 | 0.417178 | — | — | — |
| pop_front.test | COMPILE | 0.131063 | 0.301311 | 0.337309 | — | — | — |
| push_back.test | COMPILE | 0.109648 | 0.257589 | 0.292118 | — | — | — |
| push_front.test | COMPILE | 0.123833 | 0.303648 | 0.341514 | — | — | — |
| quote.test | COMPILE | 0.107678 | 0.254754 | 0.280677 | — | — | — |
| range_c.test | COMPILE | 0.125152 | 0.321178 | 0.355182 | — | — | — |
| remove.test | COMPILE | 0.136269 | 0.340419 | 0.372752 | — | — | — |
| remove_if.test | COMPILE | 0.145073 | 0.336617 | 0.382983 | — | — | — |
| replace.test | COMPILE | 0.152634 | 0.359773 | 0.406003 | — | — | — |
| replace_if.test | COMPILE | 0.155764 | 0.376809 | 0.413250 | — | — | — |
| reverse.test | COMPILE | 0.147213 | 0.347836 | 0.392310 | — | — | — |
| same_as.test | COMPILE | 0.122702 | 0.274443 | 0.288317 | — | — | — |
| set.test | COMPILE | 0.200566 | 0.502006 | 0.587005 | — | — | — |
| set_c.test | COMPILE | 0.144249 | 0.338914 | 0.388924 | — | — | — |
| single_view.test | COMPILE | 0.135869 | 0.317622 | 0.340959 | — | — | — |
| size.test | COMPILE | 0.121334 | 0.305791 | 0.322816 | — | — | — |
| size_t.test | RUN | 0.113257 | 0.289258 | 0.308898 | 0.001650 | 0.001774 | 0.001895 |
| sizeof.test | COMPILE | 0.107946 | 0.246961 | 0.275935 | — | — | — |
| sort.test | COMPILE | 0.166253 | 0.393036 | 0.464528 | — | — | — |
| stable_partition.test | COMPILE | 0.156749 | 0.380727 | 0.439655 | — | — | — |
| transform.test | COMPILE | 0.188229 | 0.403486 | 0.459943 | — | — | — |
| transform_view.test | COMPILE | 0.166355 | 0.323396 | 0.355271 | — | — | — |
| unique.test | COMPILE | 0.161091 | 0.341947 | 0.360182 | — | — | — |
| unpack_args.test | COMPILE | 0.142432 | 0.320347 | 0.336582 | — | — | — |
| upper_bound.test | COMPILE | 0.137802 | 0.328464 | 0.345059 | — | — | — |
| vector.test | COMPILE | 0.154940 | 0.376200 | 0.411214 | — | — | — |
| vector_c.test | COMPILE | 0.137778 | 0.327545 | 0.350150 | — | — | — |
| zip_view.test | COMPILE | 0.187799 | 0.474763 | 0.508438 | — | — | — |
| string.test | RUN | 0.279460 | 0.919791 | 0.790446 | 0.001360 | 0.001296 | 0.001266 |
| issue_69.test | RUN | 0.014205 | 0.039044 | 0.040605 | 0.000626 | 0.000643 | 0.001218 |
| issue_84.test | RUN | 0.024598 | 0.070590 | 0.071234 | 0.000667 | 0.000660 | 0.001151 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.025×, 0.999× | 0.952× |
| clang | 1.107× | 1.083×, 1.131× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000879s | 0.000877s | 0.000943s | byte equality observed |
| char.test | 10 | 0.000890s | 0.000898s | 0.000924s | byte equality observed |
| char_unsigned.test | 10 | 0.000886s | 0.000887s | 0.000946s | byte equality observed |
| for_each.test | 10 | 0.000886s | 0.000883s | 0.000935s | byte equality observed |
| int.test | 10 | 0.000905s | 0.000844s | 0.000919s | byte equality observed |
| integral_c.test | 10 | 0.000894s | 0.000841s | 0.000895s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000888s | 0.000841s | 0.000935s | byte equality observed |
| issue_69.test | 10 | 0.000410s | 0.000407s | 0.000895s | byte equality observed |
| issue_84.test | 10 | 0.000421s | 0.000408s | 0.000906s | byte equality observed |
| size_t.test | 10 | 0.000898s | 0.000853s | 0.000914s | byte equality observed |
| string.test | 10 | 0.000905s | 0.000860s | 0.000927s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
