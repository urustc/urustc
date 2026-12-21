# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.449288 | 1.197228 | 1.322715 | 0.002077 | 0.002261 | 0.002247 |
| constrained_ops.test | RUN | 0.512294 | 1.263235 | 1.472334 | 0.001926 | 0.002262 | 0.001952 |
| cpp-next_bug.test | RUN | 0.523291 | 1.380613 | 1.508840 | 0.001861 | 0.002129 | 0.002093 |
| deep_copy.test | RUN | 0.439554 | 1.188219 | 1.375405 | 0.002046 | 0.002199 | 0.002129 |
| display_expr.test | RUN | 0.524519 | 1.496740 | 1.604622 | 0.002120 | 0.002126 | 0.001840 |
| deduce_domain.test | RUN | 0.417491 | 1.072226 | 1.250240 | 0.002294 | 0.002296 | 0.001900 |
| env_var.test | RUN | 0.570224 | 2.617177 | 1.919207 | 0.002234 | 0.002434 | 0.002308 |
| examples.test | RUN | 0.545465 | 1.700567 | 1.782451 | 0.002048 | 0.002197 | 0.002051 |
| external_transforms.test | RUN | 0.529056 | 1.432018 | 1.617126 | 0.002284 | 0.001986 | 0.002055 |
| lambda.test | RUN | 0.519298 | 1.469302 | 1.624322 | 0.001995 | 0.002138 | 0.001784 |
| make_expr.test | RUN | 0.522241 | 2.436168 | 1.733911 | 0.002395 | 0.002576 | 0.002375 |
| matches.test | RUN | 0.461939 | 1.185455 | 1.415686 | 0.001976 | 0.002301 | 0.001936 |
| flatten.test | RUN | 0.847208 | 3.549760 | 3.474005 | 0.002294 | 0.002335 | 0.002034 |
| switch.test | RUN | 0.452937 | 1.198528 | 1.326822 | 0.002065 | 0.002219 | 0.001984 |
| toy_spirit.test | RUN | 0.521769 | 1.540475 | 1.733893 | 0.002367 | 0.002461 | 0.002054 |
| toy_spirit2.test | RUN | 0.549822 | 1.627244 | 1.867133 | 0.001954 | 0.002128 | 0.001830 |
| make.test | RUN | 0.436489 | 1.550689 | 1.334189 | 0.002414 | 0.002383 | 0.002174 |
| mem_ptr.test | RUN | 0.560366 | 2.586286 | 1.955548 | 0.002315 | 0.002675 | 0.002231 |
| mpl.test | RUN | 0.498021 | 1.254527 | 1.460272 | 0.001924 | 0.002081 | 0.002004 |
| noinvoke.test | RUN | 0.427064 | 1.065212 | 1.218888 | 0.002003 | 0.002290 | 0.001959 |
| pack_expansion.test | RUN | 0.511013 | 1.578488 | 1.628245 | 0.001599 | 0.001627 | 0.002212 |
| protect.test | RUN | 0.316871 | 1.107833 | 0.981189 | 0.001502 | 0.001679 | 0.001409 |
| bug2407.test | COMPILE | 0.367132 | 0.757770 | 0.869909 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.988×, 1.006× | 1.002× |
| clang | 0.984× | 0.988×, 0.980× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001274s | 0.001281s | 0.001280s | byte equality observed |
| constrained_ops.test | 10 | 0.001271s | 0.001278s | 0.001263s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001254s | 0.001253s | 0.001243s | byte equality observed |
| deduce_domain.test | 10 | 0.001246s | 0.001274s | 0.001264s | byte equality observed |
| deep_copy.test | 10 | 0.001237s | 0.001249s | 0.001208s | byte equality observed |
| display_expr.test | 10 | 0.001246s | 0.001241s | 0.001249s | byte equality observed |
| env_var.test | 10 | 0.001367s | 0.001399s | 0.001335s | byte equality observed |
| examples.test | 10 | 0.001289s | 0.001273s | 0.001264s | byte equality observed |
| external_transforms.test | 10 | 0.001270s | 0.001258s | 0.001245s | byte equality observed |
| flatten.test | 10 | 0.001294s | 0.001280s | 0.001261s | byte equality observed |
| lambda.test | 10 | 0.001251s | 0.001244s | 0.001241s | byte equality observed |
| make.test | 10 | 0.001326s | 0.001314s | 0.001271s | byte equality observed |
| make_expr.test | 10 | 0.001422s | 0.001416s | 0.001406s | byte equality observed |
| matches.test | 10 | 0.001296s | 0.001263s | 0.001239s | byte equality observed |
| mem_ptr.test | 10 | 0.001375s | 0.001380s | 0.001363s | byte equality observed |
| mpl.test | 10 | 0.001253s | 0.001279s | 0.001212s | byte equality observed |
| noinvoke.test | 10 | 0.001241s | 0.001278s | 0.001220s | byte equality observed |
| pack_expansion.test | 10 | 0.001274s | 0.001261s | 0.001257s | byte equality observed |
| protect.test | 10 | 0.001276s | 0.001272s | 0.001237s | byte equality observed |
| switch.test | 10 | 0.001283s | 0.001273s | 0.001201s | byte equality observed |
| toy_spirit.test | 10 | 0.001224s | 0.001262s | 0.001211s | byte equality observed |
| toy_spirit2.test | 10 | 0.001244s | 0.001264s | 0.001213s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
