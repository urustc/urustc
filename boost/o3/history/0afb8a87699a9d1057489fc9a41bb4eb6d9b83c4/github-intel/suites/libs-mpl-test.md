# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.286509 | 0.865550 | 0.798145 | — | — | — |
| largest_int.test | COMPILE | 0.098902 | 0.242453 | 0.277451 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012172 | 0.030203 | 0.033677 | — | — | — |
| template_arity.test | COMPILE | 0.096607 | 0.241000 | 0.261932 | — | — | — |
| is_seq.test | COMPILE | 0.003539 | 0.010403 | 0.020464 | — | — | — |
| token_equal.test | COMPILE | 0.003918 | 0.011138 | 0.019565 | — | — | — |
| advance.test | COMPILE | 0.109293 | 0.268466 | 0.322679 | — | — | — |
| always.test | COMPILE | 0.112101 | 0.270687 | 0.323400 | — | — | — |
| apply.test | COMPILE | 0.114956 | 0.288976 | 0.338968 | — | — | — |
| apply_wrap.test | COMPILE | 0.103083 | 0.246567 | 0.293832 | — | — | — |
| arithmetic.test | COMPILE | 0.109106 | 0.277735 | 0.319762 | — | — | — |
| as_sequence.test | COMPILE | 0.119647 | 0.305521 | 0.339516 | — | — | — |
| assert.test | COMPILE | 0.027441 | 0.056767 | 0.063244 | — | — | — |
| at.test | COMPILE | 0.117209 | 0.295628 | 0.342868 | — | — | — |
| back.test | COMPILE | 0.113228 | 0.282236 | 0.326976 | — | — | — |
| bind.test | COMPILE | 0.110918 | 0.273490 | 0.316268 | — | — | — |
| bitwise.test | COMPILE | 0.111265 | 0.278090 | 0.334405 | — | — | — |
| bool.test | RUN | 0.102546 | 0.246382 | 0.299507 | 0.001066 | 0.001298 | 0.001133 |
| comparison.test | COMPILE | 0.111830 | 0.274821 | 0.330745 | — | — | — |
| contains.test | COMPILE | 0.130272 | 0.337092 | 0.399661 | — | — | — |
| copy.test | COMPILE | 0.161414 | 0.404033 | 0.470515 | — | — | — |
| copy_if.test | COMPILE | 0.143396 | 0.362585 | 0.414163 | — | — | — |
| count.test | COMPILE | 0.135998 | 0.328014 | 0.399494 | — | — | — |
| count_if.test | COMPILE | 0.139194 | 0.350966 | 0.416883 | — | — | — |
| deque.test | COMPILE | 0.136583 | 0.339575 | 0.397195 | — | — | — |
| distance.test | COMPILE | 0.126233 | 0.310595 | 0.364637 | — | — | — |
| empty.test | COMPILE | 0.109083 | 0.274753 | 0.318014 | — | — | — |
| equal.test | COMPILE | 0.124000 | 0.312689 | 0.374628 | — | — | — |
| erase.test | COMPILE | 0.145624 | 0.367788 | 0.431281 | — | — | — |
| erase_range.test | COMPILE | 0.138780 | 0.352156 | 0.413588 | — | — | — |
| eval_if.test | COMPILE | 0.100692 | 0.247247 | 0.291760 | — | — | — |
| filter_view.test | COMPILE | 0.135372 | 0.348042 | 0.401778 | — | — | — |
| find.test | COMPILE | 0.135038 | 0.332825 | 0.395793 | — | — | — |
| find_if.test | COMPILE | 0.139651 | 0.348652 | 0.402790 | — | — | — |
| fold.test | COMPILE | 0.144327 | 0.361611 | 0.421081 | — | — | — |
| for_each.test | RUN | 0.209177 | 0.528626 | 0.659871 | 0.001368 | 0.001247 | 0.001172 |
| front.test | COMPILE | 0.113893 | 0.287387 | 0.338499 | — | — | — |
| get_tag_def.test | COMPILE | 0.101764 | 0.253820 | 0.288936 | — | — | — |
| has_xxx.test | COMPILE | 0.111688 | 0.261608 | 0.325927 | — | — | — |
| identity.test | COMPILE | 0.114869 | 0.278201 | 0.323107 | — | — | — |
| if.test | COMPILE | 0.100580 | 0.243591 | 0.289727 | — | — | — |
| index_of.test | COMPILE | 0.126562 | 0.320087 | 0.367971 | — | — | — |
| inherit.test | COMPILE | 0.103940 | 0.248926 | 0.296965 | — | — | — |
| insert.test | COMPILE | 0.150556 | 0.380597 | 0.445159 | — | — | — |
| insert_range.test | COMPILE | 0.202138 | 0.514013 | 0.640327 | — | — | — |
| int.test | RUN | 0.103287 | 0.276629 | 0.327259 | 0.001276 | 0.001433 | 0.001291 |
| char.test | RUN | 0.113276 | 0.281256 | 0.332493 | 0.001205 | 0.001120 | 0.001180 |
| char_unsigned.test | RUN | 0.108825 | 0.279185 | 0.326922 | 0.001184 | 0.001301 | 0.001159 |
| integral_c.test | RUN | 0.121452 | 0.357365 | 0.414241 | 0.001161 | 0.001262 | 0.001123 |
| integral_c_unsigned.test | RUN | 0.122762 | 0.362149 | 0.412696 | 0.001266 | 0.001247 | 0.001102 |
| is_placeholder.test | COMPILE | 0.098786 | 0.244531 | 0.290304 | — | — | — |
| is_sequence.test | COMPILE | 0.122965 | 0.305685 | 0.363025 | — | — | — |
| iterator_tags.test | COMPILE | 0.103230 | 0.258577 | 0.313772 | — | — | — |
| joint_view.test | COMPILE | 0.136001 | 0.348963 | 0.409245 | — | — | — |
| lambda.test | COMPILE | 0.129625 | 0.322532 | 0.383253 | — | — | — |
| lambda_args.test | COMPILE | 0.118888 | 0.300287 | 0.372441 | — | — | — |
| list.test | COMPILE | 0.124931 | 0.320010 | 0.374541 | — | — | — |
| list_c.test | COMPILE | 0.128199 | 0.302470 | 0.387173 | — | — | — |
| logical.test | COMPILE | 0.103883 | 0.248537 | 0.301979 | — | — | — |
| lower_bound.test | COMPILE | 0.132159 | 0.323334 | 0.376551 | — | — | — |
| map.test | COMPILE | 0.149503 | 0.409503 | 0.478691 | — | — | — |
| max_element.test | COMPILE | 0.126583 | 0.306507 | 0.367431 | — | — | — |
| min_max.test | COMPILE | 0.105275 | 0.269080 | 0.315463 | — | — | — |
| multiset.test | COMPILE | 0.134568 | 0.342914 | 0.403754 | — | — | — |
| next.test | COMPILE | 0.099940 | 0.251293 | 0.304019 | — | — | — |
| no_has_xxx.test | COMPILE | 0.110305 | 0.259230 | 0.333082 | — | — | — |
| numeric_ops.test | COMPILE | 0.115713 | 0.304488 | 0.357522 | — | — | — |
| pair_view.test | COMPILE | 0.138476 | 0.340357 | 0.403263 | — | — | — |
| partition.test | COMPILE | 0.147182 | 0.379051 | 0.445016 | — | — | — |
| pop_front.test | COMPILE | 0.123389 | 0.311413 | 0.364895 | — | — | — |
| push_back.test | COMPILE | 0.106878 | 0.261773 | 0.308029 | — | — | — |
| push_front.test | COMPILE | 0.124532 | 0.313794 | 0.368262 | — | — | — |
| quote.test | COMPILE | 0.102071 | 0.248408 | 0.301989 | — | — | — |
| range_c.test | COMPILE | 0.127593 | 0.331942 | 0.382570 | — | — | — |
| remove.test | COMPILE | 0.135021 | 0.347119 | 0.402827 | — | — | — |
| remove_if.test | COMPILE | 0.135733 | 0.356630 | 0.423949 | — | — | — |
| replace.test | COMPILE | 0.147093 | 0.390285 | 0.453051 | — | — | — |
| replace_if.test | COMPILE | 0.145589 | 0.399077 | 0.458060 | — | — | — |
| reverse.test | COMPILE | 0.146087 | 0.371389 | 0.429990 | — | — | — |
| same_as.test | COMPILE | 0.110603 | 0.270835 | 0.323313 | — | — | — |
| set.test | COMPILE | 0.187561 | 0.511819 | 0.637627 | — | — | — |
| set_c.test | COMPILE | 0.141495 | 0.362215 | 0.425866 | — | — | — |
| single_view.test | COMPILE | 0.131011 | 0.327721 | 0.377136 | — | — | — |
| size.test | COMPILE | 0.121922 | 0.303230 | 0.357346 | — | — | — |
| size_t.test | RUN | 0.109998 | 0.281254 | 0.338246 | 0.001339 | 0.001259 | 0.001157 |
| sizeof.test | COMPILE | 0.099232 | 0.243084 | 0.300896 | — | — | — |
| sort.test | COMPILE | 0.154494 | 0.401466 | 0.475453 | — | — | — |
| stable_partition.test | COMPILE | 0.154326 | 0.385009 | 0.445679 | — | — | — |
| transform.test | COMPILE | 0.159960 | 0.416948 | 0.484305 | — | — | — |
| transform_view.test | COMPILE | 0.133267 | 0.324465 | 0.382281 | — | — | — |
| unique.test | COMPILE | 0.139007 | 0.350821 | 0.399991 | — | — | — |
| unpack_args.test | COMPILE | 0.128560 | 0.322546 | 0.368140 | — | — | — |
| upper_bound.test | COMPILE | 0.132597 | 0.324139 | 0.387950 | — | — | — |
| vector.test | COMPILE | 0.148665 | 0.388680 | 0.453303 | — | — | — |
| vector_c.test | COMPILE | 0.131214 | 0.328758 | 0.380169 | — | — | — |
| zip_view.test | COMPILE | 0.183202 | 0.493799 | 0.559082 | — | — | — |
| string.test | RUN | 0.282352 | 0.962209 | 0.832462 | 0.000874 | 0.000877 | 0.000793 |
| issue_69.test | RUN | 0.012502 | 0.036373 | 0.036063 | 0.000492 | 0.000497 | 0.000812 |
| issue_84.test | RUN | 0.027494 | 0.073850 | 0.070083 | 0.000363 | 0.000381 | 0.000784 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.997×, 0.990× | 0.980× |
| clang | 1.092× | 1.101×, 1.084× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000825s | 0.000780s | 0.000798s | byte equality observed |
| char.test | 10 | 0.000798s | 0.000798s | 0.000839s | byte equality observed |
| char_unsigned.test | 10 | 0.000803s | 0.000785s | 0.000823s | byte equality observed |
| for_each.test | 10 | 0.000812s | 0.000820s | 0.000802s | byte equality observed |
| int.test | 10 | 0.000799s | 0.000814s | 0.000772s | byte equality observed |
| integral_c.test | 10 | 0.000798s | 0.000825s | 0.000779s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000795s | 0.000806s | 0.000798s | byte equality observed |
| issue_69.test | 10 | 0.000376s | 0.000372s | 0.000787s | byte equality observed |
| issue_84.test | 10 | 0.000367s | 0.000362s | 0.000794s | byte equality observed |
| size_t.test | 10 | 0.000824s | 0.000826s | 0.000773s | byte equality observed |
| string.test | 10 | 0.000828s | 0.000825s | 0.000800s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
