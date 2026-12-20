# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.348625 | 1.010506 | 1.030885 | — | — | — |
| largest_int.test | COMPILE | 0.132603 | 0.283026 | 0.364287 | — | — | — |
| msvc_is_class.test | COMPILE | 0.016382 | 0.038395 | 0.040676 | — | — | — |
| template_arity.test | COMPILE | 0.132672 | 0.282337 | 0.366592 | — | — | — |
| is_seq.test | COMPILE | 0.004743 | 0.013569 | 0.026462 | — | — | — |
| token_equal.test | COMPILE | 0.004624 | 0.014308 | 0.025658 | — | — | — |
| advance.test | COMPILE | 0.142088 | 0.329391 | 0.397626 | — | — | — |
| always.test | COMPILE | 0.146035 | 0.335967 | 0.437232 | — | — | — |
| apply.test | COMPILE | 0.156638 | 0.339080 | 0.457666 | — | — | — |
| apply_wrap.test | COMPILE | 0.135270 | 0.294090 | 0.377292 | — | — | — |
| arithmetic.test | COMPILE | 0.146507 | 0.339852 | 0.439244 | — | — | — |
| as_sequence.test | COMPILE | 0.152374 | 0.361250 | 0.464621 | — | — | — |
| assert.test | COMPILE | 0.036730 | 0.072591 | 0.086931 | — | — | — |
| at.test | COMPILE | 0.151446 | 0.360385 | 0.457997 | — | — | — |
| back.test | COMPILE | 0.146307 | 0.344288 | 0.440632 | — | — | — |
| bind.test | COMPILE | 0.144705 | 0.331652 | 0.424878 | — | — | — |
| bitwise.test | COMPILE | 0.142484 | 0.332157 | 0.438581 | — | — | — |
| bool.test | RUN | 0.131670 | 0.291143 | 0.393537 | 0.001458 | 0.001744 | 0.001653 |
| comparison.test | COMPILE | 0.144093 | 0.335043 | 0.428045 | — | — | — |
| contains.test | COMPILE | 0.172172 | 0.406681 | 0.500804 | — | — | — |
| copy.test | COMPILE | 0.202668 | 0.482121 | 0.613527 | — | — | — |
| copy_if.test | COMPILE | 0.179826 | 0.422980 | 0.537243 | — | — | — |
| count.test | COMPILE | 0.175177 | 0.396417 | 0.523608 | — | — | — |
| count_if.test | COMPILE | 0.181646 | 0.415060 | 0.534319 | — | — | — |
| deque.test | COMPILE | 0.174242 | 0.400226 | 0.518185 | — | — | — |
| distance.test | COMPILE | 0.159977 | 0.375887 | 0.476358 | — | — | — |
| empty.test | COMPILE | 0.142522 | 0.287585 | 0.425003 | — | — | — |
| equal.test | COMPILE | 0.165211 | 0.393417 | 0.481993 | — | — | — |
| erase.test | COMPILE | 0.187566 | 0.445823 | 0.563938 | — | — | — |
| erase_range.test | COMPILE | 0.176116 | 0.432677 | 0.530618 | — | — | — |
| eval_if.test | COMPILE | 0.133108 | 0.297258 | 0.391746 | — | — | — |
| filter_view.test | COMPILE | 0.179172 | 0.420416 | 0.516377 | — | — | — |
| find.test | COMPILE | 0.174583 | 0.399226 | 0.500915 | — | — | — |
| find_if.test | COMPILE | 0.177672 | 0.411260 | 0.519676 | — | — | — |
| fold.test | COMPILE | 0.185779 | 0.426518 | 0.556220 | — | — | — |
| for_each.test | RUN | 0.270221 | 0.650160 | 0.857140 | 0.001491 | 0.001757 | 0.001613 |
| front.test | COMPILE | 0.146631 | 0.341108 | 0.422354 | — | — | — |
| get_tag_def.test | COMPILE | 0.130718 | 0.310713 | 0.394726 | — | — | — |
| has_xxx.test | COMPILE | 0.145533 | 0.323078 | 0.427524 | — | — | — |
| identity.test | COMPILE | 0.149156 | 0.334062 | 0.435349 | — | — | — |
| if.test | COMPILE | 0.132984 | 0.296745 | 0.402521 | — | — | — |
| index_of.test | COMPILE | 0.166356 | 0.387329 | 0.485629 | — | — | — |
| inherit.test | COMPILE | 0.137401 | 0.309945 | 0.407327 | — | — | — |
| insert.test | COMPILE | 0.194519 | 0.446771 | 0.575814 | — | — | — |
| insert_range.test | COMPILE | 0.257662 | 0.608404 | 0.828263 | — | — | — |
| int.test | RUN | 0.140302 | 0.333411 | 0.415413 | 0.001653 | 0.001604 | 0.001490 |
| char.test | RUN | 0.140162 | 0.335856 | 0.425902 | 0.001555 | 0.001658 | 0.001360 |
| char_unsigned.test | RUN | 0.142610 | 0.336996 | 0.409826 | 0.001539 | 0.001962 | 0.001664 |
| integral_c.test | RUN | 0.156789 | 0.414114 | 0.526749 | 0.001463 | 0.001715 | 0.001533 |
| integral_c_unsigned.test | RUN | 0.152847 | 0.424846 | 0.524604 | 0.001510 | 0.001659 | 0.001198 |
| is_placeholder.test | COMPILE | 0.131276 | 0.289155 | 0.353414 | — | — | — |
| is_sequence.test | COMPILE | 0.160471 | 0.364652 | 0.467142 | — | — | — |
| iterator_tags.test | COMPILE | 0.135780 | 0.309626 | 0.405771 | — | — | — |
| joint_view.test | COMPILE | 0.176506 | 0.409142 | 0.533632 | — | — | — |
| lambda.test | COMPILE | 0.164706 | 0.382769 | 0.494666 | — | — | — |
| lambda_args.test | COMPILE | 0.156235 | 0.355328 | 0.495766 | — | — | — |
| list.test | COMPILE | 0.161634 | 0.382676 | 0.494621 | — | — | — |
| list_c.test | COMPILE | 0.158991 | 0.375171 | 0.499079 | — | — | — |
| logical.test | COMPILE | 0.133291 | 0.301209 | 0.402687 | — | — | — |
| lower_bound.test | COMPILE | 0.168791 | 0.377259 | 0.487681 | — | — | — |
| map.test | COMPILE | 0.199835 | 0.466861 | 0.608967 | — | — | — |
| max_element.test | COMPILE | 0.164268 | 0.371961 | 0.475068 | — | — | — |
| min_max.test | COMPILE | 0.136566 | 0.306568 | 0.415706 | — | — | — |
| multiset.test | COMPILE | 0.171179 | 0.411062 | 0.510585 | — | — | — |
| next.test | COMPILE | 0.132512 | 0.299397 | 0.388352 | — | — | — |
| no_has_xxx.test | COMPILE | 0.141883 | 0.311349 | 0.431352 | — | — | — |
| numeric_ops.test | COMPILE | 0.152071 | 0.363560 | 0.469055 | — | — | — |
| pair_view.test | COMPILE | 0.180004 | 0.412622 | 0.511461 | — | — | — |
| partition.test | COMPILE | 0.191053 | 0.446207 | 0.584412 | — | — | — |
| pop_front.test | COMPILE | 0.159643 | 0.363079 | 0.480409 | — | — | — |
| push_back.test | COMPILE | 0.137102 | 0.306989 | 0.419619 | — | — | — |
| push_front.test | COMPILE | 0.159375 | 0.370859 | 0.484008 | — | — | — |
| quote.test | COMPILE | 0.136871 | 0.298318 | 0.390680 | — | — | — |
| range_c.test | COMPILE | 0.167739 | 0.383811 | 0.494980 | — | — | — |
| remove.test | COMPILE | 0.176892 | 0.408022 | 0.521540 | — | — | — |
| remove_if.test | COMPILE | 0.180502 | 0.427822 | 0.528658 | — | — | — |
| replace.test | COMPILE | 0.189597 | 0.468795 | 0.564320 | — | — | — |
| replace_if.test | COMPILE | 0.192986 | 0.463036 | 0.575871 | — | — | — |
| reverse.test | COMPILE | 0.186235 | 0.432837 | 0.548034 | — | — | — |
| same_as.test | COMPILE | 0.146219 | 0.314433 | 0.412120 | — | — | — |
| set.test | COMPILE | 0.240709 | 0.607058 | 0.806864 | — | — | — |
| set_c.test | COMPILE | 0.182814 | 0.412490 | 0.542243 | — | — | — |
| single_view.test | COMPILE | 0.164640 | 0.381529 | 0.498408 | — | — | — |
| size.test | COMPILE | 0.161203 | 0.363841 | 0.459909 | — | — | — |
| size_t.test | RUN | 0.142311 | 0.337462 | 0.411667 | 0.001714 | 0.001779 | 0.001734 |
| sizeof.test | COMPILE | 0.131402 | 0.297301 | 0.372602 | — | — | — |
| sort.test | COMPILE | 0.200496 | 0.493379 | 0.595433 | — | — | — |
| stable_partition.test | COMPILE | 0.193161 | 0.465635 | 0.576967 | — | — | — |
| transform.test | COMPILE | 0.206329 | 0.486644 | 0.625052 | — | — | — |
| transform_view.test | COMPILE | 0.165611 | 0.402727 | 0.486608 | — | — | — |
| unique.test | COMPILE | 0.173192 | 0.416486 | 0.510383 | — | — | — |
| unpack_args.test | COMPILE | 0.162006 | 0.387681 | 0.470088 | — | — | — |
| upper_bound.test | COMPILE | 0.168434 | 0.377294 | 0.477525 | — | — | — |
| vector.test | COMPILE | 0.187089 | 0.465613 | 0.589650 | — | — | — |
| vector_c.test | COMPILE | 0.171281 | 0.379339 | 0.507370 | — | — | — |
| zip_view.test | COMPILE | 0.234184 | 0.594625 | 0.738646 | — | — | — |
| string.test | RUN | 0.347195 | 1.190184 | 1.049360 | 0.001268 | 0.001370 | 0.001201 |
| issue_69.test | RUN | 0.017804 | 0.046059 | 0.047027 | 0.000598 | 0.000669 | 0.001598 |
| issue_84.test | RUN | 0.030580 | 0.094450 | 0.084933 | 0.000560 | 0.000640 | 0.001234 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.013× | 1.020×, 1.006× | 0.987× |
| clang | 1.098× | 1.097×, 1.098× | 0.983× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000969s | 0.000983s | 0.000967s | byte equality observed |
| char.test | 10 | 0.000991s | 0.001004s | 0.000986s | byte equality observed |
| char_unsigned.test | 10 | 0.000992s | 0.000972s | 0.000977s | byte equality observed |
| for_each.test | 10 | 0.001000s | 0.001027s | 0.001007s | byte equality observed |
| int.test | 10 | 0.000963s | 0.000981s | 0.000959s | byte equality observed |
| integral_c.test | 10 | 0.000972s | 0.000994s | 0.000993s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000997s | 0.001015s | 0.000981s | byte equality observed |
| issue_69.test | 10 | 0.000473s | 0.000465s | 0.000947s | byte equality observed |
| issue_84.test | 10 | 0.000474s | 0.000470s | 0.000961s | byte equality observed |
| size_t.test | 10 | 0.000974s | 0.000991s | 0.000993s | byte equality observed |
| string.test | 10 | 0.000979s | 0.001008s | 0.000963s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
