# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.408827 | 1.066374 | 1.156894 | 0.002666 | 0.002667 | 0.002700 |
| constrained_ops.test | RUN | 0.477157 | 1.075777 | 1.344137 | 0.002718 | 0.002463 | 0.002826 |
| cpp-next_bug.test | RUN | 0.497802 | 1.162110 | 1.348626 | 0.002425 | 0.002574 | 0.002795 |
| deep_copy.test | RUN | 0.421757 | 1.062623 | 1.136513 | 0.002492 | 0.002403 | 0.002799 |
| display_expr.test | RUN | 0.493303 | 1.255780 | 1.408810 | 0.002966 | 0.002645 | 0.002472 |
| deduce_domain.test | RUN | 0.394874 | 0.886614 | 1.047930 | 0.002537 | 0.002848 | 0.002439 |
| env_var.test | RUN | 0.543358 | 2.018500 | 1.661591 | 0.003151 | 0.003038 | 0.003340 |
| examples.test | RUN | 0.502208 | 1.424718 | 1.599463 | 0.002624 | 0.002416 | 0.002604 |
| external_transforms.test | RUN | 0.496198 | 1.238342 | 1.404357 | 0.003035 | 0.002444 | 0.002687 |
| lambda.test | RUN | 0.484543 | 1.235708 | 1.444924 | 0.002498 | 0.002685 | 0.002394 |
| make_expr.test | RUN | 0.489050 | 2.000896 | 1.492173 | 0.003354 | 0.003650 | 0.003524 |
| matches.test | RUN | 0.446167 | 1.011804 | 1.247609 | 0.002642 | 0.002521 | 0.002491 |
| flatten.test | RUN | 0.770329 | 2.923533 | 3.063249 | 0.002599 | 0.002924 | 0.002765 |
| switch.test | RUN | 0.427634 | 1.051127 | 1.138304 | 0.002870 | 0.002737 | 0.002570 |
| toy_spirit.test | RUN | 0.482114 | 1.302085 | 1.485304 | 0.002824 | 0.002828 | 0.002769 |
| toy_spirit2.test | RUN | 0.519467 | 1.358410 | 1.668812 | 0.002538 | 0.002811 | 0.002437 |
| make.test | RUN | 0.421366 | 1.262751 | 1.143139 | 0.003298 | 0.003092 | 0.003076 |
| mem_ptr.test | RUN | 0.531926 | 2.112753 | 1.699892 | 0.002955 | 0.003339 | 0.003578 |
| mpl.test | RUN | 0.485056 | 1.072162 | 1.300466 | 0.002605 | 0.002817 | 0.002683 |
| noinvoke.test | RUN | 0.401014 | 0.839927 | 1.059449 | 0.002808 | 0.002718 | 0.002657 |
| pack_expansion.test | RUN | 0.428239 | 1.355566 | 1.436586 | 0.002302 | 0.002244 | 0.002757 |
| protect.test | RUN | 0.377497 | 0.994234 | 0.856046 | 0.002124 | 0.002111 | 0.002144 |
| bug2407.test | COMPILE | 0.350977 | 0.623068 | 0.782492 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977× | 0.976×, 0.978× | 1.003× |
| clang | 0.984× | 1.001×, 0.967× | 1.023× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001524s | 0.001520s | 0.001491s | byte equality observed |
| constrained_ops.test | 10 | 0.001550s | 0.001503s | 0.001520s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001544s | 0.001462s | 0.001514s | byte equality observed |
| deduce_domain.test | 10 | 0.001531s | 0.001494s | 0.001502s | byte equality observed |
| deep_copy.test | 10 | 0.001527s | 0.001495s | 0.001496s | byte equality observed |
| display_expr.test | 10 | 0.001540s | 0.001516s | 0.001531s | byte equality observed |
| env_var.test | 10 | 0.001823s | 0.001840s | 0.001861s | byte equality observed |
| examples.test | 10 | 0.001557s | 0.001518s | 0.001538s | byte equality observed |
| external_transforms.test | 10 | 0.001547s | 0.001501s | 0.001595s | byte equality observed |
| flatten.test | 10 | 0.001622s | 0.001589s | 0.001600s | byte equality observed |
| lambda.test | 10 | 0.001530s | 0.001503s | 0.001496s | byte equality observed |
| make.test | 10 | 0.001726s | 0.001668s | 0.001704s | byte equality observed |
| make_expr.test | 10 | 0.001935s | 0.001928s | 0.001895s | byte equality observed |
| matches.test | 10 | 0.001511s | 0.001492s | 0.001508s | byte equality observed |
| mem_ptr.test | 9 | 0.001824s | 0.001797s | 0.001778s | byte equality observed |
| mpl.test | 10 | 0.001535s | 0.001496s | 0.001501s | byte equality observed |
| noinvoke.test | 10 | 0.001515s | 0.001487s | 0.001506s | byte equality observed |
| pack_expansion.test | 10 | 0.001589s | 0.001538s | 0.001545s | byte equality observed |
| protect.test | 10 | 0.001574s | 0.001534s | 0.001545s | byte equality observed |
| switch.test | 10 | 0.001514s | 0.001492s | 0.001473s | byte equality observed |
| toy_spirit.test | 10 | 0.001524s | 0.001475s | 0.001484s | byte equality observed |
| toy_spirit2.test | 10 | 0.001514s | 0.001483s | 0.001478s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
