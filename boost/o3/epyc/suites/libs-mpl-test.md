# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.478963 | 1.409998 | 1.536910 | — | — | — |
| largest_int.test | COMPILE | 0.178204 | 0.387117 | 0.567934 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020944 | 0.050073 | 0.055460 | — | — | — |
| template_arity.test | COMPILE | 0.175911 | 0.392511 | 0.564643 | — | — | — |
| is_seq.test | COMPILE | 0.005791 | 0.018394 | 0.032523 | — | — | — |
| token_equal.test | COMPILE | 0.005283 | 0.018039 | 0.031423 | — | — | — |
| advance.test | COMPILE | 0.191237 | 0.416506 | 0.642685 | — | — | — |
| always.test | COMPILE | 0.194770 | 0.441357 | 0.631369 | — | — | — |
| apply.test | COMPILE | 0.215026 | 0.464750 | 0.692685 | — | — | — |
| apply_wrap.test | COMPILE | 0.180689 | 0.389549 | 0.609431 | — | — | — |
| arithmetic.test | COMPILE | 0.193405 | 0.463914 | 0.650724 | — | — | — |
| as_sequence.test | COMPILE | 0.211024 | 0.502395 | 0.676742 | — | — | — |
| assert.test | COMPILE | 0.048031 | 0.095488 | 0.119494 | — | — | — |
| at.test | COMPILE | 0.207238 | 0.481413 | 0.697966 | — | — | — |
| back.test | COMPILE | 0.193226 | 0.465453 | 0.667087 | — | — | — |
| bind.test | COMPILE | 0.194591 | 0.447911 | 0.653043 | — | — | — |
| bitwise.test | COMPILE | 0.194275 | 0.457125 | 0.658866 | — | — | — |
| bool.test | RUN | 0.176914 | 0.389632 | 0.587568 | 0.001742 | 0.002017 | 0.002076 |
| comparison.test | COMPILE | 0.193678 | 0.437710 | 0.634453 | — | — | — |
| contains.test | COMPILE | 0.234982 | 0.549778 | 0.742125 | — | — | — |
| copy.test | COMPILE | 0.275456 | 0.666865 | 0.928549 | — | — | — |
| copy_if.test | COMPILE | 0.247359 | 0.574461 | 0.827503 | — | — | — |
| count.test | COMPILE | 0.241579 | 0.539257 | 0.794839 | — | — | — |
| count_if.test | COMPILE | 0.244326 | 0.575424 | 0.830012 | — | — | — |
| deque.test | COMPILE | 0.234898 | 0.556691 | 0.778054 | — | — | — |
| distance.test | COMPILE | 0.220653 | 0.497185 | 0.732993 | — | — | — |
| empty.test | COMPILE | 0.196810 | 0.439786 | 0.635482 | — | — | — |
| equal.test | COMPILE | 0.223039 | 0.528032 | 0.750892 | — | — | — |
| erase.test | COMPILE | 0.252851 | 0.623018 | 0.864939 | — | — | — |
| erase_range.test | COMPILE | 0.238688 | 0.571077 | 0.795272 | — | — | — |
| eval_if.test | COMPILE | 0.181201 | 0.430185 | 0.623824 | — | — | — |
| filter_view.test | COMPILE | 0.240218 | 0.583530 | 0.811917 | — | — | — |
| find.test | COMPILE | 0.235072 | 0.536479 | 0.792809 | — | — | — |
| find_if.test | COMPILE | 0.240394 | 0.564789 | 0.811749 | — | — | — |
| fold.test | COMPILE | 0.250531 | 0.615453 | 0.853482 | — | — | — |
| for_each.test | RUN | 0.368747 | 0.884990 | 1.331148 | 0.001778 | 0.001772 | 0.002014 |
| front.test | COMPILE | 0.200097 | 0.468200 | 0.677188 | — | — | — |
| get_tag_def.test | COMPILE | 0.176703 | 0.416659 | 0.609060 | — | — | — |
| has_xxx.test | COMPILE | 0.194165 | 0.452100 | 0.687850 | — | — | — |
| identity.test | COMPILE | 0.193195 | 0.466871 | 0.673657 | — | — | — |
| if.test | COMPILE | 0.184141 | 0.406520 | 0.619304 | — | — | — |
| index_of.test | COMPILE | 0.228310 | 0.528255 | 0.755093 | — | — | — |
| inherit.test | COMPILE | 0.186989 | 0.422590 | 0.624643 | — | — | — |
| insert.test | COMPILE | 0.264476 | 0.612697 | 0.871524 | — | — | — |
| insert_range.test | COMPILE | 0.348159 | 0.839981 | 1.313053 | — | — | — |
| int.test | RUN | 0.186695 | 0.467276 | 0.646011 | 0.001934 | 0.001739 | 0.001818 |
| char.test | RUN | 0.189558 | 0.476655 | 0.661834 | 0.001732 | 0.001949 | 0.002028 |
| char_unsigned.test | RUN | 0.192160 | 0.448314 | 0.660697 | 0.001874 | 0.002223 | 0.002068 |
| integral_c.test | RUN | 0.206114 | 0.591772 | 0.799830 | 0.001852 | 0.001933 | 0.002058 |
| integral_c_unsigned.test | RUN | 0.217446 | 0.593254 | 0.767108 | 0.002036 | 0.002194 | 0.002046 |
| is_placeholder.test | COMPILE | 0.182590 | 0.402993 | 0.613210 | — | — | — |
| is_sequence.test | COMPILE | 0.225169 | 0.493349 | 0.684015 | — | — | — |
| iterator_tags.test | COMPILE | 0.186344 | 0.415223 | 0.587401 | — | — | — |
| joint_view.test | COMPILE | 0.239014 | 0.567182 | 0.821086 | — | — | — |
| lambda.test | COMPILE | 0.233603 | 0.509403 | 0.754934 | — | — | — |
| lambda_args.test | COMPILE | 0.220474 | 0.513400 | 0.749303 | — | — | — |
| list.test | COMPILE | 0.228372 | 0.537001 | 0.741363 | — | — | — |
| list_c.test | COMPILE | 0.224817 | 0.488310 | 0.771485 | — | — | — |
| logical.test | COMPILE | 0.188258 | 0.399428 | 0.600589 | — | — | — |
| lower_bound.test | COMPILE | 0.230907 | 0.540042 | 0.763568 | — | — | — |
| map.test | COMPILE | 0.268645 | 0.651820 | 0.942212 | — | — | — |
| max_element.test | COMPILE | 0.222571 | 0.511074 | 0.743637 | — | — | — |
| min_max.test | COMPILE | 0.190734 | 0.446036 | 0.607197 | — | — | — |
| multiset.test | COMPILE | 0.236012 | 0.551200 | 0.807045 | — | — | — |
| next.test | COMPILE | 0.183266 | 0.396822 | 0.598220 | — | — | — |
| no_has_xxx.test | COMPILE | 0.197633 | 0.450591 | 0.646347 | — | — | — |
| numeric_ops.test | COMPILE | 0.213197 | 0.511244 | 0.716960 | — | — | — |
| pair_view.test | COMPILE | 0.240049 | 0.556705 | 0.796682 | — | — | — |
| partition.test | COMPILE | 0.265709 | 0.611483 | 0.903479 | — | — | — |
| pop_front.test | COMPILE | 0.215206 | 0.500308 | 0.739678 | — | — | — |
| push_back.test | COMPILE | 0.183372 | 0.420449 | 0.612278 | — | — | — |
| push_front.test | COMPILE | 0.218317 | 0.505204 | 0.733653 | — | — | — |
| quote.test | COMPILE | 0.182708 | 0.408505 | 0.618738 | — | — | — |
| range_c.test | COMPILE | 0.225806 | 0.524856 | 0.770126 | — | — | — |
| remove.test | COMPILE | 0.236286 | 0.548952 | 0.793557 | — | — | — |
| remove_if.test | COMPILE | 0.242684 | 0.580508 | 0.823090 | — | — | — |
| replace.test | COMPILE | 0.265127 | 0.631417 | 0.895491 | — | — | — |
| replace_if.test | COMPILE | 0.259707 | 0.634852 | 0.886452 | — | — | — |
| reverse.test | COMPILE | 0.247337 | 0.586415 | 0.853971 | — | — | — |
| same_as.test | COMPILE | 0.199818 | 0.426831 | 0.632732 | — | — | — |
| set.test | COMPILE | 0.335216 | 0.852845 | 1.302267 | — | — | — |
| set_c.test | COMPILE | 0.248201 | 0.559593 | 0.833760 | — | — | — |
| single_view.test | COMPILE | 0.223623 | 0.516053 | 0.767493 | — | — | — |
| size.test | COMPILE | 0.219497 | 0.508844 | 0.741223 | — | — | — |
| size_t.test | RUN | 0.187653 | 0.460295 | 0.675682 | 0.001639 | 0.002331 | 0.001962 |
| sizeof.test | COMPILE | 0.176971 | 0.405120 | 0.619910 | — | — | — |
| sort.test | COMPILE | 0.278845 | 0.651799 | 0.941343 | — | — | — |
| stable_partition.test | COMPILE | 0.259013 | 0.606299 | 0.893795 | — | — | — |
| transform.test | COMPILE | 0.278064 | 0.688757 | 0.926668 | — | — | — |
| transform_view.test | COMPILE | 0.230839 | 0.548398 | 0.767565 | — | — | — |
| unique.test | COMPILE | 0.239486 | 0.565218 | 0.811431 | — | — | — |
| unpack_args.test | COMPILE | 0.226260 | 0.520387 | 0.781576 | — | — | — |
| upper_bound.test | COMPILE | 0.232846 | 0.522838 | 0.745698 | — | — | — |
| vector.test | COMPILE | 0.259890 | 0.636049 | 0.918230 | — | — | — |
| vector_c.test | COMPILE | 0.233416 | 0.506240 | 0.756299 | — | — | — |
| zip_view.test | COMPILE | 0.322152 | 0.800605 | 1.006397 | — | — | — |
| string.test | RUN | 0.445889 | 1.382202 | 1.464895 | 0.001381 | 0.001356 | 0.001406 |
| issue_69.test | RUN | 0.021685 | 0.066057 | 0.070234 | 0.000860 | 0.000710 | 0.001834 |
| issue_84.test | RUN | 0.043210 | 0.114101 | 0.123442 | 0.000748 | 0.000604 | 0.001416 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 0.998×, 1.020× | 0.968× |
| clang | 1.097× | 1.095×, 1.098× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001207s | 0.001251s | 0.001207s | byte equality observed |
| char.test | 10 | 0.001211s | 0.001207s | 0.001242s | byte equality observed |
| char_unsigned.test | 10 | 0.001287s | 0.001241s | 0.001258s | byte equality observed |
| for_each.test | 10 | 0.001232s | 0.001229s | 0.001240s | byte equality observed |
| int.test | 10 | 0.001213s | 0.001202s | 0.001247s | byte equality observed |
| integral_c.test | 10 | 0.001266s | 0.001281s | 0.001233s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001238s | 0.001227s | 0.001216s | byte equality observed |
| issue_69.test | 10 | 0.000590s | 0.000595s | 0.001201s | byte equality observed |
| issue_84.test | 10 | 0.000583s | 0.000594s | 0.001220s | byte equality observed |
| size_t.test | 10 | 0.001235s | 0.001209s | 0.001230s | byte equality observed |
| string.test | 10 | 0.001215s | 0.001219s | 0.001207s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
