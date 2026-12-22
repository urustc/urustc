# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.355106 | 0.999130 | 1.051585 | — | — | — |
| largest_int.test | COMPILE | 0.133467 | 0.296690 | 0.363499 | — | — | — |
| msvc_is_class.test | COMPILE | 0.016451 | 0.038835 | 0.042213 | — | — | — |
| template_arity.test | COMPILE | 0.131788 | 0.297526 | 0.349375 | — | — | — |
| is_seq.test | COMPILE | 0.004907 | 0.014583 | 0.028686 | — | — | — |
| token_equal.test | COMPILE | 0.004970 | 0.014457 | 0.028824 | — | — | — |
| advance.test | COMPILE | 0.145578 | 0.326174 | 0.432398 | — | — | — |
| always.test | COMPILE | 0.147913 | 0.325336 | 0.442618 | — | — | — |
| apply.test | COMPILE | 0.158257 | 0.354519 | 0.448795 | — | — | — |
| apply_wrap.test | COMPILE | 0.135916 | 0.293636 | 0.399110 | — | — | — |
| arithmetic.test | COMPILE | 0.145768 | 0.341175 | 0.409528 | — | — | — |
| as_sequence.test | COMPILE | 0.155480 | 0.360896 | 0.469555 | — | — | — |
| assert.test | COMPILE | 0.037285 | 0.075572 | 0.087398 | — | — | — |
| at.test | COMPILE | 0.155142 | 0.364819 | 0.463314 | — | — | — |
| back.test | COMPILE | 0.147811 | 0.353944 | 0.436148 | — | — | — |
| bind.test | COMPILE | 0.144627 | 0.332552 | 0.430766 | — | — | — |
| bitwise.test | COMPILE | 0.146391 | 0.338474 | 0.442669 | — | — | — |
| bool.test | RUN | 0.132404 | 0.299854 | 0.386459 | 0.001542 | 0.001696 | 0.001601 |
| comparison.test | COMPILE | 0.142302 | 0.336002 | 0.432292 | — | — | — |
| contains.test | COMPILE | 0.171481 | 0.408641 | 0.505817 | — | — | — |
| copy.test | COMPILE | 0.210081 | 0.471735 | 0.611154 | — | — | — |
| copy_if.test | COMPILE | 0.179185 | 0.438166 | 0.546134 | — | — | — |
| count.test | COMPILE | 0.173871 | 0.409038 | 0.536467 | — | — | — |
| count_if.test | COMPILE | 0.182823 | 0.418388 | 0.563612 | — | — | — |
| deque.test | COMPILE | 0.174384 | 0.421147 | 0.518270 | — | — | — |
| distance.test | COMPILE | 0.161696 | 0.364754 | 0.477407 | — | — | — |
| empty.test | COMPILE | 0.140879 | 0.334303 | 0.424496 | — | — | — |
| equal.test | COMPILE | 0.165850 | 0.394640 | 0.501628 | — | — | — |
| erase.test | COMPILE | 0.189200 | 0.454107 | 0.576352 | — | — | — |
| erase_range.test | COMPILE | 0.179544 | 0.433071 | 0.544756 | — | — | — |
| eval_if.test | COMPILE | 0.136813 | 0.309045 | 0.387103 | — | — | — |
| filter_view.test | COMPILE | 0.180856 | 0.416492 | 0.538575 | — | — | — |
| find.test | COMPILE | 0.176717 | 0.407641 | 0.514551 | — | — | — |
| find_if.test | COMPILE | 0.181224 | 0.412068 | 0.535509 | — | — | — |
| fold.test | COMPILE | 0.188638 | 0.440125 | 0.573784 | — | — | — |
| for_each.test | RUN | 0.279071 | 0.627922 | 0.882768 | 0.001704 | 0.001655 | 0.001860 |
| front.test | COMPILE | 0.148127 | 0.348992 | 0.438508 | — | — | — |
| get_tag_def.test | COMPILE | 0.137203 | 0.293477 | 0.410559 | — | — | — |
| has_xxx.test | COMPILE | 0.150913 | 0.324434 | 0.434668 | — | — | — |
| identity.test | COMPILE | 0.151366 | 0.329271 | 0.430222 | — | — | — |
| if.test | COMPILE | 0.133833 | 0.293987 | 0.363699 | — | — | — |
| index_of.test | COMPILE | 0.166584 | 0.384998 | 0.485891 | — | — | — |
| inherit.test | COMPILE | 0.139004 | 0.294297 | 0.395975 | — | — | — |
| insert.test | COMPILE | 0.193815 | 0.451882 | 0.606722 | — | — | — |
| insert_range.test | COMPILE | 0.264964 | 0.620310 | 0.870262 | — | — | — |
| int.test | RUN | 0.141507 | 0.334164 | 0.426377 | 0.001699 | 0.001512 | 0.001644 |
| char.test | RUN | 0.142145 | 0.347108 | 0.442941 | 0.001777 | 0.001766 | 0.001748 |
| char_unsigned.test | RUN | 0.138498 | 0.333371 | 0.411075 | 0.001648 | 0.001718 | 0.001862 |
| integral_c.test | RUN | 0.155831 | 0.430796 | 0.537945 | 0.001816 | 0.001868 | 0.001914 |
| integral_c_unsigned.test | RUN | 0.155620 | 0.433566 | 0.509296 | 0.001556 | 0.001659 | 0.001867 |
| is_placeholder.test | COMPILE | 0.137332 | 0.292371 | 0.392005 | — | — | — |
| is_sequence.test | COMPILE | 0.164716 | 0.368962 | 0.443500 | — | — | — |
| iterator_tags.test | COMPILE | 0.138880 | 0.303797 | 0.374439 | — | — | — |
| joint_view.test | COMPILE | 0.181930 | 0.411838 | 0.550249 | — | — | — |
| lambda.test | COMPILE | 0.169108 | 0.373478 | 0.518795 | — | — | — |
| lambda_args.test | COMPILE | 0.159913 | 0.361264 | 0.499224 | — | — | — |
| list.test | COMPILE | 0.165423 | 0.385015 | 0.497806 | — | — | — |
| list_c.test | COMPILE | 0.164629 | 0.370839 | 0.519717 | — | — | — |
| logical.test | COMPILE | 0.137534 | 0.298567 | 0.386929 | — | — | — |
| lower_bound.test | COMPILE | 0.174544 | 0.389911 | 0.516967 | — | — | — |
| map.test | COMPILE | 0.198628 | 0.481532 | 0.630573 | — | — | — |
| max_element.test | COMPILE | 0.164508 | 0.377778 | 0.482439 | — | — | — |
| min_max.test | COMPILE | 0.142324 | 0.309080 | 0.414560 | — | — | — |
| multiset.test | COMPILE | 0.175052 | 0.418222 | 0.523153 | — | — | — |
| next.test | COMPILE | 0.137926 | 0.303903 | 0.392228 | — | — | — |
| no_has_xxx.test | COMPILE | 0.148228 | 0.323871 | 0.434724 | — | — | — |
| numeric_ops.test | COMPILE | 0.156306 | 0.349863 | 0.462456 | — | — | — |
| pair_view.test | COMPILE | 0.184716 | 0.418937 | 0.535459 | — | — | — |
| partition.test | COMPILE | 0.194531 | 0.461511 | 0.586791 | — | — | — |
| pop_front.test | COMPILE | 0.161069 | 0.358474 | 0.474427 | — | — | — |
| push_back.test | COMPILE | 0.139572 | 0.314513 | 0.397950 | — | — | — |
| push_front.test | COMPILE | 0.163382 | 0.376465 | 0.476598 | — | — | — |
| quote.test | COMPILE | 0.138002 | 0.301319 | 0.381119 | — | — | — |
| range_c.test | COMPILE | 0.170465 | 0.393917 | 0.497315 | — | — | — |
| remove.test | COMPILE | 0.177814 | 0.417080 | 0.518764 | — | — | — |
| remove_if.test | COMPILE | 0.184379 | 0.425742 | 0.544544 | — | — | — |
| replace.test | COMPILE | 0.195994 | 0.458005 | 0.588092 | — | — | — |
| replace_if.test | COMPILE | 0.197872 | 0.468812 | 0.603462 | — | — | — |
| reverse.test | COMPILE | 0.192174 | 0.435343 | 0.558074 | — | — | — |
| same_as.test | COMPILE | 0.148966 | 0.327122 | 0.428634 | — | — | — |
| set.test | COMPILE | 0.253058 | 0.619683 | 0.863915 | — | — | — |
| set_c.test | COMPILE | 0.184342 | 0.429417 | 0.552895 | — | — | — |
| single_view.test | COMPILE | 0.171245 | 0.382174 | 0.514968 | — | — | — |
| size.test | COMPILE | 0.160797 | 0.363183 | 0.475813 | — | — | — |
| size_t.test | RUN | 0.145589 | 0.333068 | 0.446964 | 0.001552 | 0.001773 | 0.001796 |
| sizeof.test | COMPILE | 0.134997 | 0.288390 | 0.407147 | — | — | — |
| sort.test | COMPILE | 0.205785 | 0.503010 | 0.637641 | — | — | — |
| stable_partition.test | COMPILE | 0.196885 | 0.474451 | 0.602779 | — | — | — |
| transform.test | COMPILE | 0.205573 | 0.489290 | 0.639788 | — | — | — |
| transform_view.test | COMPILE | 0.167851 | 0.398766 | 0.526189 | — | — | — |
| unique.test | COMPILE | 0.179026 | 0.355437 | 0.540133 | — | — | — |
| unpack_args.test | COMPILE | 0.159672 | 0.384920 | 0.503168 | — | — | — |
| upper_bound.test | COMPILE | 0.168083 | 0.386588 | 0.505648 | — | — | — |
| vector.test | COMPILE | 0.191417 | 0.435307 | 0.609743 | — | — | — |
| vector_c.test | COMPILE | 0.171683 | 0.370917 | 0.512787 | — | — | — |
| zip_view.test | COMPILE | 0.238662 | 0.535963 | 0.746286 | — | — | — |
| string.test | RUN | 0.355393 | 1.130306 | 1.011934 | 0.001362 | 0.001338 | 0.001312 |
| issue_69.test | RUN | 0.018585 | 0.047226 | 0.052309 | 0.000794 | 0.000666 | 0.001728 |
| issue_84.test | RUN | 0.041571 | 0.090825 | 0.095629 | 0.000679 | 0.000664 | 0.001310 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.941× | 0.938×, 0.945× | 1.009× |
| clang | 1.124×† | 1.123×, 1.125× | 1.057× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001072s | 0.001033s | 0.001060s | byte equality observed |
| char.test | 10 | 0.001108s | 0.001002s | 0.001052s | byte equality observed |
| char_unsigned.test | 10 | 0.001093s | 0.001019s | 0.001061s | byte equality observed |
| for_each.test | 10 | 0.001128s | 0.001005s | 0.001083s | byte equality observed |
| int.test | 10 | 0.001153s | 0.001015s | 0.001064s | byte equality observed |
| integral_c.test | 10 | 0.001086s | 0.001017s | 0.001092s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001126s | 0.001046s | 0.001077s | byte equality observed |
| issue_69.test | 10 | 0.000502s | 0.000458s | 0.000992s | byte equality observed |
| issue_84.test | 10 | 0.000501s | 0.000479s | 0.001001s | byte equality observed |
| size_t.test | 10 | 0.001148s | 0.000998s | 0.001075s | byte equality observed |
| string.test | 10 | 0.001012s | 0.001002s | 0.001083s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
