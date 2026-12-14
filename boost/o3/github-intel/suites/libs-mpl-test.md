# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.287477 | 0.863705 | 0.828236 | — | — | — |
| largest_int.test | COMPILE | 0.099793 | 0.241805 | 0.292103 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011546 | 0.029378 | 0.031667 | — | — | — |
| template_arity.test | COMPILE | 0.103787 | 0.239283 | 0.288039 | — | — | — |
| is_seq.test | COMPILE | 0.003681 | 0.010508 | 0.022542 | — | — | — |
| token_equal.test | COMPILE | 0.003932 | 0.011153 | 0.022410 | — | — | — |
| advance.test | COMPILE | 0.113157 | 0.268417 | 0.321934 | — | — | — |
| always.test | COMPILE | 0.115566 | 0.276518 | 0.335561 | — | — | — |
| apply.test | COMPILE | 0.121512 | 0.294984 | 0.354333 | — | — | — |
| apply_wrap.test | COMPILE | 0.105671 | 0.248454 | 0.298256 | — | — | — |
| arithmetic.test | COMPILE | 0.116410 | 0.278970 | 0.339080 | — | — | — |
| as_sequence.test | COMPILE | 0.123554 | 0.301126 | 0.359415 | — | — | — |
| assert.test | COMPILE | 0.027930 | 0.056432 | 0.065891 | — | — | — |
| at.test | COMPILE | 0.122046 | 0.298282 | 0.358059 | — | — | — |
| back.test | COMPILE | 0.116487 | 0.284658 | 0.343760 | — | — | — |
| bind.test | COMPILE | 0.114984 | 0.273267 | 0.329893 | — | — | — |
| bitwise.test | COMPILE | 0.114984 | 0.275662 | 0.338785 | — | — | — |
| bool.test | RUN | 0.104874 | 0.244037 | 0.311436 | 0.001184 | 0.001357 | 0.001197 |
| comparison.test | COMPILE | 0.113493 | 0.274630 | 0.335397 | — | — | — |
| contains.test | COMPILE | 0.136238 | 0.337239 | 0.395021 | — | — | — |
| copy.test | COMPILE | 0.162059 | 0.399352 | 0.485775 | — | — | — |
| copy_if.test | COMPILE | 0.146575 | 0.357881 | 0.432229 | — | — | — |
| count.test | COMPILE | 0.138353 | 0.330921 | 0.413176 | — | — | — |
| count_if.test | COMPILE | 0.144062 | 0.350019 | 0.419393 | — | — | — |
| deque.test | COMPILE | 0.137893 | 0.339193 | 0.406920 | — | — | — |
| distance.test | COMPILE | 0.129090 | 0.306113 | 0.372212 | — | — | — |
| empty.test | COMPILE | 0.112561 | 0.271715 | 0.329969 | — | — | — |
| equal.test | COMPILE | 0.130112 | 0.320790 | 0.374943 | — | — | — |
| erase.test | COMPILE | 0.151937 | 0.367989 | 0.442521 | — | — | — |
| erase_range.test | COMPILE | 0.143609 | 0.353479 | 0.422455 | — | — | — |
| eval_if.test | COMPILE | 0.106062 | 0.247048 | 0.308795 | — | — | — |
| filter_view.test | COMPILE | 0.142341 | 0.353653 | 0.414922 | — | — | — |
| find.test | COMPILE | 0.137081 | 0.340021 | 0.406340 | — | — | — |
| find_if.test | COMPILE | 0.140916 | 0.346131 | 0.417986 | — | — | — |
| fold.test | COMPILE | 0.149082 | 0.364069 | 0.440774 | — | — | — |
| for_each.test | RUN | 0.217728 | 0.524279 | 0.678117 | 0.001272 | 0.001328 | 0.001326 |
| front.test | COMPILE | 0.117596 | 0.287346 | 0.345631 | — | — | — |
| get_tag_def.test | COMPILE | 0.104425 | 0.251422 | 0.299453 | — | — | — |
| has_xxx.test | COMPILE | 0.113444 | 0.262303 | 0.339632 | — | — | — |
| identity.test | COMPILE | 0.117812 | 0.280413 | 0.334714 | — | — | — |
| if.test | COMPILE | 0.104630 | 0.242070 | 0.299618 | — | — | — |
| index_of.test | COMPILE | 0.132694 | 0.316957 | 0.381461 | — | — | — |
| inherit.test | COMPILE | 0.106976 | 0.250318 | 0.303636 | — | — | — |
| insert.test | COMPILE | 0.150300 | 0.373273 | 0.459245 | — | — | — |
| insert_range.test | COMPILE | 0.208624 | 0.505150 | 0.658642 | — | — | — |
| int.test | RUN | 0.109494 | 0.277406 | 0.327910 | 0.001398 | 0.001284 | 0.001248 |
| char.test | RUN | 0.113702 | 0.272432 | 0.333137 | 0.001170 | 0.001193 | 0.001111 |
| char_unsigned.test | RUN | 0.110760 | 0.270079 | 0.328115 | 0.001219 | 0.001284 | 0.001317 |
| integral_c.test | RUN | 0.124418 | 0.355289 | 0.400629 | 0.001370 | 0.001307 | 0.001391 |
| integral_c_unsigned.test | RUN | 0.122786 | 0.356552 | 0.414508 | 0.001305 | 0.001287 | 0.001328 |
| is_placeholder.test | COMPILE | 0.106263 | 0.248986 | 0.305618 | — | — | — |
| is_sequence.test | COMPILE | 0.127577 | 0.302003 | 0.359205 | — | — | — |
| iterator_tags.test | COMPILE | 0.112309 | 0.262442 | 0.304039 | — | — | — |
| joint_view.test | COMPILE | 0.140000 | 0.347572 | 0.418671 | — | — | — |
| lambda.test | COMPILE | 0.132591 | 0.313880 | 0.389546 | — | — | — |
| lambda_args.test | COMPILE | 0.124391 | 0.298630 | 0.392395 | — | — | — |
| list.test | COMPILE | 0.131171 | 0.320043 | 0.381562 | — | — | — |
| list_c.test | COMPILE | 0.130307 | 0.311806 | 0.386704 | — | — | — |
| logical.test | COMPILE | 0.107195 | 0.248342 | 0.307161 | — | — | — |
| lower_bound.test | COMPILE | 0.133826 | 0.313865 | 0.393082 | — | — | — |
| map.test | COMPILE | 0.157623 | 0.403097 | 0.489092 | — | — | — |
| max_element.test | COMPILE | 0.126849 | 0.307181 | 0.373520 | — | — | — |
| min_max.test | COMPILE | 0.110063 | 0.263262 | 0.320666 | — | — | — |
| multiset.test | COMPILE | 0.138004 | 0.342131 | 0.413217 | — | — | — |
| next.test | COMPILE | 0.105147 | 0.251475 | 0.304977 | — | — | — |
| no_has_xxx.test | COMPILE | 0.113843 | 0.265978 | 0.335718 | — | — | — |
| numeric_ops.test | COMPILE | 0.122526 | 0.305342 | 0.365358 | — | — | — |
| pair_view.test | COMPILE | 0.144343 | 0.338163 | 0.416998 | — | — | — |
| partition.test | COMPILE | 0.153740 | 0.381288 | 0.460669 | — | — | — |
| pop_front.test | COMPILE | 0.128238 | 0.304946 | 0.374304 | — | — | — |
| push_back.test | COMPILE | 0.107759 | 0.257575 | 0.309899 | — | — | — |
| push_front.test | COMPILE | 0.127792 | 0.303663 | 0.373281 | — | — | — |
| quote.test | COMPILE | 0.108301 | 0.250332 | 0.301567 | — | — | — |
| range_c.test | COMPILE | 0.134074 | 0.333837 | 0.391408 | — | — | — |
| remove.test | COMPILE | 0.139362 | 0.338284 | 0.410491 | — | — | — |
| remove_if.test | COMPILE | 0.144905 | 0.358756 | 0.428520 | — | — | — |
| replace.test | COMPILE | 0.155032 | 0.387746 | 0.454739 | — | — | — |
| replace_if.test | COMPILE | 0.154765 | 0.390492 | 0.464596 | — | — | — |
| reverse.test | COMPILE | 0.147962 | 0.359852 | 0.435231 | — | — | — |
| same_as.test | COMPILE | 0.113445 | 0.275378 | 0.323672 | — | — | — |
| set.test | COMPILE | 0.196661 | 0.506619 | 0.638969 | — | — | — |
| set_c.test | COMPILE | 0.143072 | 0.358567 | 0.429937 | — | — | — |
| single_view.test | COMPILE | 0.131459 | 0.320216 | 0.378415 | — | — | — |
| size.test | COMPILE | 0.128481 | 0.303976 | 0.358793 | — | — | — |
| size_t.test | RUN | 0.112839 | 0.279962 | 0.325652 | 0.001178 | 0.001396 | 0.001341 |
| sizeof.test | COMPILE | 0.104080 | 0.243510 | 0.293238 | — | — | — |
| sort.test | COMPILE | 0.162266 | 0.398222 | 0.477756 | — | — | — |
| stable_partition.test | COMPILE | 0.157554 | 0.383611 | 0.447798 | — | — | — |
| transform.test | COMPILE | 0.164702 | 0.407857 | 0.489085 | — | — | — |
| transform_view.test | COMPILE | 0.133028 | 0.322635 | 0.390039 | — | — | — |
| unique.test | COMPILE | 0.141183 | 0.338749 | 0.404475 | — | — | — |
| unpack_args.test | COMPILE | 0.127261 | 0.322161 | 0.374381 | — | — | — |
| upper_bound.test | COMPILE | 0.133168 | 0.323807 | 0.386265 | — | — | — |
| vector.test | COMPILE | 0.154523 | 0.387251 | 0.447578 | — | — | — |
| vector_c.test | COMPILE | 0.134580 | 0.317591 | 0.396067 | — | — | — |
| zip_view.test | COMPILE | 0.187284 | 0.484573 | 0.563051 | — | — | — |
| string.test | RUN | 0.292067 | 0.953350 | 0.859278 | 0.000955 | 0.000954 | 0.000928 |
| issue_69.test | RUN | 0.012130 | 0.038205 | 0.038057 | 0.000563 | 0.000369 | 0.001207 |
| issue_84.test | RUN | 0.029927 | 0.069552 | 0.069906 | 0.000427 | 0.000398 | 0.000868 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.006×, 0.990× | 0.998× |
| clang | 1.111× | 1.107×, 1.115× | 1.040× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000795s | 0.000784s | 0.000796s | byte equality observed |
| char.test | 10 | 0.000804s | 0.000803s | 0.000815s | byte equality observed |
| char_unsigned.test | 10 | 0.000795s | 0.000795s | 0.000782s | byte equality observed |
| for_each.test | 10 | 0.000805s | 0.000818s | 0.000793s | byte equality observed |
| int.test | 10 | 0.000819s | 0.000805s | 0.000794s | byte equality observed |
| integral_c.test | 10 | 0.000780s | 0.000788s | 0.000805s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000782s | 0.000789s | 0.000801s | byte equality observed |
| issue_69.test | 10 | 0.000367s | 0.000369s | 0.000786s | byte equality observed |
| issue_84.test | 10 | 0.000365s | 0.000367s | 0.000782s | byte equality observed |
| size_t.test | 10 | 0.000792s | 0.000789s | 0.000759s | byte equality observed |
| string.test | 10 | 0.000795s | 0.000822s | 0.000829s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
