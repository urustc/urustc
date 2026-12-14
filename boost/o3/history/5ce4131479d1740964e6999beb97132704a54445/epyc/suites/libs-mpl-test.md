# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.476689 | 1.398398 | 1.556279 | — | — | — |
| largest_int.test | COMPILE | 0.178284 | 0.389550 | 0.565399 | — | — | — |
| msvc_is_class.test | COMPILE | 0.021353 | 0.048441 | 0.058758 | — | — | — |
| template_arity.test | COMPILE | 0.177551 | 0.373015 | 0.557560 | — | — | — |
| is_seq.test | COMPILE | 0.005599 | 0.017331 | 0.029465 | — | — | — |
| token_equal.test | COMPILE | 0.005553 | 0.018010 | 0.034052 | — | — | — |
| advance.test | COMPILE | 0.193494 | 0.418228 | 0.645054 | — | — | — |
| always.test | COMPILE | 0.196085 | 0.440191 | 0.648470 | — | — | — |
| apply.test | COMPILE | 0.213902 | 0.472293 | 0.682051 | — | — | — |
| apply_wrap.test | COMPILE | 0.176632 | 0.404954 | 0.587707 | — | — | — |
| arithmetic.test | COMPILE | 0.194045 | 0.448166 | 0.660073 | — | — | — |
| as_sequence.test | COMPILE | 0.208218 | 0.501803 | 0.672719 | — | — | — |
| assert.test | COMPILE | 0.047595 | 0.096257 | 0.119684 | — | — | — |
| at.test | COMPILE | 0.207731 | 0.479921 | 0.705936 | — | — | — |
| back.test | COMPILE | 0.194769 | 0.454985 | 0.664275 | — | — | — |
| bind.test | COMPILE | 0.188463 | 0.441210 | 0.652688 | — | — | — |
| bitwise.test | COMPILE | 0.197301 | 0.455518 | 0.650846 | — | — | — |
| bool.test | RUN | 0.178063 | 0.387107 | 0.578036 | 0.001816 | 0.002160 | 0.002039 |
| comparison.test | COMPILE | 0.195080 | 0.447237 | 0.636101 | — | — | — |
| contains.test | COMPILE | 0.228289 | 0.551807 | 0.744182 | — | — | — |
| copy.test | COMPILE | 0.274906 | 0.655530 | 0.951314 | — | — | — |
| copy_if.test | COMPILE | 0.242754 | 0.580670 | 0.825227 | — | — | — |
| count.test | COMPILE | 0.235494 | 0.528320 | 0.798798 | — | — | — |
| count_if.test | COMPILE | 0.243913 | 0.560419 | 0.833743 | — | — | — |
| deque.test | COMPILE | 0.231682 | 0.553388 | 0.771817 | — | — | — |
| distance.test | COMPILE | 0.217186 | 0.488944 | 0.725291 | — | — | — |
| empty.test | COMPILE | 0.191420 | 0.442513 | 0.644953 | — | — | — |
| equal.test | COMPILE | 0.217680 | 0.533090 | 0.743091 | — | — | — |
| erase.test | COMPILE | 0.251741 | 0.604337 | 0.879092 | — | — | — |
| erase_range.test | COMPILE | 0.238741 | 0.578059 | 0.798611 | — | — | — |
| eval_if.test | COMPILE | 0.178040 | 0.407749 | 0.630663 | — | — | — |
| filter_view.test | COMPILE | 0.242290 | 0.556607 | 0.797717 | — | — | — |
| find.test | COMPILE | 0.239640 | 0.563433 | 0.797494 | — | — | — |
| find_if.test | COMPILE | 0.239433 | 0.555462 | 0.813757 | — | — | — |
| fold.test | COMPILE | 0.253220 | 0.593778 | 0.859025 | — | — | — |
| for_each.test | RUN | 0.361017 | 0.838669 | 1.322708 | 0.001776 | 0.002022 | 0.001856 |
| front.test | COMPILE | 0.197278 | 0.482518 | 0.665000 | — | — | — |
| get_tag_def.test | COMPILE | 0.176203 | 0.397145 | 0.607292 | — | — | — |
| has_xxx.test | COMPILE | 0.197384 | 0.440859 | 0.691305 | — | — | — |
| identity.test | COMPILE | 0.193418 | 0.443362 | 0.662417 | — | — | — |
| if.test | COMPILE | 0.177344 | 0.399555 | 0.606387 | — | — | — |
| index_of.test | COMPILE | 0.225766 | 0.512128 | 0.748806 | — | — | — |
| inherit.test | COMPILE | 0.185416 | 0.420622 | 0.634241 | — | — | — |
| insert.test | COMPILE | 0.261519 | 0.623923 | 0.890095 | — | — | — |
| insert_range.test | COMPILE | 0.353680 | 0.843122 | 1.248194 | — | — | — |
| int.test | RUN | 0.194142 | 0.464135 | 0.654354 | 0.001810 | 0.001755 | 0.001646 |
| char.test | RUN | 0.188179 | 0.457452 | 0.666211 | 0.001850 | 0.002026 | 0.001688 |
| char_unsigned.test | RUN | 0.192816 | 0.451304 | 0.664628 | 0.001891 | 0.002136 | 0.002074 |
| integral_c.test | RUN | 0.207405 | 0.583358 | 0.769049 | 0.002002 | 0.001860 | 0.002102 |
| integral_c_unsigned.test | RUN | 0.200466 | 0.584231 | 0.776806 | 0.001794 | 0.001780 | 0.001815 |
| is_placeholder.test | COMPILE | 0.182578 | 0.393505 | 0.627500 | — | — | — |
| is_sequence.test | COMPILE | 0.222840 | 0.496633 | 0.664850 | — | — | — |
| iterator_tags.test | COMPILE | 0.185175 | 0.426796 | 0.575143 | — | — | — |
| joint_view.test | COMPILE | 0.239532 | 0.561177 | 0.814729 | — | — | — |
| lambda.test | COMPILE | 0.223034 | 0.521362 | 0.747503 | — | — | — |
| lambda_args.test | COMPILE | 0.214600 | 0.486384 | 0.747489 | — | — | — |
| list.test | COMPILE | 0.221346 | 0.528731 | 0.737213 | — | — | — |
| list_c.test | COMPILE | 0.218636 | 0.512114 | 0.760255 | — | — | — |
| logical.test | COMPILE | 0.176967 | 0.406674 | 0.598037 | — | — | — |
| lower_bound.test | COMPILE | 0.231064 | 0.511760 | 0.763091 | — | — | — |
| map.test | COMPILE | 0.266302 | 0.649417 | 0.943415 | — | — | — |
| max_element.test | COMPILE | 0.214161 | 0.495008 | 0.704451 | — | — | — |
| min_max.test | COMPILE | 0.190987 | 0.431617 | 0.641110 | — | — | — |
| multiset.test | COMPILE | 0.232831 | 0.560794 | 0.805064 | — | — | — |
| next.test | COMPILE | 0.179792 | 0.416613 | 0.611876 | — | — | — |
| no_has_xxx.test | COMPILE | 0.196313 | 0.434541 | 0.653441 | — | — | — |
| numeric_ops.test | COMPILE | 0.215421 | 0.505783 | 0.717934 | — | — | — |
| pair_view.test | COMPILE | 0.243248 | 0.548261 | 0.798258 | — | — | — |
| partition.test | COMPILE | 0.258321 | 0.612122 | 0.895212 | — | — | — |
| pop_front.test | COMPILE | 0.214430 | 0.499323 | 0.714978 | — | — | — |
| push_back.test | COMPILE | 0.184276 | 0.420872 | 0.637864 | — | — | — |
| push_front.test | COMPILE | 0.218169 | 0.501851 | 0.699210 | — | — | — |
| quote.test | COMPILE | 0.179004 | 0.397702 | 0.603925 | — | — | — |
| range_c.test | COMPILE | 0.227343 | 0.542324 | 0.773364 | — | — | — |
| remove.test | COMPILE | 0.230446 | 0.568216 | 0.817179 | — | — | — |
| remove_if.test | COMPILE | 0.242869 | 0.579683 | 0.837040 | — | — | — |
| replace.test | COMPILE | 0.264271 | 0.632801 | 0.885402 | — | — | — |
| replace_if.test | COMPILE | 0.267208 | 0.627827 | 0.872200 | — | — | — |
| reverse.test | COMPILE | 0.253264 | 0.583350 | 0.851844 | — | — | — |
| same_as.test | COMPILE | 0.193973 | 0.433119 | 0.637986 | — | — | — |
| set.test | COMPILE | 0.335381 | 0.836986 | 1.271425 | — | — | — |
| set_c.test | COMPILE | 0.243236 | 0.583517 | 0.832854 | — | — | — |
| single_view.test | COMPILE | 0.226366 | 0.532645 | 0.746889 | — | — | — |
| size.test | COMPILE | 0.214057 | 0.494996 | 0.721279 | — | — | — |
| size_t.test | RUN | 0.190956 | 0.451116 | 0.674599 | 0.001779 | 0.002192 | 0.002068 |
| sizeof.test | COMPILE | 0.176723 | 0.406911 | 0.613263 | — | — | — |
| sort.test | COMPILE | 0.276182 | 0.668232 | 0.923251 | — | — | — |
| stable_partition.test | COMPILE | 0.262832 | 0.599968 | 0.896213 | — | — | — |
| transform.test | COMPILE | 0.274530 | 0.660930 | 0.953170 | — | — | — |
| transform_view.test | COMPILE | 0.226843 | 0.521240 | 0.772130 | — | — | — |
| unique.test | COMPILE | 0.238242 | 0.567029 | 0.787206 | — | — | — |
| unpack_args.test | COMPILE | 0.224984 | 0.506940 | 0.753196 | — | — | — |
| upper_bound.test | COMPILE | 0.225024 | 0.522904 | 0.754003 | — | — | — |
| vector.test | COMPILE | 0.257212 | 0.627665 | 0.904509 | — | — | — |
| vector_c.test | COMPILE | 0.227149 | 0.530632 | 0.777573 | — | — | — |
| zip_view.test | COMPILE | 0.321882 | 0.756197 | 1.005138 | — | — | — |
| string.test | RUN | 0.447074 | 1.414346 | 1.452078 | 0.001564 | 0.001567 | 0.001492 |
| issue_69.test | RUN | 0.022071 | 0.058309 | 0.070734 | 0.000611 | 0.000789 | 0.001751 |
| issue_84.test | RUN | 0.047352 | 0.115080 | 0.120070 | 0.000588 | 0.000666 | 0.001403 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.997×, 0.997× | 0.991× |
| clang | 1.100× | 1.088×, 1.112× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001259s | 0.001229s | 0.001212s | byte equality observed |
| char.test | 10 | 0.001246s | 0.001211s | 0.001216s | byte equality observed |
| char_unsigned.test | 10 | 0.001196s | 0.001200s | 0.001240s | byte equality observed |
| for_each.test | 10 | 0.001218s | 0.001264s | 0.001219s | byte equality observed |
| int.test | 10 | 0.001239s | 0.001251s | 0.001239s | byte equality observed |
| integral_c.test | 10 | 0.001263s | 0.001195s | 0.001259s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001212s | 0.001240s | 0.001243s | byte equality observed |
| issue_69.test | 10 | 0.000573s | 0.000602s | 0.001144s | byte equality observed |
| issue_84.test | 10 | 0.000581s | 0.000579s | 0.001227s | byte equality observed |
| size_t.test | 10 | 0.001235s | 0.001219s | 0.001187s | byte equality observed |
| string.test | 10 | 0.001245s | 0.001219s | 0.001257s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
