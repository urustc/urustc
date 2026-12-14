# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.278143 | 0.822441 | 0.809537 | — | — | — |
| largest_int.test | COMPILE | 0.092392 | 0.243223 | 0.297865 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011638 | 0.028305 | 0.033104 | — | — | — |
| template_arity.test | COMPILE | 0.095685 | 0.239872 | 0.300902 | — | — | — |
| is_seq.test | COMPILE | 0.003418 | 0.009254 | 0.021722 | — | — | — |
| token_equal.test | COMPILE | 0.003375 | 0.009914 | 0.022255 | — | — | — |
| advance.test | COMPILE | 0.101438 | 0.257334 | 0.315888 | — | — | — |
| always.test | COMPILE | 0.105461 | 0.263055 | 0.335671 | — | — | — |
| apply.test | COMPILE | 0.108860 | 0.284940 | 0.350486 | — | — | — |
| apply_wrap.test | COMPILE | 0.096860 | 0.234467 | 0.294621 | — | — | — |
| arithmetic.test | COMPILE | 0.105779 | 0.269683 | 0.334708 | — | — | — |
| as_sequence.test | COMPILE | 0.113706 | 0.291816 | 0.351496 | — | — | — |
| assert.test | COMPILE | 0.025634 | 0.054753 | 0.065432 | — | — | — |
| at.test | COMPILE | 0.111866 | 0.288670 | 0.351532 | — | — | — |
| back.test | COMPILE | 0.107242 | 0.275648 | 0.331942 | — | — | — |
| bind.test | COMPILE | 0.104502 | 0.266475 | 0.325987 | — | — | — |
| bitwise.test | COMPILE | 0.105755 | 0.272267 | 0.330062 | — | — | — |
| bool.test | RUN | 0.095251 | 0.235396 | 0.303034 | 0.001223 | 0.001267 | 0.001219 |
| comparison.test | COMPILE | 0.107850 | 0.270250 | 0.330378 | — | — | — |
| contains.test | COMPILE | 0.121825 | 0.314175 | 0.393770 | — | — | — |
| copy.test | COMPILE | 0.148746 | 0.394984 | 0.479120 | — | — | — |
| copy_if.test | COMPILE | 0.135805 | 0.354133 | 0.430186 | — | — | — |
| count.test | COMPILE | 0.127765 | 0.318069 | 0.405608 | — | — | — |
| count_if.test | COMPILE | 0.133512 | 0.340651 | 0.417549 | — | — | — |
| deque.test | COMPILE | 0.124486 | 0.327490 | 0.402244 | — | — | — |
| distance.test | COMPILE | 0.116623 | 0.300864 | 0.372711 | — | — | — |
| empty.test | COMPILE | 0.099549 | 0.269109 | 0.327647 | — | — | — |
| equal.test | COMPILE | 0.114518 | 0.303055 | 0.374460 | — | — | — |
| erase.test | COMPILE | 0.141504 | 0.360294 | 0.436300 | — | — | — |
| erase_range.test | COMPILE | 0.130733 | 0.346529 | 0.418073 | — | — | — |
| eval_if.test | COMPILE | 0.095525 | 0.245301 | 0.303250 | — | — | — |
| filter_view.test | COMPILE | 0.127672 | 0.336997 | 0.412348 | — | — | — |
| find.test | COMPILE | 0.125719 | 0.328323 | 0.400064 | — | — | — |
| find_if.test | COMPILE | 0.132637 | 0.338072 | 0.406267 | — | — | — |
| fold.test | COMPILE | 0.136612 | 0.350545 | 0.435545 | — | — | — |
| for_each.test | RUN | 0.199296 | 0.509684 | 0.673689 | 0.001173 | 0.001197 | 0.001290 |
| front.test | COMPILE | 0.103652 | 0.276471 | 0.337653 | — | — | — |
| get_tag_def.test | COMPILE | 0.096306 | 0.248610 | 0.290215 | — | — | — |
| has_xxx.test | COMPILE | 0.104613 | 0.253308 | 0.332672 | — | — | — |
| identity.test | COMPILE | 0.105989 | 0.265586 | 0.324354 | — | — | — |
| if.test | COMPILE | 0.095391 | 0.237742 | 0.295519 | — | — | — |
| index_of.test | COMPILE | 0.120930 | 0.310911 | 0.375472 | — | — | — |
| inherit.test | COMPILE | 0.096018 | 0.246124 | 0.306077 | — | — | — |
| insert.test | COMPILE | 0.143260 | 0.367268 | 0.452714 | — | — | — |
| insert_range.test | COMPILE | 0.190867 | 0.495985 | 0.638756 | — | — | — |
| int.test | RUN | 0.100587 | 0.269204 | 0.331684 | 0.001154 | 0.001327 | 0.001047 |
| char.test | RUN | 0.106881 | 0.273803 | 0.328946 | 0.001098 | 0.001063 | 0.001059 |
| char_unsigned.test | RUN | 0.105886 | 0.263296 | 0.330413 | 0.001219 | 0.001196 | 0.001290 |
| integral_c.test | RUN | 0.115711 | 0.345282 | 0.401861 | 0.001157 | 0.001143 | 0.001165 |
| integral_c_unsigned.test | RUN | 0.111539 | 0.344069 | 0.403382 | 0.001224 | 0.001098 | 0.001240 |
| is_placeholder.test | COMPILE | 0.104619 | 0.244019 | 0.301479 | — | — | — |
| is_sequence.test | COMPILE | 0.121309 | 0.293540 | 0.353859 | — | — | — |
| iterator_tags.test | COMPILE | 0.097866 | 0.248782 | 0.302423 | — | — | — |
| joint_view.test | COMPILE | 0.130681 | 0.335318 | 0.407531 | — | — | — |
| lambda.test | COMPILE | 0.126113 | 0.309914 | 0.376653 | — | — | — |
| lambda_args.test | COMPILE | 0.115924 | 0.294311 | 0.380744 | — | — | — |
| list.test | COMPILE | 0.120136 | 0.306233 | 0.363919 | — | — | — |
| list_c.test | COMPILE | 0.119898 | 0.300896 | 0.376675 | — | — | — |
| logical.test | COMPILE | 0.100979 | 0.241314 | 0.295010 | — | — | — |
| lower_bound.test | COMPILE | 0.119335 | 0.313525 | 0.379966 | — | — | — |
| map.test | COMPILE | 0.149349 | 0.392690 | 0.476534 | — | — | — |
| max_element.test | COMPILE | 0.118086 | 0.293537 | 0.357359 | — | — | — |
| min_max.test | COMPILE | 0.099762 | 0.260735 | 0.314813 | — | — | — |
| multiset.test | COMPILE | 0.130691 | 0.337478 | 0.403637 | — | — | — |
| next.test | COMPILE | 0.099684 | 0.241592 | 0.297865 | — | — | — |
| no_has_xxx.test | COMPILE | 0.106403 | 0.262318 | 0.326276 | — | — | — |
| numeric_ops.test | COMPILE | 0.111927 | 0.295059 | 0.358749 | — | — | — |
| pair_view.test | COMPILE | 0.128193 | 0.332681 | 0.401497 | — | — | — |
| partition.test | COMPILE | 0.142095 | 0.365645 | 0.444280 | — | — | — |
| pop_front.test | COMPILE | 0.121446 | 0.305492 | 0.362024 | — | — | — |
| push_back.test | COMPILE | 0.101215 | 0.252345 | 0.310893 | — | — | — |
| push_front.test | COMPILE | 0.117082 | 0.301048 | 0.368832 | — | — | — |
| quote.test | COMPILE | 0.100462 | 0.239445 | 0.302270 | — | — | — |
| range_c.test | COMPILE | 0.124821 | 0.323266 | 0.381929 | — | — | — |
| remove.test | COMPILE | 0.130072 | 0.336058 | 0.401140 | — | — | — |
| remove_if.test | COMPILE | 0.128347 | 0.349114 | 0.424447 | — | — | — |
| replace.test | COMPILE | 0.143468 | 0.376412 | 0.450849 | — | — | — |
| replace_if.test | COMPILE | 0.147097 | 0.389712 | 0.451995 | — | — | — |
| reverse.test | COMPILE | 0.139310 | 0.356772 | 0.426063 | — | — | — |
| same_as.test | COMPILE | 0.102475 | 0.262933 | 0.322371 | — | — | — |
| set.test | COMPILE | 0.182594 | 0.492592 | 0.644795 | — | — | — |
| set_c.test | COMPILE | 0.133398 | 0.353500 | 0.415497 | — | — | — |
| single_view.test | COMPILE | 0.124626 | 0.315772 | 0.380290 | — | — | — |
| size.test | COMPILE | 0.119568 | 0.293592 | 0.358330 | — | — | — |
| size_t.test | RUN | 0.102543 | 0.274179 | 0.328537 | 0.001250 | 0.001136 | 0.001242 |
| sizeof.test | COMPILE | 0.098105 | 0.236911 | 0.292917 | — | — | — |
| sort.test | COMPILE | 0.153701 | 0.389745 | 0.482045 | — | — | — |
| stable_partition.test | COMPILE | 0.147171 | 0.374594 | 0.453585 | — | — | — |
| transform.test | COMPILE | 0.147886 | 0.403022 | 0.482233 | — | — | — |
| transform_view.test | COMPILE | 0.125795 | 0.314553 | 0.381741 | — | — | — |
| unique.test | COMPILE | 0.128073 | 0.335508 | 0.397977 | — | — | — |
| unpack_args.test | COMPILE | 0.121560 | 0.313188 | 0.364976 | — | — | — |
| upper_bound.test | COMPILE | 0.122864 | 0.316302 | 0.379297 | — | — | — |
| vector.test | COMPILE | 0.146801 | 0.378282 | 0.447592 | — | — | — |
| vector_c.test | COMPILE | 0.121404 | 0.305481 | 0.392987 | — | — | — |
| zip_view.test | COMPILE | 0.178036 | 0.475124 | 0.550020 | — | — | — |
| string.test | RUN | 0.276944 | 0.926281 | 0.861052 | 0.000838 | 0.000860 | 0.000840 |
| issue_69.test | RUN | 0.011974 | 0.035717 | 0.039259 | 0.000462 | 0.000502 | 0.001166 |
| issue_84.test | RUN | 0.028952 | 0.068246 | 0.074084 | 0.000394 | 0.000365 | 0.000903 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.005×, 1.008× | 1.021× |
| clang | 1.098× | 1.085×, 1.111× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000790s | 0.000767s | 0.000762s | byte equality observed |
| char.test | 10 | 0.000803s | 0.000781s | 0.000789s | byte equality observed |
| char_unsigned.test | 10 | 0.000778s | 0.000809s | 0.000781s | byte equality observed |
| for_each.test | 10 | 0.000793s | 0.000844s | 0.000796s | byte equality observed |
| int.test | 10 | 0.000783s | 0.000799s | 0.000786s | byte equality observed |
| integral_c.test | 10 | 0.000798s | 0.000797s | 0.000759s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000779s | 0.000788s | 0.000788s | byte equality observed |
| issue_69.test | 10 | 0.000360s | 0.000372s | 0.000758s | byte equality observed |
| issue_84.test | 10 | 0.000359s | 0.000367s | 0.000753s | byte equality observed |
| size_t.test | 10 | 0.000808s | 0.000789s | 0.000788s | byte equality observed |
| string.test | 10 | 0.000813s | 0.000812s | 0.000767s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
