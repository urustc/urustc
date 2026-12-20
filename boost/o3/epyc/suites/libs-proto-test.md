# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.561255 | 1.424411 | 1.724312 | 0.003165 | 0.003242 | 0.003157 |
| constrained_ops.test | RUN | 0.635406 | 1.514237 | 1.923440 | 0.003074 | 0.003231 | 0.003232 |
| cpp-next_bug.test | RUN | 0.661201 | 1.575259 | 1.985366 | 0.002918 | 0.003208 | 0.003213 |
| deep_copy.test | RUN | 0.544787 | 1.402730 | 1.701776 | 0.002887 | 0.002819 | 0.002950 |
| display_expr.test | RUN | 0.662756 | 1.739531 | 1.961154 | 0.002990 | 0.002999 | 0.003069 |
| deduce_domain.test | RUN | 0.535884 | 1.187799 | 1.555059 | 0.002797 | 0.002730 | 0.003268 |
| env_var.test | RUN | 0.701551 | 2.932419 | 2.435529 | 0.003549 | 0.003643 | 0.003798 |
| examples.test | RUN | 0.688141 | 1.943823 | 2.304199 | 0.002906 | 0.002694 | 0.002769 |
| external_transforms.test | RUN | 0.669006 | 1.606246 | 2.058981 | 0.002557 | 0.003119 | 0.002964 |
| lambda.test | RUN | 0.652617 | 1.666867 | 2.127751 | 0.002835 | 0.003047 | 0.003187 |
| make_expr.test | RUN | 0.646221 | 2.682734 | 2.172696 | 0.003982 | 0.004318 | 0.004424 |
| matches.test | RUN | 0.588939 | 1.393738 | 1.832919 | 0.003190 | 0.003095 | 0.002984 |
| flatten.test | RUN | 1.058267 | 3.963579 | 4.440283 | 0.003487 | 0.003424 | 0.003021 |
| switch.test | RUN | 0.580815 | 1.369259 | 1.699976 | 0.003357 | 0.003304 | 0.002773 |
| toy_spirit.test | RUN | 0.641373 | 1.725094 | 2.207416 | 0.003272 | 0.003118 | 0.002831 |
| toy_spirit2.test | RUN | 0.702952 | 1.828552 | 2.295042 | 0.003165 | 0.003058 | 0.003146 |
| make.test | RUN | 0.552231 | 1.705466 | 1.717343 | 0.004024 | 0.003825 | 0.003656 |
| mem_ptr.test | RUN | 0.722399 | 2.867220 | 2.470977 | 0.003849 | 0.003951 | 0.003493 |
| mpl.test | RUN | 0.649573 | 1.450016 | 1.837045 | 0.002759 | 0.003349 | 0.002865 |
| noinvoke.test | RUN | 0.561407 | 1.227735 | 1.563965 | 0.003151 | 0.003151 | 0.003311 |
| pack_expansion.test | RUN | 0.670936 | 1.728910 | 1.948683 | 0.003177 | 0.002565 | 0.002577 |
| protect.test | RUN | 0.393438 | 1.271473 | 1.275149 | 0.002604 | 0.002347 | 0.002407 |
| bug2407.test | COMPILE | 0.499847 | 0.946383 | 1.108984 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.011×† | 1.022×, 1.001× | 1.090× |
| clang | 0.972× | 0.966×, 0.978× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001755s | 0.001787s | 0.001705s | byte equality observed |
| constrained_ops.test | 10 | 0.001721s | 0.001756s | 0.001742s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001707s | 0.001770s | 0.001721s | byte equality observed |
| deduce_domain.test | 9 | 0.001768s | 0.001745s | 0.001672s | byte equality observed |
| deep_copy.test | 10 | 0.001765s | 0.001745s | 0.001699s | byte equality observed |
| display_expr.test | 9 | 0.001743s | 0.001749s | 0.001729s | byte equality observed |
| env_var.test | 8 | 0.002097s | 0.002158s | 0.002098s | byte equality observed |
| examples.test | 10 | 0.001742s | 0.001774s | 0.001683s | byte equality observed |
| external_transforms.test | 10 | 0.001709s | 0.001772s | 0.001715s | byte equality observed |
| flatten.test | 9 | 0.001857s | 0.001899s | 0.001768s | byte equality observed |
| lambda.test | 10 | 0.001778s | 0.001818s | 0.001693s | byte equality observed |
| make.test | 10 | 0.001965s | 0.001970s | 0.001910s | byte equality observed |
| make_expr.test | 9 | 0.002230s | 0.002259s | 0.002178s | byte equality observed |
| matches.test | 10 | 0.001719s | 0.001738s | 0.001763s | byte equality observed |
| mem_ptr.test | 9 | 0.002082s | 0.002099s | 0.002129s | byte equality observed |
| mpl.test | 10 | 0.001750s | 0.001770s | 0.001716s | byte equality observed |
| noinvoke.test | 10 | 0.001680s | 0.001720s | 0.001703s | byte equality observed |
| pack_expansion.test | 10 | 0.001777s | 0.001819s | 0.001725s | byte equality observed |
| protect.test | 10 | 0.001791s | 0.001794s | 0.001721s | byte equality observed |
| switch.test | 10 | 0.001774s | 0.001783s | 0.001708s | byte equality observed |
| toy_spirit.test | 10 | 0.001740s | 0.001743s | 0.001733s | byte equality observed |
| toy_spirit2.test | 10 | 0.001809s | 0.001823s | 0.001748s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
