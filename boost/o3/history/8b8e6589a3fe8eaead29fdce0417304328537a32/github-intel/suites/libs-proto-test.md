# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.423805 | 1.177478 | 1.282273 | 0.001964 | 0.002083 | 0.001840 |
| constrained_ops.test | RUN | 0.488831 | 1.266616 | 1.451711 | 0.001759 | 0.002244 | 0.001856 |
| cpp-next_bug.test | RUN | 0.503393 | 1.370484 | 1.505557 | 0.001886 | 0.002104 | 0.001809 |
| deep_copy.test | RUN | 0.425602 | 1.198354 | 1.342829 | 0.001764 | 0.002462 | 0.001911 |
| display_expr.test | RUN | 0.501211 | 1.500615 | 1.621790 | 0.002038 | 0.002052 | 0.001890 |
| deduce_domain.test | RUN | 0.399143 | 1.059103 | 1.169288 | 0.001949 | 0.002107 | 0.002103 |
| env_var.test | RUN | 0.543722 | 2.622220 | 1.932689 | 0.002225 | 0.002313 | 0.002200 |
| examples.test | RUN | 0.521677 | 1.688073 | 1.794001 | 0.001775 | 0.002163 | 0.001844 |
| external_transforms.test | RUN | 0.504505 | 1.441045 | 1.617429 | 0.002182 | 0.002093 | 0.001959 |
| lambda.test | RUN | 0.495737 | 1.468515 | 1.614347 | 0.002031 | 0.002212 | 0.001789 |
| make_expr.test | RUN | 0.500737 | 2.425829 | 1.726589 | 0.002257 | 0.002615 | 0.002221 |
| matches.test | RUN | 0.445600 | 1.185067 | 1.388541 | 0.001861 | 0.002263 | 0.001504 |
| flatten.test | RUN | 0.817672 | 3.529697 | 3.461057 | 0.002110 | 0.002425 | 0.001875 |
| switch.test | RUN | 0.432876 | 1.204692 | 1.293739 | 0.001799 | 0.002170 | 0.001907 |
| toy_spirit.test | RUN | 0.500007 | 1.536915 | 1.720784 | 0.002136 | 0.002546 | 0.001889 |
| toy_spirit2.test | RUN | 0.525469 | 1.633366 | 1.786687 | 0.001959 | 0.002222 | 0.001996 |
| make.test | RUN | 0.426101 | 1.557414 | 1.307702 | 0.002164 | 0.002290 | 0.002063 |
| mem_ptr.test | RUN | 0.547223 | 2.548693 | 1.989434 | 0.002357 | 0.002550 | 0.002211 |
| mpl.test | RUN | 0.473997 | 1.272385 | 1.417778 | 0.001810 | 0.002329 | 0.001945 |
| noinvoke.test | RUN | 0.400872 | 1.053318 | 1.178233 | 0.001985 | 0.002388 | 0.001844 |
| pack_expansion.test | RUN | 0.435525 | 1.584253 | 1.602048 | 0.001480 | 0.002428 | 0.002070 |
| protect.test | RUN | 0.387355 | 1.032207 | 0.970397 | 0.001491 | 0.001635 | 0.001361 |
| bug2407.test | COMPILE | 0.357164 | 0.761924 | 0.714881 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.999×, 0.998× | 0.992× |
| clang | 0.976× | 0.981×, 0.972× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001294s | 0.001265s | 0.001223s | byte equality observed |
| constrained_ops.test | 10 | 0.001248s | 0.001222s | 0.001211s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001243s | 0.001247s | 0.001222s | byte equality observed |
| deduce_domain.test | 10 | 0.001230s | 0.001230s | 0.001182s | byte equality observed |
| deep_copy.test | 10 | 0.001229s | 0.001244s | 0.001225s | byte equality observed |
| display_expr.test | 10 | 0.001241s | 0.001213s | 0.001218s | byte equality observed |
| env_var.test | 10 | 0.001364s | 0.001349s | 0.001351s | byte equality observed |
| examples.test | 10 | 0.001302s | 0.001270s | 0.001214s | byte equality observed |
| external_transforms.test | 10 | 0.001250s | 0.001263s | 0.001243s | byte equality observed |
| flatten.test | 10 | 0.001266s | 0.001299s | 0.001236s | byte equality observed |
| lambda.test | 10 | 0.001245s | 0.001218s | 0.001228s | byte equality observed |
| make.test | 10 | 0.001298s | 0.001308s | 0.001259s | byte equality observed |
| make_expr.test | 10 | 0.001395s | 0.001415s | 0.001389s | byte equality observed |
| matches.test | 10 | 0.001264s | 0.001245s | 0.001229s | byte equality observed |
| mem_ptr.test | 10 | 0.001361s | 0.001354s | 0.001347s | byte equality observed |
| mpl.test | 10 | 0.001220s | 0.001219s | 0.001193s | byte equality observed |
| noinvoke.test | 10 | 0.001193s | 0.001211s | 0.001218s | byte equality observed |
| pack_expansion.test | 10 | 0.001249s | 0.001261s | 0.001207s | byte equality observed |
| protect.test | 10 | 0.001250s | 0.001263s | 0.001241s | byte equality observed |
| switch.test | 10 | 0.001263s | 0.001247s | 0.001204s | byte equality observed |
| toy_spirit.test | 10 | 0.001208s | 0.001227s | 0.001203s | byte equality observed |
| toy_spirit2.test | 10 | 0.001244s | 0.001217s | 0.001203s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
