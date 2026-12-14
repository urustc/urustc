# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.426048 | 1.154255 | 1.278420 | 0.002158 | 0.002098 | 0.001820 |
| constrained_ops.test | RUN | 0.486515 | 1.253771 | 1.440929 | 0.001977 | 0.002103 | 0.001766 |
| cpp-next_bug.test | RUN | 0.495171 | 1.355836 | 1.478974 | 0.001830 | 0.001943 | 0.001740 |
| deep_copy.test | RUN | 0.423211 | 1.208705 | 1.326991 | 0.001760 | 0.001911 | 0.001751 |
| display_expr.test | RUN | 0.513182 | 1.472612 | 1.595155 | 0.002087 | 0.002048 | 0.001897 |
| deduce_domain.test | RUN | 0.405030 | 1.043065 | 1.209182 | 0.001957 | 0.001924 | 0.001853 |
| env_var.test | RUN | 0.550128 | 2.601911 | 1.901885 | 0.002211 | 0.002272 | 0.002435 |
| examples.test | RUN | 0.525702 | 1.636667 | 1.768495 | 0.001906 | 0.001957 | 0.001910 |
| external_transforms.test | RUN | 0.512472 | 1.414457 | 1.604954 | 0.002058 | 0.001960 | 0.001823 |
| lambda.test | RUN | 0.499690 | 1.434674 | 1.598741 | 0.002255 | 0.002089 | 0.001649 |
| make_expr.test | RUN | 0.505702 | 2.394189 | 1.706480 | 0.002268 | 0.002426 | 0.002319 |
| matches.test | RUN | 0.445474 | 1.177022 | 1.388334 | 0.001862 | 0.002107 | 0.002065 |
| flatten.test | RUN | 0.862998 | 3.493561 | 3.435562 | 0.002053 | 0.002141 | 0.001914 |
| switch.test | RUN | 0.441102 | 1.176990 | 1.305482 | 0.002178 | 0.002231 | 0.002046 |
| toy_spirit.test | RUN | 0.498722 | 1.493847 | 1.673425 | 0.002088 | 0.002171 | 0.001961 |
| toy_spirit2.test | RUN | 0.542731 | 1.597244 | 1.830437 | 0.001907 | 0.001934 | 0.001880 |
| make.test | RUN | 0.425179 | 1.507153 | 1.306018 | 0.002254 | 0.002409 | 0.001966 |
| mem_ptr.test | RUN | 0.555834 | 2.513605 | 1.883656 | 0.002361 | 0.002186 | 0.002184 |
| mpl.test | RUN | 0.485491 | 1.237435 | 1.434319 | 0.001917 | 0.001964 | 0.001904 |
| noinvoke.test | RUN | 0.419137 | 1.062213 | 1.184118 | 0.001929 | 0.002046 | 0.001882 |
| pack_expansion.test | RUN | 0.513265 | 1.503394 | 1.472506 | 0.001498 | 0.002150 | 0.001406 |
| protect.test | RUN | 0.381049 | 1.017622 | 1.033910 | 0.001472 | 0.001445 | 0.001454 |
| bug2407.test | COMPILE | 0.283360 | 0.726279 | 0.858611 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.986×, 0.994× | 0.999× |
| clang | 0.985× | 0.991×, 0.978× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001281s | 0.001272s | 0.001262s | byte equality observed |
| constrained_ops.test | 10 | 0.001235s | 0.001246s | 0.001225s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001234s | 0.001216s | 0.001226s | byte equality observed |
| deduce_domain.test | 10 | 0.001227s | 0.001202s | 0.001236s | byte equality observed |
| deep_copy.test | 10 | 0.001239s | 0.001239s | 0.001211s | byte equality observed |
| display_expr.test | 10 | 0.001235s | 0.001217s | 0.001238s | byte equality observed |
| env_var.test | 10 | 0.001345s | 0.001360s | 0.001305s | byte equality observed |
| examples.test | 10 | 0.001246s | 0.001252s | 0.001251s | byte equality observed |
| external_transforms.test | 10 | 0.001234s | 0.001214s | 0.001201s | byte equality observed |
| flatten.test | 10 | 0.001261s | 0.001259s | 0.001250s | byte equality observed |
| lambda.test | 10 | 0.001243s | 0.001220s | 0.001231s | byte equality observed |
| make.test | 10 | 0.001317s | 0.001303s | 0.001272s | byte equality observed |
| make_expr.test | 10 | 0.001392s | 0.001378s | 0.001363s | byte equality observed |
| matches.test | 10 | 0.001261s | 0.001257s | 0.001229s | byte equality observed |
| mem_ptr.test | 10 | 0.001356s | 0.001360s | 0.001311s | byte equality observed |
| mpl.test | 10 | 0.001242s | 0.001230s | 0.001228s | byte equality observed |
| noinvoke.test | 10 | 0.001232s | 0.001190s | 0.001207s | byte equality observed |
| pack_expansion.test | 10 | 0.001250s | 0.001262s | 0.001240s | byte equality observed |
| protect.test | 10 | 0.001242s | 0.001230s | 0.001241s | byte equality observed |
| switch.test | 10 | 0.001230s | 0.001237s | 0.001196s | byte equality observed |
| toy_spirit.test | 10 | 0.001224s | 0.001233s | 0.001238s | byte equality observed |
| toy_spirit2.test | 10 | 0.001248s | 0.001233s | 0.001239s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
