# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.347814 | 1.018415 | 1.012897 | — | — | — |
| largest_int.test | COMPILE | 0.129893 | 0.283497 | 0.396006 | — | — | — |
| msvc_is_class.test | COMPILE | 0.015681 | 0.037716 | 0.042409 | — | — | — |
| template_arity.test | COMPILE | 0.129605 | 0.283068 | 0.395297 | — | — | — |
| is_seq.test | COMPILE | 0.004855 | 0.014195 | 0.026744 | — | — | — |
| token_equal.test | COMPILE | 0.004863 | 0.014676 | 0.027799 | — | — | — |
| advance.test | COMPILE | 0.142315 | 0.320805 | 0.406861 | — | — | — |
| always.test | COMPILE | 0.143940 | 0.313968 | 0.441754 | — | — | — |
| apply.test | COMPILE | 0.150881 | 0.350352 | 0.463161 | — | — | — |
| apply_wrap.test | COMPILE | 0.130357 | 0.284378 | 0.376488 | — | — | — |
| arithmetic.test | COMPILE | 0.139636 | 0.327090 | 0.438270 | — | — | — |
| as_sequence.test | COMPILE | 0.154066 | 0.357544 | 0.468977 | — | — | — |
| assert.test | COMPILE | 0.036986 | 0.070618 | 0.085457 | — | — | — |
| at.test | COMPILE | 0.152246 | 0.347536 | 0.459028 | — | — | — |
| back.test | COMPILE | 0.142971 | 0.328020 | 0.443634 | — | — | — |
| bind.test | COMPILE | 0.137572 | 0.320128 | 0.426866 | — | — | — |
| bitwise.test | COMPILE | 0.145489 | 0.327572 | 0.441632 | — | — | — |
| bool.test | RUN | 0.129935 | 0.282872 | 0.396366 | 0.001495 | 0.001603 | 0.001446 |
| comparison.test | COMPILE | 0.138740 | 0.314766 | 0.432284 | — | — | — |
| contains.test | COMPILE | 0.167874 | 0.404776 | 0.501630 | — | — | — |
| copy.test | COMPILE | 0.205290 | 0.479301 | 0.613341 | — | — | — |
| copy_if.test | COMPILE | 0.179095 | 0.413831 | 0.544572 | — | — | — |
| count.test | COMPILE | 0.171770 | 0.383059 | 0.527531 | — | — | — |
| count_if.test | COMPILE | 0.178835 | 0.416943 | 0.528351 | — | — | — |
| deque.test | COMPILE | 0.171756 | 0.399035 | 0.513702 | — | — | — |
| distance.test | COMPILE | 0.160235 | 0.362948 | 0.478348 | — | — | — |
| empty.test | COMPILE | 0.139423 | 0.323321 | 0.435300 | — | — | — |
| equal.test | COMPILE | 0.162506 | 0.372804 | 0.481966 | — | — | — |
| erase.test | COMPILE | 0.187947 | 0.439095 | 0.569171 | — | — | — |
| erase_range.test | COMPILE | 0.177237 | 0.411206 | 0.534998 | — | — | — |
| eval_if.test | COMPILE | 0.134992 | 0.293616 | 0.400056 | — | — | — |
| filter_view.test | COMPILE | 0.178144 | 0.409542 | 0.525079 | — | — | — |
| find.test | COMPILE | 0.172878 | 0.404608 | 0.514158 | — | — | — |
| find_if.test | COMPILE | 0.177463 | 0.400813 | 0.525869 | — | — | — |
| fold.test | COMPILE | 0.188193 | 0.423383 | 0.561979 | — | — | — |
| for_each.test | RUN | 0.266996 | 0.598238 | 0.851907 | 0.001603 | 0.001777 | 0.001679 |
| front.test | COMPILE | 0.147080 | 0.338849 | 0.449513 | — | — | — |
| get_tag_def.test | COMPILE | 0.130364 | 0.278101 | 0.379312 | — | — | — |
| has_xxx.test | COMPILE | 0.145726 | 0.314101 | 0.427817 | — | — | — |
| identity.test | COMPILE | 0.142511 | 0.322921 | 0.404340 | — | — | — |
| if.test | COMPILE | 0.130844 | 0.284793 | 0.375306 | — | — | — |
| index_of.test | COMPILE | 0.170159 | 0.369656 | 0.485128 | — | — | — |
| inherit.test | COMPILE | 0.137497 | 0.291307 | 0.384870 | — | — | — |
| insert.test | COMPILE | 0.191314 | 0.446805 | 0.586516 | — | — | — |
| insert_range.test | COMPILE | 0.267688 | 0.605425 | 0.852121 | — | — | — |
| int.test | RUN | 0.140080 | 0.332562 | 0.424606 | 0.001567 | 0.001576 | 0.001422 |
| char.test | RUN | 0.142171 | 0.324414 | 0.439801 | 0.001571 | 0.001633 | 0.001568 |
| char_unsigned.test | RUN | 0.133837 | 0.330245 | 0.406349 | 0.001584 | 0.001826 | 0.001777 |
| integral_c.test | RUN | 0.147072 | 0.414900 | 0.496609 | 0.001755 | 0.001580 | 0.001730 |
| integral_c_unsigned.test | RUN | 0.155238 | 0.418705 | 0.518822 | 0.001635 | 0.001703 | 0.001580 |
| is_placeholder.test | COMPILE | 0.131632 | 0.283205 | 0.403962 | — | — | — |
| is_sequence.test | COMPILE | 0.161338 | 0.363478 | 0.446224 | — | — | — |
| iterator_tags.test | COMPILE | 0.136232 | 0.310081 | 0.380239 | — | — | — |
| joint_view.test | COMPILE | 0.176308 | 0.401406 | 0.532101 | — | — | — |
| lambda.test | COMPILE | 0.163353 | 0.379162 | 0.485364 | — | — | — |
| lambda_args.test | COMPILE | 0.157870 | 0.347694 | 0.501286 | — | — | — |
| list.test | COMPILE | 0.163781 | 0.370984 | 0.488873 | — | — | — |
| list_c.test | COMPILE | 0.161800 | 0.359653 | 0.495036 | — | — | — |
| logical.test | COMPILE | 0.133192 | 0.283099 | 0.388063 | — | — | — |
| lower_bound.test | COMPILE | 0.166603 | 0.386408 | 0.500547 | — | — | — |
| map.test | COMPILE | 0.197783 | 0.477789 | 0.625212 | — | — | — |
| max_element.test | COMPILE | 0.160175 | 0.366630 | 0.489084 | — | — | — |
| min_max.test | COMPILE | 0.137494 | 0.311950 | 0.399901 | — | — | — |
| multiset.test | COMPILE | 0.171634 | 0.401761 | 0.522566 | — | — | — |
| next.test | COMPILE | 0.132026 | 0.295082 | 0.393763 | — | — | — |
| no_has_xxx.test | COMPILE | 0.141476 | 0.310616 | 0.434314 | — | — | — |
| numeric_ops.test | COMPILE | 0.153531 | 0.366613 | 0.452659 | — | — | — |
| pair_view.test | COMPILE | 0.178909 | 0.400581 | 0.530838 | — | — | — |
| partition.test | COMPILE | 0.192234 | 0.437674 | 0.581176 | — | — | — |
| pop_front.test | COMPILE | 0.159272 | 0.354027 | 0.481290 | — | — | — |
| push_back.test | COMPILE | 0.137452 | 0.305826 | 0.401813 | — | — | — |
| push_front.test | COMPILE | 0.159288 | 0.367660 | 0.482523 | — | — | — |
| quote.test | COMPILE | 0.130961 | 0.293262 | 0.396486 | — | — | — |
| range_c.test | COMPILE | 0.166881 | 0.381561 | 0.496986 | — | — | — |
| remove.test | COMPILE | 0.173585 | 0.408968 | 0.523330 | — | — | — |
| remove_if.test | COMPILE | 0.180276 | 0.415179 | 0.548443 | — | — | — |
| replace.test | COMPILE | 0.188991 | 0.450899 | 0.586680 | — | — | — |
| replace_if.test | COMPILE | 0.193430 | 0.460956 | 0.594395 | — | — | — |
| reverse.test | COMPILE | 0.184036 | 0.428081 | 0.560448 | — | — | — |
| same_as.test | COMPILE | 0.142624 | 0.311247 | 0.412316 | — | — | — |
| set.test | COMPILE | 0.241178 | 0.589172 | 0.858642 | — | — | — |
| set_c.test | COMPILE | 0.180578 | 0.411700 | 0.552511 | — | — | — |
| single_view.test | COMPILE | 0.164612 | 0.380720 | 0.489313 | — | — | — |
| size.test | COMPILE | 0.156970 | 0.358850 | 0.475694 | — | — | — |
| size_t.test | RUN | 0.141817 | 0.334260 | 0.435987 | 0.001541 | 0.001612 | 0.001712 |
| sizeof.test | COMPILE | 0.129911 | 0.294528 | 0.400255 | — | — | — |
| sort.test | COMPILE | 0.207065 | 0.467785 | 0.625453 | — | — | — |
| stable_partition.test | COMPILE | 0.193490 | 0.452971 | 0.588047 | — | — | — |
| transform.test | COMPILE | 0.203593 | 0.477128 | 0.625288 | — | — | — |
| transform_view.test | COMPILE | 0.168250 | 0.390681 | 0.507859 | — | — | — |
| unique.test | COMPILE | 0.172895 | 0.397175 | 0.522596 | — | — | — |
| unpack_args.test | COMPILE | 0.161440 | 0.376595 | 0.485175 | — | — | — |
| upper_bound.test | COMPILE | 0.167344 | 0.376459 | 0.469366 | — | — | — |
| vector.test | COMPILE | 0.193971 | 0.454843 | 0.560082 | — | — | — |
| vector_c.test | COMPILE | 0.168255 | 0.363930 | 0.518876 | — | — | — |
| zip_view.test | COMPILE | 0.234346 | 0.562138 | 0.676143 | — | — | — |
| string.test | RUN | 0.346593 | 1.105856 | 0.997270 | 0.001306 | 0.001262 | 0.001194 |
| issue_69.test | RUN | 0.017330 | 0.046469 | 0.050169 | 0.000524 | 0.000499 | 0.001413 |
| issue_84.test | RUN | 0.039849 | 0.085654 | 0.087655 | 0.000513 | 0.000565 | 0.001208 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 0.998×, 1.022× | 0.995× |
| clang | 1.097× | 1.104×, 1.090× | 1.027× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000979s | 0.000973s | 0.001000s | byte equality observed |
| char.test | 10 | 0.000976s | 0.000986s | 0.000995s | byte equality observed |
| char_unsigned.test | 10 | 0.000989s | 0.000965s | 0.001009s | byte equality observed |
| for_each.test | 10 | 0.000996s | 0.000966s | 0.000998s | byte equality observed |
| int.test | 10 | 0.000981s | 0.000970s | 0.001012s | byte equality observed |
| integral_c.test | 10 | 0.000975s | 0.001022s | 0.001002s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001009s | 0.000996s | 0.000985s | byte equality observed |
| issue_69.test | 10 | 0.000463s | 0.000473s | 0.000981s | byte equality observed |
| issue_84.test | 10 | 0.000466s | 0.000470s | 0.000952s | byte equality observed |
| size_t.test | 10 | 0.000974s | 0.001012s | 0.000990s | byte equality observed |
| string.test | 10 | 0.001004s | 0.000973s | 0.000967s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
