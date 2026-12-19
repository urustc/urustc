# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.343564 | 0.996049 | 1.013787 | — | — | — |
| largest_int.test | COMPILE | 0.129135 | 0.281943 | 0.363481 | — | — | — |
| msvc_is_class.test | COMPILE | 0.015488 | 0.037161 | 0.041015 | — | — | — |
| template_arity.test | COMPILE | 0.128893 | 0.284071 | 0.354280 | — | — | — |
| is_seq.test | COMPILE | 0.004724 | 0.013099 | 0.026527 | — | — | — |
| token_equal.test | COMPILE | 0.004587 | 0.013494 | 0.026090 | — | — | — |
| advance.test | COMPILE | 0.139699 | 0.318037 | 0.415933 | — | — | — |
| always.test | COMPILE | 0.142863 | 0.330170 | 0.428067 | — | — | — |
| apply.test | COMPILE | 0.151042 | 0.323980 | 0.445348 | — | — | — |
| apply_wrap.test | COMPILE | 0.130866 | 0.293922 | 0.381775 | — | — | — |
| arithmetic.test | COMPILE | 0.140343 | 0.322750 | 0.433512 | — | — | — |
| as_sequence.test | COMPILE | 0.152252 | 0.360222 | 0.423187 | — | — | — |
| assert.test | COMPILE | 0.036260 | 0.067562 | 0.084956 | — | — | — |
| at.test | COMPILE | 0.151386 | 0.340326 | 0.446927 | — | — | — |
| back.test | COMPILE | 0.142599 | 0.334116 | 0.425167 | — | — | — |
| bind.test | COMPILE | 0.140720 | 0.319082 | 0.415807 | — | — | — |
| bitwise.test | COMPILE | 0.142197 | 0.325696 | 0.423243 | — | — | — |
| bool.test | RUN | 0.130170 | 0.288987 | 0.372268 | 0.001516 | 0.001600 | 0.001755 |
| comparison.test | COMPILE | 0.139811 | 0.329094 | 0.409608 | — | — | — |
| contains.test | COMPILE | 0.169602 | 0.381047 | 0.479509 | — | — | — |
| copy.test | COMPILE | 0.200388 | 0.457444 | 0.606733 | — | — | — |
| copy_if.test | COMPILE | 0.182820 | 0.413636 | 0.530875 | — | — | — |
| count.test | COMPILE | 0.177016 | 0.387593 | 0.517688 | — | — | — |
| count_if.test | COMPILE | 0.181908 | 0.401322 | 0.541222 | — | — | — |
| deque.test | COMPILE | 0.174300 | 0.398709 | 0.504354 | — | — | — |
| distance.test | COMPILE | 0.161251 | 0.361881 | 0.465108 | — | — | — |
| empty.test | COMPILE | 0.141894 | 0.321104 | 0.408343 | — | — | — |
| equal.test | COMPILE | 0.163788 | 0.366597 | 0.490269 | — | — | — |
| erase.test | COMPILE | 0.187859 | 0.437297 | 0.553000 | — | — | — |
| erase_range.test | COMPILE | 0.176214 | 0.413236 | 0.530901 | — | — | — |
| eval_if.test | COMPILE | 0.133495 | 0.295035 | 0.380416 | — | — | — |
| filter_view.test | COMPILE | 0.175734 | 0.402059 | 0.521681 | — | — | — |
| find.test | COMPILE | 0.172596 | 0.402743 | 0.505486 | — | — | — |
| find_if.test | COMPILE | 0.175216 | 0.400688 | 0.522354 | — | — | — |
| fold.test | COMPILE | 0.183262 | 0.422983 | 0.559769 | — | — | — |
| for_each.test | RUN | 0.263894 | 0.600330 | 0.858614 | 0.001719 | 0.001655 | 0.001790 |
| front.test | COMPILE | 0.146118 | 0.341307 | 0.422331 | — | — | — |
| get_tag_def.test | COMPILE | 0.130143 | 0.281674 | 0.396847 | — | — | — |
| has_xxx.test | COMPILE | 0.142443 | 0.317316 | 0.417919 | — | — | — |
| identity.test | COMPILE | 0.143962 | 0.324358 | 0.411288 | — | — | — |
| if.test | COMPILE | 0.128231 | 0.283925 | 0.375298 | — | — | — |
| index_of.test | COMPILE | 0.161506 | 0.375410 | 0.479103 | — | — | — |
| inherit.test | COMPILE | 0.135482 | 0.291398 | 0.388711 | — | — | — |
| insert.test | COMPILE | 0.188670 | 0.446831 | 0.580946 | — | — | — |
| insert_range.test | COMPILE | 0.255897 | 0.593827 | 0.847759 | — | — | — |
| int.test | RUN | 0.137635 | 0.330876 | 0.417570 | 0.001717 | 0.001666 | 0.001646 |
| char.test | RUN | 0.140253 | 0.326031 | 0.430187 | 0.001581 | 0.001551 | 0.001757 |
| char_unsigned.test | RUN | 0.135659 | 0.322547 | 0.400764 | 0.001524 | 0.001843 | 0.001694 |
| integral_c.test | RUN | 0.152851 | 0.412184 | 0.514949 | 0.001730 | 0.001823 | 0.001660 |
| integral_c_unsigned.test | RUN | 0.153269 | 0.416252 | 0.490776 | 0.001521 | 0.001817 | 0.001635 |
| is_placeholder.test | COMPILE | 0.127905 | 0.295459 | 0.395125 | — | — | — |
| is_sequence.test | COMPILE | 0.158560 | 0.356911 | 0.449450 | — | — | — |
| iterator_tags.test | COMPILE | 0.136723 | 0.299616 | 0.379042 | — | — | — |
| joint_view.test | COMPILE | 0.174552 | 0.395190 | 0.526071 | — | — | — |
| lambda.test | COMPILE | 0.162698 | 0.381380 | 0.473090 | — | — | — |
| lambda_args.test | COMPILE | 0.155855 | 0.360656 | 0.495510 | — | — | — |
| list.test | COMPILE | 0.159669 | 0.372277 | 0.480923 | — | — | — |
| list_c.test | COMPILE | 0.159910 | 0.358187 | 0.490478 | — | — | — |
| logical.test | COMPILE | 0.131907 | 0.285689 | 0.390215 | — | — | — |
| lower_bound.test | COMPILE | 0.168965 | 0.382972 | 0.500548 | — | — | — |
| map.test | COMPILE | 0.190744 | 0.467469 | 0.615099 | — | — | — |
| max_element.test | COMPILE | 0.157326 | 0.350744 | 0.481263 | — | — | — |
| min_max.test | COMPILE | 0.136901 | 0.315163 | 0.388283 | — | — | — |
| multiset.test | COMPILE | 0.171856 | 0.403915 | 0.513441 | — | — | — |
| next.test | COMPILE | 0.131891 | 0.285016 | 0.398075 | — | — | — |
| no_has_xxx.test | COMPILE | 0.139513 | 0.308819 | 0.431415 | — | — | — |
| numeric_ops.test | COMPILE | 0.153542 | 0.349651 | 0.442418 | — | — | — |
| pair_view.test | COMPILE | 0.180078 | 0.395533 | 0.524080 | — | — | — |
| partition.test | COMPILE | 0.188435 | 0.440000 | 0.577559 | — | — | — |
| pop_front.test | COMPILE | 0.156750 | 0.363195 | 0.461828 | — | — | — |
| push_back.test | COMPILE | 0.135489 | 0.313056 | 0.406499 | — | — | — |
| push_front.test | COMPILE | 0.157463 | 0.365389 | 0.467063 | — | — | — |
| quote.test | COMPILE | 0.132094 | 0.295759 | 0.378270 | — | — | — |
| range_c.test | COMPILE | 0.167390 | 0.377486 | 0.494212 | — | — | — |
| remove.test | COMPILE | 0.172261 | 0.403651 | 0.520861 | — | — | — |
| remove_if.test | COMPILE | 0.179045 | 0.407630 | 0.532457 | — | — | — |
| replace.test | COMPILE | 0.189175 | 0.449506 | 0.570620 | — | — | — |
| replace_if.test | COMPILE | 0.193904 | 0.466493 | 0.587364 | — | — | — |
| reverse.test | COMPILE | 0.182881 | 0.426326 | 0.552739 | — | — | — |
| same_as.test | COMPILE | 0.143780 | 0.312942 | 0.411166 | — | — | — |
| set.test | COMPILE | 0.239360 | 0.597707 | 0.818835 | — | — | — |
| set_c.test | COMPILE | 0.181574 | 0.420753 | 0.540119 | — | — | — |
| single_view.test | COMPILE | 0.163495 | 0.378746 | 0.503763 | — | — | — |
| size.test | COMPILE | 0.160377 | 0.355520 | 0.459630 | — | — | — |
| size_t.test | RUN | 0.138310 | 0.329764 | 0.413682 | 0.001534 | 0.001698 | 0.001789 |
| sizeof.test | COMPILE | 0.130096 | 0.279874 | 0.364269 | — | — | — |
| sort.test | COMPILE | 0.206015 | 0.474972 | 0.606118 | — | — | — |
| stable_partition.test | COMPILE | 0.198092 | 0.444321 | 0.562720 | — | — | — |
| transform.test | COMPILE | 0.198585 | 0.481967 | 0.619689 | — | — | — |
| transform_view.test | COMPILE | 0.166217 | 0.377998 | 0.498966 | — | — | — |
| unique.test | COMPILE | 0.172309 | 0.414162 | 0.519715 | — | — | — |
| unpack_args.test | COMPILE | 0.164254 | 0.377889 | 0.489266 | — | — | — |
| upper_bound.test | COMPILE | 0.166893 | 0.373785 | 0.490286 | — | — | — |
| vector.test | COMPILE | 0.189037 | 0.446685 | 0.583286 | — | — | — |
| vector_c.test | COMPILE | 0.168228 | 0.380236 | 0.514940 | — | — | — |
| zip_view.test | COMPILE | 0.231000 | 0.566966 | 0.723400 | — | — | — |
| string.test | RUN | 0.334244 | 1.127739 | 1.042093 | 0.001290 | 0.001294 | 0.001185 |
| issue_69.test | RUN | 0.017131 | 0.048221 | 0.047319 | 0.000654 | 0.000822 | 0.001493 |
| issue_84.test | RUN | 0.033328 | 0.085291 | 0.087025 | 0.000559 | 0.000551 | 0.001200 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.997×, 0.992× | 1.008× |
| clang | 1.100× | 1.091×, 1.108× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000985s | 0.000957s | 0.000990s | byte equality observed |
| char.test | 10 | 0.000972s | 0.000981s | 0.000973s | byte equality observed |
| char_unsigned.test | 10 | 0.000954s | 0.000983s | 0.000964s | byte equality observed |
| for_each.test | 10 | 0.000969s | 0.000963s | 0.000980s | byte equality observed |
| int.test | 10 | 0.000987s | 0.000966s | 0.000963s | byte equality observed |
| integral_c.test | 10 | 0.000969s | 0.000932s | 0.000976s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000974s | 0.000971s | 0.000954s | byte equality observed |
| issue_69.test | 10 | 0.000461s | 0.000467s | 0.000954s | byte equality observed |
| issue_84.test | 10 | 0.000471s | 0.000466s | 0.000973s | byte equality observed |
| size_t.test | 10 | 0.000991s | 0.000977s | 0.000969s | byte equality observed |
| string.test | 10 | 0.000990s | 0.000977s | 0.000975s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
