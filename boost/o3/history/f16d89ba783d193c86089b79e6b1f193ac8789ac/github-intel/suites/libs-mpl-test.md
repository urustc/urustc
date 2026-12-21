# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.285639 | 0.839371 | 0.816716 | — | — | — |
| largest_int.test | COMPILE | 0.102745 | 0.241373 | 0.301907 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011666 | 0.029534 | 0.033814 | — | — | — |
| template_arity.test | COMPILE | 0.096649 | 0.238508 | 0.299685 | — | — | — |
| is_seq.test | COMPILE | 0.003544 | 0.010453 | 0.021422 | — | — | — |
| token_equal.test | COMPILE | 0.003830 | 0.010397 | 0.021504 | — | — | — |
| advance.test | COMPILE | 0.110898 | 0.272826 | 0.310422 | — | — | — |
| always.test | COMPILE | 0.112924 | 0.282480 | 0.333111 | — | — | — |
| apply.test | COMPILE | 0.119390 | 0.284620 | 0.345295 | — | — | — |
| apply_wrap.test | COMPILE | 0.104476 | 0.246143 | 0.293539 | — | — | — |
| arithmetic.test | COMPILE | 0.112756 | 0.287599 | 0.338459 | — | — | — |
| as_sequence.test | COMPILE | 0.121646 | 0.295684 | 0.353085 | — | — | — |
| assert.test | COMPILE | 0.027440 | 0.056672 | 0.062890 | — | — | — |
| at.test | COMPILE | 0.122762 | 0.296251 | 0.349417 | — | — | — |
| back.test | COMPILE | 0.113362 | 0.279443 | 0.335816 | — | — | — |
| bind.test | COMPILE | 0.110606 | 0.267275 | 0.326852 | — | — | — |
| bitwise.test | COMPILE | 0.113113 | 0.279334 | 0.334654 | — | — | — |
| bool.test | RUN | 0.103003 | 0.248120 | 0.297905 | 0.001165 | 0.001269 | 0.001153 |
| comparison.test | COMPILE | 0.110545 | 0.275868 | 0.325659 | — | — | — |
| contains.test | COMPILE | 0.134092 | 0.339607 | 0.390544 | — | — | — |
| copy.test | COMPILE | 0.158982 | 0.398103 | 0.477358 | — | — | — |
| copy_if.test | COMPILE | 0.144095 | 0.358013 | 0.421229 | — | — | — |
| count.test | COMPILE | 0.137290 | 0.334398 | 0.397186 | — | — | — |
| count_if.test | COMPILE | 0.141183 | 0.351803 | 0.411509 | — | — | — |
| deque.test | COMPILE | 0.139954 | 0.332622 | 0.401929 | — | — | — |
| distance.test | COMPILE | 0.125912 | 0.308124 | 0.368898 | — | — | — |
| empty.test | COMPILE | 0.111511 | 0.279976 | 0.320485 | — | — | — |
| equal.test | COMPILE | 0.130200 | 0.315462 | 0.374612 | — | — | — |
| erase.test | COMPILE | 0.146525 | 0.370161 | 0.440554 | — | — | — |
| erase_range.test | COMPILE | 0.137858 | 0.346259 | 0.407632 | — | — | — |
| eval_if.test | COMPILE | 0.106084 | 0.255689 | 0.298420 | — | — | — |
| filter_view.test | COMPILE | 0.141743 | 0.348023 | 0.408123 | — | — | — |
| find.test | COMPILE | 0.137197 | 0.340880 | 0.395899 | — | — | — |
| find_if.test | COMPILE | 0.143049 | 0.351664 | 0.400548 | — | — | — |
| fold.test | COMPILE | 0.143627 | 0.367349 | 0.429481 | — | — | — |
| for_each.test | RUN | 0.215324 | 0.520070 | 0.669473 | 0.001126 | 0.001341 | 0.001341 |
| front.test | COMPILE | 0.114230 | 0.289431 | 0.338993 | — | — | — |
| get_tag_def.test | COMPILE | 0.103909 | 0.243705 | 0.288707 | — | — | — |
| has_xxx.test | COMPILE | 0.111336 | 0.270437 | 0.324181 | — | — | — |
| identity.test | COMPILE | 0.115166 | 0.281501 | 0.325282 | — | — | — |
| if.test | COMPILE | 0.104550 | 0.246580 | 0.296002 | — | — | — |
| index_of.test | COMPILE | 0.130684 | 0.327903 | 0.372302 | — | — | — |
| inherit.test | COMPILE | 0.108194 | 0.251484 | 0.307304 | — | — | — |
| insert.test | COMPILE | 0.149884 | 0.381333 | 0.447784 | — | — | — |
| insert_range.test | COMPILE | 0.205090 | 0.518467 | 0.655683 | — | — | — |
| int.test | RUN | 0.107239 | 0.276477 | 0.323696 | 0.001211 | 0.001390 | 0.001188 |
| char.test | RUN | 0.111790 | 0.285922 | 0.330779 | 0.001194 | 0.001104 | 0.001288 |
| char_unsigned.test | RUN | 0.109391 | 0.280523 | 0.322793 | 0.001182 | 0.001569 | 0.001149 |
| integral_c.test | RUN | 0.125178 | 0.363687 | 0.393927 | 0.001119 | 0.001338 | 0.001280 |
| integral_c_unsigned.test | RUN | 0.120693 | 0.357222 | 0.401816 | 0.001155 | 0.001400 | 0.001133 |
| is_placeholder.test | COMPILE | 0.106057 | 0.244514 | 0.299851 | — | — | — |
| is_sequence.test | COMPILE | 0.124348 | 0.302585 | 0.351920 | — | — | — |
| iterator_tags.test | COMPILE | 0.105474 | 0.259091 | 0.311551 | — | — | — |
| joint_view.test | COMPILE | 0.136480 | 0.345853 | 0.402764 | — | — | — |
| lambda.test | COMPILE | 0.130639 | 0.316617 | 0.381647 | — | — | — |
| lambda_args.test | COMPILE | 0.124275 | 0.302120 | 0.378451 | — | — | — |
| list.test | COMPILE | 0.128886 | 0.320280 | 0.375403 | — | — | — |
| list_c.test | COMPILE | 0.125678 | 0.304294 | 0.376570 | — | — | — |
| logical.test | COMPILE | 0.104680 | 0.252652 | 0.306365 | — | — | — |
| lower_bound.test | COMPILE | 0.132863 | 0.326179 | 0.382436 | — | — | — |
| map.test | COMPILE | 0.157815 | 0.400334 | 0.480204 | — | — | — |
| max_element.test | COMPILE | 0.126229 | 0.303437 | 0.371652 | — | — | — |
| min_max.test | COMPILE | 0.111405 | 0.263073 | 0.302972 | — | — | — |
| multiset.test | COMPILE | 0.135623 | 0.349612 | 0.400450 | — | — | — |
| next.test | COMPILE | 0.104274 | 0.242395 | 0.300477 | — | — | — |
| no_has_xxx.test | COMPILE | 0.110797 | 0.259997 | 0.318817 | — | — | — |
| numeric_ops.test | COMPILE | 0.119596 | 0.295351 | 0.362567 | — | — | — |
| pair_view.test | COMPILE | 0.139386 | 0.342606 | 0.399514 | — | — | — |
| partition.test | COMPILE | 0.152292 | 0.383130 | 0.439801 | — | — | — |
| pop_front.test | COMPILE | 0.125888 | 0.302638 | 0.362772 | — | — | — |
| push_back.test | COMPILE | 0.107039 | 0.259461 | 0.309594 | — | — | — |
| push_front.test | COMPILE | 0.124330 | 0.313813 | 0.365365 | — | — | — |
| quote.test | COMPILE | 0.104765 | 0.251474 | 0.298572 | — | — | — |
| range_c.test | COMPILE | 0.131733 | 0.321136 | 0.376706 | — | — | — |
| remove.test | COMPILE | 0.138806 | 0.347637 | 0.403112 | — | — | — |
| remove_if.test | COMPILE | 0.142382 | 0.353292 | 0.413580 | — | — | — |
| replace.test | COMPILE | 0.151867 | 0.388037 | 0.451207 | — | — | — |
| replace_if.test | COMPILE | 0.153386 | 0.391634 | 0.452011 | — | — | — |
| reverse.test | COMPILE | 0.147740 | 0.368191 | 0.427155 | — | — | — |
| same_as.test | COMPILE | 0.114717 | 0.270203 | 0.318833 | — | — | — |
| set.test | COMPILE | 0.194112 | 0.510008 | 0.639548 | — | — | — |
| set_c.test | COMPILE | 0.144653 | 0.345398 | 0.420528 | — | — | — |
| single_view.test | COMPILE | 0.127729 | 0.328148 | 0.383169 | — | — | — |
| size.test | COMPILE | 0.122085 | 0.304078 | 0.354374 | — | — | — |
| size_t.test | RUN | 0.110958 | 0.276898 | 0.320922 | 0.001081 | 0.001408 | 0.001342 |
| sizeof.test | COMPILE | 0.102336 | 0.241208 | 0.288482 | — | — | — |
| sort.test | COMPILE | 0.158167 | 0.411380 | 0.474590 | — | — | — |
| stable_partition.test | COMPILE | 0.150232 | 0.376684 | 0.448374 | — | — | — |
| transform.test | COMPILE | 0.158898 | 0.412682 | 0.487739 | — | — | — |
| transform_view.test | COMPILE | 0.131335 | 0.319185 | 0.382594 | — | — | — |
| unique.test | COMPILE | 0.137009 | 0.341512 | 0.403496 | — | — | — |
| unpack_args.test | COMPILE | 0.130987 | 0.324770 | 0.372273 | — | — | — |
| upper_bound.test | COMPILE | 0.131701 | 0.322937 | 0.371803 | — | — | — |
| vector.test | COMPILE | 0.149060 | 0.390747 | 0.451304 | — | — | — |
| vector_c.test | COMPILE | 0.130953 | 0.327649 | 0.391835 | — | — | — |
| zip_view.test | COMPILE | 0.182079 | 0.473706 | 0.570475 | — | — | — |
| string.test | RUN | 0.283926 | 0.962316 | 0.863658 | 0.000909 | 0.001049 | 0.000861 |
| issue_69.test | RUN | 0.012413 | 0.037127 | 0.038508 | 0.000465 | 0.000512 | 0.001099 |
| issue_84.test | RUN | 0.031138 | 0.070387 | 0.070434 | 0.000359 | 0.000423 | 0.000850 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.009×, 0.986× | 0.995× |
| clang | 1.091× | 1.088×, 1.094× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000798s | 0.000798s | 0.000790s | byte equality observed |
| char.test | 10 | 0.000771s | 0.000783s | 0.000796s | byte equality observed |
| char_unsigned.test | 10 | 0.000783s | 0.000767s | 0.000778s | byte equality observed |
| for_each.test | 10 | 0.000800s | 0.000826s | 0.000786s | byte equality observed |
| int.test | 10 | 0.000800s | 0.000803s | 0.000778s | byte equality observed |
| integral_c.test | 10 | 0.000794s | 0.000786s | 0.000766s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000778s | 0.000798s | 0.000775s | byte equality observed |
| issue_69.test | 10 | 0.000371s | 0.000366s | 0.000792s | byte equality observed |
| issue_84.test | 10 | 0.000359s | 0.000371s | 0.000792s | byte equality observed |
| size_t.test | 10 | 0.000795s | 0.000788s | 0.000766s | byte equality observed |
| string.test | 10 | 0.000801s | 0.000784s | 0.000823s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
