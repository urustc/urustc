# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.368071 | 1.148338 | 1.074984 | — | — | — |
| largest_int.test | COMPILE | 0.132662 | 0.321107 | 0.393562 | — | — | — |
| msvc_is_class.test | COMPILE | 0.015713 | 0.039699 | 0.043132 | — | — | — |
| template_arity.test | COMPILE | 0.130321 | 0.316977 | 0.382201 | — | — | — |
| is_seq.test | COMPILE | 0.004492 | 0.012941 | 0.025369 | — | — | — |
| token_equal.test | COMPILE | 0.004676 | 0.013795 | 0.026506 | — | — | — |
| advance.test | COMPILE | 0.148177 | 0.352065 | 0.422938 | — | — | — |
| always.test | COMPILE | 0.148883 | 0.365168 | 0.429954 | — | — | — |
| apply.test | COMPILE | 0.156324 | 0.367911 | 0.447331 | — | — | — |
| apply_wrap.test | COMPILE | 0.134410 | 0.318988 | 0.388238 | — | — | — |
| arithmetic.test | COMPILE | 0.144335 | 0.378441 | 0.417339 | — | — | — |
| as_sequence.test | COMPILE | 0.159407 | 0.404753 | 0.460642 | — | — | — |
| assert.test | COMPILE | 0.033959 | 0.077370 | 0.083641 | — | — | — |
| at.test | COMPILE | 0.155783 | 0.388925 | 0.450955 | — | — | — |
| back.test | COMPILE | 0.150088 | 0.375967 | 0.437679 | — | — | — |
| bind.test | COMPILE | 0.145944 | 0.354932 | 0.416933 | — | — | — |
| bitwise.test | COMPILE | 0.146156 | 0.360155 | 0.440222 | — | — | — |
| bool.test | RUN | 0.132454 | 0.325637 | 0.380910 | 0.001285 | 0.001519 | 0.001434 |
| comparison.test | COMPILE | 0.140367 | 0.364192 | 0.425797 | — | — | — |
| contains.test | COMPILE | 0.167953 | 0.453452 | 0.518875 | — | — | — |
| copy.test | COMPILE | 0.199106 | 0.539766 | 0.615157 | — | — | — |
| copy_if.test | COMPILE | 0.186228 | 0.468460 | 0.551266 | — | — | — |
| count.test | COMPILE | 0.177335 | 0.430146 | 0.516721 | — | — | — |
| count_if.test | COMPILE | 0.184751 | 0.461755 | 0.546764 | — | — | — |
| deque.test | COMPILE | 0.176669 | 0.450441 | 0.524890 | — | — | — |
| distance.test | COMPILE | 0.167913 | 0.411360 | 0.480263 | — | — | — |
| empty.test | COMPILE | 0.147863 | 0.356346 | 0.422355 | — | — | — |
| equal.test | COMPILE | 0.172172 | 0.431125 | 0.491976 | — | — | — |
| erase.test | COMPILE | 0.195919 | 0.501762 | 0.571200 | — | — | — |
| erase_range.test | COMPILE | 0.182979 | 0.462301 | 0.546856 | — | — | — |
| eval_if.test | COMPILE | 0.136708 | 0.331351 | 0.381416 | — | — | — |
| filter_view.test | COMPILE | 0.184095 | 0.448518 | 0.542039 | — | — | — |
| find.test | COMPILE | 0.175117 | 0.443381 | 0.528438 | — | — | — |
| find_if.test | COMPILE | 0.182484 | 0.453656 | 0.539392 | — | — | — |
| fold.test | COMPILE | 0.194794 | 0.477356 | 0.584484 | — | — | — |
| for_each.test | RUN | 0.284726 | 0.676956 | 0.875339 | 0.001384 | 0.001539 | 0.001474 |
| front.test | COMPILE | 0.157248 | 0.387306 | 0.448630 | — | — | — |
| get_tag_def.test | COMPILE | 0.137903 | 0.316167 | 0.381695 | — | — | — |
| has_xxx.test | COMPILE | 0.151934 | 0.344423 | 0.433968 | — | — | — |
| identity.test | COMPILE | 0.157981 | 0.363004 | 0.430046 | — | — | — |
| if.test | COMPILE | 0.136281 | 0.318521 | 0.382225 | — | — | — |
| index_of.test | COMPILE | 0.171407 | 0.427190 | 0.498481 | — | — | — |
| inherit.test | COMPILE | 0.140196 | 0.331802 | 0.391664 | — | — | — |
| insert.test | COMPILE | 0.199664 | 0.504999 | 0.602371 | — | — | — |
| insert_range.test | COMPILE | 0.263579 | 0.677182 | 0.854017 | — | — | — |
| int.test | RUN | 0.144594 | 0.361367 | 0.434259 | 0.001504 | 0.001557 | 0.001350 |
| char.test | RUN | 0.147137 | 0.355406 | 0.441018 | 0.001435 | 0.001336 | 0.001432 |
| char_unsigned.test | RUN | 0.146673 | 0.357104 | 0.422115 | 0.001441 | 0.001624 | 0.001476 |
| integral_c.test | RUN | 0.159277 | 0.471129 | 0.523596 | 0.001588 | 0.001624 | 0.001456 |
| integral_c_unsigned.test | RUN | 0.161451 | 0.462344 | 0.534470 | 0.001440 | 0.001382 | 0.001405 |
| is_placeholder.test | COMPILE | 0.140335 | 0.331123 | 0.397620 | — | — | — |
| is_sequence.test | COMPILE | 0.168614 | 0.403051 | 0.458304 | — | — | — |
| iterator_tags.test | COMPILE | 0.144279 | 0.336788 | 0.394187 | — | — | — |
| joint_view.test | COMPILE | 0.183995 | 0.450407 | 0.537261 | — | — | — |
| lambda.test | COMPILE | 0.172289 | 0.412728 | 0.496556 | — | — | — |
| lambda_args.test | COMPILE | 0.163690 | 0.388060 | 0.496771 | — | — | — |
| list.test | COMPILE | 0.170280 | 0.423644 | 0.488578 | — | — | — |
| list_c.test | COMPILE | 0.166539 | 0.424432 | 0.503653 | — | — | — |
| logical.test | COMPILE | 0.138066 | 0.334516 | 0.390248 | — | — | — |
| lower_bound.test | COMPILE | 0.174388 | 0.425199 | 0.508259 | — | — | — |
| map.test | COMPILE | 0.203207 | 0.536114 | 0.637130 | — | — | — |
| max_element.test | COMPILE | 0.161434 | 0.401754 | 0.477622 | — | — | — |
| min_max.test | COMPILE | 0.141189 | 0.348208 | 0.417111 | — | — | — |
| multiset.test | COMPILE | 0.174960 | 0.458614 | 0.532149 | — | — | — |
| next.test | COMPILE | 0.132578 | 0.340089 | 0.398670 | — | — | — |
| no_has_xxx.test | COMPILE | 0.140995 | 0.350880 | 0.438661 | — | — | — |
| numeric_ops.test | COMPILE | 0.158121 | 0.407572 | 0.463886 | — | — | — |
| pair_view.test | COMPILE | 0.183323 | 0.451441 | 0.535560 | — | — | — |
| partition.test | COMPILE | 0.196207 | 0.498339 | 0.593616 | — | — | — |
| pop_front.test | COMPILE | 0.165750 | 0.403099 | 0.484146 | — | — | — |
| push_back.test | COMPILE | 0.125689 | 0.340706 | 0.403975 | — | — | — |
| push_front.test | COMPILE | 0.160715 | 0.419343 | 0.501369 | — | — | — |
| quote.test | COMPILE | 0.135502 | 0.332030 | 0.407094 | — | — | — |
| range_c.test | COMPILE | 0.170858 | 0.432522 | 0.517685 | — | — | — |
| remove.test | COMPILE | 0.179267 | 0.461001 | 0.542513 | — | — | — |
| remove_if.test | COMPILE | 0.184912 | 0.478493 | 0.557174 | — | — | — |
| replace.test | COMPILE | 0.196337 | 0.524938 | 0.595245 | — | — | — |
| replace_if.test | COMPILE | 0.197860 | 0.514265 | 0.607194 | — | — | — |
| reverse.test | COMPILE | 0.181221 | 0.475939 | 0.568106 | — | — | — |
| same_as.test | COMPILE | 0.147567 | 0.349572 | 0.425055 | — | — | — |
| set.test | COMPILE | 0.248707 | 0.678066 | 0.840900 | — | — | — |
| set_c.test | COMPILE | 0.183437 | 0.461737 | 0.575502 | — | — | — |
| single_view.test | COMPILE | 0.168341 | 0.433722 | 0.502634 | — | — | — |
| size.test | COMPILE | 0.161340 | 0.398198 | 0.479498 | — | — | — |
| size_t.test | RUN | 0.145254 | 0.368298 | 0.451049 | 0.001418 | 0.001467 | 0.001406 |
| sizeof.test | COMPILE | 0.136591 | 0.312518 | 0.400621 | — | — | — |
| sort.test | COMPILE | 0.216869 | 0.539707 | 0.627125 | — | — | — |
| stable_partition.test | COMPILE | 0.202634 | 0.502078 | 0.595239 | — | — | — |
| transform.test | COMPILE | 0.214545 | 0.552403 | 0.643560 | — | — | — |
| transform_view.test | COMPILE | 0.178427 | 0.422480 | 0.512565 | — | — | — |
| unique.test | COMPILE | 0.181965 | 0.451792 | 0.532118 | — | — | — |
| unpack_args.test | COMPILE | 0.168865 | 0.416989 | 0.501251 | — | — | — |
| upper_bound.test | COMPILE | 0.171378 | 0.404238 | 0.508714 | — | — | — |
| vector.test | COMPILE | 0.196717 | 0.516906 | 0.605320 | — | — | — |
| vector_c.test | COMPILE | 0.167641 | 0.436873 | 0.516841 | — | — | — |
| zip_view.test | COMPILE | 0.235769 | 0.634936 | 0.727988 | — | — | — |
| string.test | RUN | 0.365581 | 1.243389 | 1.118120 | 0.001054 | 0.001028 | 0.001037 |
| issue_69.test | RUN | 0.016987 | 0.046886 | 0.048696 | 0.000620 | 0.000539 | 0.001417 |
| issue_84.test | RUN | 0.038506 | 0.083454 | 0.098888 | 0.000489 | 0.000477 | 0.001088 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012×† | 0.987×, 1.037× | 0.999× |
| clang | 1.120× | 1.119×, 1.120× | 0.986× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000979s | 0.000968s | 0.000993s | byte equality observed |
| char.test | 10 | 0.001005s | 0.001005s | 0.001012s | byte equality observed |
| char_unsigned.test | 10 | 0.000969s | 0.000995s | 0.001006s | byte equality observed |
| for_each.test | 10 | 0.000988s | 0.001028s | 0.001020s | byte equality observed |
| int.test | 10 | 0.000979s | 0.000965s | 0.001000s | byte equality observed |
| integral_c.test | 10 | 0.000978s | 0.000987s | 0.000989s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000978s | 0.000955s | 0.001001s | byte equality observed |
| issue_69.test | 10 | 0.000443s | 0.000443s | 0.000939s | byte equality observed |
| issue_84.test | 10 | 0.000442s | 0.000424s | 0.000946s | byte equality observed |
| size_t.test | 10 | 0.000959s | 0.000960s | 0.001014s | byte equality observed |
| string.test | 10 | 0.001009s | 0.000939s | 0.000979s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
