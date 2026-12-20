# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.492699 | 1.416357 | 1.598459 | — | — | — |
| largest_int.test | COMPILE | 0.181099 | 0.389877 | 0.552119 | — | — | — |
| msvc_is_class.test | COMPILE | 0.021222 | 0.051010 | 0.057560 | — | — | — |
| template_arity.test | COMPILE | 0.182771 | 0.390920 | 0.549854 | — | — | — |
| is_seq.test | COMPILE | 0.005872 | 0.018208 | 0.032122 | — | — | — |
| token_equal.test | COMPILE | 0.006298 | 0.018581 | 0.035465 | — | — | — |
| advance.test | COMPILE | 0.195119 | 0.450879 | 0.665676 | — | — | — |
| always.test | COMPILE | 0.199344 | 0.433557 | 0.651963 | — | — | — |
| apply.test | COMPILE | 0.221818 | 0.490191 | 0.716635 | — | — | — |
| apply_wrap.test | COMPILE | 0.185001 | 0.417759 | 0.603376 | — | — | — |
| arithmetic.test | COMPILE | 0.201451 | 0.458700 | 0.678776 | — | — | — |
| as_sequence.test | COMPILE | 0.213918 | 0.506942 | 0.663765 | — | — | — |
| assert.test | COMPILE | 0.050382 | 0.096157 | 0.121508 | — | — | — |
| at.test | COMPILE | 0.215806 | 0.491774 | 0.687386 | — | — | — |
| back.test | COMPILE | 0.205585 | 0.467650 | 0.676573 | — | — | — |
| bind.test | COMPILE | 0.200361 | 0.448557 | 0.656523 | — | — | — |
| bitwise.test | COMPILE | 0.205288 | 0.465504 | 0.665438 | — | — | — |
| bool.test | RUN | 0.183292 | 0.403731 | 0.620448 | 0.001832 | 0.002197 | 0.001776 |
| comparison.test | COMPILE | 0.196409 | 0.453108 | 0.683029 | — | — | — |
| contains.test | COMPILE | 0.238193 | 0.560413 | 0.717586 | — | — | — |
| copy.test | COMPILE | 0.283739 | 0.672610 | 0.950272 | — | — | — |
| copy_if.test | COMPILE | 0.252482 | 0.587345 | 0.838532 | — | — | — |
| count.test | COMPILE | 0.243800 | 0.536074 | 0.794643 | — | — | — |
| count_if.test | COMPILE | 0.257191 | 0.593070 | 0.851275 | — | — | — |
| deque.test | COMPILE | 0.248560 | 0.580102 | 0.786579 | — | — | — |
| distance.test | COMPILE | 0.227354 | 0.506616 | 0.719349 | — | — | — |
| empty.test | COMPILE | 0.202436 | 0.450686 | 0.635682 | — | — | — |
| equal.test | COMPILE | 0.237164 | 0.518974 | 0.762702 | — | — | — |
| erase.test | COMPILE | 0.261569 | 0.621515 | 0.875192 | — | — | — |
| erase_range.test | COMPILE | 0.251043 | 0.590770 | 0.832477 | — | — | — |
| eval_if.test | COMPILE | 0.189223 | 0.417244 | 0.583763 | — | — | — |
| filter_view.test | COMPILE | 0.258004 | 0.573721 | 0.810407 | — | — | — |
| find.test | COMPILE | 0.241890 | 0.568452 | 0.802363 | — | — | — |
| find_if.test | COMPILE | 0.250029 | 0.566750 | 0.792179 | — | — | — |
| fold.test | COMPILE | 0.263229 | 0.619606 | 0.878126 | — | — | — |
| for_each.test | RUN | 0.387890 | 0.881203 | 1.348216 | 0.002036 | 0.001986 | 0.002128 |
| front.test | COMPILE | 0.209328 | 0.475760 | 0.701210 | — | — | — |
| get_tag_def.test | COMPILE | 0.193064 | 0.403156 | 0.583145 | — | — | — |
| has_xxx.test | COMPILE | 0.202948 | 0.443493 | 0.656256 | — | — | — |
| identity.test | COMPILE | 0.211320 | 0.464395 | 0.656789 | — | — | — |
| if.test | COMPILE | 0.186702 | 0.404445 | 0.569038 | — | — | — |
| index_of.test | COMPILE | 0.230140 | 0.524572 | 0.742075 | — | — | — |
| inherit.test | COMPILE | 0.191925 | 0.420190 | 0.602084 | — | — | — |
| insert.test | COMPILE | 0.269098 | 0.641228 | 0.894273 | — | — | — |
| insert_range.test | COMPILE | 0.370923 | 0.868975 | 1.325919 | — | — | — |
| int.test | RUN | 0.194953 | 0.482380 | 0.651814 | 0.001735 | 0.002132 | 0.002189 |
| char.test | RUN | 0.199374 | 0.466704 | 0.683251 | 0.001932 | 0.002146 | 0.002107 |
| char_unsigned.test | RUN | 0.202352 | 0.459877 | 0.616008 | 0.002178 | 0.002200 | 0.002084 |
| integral_c.test | RUN | 0.213628 | 0.592819 | 0.802026 | 0.001736 | 0.002234 | 0.001821 |
| integral_c_unsigned.test | RUN | 0.221804 | 0.596905 | 0.764709 | 0.001615 | 0.002326 | 0.002080 |
| is_placeholder.test | COMPILE | 0.195888 | 0.403341 | 0.626395 | — | — | — |
| is_sequence.test | COMPILE | 0.222215 | 0.500334 | 0.684778 | — | — | — |
| iterator_tags.test | COMPILE | 0.192654 | 0.420096 | 0.594713 | — | — | — |
| joint_view.test | COMPILE | 0.248125 | 0.570796 | 0.814323 | — | — | — |
| lambda.test | COMPILE | 0.236732 | 0.530635 | 0.741924 | — | — | — |
| lambda_args.test | COMPILE | 0.228188 | 0.510060 | 0.761500 | — | — | — |
| list.test | COMPILE | 0.231639 | 0.537438 | 0.741440 | — | — | — |
| list_c.test | COMPILE | 0.225785 | 0.513914 | 0.785496 | — | — | — |
| logical.test | COMPILE | 0.192607 | 0.409860 | 0.596122 | — | — | — |
| lower_bound.test | COMPILE | 0.240129 | 0.544528 | 0.748684 | — | — | — |
| map.test | COMPILE | 0.274906 | 0.678552 | 0.907237 | — | — | — |
| max_element.test | COMPILE | 0.223374 | 0.530764 | 0.761393 | — | — | — |
| min_max.test | COMPILE | 0.193103 | 0.427171 | 0.647405 | — | — | — |
| multiset.test | COMPILE | 0.246126 | 0.583997 | 0.774102 | — | — | — |
| next.test | COMPILE | 0.185486 | 0.413637 | 0.600962 | — | — | — |
| no_has_xxx.test | COMPILE | 0.196259 | 0.449078 | 0.637660 | — | — | — |
| numeric_ops.test | COMPILE | 0.217952 | 0.517109 | 0.712716 | — | — | — |
| pair_view.test | COMPILE | 0.250450 | 0.574338 | 0.806893 | — | — | — |
| partition.test | COMPILE | 0.268661 | 0.637709 | 0.892104 | — | — | — |
| pop_front.test | COMPILE | 0.221124 | 0.531526 | 0.725184 | — | — | — |
| push_back.test | COMPILE | 0.189657 | 0.451763 | 0.628613 | — | — | — |
| push_front.test | COMPILE | 0.225990 | 0.515643 | 0.726629 | — | — | — |
| quote.test | COMPILE | 0.187326 | 0.410985 | 0.612060 | — | — | — |
| range_c.test | COMPILE | 0.234626 | 0.561865 | 0.755645 | — | — | — |
| remove.test | COMPILE | 0.247357 | 0.580154 | 0.801575 | — | — | — |
| remove_if.test | COMPILE | 0.256454 | 0.586551 | 0.801872 | — | — | — |
| replace.test | COMPILE | 0.272679 | 0.638194 | 0.887183 | — | — | — |
| replace_if.test | COMPILE | 0.269928 | 0.661788 | 0.903123 | — | — | — |
| reverse.test | COMPILE | 0.261233 | 0.610136 | 0.838603 | — | — | — |
| same_as.test | COMPILE | 0.204608 | 0.456356 | 0.654882 | — | — | — |
| set.test | COMPILE | 0.352453 | 0.861828 | 1.277695 | — | — | — |
| set_c.test | COMPILE | 0.253042 | 0.589176 | 0.857413 | — | — | — |
| single_view.test | COMPILE | 0.231048 | 0.550872 | 0.747662 | — | — | — |
| size.test | COMPILE | 0.230750 | 0.519660 | 0.718551 | — | — | — |
| size_t.test | RUN | 0.197815 | 0.474532 | 0.644530 | 0.001731 | 0.002241 | 0.002152 |
| sizeof.test | COMPILE | 0.183927 | 0.399127 | 0.573498 | — | — | — |
| sort.test | COMPILE | 0.285655 | 0.679634 | 0.919816 | — | — | — |
| stable_partition.test | COMPILE | 0.265039 | 0.634479 | 0.886616 | — | — | — |
| transform.test | COMPILE | 0.288790 | 0.701706 | 0.977279 | — | — | — |
| transform_view.test | COMPILE | 0.243897 | 0.549747 | 0.762933 | — | — | — |
| unique.test | COMPILE | 0.242645 | 0.565548 | 0.803210 | — | — | — |
| unpack_args.test | COMPILE | 0.236774 | 0.524559 | 0.745813 | — | — | — |
| upper_bound.test | COMPILE | 0.241784 | 0.527745 | 0.743803 | — | — | — |
| vector.test | COMPILE | 0.265326 | 0.644834 | 0.931436 | — | — | — |
| vector_c.test | COMPILE | 0.238676 | 0.544300 | 0.800822 | — | — | — |
| zip_view.test | COMPILE | 0.337337 | 0.813733 | 1.132512 | — | — | — |
| string.test | RUN | 0.450679 | 1.454439 | 1.529981 | 0.001630 | 0.001759 | 0.001636 |
| issue_69.test | RUN | 0.022154 | 0.066243 | 0.070677 | 0.000721 | 0.000806 | 0.001996 |
| issue_84.test | RUN | 0.040733 | 0.121420 | 0.116009 | 0.000737 | 0.000695 | 0.001470 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.004×, 1.007× | 0.979× |
| clang | 1.096× | 1.070×, 1.122× | 1.023× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001219s | 0.001235s | 0.001256s | byte equality observed |
| char.test | 10 | 0.001235s | 0.001274s | 0.001303s | byte equality observed |
| char_unsigned.test | 10 | 0.001239s | 0.001226s | 0.001252s | byte equality observed |
| for_each.test | 10 | 0.001253s | 0.001266s | 0.001268s | byte equality observed |
| int.test | 10 | 0.001262s | 0.001240s | 0.001262s | byte equality observed |
| integral_c.test | 10 | 0.001258s | 0.001268s | 0.001229s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001262s | 0.001278s | 0.001191s | byte equality observed |
| issue_69.test | 10 | 0.000604s | 0.000607s | 0.001247s | byte equality observed |
| issue_84.test | 10 | 0.000588s | 0.000596s | 0.001213s | byte equality observed |
| size_t.test | 10 | 0.001252s | 0.001246s | 0.001208s | byte equality observed |
| string.test | 10 | 0.001254s | 0.001255s | 0.001241s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
