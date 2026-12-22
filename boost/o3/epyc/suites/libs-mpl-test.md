# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.343719 | 1.003123 | 1.032054 | — | — | — |
| largest_int.test | COMPILE | 0.130594 | 0.275441 | 0.346630 | — | — | — |
| msvc_is_class.test | COMPILE | 0.015967 | 0.037898 | 0.043083 | — | — | — |
| template_arity.test | COMPILE | 0.129091 | 0.276129 | 0.340108 | — | — | — |
| is_seq.test | COMPILE | 0.004727 | 0.013686 | 0.025859 | — | — | — |
| token_equal.test | COMPILE | 0.004567 | 0.013327 | 0.026309 | — | — | — |
| advance.test | COMPILE | 0.141070 | 0.313769 | 0.415561 | — | — | — |
| always.test | COMPILE | 0.145509 | 0.307949 | 0.428285 | — | — | — |
| apply.test | COMPILE | 0.151586 | 0.342746 | 0.427390 | — | — | — |
| apply_wrap.test | COMPILE | 0.132062 | 0.291783 | 0.386602 | — | — | — |
| arithmetic.test | COMPILE | 0.141370 | 0.318566 | 0.413483 | — | — | — |
| as_sequence.test | COMPILE | 0.153536 | 0.353352 | 0.426548 | — | — | — |
| assert.test | COMPILE | 0.036812 | 0.068768 | 0.085516 | — | — | — |
| at.test | COMPILE | 0.151931 | 0.347642 | 0.441639 | — | — | — |
| back.test | COMPILE | 0.144557 | 0.329126 | 0.425671 | — | — | — |
| bind.test | COMPILE | 0.142805 | 0.324180 | 0.420803 | — | — | — |
| bitwise.test | COMPILE | 0.143609 | 0.325722 | 0.415335 | — | — | — |
| bool.test | RUN | 0.130346 | 0.291246 | 0.369461 | 0.001500 | 0.001543 | 0.001580 |
| comparison.test | COMPILE | 0.138911 | 0.328824 | 0.409194 | — | — | — |
| contains.test | COMPILE | 0.166433 | 0.390499 | 0.499229 | — | — | — |
| copy.test | COMPILE | 0.201423 | 0.449323 | 0.581261 | — | — | — |
| copy_if.test | COMPILE | 0.175475 | 0.419517 | 0.534438 | — | — | — |
| count.test | COMPILE | 0.171938 | 0.391756 | 0.509211 | — | — | — |
| count_if.test | COMPILE | 0.179906 | 0.403583 | 0.531762 | — | — | — |
| deque.test | COMPILE | 0.169729 | 0.400380 | 0.506843 | — | — | — |
| distance.test | COMPILE | 0.158203 | 0.360588 | 0.461542 | — | — | — |
| empty.test | COMPILE | 0.140126 | 0.323060 | 0.398144 | — | — | — |
| equal.test | COMPILE | 0.162651 | 0.372948 | 0.476008 | — | — | — |
| erase.test | COMPILE | 0.183866 | 0.435367 | 0.563689 | — | — | — |
| erase_range.test | COMPILE | 0.175221 | 0.418041 | 0.521087 | — | — | — |
| eval_if.test | COMPILE | 0.130251 | 0.295522 | 0.387381 | — | — | — |
| filter_view.test | COMPILE | 0.175268 | 0.411275 | 0.523517 | — | — | — |
| find.test | COMPILE | 0.171555 | 0.403523 | 0.501002 | — | — | — |
| find_if.test | COMPILE | 0.174852 | 0.397675 | 0.529329 | — | — | — |
| fold.test | COMPILE | 0.183649 | 0.424453 | 0.554073 | — | — | — |
| for_each.test | RUN | 0.268191 | 0.603211 | 0.875490 | 0.001534 | 0.001816 | 0.001671 |
| front.test | COMPILE | 0.146113 | 0.340253 | 0.427117 | — | — | — |
| get_tag_def.test | COMPILE | 0.134488 | 0.280684 | 0.379860 | — | — | — |
| has_xxx.test | COMPILE | 0.140769 | 0.309003 | 0.441544 | — | — | — |
| identity.test | COMPILE | 0.148113 | 0.325201 | 0.426581 | — | — | — |
| if.test | COMPILE | 0.127159 | 0.283647 | 0.391962 | — | — | — |
| index_of.test | COMPILE | 0.163878 | 0.380854 | 0.474397 | — | — | — |
| inherit.test | COMPILE | 0.135512 | 0.302020 | 0.382182 | — | — | — |
| insert.test | COMPILE | 0.189862 | 0.428349 | 0.586485 | — | — | — |
| insert_range.test | COMPILE | 0.251384 | 0.589910 | 0.846459 | — | — | — |
| int.test | RUN | 0.139508 | 0.330436 | 0.418016 | 0.001570 | 0.001596 | 0.001731 |
| char.test | RUN | 0.136626 | 0.309390 | 0.437040 | 0.001491 | 0.001763 | 0.001660 |
| char_unsigned.test | RUN | 0.138602 | 0.279634 | 0.403454 | 0.001585 | 0.001817 | 0.001768 |
| integral_c.test | RUN | 0.152944 | 0.366595 | 0.516711 | 0.001601 | 0.001613 | 0.001304 |
| integral_c_unsigned.test | RUN | 0.150761 | 0.397479 | 0.487850 | 0.001547 | 0.001513 | 0.001619 |
| is_placeholder.test | COMPILE | 0.129307 | 0.267961 | 0.400717 | — | — | — |
| is_sequence.test | COMPILE | 0.157662 | 0.266607 | 0.462218 | — | — | — |
| iterator_tags.test | COMPILE | 0.136792 | 0.296812 | 0.396001 | — | — | — |
| joint_view.test | COMPILE | 0.175002 | 0.394025 | 0.539926 | — | — | — |
| lambda.test | COMPILE | 0.165066 | 0.371683 | 0.467401 | — | — | — |
| lambda_args.test | COMPILE | 0.155097 | 0.347387 | 0.504402 | — | — | — |
| list.test | COMPILE | 0.162752 | 0.368204 | 0.477556 | — | — | — |
| list_c.test | COMPILE | 0.158543 | 0.373159 | 0.469243 | — | — | — |
| logical.test | COMPILE | 0.133102 | 0.289736 | 0.398135 | — | — | — |
| lower_bound.test | COMPILE | 0.167913 | 0.380066 | 0.499835 | — | — | — |
| map.test | COMPILE | 0.198248 | 0.453298 | 0.610967 | — | — | — |
| max_element.test | COMPILE | 0.156394 | 0.358506 | 0.478822 | — | — | — |
| min_max.test | COMPILE | 0.140223 | 0.312681 | 0.389728 | — | — | — |
| multiset.test | COMPILE | 0.168468 | 0.408478 | 0.516412 | — | — | — |
| next.test | COMPILE | 0.130159 | 0.289023 | 0.373169 | — | — | — |
| no_has_xxx.test | COMPILE | 0.140240 | 0.303474 | 0.420358 | — | — | — |
| numeric_ops.test | COMPILE | 0.155224 | 0.359785 | 0.465786 | — | — | — |
| pair_view.test | COMPILE | 0.175677 | 0.399013 | 0.512911 | — | — | — |
| partition.test | COMPILE | 0.189957 | 0.435656 | 0.573870 | — | — | — |
| pop_front.test | COMPILE | 0.155607 | 0.360036 | 0.468574 | — | — | — |
| push_back.test | COMPILE | 0.138025 | 0.301813 | 0.408768 | — | — | — |
| push_front.test | COMPILE | 0.158184 | 0.361509 | 0.459483 | — | — | — |
| quote.test | COMPILE | 0.132367 | 0.294236 | 0.386462 | — | — | — |
| range_c.test | COMPILE | 0.164422 | 0.391325 | 0.495313 | — | — | — |
| remove.test | COMPILE | 0.173612 | 0.402646 | 0.504047 | — | — | — |
| remove_if.test | COMPILE | 0.179383 | 0.406707 | 0.533670 | — | — | — |
| replace.test | COMPILE | 0.192410 | 0.442671 | 0.568564 | — | — | — |
| replace_if.test | COMPILE | 0.187512 | 0.483170 | 0.579654 | — | — | — |
| reverse.test | COMPILE | 0.182210 | 0.451699 | 0.548462 | — | — | — |
| same_as.test | COMPILE | 0.144555 | 0.329207 | 0.420281 | — | — | — |
| set.test | COMPILE | 0.243306 | 0.614393 | 0.821463 | — | — | — |
| set_c.test | COMPILE | 0.181888 | 0.408649 | 0.561352 | — | — | — |
| single_view.test | COMPILE | 0.158706 | 0.378305 | 0.478510 | — | — | — |
| size.test | COMPILE | 0.155778 | 0.354332 | 0.459955 | — | — | — |
| size_t.test | RUN | 0.138598 | 0.308551 | 0.412968 | 0.001609 | 0.001779 | 0.001720 |
| sizeof.test | COMPILE | 0.129504 | 0.278923 | 0.367498 | — | — | — |
| sort.test | COMPILE | 0.205354 | 0.468358 | 0.609489 | — | — | — |
| stable_partition.test | COMPILE | 0.196161 | 0.442274 | 0.557451 | — | — | — |
| transform.test | COMPILE | 0.203069 | 0.471743 | 0.626707 | — | — | — |
| transform_view.test | COMPILE | 0.170613 | 0.374536 | 0.490190 | — | — | — |
| unique.test | COMPILE | 0.176915 | 0.406038 | 0.515190 | — | — | — |
| unpack_args.test | COMPILE | 0.164457 | 0.376184 | 0.485281 | — | — | — |
| upper_bound.test | COMPILE | 0.169239 | 0.369221 | 0.472640 | — | — | — |
| vector.test | COMPILE | 0.190430 | 0.441695 | 0.589870 | — | — | — |
| vector_c.test | COMPILE | 0.169989 | 0.378540 | 0.512355 | — | — | — |
| zip_view.test | COMPILE | 0.233894 | 0.563036 | 0.736367 | — | — | — |
| string.test | RUN | 0.350428 | 1.098548 | 1.022927 | 0.001344 | 0.001245 | 0.001208 |
| issue_69.test | RUN | 0.016888 | 0.047457 | 0.045775 | 0.000625 | 0.000678 | 0.001330 |
| issue_84.test | RUN | 0.034394 | 0.085814 | 0.085253 | 0.000615 | 0.000545 | 0.001274 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.003×, 1.000× | 0.997× |
| clang | 1.099× | 1.098×, 1.100× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000995s | 0.000962s | 0.000975s | byte equality observed |
| char.test | 10 | 0.000989s | 0.000968s | 0.000969s | byte equality observed |
| char_unsigned.test | 10 | 0.000988s | 0.000992s | 0.001004s | byte equality observed |
| for_each.test | 10 | 0.000999s | 0.001001s | 0.001000s | byte equality observed |
| int.test | 10 | 0.000974s | 0.000996s | 0.000994s | byte equality observed |
| integral_c.test | 10 | 0.000970s | 0.000980s | 0.000996s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000976s | 0.001018s | 0.000970s | byte equality observed |
| issue_69.test | 10 | 0.000471s | 0.000457s | 0.000954s | byte equality observed |
| issue_84.test | 10 | 0.000465s | 0.000462s | 0.000929s | byte equality observed |
| size_t.test | 10 | 0.000977s | 0.000990s | 0.000958s | byte equality observed |
| string.test | 10 | 0.000972s | 0.000996s | 0.000955s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
