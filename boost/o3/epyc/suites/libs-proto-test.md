# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.765249 | 1.892484 | 2.521242 | 0.003657 | 0.003752 | 0.003976 |
| constrained_ops.test | RUN | 0.840132 | 2.089665 | 2.878293 | 0.003597 | 0.003874 | 0.003911 |
| cpp-next_bug.test | RUN | 0.862283 | 2.151067 | 2.934166 | 0.003528 | 0.003971 | 0.003639 |
| deep_copy.test | RUN | 0.754913 | 1.936197 | 2.516052 | 0.003661 | 0.003775 | 0.003555 |
| display_expr.test | RUN | 0.891777 | 2.403618 | 3.051645 | 0.003439 | 0.003636 | 0.003993 |
| deduce_domain.test | RUN | 0.707078 | 1.657763 | 2.338453 | 0.003835 | 0.003301 | 0.003946 |
| env_var.test | RUN | 0.985650 | 4.032821 | 3.541754 | 0.004610 | 0.004394 | 0.004882 |
| examples.test | RUN | 0.937522 | 2.660226 | 3.323624 | 0.003588 | 0.003552 | 0.003652 |
| external_transforms.test | RUN | 0.876184 | 2.200689 | 3.107186 | 0.003752 | 0.003449 | 0.004066 |
| lambda.test | RUN | 0.869975 | 2.261429 | 3.138014 | 0.003396 | 0.003592 | 0.004049 |
| make_expr.test | RUN | 0.901304 | 3.690434 | 3.255617 | 0.004786 | 0.005524 | 0.005246 |
| matches.test | RUN | 0.806039 | 1.893813 | 2.701385 | 0.003554 | 0.003853 | 0.003833 |
| flatten.test | RUN | 1.388224 | 5.244894 | 6.336565 | 0.004210 | 0.004132 | 0.003456 |
| switch.test | RUN | 0.763585 | 1.861363 | 2.543257 | 0.004050 | 0.003650 | 0.003787 |
| toy_spirit.test | RUN | 0.849809 | 2.428769 | 3.269628 | 0.003569 | 0.004084 | 0.004121 |
| toy_spirit2.test | RUN | 0.897731 | 2.485414 | 3.396503 | 0.003415 | 0.003956 | 0.003347 |
| make.test | RUN | 0.761752 | 2.343404 | 2.559128 | 0.004497 | 0.004558 | 0.004075 |
| mem_ptr.test | RUN | 0.984244 | 3.860322 | 3.616492 | 0.004420 | 0.004389 | 0.005046 |
| mpl.test | RUN | 0.856514 | 1.959190 | 2.736998 | 0.003610 | 0.004007 | 0.004089 |
| noinvoke.test | RUN | 0.740020 | 1.680187 | 2.326971 | 0.003544 | 0.003806 | 0.003689 |
| pack_expansion.test | RUN | 0.901923 | 2.483511 | 3.006582 | 0.003993 | 0.002935 | 0.004110 |
| protect.test | RUN | 0.502387 | 1.828473 | 1.539857 | 0.002930 | 0.002849 | 0.002745 |
| bug2407.test | COMPILE | 0.615043 | 1.053536 | 1.403334 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.976×, 0.963× | 0.974× |
| clang | 0.981× | 0.971×, 0.991× | 0.982× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 8 | 0.002132s | 0.002047s | 0.002050s | byte equality observed |
| constrained_ops.test | 9 | 0.002074s | 0.001948s | 0.002005s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002078s | 0.001964s | 0.002026s | byte equality observed |
| deduce_domain.test | 8 | 0.002048s | 0.002015s | 0.002094s | byte equality observed |
| deep_copy.test | 9 | 0.002073s | 0.002011s | 0.002019s | byte equality observed |
| display_expr.test | 8 | 0.002102s | 0.002042s | 0.002051s | byte equality observed |
| env_var.test | 8 | 0.002455s | 0.002438s | 0.002378s | byte equality observed |
| examples.test | 8 | 0.002092s | 0.002014s | 0.002061s | byte equality observed |
| external_transforms.test | 9 | 0.002149s | 0.002011s | 0.002094s | byte equality observed |
| flatten.test | 8 | 0.002178s | 0.002078s | 0.002194s | byte equality observed |
| lambda.test | 9 | 0.002033s | 0.002087s | 0.001976s | byte equality observed |
| make.test | 8 | 0.002305s | 0.002218s | 0.002272s | byte equality observed |
| make_expr.test | 6 | 0.002621s | 0.002601s | 0.002518s | byte equality observed |
| matches.test | 9 | 0.002021s | 0.002014s | 0.002015s | byte equality observed |
| mem_ptr.test | 8 | 0.002514s | 0.002463s | 0.002456s | byte equality observed |
| mpl.test | 8 | 0.002110s | 0.002038s | 0.001939s | byte equality observed |
| noinvoke.test | 8 | 0.002069s | 0.001995s | 0.002123s | byte equality observed |
| pack_expansion.test | 8 | 0.002216s | 0.002189s | 0.002075s | byte equality observed |
| protect.test | 7 | 0.002179s | 0.002076s | 0.002163s | byte equality observed |
| switch.test | 8 | 0.002057s | 0.001997s | 0.002023s | byte equality observed |
| toy_spirit.test | 8 | 0.002106s | 0.002031s | 0.002142s | byte equality observed |
| toy_spirit2.test | 9 | 0.002132s | 0.002116s | 0.002077s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
