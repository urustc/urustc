# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.682909 | 1.782901 | 2.050255 | 0.002999 | 0.002720 | 0.002809 |
| constrained_ops.test | RUN | 0.747443 | 1.912094 | 2.328117 | 0.002878 | 0.002882 | 0.002795 |
| cpp-next_bug.test | RUN | 0.765914 | 2.049467 | 2.454394 | 0.002753 | 0.002989 | 0.002808 |
| deep_copy.test | RUN | 0.662650 | 1.784629 | 2.039650 | 0.002718 | 0.002937 | 0.002715 |
| display_expr.test | RUN | 0.785261 | 2.242709 | 2.522661 | 0.002802 | 0.002852 | 0.002772 |
| deduce_domain.test | RUN | 0.638849 | 1.572501 | 1.880301 | 0.002925 | 0.002700 | 0.002852 |
| env_var.test | RUN | 0.841650 | 3.808735 | 2.987451 | 0.003183 | 0.003373 | 0.003367 |
| examples.test | RUN | 0.824655 | 2.439543 | 2.821619 | 0.002709 | 0.002780 | 0.002812 |
| external_transforms.test | RUN | 0.789641 | 2.129381 | 2.518464 | 0.002971 | 0.002721 | 0.002891 |
| lambda.test | RUN | 0.772069 | 2.146159 | 2.582361 | 0.002099 | 0.002801 | 0.002909 |
| make_expr.test | RUN | 0.772853 | 3.532883 | 2.696813 | 0.003385 | 0.003670 | 0.003511 |
| matches.test | RUN | 0.689358 | 1.789725 | 2.199943 | 0.002884 | 0.002885 | 0.002866 |
| flatten.test | RUN | 1.239492 | 5.067445 | 5.399195 | 0.002958 | 0.003106 | 0.002901 |
| switch.test | RUN | 0.686540 | 1.770966 | 2.081407 | 0.002959 | 0.002879 | 0.002775 |
| toy_spirit.test | RUN | 0.787766 | 2.224549 | 2.621135 | 0.003006 | 0.002825 | 0.002782 |
| toy_spirit2.test | RUN | 0.810037 | 2.394369 | 2.864845 | 0.002738 | 0.002934 | 0.002716 |
| make.test | RUN | 0.654920 | 2.242320 | 2.037384 | 0.003126 | 0.003142 | 0.003104 |
| mem_ptr.test | RUN | 0.843981 | 3.676258 | 3.000270 | 0.003142 | 0.003248 | 0.003231 |
| mpl.test | RUN | 0.762705 | 1.902152 | 2.274628 | 0.002906 | 0.003038 | 0.002854 |
| noinvoke.test | RUN | 0.632607 | 1.597072 | 1.887661 | 0.002583 | 0.002920 | 0.002787 |
| pack_expansion.test | RUN | 0.757620 | 2.365452 | 2.300332 | 0.003004 | 0.002040 | 0.001983 |
| protect.test | RUN | 0.403144 | 1.662066 | 1.477526 | 0.001976 | 0.002753 | 0.001989 |
| bug2407.test | COMPILE | 0.546092 | 0.899773 | 1.273770 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.986×, 0.988× | 0.990× |
| clang | 0.969× | 0.971×, 0.966× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001639s | 0.001603s | 0.001572s | byte equality observed |
| constrained_ops.test | 10 | 0.001576s | 0.001642s | 0.001482s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001604s | 0.001597s | 0.001504s | byte equality observed |
| deduce_domain.test | 10 | 0.001578s | 0.001595s | 0.001603s | byte equality observed |
| deep_copy.test | 10 | 0.001668s | 0.001595s | 0.001534s | byte equality observed |
| display_expr.test | 10 | 0.001617s | 0.001574s | 0.001553s | byte equality observed |
| env_var.test | 10 | 0.001786s | 0.001808s | 0.001696s | byte equality observed |
| examples.test | 10 | 0.001592s | 0.001610s | 0.001583s | byte equality observed |
| external_transforms.test | 10 | 0.001606s | 0.001617s | 0.001531s | byte equality observed |
| flatten.test | 10 | 0.001622s | 0.001715s | 0.001612s | byte equality observed |
| lambda.test | 10 | 0.001575s | 0.001532s | 0.001582s | byte equality observed |
| make.test | 10 | 0.001699s | 0.001698s | 0.001613s | byte equality observed |
| make_expr.test | 10 | 0.001839s | 0.001843s | 0.001796s | byte equality observed |
| matches.test | 10 | 0.001652s | 0.001638s | 0.001587s | byte equality observed |
| mem_ptr.test | 10 | 0.001806s | 0.001797s | 0.001751s | byte equality observed |
| mpl.test | 10 | 0.001601s | 0.001557s | 0.001513s | byte equality observed |
| noinvoke.test | 10 | 0.001589s | 0.001577s | 0.001557s | byte equality observed |
| pack_expansion.test | 10 | 0.001632s | 0.001613s | 0.001580s | byte equality observed |
| protect.test | 10 | 0.001615s | 0.001618s | 0.001550s | byte equality observed |
| switch.test | 10 | 0.001659s | 0.001586s | 0.001622s | byte equality observed |
| toy_spirit.test | 10 | 0.001587s | 0.001604s | 0.001543s | byte equality observed |
| toy_spirit2.test | 10 | 0.001642s | 0.001674s | 0.001607s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
