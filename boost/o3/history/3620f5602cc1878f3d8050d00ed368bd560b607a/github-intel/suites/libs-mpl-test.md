# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.279536 | 0.858135 | 0.781129 | — | — | — |
| largest_int.test | COMPILE | 0.098242 | 0.225515 | 0.296049 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011282 | 0.028429 | 0.032181 | — | — | — |
| template_arity.test | COMPILE | 0.098913 | 0.232149 | 0.290070 | — | — | — |
| is_seq.test | COMPILE | 0.002913 | 0.010149 | 0.019608 | — | — | — |
| token_equal.test | COMPILE | 0.003043 | 0.010232 | 0.019014 | — | — | — |
| advance.test | COMPILE | 0.107350 | 0.268068 | 0.311057 | — | — | — |
| always.test | COMPILE | 0.107470 | 0.269563 | 0.332079 | — | — | — |
| apply.test | COMPILE | 0.111316 | 0.280301 | 0.345103 | — | — | — |
| apply_wrap.test | COMPILE | 0.096357 | 0.242067 | 0.287422 | — | — | — |
| arithmetic.test | COMPILE | 0.108778 | 0.270243 | 0.321364 | — | — | — |
| as_sequence.test | COMPILE | 0.111177 | 0.295598 | 0.344846 | — | — | — |
| assert.test | COMPILE | 0.026295 | 0.055864 | 0.060241 | — | — | — |
| at.test | COMPILE | 0.112461 | 0.291980 | 0.342001 | — | — | — |
| back.test | COMPILE | 0.108984 | 0.276989 | 0.327579 | — | — | — |
| bind.test | COMPILE | 0.105088 | 0.267073 | 0.314830 | — | — | — |
| bitwise.test | COMPILE | 0.107282 | 0.270028 | 0.322290 | — | — | — |
| bool.test | RUN | 0.099213 | 0.241447 | 0.292164 | 0.001111 | 0.001289 | 0.001074 |
| comparison.test | COMPILE | 0.103509 | 0.266602 | 0.317822 | — | — | — |
| contains.test | COMPILE | 0.126836 | 0.329100 | 0.377255 | — | — | — |
| copy.test | COMPILE | 0.147720 | 0.392378 | 0.461664 | — | — | — |
| copy_if.test | COMPILE | 0.137422 | 0.354118 | 0.411419 | — | — | — |
| count.test | COMPILE | 0.131119 | 0.325501 | 0.394455 | — | — | — |
| count_if.test | COMPILE | 0.136917 | 0.340737 | 0.397434 | — | — | — |
| deque.test | COMPILE | 0.124479 | 0.331630 | 0.387207 | — | — | — |
| distance.test | COMPILE | 0.119108 | 0.307311 | 0.359183 | — | — | — |
| empty.test | COMPILE | 0.102411 | 0.271661 | 0.316849 | — | — | — |
| equal.test | COMPILE | 0.120568 | 0.319108 | 0.355039 | — | — | — |
| erase.test | COMPILE | 0.138230 | 0.359892 | 0.422059 | — | — | — |
| erase_range.test | COMPILE | 0.132444 | 0.345184 | 0.403970 | — | — | — |
| eval_if.test | COMPILE | 0.098612 | 0.245264 | 0.290041 | — | — | — |
| filter_view.test | COMPILE | 0.130343 | 0.344456 | 0.394620 | — | — | — |
| find.test | COMPILE | 0.128615 | 0.326667 | 0.385693 | — | — | — |
| find_if.test | COMPILE | 0.130844 | 0.341903 | 0.392161 | — | — | — |
| fold.test | COMPILE | 0.140255 | 0.354485 | 0.424775 | — | — | — |
| for_each.test | RUN | 0.194094 | 0.523042 | 0.645586 | 0.001151 | 0.001257 | 0.001021 |
| front.test | COMPILE | 0.108564 | 0.279818 | 0.331051 | — | — | — |
| get_tag_def.test | COMPILE | 0.096482 | 0.246555 | 0.284298 | — | — | — |
| has_xxx.test | COMPILE | 0.106497 | 0.257796 | 0.319920 | — | — | — |
| identity.test | COMPILE | 0.107782 | 0.276954 | 0.317718 | — | — | — |
| if.test | COMPILE | 0.095558 | 0.237172 | 0.283330 | — | — | — |
| index_of.test | COMPILE | 0.119722 | 0.314526 | 0.361686 | — | — | — |
| inherit.test | COMPILE | 0.100469 | 0.247137 | 0.287788 | — | — | — |
| insert.test | COMPILE | 0.137971 | 0.369282 | 0.439348 | — | — | — |
| insert_range.test | COMPILE | 0.191008 | 0.507403 | 0.620661 | — | — | — |
| int.test | RUN | 0.101558 | 0.269762 | 0.318331 | 0.001234 | 0.001190 | 0.001065 |
| char.test | RUN | 0.107538 | 0.275972 | 0.320641 | 0.001136 | 0.001127 | 0.001037 |
| char_unsigned.test | RUN | 0.104115 | 0.274488 | 0.312508 | 0.001138 | 0.001187 | 0.001027 |
| integral_c.test | RUN | 0.116134 | 0.353351 | 0.396948 | 0.000985 | 0.001354 | 0.001091 |
| integral_c_unsigned.test | RUN | 0.112314 | 0.348670 | 0.393005 | 0.001240 | 0.001344 | 0.001008 |
| is_placeholder.test | COMPILE | 0.098587 | 0.246011 | 0.282666 | — | — | — |
| is_sequence.test | COMPILE | 0.120612 | 0.301525 | 0.354409 | — | — | — |
| iterator_tags.test | COMPILE | 0.100492 | 0.251547 | 0.305916 | — | — | — |
| joint_view.test | COMPILE | 0.132878 | 0.340907 | 0.398420 | — | — | — |
| lambda.test | COMPILE | 0.118961 | 0.316616 | 0.366687 | — | — | — |
| lambda_args.test | COMPILE | 0.113144 | 0.290931 | 0.366745 | — | — | — |
| list.test | COMPILE | 0.122471 | 0.319210 | 0.368884 | — | — | — |
| list_c.test | COMPILE | 0.120745 | 0.307080 | 0.376410 | — | — | — |
| logical.test | COMPILE | 0.101019 | 0.242250 | 0.292994 | — | — | — |
| lower_bound.test | COMPILE | 0.127356 | 0.321625 | 0.365258 | — | — | — |
| map.test | COMPILE | 0.146726 | 0.395297 | 0.462167 | — | — | — |
| max_element.test | COMPILE | 0.121200 | 0.298580 | 0.356807 | — | — | — |
| min_max.test | COMPILE | 0.105096 | 0.252628 | 0.310161 | — | — | — |
| multiset.test | COMPILE | 0.129400 | 0.343076 | 0.386821 | — | — | — |
| next.test | COMPILE | 0.102520 | 0.245210 | 0.291496 | — | — | — |
| no_has_xxx.test | COMPILE | 0.107802 | 0.259232 | 0.317420 | — | — | — |
| numeric_ops.test | COMPILE | 0.119218 | 0.290947 | 0.349988 | — | — | — |
| pair_view.test | COMPILE | 0.135516 | 0.340110 | 0.392062 | — | — | — |
| partition.test | COMPILE | 0.145969 | 0.369044 | 0.434290 | — | — | — |
| pop_front.test | COMPILE | 0.120984 | 0.303387 | 0.351346 | — | — | — |
| push_back.test | COMPILE | 0.105380 | 0.250727 | 0.301034 | — | — | — |
| push_front.test | COMPILE | 0.118859 | 0.308697 | 0.354077 | — | — | — |
| quote.test | COMPILE | 0.098819 | 0.238888 | 0.285581 | — | — | — |
| range_c.test | COMPILE | 0.124783 | 0.325603 | 0.374208 | — | — | — |
| remove.test | COMPILE | 0.131048 | 0.346890 | 0.385855 | — | — | — |
| remove_if.test | COMPILE | 0.139249 | 0.348967 | 0.409919 | — | — | — |
| replace.test | COMPILE | 0.145532 | 0.384290 | 0.438611 | — | — | — |
| replace_if.test | COMPILE | 0.148856 | 0.386010 | 0.447602 | — | — | — |
| reverse.test | COMPILE | 0.138090 | 0.363416 | 0.414376 | — | — | — |
| same_as.test | COMPILE | 0.103657 | 0.263852 | 0.313992 | — | — | — |
| set.test | COMPILE | 0.185644 | 0.506289 | 0.609995 | — | — | — |
| set_c.test | COMPILE | 0.137160 | 0.346874 | 0.415425 | — | — | — |
| single_view.test | COMPILE | 0.124567 | 0.321108 | 0.367877 | — | — | — |
| size.test | COMPILE | 0.121338 | 0.299264 | 0.346443 | — | — | — |
| size_t.test | RUN | 0.106707 | 0.275610 | 0.318051 | 0.001108 | 0.001209 | 0.001083 |
| sizeof.test | COMPILE | 0.098154 | 0.237169 | 0.281719 | — | — | — |
| sort.test | COMPILE | 0.153432 | 0.400942 | 0.467442 | — | — | — |
| stable_partition.test | COMPILE | 0.147393 | 0.372393 | 0.428706 | — | — | — |
| transform.test | COMPILE | 0.156702 | 0.401708 | 0.475912 | — | — | — |
| transform_view.test | COMPILE | 0.128431 | 0.321877 | 0.366774 | — | — | — |
| unique.test | COMPILE | 0.134267 | 0.340037 | 0.390936 | — | — | — |
| unpack_args.test | COMPILE | 0.125047 | 0.312788 | 0.362876 | — | — | — |
| upper_bound.test | COMPILE | 0.127412 | 0.311175 | 0.370382 | — | — | — |
| vector.test | COMPILE | 0.146033 | 0.381524 | 0.435418 | — | — | — |
| vector_c.test | COMPILE | 0.128909 | 0.317786 | 0.386017 | — | — | — |
| zip_view.test | COMPILE | 0.180374 | 0.470724 | 0.542859 | — | — | — |
| string.test | RUN | 0.282518 | 0.940494 | 0.828168 | 0.000902 | 0.000884 | 0.000813 |
| issue_69.test | RUN | 0.011788 | 0.035157 | 0.035791 | 0.000361 | 0.000417 | 0.001118 |
| issue_84.test | RUN | 0.024985 | 0.068627 | 0.067651 | 0.000345 | 0.000360 | 0.000757 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.982×, 1.001× | 1.008× |
| clang | 1.088× | 1.089×, 1.088× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000817s | 0.000768s | 0.000817s | byte equality observed |
| char.test | 10 | 0.000793s | 0.000794s | 0.000780s | byte equality observed |
| char_unsigned.test | 10 | 0.000796s | 0.000782s | 0.000771s | byte equality observed |
| for_each.test | 10 | 0.000801s | 0.000790s | 0.000798s | byte equality observed |
| int.test | 10 | 0.000768s | 0.000753s | 0.000796s | byte equality observed |
| integral_c.test | 10 | 0.000784s | 0.000778s | 0.000777s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000766s | 0.000761s | 0.000779s | byte equality observed |
| issue_69.test | 10 | 0.000366s | 0.000368s | 0.000746s | byte equality observed |
| issue_84.test | 10 | 0.000358s | 0.000358s | 0.000741s | byte equality observed |
| size_t.test | 10 | 0.000779s | 0.000760s | 0.000775s | byte equality observed |
| string.test | 10 | 0.000784s | 0.000787s | 0.000781s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
