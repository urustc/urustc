# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.292098 | 0.865990 | 0.836595 | — | — | — |
| largest_int.test | COMPILE | 0.102726 | 0.239694 | 0.292580 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011715 | 0.030053 | 0.036515 | — | — | — |
| template_arity.test | COMPILE | 0.103689 | 0.236505 | 0.281657 | — | — | — |
| is_seq.test | COMPILE | 0.003814 | 0.010847 | 0.022596 | — | — | — |
| token_equal.test | COMPILE | 0.004005 | 0.011023 | 0.023201 | — | — | — |
| advance.test | COMPILE | 0.111107 | 0.274792 | 0.336435 | — | — | — |
| always.test | COMPILE | 0.114418 | 0.269970 | 0.347691 | — | — | — |
| apply.test | COMPILE | 0.120921 | 0.292194 | 0.349771 | — | — | — |
| apply_wrap.test | COMPILE | 0.105760 | 0.247115 | 0.309594 | — | — | — |
| arithmetic.test | COMPILE | 0.114068 | 0.276511 | 0.345188 | — | — | — |
| as_sequence.test | COMPILE | 0.121726 | 0.301510 | 0.347406 | — | — | — |
| assert.test | COMPILE | 0.027379 | 0.058086 | 0.068852 | — | — | — |
| at.test | COMPILE | 0.122399 | 0.298594 | 0.360181 | — | — | — |
| back.test | COMPILE | 0.114828 | 0.281668 | 0.342249 | — | — | — |
| bind.test | COMPILE | 0.112133 | 0.272448 | 0.333672 | — | — | — |
| bitwise.test | COMPILE | 0.113185 | 0.279881 | 0.334213 | — | — | — |
| bool.test | RUN | 0.105757 | 0.250294 | 0.299874 | 0.001225 | 0.001367 | 0.001309 |
| comparison.test | COMPILE | 0.113313 | 0.277742 | 0.327591 | — | — | — |
| contains.test | COMPILE | 0.134174 | 0.332247 | 0.392717 | — | — | — |
| copy.test | COMPILE | 0.162003 | 0.408764 | 0.475709 | — | — | — |
| copy_if.test | COMPILE | 0.144763 | 0.362455 | 0.428492 | — | — | — |
| count.test | COMPILE | 0.137348 | 0.329599 | 0.404255 | — | — | — |
| count_if.test | COMPILE | 0.144440 | 0.347162 | 0.417777 | — | — | — |
| deque.test | COMPILE | 0.136495 | 0.340640 | 0.399353 | — | — | — |
| distance.test | COMPILE | 0.127599 | 0.313066 | 0.370336 | — | — | — |
| empty.test | COMPILE | 0.111586 | 0.274266 | 0.320813 | — | — | — |
| equal.test | COMPILE | 0.132225 | 0.321236 | 0.376805 | — | — | — |
| erase.test | COMPILE | 0.147231 | 0.366299 | 0.444025 | — | — | — |
| erase_range.test | COMPILE | 0.142457 | 0.350726 | 0.418542 | — | — | — |
| eval_if.test | COMPILE | 0.104441 | 0.247731 | 0.308074 | — | — | — |
| filter_view.test | COMPILE | 0.143482 | 0.352782 | 0.417701 | — | — | — |
| find.test | COMPILE | 0.139568 | 0.335657 | 0.402012 | — | — | — |
| find_if.test | COMPILE | 0.140709 | 0.346450 | 0.420709 | — | — | — |
| fold.test | COMPILE | 0.147033 | 0.358717 | 0.441824 | — | — | — |
| for_each.test | RUN | 0.216830 | 0.535364 | 0.692074 | 0.001240 | 0.001361 | 0.001243 |
| front.test | COMPILE | 0.115580 | 0.286028 | 0.341290 | — | — | — |
| get_tag_def.test | COMPILE | 0.102721 | 0.249599 | 0.302583 | — | — | — |
| has_xxx.test | COMPILE | 0.111969 | 0.259975 | 0.349219 | — | — | — |
| identity.test | COMPILE | 0.115834 | 0.279615 | 0.338135 | — | — | — |
| if.test | COMPILE | 0.104869 | 0.246229 | 0.308329 | — | — | — |
| index_of.test | COMPILE | 0.130405 | 0.317945 | 0.391693 | — | — | — |
| inherit.test | COMPILE | 0.108910 | 0.256718 | 0.314944 | — | — | — |
| insert.test | COMPILE | 0.151568 | 0.384831 | 0.453729 | — | — | — |
| insert_range.test | COMPILE | 0.207872 | 0.509445 | 0.658681 | — | — | — |
| int.test | RUN | 0.107990 | 0.283550 | 0.335314 | 0.001424 | 0.001112 | 0.001199 |
| char.test | RUN | 0.109793 | 0.277662 | 0.328729 | 0.001307 | 0.001161 | 0.000996 |
| char_unsigned.test | RUN | 0.112994 | 0.280099 | 0.331345 | 0.001222 | 0.001484 | 0.001422 |
| integral_c.test | RUN | 0.121636 | 0.354929 | 0.410054 | 0.001217 | 0.001229 | 0.001320 |
| integral_c_unsigned.test | RUN | 0.121480 | 0.352992 | 0.410852 | 0.001335 | 0.001216 | 0.001275 |
| is_placeholder.test | COMPILE | 0.103344 | 0.251814 | 0.302535 | — | — | — |
| is_sequence.test | COMPILE | 0.125910 | 0.306237 | 0.363932 | — | — | — |
| iterator_tags.test | COMPILE | 0.110045 | 0.257160 | 0.307981 | — | — | — |
| joint_view.test | COMPILE | 0.137725 | 0.346038 | 0.418673 | — | — | — |
| lambda.test | COMPILE | 0.130168 | 0.306125 | 0.385075 | — | — | — |
| lambda_args.test | COMPILE | 0.125037 | 0.306427 | 0.390654 | — | — | — |
| list.test | COMPILE | 0.126507 | 0.318848 | 0.384067 | — | — | — |
| list_c.test | COMPILE | 0.129452 | 0.306267 | 0.393328 | — | — | — |
| logical.test | COMPILE | 0.103006 | 0.247775 | 0.312088 | — | — | — |
| lower_bound.test | COMPILE | 0.132893 | 0.331369 | 0.386635 | — | — | — |
| map.test | COMPILE | 0.158740 | 0.403158 | 0.488527 | — | — | — |
| max_element.test | COMPILE | 0.128503 | 0.305922 | 0.374992 | — | — | — |
| min_max.test | COMPILE | 0.110079 | 0.259126 | 0.323923 | — | — | — |
| multiset.test | COMPILE | 0.134836 | 0.345597 | 0.408925 | — | — | — |
| next.test | COMPILE | 0.104956 | 0.247350 | 0.304524 | — | — | — |
| no_has_xxx.test | COMPILE | 0.112663 | 0.265057 | 0.340043 | — | — | — |
| numeric_ops.test | COMPILE | 0.121771 | 0.301575 | 0.369888 | — | — | — |
| pair_view.test | COMPILE | 0.140301 | 0.346353 | 0.411545 | — | — | — |
| partition.test | COMPILE | 0.152736 | 0.378143 | 0.457749 | — | — | — |
| pop_front.test | COMPILE | 0.124953 | 0.309045 | 0.372287 | — | — | — |
| push_back.test | COMPILE | 0.107218 | 0.259598 | 0.322363 | — | — | — |
| push_front.test | COMPILE | 0.126995 | 0.310142 | 0.377279 | — | — | — |
| quote.test | COMPILE | 0.105724 | 0.249019 | 0.308867 | — | — | — |
| range_c.test | COMPILE | 0.130854 | 0.328742 | 0.393353 | — | — | — |
| remove.test | COMPILE | 0.137424 | 0.345098 | 0.411321 | — | — | — |
| remove_if.test | COMPILE | 0.143516 | 0.355576 | 0.430812 | — | — | — |
| replace.test | COMPILE | 0.154539 | 0.388932 | 0.457308 | — | — | — |
| replace_if.test | COMPILE | 0.154771 | 0.394681 | 0.458659 | — | — | — |
| reverse.test | COMPILE | 0.145707 | 0.364385 | 0.429357 | — | — | — |
| same_as.test | COMPILE | 0.112833 | 0.268099 | 0.322402 | — | — | — |
| set.test | COMPILE | 0.196124 | 0.510899 | 0.656206 | — | — | — |
| set_c.test | COMPILE | 0.143888 | 0.354889 | 0.431856 | — | — | — |
| single_view.test | COMPILE | 0.129449 | 0.323237 | 0.387630 | — | — | — |
| size.test | COMPILE | 0.125694 | 0.300006 | 0.368540 | — | — | — |
| size_t.test | RUN | 0.109704 | 0.276488 | 0.348340 | 0.001225 | 0.001436 | 0.001521 |
| sizeof.test | COMPILE | 0.104244 | 0.243715 | 0.305927 | — | — | — |
| sort.test | COMPILE | 0.166977 | 0.404269 | 0.487230 | — | — | — |
| stable_partition.test | COMPILE | 0.151454 | 0.381776 | 0.460021 | — | — | — |
| transform.test | COMPILE | 0.162493 | 0.413747 | 0.503654 | — | — | — |
| transform_view.test | COMPILE | 0.133616 | 0.330808 | 0.398315 | — | — | — |
| unique.test | COMPILE | 0.138746 | 0.345452 | 0.407960 | — | — | — |
| unpack_args.test | COMPILE | 0.129275 | 0.320219 | 0.376381 | — | — | — |
| upper_bound.test | COMPILE | 0.133048 | 0.319129 | 0.390939 | — | — | — |
| vector.test | COMPILE | 0.152030 | 0.393417 | 0.463544 | — | — | — |
| vector_c.test | COMPILE | 0.136091 | 0.322693 | 0.394446 | — | — | — |
| zip_view.test | COMPILE | 0.189494 | 0.479298 | 0.573382 | — | — | — |
| string.test | RUN | 0.291368 | 0.960875 | 0.845095 | 0.000952 | 0.000984 | 0.000884 |
| issue_69.test | RUN | 0.012494 | 0.037476 | 0.039578 | 0.000489 | 0.000493 | 0.001248 |
| issue_84.test | RUN | 0.021519 | 0.070228 | 0.072050 | 0.000424 | 0.000419 | 0.000916 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.974×, 0.995× | 1.004× |
| clang | 1.085× | 1.087×, 1.084× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000816s | 0.000782s | 0.000777s | byte equality observed |
| char.test | 10 | 0.000843s | 0.000792s | 0.000803s | byte equality observed |
| char_unsigned.test | 10 | 0.000836s | 0.000779s | 0.000786s | byte equality observed |
| for_each.test | 10 | 0.000837s | 0.000798s | 0.000813s | byte equality observed |
| int.test | 10 | 0.000822s | 0.000785s | 0.000801s | byte equality observed |
| integral_c.test | 10 | 0.000813s | 0.000812s | 0.000811s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000797s | 0.000815s | 0.000809s | byte equality observed |
| issue_69.test | 10 | 0.000373s | 0.000377s | 0.000810s | byte equality observed |
| issue_84.test | 10 | 0.000374s | 0.000366s | 0.000785s | byte equality observed |
| size_t.test | 10 | 0.000793s | 0.000810s | 0.000806s | byte equality observed |
| string.test | 10 | 0.000828s | 0.000802s | 0.000801s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
