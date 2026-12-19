# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.276550 | 0.860393 | 0.792814 | — | — | — |
| largest_int.test | COMPILE | 0.099436 | 0.241775 | 0.294733 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011810 | 0.029387 | 0.033444 | — | — | — |
| template_arity.test | COMPILE | 0.098502 | 0.240099 | 0.291221 | — | — | — |
| is_seq.test | COMPILE | 0.003282 | 0.010548 | 0.020959 | — | — | — |
| token_equal.test | COMPILE | 0.003486 | 0.011111 | 0.021208 | — | — | — |
| advance.test | COMPILE | 0.107192 | 0.266294 | 0.318528 | — | — | — |
| always.test | COMPILE | 0.111433 | 0.278840 | 0.319336 | — | — | — |
| apply.test | COMPILE | 0.112713 | 0.289781 | 0.341867 | — | — | — |
| apply_wrap.test | COMPILE | 0.100965 | 0.245561 | 0.296143 | — | — | — |
| arithmetic.test | COMPILE | 0.110730 | 0.280723 | 0.319361 | — | — | — |
| as_sequence.test | COMPILE | 0.112790 | 0.298275 | 0.345170 | — | — | — |
| assert.test | COMPILE | 0.026571 | 0.056875 | 0.066022 | — | — | — |
| at.test | COMPILE | 0.115939 | 0.297507 | 0.349117 | — | — | — |
| back.test | COMPILE | 0.110109 | 0.286603 | 0.328868 | — | — | — |
| bind.test | COMPILE | 0.110038 | 0.272595 | 0.321501 | — | — | — |
| bitwise.test | COMPILE | 0.108694 | 0.281388 | 0.327233 | — | — | — |
| bool.test | RUN | 0.098174 | 0.249174 | 0.296253 | 0.001225 | 0.001411 | 0.001241 |
| comparison.test | COMPILE | 0.107193 | 0.283749 | 0.311812 | — | — | — |
| contains.test | COMPILE | 0.129404 | 0.332383 | 0.382801 | — | — | — |
| copy.test | COMPILE | 0.157443 | 0.407158 | 0.465566 | — | — | — |
| copy_if.test | COMPILE | 0.129956 | 0.361683 | 0.413291 | — | — | — |
| count.test | COMPILE | 0.129919 | 0.324794 | 0.400527 | — | — | — |
| count_if.test | COMPILE | 0.136461 | 0.347305 | 0.414002 | — | — | — |
| deque.test | COMPILE | 0.130682 | 0.338499 | 0.389574 | — | — | — |
| distance.test | COMPILE | 0.118931 | 0.308901 | 0.362998 | — | — | — |
| empty.test | COMPILE | 0.105631 | 0.270271 | 0.316430 | — | — | — |
| equal.test | COMPILE | 0.123381 | 0.320112 | 0.370985 | — | — | — |
| erase.test | COMPILE | 0.139687 | 0.365394 | 0.430172 | — | — | — |
| erase_range.test | COMPILE | 0.136695 | 0.349588 | 0.414231 | — | — | — |
| eval_if.test | COMPILE | 0.096210 | 0.246445 | 0.292044 | — | — | — |
| filter_view.test | COMPILE | 0.137059 | 0.352504 | 0.400005 | — | — | — |
| find.test | COMPILE | 0.130722 | 0.335844 | 0.392542 | — | — | — |
| find_if.test | COMPILE | 0.128772 | 0.342283 | 0.409073 | — | — | — |
| fold.test | COMPILE | 0.138135 | 0.360762 | 0.433061 | — | — | — |
| for_each.test | RUN | 0.206826 | 0.530321 | 0.674822 | 0.001067 | 0.001452 | 0.001330 |
| front.test | COMPILE | 0.108657 | 0.284314 | 0.334296 | — | — | — |
| get_tag_def.test | COMPILE | 0.098435 | 0.246642 | 0.295456 | — | — | — |
| has_xxx.test | COMPILE | 0.108579 | 0.259633 | 0.339463 | — | — | — |
| identity.test | COMPILE | 0.111126 | 0.279061 | 0.330412 | — | — | — |
| if.test | COMPILE | 0.097799 | 0.244898 | 0.297761 | — | — | — |
| index_of.test | COMPILE | 0.128010 | 0.317737 | 0.382733 | — | — | — |
| inherit.test | COMPILE | 0.099916 | 0.252478 | 0.310604 | — | — | — |
| insert.test | COMPILE | 0.140988 | 0.379294 | 0.448810 | — | — | — |
| insert_range.test | COMPILE | 0.194935 | 0.509589 | 0.631376 | — | — | — |
| int.test | RUN | 0.103858 | 0.274377 | 0.326850 | 0.001290 | 0.001393 | 0.001120 |
| char.test | RUN | 0.104889 | 0.282462 | 0.323469 | 0.001142 | 0.000860 | 0.001296 |
| char_unsigned.test | RUN | 0.105146 | 0.273510 | 0.323852 | 0.001170 | 0.001498 | 0.001167 |
| integral_c.test | RUN | 0.114786 | 0.354293 | 0.405692 | 0.001309 | 0.001426 | 0.001296 |
| integral_c_unsigned.test | RUN | 0.122879 | 0.355411 | 0.390514 | 0.001107 | 0.001260 | 0.001098 |
| is_placeholder.test | COMPILE | 0.097814 | 0.247236 | 0.295960 | — | — | — |
| is_sequence.test | COMPILE | 0.117727 | 0.299667 | 0.353983 | — | — | — |
| iterator_tags.test | COMPILE | 0.104258 | 0.255087 | 0.299822 | — | — | — |
| joint_view.test | COMPILE | 0.129908 | 0.347842 | 0.404669 | — | — | — |
| lambda.test | COMPILE | 0.125349 | 0.314795 | 0.374626 | — | — | — |
| lambda_args.test | COMPILE | 0.113430 | 0.299498 | 0.377236 | — | — | — |
| list.test | COMPILE | 0.120911 | 0.321794 | 0.356615 | — | — | — |
| list_c.test | COMPILE | 0.121075 | 0.303979 | 0.374217 | — | — | — |
| logical.test | COMPILE | 0.099556 | 0.249061 | 0.295492 | — | — | — |
| lower_bound.test | COMPILE | 0.126387 | 0.329678 | 0.376437 | — | — | — |
| map.test | COMPILE | 0.149851 | 0.401729 | 0.474489 | — | — | — |
| max_element.test | COMPILE | 0.117773 | 0.307717 | 0.356411 | — | — | — |
| min_max.test | COMPILE | 0.100156 | 0.253861 | 0.309451 | — | — | — |
| multiset.test | COMPILE | 0.124066 | 0.343816 | 0.391516 | — | — | — |
| next.test | COMPILE | 0.099657 | 0.248737 | 0.295385 | — | — | — |
| no_has_xxx.test | COMPILE | 0.106169 | 0.265247 | 0.327995 | — | — | — |
| numeric_ops.test | COMPILE | 0.112245 | 0.296634 | 0.341673 | — | — | — |
| pair_view.test | COMPILE | 0.131173 | 0.344083 | 0.401687 | — | — | — |
| partition.test | COMPILE | 0.144218 | 0.372210 | 0.441302 | — | — | — |
| pop_front.test | COMPILE | 0.118959 | 0.305578 | 0.362531 | — | — | — |
| push_back.test | COMPILE | 0.101118 | 0.257988 | 0.301129 | — | — | — |
| push_front.test | COMPILE | 0.120384 | 0.315107 | 0.359581 | — | — | — |
| quote.test | COMPILE | 0.101828 | 0.249299 | 0.297396 | — | — | — |
| range_c.test | COMPILE | 0.125016 | 0.326004 | 0.379207 | — | — | — |
| remove.test | COMPILE | 0.132623 | 0.344500 | 0.394467 | — | — | — |
| remove_if.test | COMPILE | 0.132506 | 0.358739 | 0.418274 | — | — | — |
| replace.test | COMPILE | 0.142694 | 0.392689 | 0.443968 | — | — | — |
| replace_if.test | COMPILE | 0.149567 | 0.392501 | 0.448462 | — | — | — |
| reverse.test | COMPILE | 0.140804 | 0.363064 | 0.413162 | — | — | — |
| same_as.test | COMPILE | 0.098319 | 0.265825 | 0.316638 | — | — | — |
| set.test | COMPILE | 0.187808 | 0.513701 | 0.627930 | — | — | — |
| set_c.test | COMPILE | 0.139711 | 0.348202 | 0.417594 | — | — | — |
| single_view.test | COMPILE | 0.125784 | 0.325046 | 0.381396 | — | — | — |
| size.test | COMPILE | 0.120582 | 0.305582 | 0.351673 | — | — | — |
| size_t.test | RUN | 0.105837 | 0.276195 | 0.322149 | 0.001165 | 0.001367 | 0.001125 |
| sizeof.test | COMPILE | 0.098341 | 0.241781 | 0.284361 | — | — | — |
| sort.test | COMPILE | 0.154434 | 0.405444 | 0.468001 | — | — | — |
| stable_partition.test | COMPILE | 0.141733 | 0.384082 | 0.431646 | — | — | — |
| transform.test | COMPILE | 0.147750 | 0.410123 | 0.475635 | — | — | — |
| transform_view.test | COMPILE | 0.124327 | 0.331584 | 0.376702 | — | — | — |
| unique.test | COMPILE | 0.135917 | 0.336751 | 0.388043 | — | — | — |
| unpack_args.test | COMPILE | 0.124442 | 0.315844 | 0.362552 | — | — | — |
| upper_bound.test | COMPILE | 0.124998 | 0.322559 | 0.372433 | — | — | — |
| vector.test | COMPILE | 0.143602 | 0.391687 | 0.441357 | — | — | — |
| vector_c.test | COMPILE | 0.126263 | 0.320450 | 0.390329 | — | — | — |
| zip_view.test | COMPILE | 0.180281 | 0.488885 | 0.544802 | — | — | — |
| string.test | RUN | 0.273181 | 0.955914 | 0.839771 | 0.000863 | 0.000970 | 0.000905 |
| issue_69.test | RUN | 0.013121 | 0.036626 | 0.038688 | 0.000358 | 0.000519 | 0.001160 |
| issue_84.test | RUN | 0.029786 | 0.071630 | 0.071149 | 0.000373 | 0.000421 | 0.000821 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.993×, 0.996× | 1.024× |
| clang | 1.127× | 1.119×, 1.136× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000809s | 0.000819s | 0.000790s | byte equality observed |
| char.test | 10 | 0.000820s | 0.000813s | 0.000821s | byte equality observed |
| char_unsigned.test | 10 | 0.000818s | 0.000797s | 0.000792s | byte equality observed |
| for_each.test | 10 | 0.000803s | 0.000792s | 0.000816s | byte equality observed |
| int.test | 10 | 0.000780s | 0.000790s | 0.000816s | byte equality observed |
| integral_c.test | 10 | 0.000780s | 0.000789s | 0.000813s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000782s | 0.000777s | 0.000806s | byte equality observed |
| issue_69.test | 10 | 0.000363s | 0.000364s | 0.000813s | byte equality observed |
| issue_84.test | 10 | 0.000359s | 0.000354s | 0.000794s | byte equality observed |
| size_t.test | 10 | 0.000778s | 0.000773s | 0.000774s | byte equality observed |
| string.test | 10 | 0.000790s | 0.000816s | 0.000812s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
