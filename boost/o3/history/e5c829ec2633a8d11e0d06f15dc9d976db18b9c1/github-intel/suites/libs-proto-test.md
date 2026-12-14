# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.433070 | 1.189622 | 1.313337 | 0.002245 | 0.002401 | 0.001910 |
| constrained_ops.test | RUN | 0.492610 | 1.263232 | 1.476351 | 0.002065 | 0.002212 | 0.001870 |
| cpp-next_bug.test | RUN | 0.505780 | 1.385969 | 1.510983 | 0.001864 | 0.002136 | 0.001916 |
| deep_copy.test | RUN | 0.432744 | 1.183588 | 1.343386 | 0.001813 | 0.002027 | 0.001846 |
| display_expr.test | RUN | 0.513367 | 1.499416 | 1.621348 | 0.002011 | 0.002161 | 0.001946 |
| deduce_domain.test | RUN | 0.410486 | 1.066083 | 1.186190 | 0.002210 | 0.001841 | 0.001909 |
| env_var.test | RUN | 0.557110 | 2.641726 | 1.939607 | 0.002255 | 0.002377 | 0.002249 |
| examples.test | RUN | 0.534763 | 1.687374 | 1.797399 | 0.001928 | 0.001841 | 0.001973 |
| external_transforms.test | RUN | 0.519343 | 1.445138 | 1.619343 | 0.002216 | 0.002292 | 0.001976 |
| lambda.test | RUN | 0.510004 | 1.456877 | 1.634641 | 0.002010 | 0.002186 | 0.001809 |
| make_expr.test | RUN | 0.504663 | 2.401621 | 1.731241 | 0.002256 | 0.002579 | 0.002322 |
| matches.test | RUN | 0.459086 | 1.192133 | 1.420922 | 0.002128 | 0.002037 | 0.002008 |
| flatten.test | RUN | 0.874027 | 3.502434 | 3.456336 | 0.002222 | 0.002435 | 0.001914 |
| switch.test | RUN | 0.446755 | 1.188891 | 1.315221 | 0.002003 | 0.002271 | 0.001816 |
| toy_spirit.test | RUN | 0.500622 | 1.544714 | 1.707996 | 0.002074 | 0.002570 | 0.002104 |
| toy_spirit2.test | RUN | 0.536459 | 1.642834 | 1.847904 | 0.002020 | 0.002219 | 0.001901 |
| make.test | RUN | 0.427114 | 1.528059 | 1.317914 | 0.002266 | 0.002382 | 0.002070 |
| mem_ptr.test | RUN | 0.566438 | 2.564640 | 1.948413 | 0.002179 | 0.002476 | 0.002180 |
| mpl.test | RUN | 0.488701 | 1.248852 | 1.461263 | 0.001938 | 0.002265 | 0.001833 |
| noinvoke.test | RUN | 0.423942 | 1.067522 | 1.177591 | 0.002078 | 0.002261 | 0.001956 |
| pack_expansion.test | RUN | 0.463791 | 1.570025 | 1.491166 | 0.001588 | 0.002336 | 0.001509 |
| protect.test | RUN | 0.417967 | 1.125847 | 1.007687 | 0.001533 | 0.001662 | 0.001467 |
| bug2407.test | COMPILE | 0.388560 | 0.718067 | 0.861918 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.992×, 0.999× | 1.003× |
| clang | 0.973× | 0.970×, 0.975× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001279s | 0.001285s | 0.001255s | byte equality observed |
| constrained_ops.test | 10 | 0.001245s | 0.001255s | 0.001275s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001275s | 0.001247s | 0.001221s | byte equality observed |
| deduce_domain.test | 10 | 0.001275s | 0.001228s | 0.001248s | byte equality observed |
| deep_copy.test | 10 | 0.001251s | 0.001243s | 0.001212s | byte equality observed |
| display_expr.test | 8 | 0.001269s | 0.001233s | 0.001249s | byte equality observed |
| env_var.test | 5 | 0.001383s | 0.001365s | 0.001414s | byte equality observed |
| examples.test | 10 | 0.001261s | 0.001248s | 0.001232s | byte equality observed |
| external_transforms.test | 10 | 0.001278s | 0.001255s | 0.001271s | byte equality observed |
| flatten.test | 10 | 0.001278s | 0.001281s | 0.001266s | byte equality observed |
| lambda.test | 10 | 0.001269s | 0.001221s | 0.001204s | byte equality observed |
| make.test | 10 | 0.001327s | 0.001341s | 0.001273s | byte equality observed |
| make_expr.test | 10 | 0.001446s | 0.001404s | 0.001436s | byte equality observed |
| matches.test | 10 | 0.001255s | 0.001251s | 0.001256s | byte equality observed |
| mem_ptr.test | 10 | 0.001383s | 0.001360s | 0.001352s | byte equality observed |
| mpl.test | 10 | 0.001259s | 0.001247s | 0.001220s | byte equality observed |
| noinvoke.test | 10 | 0.001250s | 0.001244s | 0.001240s | byte equality observed |
| pack_expansion.test | 10 | 0.001277s | 0.001277s | 0.001256s | byte equality observed |
| protect.test | 10 | 0.001282s | 0.001282s | 0.001219s | byte equality observed |
| switch.test | 10 | 0.001256s | 0.001245s | 0.001197s | byte equality observed |
| toy_spirit.test | 10 | 0.001276s | 0.001232s | 0.001210s | byte equality observed |
| toy_spirit2.test | 10 | 0.001257s | 0.001239s | 0.001224s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
