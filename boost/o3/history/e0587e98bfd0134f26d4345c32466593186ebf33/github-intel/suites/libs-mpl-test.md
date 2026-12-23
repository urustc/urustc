# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.284813 | 0.854448 | 0.801350 | — | — | — |
| largest_int.test | COMPILE | 0.098142 | 0.239184 | 0.273271 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011764 | 0.029392 | 0.032745 | — | — | — |
| template_arity.test | COMPILE | 0.095789 | 0.238027 | 0.268015 | — | — | — |
| is_seq.test | COMPILE | 0.003606 | 0.010405 | 0.021001 | — | — | — |
| token_equal.test | COMPILE | 0.003526 | 0.010808 | 0.020807 | — | — | — |
| advance.test | COMPILE | 0.107298 | 0.270030 | 0.319697 | — | — | — |
| always.test | COMPILE | 0.109922 | 0.267918 | 0.320061 | — | — | — |
| apply.test | COMPILE | 0.113320 | 0.291161 | 0.339798 | — | — | — |
| apply_wrap.test | COMPILE | 0.100121 | 0.245030 | 0.293751 | — | — | — |
| arithmetic.test | COMPILE | 0.110240 | 0.278665 | 0.324529 | — | — | — |
| as_sequence.test | COMPILE | 0.120365 | 0.297600 | 0.331774 | — | — | — |
| assert.test | COMPILE | 0.026697 | 0.055449 | 0.062102 | — | — | — |
| at.test | COMPILE | 0.116965 | 0.296307 | 0.342693 | — | — | — |
| back.test | COMPILE | 0.109277 | 0.281490 | 0.325387 | — | — | — |
| bind.test | COMPILE | 0.108434 | 0.263913 | 0.315068 | — | — | — |
| bitwise.test | COMPILE | 0.106029 | 0.276472 | 0.322209 | — | — | — |
| bool.test | RUN | 0.099825 | 0.246068 | 0.292750 | 0.001223 | 0.001191 | 0.001175 |
| comparison.test | COMPILE | 0.108102 | 0.275603 | 0.313099 | — | — | — |
| contains.test | COMPILE | 0.130426 | 0.332810 | 0.381404 | — | — | — |
| copy.test | COMPILE | 0.158783 | 0.396443 | 0.465785 | — | — | — |
| copy_if.test | COMPILE | 0.142151 | 0.357845 | 0.409304 | — | — | — |
| count.test | COMPILE | 0.137161 | 0.326165 | 0.397329 | — | — | — |
| count_if.test | COMPILE | 0.141599 | 0.344946 | 0.407268 | — | — | — |
| deque.test | COMPILE | 0.133690 | 0.335437 | 0.388324 | — | — | — |
| distance.test | COMPILE | 0.127243 | 0.304354 | 0.358532 | — | — | — |
| empty.test | COMPILE | 0.110432 | 0.273762 | 0.319671 | — | — | — |
| equal.test | COMPILE | 0.127110 | 0.310909 | 0.367185 | — | — | — |
| erase.test | COMPILE | 0.143360 | 0.367001 | 0.429845 | — | — | — |
| erase_range.test | COMPILE | 0.137337 | 0.354874 | 0.408872 | — | — | — |
| eval_if.test | COMPILE | 0.102035 | 0.250137 | 0.291942 | — | — | — |
| filter_view.test | COMPILE | 0.136302 | 0.342322 | 0.398727 | — | — | — |
| find.test | COMPILE | 0.132192 | 0.335241 | 0.390320 | — | — | — |
| find_if.test | COMPILE | 0.134425 | 0.342292 | 0.401191 | — | — | — |
| fold.test | COMPILE | 0.139911 | 0.362225 | 0.421485 | — | — | — |
| for_each.test | RUN | 0.210764 | 0.520833 | 0.656181 | 0.001204 | 0.001274 | 0.001196 |
| front.test | COMPILE | 0.112254 | 0.288450 | 0.331570 | — | — | — |
| get_tag_def.test | COMPILE | 0.098271 | 0.241680 | 0.295866 | — | — | — |
| has_xxx.test | COMPILE | 0.106104 | 0.266718 | 0.323591 | — | — | — |
| identity.test | COMPILE | 0.111689 | 0.278449 | 0.326512 | — | — | — |
| if.test | COMPILE | 0.096609 | 0.244900 | 0.284071 | — | — | — |
| index_of.test | COMPILE | 0.127251 | 0.316098 | 0.370077 | — | — | — |
| inherit.test | COMPILE | 0.108494 | 0.251699 | 0.297917 | — | — | — |
| insert.test | COMPILE | 0.147584 | 0.377239 | 0.451163 | — | — | — |
| insert_range.test | COMPILE | 0.203143 | 0.514272 | 0.627379 | — | — | — |
| int.test | RUN | 0.108540 | 0.277118 | 0.326404 | 0.000899 | 0.001186 | 0.001050 |
| char.test | RUN | 0.110355 | 0.275709 | 0.316410 | 0.001171 | 0.001297 | 0.000820 |
| char_unsigned.test | RUN | 0.109282 | 0.277756 | 0.321142 | 0.001326 | 0.001360 | 0.001290 |
| integral_c.test | RUN | 0.121227 | 0.351796 | 0.393346 | 0.001179 | 0.001347 | 0.001283 |
| integral_c_unsigned.test | RUN | 0.121653 | 0.353835 | 0.400776 | 0.001248 | 0.001203 | 0.001252 |
| is_placeholder.test | COMPILE | 0.099823 | 0.250736 | 0.295729 | — | — | — |
| is_sequence.test | COMPILE | 0.122728 | 0.308180 | 0.351005 | — | — | — |
| iterator_tags.test | COMPILE | 0.108018 | 0.255443 | 0.296815 | — | — | — |
| joint_view.test | COMPILE | 0.139150 | 0.345176 | 0.403995 | — | — | — |
| lambda.test | COMPILE | 0.128692 | 0.320505 | 0.373938 | — | — | — |
| lambda_args.test | COMPILE | 0.120964 | 0.302759 | 0.364185 | — | — | — |
| list.test | COMPILE | 0.125846 | 0.316026 | 0.365548 | — | — | — |
| list_c.test | COMPILE | 0.123979 | 0.306530 | 0.375076 | — | — | — |
| logical.test | COMPILE | 0.102960 | 0.246403 | 0.289978 | — | — | — |
| lower_bound.test | COMPILE | 0.127818 | 0.325958 | 0.380529 | — | — | — |
| map.test | COMPILE | 0.148971 | 0.404610 | 0.468661 | — | — | — |
| max_element.test | COMPILE | 0.121631 | 0.300541 | 0.362946 | — | — | — |
| min_max.test | COMPILE | 0.107069 | 0.259680 | 0.301036 | — | — | — |
| multiset.test | COMPILE | 0.131598 | 0.348397 | 0.393768 | — | — | — |
| next.test | COMPILE | 0.100064 | 0.251932 | 0.294119 | — | — | — |
| no_has_xxx.test | COMPILE | 0.106540 | 0.265728 | 0.323488 | — | — | — |
| numeric_ops.test | COMPILE | 0.118165 | 0.307681 | 0.343105 | — | — | — |
| pair_view.test | COMPILE | 0.135335 | 0.343051 | 0.400228 | — | — | — |
| partition.test | COMPILE | 0.148952 | 0.378847 | 0.438413 | — | — | — |
| pop_front.test | COMPILE | 0.125468 | 0.305794 | 0.354320 | — | — | — |
| push_back.test | COMPILE | 0.106199 | 0.257715 | 0.301657 | — | — | — |
| push_front.test | COMPILE | 0.122783 | 0.309319 | 0.365801 | — | — | — |
| quote.test | COMPILE | 0.100489 | 0.247142 | 0.303709 | — | — | — |
| range_c.test | COMPILE | 0.128277 | 0.330330 | 0.384664 | — | — | — |
| remove.test | COMPILE | 0.134893 | 0.349495 | 0.398623 | — | — | — |
| remove_if.test | COMPILE | 0.140078 | 0.352758 | 0.423517 | — | — | — |
| replace.test | COMPILE | 0.150256 | 0.386453 | 0.442185 | — | — | — |
| replace_if.test | COMPILE | 0.150911 | 0.393664 | 0.453134 | — | — | — |
| reverse.test | COMPILE | 0.143440 | 0.367804 | 0.421980 | — | — | — |
| same_as.test | COMPILE | 0.111781 | 0.270591 | 0.325656 | — | — | — |
| set.test | COMPILE | 0.190642 | 0.505983 | 0.636328 | — | — | — |
| set_c.test | COMPILE | 0.141268 | 0.357391 | 0.424573 | — | — | — |
| single_view.test | COMPILE | 0.128657 | 0.320997 | 0.373810 | — | — | — |
| size.test | COMPILE | 0.125606 | 0.302287 | 0.355783 | — | — | — |
| size_t.test | RUN | 0.108135 | 0.274600 | 0.334584 | 0.001211 | 0.001366 | 0.001118 |
| sizeof.test | COMPILE | 0.099500 | 0.241117 | 0.297715 | — | — | — |
| sort.test | COMPILE | 0.156509 | 0.405741 | 0.477955 | — | — | — |
| stable_partition.test | COMPILE | 0.144357 | 0.375157 | 0.453778 | — | — | — |
| transform.test | COMPILE | 0.160160 | 0.412992 | 0.490776 | — | — | — |
| transform_view.test | COMPILE | 0.129172 | 0.321383 | 0.387398 | — | — | — |
| unique.test | COMPILE | 0.137779 | 0.343673 | 0.403244 | — | — | — |
| unpack_args.test | COMPILE | 0.128605 | 0.318603 | 0.373083 | — | — | — |
| upper_bound.test | COMPILE | 0.127794 | 0.318415 | 0.379392 | — | — | — |
| vector.test | COMPILE | 0.148868 | 0.389712 | 0.452589 | — | — | — |
| vector_c.test | COMPILE | 0.129356 | 0.321851 | 0.383134 | — | — | — |
| zip_view.test | COMPILE | 0.182582 | 0.480761 | 0.554538 | — | — | — |
| string.test | RUN | 0.281333 | 0.957952 | 0.826293 | 0.000865 | 0.000893 | 0.000810 |
| issue_69.test | RUN | 0.010695 | 0.036685 | 0.037160 | 0.000486 | 0.000463 | 0.001030 |
| issue_84.test | RUN | 0.031006 | 0.070700 | 0.070832 | 0.000367 | 0.000388 | 0.000809 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 0.993×, 1.017× | 0.983× |
| clang | 1.102× | 1.102×, 1.102× | 0.987× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000782s | 0.000800s | 0.000793s | byte equality observed |
| char.test | 10 | 0.000816s | 0.000802s | 0.000816s | byte equality observed |
| char_unsigned.test | 10 | 0.000811s | 0.000787s | 0.000799s | byte equality observed |
| for_each.test | 10 | 0.000802s | 0.000802s | 0.000772s | byte equality observed |
| int.test | 10 | 0.000773s | 0.000769s | 0.000780s | byte equality observed |
| integral_c.test | 10 | 0.000749s | 0.000785s | 0.000817s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000788s | 0.000805s | 0.000782s | byte equality observed |
| issue_69.test | 10 | 0.000358s | 0.000367s | 0.000784s | byte equality observed |
| issue_84.test | 10 | 0.000357s | 0.000356s | 0.000763s | byte equality observed |
| size_t.test | 10 | 0.000768s | 0.000791s | 0.000758s | byte equality observed |
| string.test | 10 | 0.000804s | 0.000775s | 0.000826s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
