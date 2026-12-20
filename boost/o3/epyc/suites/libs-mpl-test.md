# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.349031 | 1.009735 | 1.022480 | — | — | — |
| largest_int.test | COMPILE | 0.131534 | 0.275158 | 0.374737 | — | — | — |
| msvc_is_class.test | COMPILE | 0.016356 | 0.036905 | 0.044288 | — | — | — |
| template_arity.test | COMPILE | 0.129706 | 0.273799 | 0.368122 | — | — | — |
| is_seq.test | COMPILE | 0.004837 | 0.013133 | 0.027813 | — | — | — |
| token_equal.test | COMPILE | 0.004950 | 0.013332 | 0.026293 | — | — | — |
| advance.test | COMPILE | 0.141283 | 0.307234 | 0.423427 | — | — | — |
| always.test | COMPILE | 0.142417 | 0.322235 | 0.433717 | — | — | — |
| apply.test | COMPILE | 0.156083 | 0.336774 | 0.439684 | — | — | — |
| apply_wrap.test | COMPILE | 0.134660 | 0.292318 | 0.386586 | — | — | — |
| arithmetic.test | COMPILE | 0.144978 | 0.326255 | 0.426661 | — | — | — |
| as_sequence.test | COMPILE | 0.153795 | 0.355488 | 0.422874 | — | — | — |
| assert.test | COMPILE | 0.038280 | 0.070201 | 0.086091 | — | — | — |
| at.test | COMPILE | 0.153069 | 0.350269 | 0.453361 | — | — | — |
| back.test | COMPILE | 0.145962 | 0.334229 | 0.430412 | — | — | — |
| bind.test | COMPILE | 0.142470 | 0.318465 | 0.415875 | — | — | — |
| bitwise.test | COMPILE | 0.141199 | 0.323980 | 0.434031 | — | — | — |
| bool.test | RUN | 0.132084 | 0.282944 | 0.376227 | 0.001525 | 0.001603 | 0.001834 |
| comparison.test | COMPILE | 0.141255 | 0.319521 | 0.415484 | — | — | — |
| contains.test | COMPILE | 0.168533 | 0.384900 | 0.503656 | — | — | — |
| copy.test | COMPILE | 0.200754 | 0.467993 | 0.589758 | — | — | — |
| copy_if.test | COMPILE | 0.181631 | 0.422965 | 0.548701 | — | — | — |
| count.test | COMPILE | 0.170060 | 0.391974 | 0.509139 | — | — | — |
| count_if.test | COMPILE | 0.182818 | 0.401550 | 0.543280 | — | — | — |
| deque.test | COMPILE | 0.175557 | 0.400627 | 0.512978 | — | — | — |
| distance.test | COMPILE | 0.163245 | 0.361391 | 0.468500 | — | — | — |
| empty.test | COMPILE | 0.143127 | 0.311774 | 0.409958 | — | — | — |
| equal.test | COMPILE | 0.166440 | 0.371829 | 0.484718 | — | — | — |
| erase.test | COMPILE | 0.190113 | 0.434859 | 0.573664 | — | — | — |
| erase_range.test | COMPILE | 0.180848 | 0.389869 | 0.534370 | — | — | — |
| eval_if.test | COMPILE | 0.132768 | 0.211123 | 0.398212 | — | — | — |
| filter_view.test | COMPILE | 0.179549 | 0.401430 | 0.536786 | — | — | — |
| find.test | COMPILE | 0.170873 | 0.398847 | 0.520673 | — | — | — |
| find_if.test | COMPILE | 0.185816 | 0.410272 | 0.540393 | — | — | — |
| fold.test | COMPILE | 0.187886 | 0.426196 | 0.563846 | — | — | — |
| for_each.test | RUN | 0.273300 | 0.612373 | 0.886921 | 0.001781 | 0.001514 | 0.001814 |
| front.test | COMPILE | 0.148494 | 0.316497 | 0.437300 | — | — | — |
| get_tag_def.test | COMPILE | 0.135341 | 0.291481 | 0.396758 | — | — | — |
| has_xxx.test | COMPILE | 0.144383 | 0.323917 | 0.444564 | — | — | — |
| identity.test | COMPILE | 0.148393 | 0.320334 | 0.463253 | — | — | — |
| if.test | COMPILE | 0.135812 | 0.285871 | 0.421035 | — | — | — |
| index_of.test | COMPILE | 0.169726 | 0.374863 | 0.512484 | — | — | — |
| inherit.test | COMPILE | 0.141498 | 0.295621 | 0.428929 | — | — | — |
| insert.test | COMPILE | 0.190038 | 0.445444 | 0.588409 | — | — | — |
| insert_range.test | COMPILE | 0.264913 | 0.593367 | 0.844484 | — | — | — |
| int.test | RUN | 0.139649 | 0.329313 | 0.418415 | 0.001642 | 0.001646 | 0.001400 |
| char.test | RUN | 0.140782 | 0.330787 | 0.422185 | 0.001612 | 0.001679 | 0.001692 |
| char_unsigned.test | RUN | 0.140221 | 0.328753 | 0.425446 | 0.001670 | 0.001803 | 0.001806 |
| integral_c.test | RUN | 0.157217 | 0.415651 | 0.498798 | 0.001601 | 0.001520 | 0.001786 |
| integral_c_unsigned.test | RUN | 0.160166 | 0.410160 | 0.520573 | 0.001569 | 0.001698 | 0.001621 |
| is_placeholder.test | COMPILE | 0.138626 | 0.292506 | 0.404494 | — | — | — |
| is_sequence.test | COMPILE | 0.160134 | 0.354355 | 0.440485 | — | — | — |
| iterator_tags.test | COMPILE | 0.136877 | 0.295950 | 0.386906 | — | — | — |
| joint_view.test | COMPILE | 0.178565 | 0.399969 | 0.537009 | — | — | — |
| lambda.test | COMPILE | 0.170643 | 0.376802 | 0.470861 | — | — | — |
| lambda_args.test | COMPILE | 0.163641 | 0.354115 | 0.496809 | — | — | — |
| list.test | COMPILE | 0.160841 | 0.376561 | 0.475854 | — | — | — |
| list_c.test | COMPILE | 0.163308 | 0.363552 | 0.483275 | — | — | — |
| logical.test | COMPILE | 0.135378 | 0.299876 | 0.385616 | — | — | — |
| lower_bound.test | COMPILE | 0.170602 | 0.384528 | 0.493786 | — | — | — |
| map.test | COMPILE | 0.195862 | 0.471211 | 0.613501 | — | — | — |
| max_element.test | COMPILE | 0.163948 | 0.367914 | 0.465519 | — | — | — |
| min_max.test | COMPILE | 0.140093 | 0.308869 | 0.414840 | — | — | — |
| multiset.test | COMPILE | 0.172860 | 0.402678 | 0.508542 | — | — | — |
| next.test | COMPILE | 0.134965 | 0.294107 | 0.396157 | — | — | — |
| no_has_xxx.test | COMPILE | 0.145320 | 0.315453 | 0.434707 | — | — | — |
| numeric_ops.test | COMPILE | 0.154942 | 0.364410 | 0.454362 | — | — | — |
| pair_view.test | COMPILE | 0.177965 | 0.403831 | 0.534116 | — | — | — |
| partition.test | COMPILE | 0.191934 | 0.444572 | 0.583432 | — | — | — |
| pop_front.test | COMPILE | 0.160231 | 0.369227 | 0.481488 | — | — | — |
| push_back.test | COMPILE | 0.136756 | 0.305646 | 0.401652 | — | — | — |
| push_front.test | COMPILE | 0.159482 | 0.361005 | 0.471576 | — | — | — |
| quote.test | COMPILE | 0.135616 | 0.288113 | 0.386886 | — | — | — |
| range_c.test | COMPILE | 0.168029 | 0.385821 | 0.500501 | — | — | — |
| remove.test | COMPILE | 0.173075 | 0.410021 | 0.519211 | — | — | — |
| remove_if.test | COMPILE | 0.184676 | 0.414150 | 0.544865 | — | — | — |
| replace.test | COMPILE | 0.191047 | 0.445483 | 0.582138 | — | — | — |
| replace_if.test | COMPILE | 0.199398 | 0.461645 | 0.591114 | — | — | — |
| reverse.test | COMPILE | 0.189915 | 0.436785 | 0.557413 | — | — | — |
| same_as.test | COMPILE | 0.149790 | 0.309754 | 0.415000 | — | — | — |
| set.test | COMPILE | 0.247483 | 0.601602 | 0.829392 | — | — | — |
| set_c.test | COMPILE | 0.184867 | 0.408022 | 0.564690 | — | — | — |
| single_view.test | COMPILE | 0.168288 | 0.387909 | 0.479913 | — | — | — |
| size.test | COMPILE | 0.162633 | 0.354155 | 0.461407 | — | — | — |
| size_t.test | RUN | 0.144110 | 0.327986 | 0.426844 | 0.001707 | 0.001720 | 0.001669 |
| sizeof.test | COMPILE | 0.133389 | 0.282757 | 0.369949 | — | — | — |
| sort.test | COMPILE | 0.206850 | 0.478091 | 0.623588 | — | — | — |
| stable_partition.test | COMPILE | 0.194166 | 0.450582 | 0.562197 | — | — | — |
| transform.test | COMPILE | 0.205821 | 0.482813 | 0.632514 | — | — | — |
| transform_view.test | COMPILE | 0.170738 | 0.389416 | 0.506211 | — | — | — |
| unique.test | COMPILE | 0.178009 | 0.398142 | 0.524498 | — | — | — |
| unpack_args.test | COMPILE | 0.165733 | 0.378803 | 0.492663 | — | — | — |
| upper_bound.test | COMPILE | 0.167623 | 0.377844 | 0.501714 | — | — | — |
| vector.test | COMPILE | 0.197976 | 0.452179 | 0.589860 | — | — | — |
| vector_c.test | COMPILE | 0.171447 | 0.342073 | 0.502301 | — | — | — |
| zip_view.test | COMPILE | 0.235408 | 0.554352 | 0.717794 | — | — | — |
| string.test | RUN | 0.345101 | 1.103819 | 1.009696 | 0.001362 | 0.001285 | 0.001293 |
| issue_69.test | RUN | 0.017466 | 0.049797 | 0.051607 | 0.000756 | 0.000743 | 0.001610 |
| issue_84.test | RUN | 0.041222 | 0.084596 | 0.096309 | 0.000622 | 0.000746 | 0.001278 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.025×† | 1.024×, 1.026× | 1.057× |
| clang | 1.060×† | 1.102×, 1.018× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000963s | 0.001004s | 0.000962s | byte equality observed |
| char.test | 10 | 0.000962s | 0.000988s | 0.000951s | byte equality observed |
| char_unsigned.test | 10 | 0.000980s | 0.000986s | 0.000957s | byte equality observed |
| for_each.test | 10 | 0.000980s | 0.001030s | 0.000984s | byte equality observed |
| int.test | 10 | 0.000994s | 0.000965s | 0.000974s | byte equality observed |
| integral_c.test | 10 | 0.000976s | 0.001018s | 0.000976s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001023s | 0.001010s | 0.000976s | byte equality observed |
| issue_69.test | 10 | 0.000471s | 0.000469s | 0.000965s | byte equality observed |
| issue_84.test | 10 | 0.000465s | 0.000479s | 0.000953s | byte equality observed |
| size_t.test | 10 | 0.001001s | 0.001037s | 0.000968s | byte equality observed |
| string.test | 10 | 0.000975s | 0.001026s | 0.000959s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
