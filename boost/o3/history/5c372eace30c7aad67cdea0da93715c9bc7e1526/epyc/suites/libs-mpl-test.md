# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.253606 | 0.780855 | 0.745400 | — | — | — |
| largest_int.test | COMPILE | 0.099854 | 0.221935 | 0.254199 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012598 | 0.031644 | 0.033913 | — | — | — |
| template_arity.test | COMPILE | 0.098205 | 0.218906 | 0.251910 | — | — | — |
| is_seq.test | COMPILE | 0.004462 | 0.012069 | 0.023798 | — | — | — |
| token_equal.test | COMPILE | 0.004434 | 0.011757 | 0.023937 | — | — | — |
| advance.test | COMPILE | 0.107223 | 0.249214 | 0.308401 | — | — | — |
| always.test | COMPILE | 0.111275 | 0.245362 | 0.296505 | — | — | — |
| apply.test | COMPILE | 0.116555 | 0.265704 | 0.326971 | — | — | — |
| apply_wrap.test | COMPILE | 0.102378 | 0.223804 | 0.284839 | — | — | — |
| arithmetic.test | COMPILE | 0.109417 | 0.254361 | 0.309994 | — | — | — |
| as_sequence.test | COMPILE | 0.115478 | 0.270659 | 0.315361 | — | — | — |
| assert.test | COMPILE | 0.028058 | 0.056486 | 0.069138 | — | — | — |
| at.test | COMPILE | 0.115359 | 0.267488 | 0.324320 | — | — | — |
| back.test | COMPILE | 0.108531 | 0.258707 | 0.306106 | — | — | — |
| bind.test | COMPILE | 0.107932 | 0.250448 | 0.295881 | — | — | — |
| bitwise.test | COMPILE | 0.106929 | 0.247905 | 0.294488 | — | — | — |
| bool.test | RUN | 0.103423 | 0.224631 | 0.266318 | 0.001562 | 0.001500 | 0.001607 |
| comparison.test | COMPILE | 0.108022 | 0.255644 | 0.290865 | — | — | — |
| contains.test | COMPILE | 0.128670 | 0.311122 | 0.348828 | — | — | — |
| copy.test | COMPILE | 0.151278 | 0.367283 | 0.440233 | — | — | — |
| copy_if.test | COMPILE | 0.135594 | 0.323698 | 0.382834 | — | — | — |
| count.test | COMPILE | 0.130546 | 0.304767 | 0.361668 | — | — | — |
| count_if.test | COMPILE | 0.135747 | 0.315051 | 0.376583 | — | — | — |
| deque.test | COMPILE | 0.129948 | 0.309802 | 0.352281 | — | — | — |
| distance.test | COMPILE | 0.122238 | 0.281378 | 0.313519 | — | — | — |
| empty.test | COMPILE | 0.107537 | 0.250085 | 0.281318 | — | — | — |
| equal.test | COMPILE | 0.123222 | 0.286621 | 0.328854 | — | — | — |
| erase.test | COMPILE | 0.141153 | 0.337513 | 0.383664 | — | — | — |
| erase_range.test | COMPILE | 0.134622 | 0.323997 | 0.359420 | — | — | — |
| eval_if.test | COMPILE | 0.102307 | 0.229104 | 0.267407 | — | — | — |
| filter_view.test | COMPILE | 0.135140 | 0.312415 | 0.363894 | — | — | — |
| find.test | COMPILE | 0.131685 | 0.311829 | 0.349129 | — | — | — |
| find_if.test | COMPILE | 0.133991 | 0.308188 | 0.356480 | — | — | — |
| fold.test | COMPILE | 0.139006 | 0.330501 | 0.378406 | — | — | — |
| for_each.test | RUN | 0.206036 | 0.464885 | 0.592767 | 0.001629 | 0.001384 | 0.001421 |
| front.test | COMPILE | 0.110238 | 0.263420 | 0.292339 | — | — | — |
| get_tag_def.test | COMPILE | 0.101459 | 0.220711 | 0.276472 | — | — | — |
| has_xxx.test | COMPILE | 0.111448 | 0.244119 | 0.298842 | — | — | — |
| identity.test | COMPILE | 0.114791 | 0.252680 | 0.304459 | — | — | — |
| if.test | COMPILE | 0.103824 | 0.229526 | 0.261270 | — | — | — |
| index_of.test | COMPILE | 0.126910 | 0.293204 | 0.341036 | — | — | — |
| inherit.test | COMPILE | 0.103733 | 0.233010 | 0.274666 | — | — | — |
| insert.test | COMPILE | 0.144109 | 0.335153 | 0.413461 | — | — | — |
| insert_range.test | COMPILE | 0.199373 | 0.451303 | 0.565905 | — | — | — |
| int.test | RUN | 0.105479 | 0.247338 | 0.295081 | 0.001571 | 0.001324 | 0.001230 |
| char.test | RUN | 0.111708 | 0.252495 | 0.287288 | 0.001259 | 0.001566 | 0.001404 |
| char_unsigned.test | RUN | 0.105654 | 0.251754 | 0.285057 | 0.001612 | 0.001660 | 0.001501 |
| integral_c.test | RUN | 0.118217 | 0.316601 | 0.359586 | 0.001359 | 0.001455 | 0.001593 |
| integral_c_unsigned.test | RUN | 0.118591 | 0.310650 | 0.336899 | 0.001536 | 0.001488 | 0.001549 |
| is_placeholder.test | COMPILE | 0.104448 | 0.226521 | 0.269583 | — | — | — |
| is_sequence.test | COMPILE | 0.120517 | 0.278069 | 0.312959 | — | — | — |
| iterator_tags.test | COMPILE | 0.103856 | 0.229934 | 0.271914 | — | — | — |
| joint_view.test | COMPILE | 0.133248 | 0.308350 | 0.348412 | — | — | — |
| lambda.test | COMPILE | 0.123907 | 0.285969 | 0.335472 | — | — | — |
| lambda_args.test | COMPILE | 0.121211 | 0.269419 | 0.332170 | — | — | — |
| list.test | COMPILE | 0.122238 | 0.288958 | 0.327242 | — | — | — |
| list_c.test | COMPILE | 0.122746 | 0.286555 | 0.349791 | — | — | — |
| logical.test | COMPILE | 0.101586 | 0.227369 | 0.275195 | — | — | — |
| lower_bound.test | COMPILE | 0.129160 | 0.287375 | 0.341825 | — | — | — |
| map.test | COMPILE | 0.146540 | 0.363154 | 0.432089 | — | — | — |
| max_element.test | COMPILE | 0.121259 | 0.268022 | 0.335545 | — | — | — |
| min_max.test | COMPILE | 0.104730 | 0.244910 | 0.292676 | — | — | — |
| multiset.test | COMPILE | 0.130350 | 0.317420 | 0.380272 | — | — | — |
| next.test | COMPILE | 0.101490 | 0.225496 | 0.281006 | — | — | — |
| no_has_xxx.test | COMPILE | 0.108128 | 0.237484 | 0.303700 | — | — | — |
| numeric_ops.test | COMPILE | 0.116720 | 0.277458 | 0.331708 | — | — | — |
| pair_view.test | COMPILE | 0.134754 | 0.310709 | 0.378601 | — | — | — |
| partition.test | COMPILE | 0.143737 | 0.338984 | 0.417277 | — | — | — |
| pop_front.test | COMPILE | 0.119467 | 0.281328 | 0.318920 | — | — | — |
| push_back.test | COMPILE | 0.103320 | 0.236295 | 0.278664 | — | — | — |
| push_front.test | COMPILE | 0.118045 | 0.276810 | 0.312812 | — | — | — |
| quote.test | COMPILE | 0.101322 | 0.226193 | 0.272036 | — | — | — |
| range_c.test | COMPILE | 0.125543 | 0.299868 | 0.338900 | — | — | — |
| remove.test | COMPILE | 0.130021 | 0.309330 | 0.359728 | — | — | — |
| remove_if.test | COMPILE | 0.134260 | 0.320296 | 0.399059 | — | — | — |
| replace.test | COMPILE | 0.141501 | 0.344335 | 0.421340 | — | — | — |
| replace_if.test | COMPILE | 0.142195 | 0.355508 | 0.428814 | — | — | — |
| reverse.test | COMPILE | 0.136507 | 0.332902 | 0.409904 | — | — | — |
| same_as.test | COMPILE | 0.108573 | 0.249607 | 0.312574 | — | — | — |
| set.test | COMPILE | 0.179891 | 0.446559 | 0.579934 | — | — | — |
| set_c.test | COMPILE | 0.135723 | 0.320851 | 0.391738 | — | — | — |
| single_view.test | COMPILE | 0.122709 | 0.288114 | 0.356869 | — | — | — |
| size.test | COMPILE | 0.118959 | 0.279490 | 0.325315 | — | — | — |
| size_t.test | RUN | 0.107449 | 0.253410 | 0.290951 | 0.001472 | 0.001630 | 0.001613 |
| sizeof.test | COMPILE | 0.099838 | 0.218634 | 0.257673 | — | — | — |
| sort.test | COMPILE | 0.157233 | 0.366127 | 0.413926 | — | — | — |
| stable_partition.test | COMPILE | 0.144140 | 0.342738 | 0.403800 | — | — | — |
| transform.test | COMPILE | 0.152448 | 0.368692 | 0.441285 | — | — | — |
| transform_view.test | COMPILE | 0.125318 | 0.295690 | 0.343677 | — | — | — |
| unique.test | COMPILE | 0.132171 | 0.312156 | 0.363359 | — | — | — |
| unpack_args.test | COMPILE | 0.125225 | 0.290927 | 0.335912 | — | — | — |
| upper_bound.test | COMPILE | 0.127467 | 0.290304 | 0.343222 | — | — | — |
| vector.test | COMPILE | 0.142485 | 0.343457 | 0.404098 | — | — | — |
| vector_c.test | COMPILE | 0.128547 | 0.295660 | 0.363656 | — | — | — |
| zip_view.test | COMPILE | 0.176556 | 0.427668 | 0.505631 | — | — | — |
| string.test | RUN | 0.263141 | 0.858480 | 0.746458 | 0.001275 | 0.001128 | 0.001081 |
| issue_69.test | RUN | 0.014383 | 0.039285 | 0.040548 | 0.000483 | 0.000587 | 0.001435 |
| issue_84.test | RUN | 0.032018 | 0.069272 | 0.071241 | 0.000476 | 0.000454 | 0.001144 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.027× | 1.026×, 1.029× | 1.009× |
| clang | 1.090× | 1.096×, 1.084× | 1.028× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000894s | 0.000944s | 0.000877s | byte equality observed |
| char.test | 10 | 0.000891s | 0.000940s | 0.000890s | byte equality observed |
| char_unsigned.test | 10 | 0.000901s | 0.000941s | 0.000845s | byte equality observed |
| for_each.test | 10 | 0.000898s | 0.000957s | 0.000885s | byte equality observed |
| int.test | 10 | 0.000892s | 0.000963s | 0.000856s | byte equality observed |
| integral_c.test | 10 | 0.000882s | 0.000941s | 0.000852s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000910s | 0.000965s | 0.000886s | byte equality observed |
| issue_69.test | 10 | 0.000441s | 0.000458s | 0.000844s | byte equality observed |
| issue_84.test | 10 | 0.000423s | 0.000458s | 0.000841s | byte equality observed |
| size_t.test | 10 | 0.000931s | 0.000963s | 0.000885s | byte equality observed |
| string.test | 10 | 0.000916s | 0.000967s | 0.000892s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
