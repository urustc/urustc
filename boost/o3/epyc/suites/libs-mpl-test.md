# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.490311 | 1.417160 | 1.542763 | — | — | — |
| largest_int.test | COMPILE | 0.173817 | 0.390836 | 0.550090 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020670 | 0.049871 | 0.057151 | — | — | — |
| template_arity.test | COMPILE | 0.166842 | 0.388289 | 0.555114 | — | — | — |
| is_seq.test | COMPILE | 0.006100 | 0.017453 | 0.029316 | — | — | — |
| token_equal.test | COMPILE | 0.005784 | 0.018366 | 0.032720 | — | — | — |
| advance.test | COMPILE | 0.189765 | 0.432604 | 0.654207 | — | — | — |
| always.test | COMPILE | 0.195348 | 0.427568 | 0.641599 | — | — | — |
| apply.test | COMPILE | 0.212620 | 0.477746 | 0.690284 | — | — | — |
| apply_wrap.test | COMPILE | 0.178174 | 0.393198 | 0.604284 | — | — | — |
| arithmetic.test | COMPILE | 0.195410 | 0.463179 | 0.663667 | — | — | — |
| as_sequence.test | COMPILE | 0.209761 | 0.504910 | 0.667962 | — | — | — |
| assert.test | COMPILE | 0.048591 | 0.091737 | 0.119943 | — | — | — |
| at.test | COMPILE | 0.205827 | 0.484245 | 0.704526 | — | — | — |
| back.test | COMPILE | 0.196581 | 0.467049 | 0.663717 | — | — | — |
| bind.test | COMPILE | 0.192099 | 0.436758 | 0.651528 | — | — | — |
| bitwise.test | COMPILE | 0.195697 | 0.453200 | 0.646766 | — | — | — |
| bool.test | RUN | 0.174290 | 0.401965 | 0.621771 | 0.001730 | 0.001860 | 0.001968 |
| comparison.test | COMPILE | 0.190944 | 0.464733 | 0.666472 | — | — | — |
| contains.test | COMPILE | 0.234286 | 0.536853 | 0.746047 | — | — | — |
| copy.test | COMPILE | 0.271800 | 0.657747 | 0.897083 | — | — | — |
| copy_if.test | COMPILE | 0.244205 | 0.566313 | 0.840513 | — | — | — |
| count.test | COMPILE | 0.237341 | 0.538037 | 0.788505 | — | — | — |
| count_if.test | COMPILE | 0.240274 | 0.573254 | 0.826506 | — | — | — |
| deque.test | COMPILE | 0.229891 | 0.555401 | 0.794388 | — | — | — |
| distance.test | COMPILE | 0.218599 | 0.494332 | 0.730826 | — | — | — |
| empty.test | COMPILE | 0.196100 | 0.429921 | 0.626887 | — | — | — |
| equal.test | COMPILE | 0.223927 | 0.529213 | 0.744166 | — | — | — |
| erase.test | COMPILE | 0.256692 | 0.605604 | 0.872566 | — | — | — |
| erase_range.test | COMPILE | 0.240433 | 0.570542 | 0.821675 | — | — | — |
| eval_if.test | COMPILE | 0.179487 | 0.401739 | 0.596784 | — | — | — |
| filter_view.test | COMPILE | 0.240309 | 0.564001 | 0.792134 | — | — | — |
| find.test | COMPILE | 0.232093 | 0.549424 | 0.796172 | — | — | — |
| find_if.test | COMPILE | 0.238409 | 0.568523 | 0.825891 | — | — | — |
| fold.test | COMPILE | 0.248268 | 0.592707 | 0.858163 | — | — | — |
| for_each.test | RUN | 0.366809 | 0.862247 | 1.344604 | 0.001726 | 0.002156 | 0.002095 |
| front.test | COMPILE | 0.197067 | 0.476505 | 0.668934 | — | — | — |
| get_tag_def.test | COMPILE | 0.178008 | 0.416471 | 0.623479 | — | — | — |
| has_xxx.test | COMPILE | 0.198295 | 0.431769 | 0.661652 | — | — | — |
| identity.test | COMPILE | 0.195603 | 0.462707 | 0.656821 | — | — | — |
| if.test | COMPILE | 0.176782 | 0.394222 | 0.565425 | — | — | — |
| index_of.test | COMPILE | 0.229807 | 0.513292 | 0.734453 | — | — | — |
| inherit.test | COMPILE | 0.187393 | 0.400779 | 0.601623 | — | — | — |
| insert.test | COMPILE | 0.260488 | 0.623330 | 0.902804 | — | — | — |
| insert_range.test | COMPILE | 0.357864 | 0.859261 | 1.323613 | — | — | — |
| int.test | RUN | 0.194811 | 0.462411 | 0.633820 | 0.001735 | 0.001977 | 0.001778 |
| char.test | RUN | 0.188809 | 0.473597 | 0.666620 | 0.001779 | 0.001640 | 0.001970 |
| char_unsigned.test | RUN | 0.189578 | 0.449518 | 0.620637 | 0.001972 | 0.002187 | 0.002053 |
| integral_c.test | RUN | 0.212788 | 0.581709 | 0.746642 | 0.001837 | 0.002043 | 0.001813 |
| integral_c_unsigned.test | RUN | 0.213071 | 0.574352 | 0.796832 | 0.001804 | 0.001868 | 0.001842 |
| is_placeholder.test | COMPILE | 0.179199 | 0.403837 | 0.612590 | — | — | — |
| is_sequence.test | COMPILE | 0.220450 | 0.492976 | 0.706840 | — | — | — |
| iterator_tags.test | COMPILE | 0.187725 | 0.437029 | 0.615267 | — | — | — |
| joint_view.test | COMPILE | 0.241817 | 0.556318 | 0.802452 | — | — | — |
| lambda.test | COMPILE | 0.220872 | 0.527196 | 0.774622 | — | — | — |
| lambda_args.test | COMPILE | 0.218599 | 0.480598 | 0.743016 | — | — | — |
| list.test | COMPILE | 0.222942 | 0.536421 | 0.744913 | — | — | — |
| list_c.test | COMPILE | 0.222083 | 0.505951 | 0.759321 | — | — | — |
| logical.test | COMPILE | 0.187548 | 0.408083 | 0.607360 | — | — | — |
| lower_bound.test | COMPILE | 0.236526 | 0.509814 | 0.741363 | — | — | — |
| map.test | COMPILE | 0.268538 | 0.662104 | 0.917514 | — | — | — |
| max_element.test | COMPILE | 0.220477 | 0.501575 | 0.717102 | — | — | — |
| min_max.test | COMPILE | 0.184522 | 0.426117 | 0.639940 | — | — | — |
| multiset.test | COMPILE | 0.234422 | 0.563289 | 0.778401 | — | — | — |
| next.test | COMPILE | 0.179359 | 0.416083 | 0.573737 | — | — | — |
| no_has_xxx.test | COMPILE | 0.192343 | 0.423977 | 0.641921 | — | — | — |
| numeric_ops.test | COMPILE | 0.212218 | 0.503395 | 0.719847 | — | — | — |
| pair_view.test | COMPILE | 0.247033 | 0.547967 | 0.789254 | — | — | — |
| partition.test | COMPILE | 0.258995 | 0.609938 | 0.895587 | — | — | — |
| pop_front.test | COMPILE | 0.214335 | 0.511357 | 0.725964 | — | — | — |
| push_back.test | COMPILE | 0.186776 | 0.429361 | 0.619997 | — | — | — |
| push_front.test | COMPILE | 0.217551 | 0.500670 | 0.739698 | — | — | — |
| quote.test | COMPILE | 0.179365 | 0.404807 | 0.580829 | — | — | — |
| range_c.test | COMPILE | 0.229414 | 0.546222 | 0.759131 | — | — | — |
| remove.test | COMPILE | 0.238922 | 0.575362 | 0.806605 | — | — | — |
| remove_if.test | COMPILE | 0.251800 | 0.559838 | 0.824265 | — | — | — |
| replace.test | COMPILE | 0.259906 | 0.604662 | 0.890014 | — | — | — |
| replace_if.test | COMPILE | 0.271101 | 0.649022 | 0.911306 | — | — | — |
| reverse.test | COMPILE | 0.257172 | 0.599067 | 0.861857 | — | — | — |
| same_as.test | COMPILE | 0.204389 | 0.457118 | 0.646080 | — | — | — |
| set.test | COMPILE | 0.340258 | 0.838336 | 1.266733 | — | — | — |
| set_c.test | COMPILE | 0.249425 | 0.564809 | 0.818129 | — | — | — |
| single_view.test | COMPILE | 0.231570 | 0.542294 | 0.763407 | — | — | — |
| size.test | COMPILE | 0.220889 | 0.503288 | 0.713228 | — | — | — |
| size_t.test | RUN | 0.189269 | 0.446909 | 0.638772 | 0.001684 | 0.002086 | 0.002083 |
| sizeof.test | COMPILE | 0.178908 | 0.390184 | 0.561678 | — | — | — |
| sort.test | COMPILE | 0.277597 | 0.662175 | 0.923946 | — | — | — |
| stable_partition.test | COMPILE | 0.267802 | 0.626533 | 0.875658 | — | — | — |
| transform.test | COMPILE | 0.284811 | 0.672867 | 0.958365 | — | — | — |
| transform_view.test | COMPILE | 0.230883 | 0.533423 | 0.762994 | — | — | — |
| unique.test | COMPILE | 0.241082 | 0.562855 | 0.805549 | — | — | — |
| unpack_args.test | COMPILE | 0.230384 | 0.523213 | 0.724405 | — | — | — |
| upper_bound.test | COMPILE | 0.233209 | 0.514611 | 0.752524 | — | — | — |
| vector.test | COMPILE | 0.260262 | 0.639084 | 0.888098 | — | — | — |
| vector_c.test | COMPILE | 0.233551 | 0.506441 | 0.805626 | — | — | — |
| zip_view.test | COMPILE | 0.335411 | 0.795017 | 1.105019 | — | — | — |
| string.test | RUN | 0.457813 | 1.394846 | 1.416676 | 0.001618 | 0.001510 | 0.001372 |
| issue_69.test | RUN | 0.024099 | 0.066141 | 0.067965 | 0.000700 | 0.000830 | 0.002048 |
| issue_84.test | RUN | 0.053434 | 0.114024 | 0.115533 | 0.000731 | 0.000758 | 0.001409 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.983×, 0.987× | 0.996× |
| clang | 1.078× | 1.078×, 1.078× | 0.981× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001275s | 0.001156s | 0.001263s | byte equality observed |
| char.test | 10 | 0.001248s | 0.001221s | 0.001224s | byte equality observed |
| char_unsigned.test | 10 | 0.001214s | 0.001238s | 0.001241s | byte equality observed |
| for_each.test | 10 | 0.001229s | 0.001193s | 0.001242s | byte equality observed |
| int.test | 10 | 0.001245s | 0.001250s | 0.001208s | byte equality observed |
| integral_c.test | 10 | 0.001248s | 0.001182s | 0.001252s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001231s | 0.001213s | 0.001189s | byte equality observed |
| issue_69.test | 10 | 0.000588s | 0.000578s | 0.001233s | byte equality observed |
| issue_84.test | 10 | 0.000578s | 0.000585s | 0.001198s | byte equality observed |
| size_t.test | 10 | 0.001257s | 0.001238s | 0.001197s | byte equality observed |
| string.test | 10 | 0.001231s | 0.001203s | 0.001199s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
