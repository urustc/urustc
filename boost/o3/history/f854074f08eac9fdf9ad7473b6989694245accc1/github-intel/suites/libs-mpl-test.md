# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.280475 | 0.855163 | 0.809288 | — | — | — |
| largest_int.test | COMPILE | 0.102220 | 0.238272 | 0.284821 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011485 | 0.028624 | 0.032452 | — | — | — |
| template_arity.test | COMPILE | 0.102442 | 0.237934 | 0.284639 | — | — | — |
| is_seq.test | COMPILE | 0.003502 | 0.010430 | 0.017374 | — | — | — |
| token_equal.test | COMPILE | 0.003632 | 0.010825 | 0.018285 | — | — | — |
| advance.test | COMPILE | 0.110714 | 0.267672 | 0.302674 | — | — | — |
| always.test | COMPILE | 0.112169 | 0.275727 | 0.327713 | — | — | — |
| apply.test | COMPILE | 0.114989 | 0.285758 | 0.345012 | — | — | — |
| apply_wrap.test | COMPILE | 0.099876 | 0.249368 | 0.289670 | — | — | — |
| arithmetic.test | COMPILE | 0.110898 | 0.274709 | 0.328133 | — | — | — |
| as_sequence.test | COMPILE | 0.119859 | 0.301247 | 0.344075 | — | — | — |
| assert.test | COMPILE | 0.027055 | 0.056319 | 0.061099 | — | — | — |
| at.test | COMPILE | 0.116758 | 0.296211 | 0.344345 | — | — | — |
| back.test | COMPILE | 0.113601 | 0.285011 | 0.327475 | — | — | — |
| bind.test | COMPILE | 0.110392 | 0.267094 | 0.319769 | — | — | — |
| bitwise.test | COMPILE | 0.110161 | 0.276777 | 0.324411 | — | — | — |
| bool.test | RUN | 0.100534 | 0.243091 | 0.296198 | 0.001126 | 0.001296 | 0.000988 |
| comparison.test | COMPILE | 0.107972 | 0.272413 | 0.325246 | — | — | — |
| contains.test | COMPILE | 0.133107 | 0.332663 | 0.379733 | — | — | — |
| copy.test | COMPILE | 0.161767 | 0.399574 | 0.460942 | — | — | — |
| copy_if.test | COMPILE | 0.141007 | 0.356694 | 0.420955 | — | — | — |
| count.test | COMPILE | 0.130594 | 0.329731 | 0.396767 | — | — | — |
| count_if.test | COMPILE | 0.136876 | 0.346645 | 0.402393 | — | — | — |
| deque.test | COMPILE | 0.133852 | 0.336249 | 0.387658 | — | — | — |
| distance.test | COMPILE | 0.125921 | 0.304402 | 0.365285 | — | — | — |
| empty.test | COMPILE | 0.105345 | 0.276345 | 0.319064 | — | — | — |
| equal.test | COMPILE | 0.126747 | 0.317467 | 0.362289 | — | — | — |
| erase.test | COMPILE | 0.142935 | 0.372822 | 0.424242 | — | — | — |
| erase_range.test | COMPILE | 0.134826 | 0.351582 | 0.404571 | — | — | — |
| eval_if.test | COMPILE | 0.101450 | 0.253025 | 0.294821 | — | — | — |
| filter_view.test | COMPILE | 0.137594 | 0.353396 | 0.392721 | — | — | — |
| find.test | COMPILE | 0.129039 | 0.332650 | 0.387027 | — | — | — |
| find_if.test | COMPILE | 0.140458 | 0.350897 | 0.395214 | — | — | — |
| fold.test | COMPILE | 0.141910 | 0.355344 | 0.417608 | — | — | — |
| for_each.test | RUN | 0.211325 | 0.530827 | 0.656686 | 0.001175 | 0.001172 | 0.001117 |
| front.test | COMPILE | 0.109670 | 0.284652 | 0.332405 | — | — | — |
| get_tag_def.test | COMPILE | 0.096672 | 0.246764 | 0.288515 | — | — | — |
| has_xxx.test | COMPILE | 0.107894 | 0.266645 | 0.321348 | — | — | — |
| identity.test | COMPILE | 0.115883 | 0.278682 | 0.323719 | — | — | — |
| if.test | COMPILE | 0.099167 | 0.248933 | 0.285964 | — | — | — |
| index_of.test | COMPILE | 0.124871 | 0.321209 | 0.367440 | — | — | — |
| inherit.test | COMPILE | 0.100633 | 0.255592 | 0.294568 | — | — | — |
| insert.test | COMPILE | 0.147589 | 0.376942 | 0.443637 | — | — | — |
| insert_range.test | COMPILE | 0.197440 | 0.514957 | 0.627790 | — | — | — |
| int.test | RUN | 0.102892 | 0.274604 | 0.325111 | 0.001367 | 0.001308 | 0.001024 |
| char.test | RUN | 0.106479 | 0.274088 | 0.317768 | 0.001354 | 0.001141 | 0.001130 |
| char_unsigned.test | RUN | 0.102854 | 0.278133 | 0.319032 | 0.000932 | 0.001395 | 0.001074 |
| integral_c.test | RUN | 0.115972 | 0.358136 | 0.390347 | 0.001526 | 0.001270 | 0.000915 |
| integral_c_unsigned.test | RUN | 0.118425 | 0.358645 | 0.393615 | 0.000937 | 0.001237 | 0.000935 |
| is_placeholder.test | COMPILE | 0.102853 | 0.247314 | 0.299721 | — | — | — |
| is_sequence.test | COMPILE | 0.126684 | 0.302776 | 0.341799 | — | — | — |
| iterator_tags.test | COMPILE | 0.106432 | 0.260894 | 0.297877 | — | — | — |
| joint_view.test | COMPILE | 0.138837 | 0.349727 | 0.399529 | — | — | — |
| lambda.test | COMPILE | 0.127681 | 0.318683 | 0.370237 | — | — | — |
| lambda_args.test | COMPILE | 0.121333 | 0.297975 | 0.367798 | — | — | — |
| list.test | COMPILE | 0.122596 | 0.323192 | 0.364313 | — | — | — |
| list_c.test | COMPILE | 0.125164 | 0.313175 | 0.379342 | — | — | — |
| logical.test | COMPILE | 0.102348 | 0.250311 | 0.293169 | — | — | — |
| lower_bound.test | COMPILE | 0.129628 | 0.318603 | 0.374812 | — | — | — |
| map.test | COMPILE | 0.150398 | 0.404138 | 0.473722 | — | — | — |
| max_element.test | COMPILE | 0.124773 | 0.305341 | 0.361074 | — | — | — |
| min_max.test | COMPILE | 0.105138 | 0.264728 | 0.301497 | — | — | — |
| multiset.test | COMPILE | 0.132051 | 0.344459 | 0.386205 | — | — | — |
| next.test | COMPILE | 0.102311 | 0.255583 | 0.295674 | — | — | — |
| no_has_xxx.test | COMPILE | 0.108005 | 0.264095 | 0.322979 | — | — | — |
| numeric_ops.test | COMPILE | 0.117237 | 0.303718 | 0.344357 | — | — | — |
| pair_view.test | COMPILE | 0.136002 | 0.345847 | 0.395613 | — | — | — |
| partition.test | COMPILE | 0.149384 | 0.380372 | 0.442308 | — | — | — |
| pop_front.test | COMPILE | 0.123400 | 0.301622 | 0.357698 | — | — | — |
| push_back.test | COMPILE | 0.102839 | 0.251844 | 0.297313 | — | — | — |
| push_front.test | COMPILE | 0.123017 | 0.310912 | 0.361671 | — | — | — |
| quote.test | COMPILE | 0.101230 | 0.250598 | 0.294669 | — | — | — |
| range_c.test | COMPILE | 0.129721 | 0.333656 | 0.374535 | — | — | — |
| remove.test | COMPILE | 0.135669 | 0.350133 | 0.393466 | — | — | — |
| remove_if.test | COMPILE | 0.141840 | 0.363066 | 0.410315 | — | — | — |
| replace.test | COMPILE | 0.150003 | 0.397586 | 0.440760 | — | — | — |
| replace_if.test | COMPILE | 0.151537 | 0.391356 | 0.450975 | — | — | — |
| reverse.test | COMPILE | 0.143586 | 0.366923 | 0.418572 | — | — | — |
| same_as.test | COMPILE | 0.108955 | 0.265716 | 0.313288 | — | — | — |
| set.test | COMPILE | 0.187202 | 0.517052 | 0.618461 | — | — | — |
| set_c.test | COMPILE | 0.137081 | 0.348284 | 0.414398 | — | — | — |
| single_view.test | COMPILE | 0.129963 | 0.325960 | 0.380039 | — | — | — |
| size.test | COMPILE | 0.119966 | 0.308966 | 0.346597 | — | — | — |
| size_t.test | RUN | 0.106421 | 0.278096 | 0.319640 | 0.001203 | 0.001227 | 0.001082 |
| sizeof.test | COMPILE | 0.098453 | 0.245454 | 0.282318 | — | — | — |
| sort.test | COMPILE | 0.155432 | 0.402125 | 0.460777 | — | — | — |
| stable_partition.test | COMPILE | 0.152250 | 0.385280 | 0.437361 | — | — | — |
| transform.test | COMPILE | 0.154740 | 0.412092 | 0.478657 | — | — | — |
| transform_view.test | COMPILE | 0.129546 | 0.331900 | 0.379115 | — | — | — |
| unique.test | COMPILE | 0.135511 | 0.347622 | 0.395058 | — | — | — |
| unpack_args.test | COMPILE | 0.121042 | 0.318064 | 0.363775 | — | — | — |
| upper_bound.test | COMPILE | 0.128695 | 0.325624 | 0.364392 | — | — | — |
| vector.test | COMPILE | 0.147037 | 0.388631 | 0.451586 | — | — | — |
| vector_c.test | COMPILE | 0.131012 | 0.320052 | 0.385897 | — | — | — |
| zip_view.test | COMPILE | 0.184208 | 0.477274 | 0.556173 | — | — | — |
| string.test | RUN | 0.285206 | 0.959014 | 0.844187 | 0.000831 | 0.000922 | 0.000911 |
| issue_69.test | RUN | 0.011930 | 0.035430 | 0.035849 | 0.000452 | 0.000482 | 0.001049 |
| issue_84.test | RUN | 0.029916 | 0.072660 | 0.066709 | 0.000373 | 0.000408 | 0.000767 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.986×, 1.005× | 1.018× |
| clang | 1.106× | 1.093×, 1.119× | 1.023× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000802s | 0.000773s | 0.000802s | byte equality observed |
| char.test | 10 | 0.000801s | 0.000782s | 0.000776s | byte equality observed |
| char_unsigned.test | 10 | 0.000811s | 0.000776s | 0.000801s | byte equality observed |
| for_each.test | 10 | 0.000785s | 0.000804s | 0.000780s | byte equality observed |
| int.test | 10 | 0.000775s | 0.000766s | 0.000805s | byte equality observed |
| integral_c.test | 10 | 0.000779s | 0.000786s | 0.000811s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000808s | 0.000802s | 0.000790s | byte equality observed |
| issue_69.test | 10 | 0.000369s | 0.000371s | 0.000792s | byte equality observed |
| issue_84.test | 10 | 0.000362s | 0.000361s | 0.000783s | byte equality observed |
| size_t.test | 10 | 0.000780s | 0.000793s | 0.000798s | byte equality observed |
| string.test | 10 | 0.000807s | 0.000792s | 0.000790s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
