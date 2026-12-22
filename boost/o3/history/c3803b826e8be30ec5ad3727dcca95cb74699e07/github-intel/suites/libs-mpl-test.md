# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.323509 | 0.970990 | 0.881480 | — | — | — |
| largest_int.test | COMPILE | 0.120388 | 0.271972 | 0.324230 | — | — | — |
| msvc_is_class.test | COMPILE | 0.013329 | 0.034454 | 0.036954 | — | — | — |
| template_arity.test | COMPILE | 0.111797 | 0.272297 | 0.331051 | — | — | — |
| is_seq.test | COMPILE | 0.004428 | 0.013185 | 0.024691 | — | — | — |
| token_equal.test | COMPILE | 0.004475 | 0.013550 | 0.024738 | — | — | — |
| advance.test | COMPILE | 0.129194 | 0.303828 | 0.354561 | — | — | — |
| always.test | COMPILE | 0.130978 | 0.315016 | 0.370276 | — | — | — |
| apply.test | COMPILE | 0.136011 | 0.330004 | 0.393913 | — | — | — |
| apply_wrap.test | COMPILE | 0.120392 | 0.276239 | 0.326132 | — | — | — |
| arithmetic.test | COMPILE | 0.129028 | 0.315096 | 0.364948 | — | — | — |
| as_sequence.test | COMPILE | 0.137894 | 0.344038 | 0.390664 | — | — | — |
| assert.test | COMPILE | 0.032718 | 0.064147 | 0.072961 | — | — | — |
| at.test | COMPILE | 0.139541 | 0.334004 | 0.390279 | — | — | — |
| back.test | COMPILE | 0.131940 | 0.322867 | 0.375045 | — | — | — |
| bind.test | COMPILE | 0.130361 | 0.304175 | 0.357619 | — | — | — |
| bitwise.test | COMPILE | 0.130470 | 0.314010 | 0.370225 | — | — | — |
| bool.test | RUN | 0.119769 | 0.277670 | 0.332119 | 0.001151 | 0.001555 | 0.001532 |
| comparison.test | COMPILE | 0.126811 | 0.310134 | 0.365074 | — | — | — |
| contains.test | COMPILE | 0.154347 | 0.380292 | 0.426777 | — | — | — |
| copy.test | COMPILE | 0.193593 | 0.453950 | 0.526997 | — | — | — |
| copy_if.test | COMPILE | 0.169370 | 0.408948 | 0.475575 | — | — | — |
| count.test | COMPILE | 0.155419 | 0.377571 | 0.447615 | — | — | — |
| count_if.test | COMPILE | 0.161462 | 0.389050 | 0.471797 | — | — | — |
| deque.test | COMPILE | 0.158788 | 0.381685 | 0.457859 | — | — | — |
| distance.test | COMPILE | 0.145450 | 0.349234 | 0.412153 | — | — | — |
| empty.test | COMPILE | 0.127216 | 0.315223 | 0.361982 | — | — | — |
| equal.test | COMPILE | 0.148054 | 0.357231 | 0.407084 | — | — | — |
| erase.test | COMPILE | 0.170138 | 0.417779 | 0.478509 | — | — | — |
| erase_range.test | COMPILE | 0.163316 | 0.404028 | 0.461578 | — | — | — |
| eval_if.test | COMPILE | 0.119561 | 0.288298 | 0.330822 | — | — | — |
| filter_view.test | COMPILE | 0.153325 | 0.393939 | 0.445687 | — | — | — |
| find.test | COMPILE | 0.158357 | 0.387177 | 0.434990 | — | — | — |
| find_if.test | COMPILE | 0.155808 | 0.391737 | 0.447275 | — | — | — |
| fold.test | COMPILE | 0.167937 | 0.420995 | 0.483370 | — | — | — |
| for_each.test | RUN | 0.241946 | 0.597029 | 0.729177 | 0.001624 | 0.001517 | 0.001386 |
| front.test | COMPILE | 0.131759 | 0.330608 | 0.374643 | — | — | — |
| get_tag_def.test | COMPILE | 0.119981 | 0.277132 | 0.325985 | — | — | — |
| has_xxx.test | COMPILE | 0.130378 | 0.304344 | 0.372708 | — | — | — |
| identity.test | COMPILE | 0.136288 | 0.324410 | 0.365078 | — | — | — |
| if.test | COMPILE | 0.117206 | 0.278352 | 0.325116 | — | — | — |
| index_of.test | COMPILE | 0.151714 | 0.363088 | 0.417130 | — | — | — |
| inherit.test | COMPILE | 0.122016 | 0.285073 | 0.330225 | — | — | — |
| insert.test | COMPILE | 0.174547 | 0.434143 | 0.499809 | — | — | — |
| insert_range.test | COMPILE | 0.237671 | 0.579970 | 0.716125 | — | — | — |
| int.test | RUN | 0.127584 | 0.318813 | 0.353595 | 0.001418 | 0.001501 | 0.001284 |
| char.test | RUN | 0.127664 | 0.308407 | 0.362801 | 0.001426 | 0.001311 | 0.001029 |
| char_unsigned.test | RUN | 0.128688 | 0.315583 | 0.363924 | 0.001340 | 0.001720 | 0.001376 |
| integral_c.test | RUN | 0.140269 | 0.400657 | 0.447810 | 0.001452 | 0.001592 | 0.001493 |
| integral_c_unsigned.test | RUN | 0.141147 | 0.410974 | 0.457247 | 0.001548 | 0.001608 | 0.001590 |
| is_placeholder.test | COMPILE | 0.121903 | 0.280507 | 0.339806 | — | — | — |
| is_sequence.test | COMPILE | 0.143251 | 0.343316 | 0.394588 | — | — | — |
| iterator_tags.test | COMPILE | 0.121374 | 0.293217 | 0.334325 | — | — | — |
| joint_view.test | COMPILE | 0.159746 | 0.392599 | 0.449704 | — | — | — |
| lambda.test | COMPILE | 0.146361 | 0.361034 | 0.428004 | — | — | — |
| lambda_args.test | COMPILE | 0.141511 | 0.337948 | 0.431442 | — | — | — |
| list.test | COMPILE | 0.146509 | 0.364938 | 0.417216 | — | — | — |
| list_c.test | COMPILE | 0.147227 | 0.353198 | 0.416783 | — | — | — |
| logical.test | COMPILE | 0.123963 | 0.281991 | 0.333878 | — | — | — |
| lower_bound.test | COMPILE | 0.149937 | 0.365535 | 0.424233 | — | — | — |
| map.test | COMPILE | 0.177763 | 0.457102 | 0.540254 | — | — | — |
| max_element.test | COMPILE | 0.144409 | 0.340769 | 0.410456 | — | — | — |
| min_max.test | COMPILE | 0.123828 | 0.305716 | 0.339546 | — | — | — |
| multiset.test | COMPILE | 0.154597 | 0.392385 | 0.435342 | — | — | — |
| next.test | COMPILE | 0.113802 | 0.279507 | 0.335159 | — | — | — |
| no_has_xxx.test | COMPILE | 0.128320 | 0.293041 | 0.366598 | — | — | — |
| numeric_ops.test | COMPILE | 0.143183 | 0.347802 | 0.387503 | — | — | — |
| pair_view.test | COMPILE | 0.159627 | 0.387785 | 0.447178 | — | — | — |
| partition.test | COMPILE | 0.180280 | 0.430905 | 0.493603 | — | — | — |
| pop_front.test | COMPILE | 0.143516 | 0.345743 | 0.392554 | — | — | — |
| push_back.test | COMPILE | 0.126270 | 0.296310 | 0.340518 | — | — | — |
| push_front.test | COMPILE | 0.143465 | 0.352273 | 0.405180 | — | — | — |
| quote.test | COMPILE | 0.119933 | 0.282854 | 0.337108 | — | — | — |
| range_c.test | COMPILE | 0.150056 | 0.375625 | 0.419365 | — | — | — |
| remove.test | COMPILE | 0.157879 | 0.394714 | 0.443930 | — | — | — |
| remove_if.test | COMPILE | 0.162960 | 0.406024 | 0.463642 | — | — | — |
| replace.test | COMPILE | 0.172563 | 0.439265 | 0.496087 | — | — | — |
| replace_if.test | COMPILE | 0.177419 | 0.446445 | 0.504421 | — | — | — |
| reverse.test | COMPILE | 0.165576 | 0.412414 | 0.471274 | — | — | — |
| same_as.test | COMPILE | 0.132527 | 0.316877 | 0.353255 | — | — | — |
| set.test | COMPILE | 0.230382 | 0.588379 | 0.716281 | — | — | — |
| set_c.test | COMPILE | 0.165620 | 0.411627 | 0.469266 | — | — | — |
| single_view.test | COMPILE | 0.148533 | 0.372197 | 0.416393 | — | — | — |
| size.test | COMPILE | 0.147532 | 0.344261 | 0.395430 | — | — | — |
| size_t.test | RUN | 0.125528 | 0.315322 | 0.372436 | 0.001513 | 0.001827 | 0.001483 |
| sizeof.test | COMPILE | 0.117036 | 0.273658 | 0.330380 | — | — | — |
| sort.test | COMPILE | 0.182990 | 0.460893 | 0.535621 | — | — | — |
| stable_partition.test | COMPILE | 0.176429 | 0.433395 | 0.496843 | — | — | — |
| transform.test | COMPILE | 0.184477 | 0.462705 | 0.567524 | — | — | — |
| transform_view.test | COMPILE | 0.149479 | 0.350711 | 0.457022 | — | — | — |
| unique.test | COMPILE | 0.159213 | 0.392873 | 0.469614 | — | — | — |
| unpack_args.test | COMPILE | 0.148825 | 0.366237 | 0.434388 | — | — | — |
| upper_bound.test | COMPILE | 0.150802 | 0.361010 | 0.421162 | — | — | — |
| vector.test | COMPILE | 0.170787 | 0.436991 | 0.501379 | — | — | — |
| vector_c.test | COMPILE | 0.153882 | 0.365829 | 0.429574 | — | — | — |
| zip_view.test | COMPILE | 0.209983 | 0.555115 | 0.628658 | — | — | — |
| string.test | RUN | 0.321046 | 1.096012 | 0.961349 | 0.001315 | 0.001148 | 0.001129 |
| issue_69.test | RUN | 0.014544 | 0.043331 | 0.043080 | 0.000547 | 0.000668 | 0.001405 |
| issue_84.test | RUN | 0.025216 | 0.080081 | 0.083662 | 0.000514 | 0.000584 | 0.001066 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.002×, 0.995× | 0.985× |
| clang | 1.091× | 1.097×, 1.085× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000870s | 0.000861s | 0.000864s | byte equality observed |
| char.test | 10 | 0.000861s | 0.000872s | 0.000881s | byte equality observed |
| char_unsigned.test | 10 | 0.000866s | 0.000870s | 0.000870s | byte equality observed |
| for_each.test | 10 | 0.000893s | 0.000866s | 0.000889s | byte equality observed |
| int.test | 10 | 0.000880s | 0.000855s | 0.000868s | byte equality observed |
| integral_c.test | 10 | 0.000880s | 0.000878s | 0.000856s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000877s | 0.000855s | 0.000890s | byte equality observed |
| issue_69.test | 10 | 0.000400s | 0.000402s | 0.000865s | byte equality observed |
| issue_84.test | 10 | 0.000404s | 0.000397s | 0.000848s | byte equality observed |
| size_t.test | 10 | 0.000880s | 0.000897s | 0.000888s | byte equality observed |
| string.test | 10 | 0.000878s | 0.000887s | 0.000872s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
