# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.477146 | 1.399218 | 1.570349 | — | — | — |
| largest_int.test | COMPILE | 0.177133 | 0.383906 | 0.550500 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020552 | 0.048282 | 0.057241 | — | — | — |
| template_arity.test | COMPILE | 0.172545 | 0.386144 | 0.543362 | — | — | — |
| is_seq.test | COMPILE | 0.006130 | 0.017317 | 0.033884 | — | — | — |
| token_equal.test | COMPILE | 0.005317 | 0.017722 | 0.033845 | — | — | — |
| advance.test | COMPILE | 0.189812 | 0.433388 | 0.646798 | — | — | — |
| always.test | COMPILE | 0.194429 | 0.449148 | 0.665843 | — | — | — |
| apply.test | COMPILE | 0.208625 | 0.444545 | 0.673230 | — | — | — |
| apply_wrap.test | COMPILE | 0.176019 | 0.386113 | 0.593540 | — | — | — |
| arithmetic.test | COMPILE | 0.188069 | 0.458666 | 0.645345 | — | — | — |
| as_sequence.test | COMPILE | 0.208110 | 0.499093 | 0.660740 | — | — | — |
| assert.test | COMPILE | 0.046553 | 0.098501 | 0.123559 | — | — | — |
| at.test | COMPILE | 0.203781 | 0.478660 | 0.693723 | — | — | — |
| back.test | COMPILE | 0.195825 | 0.468131 | 0.667150 | — | — | — |
| bind.test | COMPILE | 0.190408 | 0.435662 | 0.646613 | — | — | — |
| bitwise.test | COMPILE | 0.195804 | 0.446100 | 0.654451 | — | — | — |
| bool.test | RUN | 0.177121 | 0.394848 | 0.570076 | 0.001762 | 0.001974 | 0.002140 |
| comparison.test | COMPILE | 0.194713 | 0.433628 | 0.617592 | — | — | — |
| contains.test | COMPILE | 0.221267 | 0.549137 | 0.767493 | — | — | — |
| copy.test | COMPILE | 0.268880 | 0.651413 | 0.903871 | — | — | — |
| copy_if.test | COMPILE | 0.239744 | 0.567753 | 0.807079 | — | — | — |
| count.test | COMPILE | 0.228792 | 0.540024 | 0.792314 | — | — | — |
| count_if.test | COMPILE | 0.243438 | 0.565964 | 0.823869 | — | — | — |
| deque.test | COMPILE | 0.232682 | 0.557002 | 0.785219 | — | — | — |
| distance.test | COMPILE | 0.213579 | 0.499167 | 0.719967 | — | — | — |
| empty.test | COMPILE | 0.188025 | 0.429507 | 0.614820 | — | — | — |
| equal.test | COMPILE | 0.222863 | 0.525398 | 0.733657 | — | — | — |
| erase.test | COMPILE | 0.251610 | 0.602473 | 0.868763 | — | — | — |
| erase_range.test | COMPILE | 0.241484 | 0.564533 | 0.809795 | — | — | — |
| eval_if.test | COMPILE | 0.181409 | 0.396398 | 0.587710 | — | — | — |
| filter_view.test | COMPILE | 0.238847 | 0.572609 | 0.788511 | — | — | — |
| find.test | COMPILE | 0.230688 | 0.543407 | 0.780329 | — | — | — |
| find_if.test | COMPILE | 0.239002 | 0.556843 | 0.814926 | — | — | — |
| fold.test | COMPILE | 0.249244 | 0.579540 | 0.875666 | — | — | — |
| for_each.test | RUN | 0.364321 | 0.847010 | 1.305376 | 0.001790 | 0.001958 | 0.002226 |
| front.test | COMPILE | 0.198871 | 0.466474 | 0.662935 | — | — | — |
| get_tag_def.test | COMPILE | 0.184234 | 0.412756 | 0.621116 | — | — | — |
| has_xxx.test | COMPILE | 0.188979 | 0.427699 | 0.661994 | — | — | — |
| identity.test | COMPILE | 0.199663 | 0.468036 | 0.650871 | — | — | — |
| if.test | COMPILE | 0.170813 | 0.397901 | 0.552608 | — | — | — |
| index_of.test | COMPILE | 0.225050 | 0.517716 | 0.715108 | — | — | — |
| inherit.test | COMPILE | 0.184238 | 0.408090 | 0.603467 | — | — | — |
| insert.test | COMPILE | 0.261396 | 0.620089 | 0.908638 | — | — | — |
| insert_range.test | COMPILE | 0.347060 | 0.852791 | 1.275506 | — | — | — |
| int.test | RUN | 0.192862 | 0.457994 | 0.672658 | 0.002078 | 0.002016 | 0.001578 |
| char.test | RUN | 0.183347 | 0.475263 | 0.635831 | 0.001972 | 0.001990 | 0.001829 |
| char_unsigned.test | RUN | 0.190253 | 0.449835 | 0.609734 | 0.001827 | 0.002026 | 0.002084 |
| integral_c.test | RUN | 0.212374 | 0.566257 | 0.799433 | 0.001844 | 0.001854 | 0.001740 |
| integral_c_unsigned.test | RUN | 0.199981 | 0.563009 | 0.812255 | 0.002084 | 0.001436 | 0.001986 |
| is_placeholder.test | COMPILE | 0.174940 | 0.398615 | 0.558692 | — | — | — |
| is_sequence.test | COMPILE | 0.213582 | 0.491638 | 0.697508 | — | — | — |
| iterator_tags.test | COMPILE | 0.183172 | 0.427677 | 0.619420 | — | — | — |
| joint_view.test | COMPILE | 0.244517 | 0.561609 | 0.805887 | — | — | — |
| lambda.test | COMPILE | 0.220564 | 0.505768 | 0.758539 | — | — | — |
| lambda_args.test | COMPILE | 0.222926 | 0.498002 | 0.741542 | — | — | — |
| list.test | COMPILE | 0.220131 | 0.523185 | 0.747415 | — | — | — |
| list_c.test | COMPILE | 0.221006 | 0.504803 | 0.727622 | — | — | — |
| logical.test | COMPILE | 0.169737 | 0.400710 | 0.585027 | — | — | — |
| lower_bound.test | COMPILE | 0.234865 | 0.552539 | 0.743300 | — | — | — |
| map.test | COMPILE | 0.271101 | 0.662527 | 0.945934 | — | — | — |
| max_element.test | COMPILE | 0.220102 | 0.494217 | 0.718714 | — | — | — |
| min_max.test | COMPILE | 0.187598 | 0.431450 | 0.626891 | — | — | — |
| multiset.test | COMPILE | 0.238511 | 0.553722 | 0.789523 | — | — | — |
| next.test | COMPILE | 0.184255 | 0.414814 | 0.590570 | — | — | — |
| no_has_xxx.test | COMPILE | 0.192637 | 0.428090 | 0.643344 | — | — | — |
| numeric_ops.test | COMPILE | 0.209432 | 0.497347 | 0.711066 | — | — | — |
| pair_view.test | COMPILE | 0.239138 | 0.547610 | 0.784678 | — | — | — |
| partition.test | COMPILE | 0.256335 | 0.606372 | 0.892040 | — | — | — |
| pop_front.test | COMPILE | 0.214649 | 0.492556 | 0.713103 | — | — | — |
| push_back.test | COMPILE | 0.183584 | 0.419637 | 0.632437 | — | — | — |
| push_front.test | COMPILE | 0.213029 | 0.495677 | 0.727332 | — | — | — |
| quote.test | COMPILE | 0.178584 | 0.407000 | 0.623834 | — | — | — |
| range_c.test | COMPILE | 0.220696 | 0.543392 | 0.749390 | — | — | — |
| remove.test | COMPILE | 0.229775 | 0.566643 | 0.803846 | — | — | — |
| remove_if.test | COMPILE | 0.233131 | 0.552866 | 0.808253 | — | — | — |
| replace.test | COMPILE | 0.254159 | 0.611809 | 0.870444 | — | — | — |
| replace_if.test | COMPILE | 0.258204 | 0.646195 | 0.895866 | — | — | — |
| reverse.test | COMPILE | 0.248445 | 0.596313 | 0.843534 | — | — | — |
| same_as.test | COMPILE | 0.194050 | 0.450950 | 0.627754 | — | — | — |
| set.test | COMPILE | 0.329451 | 0.830181 | 1.251534 | — | — | — |
| set_c.test | COMPILE | 0.240254 | 0.564527 | 0.858047 | — | — | — |
| single_view.test | COMPILE | 0.221715 | 0.538877 | 0.738766 | — | — | — |
| size.test | COMPILE | 0.213572 | 0.501899 | 0.716649 | — | — | — |
| size_t.test | RUN | 0.188627 | 0.446711 | 0.650100 | 0.001922 | 0.002000 | 0.001858 |
| sizeof.test | COMPILE | 0.174175 | 0.390968 | 0.557974 | — | — | — |
| sort.test | COMPILE | 0.279680 | 0.656824 | 0.901742 | — | — | — |
| stable_partition.test | COMPILE | 0.262606 | 0.627081 | 0.869219 | — | — | — |
| transform.test | COMPILE | 0.274417 | 0.669075 | 0.949814 | — | — | — |
| transform_view.test | COMPILE | 0.223408 | 0.542049 | 0.732423 | — | — | — |
| unique.test | COMPILE | 0.240371 | 0.562785 | 0.788564 | — | — | — |
| unpack_args.test | COMPILE | 0.221839 | 0.532766 | 0.729373 | — | — | — |
| upper_bound.test | COMPILE | 0.225292 | 0.529767 | 0.752758 | — | — | — |
| vector.test | COMPILE | 0.255166 | 0.655431 | 0.870842 | — | — | — |
| vector_c.test | COMPILE | 0.230306 | 0.519293 | 0.791551 | — | — | — |
| zip_view.test | COMPILE | 0.317663 | 0.782652 | 1.000932 | — | — | — |
| string.test | RUN | 0.443530 | 1.400170 | 1.447702 | 0.001536 | 0.001582 | 0.001512 |
| issue_69.test | RUN | 0.021529 | 0.059017 | 0.070688 | 0.000725 | 0.000882 | 0.001844 |
| issue_84.test | RUN | 0.035899 | 0.123856 | 0.127740 | 0.000590 | 0.000677 | 0.001537 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.012×, 0.988× | 1.003× |
| clang | 1.092× | 1.086×, 1.097× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001196s | 0.001246s | 0.001200s | byte equality observed |
| char.test | 10 | 0.001188s | 0.001182s | 0.001259s | byte equality observed |
| char_unsigned.test | 10 | 0.001251s | 0.001261s | 0.001257s | byte equality observed |
| for_each.test | 10 | 0.001232s | 0.001238s | 0.001216s | byte equality observed |
| int.test | 10 | 0.001228s | 0.001197s | 0.001181s | byte equality observed |
| integral_c.test | 10 | 0.001207s | 0.001218s | 0.001231s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001217s | 0.001275s | 0.001285s | byte equality observed |
| issue_69.test | 10 | 0.000597s | 0.000605s | 0.001202s | byte equality observed |
| issue_84.test | 10 | 0.000606s | 0.000583s | 0.001174s | byte equality observed |
| size_t.test | 10 | 0.001256s | 0.001187s | 0.001221s | byte equality observed |
| string.test | 10 | 0.001253s | 0.001241s | 0.001210s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
