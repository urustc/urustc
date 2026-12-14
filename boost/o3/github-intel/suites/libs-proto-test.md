# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.444909 | 1.193376 | 1.312752 | 0.002317 | 0.002178 | 0.002159 |
| constrained_ops.test | RUN | 0.511066 | 1.262214 | 1.585173 | 0.001957 | 0.002267 | 0.002124 |
| cpp-next_bug.test | RUN | 0.523669 | 1.363396 | 1.577525 | 0.002154 | 0.002081 | 0.002014 |
| deep_copy.test | RUN | 0.447411 | 1.210589 | 1.319714 | 0.001909 | 0.001981 | 0.002292 |
| display_expr.test | RUN | 0.523225 | 1.484246 | 1.671173 | 0.002134 | 0.002099 | 0.002048 |
| deduce_domain.test | RUN | 0.428157 | 1.042613 | 1.201078 | 0.001976 | 0.002212 | 0.002181 |
| env_var.test | RUN | 0.576516 | 2.640177 | 1.984835 | 0.002524 | 0.002283 | 0.002314 |
| examples.test | RUN | 0.562064 | 1.677329 | 1.823000 | 0.002172 | 0.002116 | 0.001968 |
| external_transforms.test | RUN | 0.539246 | 1.421784 | 1.669300 | 0.002288 | 0.002115 | 0.002208 |
| lambda.test | RUN | 0.523421 | 1.463855 | 1.654323 | 0.002268 | 0.002069 | 0.002077 |
| make_expr.test | RUN | 0.526243 | 2.403372 | 1.779596 | 0.002629 | 0.002595 | 0.002517 |
| matches.test | RUN | 0.471120 | 1.194292 | 1.452821 | 0.002448 | 0.002118 | 0.002040 |
| flatten.test | RUN | 0.927528 | 3.463474 | 3.562135 | 0.002589 | 0.002183 | 0.002072 |
| switch.test | RUN | 0.465687 | 1.192089 | 1.361326 | 0.002418 | 0.002121 | 0.001850 |
| toy_spirit.test | RUN | 0.523228 | 1.506547 | 1.736582 | 0.002333 | 0.002203 | 0.002255 |
| toy_spirit2.test | RUN | 0.565616 | 1.596920 | 1.857682 | 0.002386 | 0.002232 | 0.002248 |
| make.test | RUN | 0.449477 | 1.555199 | 1.326680 | 0.002674 | 0.002283 | 0.002384 |
| mem_ptr.test | RUN | 0.594046 | 2.500870 | 1.992265 | 0.002443 | 0.002267 | 0.002502 |
| mpl.test | RUN | 0.514896 | 1.262475 | 1.493772 | 0.002084 | 0.002143 | 0.002129 |
| noinvoke.test | RUN | 0.439730 | 1.035537 | 1.248287 | 0.002417 | 0.002172 | 0.002176 |
| pack_expansion.test | RUN | 0.490402 | 1.565140 | 1.622056 | 0.001703 | 0.001560 | 0.002285 |
| protect.test | RUN | 0.415510 | 1.060940 | 0.923187 | 0.001742 | 0.001548 | 0.001560 |
| bug2407.test | COMPILE | 0.381683 | 0.661516 | 0.898729 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.998×, 0.995× | 0.992× |
| clang | 0.972× | 0.964×, 0.979× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001267s | 0.001268s | 0.001242s | byte equality observed |
| constrained_ops.test | 10 | 0.001280s | 0.001272s | 0.001213s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001238s | 0.001230s | 0.001204s | byte equality observed |
| deduce_domain.test | 10 | 0.001249s | 0.001282s | 0.001218s | byte equality observed |
| deep_copy.test | 10 | 0.001238s | 0.001273s | 0.001221s | byte equality observed |
| display_expr.test | 10 | 0.001261s | 0.001259s | 0.001245s | byte equality observed |
| env_var.test | 10 | 0.001364s | 0.001382s | 0.001334s | byte equality observed |
| examples.test | 10 | 0.001315s | 0.001266s | 0.001238s | byte equality observed |
| external_transforms.test | 10 | 0.001244s | 0.001268s | 0.001244s | byte equality observed |
| flatten.test | 10 | 0.001303s | 0.001289s | 0.001247s | byte equality observed |
| lambda.test | 10 | 0.001259s | 0.001228s | 0.001228s | byte equality observed |
| make.test | 10 | 0.001313s | 0.001315s | 0.001268s | byte equality observed |
| make_expr.test | 10 | 0.001428s | 0.001416s | 0.001427s | byte equality observed |
| matches.test | 10 | 0.001280s | 0.001276s | 0.001209s | byte equality observed |
| mem_ptr.test | 10 | 0.001383s | 0.001362s | 0.001387s | byte equality observed |
| mpl.test | 10 | 0.001253s | 0.001269s | 0.001244s | byte equality observed |
| noinvoke.test | 10 | 0.001272s | 0.001201s | 0.001217s | byte equality observed |
| pack_expansion.test | 10 | 0.001273s | 0.001260s | 0.001248s | byte equality observed |
| protect.test | 10 | 0.001271s | 0.001270s | 0.001228s | byte equality observed |
| switch.test | 10 | 0.001275s | 0.001239s | 0.001215s | byte equality observed |
| toy_spirit.test | 10 | 0.001275s | 0.001260s | 0.001225s | byte equality observed |
| toy_spirit2.test | 10 | 0.001276s | 0.001244s | 0.001213s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
