# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.242893 | 0.742660 | 0.729294 | — | — | — |
| largest_int.test | COMPILE | 0.097282 | 0.211386 | 0.247204 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012274 | 0.029556 | 0.031697 | — | — | — |
| template_arity.test | COMPILE | 0.098125 | 0.207283 | 0.240507 | — | — | — |
| is_seq.test | COMPILE | 0.003990 | 0.011149 | 0.022952 | — | — | — |
| token_equal.test | COMPILE | 0.003882 | 0.011487 | 0.022623 | — | — | — |
| advance.test | COMPILE | 0.101917 | 0.234466 | 0.278426 | — | — | — |
| always.test | COMPILE | 0.101812 | 0.229086 | 0.291338 | — | — | — |
| apply.test | COMPILE | 0.113006 | 0.251378 | 0.305674 | — | — | — |
| apply_wrap.test | COMPILE | 0.091559 | 0.212340 | 0.276234 | — | — | — |
| arithmetic.test | COMPILE | 0.106041 | 0.238541 | 0.280263 | — | — | — |
| as_sequence.test | COMPILE | 0.116515 | 0.264885 | 0.312896 | — | — | — |
| assert.test | COMPILE | 0.026843 | 0.052350 | 0.064194 | — | — | — |
| at.test | COMPILE | 0.113727 | 0.261163 | 0.305936 | — | — | — |
| back.test | COMPILE | 0.107587 | 0.252473 | 0.294688 | — | — | — |
| bind.test | COMPILE | 0.106300 | 0.249192 | 0.280331 | — | — | — |
| bitwise.test | COMPILE | 0.106422 | 0.253913 | 0.294718 | — | — | — |
| bool.test | RUN | 0.099933 | 0.231924 | 0.265818 | 0.001406 | 0.001568 | 0.001465 |
| comparison.test | COMPILE | 0.106598 | 0.259338 | 0.283144 | — | — | — |
| contains.test | COMPILE | 0.123948 | 0.325342 | 0.331266 | — | — | — |
| copy.test | COMPILE | 0.151487 | 0.369910 | 0.424562 | — | — | — |
| copy_if.test | COMPILE | 0.133186 | 0.326247 | 0.373188 | — | — | — |
| count.test | COMPILE | 0.132011 | 0.300743 | 0.354523 | — | — | — |
| count_if.test | COMPILE | 0.135906 | 0.314195 | 0.374055 | — | — | — |
| deque.test | COMPILE | 0.134358 | 0.306679 | 0.351030 | — | — | — |
| distance.test | COMPILE | 0.121104 | 0.278739 | 0.319680 | — | — | — |
| empty.test | COMPILE | 0.105908 | 0.248504 | 0.290359 | — | — | — |
| equal.test | COMPILE | 0.123041 | 0.296976 | 0.323710 | — | — | — |
| erase.test | COMPILE | 0.138891 | 0.340624 | 0.388638 | — | — | — |
| erase_range.test | COMPILE | 0.134197 | 0.316942 | 0.366348 | — | — | — |
| eval_if.test | COMPILE | 0.099544 | 0.233484 | 0.274229 | — | — | — |
| filter_view.test | COMPILE | 0.129983 | 0.311741 | 0.366815 | — | — | — |
| find.test | COMPILE | 0.132343 | 0.288443 | 0.352285 | — | — | — |
| find_if.test | COMPILE | 0.133572 | 0.301791 | 0.358774 | — | — | — |
| fold.test | COMPILE | 0.137764 | 0.316466 | 0.393856 | — | — | — |
| for_each.test | RUN | 0.201295 | 0.464044 | 0.624594 | 0.001359 | 0.001664 | 0.001416 |
| front.test | COMPILE | 0.107630 | 0.262477 | 0.349028 | — | — | — |
| get_tag_def.test | COMPILE | 0.103000 | 0.227662 | 0.287004 | — | — | — |
| has_xxx.test | COMPILE | 0.114304 | 0.233245 | 0.293752 | — | — | — |
| identity.test | COMPILE | 0.110622 | 0.256001 | 0.279744 | — | — | — |
| if.test | COMPILE | 0.099275 | 0.219720 | 0.254896 | — | — | — |
| index_of.test | COMPILE | 0.124452 | 0.292400 | 0.324502 | — | — | — |
| inherit.test | COMPILE | 0.103468 | 0.225433 | 0.265355 | — | — | — |
| insert.test | COMPILE | 0.146992 | 0.333170 | 0.398591 | — | — | — |
| insert_range.test | COMPILE | 0.189835 | 0.439289 | 0.563288 | — | — | — |
| int.test | RUN | 0.105354 | 0.241030 | 0.289149 | 0.001437 | 0.001549 | 0.001120 |
| char.test | RUN | 0.104890 | 0.247008 | 0.276582 | 0.001196 | 0.001223 | 0.001332 |
| char_unsigned.test | RUN | 0.108218 | 0.248325 | 0.275715 | 0.001452 | 0.001558 | 0.002643 |
| integral_c.test | RUN | 0.115055 | 0.309060 | 0.392037 | 0.001404 | 0.001404 | 0.001430 |
| integral_c_unsigned.test | RUN | 0.115099 | 0.301233 | 0.404795 | 0.001507 | 0.001472 | 0.001174 |
| is_placeholder.test | COMPILE | 0.100594 | 0.222391 | 0.270063 | — | — | — |
| is_sequence.test | COMPILE | 0.119157 | 0.268260 | 0.348003 | — | — | — |
| iterator_tags.test | COMPILE | 0.102054 | 0.219282 | 0.304476 | — | — | — |
| joint_view.test | COMPILE | 0.130480 | 0.299998 | 0.356558 | — | — | — |
| lambda.test | COMPILE | 0.121947 | 0.275542 | 0.332595 | — | — | — |
| lambda_args.test | COMPILE | 0.116571 | 0.258984 | 0.325583 | — | — | — |
| list.test | COMPILE | 0.119366 | 0.275556 | 0.334133 | — | — | — |
| list_c.test | COMPILE | 0.119627 | 0.264437 | 0.403393 | — | — | — |
| logical.test | COMPILE | 0.101463 | 0.215740 | 0.306096 | — | — | — |
| lower_bound.test | COMPILE | 0.127523 | 0.279074 | 0.384821 | — | — | — |
| map.test | COMPILE | 0.146918 | 0.342695 | 0.478933 | — | — | — |
| max_element.test | COMPILE | 0.120386 | 0.273611 | 0.325842 | — | — | — |
| min_max.test | COMPILE | 0.103789 | 0.228032 | 0.288167 | — | — | — |
| multiset.test | COMPILE | 0.126676 | 0.306853 | 0.348185 | — | — | — |
| next.test | COMPILE | 0.099440 | 0.215660 | 0.267193 | — | — | — |
| no_has_xxx.test | COMPILE | 0.110657 | 0.231486 | 0.304285 | — | — | — |
| numeric_ops.test | COMPILE | 0.124438 | 0.255086 | 0.335606 | — | — | — |
| pair_view.test | COMPILE | 0.146861 | 0.304307 | 0.370378 | — | — | — |
| partition.test | COMPILE | 0.155148 | 0.324833 | 0.407808 | — | — | — |
| pop_front.test | COMPILE | 0.128723 | 0.268983 | 0.336393 | — | — | — |
| push_back.test | COMPILE | 0.109398 | 0.221042 | 0.285994 | — | — | — |
| push_front.test | COMPILE | 0.126986 | 0.274420 | 0.329085 | — | — | — |
| quote.test | COMPILE | 0.106086 | 0.221821 | 0.275790 | — | — | — |
| range_c.test | COMPILE | 0.131854 | 0.294525 | 0.348549 | — | — | — |
| remove.test | COMPILE | 0.138734 | 0.309225 | 0.356425 | — | — | — |
| remove_if.test | COMPILE | 0.144322 | 0.319200 | 0.386045 | — | — | — |
| replace.test | COMPILE | 0.150322 | 0.352553 | 0.410758 | — | — | — |
| replace_if.test | COMPILE | 0.149384 | 0.360292 | 0.415408 | — | — | — |
| reverse.test | COMPILE | 0.142680 | 0.330643 | 0.392219 | — | — | — |
| same_as.test | COMPILE | 0.111151 | 0.234815 | 0.285290 | — | — | — |
| set.test | COMPILE | 0.182629 | 0.431963 | 0.553480 | — | — | — |
| set_c.test | COMPILE | 0.138857 | 0.300477 | 0.369542 | — | — | — |
| single_view.test | COMPILE | 0.126151 | 0.277001 | 0.336717 | — | — | — |
| size.test | COMPILE | 0.120149 | 0.268006 | 0.316828 | — | — | — |
| size_t.test | RUN | 0.109411 | 0.243201 | 0.300328 | 0.001505 | 0.001486 | 0.001534 |
| sizeof.test | COMPILE | 0.103642 | 0.213089 | 0.268842 | — | — | — |
| sort.test | COMPILE | 0.156655 | 0.348960 | 0.420769 | — | — | — |
| stable_partition.test | COMPILE | 0.149602 | 0.334470 | 0.396142 | — | — | — |
| transform.test | COMPILE | 0.161205 | 0.347430 | 0.414366 | — | — | — |
| transform_view.test | COMPILE | 0.132433 | 0.284680 | 0.333097 | — | — | — |
| unique.test | COMPILE | 0.141145 | 0.294769 | 0.349287 | — | — | — |
| unpack_args.test | COMPILE | 0.130859 | 0.276142 | 0.325694 | — | — | — |
| upper_bound.test | COMPILE | 0.133988 | 0.280988 | 0.330961 | — | — | — |
| vector.test | COMPILE | 0.141805 | 0.339754 | 0.390306 | — | — | — |
| vector_c.test | COMPILE | 0.126161 | 0.274480 | 0.349633 | — | — | — |
| zip_view.test | COMPILE | 0.165019 | 0.409352 | 0.485631 | — | — | — |
| string.test | RUN | 0.239697 | 0.819343 | 0.724777 | 0.001063 | 0.001052 | 0.001064 |
| issue_69.test | RUN | 0.012922 | 0.037468 | 0.038370 | 0.000539 | 0.000461 | 0.001046 |
| issue_84.test | RUN | 0.030860 | 0.064924 | 0.069057 | 0.000503 | 0.000468 | 0.001118 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.020× | 1.023×, 1.017× | 1.000× |
| clang | 1.106× | 1.105×, 1.107× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000858s | 0.000868s | 0.000862s | byte equality observed |
| char.test | 10 | 0.000850s | 0.000860s | 0.000898s | byte equality observed |
| char_unsigned.test | 10 | 0.000850s | 0.000868s | 0.000844s | byte equality observed |
| for_each.test | 10 | 0.000860s | 0.000883s | 0.000865s | byte equality observed |
| int.test | 10 | 0.000864s | 0.000868s | 0.000873s | byte equality observed |
| integral_c.test | 10 | 0.000860s | 0.000863s | 0.000872s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000852s | 0.000882s | 0.000866s | byte equality observed |
| issue_69.test | 10 | 0.000406s | 0.000418s | 0.000853s | byte equality observed |
| issue_84.test | 10 | 0.000407s | 0.000417s | 0.000851s | byte equality observed |
| size_t.test | 10 | 0.000860s | 0.000879s | 0.000863s | byte equality observed |
| string.test | 10 | 0.000838s | 0.000872s | 0.000877s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
