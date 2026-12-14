# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.289510 | 0.843402 | 0.823133 | — | — | — |
| largest_int.test | COMPILE | 0.100621 | 0.232145 | 0.281957 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011342 | 0.029026 | 0.032758 | — | — | — |
| template_arity.test | COMPILE | 0.098817 | 0.233410 | 0.271630 | — | — | — |
| is_seq.test | COMPILE | 0.003514 | 0.009991 | 0.022758 | — | — | — |
| token_equal.test | COMPILE | 0.003798 | 0.010021 | 0.022703 | — | — | — |
| advance.test | COMPILE | 0.110718 | 0.273246 | 0.327180 | — | — | — |
| always.test | COMPILE | 0.113965 | 0.267867 | 0.323827 | — | — | — |
| apply.test | COMPILE | 0.120509 | 0.292558 | 0.349306 | — | — | — |
| apply_wrap.test | COMPILE | 0.104716 | 0.242885 | 0.296956 | — | — | — |
| arithmetic.test | COMPILE | 0.114023 | 0.271886 | 0.323089 | — | — | — |
| as_sequence.test | COMPILE | 0.123138 | 0.302990 | 0.348650 | — | — | — |
| assert.test | COMPILE | 0.027408 | 0.055804 | 0.066310 | — | — | — |
| at.test | COMPILE | 0.120732 | 0.298958 | 0.355019 | — | — | — |
| back.test | COMPILE | 0.114002 | 0.277641 | 0.334226 | — | — | — |
| bind.test | COMPILE | 0.111929 | 0.265847 | 0.325915 | — | — | — |
| bitwise.test | COMPILE | 0.114040 | 0.271360 | 0.333206 | — | — | — |
| bool.test | RUN | 0.104177 | 0.240571 | 0.294197 | 0.001166 | 0.001205 | 0.001170 |
| comparison.test | COMPILE | 0.110011 | 0.274047 | 0.328730 | — | — | — |
| contains.test | COMPILE | 0.134021 | 0.336803 | 0.397308 | — | — | — |
| copy.test | COMPILE | 0.162377 | 0.403969 | 0.469266 | — | — | — |
| copy_if.test | COMPILE | 0.143278 | 0.359598 | 0.429063 | — | — | — |
| count.test | COMPILE | 0.134689 | 0.323276 | 0.398229 | — | — | — |
| count_if.test | COMPILE | 0.143208 | 0.351634 | 0.416230 | — | — | — |
| deque.test | COMPILE | 0.136345 | 0.336440 | 0.393630 | — | — | — |
| distance.test | COMPILE | 0.127338 | 0.305629 | 0.371290 | — | — | — |
| empty.test | COMPILE | 0.109509 | 0.265596 | 0.323231 | — | — | — |
| equal.test | COMPILE | 0.131326 | 0.322898 | 0.372656 | — | — | — |
| erase.test | COMPILE | 0.146697 | 0.363787 | 0.435249 | — | — | — |
| erase_range.test | COMPILE | 0.140762 | 0.348227 | 0.414139 | — | — | — |
| eval_if.test | COMPILE | 0.105453 | 0.249171 | 0.304500 | — | — | — |
| filter_view.test | COMPILE | 0.140958 | 0.351128 | 0.410973 | — | — | — |
| find.test | COMPILE | 0.136244 | 0.333808 | 0.400371 | — | — | — |
| find_if.test | COMPILE | 0.140262 | 0.344084 | 0.410526 | — | — | — |
| fold.test | COMPILE | 0.144989 | 0.357376 | 0.434358 | — | — | — |
| for_each.test | RUN | 0.218733 | 0.528343 | 0.667335 | 0.001240 | 0.001377 | 0.001192 |
| front.test | COMPILE | 0.115490 | 0.285636 | 0.340983 | — | — | — |
| get_tag_def.test | COMPILE | 0.104157 | 0.249888 | 0.297382 | — | — | — |
| has_xxx.test | COMPILE | 0.110945 | 0.256884 | 0.334708 | — | — | — |
| identity.test | COMPILE | 0.116966 | 0.280643 | 0.325260 | — | — | — |
| if.test | COMPILE | 0.102556 | 0.245507 | 0.296253 | — | — | — |
| index_of.test | COMPILE | 0.133187 | 0.315617 | 0.373251 | — | — | — |
| inherit.test | COMPILE | 0.105190 | 0.250972 | 0.303562 | — | — | — |
| insert.test | COMPILE | 0.151721 | 0.380854 | 0.451568 | — | — | — |
| insert_range.test | COMPILE | 0.203387 | 0.515239 | 0.647317 | — | — | — |
| int.test | RUN | 0.111807 | 0.272924 | 0.323908 | 0.001299 | 0.001357 | 0.001142 |
| char.test | RUN | 0.110517 | 0.284703 | 0.328799 | 0.001273 | 0.001234 | 0.001098 |
| char_unsigned.test | RUN | 0.111032 | 0.277643 | 0.322835 | 0.001312 | 0.001372 | 0.001241 |
| integral_c.test | RUN | 0.119910 | 0.360007 | 0.413704 | 0.001296 | 0.001165 | 0.001267 |
| integral_c_unsigned.test | RUN | 0.123781 | 0.349783 | 0.405910 | 0.001281 | 0.001321 | 0.001210 |
| is_placeholder.test | COMPILE | 0.104856 | 0.250995 | 0.290273 | — | — | — |
| is_sequence.test | COMPILE | 0.123010 | 0.307234 | 0.358699 | — | — | — |
| iterator_tags.test | COMPILE | 0.108094 | 0.256875 | 0.302085 | — | — | — |
| joint_view.test | COMPILE | 0.138708 | 0.345197 | 0.409038 | — | — | — |
| lambda.test | COMPILE | 0.124610 | 0.321797 | 0.390864 | — | — | — |
| lambda_args.test | COMPILE | 0.123367 | 0.299495 | 0.391688 | — | — | — |
| list.test | COMPILE | 0.128131 | 0.315883 | 0.371363 | — | — | — |
| list_c.test | COMPILE | 0.127471 | 0.312590 | 0.388132 | — | — | — |
| logical.test | COMPILE | 0.102805 | 0.251754 | 0.291793 | — | — | — |
| lower_bound.test | COMPILE | 0.133125 | 0.318167 | 0.387375 | — | — | — |
| map.test | COMPILE | 0.155305 | 0.399565 | 0.476644 | — | — | — |
| max_element.test | COMPILE | 0.126539 | 0.301705 | 0.364174 | — | — | — |
| min_max.test | COMPILE | 0.107893 | 0.263831 | 0.310901 | — | — | — |
| multiset.test | COMPILE | 0.135122 | 0.339342 | 0.402510 | — | — | — |
| next.test | COMPILE | 0.101882 | 0.244949 | 0.295672 | — | — | — |
| no_has_xxx.test | COMPILE | 0.112220 | 0.259360 | 0.325315 | — | — | — |
| numeric_ops.test | COMPILE | 0.121034 | 0.302989 | 0.348580 | — | — | — |
| pair_view.test | COMPILE | 0.140238 | 0.341749 | 0.409930 | — | — | — |
| partition.test | COMPILE | 0.151866 | 0.373760 | 0.440835 | — | — | — |
| pop_front.test | COMPILE | 0.126178 | 0.306796 | 0.358376 | — | — | — |
| push_back.test | COMPILE | 0.107438 | 0.257510 | 0.303863 | — | — | — |
| push_front.test | COMPILE | 0.125706 | 0.312103 | 0.362930 | — | — | — |
| quote.test | COMPILE | 0.103484 | 0.248777 | 0.296259 | — | — | — |
| range_c.test | COMPILE | 0.131810 | 0.327151 | 0.379242 | — | — | — |
| remove.test | COMPILE | 0.138335 | 0.343320 | 0.395259 | — | — | — |
| remove_if.test | COMPILE | 0.141758 | 0.357750 | 0.413235 | — | — | — |
| replace.test | COMPILE | 0.149729 | 0.386082 | 0.444939 | — | — | — |
| replace_if.test | COMPILE | 0.154427 | 0.390483 | 0.450109 | — | — | — |
| reverse.test | COMPILE | 0.146001 | 0.364821 | 0.423539 | — | — | — |
| same_as.test | COMPILE | 0.107258 | 0.268180 | 0.318140 | — | — | — |
| set.test | COMPILE | 0.192639 | 0.506878 | 0.628860 | — | — | — |
| set_c.test | COMPILE | 0.144161 | 0.350502 | 0.427546 | — | — | — |
| single_view.test | COMPILE | 0.127937 | 0.326880 | 0.373151 | — | — | — |
| size.test | COMPILE | 0.124117 | 0.299281 | 0.351014 | — | — | — |
| size_t.test | RUN | 0.111068 | 0.277201 | 0.325355 | 0.001175 | 0.001345 | 0.001190 |
| sizeof.test | COMPILE | 0.104211 | 0.244792 | 0.287734 | — | — | — |
| sort.test | COMPILE | 0.160301 | 0.399830 | 0.472533 | — | — | — |
| stable_partition.test | COMPILE | 0.154293 | 0.384176 | 0.434572 | — | — | — |
| transform.test | COMPILE | 0.161240 | 0.406942 | 0.481164 | — | — | — |
| transform_view.test | COMPILE | 0.132271 | 0.327903 | 0.380590 | — | — | — |
| unique.test | COMPILE | 0.138325 | 0.345979 | 0.401687 | — | — | — |
| unpack_args.test | COMPILE | 0.131635 | 0.317274 | 0.372197 | — | — | — |
| upper_bound.test | COMPILE | 0.132516 | 0.316218 | 0.381974 | — | — | — |
| vector.test | COMPILE | 0.150700 | 0.389110 | 0.443278 | — | — | — |
| vector_c.test | COMPILE | 0.136594 | 0.321431 | 0.394854 | — | — | — |
| zip_view.test | COMPILE | 0.185592 | 0.471701 | 0.563356 | — | — | — |
| string.test | RUN | 0.284180 | 0.966903 | 0.844886 | 0.000997 | 0.000919 | 0.000909 |
| issue_69.test | RUN | 0.012585 | 0.034430 | 0.037482 | 0.000466 | 0.000471 | 0.001178 |
| issue_84.test | RUN | 0.022956 | 0.069415 | 0.072955 | 0.000415 | 0.000407 | 0.000885 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.998×, 1.001× | 0.997× |
| clang | 1.113×† | 1.085×, 1.141× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000792s | 0.000822s | 0.000813s | byte equality observed |
| char.test | 10 | 0.000825s | 0.000837s | 0.000822s | byte equality observed |
| char_unsigned.test | 10 | 0.000819s | 0.000795s | 0.000799s | byte equality observed |
| for_each.test | 10 | 0.000839s | 0.000833s | 0.000803s | byte equality observed |
| int.test | 10 | 0.000810s | 0.000807s | 0.000839s | byte equality observed |
| integral_c.test | 10 | 0.000788s | 0.000812s | 0.000821s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000806s | 0.000800s | 0.000811s | byte equality observed |
| issue_69.test | 10 | 0.000383s | 0.000382s | 0.000813s | byte equality observed |
| issue_84.test | 10 | 0.000366s | 0.000374s | 0.000804s | byte equality observed |
| size_t.test | 10 | 0.000804s | 0.000785s | 0.000815s | byte equality observed |
| string.test | 10 | 0.000815s | 0.000816s | 0.000816s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
