# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.440036 | 1.183695 | 1.294759 | 0.002081 | 0.002111 | 0.001642 |
| constrained_ops.test | RUN | 0.497374 | 1.281685 | 1.550609 | 0.001986 | 0.002226 | 0.001954 |
| cpp-next_bug.test | RUN | 0.515334 | 1.367058 | 1.538816 | 0.001822 | 0.001964 | 0.001991 |
| deep_copy.test | RUN | 0.432161 | 1.230592 | 1.281910 | 0.001730 | 0.002038 | 0.001767 |
| display_expr.test | RUN | 0.523145 | 1.507458 | 1.613707 | 0.001945 | 0.002186 | 0.001908 |
| deduce_domain.test | RUN | 0.413279 | 1.054748 | 1.221242 | 0.001822 | 0.001876 | 0.001706 |
| env_var.test | RUN | 0.572615 | 2.667011 | 1.929435 | 0.002344 | 0.002451 | 0.002289 |
| examples.test | RUN | 0.541944 | 1.670240 | 1.806505 | 0.002026 | 0.002039 | 0.001931 |
| external_transforms.test | RUN | 0.526707 | 1.449162 | 1.612529 | 0.002150 | 0.002144 | 0.002101 |
| lambda.test | RUN | 0.511122 | 1.470379 | 1.618436 | 0.002033 | 0.002083 | 0.001954 |
| make_expr.test | RUN | 0.519161 | 2.440165 | 1.748917 | 0.002347 | 0.002650 | 0.002281 |
| matches.test | RUN | 0.461488 | 1.193657 | 1.417839 | 0.002032 | 0.002204 | 0.002127 |
| flatten.test | RUN | 0.842466 | 3.574061 | 3.513009 | 0.002118 | 0.002377 | 0.001882 |
| switch.test | RUN | 0.448228 | 1.196067 | 1.313470 | 0.002208 | 0.002224 | 0.001943 |
| toy_spirit.test | RUN | 0.518981 | 1.542785 | 1.725331 | 0.002079 | 0.002238 | 0.002052 |
| toy_spirit2.test | RUN | 0.543190 | 1.654401 | 1.816286 | 0.002072 | 0.002156 | 0.001905 |
| make.test | RUN | 0.442568 | 1.544377 | 1.305047 | 0.002331 | 0.002223 | 0.002116 |
| mem_ptr.test | RUN | 0.566019 | 2.589482 | 2.006117 | 0.002113 | 0.002522 | 0.002092 |
| mpl.test | RUN | 0.496102 | 1.253040 | 1.439051 | 0.002096 | 0.002087 | 0.001939 |
| noinvoke.test | RUN | 0.424239 | 1.070874 | 1.204328 | 0.001997 | 0.002036 | 0.001836 |
| pack_expansion.test | RUN | 0.447671 | 1.560993 | 1.594947 | 0.001606 | 0.001599 | 0.001926 |
| protect.test | RUN | 0.398297 | 1.027328 | 0.859151 | 0.001530 | 0.001648 | 0.001456 |
| bug2407.test | COMPILE | 0.371582 | 0.761381 | 0.872907 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.992×, 0.989× | 0.993× |
| clang | 0.975× | 0.974×, 0.976× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001303s | 0.001288s | 0.001224s | byte equality observed |
| constrained_ops.test | 10 | 0.001280s | 0.001262s | 0.001251s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001267s | 0.001241s | 0.001232s | byte equality observed |
| deduce_domain.test | 10 | 0.001270s | 0.001264s | 0.001251s | byte equality observed |
| deep_copy.test | 10 | 0.001246s | 0.001260s | 0.001239s | byte equality observed |
| display_expr.test | 10 | 0.001268s | 0.001278s | 0.001231s | byte equality observed |
| env_var.test | 10 | 0.001390s | 0.001410s | 0.001350s | byte equality observed |
| examples.test | 10 | 0.001315s | 0.001280s | 0.001284s | byte equality observed |
| external_transforms.test | 10 | 0.001302s | 0.001269s | 0.001244s | byte equality observed |
| flatten.test | 10 | 0.001297s | 0.001305s | 0.001290s | byte equality observed |
| lambda.test | 10 | 0.001270s | 0.001252s | 0.001228s | byte equality observed |
| make.test | 10 | 0.001389s | 0.001344s | 0.001307s | byte equality observed |
| make_expr.test | 10 | 0.001466s | 0.001453s | 0.001378s | byte equality observed |
| matches.test | 10 | 0.001295s | 0.001297s | 0.001257s | byte equality observed |
| mem_ptr.test | 10 | 0.001410s | 0.001380s | 0.001331s | byte equality observed |
| mpl.test | 10 | 0.001286s | 0.001295s | 0.001256s | byte equality observed |
| noinvoke.test | 10 | 0.001270s | 0.001272s | 0.001266s | byte equality observed |
| pack_expansion.test | 10 | 0.001299s | 0.001290s | 0.001260s | byte equality observed |
| protect.test | 10 | 0.001303s | 0.001295s | 0.001268s | byte equality observed |
| switch.test | 10 | 0.001283s | 0.001279s | 0.001244s | byte equality observed |
| toy_spirit.test | 10 | 0.001279s | 0.001286s | 0.001263s | byte equality observed |
| toy_spirit2.test | 10 | 0.001284s | 0.001276s | 0.001259s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
