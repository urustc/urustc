# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.285745 | 0.851866 | 0.803960 | — | — | — |
| largest_int.test | COMPILE | 0.104139 | 0.238353 | 0.281876 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012084 | 0.028944 | 0.031375 | — | — | — |
| template_arity.test | COMPILE | 0.104255 | 0.234181 | 0.263233 | — | — | — |
| is_seq.test | COMPILE | 0.003752 | 0.010388 | 0.022240 | — | — | — |
| token_equal.test | COMPILE | 0.003816 | 0.010872 | 0.021315 | — | — | — |
| advance.test | COMPILE | 0.114230 | 0.273602 | 0.312179 | — | — | — |
| always.test | COMPILE | 0.115049 | 0.271590 | 0.340427 | — | — | — |
| apply.test | COMPILE | 0.122166 | 0.286927 | 0.345431 | — | — | — |
| apply_wrap.test | COMPILE | 0.106688 | 0.244588 | 0.288651 | — | — | — |
| arithmetic.test | COMPILE | 0.117519 | 0.277972 | 0.333934 | — | — | — |
| as_sequence.test | COMPILE | 0.123590 | 0.296695 | 0.351230 | — | — | — |
| assert.test | COMPILE | 0.028385 | 0.055403 | 0.065336 | — | — | — |
| at.test | COMPILE | 0.122738 | 0.296613 | 0.352634 | — | — | — |
| back.test | COMPILE | 0.118503 | 0.282855 | 0.330376 | — | — | — |
| bind.test | COMPILE | 0.117128 | 0.269573 | 0.328123 | — | — | — |
| bitwise.test | COMPILE | 0.114513 | 0.273363 | 0.333750 | — | — | — |
| bool.test | RUN | 0.106235 | 0.244815 | 0.299475 | 0.001363 | 0.001165 | 0.001067 |
| comparison.test | COMPILE | 0.116144 | 0.272338 | 0.325572 | — | — | — |
| contains.test | COMPILE | 0.136691 | 0.332527 | 0.392639 | — | — | — |
| copy.test | COMPILE | 0.162050 | 0.390676 | 0.472797 | — | — | — |
| copy_if.test | COMPILE | 0.146294 | 0.359184 | 0.415603 | — | — | — |
| count.test | COMPILE | 0.141845 | 0.329207 | 0.398894 | — | — | — |
| count_if.test | COMPILE | 0.146709 | 0.347377 | 0.411753 | — | — | — |
| deque.test | COMPILE | 0.138928 | 0.334315 | 0.394960 | — | — | — |
| distance.test | COMPILE | 0.129461 | 0.304944 | 0.368124 | — | — | — |
| empty.test | COMPILE | 0.114836 | 0.273981 | 0.322220 | — | — | — |
| equal.test | COMPILE | 0.135597 | 0.319104 | 0.368766 | — | — | — |
| erase.test | COMPILE | 0.152396 | 0.369798 | 0.436986 | — | — | — |
| erase_range.test | COMPILE | 0.143851 | 0.356195 | 0.411771 | — | — | — |
| eval_if.test | COMPILE | 0.107828 | 0.251062 | 0.298601 | — | — | — |
| filter_view.test | COMPILE | 0.145944 | 0.349424 | 0.409675 | — | — | — |
| find.test | COMPILE | 0.140647 | 0.340344 | 0.392328 | — | — | — |
| find_if.test | COMPILE | 0.144144 | 0.344764 | 0.398563 | — | — | — |
| fold.test | COMPILE | 0.149016 | 0.364438 | 0.430449 | — | — | — |
| for_each.test | RUN | 0.222149 | 0.524276 | 0.665415 | 0.001211 | 0.001238 | 0.001194 |
| front.test | COMPILE | 0.118366 | 0.291364 | 0.336678 | — | — | — |
| get_tag_def.test | COMPILE | 0.105311 | 0.242343 | 0.290696 | — | — | — |
| has_xxx.test | COMPILE | 0.117722 | 0.262860 | 0.329143 | — | — | — |
| identity.test | COMPILE | 0.119123 | 0.281328 | 0.326832 | — | — | — |
| if.test | COMPILE | 0.108416 | 0.240095 | 0.287434 | — | — | — |
| index_of.test | COMPILE | 0.135558 | 0.318996 | 0.370802 | — | — | — |
| inherit.test | COMPILE | 0.111884 | 0.246065 | 0.305492 | — | — | — |
| insert.test | COMPILE | 0.151440 | 0.381405 | 0.448733 | — | — | — |
| insert_range.test | COMPILE | 0.211044 | 0.507404 | 0.646831 | — | — | — |
| int.test | RUN | 0.112458 | 0.273365 | 0.323982 | 0.001226 | 0.001134 | 0.001261 |
| char.test | RUN | 0.113601 | 0.275399 | 0.335490 | 0.001223 | 0.001102 | 0.001162 |
| char_unsigned.test | RUN | 0.113497 | 0.263761 | 0.323609 | 0.001332 | 0.001245 | 0.001127 |
| integral_c.test | RUN | 0.127409 | 0.357030 | 0.399597 | 0.001283 | 0.001221 | 0.001048 |
| integral_c_unsigned.test | RUN | 0.124575 | 0.351240 | 0.402156 | 0.001359 | 0.001222 | 0.001146 |
| is_placeholder.test | COMPILE | 0.106328 | 0.244711 | 0.302360 | — | — | — |
| is_sequence.test | COMPILE | 0.134150 | 0.306733 | 0.351968 | — | — | — |
| iterator_tags.test | COMPILE | 0.112270 | 0.256051 | 0.300724 | — | — | — |
| joint_view.test | COMPILE | 0.144344 | 0.346985 | 0.411288 | — | — | — |
| lambda.test | COMPILE | 0.135074 | 0.315872 | 0.370623 | — | — | — |
| lambda_args.test | COMPILE | 0.128553 | 0.305447 | 0.368098 | — | — | — |
| list.test | COMPILE | 0.129238 | 0.317960 | 0.363779 | — | — | — |
| list_c.test | COMPILE | 0.131456 | 0.310632 | 0.371781 | — | — | — |
| logical.test | COMPILE | 0.108285 | 0.253330 | 0.297422 | — | — | — |
| lower_bound.test | COMPILE | 0.140682 | 0.316460 | 0.374479 | — | — | — |
| map.test | COMPILE | 0.161236 | 0.403225 | 0.478598 | — | — | — |
| max_element.test | COMPILE | 0.134259 | 0.299604 | 0.356292 | — | — | — |
| min_max.test | COMPILE | 0.111574 | 0.256434 | 0.308924 | — | — | — |
| multiset.test | COMPILE | 0.140790 | 0.339612 | 0.389392 | — | — | — |
| next.test | COMPILE | 0.107568 | 0.246810 | 0.298724 | — | — | — |
| no_has_xxx.test | COMPILE | 0.118230 | 0.263398 | 0.327800 | — | — | — |
| numeric_ops.test | COMPILE | 0.127935 | 0.294877 | 0.343749 | — | — | — |
| pair_view.test | COMPILE | 0.145553 | 0.342310 | 0.397479 | — | — | — |
| partition.test | COMPILE | 0.155505 | 0.378603 | 0.441368 | — | — | — |
| pop_front.test | COMPILE | 0.130989 | 0.307984 | 0.356923 | — | — | — |
| push_back.test | COMPILE | 0.110828 | 0.254790 | 0.298840 | — | — | — |
| push_front.test | COMPILE | 0.127401 | 0.312392 | 0.358727 | — | — | — |
| quote.test | COMPILE | 0.106106 | 0.247285 | 0.298792 | — | — | — |
| range_c.test | COMPILE | 0.135400 | 0.327374 | 0.379362 | — | — | — |
| remove.test | COMPILE | 0.140303 | 0.338544 | 0.391840 | — | — | — |
| remove_if.test | COMPILE | 0.146050 | 0.356914 | 0.411840 | — | — | — |
| replace.test | COMPILE | 0.154060 | 0.388872 | 0.444702 | — | — | — |
| replace_if.test | COMPILE | 0.155329 | 0.391990 | 0.448043 | — | — | — |
| reverse.test | COMPILE | 0.149993 | 0.366090 | 0.419860 | — | — | — |
| same_as.test | COMPILE | 0.116581 | 0.263993 | 0.319528 | — | — | — |
| set.test | COMPILE | 0.197116 | 0.512993 | 0.625884 | — | — | — |
| set_c.test | COMPILE | 0.149617 | 0.340413 | 0.423557 | — | — | — |
| single_view.test | COMPILE | 0.129421 | 0.317072 | 0.366864 | — | — | — |
| size.test | COMPILE | 0.126444 | 0.301645 | 0.352003 | — | — | — |
| size_t.test | RUN | 0.113299 | 0.280778 | 0.322464 | 0.001343 | 0.001238 | 0.001144 |
| sizeof.test | COMPILE | 0.106093 | 0.249943 | 0.282852 | — | — | — |
| sort.test | COMPILE | 0.165879 | 0.401136 | 0.475938 | — | — | — |
| stable_partition.test | COMPILE | 0.153018 | 0.379797 | 0.436307 | — | — | — |
| transform.test | COMPILE | 0.165157 | 0.410603 | 0.482817 | — | — | — |
| transform_view.test | COMPILE | 0.132803 | 0.336525 | 0.378621 | — | — | — |
| unique.test | COMPILE | 0.143898 | 0.335436 | 0.401078 | — | — | — |
| unpack_args.test | COMPILE | 0.131770 | 0.314070 | 0.367404 | — | — | — |
| upper_bound.test | COMPILE | 0.137194 | 0.323204 | 0.376962 | — | — | — |
| vector.test | COMPILE | 0.154547 | 0.385468 | 0.439831 | — | — | — |
| vector_c.test | COMPILE | 0.139839 | 0.317261 | 0.396249 | — | — | — |
| zip_view.test | COMPILE | 0.186561 | 0.479674 | 0.553979 | — | — | — |
| string.test | RUN | 0.294881 | 0.955154 | 0.844362 | 0.001079 | 0.000872 | 0.000833 |
| issue_69.test | RUN | 0.012751 | 0.037514 | 0.037208 | 0.000463 | 0.000511 | 0.001073 |
| issue_84.test | RUN | 0.025229 | 0.069653 | 0.070994 | 0.000423 | 0.000380 | 0.000797 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.003×, 1.007× | 0.996× |
| clang | 1.105× | 1.086×, 1.125× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000797s | 0.000797s | 0.000816s | byte equality observed |
| char.test | 10 | 0.000773s | 0.000808s | 0.000793s | byte equality observed |
| char_unsigned.test | 10 | 0.000811s | 0.000821s | 0.000830s | byte equality observed |
| for_each.test | 10 | 0.000809s | 0.000847s | 0.000803s | byte equality observed |
| int.test | 10 | 0.000802s | 0.000791s | 0.000813s | byte equality observed |
| integral_c.test | 10 | 0.000798s | 0.000797s | 0.000810s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000797s | 0.000779s | 0.000768s | byte equality observed |
| issue_69.test | 10 | 0.000368s | 0.000364s | 0.000785s | byte equality observed |
| issue_84.test | 10 | 0.000370s | 0.000365s | 0.000769s | byte equality observed |
| size_t.test | 10 | 0.000801s | 0.000784s | 0.000785s | byte equality observed |
| string.test | 10 | 0.000783s | 0.000813s | 0.000808s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
