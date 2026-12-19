# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.432116 | 1.204932 | 1.315050 | 0.002123 | 0.002372 | 0.001988 |
| constrained_ops.test | RUN | 0.494469 | 1.273947 | 1.563519 | 0.002190 | 0.002218 | 0.001974 |
| cpp-next_bug.test | RUN | 0.512927 | 1.367252 | 1.549706 | 0.001926 | 0.001926 | 0.002007 |
| deep_copy.test | RUN | 0.431011 | 1.225027 | 1.300789 | 0.001840 | 0.001961 | 0.001938 |
| display_expr.test | RUN | 0.519650 | 1.517163 | 1.635676 | 0.002062 | 0.002018 | 0.002011 |
| deduce_domain.test | RUN | 0.409542 | 1.057644 | 1.221950 | 0.002071 | 0.002204 | 0.001936 |
| env_var.test | RUN | 0.550897 | 2.674803 | 1.940393 | 0.002056 | 0.002400 | 0.002404 |
| examples.test | RUN | 0.532522 | 1.685764 | 1.825754 | 0.002038 | 0.001973 | 0.002188 |
| external_transforms.test | RUN | 0.512137 | 1.461462 | 1.624402 | 0.001878 | 0.002328 | 0.002089 |
| lambda.test | RUN | 0.497784 | 1.474487 | 1.672274 | 0.002111 | 0.002188 | 0.002091 |
| make_expr.test | RUN | 0.499815 | 2.467295 | 1.763615 | 0.002226 | 0.002603 | 0.002494 |
| matches.test | RUN | 0.446022 | 1.208359 | 1.408442 | 0.001842 | 0.002372 | 0.002002 |
| flatten.test | RUN | 0.822789 | 3.625344 | 3.545414 | 0.002001 | 0.002483 | 0.002124 |
| switch.test | RUN | 0.440196 | 1.200896 | 1.331126 | 0.002178 | 0.002410 | 0.002078 |
| toy_spirit.test | RUN | 0.494089 | 1.542671 | 1.717480 | 0.002042 | 0.002378 | 0.002047 |
| toy_spirit2.test | RUN | 0.527074 | 1.653757 | 1.807944 | 0.002046 | 0.002268 | 0.002203 |
| make.test | RUN | 0.427092 | 1.535533 | 1.310151 | 0.002168 | 0.002549 | 0.002361 |
| mem_ptr.test | RUN | 0.553659 | 2.597954 | 2.028008 | 0.002336 | 0.002500 | 0.002267 |
| mpl.test | RUN | 0.485222 | 1.272176 | 1.474733 | 0.001894 | 0.002220 | 0.001880 |
| noinvoke.test | RUN | 0.406617 | 1.079933 | 1.217248 | 0.001887 | 0.002304 | 0.002156 |
| pack_expansion.test | RUN | 0.436364 | 1.548070 | 1.624951 | 0.002269 | 0.001694 | 0.002306 |
| protect.test | RUN | 0.370466 | 1.047085 | 1.025298 | 0.001431 | 0.001671 | 0.001487 |
| bug2407.test | COMPILE | 0.330482 | 0.762608 | 0.728225 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.989×, 0.985× | 1.010× |
| clang | 0.981× | 0.981×, 0.981× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001278s | 0.001235s | 0.001230s | byte equality observed |
| constrained_ops.test | 10 | 0.001280s | 0.001264s | 0.001278s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001265s | 0.001201s | 0.001226s | byte equality observed |
| deduce_domain.test | 10 | 0.001251s | 0.001234s | 0.001241s | byte equality observed |
| deep_copy.test | 10 | 0.001247s | 0.001227s | 0.001236s | byte equality observed |
| display_expr.test | 10 | 0.001257s | 0.001244s | 0.001244s | byte equality observed |
| env_var.test | 10 | 0.001360s | 0.001372s | 0.001397s | byte equality observed |
| examples.test | 10 | 0.001303s | 0.001241s | 0.001242s | byte equality observed |
| external_transforms.test | 10 | 0.001291s | 0.001247s | 0.001275s | byte equality observed |
| flatten.test | 10 | 0.001289s | 0.001288s | 0.001262s | byte equality observed |
| lambda.test | 10 | 0.001238s | 0.001226s | 0.001233s | byte equality observed |
| make.test | 10 | 0.001326s | 0.001312s | 0.001316s | byte equality observed |
| make_expr.test | 10 | 0.001415s | 0.001377s | 0.001404s | byte equality observed |
| matches.test | 10 | 0.001259s | 0.001263s | 0.001229s | byte equality observed |
| mem_ptr.test | 10 | 0.001376s | 0.001336s | 0.001344s | byte equality observed |
| mpl.test | 10 | 0.001258s | 0.001247s | 0.001250s | byte equality observed |
| noinvoke.test | 10 | 0.001230s | 0.001218s | 0.001273s | byte equality observed |
| pack_expansion.test | 10 | 0.001262s | 0.001256s | 0.001225s | byte equality observed |
| protect.test | 10 | 0.001268s | 0.001218s | 0.001243s | byte equality observed |
| switch.test | 10 | 0.001254s | 0.001231s | 0.001222s | byte equality observed |
| toy_spirit.test | 10 | 0.001245s | 0.001205s | 0.001225s | byte equality observed |
| toy_spirit2.test | 10 | 0.001225s | 0.001234s | 0.001196s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
