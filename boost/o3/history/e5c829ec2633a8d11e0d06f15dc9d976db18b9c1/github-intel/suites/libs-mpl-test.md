# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.285241 | 0.862579 | 0.789464 | — | — | — |
| largest_int.test | COMPILE | 0.095212 | 0.236369 | 0.300661 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011732 | 0.029419 | 0.032723 | — | — | — |
| template_arity.test | COMPILE | 0.100336 | 0.233994 | 0.292923 | — | — | — |
| is_seq.test | COMPILE | 0.003418 | 0.010351 | 0.021422 | — | — | — |
| token_equal.test | COMPILE | 0.003447 | 0.010732 | 0.022075 | — | — | — |
| advance.test | COMPILE | 0.106462 | 0.269182 | 0.314598 | — | — | — |
| always.test | COMPILE | 0.111308 | 0.274183 | 0.324865 | — | — | — |
| apply.test | COMPILE | 0.115665 | 0.282880 | 0.344455 | — | — | — |
| apply_wrap.test | COMPILE | 0.100793 | 0.247776 | 0.289720 | — | — | — |
| arithmetic.test | COMPILE | 0.112335 | 0.273389 | 0.331795 | — | — | — |
| as_sequence.test | COMPILE | 0.119433 | 0.302048 | 0.349221 | — | — | — |
| assert.test | COMPILE | 0.026197 | 0.055775 | 0.061878 | — | — | — |
| at.test | COMPILE | 0.117164 | 0.297480 | 0.347902 | — | — | — |
| back.test | COMPILE | 0.112487 | 0.280310 | 0.330809 | — | — | — |
| bind.test | COMPILE | 0.109847 | 0.267558 | 0.321207 | — | — | — |
| bitwise.test | COMPILE | 0.111519 | 0.270119 | 0.324634 | — | — | — |
| bool.test | RUN | 0.100969 | 0.245647 | 0.296356 | 0.001182 | 0.001244 | 0.001141 |
| comparison.test | COMPILE | 0.109204 | 0.277132 | 0.323114 | — | — | — |
| contains.test | COMPILE | 0.131074 | 0.330390 | 0.384865 | — | — | — |
| copy.test | COMPILE | 0.156331 | 0.397093 | 0.461190 | — | — | — |
| copy_if.test | COMPILE | 0.140303 | 0.352830 | 0.420665 | — | — | — |
| count.test | COMPILE | 0.130983 | 0.324106 | 0.396037 | — | — | — |
| count_if.test | COMPILE | 0.139559 | 0.343725 | 0.404208 | — | — | — |
| deque.test | COMPILE | 0.132032 | 0.334373 | 0.390666 | — | — | — |
| distance.test | COMPILE | 0.125135 | 0.298222 | 0.367249 | — | — | — |
| empty.test | COMPILE | 0.106920 | 0.270506 | 0.323324 | — | — | — |
| equal.test | COMPILE | 0.129272 | 0.312885 | 0.367237 | — | — | — |
| erase.test | COMPILE | 0.145952 | 0.365528 | 0.427746 | — | — | — |
| erase_range.test | COMPILE | 0.136689 | 0.345777 | 0.413419 | — | — | — |
| eval_if.test | COMPILE | 0.103296 | 0.247587 | 0.296619 | — | — | — |
| filter_view.test | COMPILE | 0.137899 | 0.348246 | 0.400324 | — | — | — |
| find.test | COMPILE | 0.133205 | 0.330813 | 0.388286 | — | — | — |
| find_if.test | COMPILE | 0.137087 | 0.346663 | 0.395070 | — | — | — |
| fold.test | COMPILE | 0.141720 | 0.352156 | 0.432296 | — | — | — |
| for_each.test | RUN | 0.211265 | 0.525088 | 0.652773 | 0.001156 | 0.001192 | 0.001227 |
| front.test | COMPILE | 0.111509 | 0.282895 | 0.331306 | — | — | — |
| get_tag_def.test | COMPILE | 0.100068 | 0.242499 | 0.287136 | — | — | — |
| has_xxx.test | COMPILE | 0.109876 | 0.264428 | 0.325277 | — | — | — |
| identity.test | COMPILE | 0.113561 | 0.275447 | 0.321245 | — | — | — |
| if.test | COMPILE | 0.101756 | 0.236967 | 0.287685 | — | — | — |
| index_of.test | COMPILE | 0.130159 | 0.315530 | 0.369231 | — | — | — |
| inherit.test | COMPILE | 0.103712 | 0.245553 | 0.295607 | — | — | — |
| insert.test | COMPILE | 0.149476 | 0.380530 | 0.442691 | — | — | — |
| insert_range.test | COMPILE | 0.200452 | 0.505738 | 0.632924 | — | — | — |
| int.test | RUN | 0.106324 | 0.271026 | 0.327747 | 0.001173 | 0.001285 | 0.001264 |
| char.test | RUN | 0.105454 | 0.279190 | 0.319377 | 0.001214 | 0.001131 | 0.001108 |
| char_unsigned.test | RUN | 0.108186 | 0.275685 | 0.326583 | 0.001193 | 0.001257 | 0.001270 |
| integral_c.test | RUN | 0.117065 | 0.351304 | 0.408312 | 0.001101 | 0.001385 | 0.001227 |
| integral_c_unsigned.test | RUN | 0.118013 | 0.358993 | 0.406553 | 0.001229 | 0.001325 | 0.001170 |
| is_placeholder.test | COMPILE | 0.101094 | 0.241244 | 0.284752 | — | — | — |
| is_sequence.test | COMPILE | 0.122587 | 0.299621 | 0.355264 | — | — | — |
| iterator_tags.test | COMPILE | 0.104631 | 0.256345 | 0.294818 | — | — | — |
| joint_view.test | COMPILE | 0.140039 | 0.343748 | 0.410570 | — | — | — |
| lambda.test | COMPILE | 0.127890 | 0.323362 | 0.370850 | — | — | — |
| lambda_args.test | COMPILE | 0.122327 | 0.297083 | 0.373251 | — | — | — |
| list.test | COMPILE | 0.126916 | 0.313845 | 0.375216 | — | — | — |
| list_c.test | COMPILE | 0.126893 | 0.308959 | 0.382440 | — | — | — |
| logical.test | COMPILE | 0.101884 | 0.244287 | 0.298760 | — | — | — |
| lower_bound.test | COMPILE | 0.132128 | 0.319750 | 0.364113 | — | — | — |
| map.test | COMPILE | 0.154688 | 0.402657 | 0.466670 | — | — | — |
| max_element.test | COMPILE | 0.124870 | 0.306362 | 0.362139 | — | — | — |
| min_max.test | COMPILE | 0.106002 | 0.254987 | 0.312436 | — | — | — |
| multiset.test | COMPILE | 0.135432 | 0.342337 | 0.393707 | — | — | — |
| next.test | COMPILE | 0.102799 | 0.245122 | 0.298387 | — | — | — |
| no_has_xxx.test | COMPILE | 0.110704 | 0.257936 | 0.329922 | — | — | — |
| numeric_ops.test | COMPILE | 0.118110 | 0.299285 | 0.361837 | — | — | — |
| pair_view.test | COMPILE | 0.138346 | 0.339091 | 0.395495 | — | — | — |
| partition.test | COMPILE | 0.148604 | 0.377792 | 0.442298 | — | — | — |
| pop_front.test | COMPILE | 0.121991 | 0.306248 | 0.359909 | — | — | — |
| push_back.test | COMPILE | 0.104809 | 0.262411 | 0.306791 | — | — | — |
| push_front.test | COMPILE | 0.122442 | 0.309910 | 0.363453 | — | — | — |
| quote.test | COMPILE | 0.101888 | 0.245543 | 0.300368 | — | — | — |
| range_c.test | COMPILE | 0.129526 | 0.332164 | 0.387751 | — | — | — |
| remove.test | COMPILE | 0.135207 | 0.338666 | 0.403461 | — | — | — |
| remove_if.test | COMPILE | 0.139941 | 0.355375 | 0.417110 | — | — | — |
| replace.test | COMPILE | 0.150330 | 0.379710 | 0.445567 | — | — | — |
| replace_if.test | COMPILE | 0.153325 | 0.394084 | 0.456286 | — | — | — |
| reverse.test | COMPILE | 0.145785 | 0.360309 | 0.431264 | — | — | — |
| same_as.test | COMPILE | 0.112875 | 0.267946 | 0.312211 | — | — | — |
| set.test | COMPILE | 0.193112 | 0.498179 | 0.634011 | — | — | — |
| set_c.test | COMPILE | 0.143564 | 0.345721 | 0.421525 | — | — | — |
| single_view.test | COMPILE | 0.128344 | 0.329447 | 0.376270 | — | — | — |
| size.test | COMPILE | 0.122271 | 0.300187 | 0.354028 | — | — | — |
| size_t.test | RUN | 0.108926 | 0.273582 | 0.336820 | 0.001177 | 0.001454 | 0.001249 |
| sizeof.test | COMPILE | 0.099307 | 0.240286 | 0.295768 | — | — | — |
| sort.test | COMPILE | 0.161588 | 0.402860 | 0.467300 | — | — | — |
| stable_partition.test | COMPILE | 0.152654 | 0.385078 | 0.443185 | — | — | — |
| transform.test | COMPILE | 0.158877 | 0.407728 | 0.484501 | — | — | — |
| transform_view.test | COMPILE | 0.128352 | 0.324094 | 0.381917 | — | — | — |
| unique.test | COMPILE | 0.136781 | 0.341942 | 0.394677 | — | — | — |
| unpack_args.test | COMPILE | 0.128195 | 0.321545 | 0.367694 | — | — | — |
| upper_bound.test | COMPILE | 0.129542 | 0.313238 | 0.379917 | — | — | — |
| vector.test | COMPILE | 0.144931 | 0.385206 | 0.451629 | — | — | — |
| vector_c.test | COMPILE | 0.132237 | 0.322776 | 0.380353 | — | — | — |
| zip_view.test | COMPILE | 0.183614 | 0.472861 | 0.550476 | — | — | — |
| string.test | RUN | 0.284567 | 0.961272 | 0.830525 | 0.000905 | 0.000911 | 0.000922 |
| issue_69.test | RUN | 0.012695 | 0.036250 | 0.038330 | 0.000488 | 0.000487 | 0.000787 |
| issue_84.test | RUN | 0.029569 | 0.070778 | 0.072034 | 0.000389 | 0.000380 | 0.000782 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 1.003×, 0.976× | 0.991× |
| clang | 1.126× | 1.125×, 1.127× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000805s | 0.000789s | 0.000789s | byte equality observed |
| char.test | 10 | 0.000808s | 0.000793s | 0.000809s | byte equality observed |
| char_unsigned.test | 10 | 0.000804s | 0.000792s | 0.000811s | byte equality observed |
| for_each.test | 10 | 0.000801s | 0.000796s | 0.000840s | byte equality observed |
| int.test | 10 | 0.000790s | 0.000789s | 0.000841s | byte equality observed |
| integral_c.test | 10 | 0.000800s | 0.000811s | 0.000827s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000800s | 0.000780s | 0.000820s | byte equality observed |
| issue_69.test | 10 | 0.000367s | 0.000362s | 0.000791s | byte equality observed |
| issue_84.test | 10 | 0.000352s | 0.000362s | 0.000783s | byte equality observed |
| size_t.test | 10 | 0.000789s | 0.000770s | 0.000782s | byte equality observed |
| string.test | 10 | 0.000802s | 0.000805s | 0.000808s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
