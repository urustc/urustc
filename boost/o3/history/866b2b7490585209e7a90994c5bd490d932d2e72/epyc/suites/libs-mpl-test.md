# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.487232 | 1.398211 | 1.501542 | — | — | — |
| largest_int.test | COMPILE | 0.173679 | 0.398196 | 0.538163 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020734 | 0.048092 | 0.053054 | — | — | — |
| template_arity.test | COMPILE | 0.175319 | 0.374382 | 0.535873 | — | — | — |
| is_seq.test | COMPILE | 0.006001 | 0.017891 | 0.031422 | — | — | — |
| token_equal.test | COMPILE | 0.005646 | 0.018286 | 0.029218 | — | — | — |
| advance.test | COMPILE | 0.192333 | 0.432166 | 0.622095 | — | — | — |
| always.test | COMPILE | 0.200986 | 0.419701 | 0.632044 | — | — | — |
| apply.test | COMPILE | 0.213117 | 0.481297 | 0.648100 | — | — | — |
| apply_wrap.test | COMPILE | 0.181791 | 0.389065 | 0.560207 | — | — | — |
| arithmetic.test | COMPILE | 0.192280 | 0.455145 | 0.625659 | — | — | — |
| as_sequence.test | COMPILE | 0.209443 | 0.491586 | 0.629686 | — | — | — |
| assert.test | COMPILE | 0.047231 | 0.097050 | 0.118650 | — | — | — |
| at.test | COMPILE | 0.206579 | 0.480865 | 0.672940 | — | — | — |
| back.test | COMPILE | 0.194159 | 0.460242 | 0.627292 | — | — | — |
| bind.test | COMPILE | 0.189763 | 0.434468 | 0.630400 | — | — | — |
| bitwise.test | COMPILE | 0.197012 | 0.457977 | 0.615497 | — | — | — |
| bool.test | RUN | 0.175769 | 0.395569 | 0.561884 | 0.001798 | 0.002062 | 0.001949 |
| comparison.test | COMPILE | 0.189870 | 0.431308 | 0.616671 | — | — | — |
| contains.test | COMPILE | 0.229567 | 0.543973 | 0.717686 | — | — | — |
| copy.test | COMPILE | 0.269484 | 0.654516 | 0.894969 | — | — | — |
| copy_if.test | COMPILE | 0.243059 | 0.573764 | 0.802450 | — | — | — |
| count.test | COMPILE | 0.238607 | 0.538986 | 0.766286 | — | — | — |
| count_if.test | COMPILE | 0.251463 | 0.564651 | 0.800667 | — | — | — |
| deque.test | COMPILE | 0.240502 | 0.542737 | 0.735182 | — | — | — |
| distance.test | COMPILE | 0.220177 | 0.495843 | 0.702393 | — | — | — |
| empty.test | COMPILE | 0.193431 | 0.441814 | 0.615892 | — | — | — |
| equal.test | COMPILE | 0.231374 | 0.522720 | 0.713345 | — | — | — |
| erase.test | COMPILE | 0.254526 | 0.594792 | 0.828927 | — | — | — |
| erase_range.test | COMPILE | 0.245018 | 0.574286 | 0.784582 | — | — | — |
| eval_if.test | COMPILE | 0.184724 | 0.394252 | 0.598954 | — | — | — |
| filter_view.test | COMPILE | 0.252384 | 0.573117 | 0.767139 | — | — | — |
| find.test | COMPILE | 0.234039 | 0.532596 | 0.754016 | — | — | — |
| find_if.test | COMPILE | 0.241309 | 0.557447 | 0.787456 | — | — | — |
| fold.test | COMPILE | 0.256568 | 0.586340 | 0.822939 | — | — | — |
| for_each.test | RUN | 0.366367 | 0.855100 | 1.291489 | 0.001942 | 0.001914 | 0.001788 |
| front.test | COMPILE | 0.204730 | 0.459262 | 0.643180 | — | — | — |
| get_tag_def.test | COMPILE | 0.183860 | 0.413812 | 0.585918 | — | — | — |
| has_xxx.test | COMPILE | 0.196644 | 0.430946 | 0.639346 | — | — | — |
| identity.test | COMPILE | 0.203159 | 0.442950 | 0.650489 | — | — | — |
| if.test | COMPILE | 0.174558 | 0.387799 | 0.595529 | — | — | — |
| index_of.test | COMPILE | 0.227364 | 0.516690 | 0.700347 | — | — | — |
| inherit.test | COMPILE | 0.182175 | 0.413726 | 0.603778 | — | — | — |
| insert.test | COMPILE | 0.266672 | 0.608875 | 0.843115 | — | — | — |
| insert_range.test | COMPILE | 0.358764 | 0.847607 | 1.211156 | — | — | — |
| int.test | RUN | 0.198430 | 0.454629 | 0.608070 | 0.002016 | 0.001942 | 0.001702 |
| char.test | RUN | 0.193073 | 0.468038 | 0.613315 | 0.001711 | 0.001698 | 0.001903 |
| char_unsigned.test | RUN | 0.196438 | 0.441250 | 0.627465 | 0.002036 | 0.002206 | 0.001904 |
| integral_c.test | RUN | 0.211309 | 0.577997 | 0.741600 | 0.001980 | 0.001852 | 0.001610 |
| integral_c_unsigned.test | RUN | 0.205267 | 0.567806 | 0.764409 | 0.001801 | 0.002114 | 0.001928 |
| is_placeholder.test | COMPILE | 0.181584 | 0.414748 | 0.599670 | — | — | — |
| is_sequence.test | COMPILE | 0.211659 | 0.482259 | 0.654259 | — | — | — |
| iterator_tags.test | COMPILE | 0.182008 | 0.409755 | 0.576932 | — | — | — |
| joint_view.test | COMPILE | 0.243615 | 0.556363 | 0.780132 | — | — | — |
| lambda.test | COMPILE | 0.227936 | 0.509727 | 0.706245 | — | — | — |
| lambda_args.test | COMPILE | 0.226347 | 0.503331 | 0.739114 | — | — | — |
| list.test | COMPILE | 0.226020 | 0.527340 | 0.711970 | — | — | — |
| list_c.test | COMPILE | 0.224490 | 0.493802 | 0.730668 | — | — | — |
| logical.test | COMPILE | 0.187102 | 0.393079 | 0.575144 | — | — | — |
| lower_bound.test | COMPILE | 0.235858 | 0.520904 | 0.733746 | — | — | — |
| map.test | COMPILE | 0.274764 | 0.659650 | 0.908430 | — | — | — |
| max_element.test | COMPILE | 0.217882 | 0.486643 | 0.693113 | — | — | — |
| min_max.test | COMPILE | 0.185111 | 0.443657 | 0.607080 | — | — | — |
| multiset.test | COMPILE | 0.240879 | 0.558531 | 0.777522 | — | — | — |
| next.test | COMPILE | 0.181108 | 0.402303 | 0.565899 | — | — | — |
| no_has_xxx.test | COMPILE | 0.205277 | 0.442047 | 0.616124 | — | — | — |
| numeric_ops.test | COMPILE | 0.218023 | 0.491078 | 0.692775 | — | — | — |
| pair_view.test | COMPILE | 0.243193 | 0.559156 | 0.764009 | — | — | — |
| partition.test | COMPILE | 0.260859 | 0.602336 | 0.857313 | — | — | — |
| pop_front.test | COMPILE | 0.217955 | 0.502540 | 0.701570 | — | — | — |
| push_back.test | COMPILE | 0.185828 | 0.429639 | 0.607321 | — | — | — |
| push_front.test | COMPILE | 0.213484 | 0.493431 | 0.686627 | — | — | — |
| quote.test | COMPILE | 0.180047 | 0.395672 | 0.567822 | — | — | — |
| range_c.test | COMPILE | 0.224805 | 0.538875 | 0.733484 | — | — | — |
| remove.test | COMPILE | 0.240529 | 0.562927 | 0.773767 | — | — | — |
| remove_if.test | COMPILE | 0.243116 | 0.555530 | 0.793636 | — | — | — |
| replace.test | COMPILE | 0.261636 | 0.617457 | 0.842922 | — | — | — |
| replace_if.test | COMPILE | 0.268697 | 0.637793 | 0.852418 | — | — | — |
| reverse.test | COMPILE | 0.253039 | 0.598984 | 0.804703 | — | — | — |
| same_as.test | COMPILE | 0.197539 | 0.435601 | 0.612758 | — | — | — |
| set.test | COMPILE | 0.337874 | 0.831741 | 1.196873 | — | — | — |
| set_c.test | COMPILE | 0.253392 | 0.564695 | 0.795532 | — | — | — |
| single_view.test | COMPILE | 0.222285 | 0.534511 | 0.745442 | — | — | — |
| size.test | COMPILE | 0.215229 | 0.494568 | 0.689751 | — | — | — |
| size_t.test | RUN | 0.191187 | 0.453866 | 0.632093 | 0.001663 | 0.001954 | 0.001898 |
| sizeof.test | COMPILE | 0.182281 | 0.382238 | 0.547371 | — | — | — |
| sort.test | COMPILE | 0.278954 | 0.665577 | 0.884234 | — | — | — |
| stable_partition.test | COMPILE | 0.265033 | 0.614488 | 0.828662 | — | — | — |
| transform.test | COMPILE | 0.281544 | 0.663440 | 0.917070 | — | — | — |
| transform_view.test | COMPILE | 0.230912 | 0.535705 | 0.731366 | — | — | — |
| unique.test | COMPILE | 0.240822 | 0.551135 | 0.757428 | — | — | — |
| unpack_args.test | COMPILE | 0.229917 | 0.514235 | 0.702325 | — | — | — |
| upper_bound.test | COMPILE | 0.229716 | 0.512162 | 0.710194 | — | — | — |
| vector.test | COMPILE | 0.256677 | 0.628933 | 0.872157 | — | — | — |
| vector_c.test | COMPILE | 0.233401 | 0.504237 | 0.763776 | — | — | — |
| zip_view.test | COMPILE | 0.325917 | 0.772873 | 1.082495 | — | — | — |
| string.test | RUN | 0.452849 | 1.391588 | 1.430373 | 0.001585 | 0.001656 | 0.001406 |
| issue_69.test | RUN | 0.022423 | 0.058496 | 0.065284 | 0.000639 | 0.000839 | 0.001770 |
| issue_84.test | RUN | 0.054059 | 0.123238 | 0.090957 | 0.000716 | 0.000781 | 0.001318 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.020× | 1.030×, 1.010× | 1.004× |
| clang | 1.094× | 1.100×, 1.087× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001233s | 0.001227s | 0.001189s | byte equality observed |
| char.test | 10 | 0.001219s | 0.001248s | 0.001211s | byte equality observed |
| char_unsigned.test | 10 | 0.001209s | 0.001252s | 0.001280s | byte equality observed |
| for_each.test | 10 | 0.001232s | 0.001253s | 0.001233s | byte equality observed |
| int.test | 10 | 0.001218s | 0.001245s | 0.001209s | byte equality observed |
| integral_c.test | 10 | 0.001211s | 0.001246s | 0.001184s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001246s | 0.001261s | 0.001228s | byte equality observed |
| issue_69.test | 10 | 0.000575s | 0.000586s | 0.001191s | byte equality observed |
| issue_84.test | 10 | 0.000587s | 0.000578s | 0.001230s | byte equality observed |
| size_t.test | 10 | 0.001234s | 0.001234s | 0.001201s | byte equality observed |
| string.test | 10 | 0.001200s | 0.001213s | 0.001169s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
