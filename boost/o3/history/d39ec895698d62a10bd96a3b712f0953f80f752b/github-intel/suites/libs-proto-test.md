# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.463605 | 1.192899 | 1.320264 | 0.002402 | 0.002211 | 0.002016 |
| constrained_ops.test | RUN | 0.532260 | 1.287138 | 1.492484 | 0.001936 | 0.002309 | 0.002018 |
| cpp-next_bug.test | RUN | 0.529857 | 1.368072 | 1.530641 | 0.002077 | 0.001932 | 0.002200 |
| deep_copy.test | RUN | 0.450934 | 1.200762 | 1.391106 | 0.001899 | 0.002354 | 0.001962 |
| display_expr.test | RUN | 0.543669 | 1.543853 | 1.607691 | 0.002134 | 0.001875 | 0.002026 |
| deduce_domain.test | RUN | 0.431458 | 1.037395 | 1.250352 | 0.002036 | 0.002243 | 0.001922 |
| env_var.test | RUN | 0.579771 | 2.645785 | 1.924437 | 0.002404 | 0.002369 | 0.002450 |
| examples.test | RUN | 0.564191 | 1.717530 | 1.807977 | 0.002247 | 0.002160 | 0.001963 |
| external_transforms.test | RUN | 0.547173 | 1.442536 | 1.648032 | 0.002478 | 0.002209 | 0.001997 |
| lambda.test | RUN | 0.536911 | 1.474425 | 1.630884 | 0.002037 | 0.002036 | 0.001974 |
| make_expr.test | RUN | 0.538848 | 2.421681 | 1.735881 | 0.002459 | 0.002646 | 0.002460 |
| matches.test | RUN | 0.475419 | 1.207492 | 1.450368 | 0.002234 | 0.002035 | 0.001959 |
| flatten.test | RUN | 0.894229 | 3.547034 | 3.529633 | 0.002399 | 0.002285 | 0.002128 |
| switch.test | RUN | 0.459585 | 1.197072 | 1.332804 | 0.002294 | 0.002041 | 0.002038 |
| toy_spirit.test | RUN | 0.539194 | 1.523011 | 1.722586 | 0.002552 | 0.002074 | 0.002148 |
| toy_spirit2.test | RUN | 0.568445 | 1.593797 | 1.838861 | 0.002125 | 0.002239 | 0.002138 |
| make.test | RUN | 0.463183 | 1.530317 | 1.356891 | 0.002506 | 0.002422 | 0.002292 |
| mem_ptr.test | RUN | 0.586232 | 2.576310 | 1.964722 | 0.002214 | 0.002556 | 0.002320 |
| mpl.test | RUN | 0.515430 | 1.244736 | 1.465384 | 0.002245 | 0.002362 | 0.001961 |
| noinvoke.test | RUN | 0.437834 | 1.062471 | 1.221442 | 0.002366 | 0.002186 | 0.001938 |
| pack_expansion.test | RUN | 0.471584 | 1.551843 | 1.494624 | 0.001715 | 0.001626 | 0.001520 |
| protect.test | RUN | 0.416709 | 1.123777 | 1.035317 | 0.001696 | 0.001631 | 0.001490 |
| bug2407.test | COMPILE | 0.390532 | 0.773642 | 0.834644 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.994×, 0.996× | 1.013× |
| clang | 0.974× | 0.980×, 0.968× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001303s | 0.001265s | 0.001271s | byte equality observed |
| constrained_ops.test | 10 | 0.001296s | 0.001259s | 0.001282s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001251s | 0.001247s | 0.001242s | byte equality observed |
| deduce_domain.test | 10 | 0.001269s | 0.001227s | 0.001224s | byte equality observed |
| deep_copy.test | 10 | 0.001234s | 0.001243s | 0.001243s | byte equality observed |
| display_expr.test | 9 | 0.001277s | 0.001248s | 0.001263s | byte equality observed |
| env_var.test | 10 | 0.001395s | 0.001344s | 0.001373s | byte equality observed |
| examples.test | 10 | 0.001294s | 0.001293s | 0.001278s | byte equality observed |
| external_transforms.test | 10 | 0.001318s | 0.001241s | 0.001258s | byte equality observed |
| flatten.test | 10 | 0.001290s | 0.001280s | 0.001252s | byte equality observed |
| lambda.test | 10 | 0.001287s | 0.001234s | 0.001239s | byte equality observed |
| make.test | 10 | 0.001315s | 0.001320s | 0.001306s | byte equality observed |
| make_expr.test | 10 | 0.001428s | 0.001416s | 0.001408s | byte equality observed |
| matches.test | 10 | 0.001284s | 0.001286s | 0.001231s | byte equality observed |
| mem_ptr.test | 10 | 0.001367s | 0.001364s | 0.001357s | byte equality observed |
| mpl.test | 10 | 0.001257s | 0.001272s | 0.001220s | byte equality observed |
| noinvoke.test | 10 | 0.001232s | 0.001276s | 0.001250s | byte equality observed |
| pack_expansion.test | 10 | 0.001278s | 0.001277s | 0.001293s | byte equality observed |
| protect.test | 10 | 0.001260s | 0.001246s | 0.001256s | byte equality observed |
| switch.test | 10 | 0.001251s | 0.001245s | 0.001235s | byte equality observed |
| toy_spirit.test | 10 | 0.001277s | 0.001232s | 0.001243s | byte equality observed |
| toy_spirit2.test | 10 | 0.001268s | 0.001250s | 0.001229s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
