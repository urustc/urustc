# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.434169 | 1.159344 | 1.279503 | 0.002295 | 0.002124 | 0.001701 |
| constrained_ops.test | RUN | 0.493676 | 1.241883 | 1.420519 | 0.002161 | 0.002087 | 0.001594 |
| cpp-next_bug.test | RUN | 0.501482 | 1.346542 | 1.537766 | 0.001874 | 0.002125 | 0.001764 |
| deep_copy.test | RUN | 0.432117 | 1.200098 | 1.256685 | 0.002070 | 0.002023 | 0.001730 |
| display_expr.test | RUN | 0.520070 | 1.466946 | 1.563948 | 0.002054 | 0.002003 | 0.001746 |
| deduce_domain.test | RUN | 0.408968 | 1.044421 | 1.148408 | 0.002133 | 0.002167 | 0.001691 |
| env_var.test | RUN | 0.559146 | 2.599127 | 1.891910 | 0.002154 | 0.002292 | 0.002109 |
| examples.test | RUN | 0.527556 | 1.649633 | 1.746507 | 0.001971 | 0.001978 | 0.001816 |
| external_transforms.test | RUN | 0.521060 | 1.417665 | 1.594516 | 0.002224 | 0.001885 | 0.001954 |
| lambda.test | RUN | 0.508736 | 1.441645 | 1.591934 | 0.002229 | 0.001951 | 0.001772 |
| make_expr.test | RUN | 0.508939 | 2.384187 | 1.696518 | 0.002205 | 0.002462 | 0.002247 |
| matches.test | RUN | 0.455645 | 1.170358 | 1.370330 | 0.001951 | 0.001996 | 0.001808 |
| flatten.test | RUN | 0.839881 | 3.471894 | 3.356239 | 0.002163 | 0.002154 | 0.001762 |
| switch.test | RUN | 0.443410 | 1.171980 | 1.290655 | 0.002157 | 0.002118 | 0.001716 |
| toy_spirit.test | RUN | 0.505684 | 1.491565 | 1.640543 | 0.002150 | 0.002180 | 0.001900 |
| toy_spirit2.test | RUN | 0.531266 | 1.592058 | 1.818759 | 0.001959 | 0.001944 | 0.001800 |
| make.test | RUN | 0.433332 | 1.502328 | 1.285876 | 0.002280 | 0.002196 | 0.001942 |
| mem_ptr.test | RUN | 0.559497 | 2.506873 | 1.860881 | 0.002124 | 0.002307 | 0.002016 |
| mpl.test | RUN | 0.492876 | 1.234981 | 1.406185 | 0.002032 | 0.001799 | 0.001794 |
| noinvoke.test | RUN | 0.416433 | 1.045184 | 1.174556 | 0.001880 | 0.002049 | 0.001752 |
| pack_expansion.test | RUN | 0.448989 | 1.534309 | 1.578700 | 0.001537 | 0.001483 | 0.001872 |
| protect.test | RUN | 0.413448 | 0.990627 | 0.862389 | 0.001441 | 0.001497 | 0.001301 |
| bug2407.test | COMPILE | 0.384249 | 0.714279 | 0.856666 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 0.995×, 1.028× | 1.004× |
| clang | 0.980× | 0.976×, 0.983× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001254s | 0.001316s | 0.001242s | byte equality observed |
| constrained_ops.test | 10 | 0.001237s | 0.001241s | 0.001232s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001228s | 0.001272s | 0.001219s | byte equality observed |
| deduce_domain.test | 10 | 0.001238s | 0.001255s | 0.001207s | byte equality observed |
| deep_copy.test | 10 | 0.001239s | 0.001255s | 0.001212s | byte equality observed |
| display_expr.test | 10 | 0.001232s | 0.001252s | 0.001196s | byte equality observed |
| env_var.test | 10 | 0.001365s | 0.001401s | 0.001324s | byte equality observed |
| examples.test | 10 | 0.001291s | 0.001291s | 0.001238s | byte equality observed |
| external_transforms.test | 10 | 0.001255s | 0.001273s | 0.001236s | byte equality observed |
| flatten.test | 10 | 0.001257s | 0.001302s | 0.001241s | byte equality observed |
| lambda.test | 10 | 0.001214s | 0.001265s | 0.001192s | byte equality observed |
| make.test | 10 | 0.001324s | 0.001324s | 0.001271s | byte equality observed |
| make_expr.test | 10 | 0.001413s | 0.001425s | 0.001380s | byte equality observed |
| matches.test | 10 | 0.001292s | 0.001273s | 0.001206s | byte equality observed |
| mem_ptr.test | 10 | 0.001364s | 0.001383s | 0.001313s | byte equality observed |
| mpl.test | 10 | 0.001235s | 0.001241s | 0.001220s | byte equality observed |
| noinvoke.test | 10 | 0.001204s | 0.001243s | 0.001245s | byte equality observed |
| pack_expansion.test | 10 | 0.001258s | 0.001284s | 0.001207s | byte equality observed |
| protect.test | 10 | 0.001235s | 0.001274s | 0.001229s | byte equality observed |
| switch.test | 10 | 0.001238s | 0.001254s | 0.001196s | byte equality observed |
| toy_spirit.test | 10 | 0.001216s | 0.001226s | 0.001211s | byte equality observed |
| toy_spirit2.test | 10 | 0.001261s | 0.001257s | 0.001191s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
