# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.743724 | 1.951834 | 2.556560 | 0.003479 | 0.004075 | 0.003898 |
| constrained_ops.test | RUN | 0.841821 | 2.014989 | 2.886376 | 0.003501 | 0.003680 | 0.003585 |
| cpp-next_bug.test | RUN | 0.858299 | 2.242063 | 2.917723 | 0.003285 | 0.003627 | 0.004027 |
| deep_copy.test | RUN | 0.745637 | 1.889914 | 2.579610 | 0.003350 | 0.003594 | 0.004061 |
| display_expr.test | RUN | 0.877261 | 2.372267 | 2.941963 | 0.004003 | 0.003409 | 0.004013 |
| deduce_domain.test | RUN | 0.708517 | 1.681809 | 2.349686 | 0.003638 | 0.003412 | 0.003878 |
| env_var.test | RUN | 0.939791 | 4.020621 | 3.647247 | 0.004608 | 0.004298 | 0.005054 |
| examples.test | RUN | 0.907432 | 2.596290 | 3.438728 | 0.003631 | 0.003442 | 0.004028 |
| external_transforms.test | RUN | 0.901345 | 2.261040 | 3.132072 | 0.003419 | 0.003518 | 0.003975 |
| lambda.test | RUN | 0.862066 | 2.280636 | 3.069324 | 0.003727 | 0.003613 | 0.003752 |
| make_expr.test | RUN | 0.855587 | 3.738388 | 3.269760 | 0.004938 | 0.005124 | 0.005479 |
| matches.test | RUN | 0.801622 | 1.910473 | 2.737511 | 0.003766 | 0.003707 | 0.003691 |
| flatten.test | RUN | 1.464236 | 5.257423 | 6.473976 | 0.003946 | 0.004210 | 0.003783 |
| switch.test | RUN | 0.751956 | 1.876924 | 2.533755 | 0.003971 | 0.003976 | 0.003935 |
| toy_spirit.test | RUN | 0.885995 | 2.372971 | 3.258335 | 0.003921 | 0.003663 | 0.003782 |
| toy_spirit2.test | RUN | 0.899524 | 2.467153 | 3.409489 | 0.003321 | 0.003996 | 0.003577 |
| make.test | RUN | 0.753203 | 2.364865 | 2.573311 | 0.004451 | 0.004805 | 0.004333 |
| mem_ptr.test | RUN | 0.984423 | 3.932857 | 3.693738 | 0.004437 | 0.004626 | 0.004908 |
| mpl.test | RUN | 0.857661 | 2.010289 | 2.805745 | 0.003545 | 0.004103 | 0.003177 |
| noinvoke.test | RUN | 0.719862 | 1.696249 | 2.346774 | 0.003511 | 0.004086 | 0.003861 |
| pack_expansion.test | RUN | 0.784868 | 2.335628 | 2.850698 | 0.002866 | 0.002820 | 0.004139 |
| protect.test | RUN | 0.651620 | 1.810064 | 1.665391 | 0.002706 | 0.002810 | 0.002765 |
| bug2407.test | COMPILE | 0.585741 | 1.221769 | 1.443415 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.983×, 0.999× | 1.016× |
| clang | 0.974× | 0.987×, 0.961× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002050s | 0.002127s | 0.002065s | byte equality observed |
| constrained_ops.test | 9 | 0.002026s | 0.002032s | 0.002015s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002057s | 0.002181s | 0.001977s | byte equality observed |
| deduce_domain.test | 9 | 0.002025s | 0.002051s | 0.001991s | byte equality observed |
| deep_copy.test | 10 | 0.002197s | 0.002026s | 0.002025s | byte equality observed |
| display_expr.test | 7 | 0.002070s | 0.002155s | 0.001992s | byte equality observed |
| env_var.test | 8 | 0.002495s | 0.002426s | 0.002396s | byte equality observed |
| examples.test | 8 | 0.002099s | 0.002069s | 0.002096s | byte equality observed |
| external_transforms.test | 9 | 0.002096s | 0.002169s | 0.002050s | byte equality observed |
| flatten.test | 8 | 0.002203s | 0.002108s | 0.002110s | byte equality observed |
| lambda.test | 9 | 0.002030s | 0.002060s | 0.001982s | byte equality observed |
| make.test | 8 | 0.002329s | 0.002244s | 0.002346s | byte equality observed |
| make_expr.test | 7 | 0.002607s | 0.002598s | 0.002547s | byte equality observed |
| matches.test | 9 | 0.002071s | 0.002004s | 0.002044s | byte equality observed |
| mem_ptr.test | 8 | 0.002434s | 0.002459s | 0.002390s | byte equality observed |
| mpl.test | 7 | 0.002106s | 0.002041s | 0.001991s | byte equality observed |
| noinvoke.test | 9 | 0.002067s | 0.002115s | 0.002119s | byte equality observed |
| pack_expansion.test | 8 | 0.002193s | 0.002088s | 0.002086s | byte equality observed |
| protect.test | 9 | 0.002113s | 0.002094s | 0.002069s | byte equality observed |
| switch.test | 8 | 0.002067s | 0.002017s | 0.001984s | byte equality observed |
| toy_spirit.test | 9 | 0.002037s | 0.002066s | 0.002089s | byte equality observed |
| toy_spirit2.test | 9 | 0.002127s | 0.002033s | 0.001967s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
