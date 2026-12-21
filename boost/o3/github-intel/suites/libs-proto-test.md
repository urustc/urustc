# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.435431 | 1.166101 | 1.305139 | 0.002202 | 0.002278 | 0.001840 |
| constrained_ops.test | RUN | 0.493791 | 1.261996 | 1.520025 | 0.002041 | 0.002108 | 0.001854 |
| cpp-next_bug.test | RUN | 0.505787 | 1.348497 | 1.526496 | 0.001849 | 0.002417 | 0.001809 |
| deep_copy.test | RUN | 0.435136 | 1.200315 | 1.273408 | 0.001801 | 0.002080 | 0.001755 |
| display_expr.test | RUN | 0.512898 | 1.496010 | 1.582525 | 0.001869 | 0.002100 | 0.001821 |
| deduce_domain.test | RUN | 0.413358 | 1.055177 | 1.184562 | 0.002191 | 0.002074 | 0.001654 |
| env_var.test | RUN | 0.559717 | 2.645563 | 1.926099 | 0.002187 | 0.002410 | 0.002231 |
| examples.test | RUN | 0.538272 | 1.671262 | 1.753629 | 0.001912 | 0.002130 | 0.001899 |
| external_transforms.test | RUN | 0.521754 | 1.439695 | 1.604141 | 0.002296 | 0.002089 | 0.001862 |
| lambda.test | RUN | 0.506706 | 1.474708 | 1.606737 | 0.001949 | 0.002486 | 0.001942 |
| make_expr.test | RUN | 0.518777 | 2.440080 | 1.732864 | 0.002381 | 0.002639 | 0.002222 |
| matches.test | RUN | 0.459790 | 1.188052 | 1.397633 | 0.001936 | 0.002418 | 0.001969 |
| flatten.test | RUN | 0.846766 | 3.585576 | 3.446550 | 0.002063 | 0.002232 | 0.001760 |
| switch.test | RUN | 0.449163 | 1.198319 | 1.303691 | 0.002061 | 0.002121 | 0.001915 |
| toy_spirit.test | RUN | 0.518359 | 1.539442 | 1.696573 | 0.001957 | 0.002198 | 0.001883 |
| toy_spirit2.test | RUN | 0.545969 | 1.616321 | 1.835907 | 0.001908 | 0.002103 | 0.001842 |
| make.test | RUN | 0.434710 | 1.547326 | 1.313696 | 0.002301 | 0.002346 | 0.002066 |
| mem_ptr.test | RUN | 0.566628 | 2.556560 | 1.917187 | 0.002185 | 0.002600 | 0.002291 |
| mpl.test | RUN | 0.500664 | 1.260628 | 1.446948 | 0.002040 | 0.002366 | 0.001757 |
| noinvoke.test | RUN | 0.425321 | 1.074148 | 1.181409 | 0.001946 | 0.002092 | 0.001821 |
| pack_expansion.test | RUN | 0.518856 | 1.579294 | 1.485693 | 0.001608 | 0.002322 | 0.001412 |
| protect.test | RUN | 0.377624 | 0.974405 | 0.934065 | 0.001427 | 0.001517 | 0.001372 |
| bug2407.test | COMPILE | 0.287592 | 0.731143 | 0.821083 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.983×, 1.006× | 1.004× |
| clang | 0.973× | 0.976×, 0.969× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001284s | 0.001280s | 0.001267s | byte equality observed |
| constrained_ops.test | 10 | 0.001261s | 0.001243s | 0.001209s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001244s | 0.001263s | 0.001226s | byte equality observed |
| deduce_domain.test | 10 | 0.001262s | 0.001244s | 0.001215s | byte equality observed |
| deep_copy.test | 10 | 0.001248s | 0.001241s | 0.001214s | byte equality observed |
| display_expr.test | 10 | 0.001272s | 0.001225s | 0.001209s | byte equality observed |
| env_var.test | 10 | 0.001416s | 0.001362s | 0.001346s | byte equality observed |
| examples.test | 10 | 0.001264s | 0.001300s | 0.001267s | byte equality observed |
| external_transforms.test | 10 | 0.001276s | 0.001268s | 0.001266s | byte equality observed |
| flatten.test | 10 | 0.001300s | 0.001302s | 0.001269s | byte equality observed |
| lambda.test | 10 | 0.001271s | 0.001238s | 0.001253s | byte equality observed |
| make.test | 10 | 0.001312s | 0.001317s | 0.001274s | byte equality observed |
| make_expr.test | 10 | 0.001417s | 0.001395s | 0.001380s | byte equality observed |
| matches.test | 10 | 0.001267s | 0.001266s | 0.001263s | byte equality observed |
| mem_ptr.test | 10 | 0.001374s | 0.001384s | 0.001319s | byte equality observed |
| mpl.test | 10 | 0.001280s | 0.001242s | 0.001229s | byte equality observed |
| noinvoke.test | 10 | 0.001224s | 0.001243s | 0.001209s | byte equality observed |
| pack_expansion.test | 10 | 0.001274s | 0.001268s | 0.001235s | byte equality observed |
| protect.test | 10 | 0.001246s | 0.001244s | 0.001245s | byte equality observed |
| switch.test | 10 | 0.001253s | 0.001242s | 0.001213s | byte equality observed |
| toy_spirit.test | 10 | 0.001257s | 0.001247s | 0.001223s | byte equality observed |
| toy_spirit2.test | 10 | 0.001263s | 0.001241s | 0.001217s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
