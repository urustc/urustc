# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.445467 | 1.212704 | 1.361421 | 0.002116 | 0.002139 | 0.002244 |
| constrained_ops.test | RUN | 0.499442 | 1.288328 | 1.491455 | 0.001953 | 0.002250 | 0.002259 |
| cpp-next_bug.test | RUN | 0.507355 | 1.405973 | 1.617970 | 0.002007 | 0.002051 | 0.002074 |
| deep_copy.test | RUN | 0.442086 | 1.222333 | 1.320301 | 0.002126 | 0.002399 | 0.002248 |
| display_expr.test | RUN | 0.519579 | 1.558835 | 1.642579 | 0.002108 | 0.002345 | 0.002248 |
| deduce_domain.test | RUN | 0.414923 | 1.066122 | 1.198281 | 0.002022 | 0.001986 | 0.002048 |
| env_var.test | RUN | 0.567074 | 2.672829 | 1.978041 | 0.002249 | 0.002404 | 0.001987 |
| examples.test | RUN | 0.542460 | 1.724923 | 1.853654 | 0.002215 | 0.002478 | 0.002042 |
| external_transforms.test | RUN | 0.520702 | 1.446971 | 1.643624 | 0.002117 | 0.002103 | 0.002135 |
| lambda.test | RUN | 0.513014 | 1.475444 | 1.696663 | 0.002149 | 0.002247 | 0.002073 |
| make_expr.test | RUN | 0.514362 | 2.466539 | 1.748924 | 0.002459 | 0.002672 | 0.002262 |
| matches.test | RUN | 0.460861 | 1.209619 | 1.430992 | 0.002234 | 0.002204 | 0.002114 |
| flatten.test | RUN | 0.859486 | 3.597636 | 3.538180 | 0.002292 | 0.002482 | 0.002125 |
| switch.test | RUN | 0.444311 | 1.205092 | 1.355247 | 0.002262 | 0.002402 | 0.002142 |
| toy_spirit.test | RUN | 0.512656 | 1.557985 | 1.724360 | 0.002345 | 0.002354 | 0.002173 |
| toy_spirit2.test | RUN | 0.552918 | 1.671513 | 1.824305 | 0.002123 | 0.002209 | 0.002041 |
| make.test | RUN | 0.442428 | 1.554135 | 1.330309 | 0.002324 | 0.002394 | 0.002072 |
| mem_ptr.test | RUN | 0.560149 | 2.605650 | 1.965802 | 0.002408 | 0.002555 | 0.002186 |
| mpl.test | RUN | 0.492813 | 1.272902 | 1.459924 | 0.001916 | 0.002325 | 0.002055 |
| noinvoke.test | RUN | 0.417296 | 1.089831 | 1.196546 | 0.002255 | 0.002207 | 0.001897 |
| pack_expansion.test | RUN | 0.461533 | 1.569388 | 1.617097 | 0.001632 | 0.001693 | 0.002041 |
| protect.test | RUN | 0.382689 | 1.080373 | 0.888253 | 0.001603 | 0.001668 | 0.001446 |
| bug2407.test | COMPILE | 0.349314 | 0.757176 | 0.965418 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.983×, 1.002× | 1.000× |
| clang | 0.978× | 0.970×, 0.985× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001314s | 0.001318s | 0.001283s | byte equality observed |
| constrained_ops.test | 10 | 0.001279s | 0.001285s | 0.001303s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001276s | 0.001251s | 0.001244s | byte equality observed |
| deduce_domain.test | 10 | 0.001278s | 0.001276s | 0.001266s | byte equality observed |
| deep_copy.test | 10 | 0.001265s | 0.001244s | 0.001271s | byte equality observed |
| display_expr.test | 10 | 0.001291s | 0.001282s | 0.001256s | byte equality observed |
| env_var.test | 10 | 0.001425s | 0.001371s | 0.001361s | byte equality observed |
| examples.test | 10 | 0.001297s | 0.001332s | 0.001265s | byte equality observed |
| external_transforms.test | 10 | 0.001299s | 0.001275s | 0.001267s | byte equality observed |
| flatten.test | 10 | 0.001283s | 0.001288s | 0.001290s | byte equality observed |
| lambda.test | 10 | 0.001300s | 0.001248s | 0.001283s | byte equality observed |
| make.test | 10 | 0.001330s | 0.001305s | 0.001300s | byte equality observed |
| make_expr.test | 10 | 0.001448s | 0.001420s | 0.001428s | byte equality observed |
| matches.test | 10 | 0.001290s | 0.001259s | 0.001280s | byte equality observed |
| mem_ptr.test | 10 | 0.001386s | 0.001399s | 0.001374s | byte equality observed |
| mpl.test | 10 | 0.001291s | 0.001285s | 0.001253s | byte equality observed |
| noinvoke.test | 10 | 0.001250s | 0.001229s | 0.001241s | byte equality observed |
| pack_expansion.test | 10 | 0.001293s | 0.001285s | 0.001258s | byte equality observed |
| protect.test | 10 | 0.001288s | 0.001270s | 0.001272s | byte equality observed |
| switch.test | 10 | 0.001258s | 0.001266s | 0.001251s | byte equality observed |
| toy_spirit.test | 10 | 0.001290s | 0.001238s | 0.001275s | byte equality observed |
| toy_spirit2.test | 10 | 0.001287s | 0.001270s | 0.001262s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
