# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.749964 | 1.932868 | 2.602093 | 0.004636 | 0.003970 | 0.004110 |
| constrained_ops.test | RUN | 0.843262 | 2.079109 | 2.876408 | 0.003423 | 0.003937 | 0.004056 |
| cpp-next_bug.test | RUN | 0.864585 | 2.157344 | 2.990680 | 0.003227 | 0.003926 | 0.003334 |
| deep_copy.test | RUN | 0.757155 | 1.937123 | 2.540604 | 0.003742 | 0.003763 | 0.003436 |
| display_expr.test | RUN | 0.908465 | 2.381868 | 3.097186 | 0.003607 | 0.003574 | 0.003782 |
| deduce_domain.test | RUN | 0.732308 | 1.652310 | 2.176779 | 0.003489 | 0.003623 | 0.003605 |
| env_var.test | RUN | 0.988703 | 4.028267 | 3.606982 | 0.004604 | 0.004400 | 0.004954 |
| examples.test | RUN | 0.925822 | 2.648723 | 3.420518 | 0.003574 | 0.003468 | 0.003896 |
| external_transforms.test | RUN | 0.885120 | 2.202939 | 3.111620 | 0.003708 | 0.003208 | 0.003805 |
| lambda.test | RUN | 0.886073 | 2.302505 | 3.079413 | 0.004093 | 0.003452 | 0.003944 |
| make_expr.test | RUN | 0.893088 | 3.682530 | 3.336624 | 0.004734 | 0.005081 | 0.005671 |
| matches.test | RUN | 0.784277 | 1.864259 | 2.764115 | 0.003603 | 0.003799 | 0.003904 |
| flatten.test | RUN | 1.482020 | 5.305496 | 6.338765 | 0.003925 | 0.003725 | 0.003661 |
| switch.test | RUN | 0.797486 | 1.877738 | 2.635439 | 0.004035 | 0.003937 | 0.004017 |
| toy_spirit.test | RUN | 0.882089 | 2.474366 | 3.250809 | 0.003702 | 0.003671 | 0.003892 |
| toy_spirit2.test | RUN | 0.936390 | 2.505303 | 3.467183 | 0.003560 | 0.003339 | 0.003564 |
| make.test | RUN | 0.763738 | 2.406543 | 2.595174 | 0.004394 | 0.004857 | 0.003523 |
| mem_ptr.test | RUN | 0.957430 | 3.845134 | 3.719135 | 0.004815 | 0.004811 | 0.004449 |
| mpl.test | RUN | 0.870690 | 2.059521 | 2.789145 | 0.003391 | 0.004100 | 0.003739 |
| noinvoke.test | RUN | 0.742612 | 1.705215 | 2.343350 | 0.003426 | 0.003744 | 0.003736 |
| pack_expansion.test | RUN | 0.901826 | 2.485560 | 2.920484 | 0.002816 | 0.004074 | 0.003174 |
| protect.test | RUN | 0.585335 | 1.632674 | 1.629579 | 0.002848 | 0.002627 | 0.002773 |
| bug2407.test | COMPILE | 0.513291 | 1.187753 | 1.441682 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.987×, 0.997× | 0.980× |
| clang | 0.970× | 0.971×, 0.970× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002126s | 0.002120s | 0.002030s | byte equality observed |
| constrained_ops.test | 8 | 0.002068s | 0.002094s | 0.001945s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002095s | 0.002105s | 0.002052s | byte equality observed |
| deduce_domain.test | 8 | 0.002071s | 0.002078s | 0.001988s | byte equality observed |
| deep_copy.test | 9 | 0.002107s | 0.002106s | 0.002092s | byte equality observed |
| display_expr.test | 8 | 0.002104s | 0.002068s | 0.002120s | byte equality observed |
| env_var.test | 8 | 0.002468s | 0.002423s | 0.002451s | byte equality observed |
| examples.test | 8 | 0.002118s | 0.002093s | 0.002084s | byte equality observed |
| external_transforms.test | 9 | 0.002140s | 0.002160s | 0.002039s | byte equality observed |
| flatten.test | 8 | 0.002227s | 0.002185s | 0.002183s | byte equality observed |
| lambda.test | 9 | 0.002062s | 0.001999s | 0.002119s | byte equality observed |
| make.test | 8 | 0.002373s | 0.002293s | 0.002298s | byte equality observed |
| make_expr.test | 8 | 0.002638s | 0.002574s | 0.002610s | byte equality observed |
| matches.test | 8 | 0.002089s | 0.002058s | 0.002030s | byte equality observed |
| mem_ptr.test | 8 | 0.002548s | 0.002486s | 0.002410s | byte equality observed |
| mpl.test | 8 | 0.002095s | 0.002079s | 0.002073s | byte equality observed |
| noinvoke.test | 8 | 0.002120s | 0.002059s | 0.002088s | byte equality observed |
| pack_expansion.test | 8 | 0.002172s | 0.002217s | 0.002129s | byte equality observed |
| protect.test | 9 | 0.002189s | 0.002167s | 0.002097s | byte equality observed |
| switch.test | 8 | 0.002083s | 0.002068s | 0.002002s | byte equality observed |
| toy_spirit.test | 8 | 0.002091s | 0.002135s | 0.001972s | byte equality observed |
| toy_spirit2.test | 8 | 0.002140s | 0.002028s | 0.002007s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
