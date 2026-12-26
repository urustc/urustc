# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.404926 | 1.236492 | 1.162816 | — | — | — |
| largest_int.test | COMPILE | 0.141955 | 0.335131 | 0.409353 | — | — | — |
| msvc_is_class.test | COMPILE | 0.017191 | 0.042037 | 0.045001 | — | — | — |
| template_arity.test | COMPILE | 0.145735 | 0.327034 | 0.404013 | — | — | — |
| is_seq.test | COMPILE | 0.005199 | 0.014713 | 0.027527 | — | — | — |
| token_equal.test | COMPILE | 0.004981 | 0.015565 | 0.027690 | — | — | — |
| advance.test | COMPILE | 0.157218 | 0.379718 | 0.437818 | — | — | — |
| always.test | COMPILE | 0.160169 | 0.388528 | 0.457880 | — | — | — |
| apply.test | COMPILE | 0.165980 | 0.394376 | 0.493799 | — | — | — |
| apply_wrap.test | COMPILE | 0.148989 | 0.338474 | 0.417371 | — | — | — |
| arithmetic.test | COMPILE | 0.160067 | 0.396183 | 0.464469 | — | — | — |
| as_sequence.test | COMPILE | 0.170769 | 0.428196 | 0.479921 | — | — | — |
| assert.test | COMPILE | 0.038901 | 0.077889 | 0.087929 | — | — | — |
| at.test | COMPILE | 0.169759 | 0.414472 | 0.489179 | — | — | — |
| back.test | COMPILE | 0.161782 | 0.395745 | 0.466703 | — | — | — |
| bind.test | COMPILE | 0.160368 | 0.381884 | 0.448112 | — | — | — |
| bitwise.test | COMPILE | 0.159507 | 0.381411 | 0.460143 | — | — | — |
| bool.test | RUN | 0.144896 | 0.348411 | 0.411718 | 0.001329 | 0.001716 | 0.001605 |
| comparison.test | COMPILE | 0.158011 | 0.389031 | 0.441338 | — | — | — |
| contains.test | COMPILE | 0.188356 | 0.464781 | 0.535123 | — | — | — |
| copy.test | COMPILE | 0.227303 | 0.560384 | 0.655436 | — | — | — |
| copy_if.test | COMPILE | 0.200332 | 0.496970 | 0.594886 | — | — | — |
| count.test | COMPILE | 0.191923 | 0.466257 | 0.560637 | — | — | — |
| count_if.test | COMPILE | 0.201688 | 0.483773 | 0.568756 | — | — | — |
| deque.test | COMPILE | 0.192523 | 0.479201 | 0.546068 | — | — | — |
| distance.test | COMPILE | 0.178971 | 0.434116 | 0.518479 | — | — | — |
| empty.test | COMPILE | 0.155392 | 0.379476 | 0.452363 | — | — | — |
| equal.test | COMPILE | 0.183398 | 0.446791 | 0.518067 | — | — | — |
| erase.test | COMPILE | 0.207899 | 0.525133 | 0.610775 | — | — | — |
| erase_range.test | COMPILE | 0.196131 | 0.496522 | 0.570541 | — | — | — |
| eval_if.test | COMPILE | 0.147326 | 0.351574 | 0.400606 | — | — | — |
| filter_view.test | COMPILE | 0.199006 | 0.496491 | 0.565837 | — | — | — |
| find.test | COMPILE | 0.192588 | 0.474242 | 0.547742 | — | — | — |
| find_if.test | COMPILE | 0.197958 | 0.491873 | 0.558542 | — | — | — |
| fold.test | COMPILE | 0.206018 | 0.505798 | 0.598810 | — | — | — |
| for_each.test | RUN | 0.304916 | 0.738101 | 0.931666 | 0.001558 | 0.001511 | 0.001661 |
| front.test | COMPILE | 0.164334 | 0.400160 | 0.464001 | — | — | — |
| get_tag_def.test | COMPILE | 0.147204 | 0.343602 | 0.414721 | — | — | — |
| has_xxx.test | COMPILE | 0.158562 | 0.373614 | 0.458691 | — | — | — |
| identity.test | COMPILE | 0.162795 | 0.393182 | 0.452675 | — | — | — |
| if.test | COMPILE | 0.146857 | 0.347755 | 0.405839 | — | — | — |
| index_of.test | COMPILE | 0.185277 | 0.447351 | 0.518013 | — | — | — |
| inherit.test | COMPILE | 0.153980 | 0.351409 | 0.422904 | — | — | — |
| insert.test | COMPILE | 0.213126 | 0.537145 | 0.626490 | — | — | — |
| insert_range.test | COMPILE | 0.283955 | 0.718381 | 0.888151 | — | — | — |
| int.test | RUN | 0.154761 | 0.392660 | 0.452590 | 0.001629 | 0.001482 | 0.001526 |
| char.test | RUN | 0.154537 | 0.383138 | 0.451598 | 0.001577 | 0.001797 | 0.001682 |
| char_unsigned.test | RUN | 0.158205 | 0.389450 | 0.447722 | 0.001754 | 0.001746 | 0.001724 |
| integral_c.test | RUN | 0.170696 | 0.492550 | 0.564270 | 0.001627 | 0.001470 | 0.001828 |
| integral_c_unsigned.test | RUN | 0.171111 | 0.497381 | 0.563350 | 0.001579 | 0.001480 | 0.001646 |
| is_placeholder.test | COMPILE | 0.147132 | 0.338369 | 0.397047 | — | — | — |
| is_sequence.test | COMPILE | 0.175576 | 0.426155 | 0.504359 | — | — | — |
| iterator_tags.test | COMPILE | 0.154224 | 0.368516 | 0.429989 | — | — | — |
| joint_view.test | COMPILE | 0.196397 | 0.476449 | 0.572028 | — | — | — |
| lambda.test | COMPILE | 0.182212 | 0.441395 | 0.534722 | — | — | — |
| lambda_args.test | COMPILE | 0.173093 | 0.421483 | 0.521962 | — | — | — |
| list.test | COMPILE | 0.179979 | 0.455336 | 0.521919 | — | — | — |
| list_c.test | COMPILE | 0.180863 | 0.436506 | 0.540374 | — | — | — |
| logical.test | COMPILE | 0.148071 | 0.351510 | 0.424550 | — | — | — |
| lower_bound.test | COMPILE | 0.188887 | 0.445618 | 0.521958 | — | — | — |
| map.test | COMPILE | 0.218786 | 0.568791 | 0.669140 | — | — | — |
| max_element.test | COMPILE | 0.176340 | 0.427378 | 0.511418 | — | — | — |
| min_max.test | COMPILE | 0.152115 | 0.376550 | 0.439843 | — | — | — |
| multiset.test | COMPILE | 0.188990 | 0.492923 | 0.557779 | — | — | — |
| next.test | COMPILE | 0.147769 | 0.346385 | 0.409652 | — | — | — |
| no_has_xxx.test | COMPILE | 0.157950 | 0.363635 | 0.461162 | — | — | — |
| numeric_ops.test | COMPILE | 0.173134 | 0.431530 | 0.501781 | — | — | — |
| pair_view.test | COMPILE | 0.194045 | 0.481801 | 0.555511 | — | — | — |
| partition.test | COMPILE | 0.213494 | 0.532544 | 0.625647 | — | — | — |
| pop_front.test | COMPILE | 0.176650 | 0.441101 | 0.508220 | — | — | — |
| push_back.test | COMPILE | 0.151324 | 0.362777 | 0.432572 | — | — | — |
| push_front.test | COMPILE | 0.176025 | 0.438050 | 0.502329 | — | — | — |
| quote.test | COMPILE | 0.147300 | 0.352583 | 0.412964 | — | — | — |
| range_c.test | COMPILE | 0.183236 | 0.460334 | 0.535216 | — | — | — |
| remove.test | COMPILE | 0.195415 | 0.484160 | 0.551524 | — | — | — |
| remove_if.test | COMPILE | 0.198137 | 0.505777 | 0.579158 | — | — | — |
| replace.test | COMPILE | 0.211183 | 0.553227 | 0.619003 | — | — | — |
| replace_if.test | COMPILE | 0.214866 | 0.551772 | 0.635739 | — | — | — |
| reverse.test | COMPILE | 0.203092 | 0.512167 | 0.594766 | — | — | — |
| same_as.test | COMPILE | 0.159238 | 0.371645 | 0.444094 | — | — | — |
| set.test | COMPILE | 0.266908 | 0.730963 | 0.879472 | — | — | — |
| set_c.test | COMPILE | 0.202451 | 0.492409 | 0.590649 | — | — | — |
| single_view.test | COMPILE | 0.182007 | 0.456415 | 0.537928 | — | — | — |
| size.test | COMPILE | 0.169612 | 0.428324 | 0.497645 | — | — | — |
| size_t.test | RUN | 0.153927 | 0.394489 | 0.455478 | 0.001583 | 0.001724 | 0.001729 |
| sizeof.test | COMPILE | 0.144996 | 0.346182 | 0.398602 | — | — | — |
| sort.test | COMPILE | 0.224079 | 0.569450 | 0.658742 | — | — | — |
| stable_partition.test | COMPILE | 0.218659 | 0.535412 | 0.618358 | — | — | — |
| transform.test | COMPILE | 0.221246 | 0.577664 | 0.677493 | — | — | — |
| transform_view.test | COMPILE | 0.184796 | 0.467463 | 0.535883 | — | — | — |
| unique.test | COMPILE | 0.192684 | 0.486221 | 0.553571 | — | — | — |
| unpack_args.test | COMPILE | 0.181685 | 0.447332 | 0.523227 | — | — | — |
| upper_bound.test | COMPILE | 0.185025 | 0.451062 | 0.515854 | — | — | — |
| vector.test | COMPILE | 0.209324 | 0.552917 | 0.638627 | — | — | — |
| vector_c.test | COMPILE | 0.187221 | 0.446462 | 0.554145 | — | — | — |
| zip_view.test | COMPILE | 0.258743 | 0.685421 | 0.790661 | — | — | — |
| string.test | RUN | 0.374659 | 1.282743 | 1.168085 | 0.001222 | 0.001229 | 0.001169 |
| issue_69.test | RUN | 0.018825 | 0.050801 | 0.050605 | 0.000744 | 0.000745 | 0.001448 |
| issue_84.test | RUN | 0.043224 | 0.103571 | 0.096011 | 0.000581 | 0.000754 | 0.001215 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 1.005×, 0.983× | 0.985× |
| clang | 1.090× | 1.066×, 1.113× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001049s | 0.001053s | 0.001031s | byte equality observed |
| char.test | 10 | 0.001072s | 0.001010s | 0.001036s | byte equality observed |
| char_unsigned.test | 10 | 0.001035s | 0.001062s | 0.001049s | byte equality observed |
| for_each.test | 10 | 0.001044s | 0.001021s | 0.001035s | byte equality observed |
| int.test | 10 | 0.001019s | 0.001009s | 0.001048s | byte equality observed |
| integral_c.test | 10 | 0.001023s | 0.001031s | 0.001025s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001047s | 0.001046s | 0.001045s | byte equality observed |
| issue_69.test | 10 | 0.000480s | 0.000474s | 0.000993s | byte equality observed |
| issue_84.test | 10 | 0.000477s | 0.000491s | 0.001009s | byte equality observed |
| size_t.test | 10 | 0.001050s | 0.001047s | 0.001025s | byte equality observed |
| string.test | 10 | 0.001071s | 0.001068s | 0.001061s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
