# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.349418 | 1.019569 | 1.035224 | — | — | — |
| largest_int.test | COMPILE | 0.128027 | 0.280591 | 0.350653 | — | — | — |
| msvc_is_class.test | COMPILE | 0.015484 | 0.037951 | 0.041962 | — | — | — |
| template_arity.test | COMPILE | 0.127107 | 0.279963 | 0.346169 | — | — | — |
| is_seq.test | COMPILE | 0.005002 | 0.013589 | 0.027447 | — | — | — |
| token_equal.test | COMPILE | 0.004873 | 0.013891 | 0.028106 | — | — | — |
| advance.test | COMPILE | 0.139912 | 0.321722 | 0.418167 | — | — | — |
| always.test | COMPILE | 0.141720 | 0.329358 | 0.430254 | — | — | — |
| apply.test | COMPILE | 0.149020 | 0.328338 | 0.431683 | — | — | — |
| apply_wrap.test | COMPILE | 0.131123 | 0.283253 | 0.385997 | — | — | — |
| arithmetic.test | COMPILE | 0.139069 | 0.329517 | 0.429458 | — | — | — |
| as_sequence.test | COMPILE | 0.151426 | 0.355991 | 0.424832 | — | — | — |
| assert.test | COMPILE | 0.036857 | 0.071780 | 0.087694 | — | — | — |
| at.test | COMPILE | 0.151045 | 0.348239 | 0.456434 | — | — | — |
| back.test | COMPILE | 0.142896 | 0.340044 | 0.429448 | — | — | — |
| bind.test | COMPILE | 0.138761 | 0.323356 | 0.419968 | — | — | — |
| bitwise.test | COMPILE | 0.142698 | 0.333556 | 0.426478 | — | — | — |
| bool.test | RUN | 0.130730 | 0.284193 | 0.372637 | 0.001554 | 0.001486 | 0.001621 |
| comparison.test | COMPILE | 0.139263 | 0.320457 | 0.406844 | — | — | — |
| contains.test | COMPILE | 0.167076 | 0.400633 | 0.491763 | — | — | — |
| copy.test | COMPILE | 0.203226 | 0.473456 | 0.606842 | — | — | — |
| copy_if.test | COMPILE | 0.178056 | 0.418419 | 0.530632 | — | — | — |
| count.test | COMPILE | 0.173026 | 0.391174 | 0.514189 | — | — | — |
| count_if.test | COMPILE | 0.183161 | 0.400129 | 0.541489 | — | — | — |
| deque.test | COMPILE | 0.169623 | 0.400571 | 0.502426 | — | — | — |
| distance.test | COMPILE | 0.158444 | 0.362881 | 0.462335 | — | — | — |
| empty.test | COMPILE | 0.138181 | 0.320278 | 0.411267 | — | — | — |
| equal.test | COMPILE | 0.162454 | 0.367137 | 0.491189 | — | — | — |
| erase.test | COMPILE | 0.184607 | 0.434944 | 0.561116 | — | — | — |
| erase_range.test | COMPILE | 0.175177 | 0.420757 | 0.530157 | — | — | — |
| eval_if.test | COMPILE | 0.126327 | 0.297068 | 0.375686 | — | — | — |
| filter_view.test | COMPILE | 0.176877 | 0.407819 | 0.517849 | — | — | — |
| find.test | COMPILE | 0.172509 | 0.403725 | 0.506237 | — | — | — |
| find_if.test | COMPILE | 0.176430 | 0.402878 | 0.525297 | — | — | — |
| fold.test | COMPILE | 0.182924 | 0.426231 | 0.555194 | — | — | — |
| for_each.test | RUN | 0.264139 | 0.608851 | 0.853789 | 0.001800 | 0.001802 | 0.001744 |
| front.test | COMPILE | 0.143391 | 0.341485 | 0.427833 | — | — | — |
| get_tag_def.test | COMPILE | 0.129749 | 0.282596 | 0.398798 | — | — | — |
| has_xxx.test | COMPILE | 0.145741 | 0.318804 | 0.416914 | — | — | — |
| identity.test | COMPILE | 0.141181 | 0.322717 | 0.418428 | — | — | — |
| if.test | COMPILE | 0.129711 | 0.286455 | 0.356933 | — | — | — |
| index_of.test | COMPILE | 0.162466 | 0.376859 | 0.471651 | — | — | — |
| inherit.test | COMPILE | 0.139392 | 0.291016 | 0.380768 | — | — | — |
| insert.test | COMPILE | 0.189987 | 0.445480 | 0.583390 | — | — | — |
| insert_range.test | COMPILE | 0.254490 | 0.608514 | 0.850356 | — | — | — |
| int.test | RUN | 0.137083 | 0.326807 | 0.415165 | 0.001662 | 0.001708 | 0.001633 |
| char.test | RUN | 0.136728 | 0.337111 | 0.438010 | 0.001791 | 0.001446 | 0.001397 |
| char_unsigned.test | RUN | 0.139219 | 0.321876 | 0.397058 | 0.001547 | 0.001853 | 0.001820 |
| integral_c.test | RUN | 0.151807 | 0.417329 | 0.486884 | 0.001743 | 0.001677 | 0.001640 |
| integral_c_unsigned.test | RUN | 0.149630 | 0.408362 | 0.517908 | 0.001478 | 0.001601 | 0.001682 |
| is_placeholder.test | COMPILE | 0.129498 | 0.298833 | 0.398483 | — | — | — |
| is_sequence.test | COMPILE | 0.160108 | 0.364155 | 0.434870 | — | — | — |
| iterator_tags.test | COMPILE | 0.135413 | 0.296521 | 0.379916 | — | — | — |
| joint_view.test | COMPILE | 0.176552 | 0.399456 | 0.533322 | — | — | — |
| lambda.test | COMPILE | 0.160476 | 0.371653 | 0.507004 | — | — | — |
| lambda_args.test | COMPILE | 0.160439 | 0.355312 | 0.475349 | — | — | — |
| list.test | COMPILE | 0.160430 | 0.372311 | 0.476352 | — | — | — |
| list_c.test | COMPILE | 0.160590 | 0.358294 | 0.501516 | — | — | — |
| logical.test | COMPILE | 0.131667 | 0.290262 | 0.405508 | — | — | — |
| lower_bound.test | COMPILE | 0.167421 | 0.388058 | 0.471595 | — | — | — |
| map.test | COMPILE | 0.195007 | 0.474165 | 0.613777 | — | — | — |
| max_element.test | COMPILE | 0.159380 | 0.368590 | 0.475515 | — | — | — |
| min_max.test | COMPILE | 0.136248 | 0.297111 | 0.416354 | — | — | — |
| multiset.test | COMPILE | 0.170026 | 0.402670 | 0.510408 | — | — | — |
| next.test | COMPILE | 0.131267 | 0.285812 | 0.368501 | — | — | — |
| no_has_xxx.test | COMPILE | 0.141306 | 0.318300 | 0.428972 | — | — | — |
| numeric_ops.test | COMPILE | 0.152779 | 0.366603 | 0.468611 | — | — | — |
| pair_view.test | COMPILE | 0.176091 | 0.398820 | 0.510223 | — | — | — |
| partition.test | COMPILE | 0.191051 | 0.429932 | 0.570751 | — | — | — |
| pop_front.test | COMPILE | 0.156076 | 0.368348 | 0.473624 | — | — | — |
| push_back.test | COMPILE | 0.134210 | 0.310003 | 0.407089 | — | — | — |
| push_front.test | COMPILE | 0.156474 | 0.370098 | 0.464648 | — | — | — |
| quote.test | COMPILE | 0.131310 | 0.298377 | 0.384831 | — | — | — |
| range_c.test | COMPILE | 0.164614 | 0.380575 | 0.479757 | — | — | — |
| remove.test | COMPILE | 0.171972 | 0.405410 | 0.512750 | — | — | — |
| remove_if.test | COMPILE | 0.179829 | 0.421102 | 0.538076 | — | — | — |
| replace.test | COMPILE | 0.189716 | 0.455034 | 0.573462 | — | — | — |
| replace_if.test | COMPILE | 0.192791 | 0.452831 | 0.584900 | — | — | — |
| reverse.test | COMPILE | 0.182445 | 0.429523 | 0.543806 | — | — | — |
| same_as.test | COMPILE | 0.145084 | 0.316517 | 0.425697 | — | — | — |
| set.test | COMPILE | 0.241746 | 0.599804 | 0.824560 | — | — | — |
| set_c.test | COMPILE | 0.181128 | 0.409014 | 0.558234 | — | — | — |
| single_view.test | COMPILE | 0.160473 | 0.380584 | 0.482927 | — | — | — |
| size.test | COMPILE | 0.157252 | 0.362069 | 0.461789 | — | — | — |
| size_t.test | RUN | 0.137554 | 0.325224 | 0.408558 | 0.001495 | 0.001808 | 0.001694 |
| sizeof.test | COMPILE | 0.128397 | 0.289066 | 0.375993 | — | — | — |
| sort.test | COMPILE | 0.200926 | 0.477782 | 0.615307 | — | — | — |
| stable_partition.test | COMPILE | 0.191073 | 0.439029 | 0.571506 | — | — | — |
| transform.test | COMPILE | 0.201108 | 0.481369 | 0.616361 | — | — | — |
| transform_view.test | COMPILE | 0.165975 | 0.376671 | 0.484720 | — | — | — |
| unique.test | COMPILE | 0.173376 | 0.409267 | 0.535250 | — | — | — |
| unpack_args.test | COMPILE | 0.162155 | 0.377919 | 0.495385 | — | — | — |
| upper_bound.test | COMPILE | 0.165279 | 0.389994 | 0.499871 | — | — | — |
| vector.test | COMPILE | 0.189222 | 0.458221 | 0.588048 | — | — | — |
| vector_c.test | COMPILE | 0.169740 | 0.362853 | 0.492630 | — | — | — |
| zip_view.test | COMPILE | 0.231571 | 0.559895 | 0.712042 | — | — | — |
| string.test | RUN | 0.340773 | 1.093418 | 0.980891 | 0.001267 | 0.001247 | 0.001209 |
| issue_69.test | RUN | 0.017333 | 0.047948 | 0.051597 | 0.000603 | 0.000714 | 0.001591 |
| issue_84.test | RUN | 0.036975 | 0.086546 | 0.096942 | 0.000547 | 0.000584 | 0.001262 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.980×, 0.991× | 1.022× |
| clang | 1.102× | 1.084×, 1.119× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000998s | 0.001007s | 0.001009s | byte equality observed |
| char.test | 10 | 0.000974s | 0.000977s | 0.001002s | byte equality observed |
| char_unsigned.test | 10 | 0.000991s | 0.000964s | 0.000989s | byte equality observed |
| for_each.test | 10 | 0.000995s | 0.000990s | 0.000995s | byte equality observed |
| int.test | 10 | 0.000996s | 0.000969s | 0.000991s | byte equality observed |
| integral_c.test | 10 | 0.000999s | 0.000944s | 0.000980s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001000s | 0.000995s | 0.000997s | byte equality observed |
| issue_69.test | 10 | 0.000466s | 0.000465s | 0.000955s | byte equality observed |
| issue_84.test | 10 | 0.000474s | 0.000471s | 0.000955s | byte equality observed |
| size_t.test | 10 | 0.000989s | 0.000993s | 0.000970s | byte equality observed |
| string.test | 10 | 0.000991s | 0.000970s | 0.000979s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
