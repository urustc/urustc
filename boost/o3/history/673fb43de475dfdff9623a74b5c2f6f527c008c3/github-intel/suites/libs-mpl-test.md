# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.442894 | 1.307134 | 1.280593 | — | — | — |
| largest_int.test | COMPILE | 0.152361 | 0.365575 | 0.438247 | — | — | — |
| msvc_is_class.test | COMPILE | 0.018496 | 0.045276 | 0.045826 | — | — | — |
| template_arity.test | COMPILE | 0.153263 | 0.357359 | 0.435826 | — | — | — |
| is_seq.test | COMPILE | 0.005178 | 0.014704 | 0.026910 | — | — | — |
| token_equal.test | COMPILE | 0.005285 | 0.014747 | 0.027609 | — | — | — |
| advance.test | COMPILE | 0.167845 | 0.410735 | 0.497374 | — | — | — |
| always.test | COMPILE | 0.171933 | 0.422556 | 0.501395 | — | — | — |
| apply.test | COMPILE | 0.185114 | 0.427007 | 0.540567 | — | — | — |
| apply_wrap.test | COMPILE | 0.156521 | 0.372014 | 0.458751 | — | — | — |
| arithmetic.test | COMPILE | 0.165899 | 0.430133 | 0.497154 | — | — | — |
| as_sequence.test | COMPILE | 0.185173 | 0.455854 | 0.547161 | — | — | — |
| assert.test | COMPILE | 0.041593 | 0.086762 | 0.093497 | — | — | — |
| at.test | COMPILE | 0.182653 | 0.446326 | 0.538330 | — | — | — |
| back.test | COMPILE | 0.174143 | 0.430860 | 0.519763 | — | — | — |
| bind.test | COMPILE | 0.170080 | 0.411132 | 0.499899 | — | — | — |
| bitwise.test | COMPILE | 0.172034 | 0.419677 | 0.518352 | — | — | — |
| bool.test | RUN | 0.154670 | 0.375074 | 0.456533 | 0.001413 | 0.001609 | 0.001606 |
| comparison.test | COMPILE | 0.168716 | 0.410376 | 0.503859 | — | — | — |
| contains.test | COMPILE | 0.202667 | 0.514342 | 0.598402 | — | — | — |
| copy.test | COMPILE | 0.239624 | 0.618886 | 0.752325 | — | — | — |
| copy_if.test | COMPILE | 0.216823 | 0.532090 | 0.661320 | — | — | — |
| count.test | COMPILE | 0.208933 | 0.509516 | 0.620192 | — | — | — |
| count_if.test | COMPILE | 0.214604 | 0.528172 | 0.647208 | — | — | — |
| deque.test | COMPILE | 0.205291 | 0.507557 | 0.615337 | — | — | — |
| distance.test | COMPILE | 0.191828 | 0.460808 | 0.572905 | — | — | — |
| empty.test | COMPILE | 0.169711 | 0.414777 | 0.495713 | — | — | — |
| equal.test | COMPILE | 0.194772 | 0.489107 | 0.590016 | — | — | — |
| erase.test | COMPILE | 0.222477 | 0.559725 | 0.681371 | — | — | — |
| erase_range.test | COMPILE | 0.212678 | 0.534394 | 0.646759 | — | — | — |
| eval_if.test | COMPILE | 0.159877 | 0.383206 | 0.464071 | — | — | — |
| filter_view.test | COMPILE | 0.212437 | 0.536371 | 0.641519 | — | — | — |
| find.test | COMPILE | 0.209103 | 0.503481 | 0.622440 | — | — | — |
| find_if.test | COMPILE | 0.212672 | 0.525984 | 0.637357 | — | — | — |
| fold.test | COMPILE | 0.222973 | 0.544256 | 0.679788 | — | — | — |
| for_each.test | RUN | 0.322191 | 0.800787 | 1.037335 | 0.001447 | 0.001532 | 0.001603 |
| front.test | COMPILE | 0.175087 | 0.425311 | 0.521199 | — | — | — |
| get_tag_def.test | COMPILE | 0.154928 | 0.372730 | 0.459805 | — | — | — |
| has_xxx.test | COMPILE | 0.171672 | 0.410344 | 0.517071 | — | — | — |
| identity.test | COMPILE | 0.174318 | 0.418224 | 0.506270 | — | — | — |
| if.test | COMPILE | 0.157539 | 0.377684 | 0.458845 | — | — | — |
| index_of.test | COMPILE | 0.198560 | 0.493335 | 0.587462 | — | — | — |
| inherit.test | COMPILE | 0.165693 | 0.395371 | 0.465253 | — | — | — |
| insert.test | COMPILE | 0.226881 | 0.568717 | 0.701531 | — | — | — |
| insert_range.test | COMPILE | 0.308849 | 0.780648 | 1.001998 | — | — | — |
| int.test | RUN | 0.163749 | 0.420668 | 0.503424 | 0.001678 | 0.001666 | 0.001418 |
| char.test | RUN | 0.164953 | 0.425046 | 0.502893 | 0.001695 | 0.001528 | 0.001587 |
| char_unsigned.test | RUN | 0.164484 | 0.419208 | 0.501699 | 0.001405 | 0.001665 | 0.001594 |
| integral_c.test | RUN | 0.180115 | 0.544637 | 0.610593 | 0.001593 | 0.001624 | 0.001571 |
| integral_c_unsigned.test | RUN | 0.182631 | 0.535403 | 0.616424 | 0.001457 | 0.001534 | 0.001526 |
| is_placeholder.test | COMPILE | 0.156748 | 0.384413 | 0.465767 | — | — | — |
| is_sequence.test | COMPILE | 0.184263 | 0.457833 | 0.551593 | — | — | — |
| iterator_tags.test | COMPILE | 0.160314 | 0.385883 | 0.469779 | — | — | — |
| joint_view.test | COMPILE | 0.211025 | 0.518976 | 0.634941 | — | — | — |
| lambda.test | COMPILE | 0.194389 | 0.471930 | 0.586833 | — | — | — |
| lambda_args.test | COMPILE | 0.186772 | 0.450849 | 0.588937 | — | — | — |
| list.test | COMPILE | 0.189325 | 0.477923 | 0.580769 | — | — | — |
| list_c.test | COMPILE | 0.192619 | 0.470725 | 0.593893 | — | — | — |
| logical.test | COMPILE | 0.159152 | 0.376087 | 0.464320 | — | — | — |
| lower_bound.test | COMPILE | 0.198996 | 0.490665 | 0.592872 | — | — | — |
| map.test | COMPILE | 0.232009 | 0.601955 | 0.729582 | — | — | — |
| max_element.test | COMPILE | 0.191763 | 0.441202 | 0.565711 | — | — | — |
| min_max.test | COMPILE | 0.164536 | 0.384381 | 0.480224 | — | — | — |
| multiset.test | COMPILE | 0.202923 | 0.520281 | 0.616812 | — | — | — |
| next.test | COMPILE | 0.156648 | 0.380461 | 0.458880 | — | — | — |
| no_has_xxx.test | COMPILE | 0.169395 | 0.398592 | 0.509081 | — | — | — |
| numeric_ops.test | COMPILE | 0.177023 | 0.458121 | 0.549660 | — | — | — |
| pair_view.test | COMPILE | 0.219023 | 0.515102 | 0.627301 | — | — | — |
| partition.test | COMPILE | 0.226648 | 0.571003 | 0.691014 | — | — | — |
| pop_front.test | COMPILE | 0.191874 | 0.455530 | 0.556767 | — | — | — |
| push_back.test | COMPILE | 0.161498 | 0.386624 | 0.475860 | — | — | — |
| push_front.test | COMPILE | 0.188488 | 0.468677 | 0.570091 | — | — | — |
| quote.test | COMPILE | 0.159076 | 0.375921 | 0.466073 | — | — | — |
| range_c.test | COMPILE | 0.196392 | 0.494998 | 0.595640 | — | — | — |
| remove.test | COMPILE | 0.211037 | 0.518958 | 0.623571 | — | — | — |
| remove_if.test | COMPILE | 0.213593 | 0.539297 | 0.654123 | — | — | — |
| replace.test | COMPILE | 0.230167 | 0.576197 | 0.702120 | — | — | — |
| replace_if.test | COMPILE | 0.233271 | 0.597372 | 0.696451 | — | — | — |
| reverse.test | COMPILE | 0.217156 | 0.555243 | 0.658856 | — | — | — |
| same_as.test | COMPILE | 0.168745 | 0.413565 | 0.496036 | — | — | — |
| set.test | COMPILE | 0.291854 | 0.769931 | 1.010415 | — | — | — |
| set_c.test | COMPILE | 0.213299 | 0.527792 | 0.660251 | — | — | — |
| single_view.test | COMPILE | 0.198390 | 0.490355 | 0.589656 | — | — | — |
| size.test | COMPILE | 0.184926 | 0.463746 | 0.554987 | — | — | — |
| size_t.test | RUN | 0.166451 | 0.420754 | 0.517580 | 0.001417 | 0.001732 | 0.001536 |
| sizeof.test | COMPILE | 0.152988 | 0.368864 | 0.465191 | — | — | — |
| sort.test | COMPILE | 0.246777 | 0.604539 | 0.738481 | — | — | — |
| stable_partition.test | COMPILE | 0.227823 | 0.581580 | 0.695080 | — | — | — |
| transform.test | COMPILE | 0.242337 | 0.614762 | 0.751662 | — | — | — |
| transform_view.test | COMPILE | 0.199842 | 0.494002 | 0.599693 | — | — | — |
| unique.test | COMPILE | 0.210718 | 0.518203 | 0.633225 | — | — | — |
| unpack_args.test | COMPILE | 0.195269 | 0.487846 | 0.586690 | — | — | — |
| upper_bound.test | COMPILE | 0.198517 | 0.489682 | 0.588513 | — | — | — |
| vector.test | COMPILE | 0.227396 | 0.600110 | 0.703149 | — | — | — |
| vector_c.test | COMPILE | 0.201546 | 0.481506 | 0.606253 | — | — | — |
| zip_view.test | COMPILE | 0.283616 | 0.731900 | 0.817605 | — | — | — |
| string.test | RUN | 0.400773 | 1.309949 | 1.235740 | 0.001407 | 0.001229 | 0.001401 |
| issue_69.test | RUN | 0.018931 | 0.054562 | 0.053674 | 0.000535 | 0.000672 | 0.001587 |
| issue_84.test | RUN | 0.036911 | 0.109613 | 0.106312 | 0.000533 | 0.000505 | 0.001136 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.992×, 0.974× | 1.028× |
| clang | 1.089× | 1.089×, 1.089× | 0.974× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000977s | 0.000973s | 0.000970s | byte equality observed |
| char.test | 10 | 0.000989s | 0.000965s | 0.000985s | byte equality observed |
| char_unsigned.test | 10 | 0.000987s | 0.000979s | 0.000991s | byte equality observed |
| for_each.test | 10 | 0.000982s | 0.001002s | 0.000956s | byte equality observed |
| int.test | 10 | 0.000970s | 0.000954s | 0.000994s | byte equality observed |
| integral_c.test | 10 | 0.001003s | 0.000971s | 0.000971s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000996s | 0.000966s | 0.000946s | byte equality observed |
| issue_69.test | 10 | 0.000440s | 0.000423s | 0.000947s | byte equality observed |
| issue_84.test | 10 | 0.000437s | 0.000437s | 0.000941s | byte equality observed |
| size_t.test | 10 | 0.000995s | 0.000957s | 0.000964s | byte equality observed |
| string.test | 10 | 0.001005s | 0.000940s | 0.000946s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
