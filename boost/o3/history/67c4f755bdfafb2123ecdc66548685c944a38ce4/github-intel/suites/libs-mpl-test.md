# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.278032 | 0.843427 | 0.778235 | — | — | — |
| largest_int.test | COMPILE | 0.100075 | 0.235378 | 0.288699 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011832 | 0.028559 | 0.033322 | — | — | — |
| template_arity.test | COMPILE | 0.100901 | 0.231212 | 0.290614 | — | — | — |
| is_seq.test | COMPILE | 0.003442 | 0.010238 | 0.018011 | — | — | — |
| token_equal.test | COMPILE | 0.003535 | 0.010029 | 0.018285 | — | — | — |
| advance.test | COMPILE | 0.109445 | 0.260908 | 0.307595 | — | — | — |
| always.test | COMPILE | 0.111609 | 0.264361 | 0.324009 | — | — | — |
| apply.test | COMPILE | 0.111184 | 0.276415 | 0.337775 | — | — | — |
| apply_wrap.test | COMPILE | 0.101824 | 0.243416 | 0.289951 | — | — | — |
| arithmetic.test | COMPILE | 0.110949 | 0.271484 | 0.322333 | — | — | — |
| as_sequence.test | COMPILE | 0.114281 | 0.295530 | 0.344610 | — | — | — |
| assert.test | COMPILE | 0.027325 | 0.054017 | 0.061173 | — | — | — |
| at.test | COMPILE | 0.116269 | 0.290295 | 0.340835 | — | — | — |
| back.test | COMPILE | 0.109828 | 0.278907 | 0.327455 | — | — | — |
| bind.test | COMPILE | 0.107329 | 0.265762 | 0.310778 | — | — | — |
| bitwise.test | COMPILE | 0.109934 | 0.273568 | 0.325940 | — | — | — |
| bool.test | RUN | 0.098525 | 0.238358 | 0.290296 | 0.001205 | 0.001263 | 0.001034 |
| comparison.test | COMPILE | 0.108321 | 0.264392 | 0.319514 | — | — | — |
| contains.test | COMPILE | 0.129493 | 0.330694 | 0.376489 | — | — | — |
| copy.test | COMPILE | 0.155434 | 0.382596 | 0.463787 | — | — | — |
| copy_if.test | COMPILE | 0.138795 | 0.354153 | 0.409129 | — | — | — |
| count.test | COMPILE | 0.130799 | 0.325398 | 0.392373 | — | — | — |
| count_if.test | COMPILE | 0.136170 | 0.338904 | 0.399891 | — | — | — |
| deque.test | COMPILE | 0.133546 | 0.331058 | 0.388075 | — | — | — |
| distance.test | COMPILE | 0.121402 | 0.298638 | 0.357362 | — | — | — |
| empty.test | COMPILE | 0.108271 | 0.270042 | 0.316848 | — | — | — |
| equal.test | COMPILE | 0.124132 | 0.300465 | 0.359847 | — | — | — |
| erase.test | COMPILE | 0.143401 | 0.353941 | 0.423723 | — | — | — |
| erase_range.test | COMPILE | 0.138514 | 0.341267 | 0.400744 | — | — | — |
| eval_if.test | COMPILE | 0.098543 | 0.245718 | 0.291061 | — | — | — |
| filter_view.test | COMPILE | 0.134256 | 0.346764 | 0.394255 | — | — | — |
| find.test | COMPILE | 0.133978 | 0.336713 | 0.388084 | — | — | — |
| find_if.test | COMPILE | 0.129857 | 0.343364 | 0.398394 | — | — | — |
| fold.test | COMPILE | 0.141420 | 0.356668 | 0.422927 | — | — | — |
| for_each.test | RUN | 0.208812 | 0.510476 | 0.645271 | 0.001269 | 0.001128 | 0.001086 |
| front.test | COMPILE | 0.109292 | 0.282772 | 0.330797 | — | — | — |
| get_tag_def.test | COMPILE | 0.100713 | 0.236401 | 0.284497 | — | — | — |
| has_xxx.test | COMPILE | 0.104620 | 0.262581 | 0.316716 | — | — | — |
| identity.test | COMPILE | 0.109626 | 0.275084 | 0.317985 | — | — | — |
| if.test | COMPILE | 0.096941 | 0.238176 | 0.283281 | — | — | — |
| index_of.test | COMPILE | 0.121403 | 0.314351 | 0.362873 | — | — | — |
| inherit.test | COMPILE | 0.102294 | 0.244075 | 0.286461 | — | — | — |
| insert.test | COMPILE | 0.140638 | 0.373457 | 0.437752 | — | — | — |
| insert_range.test | COMPILE | 0.195667 | 0.507113 | 0.622780 | — | — | — |
| int.test | RUN | 0.104357 | 0.266920 | 0.318321 | 0.001205 | 0.001333 | 0.001091 |
| char.test | RUN | 0.103193 | 0.271110 | 0.321206 | 0.001248 | 0.001088 | 0.001094 |
| char_unsigned.test | RUN | 0.107052 | 0.271663 | 0.314332 | 0.001233 | 0.001286 | 0.000827 |
| integral_c.test | RUN | 0.111740 | 0.347073 | 0.392174 | 0.001189 | 0.001289 | 0.001178 |
| integral_c_unsigned.test | RUN | 0.112635 | 0.343139 | 0.390994 | 0.001088 | 0.001270 | 0.001132 |
| is_placeholder.test | COMPILE | 0.099972 | 0.243861 | 0.281265 | — | — | — |
| is_sequence.test | COMPILE | 0.115448 | 0.299367 | 0.350053 | — | — | — |
| iterator_tags.test | COMPILE | 0.101275 | 0.248943 | 0.303424 | — | — | — |
| joint_view.test | COMPILE | 0.133764 | 0.335589 | 0.401413 | — | — | — |
| lambda.test | COMPILE | 0.118890 | 0.313569 | 0.374264 | — | — | — |
| lambda_args.test | COMPILE | 0.119746 | 0.293245 | 0.366234 | — | — | — |
| list.test | COMPILE | 0.117908 | 0.314005 | 0.368421 | — | — | — |
| list_c.test | COMPILE | 0.120848 | 0.304395 | 0.378114 | — | — | — |
| logical.test | COMPILE | 0.102197 | 0.247891 | 0.293332 | — | — | — |
| lower_bound.test | COMPILE | 0.124488 | 0.316757 | 0.366411 | — | — | — |
| map.test | COMPILE | 0.152126 | 0.395947 | 0.465671 | — | — | — |
| max_element.test | COMPILE | 0.122173 | 0.301354 | 0.357169 | — | — | — |
| min_max.test | COMPILE | 0.105571 | 0.261041 | 0.309467 | — | — | — |
| multiset.test | COMPILE | 0.129378 | 0.336035 | 0.390096 | — | — | — |
| next.test | COMPILE | 0.101205 | 0.247040 | 0.289715 | — | — | — |
| no_has_xxx.test | COMPILE | 0.109391 | 0.255719 | 0.322175 | — | — | — |
| numeric_ops.test | COMPILE | 0.113056 | 0.301663 | 0.355567 | — | — | — |
| pair_view.test | COMPILE | 0.134767 | 0.334025 | 0.397267 | — | — | — |
| partition.test | COMPILE | 0.147192 | 0.371945 | 0.437762 | — | — | — |
| pop_front.test | COMPILE | 0.121309 | 0.300609 | 0.353618 | — | — | — |
| push_back.test | COMPILE | 0.103669 | 0.255249 | 0.303291 | — | — | — |
| push_front.test | COMPILE | 0.120149 | 0.304709 | 0.353349 | — | — | — |
| quote.test | COMPILE | 0.099096 | 0.249307 | 0.291225 | — | — | — |
| range_c.test | COMPILE | 0.127356 | 0.323137 | 0.374398 | — | — | — |
| remove.test | COMPILE | 0.132983 | 0.337961 | 0.387571 | — | — | — |
| remove_if.test | COMPILE | 0.137674 | 0.352828 | 0.412885 | — | — | — |
| replace.test | COMPILE | 0.145835 | 0.386336 | 0.436213 | — | — | — |
| replace_if.test | COMPILE | 0.146457 | 0.388009 | 0.441099 | — | — | — |
| reverse.test | COMPILE | 0.143535 | 0.355088 | 0.408986 | — | — | — |
| same_as.test | COMPILE | 0.111124 | 0.259989 | 0.312364 | — | — | — |
| set.test | COMPILE | 0.186827 | 0.510528 | 0.610762 | — | — | — |
| set_c.test | COMPILE | 0.140953 | 0.344126 | 0.419773 | — | — | — |
| single_view.test | COMPILE | 0.118939 | 0.322108 | 0.363392 | — | — | — |
| size.test | COMPILE | 0.117765 | 0.298081 | 0.348081 | — | — | — |
| size_t.test | RUN | 0.105554 | 0.280201 | 0.323040 | 0.001161 | 0.001207 | 0.001171 |
| sizeof.test | COMPILE | 0.098595 | 0.241291 | 0.276888 | — | — | — |
| sort.test | COMPILE | 0.151357 | 0.389286 | 0.464453 | — | — | — |
| stable_partition.test | COMPILE | 0.145761 | 0.371937 | 0.427473 | — | — | — |
| transform.test | COMPILE | 0.153759 | 0.406047 | 0.478791 | — | — | — |
| transform_view.test | COMPILE | 0.130343 | 0.322116 | 0.373106 | — | — | — |
| unique.test | COMPILE | 0.134285 | 0.337788 | 0.393997 | — | — | — |
| unpack_args.test | COMPILE | 0.123709 | 0.316056 | 0.366756 | — | — | — |
| upper_bound.test | COMPILE | 0.122846 | 0.317347 | 0.376994 | — | — | — |
| vector.test | COMPILE | 0.144734 | 0.385789 | 0.441725 | — | — | — |
| vector_c.test | COMPILE | 0.128864 | 0.311862 | 0.377922 | — | — | — |
| zip_view.test | COMPILE | 0.178448 | 0.482135 | 0.542460 | — | — | — |
| string.test | RUN | 0.282604 | 0.944061 | 0.815525 | 0.000842 | 0.000871 | 0.000810 |
| issue_69.test | RUN | 0.011406 | 0.035415 | 0.035459 | 0.000489 | 0.000496 | 0.001010 |
| issue_84.test | RUN | 0.027590 | 0.071961 | 0.067253 | 0.000390 | 0.000399 | 0.000772 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.025× | 1.013×, 1.037× | 0.997× |
| clang | 1.096× | 1.098×, 1.094× | 1.023× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000796s | 0.000789s | 0.000792s | byte equality observed |
| char.test | 10 | 0.000790s | 0.000815s | 0.000826s | byte equality observed |
| char_unsigned.test | 10 | 0.000790s | 0.000820s | 0.000789s | byte equality observed |
| for_each.test | 10 | 0.000800s | 0.000826s | 0.000797s | byte equality observed |
| int.test | 10 | 0.000804s | 0.000766s | 0.000781s | byte equality observed |
| integral_c.test | 10 | 0.000769s | 0.000793s | 0.000780s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000779s | 0.000793s | 0.000769s | byte equality observed |
| issue_69.test | 10 | 0.000371s | 0.000373s | 0.000775s | byte equality observed |
| issue_84.test | 10 | 0.000365s | 0.000374s | 0.000779s | byte equality observed |
| size_t.test | 10 | 0.000774s | 0.000774s | 0.000774s | byte equality observed |
| string.test | 10 | 0.000782s | 0.000814s | 0.000798s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
