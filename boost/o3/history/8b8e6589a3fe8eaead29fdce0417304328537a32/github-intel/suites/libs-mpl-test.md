# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.282091 | 0.855205 | 0.797911 | — | — | — |
| largest_int.test | COMPILE | 0.099833 | 0.238660 | 0.272029 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011640 | 0.029130 | 0.029851 | — | — | — |
| template_arity.test | COMPILE | 0.095195 | 0.233008 | 0.267874 | — | — | — |
| is_seq.test | COMPILE | 0.003558 | 0.010426 | 0.016833 | — | — | — |
| token_equal.test | COMPILE | 0.003726 | 0.010711 | 0.017579 | — | — | — |
| advance.test | COMPILE | 0.105150 | 0.269562 | 0.310328 | — | — | — |
| always.test | COMPILE | 0.109048 | 0.268844 | 0.308382 | — | — | — |
| apply.test | COMPILE | 0.108885 | 0.290608 | 0.334835 | — | — | — |
| apply_wrap.test | COMPILE | 0.099904 | 0.245330 | 0.284902 | — | — | — |
| arithmetic.test | COMPILE | 0.110574 | 0.273688 | 0.309456 | — | — | — |
| as_sequence.test | COMPILE | 0.114480 | 0.300317 | 0.335715 | — | — | — |
| assert.test | COMPILE | 0.026973 | 0.054878 | 0.059797 | — | — | — |
| at.test | COMPILE | 0.116400 | 0.295165 | 0.339273 | — | — | — |
| back.test | COMPILE | 0.110180 | 0.279808 | 0.324960 | — | — | — |
| bind.test | COMPILE | 0.107026 | 0.273399 | 0.311429 | — | — | — |
| bitwise.test | COMPILE | 0.107202 | 0.275548 | 0.318573 | — | — | — |
| bool.test | RUN | 0.097681 | 0.240066 | 0.290363 | 0.001142 | 0.001127 | 0.001028 |
| comparison.test | COMPILE | 0.107533 | 0.269932 | 0.311148 | — | — | — |
| contains.test | COMPILE | 0.131143 | 0.338530 | 0.376913 | — | — | — |
| copy.test | COMPILE | 0.150555 | 0.400976 | 0.456312 | — | — | — |
| copy_if.test | COMPILE | 0.133878 | 0.360993 | 0.407998 | — | — | — |
| count.test | COMPILE | 0.131515 | 0.330422 | 0.391498 | — | — | — |
| count_if.test | COMPILE | 0.138636 | 0.340112 | 0.404319 | — | — | — |
| deque.test | COMPILE | 0.130184 | 0.341005 | 0.382005 | — | — | — |
| distance.test | COMPILE | 0.123485 | 0.299638 | 0.356341 | — | — | — |
| empty.test | COMPILE | 0.109423 | 0.270869 | 0.312397 | — | — | — |
| equal.test | COMPILE | 0.125630 | 0.314330 | 0.362526 | — | — | — |
| erase.test | COMPILE | 0.143034 | 0.369087 | 0.427440 | — | — | — |
| erase_range.test | COMPILE | 0.135611 | 0.354070 | 0.402006 | — | — | — |
| eval_if.test | COMPILE | 0.101300 | 0.252371 | 0.295286 | — | — | — |
| filter_view.test | COMPILE | 0.133979 | 0.345467 | 0.399475 | — | — | — |
| find.test | COMPILE | 0.133030 | 0.337601 | 0.392352 | — | — | — |
| find_if.test | COMPILE | 0.124546 | 0.341037 | 0.401091 | — | — | — |
| fold.test | COMPILE | 0.139492 | 0.361014 | 0.424654 | — | — | — |
| for_each.test | RUN | 0.212476 | 0.520849 | 0.660044 | 0.001163 | 0.001203 | 0.001027 |
| front.test | COMPILE | 0.107612 | 0.288172 | 0.328705 | — | — | — |
| get_tag_def.test | COMPILE | 0.099220 | 0.238459 | 0.289535 | — | — | — |
| has_xxx.test | COMPILE | 0.107578 | 0.264143 | 0.329679 | — | — | — |
| identity.test | COMPILE | 0.106908 | 0.273650 | 0.324023 | — | — | — |
| if.test | COMPILE | 0.094612 | 0.242016 | 0.289162 | — | — | — |
| index_of.test | COMPILE | 0.125473 | 0.312994 | 0.370145 | — | — | — |
| inherit.test | COMPILE | 0.100793 | 0.249947 | 0.301622 | — | — | — |
| insert.test | COMPILE | 0.145563 | 0.380274 | 0.435837 | — | — | — |
| insert_range.test | COMPILE | 0.193302 | 0.507831 | 0.616918 | — | — | — |
| int.test | RUN | 0.099088 | 0.277838 | 0.318792 | 0.001254 | 0.001281 | 0.001153 |
| char.test | RUN | 0.105545 | 0.273547 | 0.318654 | 0.001158 | 0.001294 | 0.001113 |
| char_unsigned.test | RUN | 0.105944 | 0.272681 | 0.319539 | 0.001208 | 0.001421 | 0.001053 |
| integral_c.test | RUN | 0.114234 | 0.356179 | 0.391498 | 0.001203 | 0.001140 | 0.001008 |
| integral_c_unsigned.test | RUN | 0.114653 | 0.348102 | 0.391202 | 0.001140 | 0.001245 | 0.001013 |
| is_placeholder.test | COMPILE | 0.093557 | 0.247217 | 0.291345 | — | — | — |
| is_sequence.test | COMPILE | 0.118652 | 0.302559 | 0.343047 | — | — | — |
| iterator_tags.test | COMPILE | 0.102006 | 0.251182 | 0.283021 | — | — | — |
| joint_view.test | COMPILE | 0.133017 | 0.341626 | 0.396710 | — | — | — |
| lambda.test | COMPILE | 0.125404 | 0.316531 | 0.369448 | — | — | — |
| lambda_args.test | COMPILE | 0.118201 | 0.301018 | 0.364724 | — | — | — |
| list.test | COMPILE | 0.122689 | 0.309586 | 0.358289 | — | — | — |
| list_c.test | COMPILE | 0.123580 | 0.309242 | 0.369063 | — | — | — |
| logical.test | COMPILE | 0.088138 | 0.243873 | 0.284697 | — | — | — |
| lower_bound.test | COMPILE | 0.126235 | 0.324723 | 0.372012 | — | — | — |
| map.test | COMPILE | 0.147078 | 0.395947 | 0.463306 | — | — | — |
| max_element.test | COMPILE | 0.123209 | 0.305277 | 0.358837 | — | — | — |
| min_max.test | COMPILE | 0.105902 | 0.255850 | 0.297243 | — | — | — |
| multiset.test | COMPILE | 0.129670 | 0.341358 | 0.388283 | — | — | — |
| next.test | COMPILE | 0.101938 | 0.244707 | 0.288988 | — | — | — |
| no_has_xxx.test | COMPILE | 0.109938 | 0.264336 | 0.316831 | — | — | — |
| numeric_ops.test | COMPILE | 0.119251 | 0.297419 | 0.342309 | — | — | — |
| pair_view.test | COMPILE | 0.137336 | 0.337949 | 0.391272 | — | — | — |
| partition.test | COMPILE | 0.145859 | 0.373836 | 0.436389 | — | — | — |
| pop_front.test | COMPILE | 0.121294 | 0.306368 | 0.351792 | — | — | — |
| push_back.test | COMPILE | 0.104240 | 0.260662 | 0.305088 | — | — | — |
| push_front.test | COMPILE | 0.118729 | 0.307613 | 0.355186 | — | — | — |
| quote.test | COMPILE | 0.098375 | 0.251513 | 0.291472 | — | — | — |
| range_c.test | COMPILE | 0.122709 | 0.327321 | 0.373235 | — | — | — |
| remove.test | COMPILE | 0.131849 | 0.342742 | 0.391712 | — | — | — |
| remove_if.test | COMPILE | 0.135067 | 0.355777 | 0.411214 | — | — | — |
| replace.test | COMPILE | 0.145976 | 0.384636 | 0.433824 | — | — | — |
| replace_if.test | COMPILE | 0.147350 | 0.390339 | 0.445459 | — | — | — |
| reverse.test | COMPILE | 0.139807 | 0.361662 | 0.412667 | — | — | — |
| same_as.test | COMPILE | 0.107293 | 0.264965 | 0.311464 | — | — | — |
| set.test | COMPILE | 0.185350 | 0.507402 | 0.603438 | — | — | — |
| set_c.test | COMPILE | 0.134978 | 0.352198 | 0.408090 | — | — | — |
| single_view.test | COMPILE | 0.120840 | 0.317948 | 0.375115 | — | — | — |
| size.test | COMPILE | 0.117342 | 0.298681 | 0.343707 | — | — | — |
| size_t.test | RUN | 0.107125 | 0.274334 | 0.319222 | 0.001208 | 0.001352 | 0.001088 |
| sizeof.test | COMPILE | 0.100100 | 0.241192 | 0.282598 | — | — | — |
| sort.test | COMPILE | 0.149277 | 0.406246 | 0.465301 | — | — | — |
| stable_partition.test | COMPILE | 0.148782 | 0.372071 | 0.428896 | — | — | — |
| transform.test | COMPILE | 0.154448 | 0.406235 | 0.468982 | — | — | — |
| transform_view.test | COMPILE | 0.128853 | 0.321160 | 0.375168 | — | — | — |
| unique.test | COMPILE | 0.130728 | 0.346624 | 0.391180 | — | — | — |
| unpack_args.test | COMPILE | 0.124211 | 0.313057 | 0.360628 | — | — | — |
| upper_bound.test | COMPILE | 0.127101 | 0.324190 | 0.371794 | — | — | — |
| vector.test | COMPILE | 0.147877 | 0.381790 | 0.434299 | — | — | — |
| vector_c.test | COMPILE | 0.126772 | 0.315697 | 0.383255 | — | — | — |
| zip_view.test | COMPILE | 0.180353 | 0.478976 | 0.537628 | — | — | — |
| string.test | RUN | 0.280501 | 0.954383 | 0.818367 | 0.000842 | 0.000929 | 0.000788 |
| issue_69.test | RUN | 0.012030 | 0.035981 | 0.034280 | 0.000399 | 0.000519 | 0.001007 |
| issue_84.test | RUN | 0.030072 | 0.073230 | 0.067862 | 0.000392 | 0.000405 | 0.000748 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.009×, 0.988× | 1.014× |
| clang | 1.115× | 1.121×, 1.110× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000780s | 0.000798s | 0.000801s | byte equality observed |
| char.test | 10 | 0.000795s | 0.000809s | 0.000808s | byte equality observed |
| char_unsigned.test | 10 | 0.000782s | 0.000776s | 0.000783s | byte equality observed |
| for_each.test | 10 | 0.000789s | 0.000785s | 0.000804s | byte equality observed |
| int.test | 10 | 0.000788s | 0.000783s | 0.000782s | byte equality observed |
| integral_c.test | 10 | 0.000780s | 0.000788s | 0.000778s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000773s | 0.000787s | 0.000795s | byte equality observed |
| issue_69.test | 10 | 0.000361s | 0.000367s | 0.000782s | byte equality observed |
| issue_84.test | 10 | 0.000347s | 0.000353s | 0.000767s | byte equality observed |
| size_t.test | 10 | 0.000782s | 0.000773s | 0.000797s | byte equality observed |
| string.test | 10 | 0.000800s | 0.000802s | 0.000777s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
