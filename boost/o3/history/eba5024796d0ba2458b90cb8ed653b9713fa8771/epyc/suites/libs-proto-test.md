# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.772817 | 1.887763 | 2.549587 | 0.003561 | 0.003880 | 0.003866 |
| constrained_ops.test | RUN | 0.839758 | 2.068706 | 2.799945 | 0.003645 | 0.003814 | 0.003844 |
| cpp-next_bug.test | RUN | 0.853292 | 2.129998 | 2.918171 | 0.003403 | 0.003593 | 0.003572 |
| deep_copy.test | RUN | 0.724859 | 1.922613 | 2.489226 | 0.003526 | 0.003226 | 0.003961 |
| display_expr.test | RUN | 0.896813 | 2.325286 | 2.977914 | 0.003537 | 0.003653 | 0.003804 |
| deduce_domain.test | RUN | 0.712029 | 1.675951 | 2.265829 | 0.003549 | 0.003321 | 0.003719 |
| env_var.test | RUN | 0.936209 | 3.999154 | 3.427800 | 0.004356 | 0.004337 | 0.004917 |
| examples.test | RUN | 0.895093 | 2.510713 | 3.338504 | 0.003708 | 0.003612 | 0.003825 |
| external_transforms.test | RUN | 0.874384 | 2.235257 | 3.084079 | 0.003630 | 0.003440 | 0.003744 |
| lambda.test | RUN | 0.875311 | 2.256471 | 3.075134 | 0.003249 | 0.003540 | 0.003936 |
| make_expr.test | RUN | 0.859498 | 3.671320 | 3.196374 | 0.004678 | 0.005305 | 0.005206 |
| matches.test | RUN | 0.800558 | 1.869607 | 2.639546 | 0.003475 | 0.003402 | 0.003586 |
| flatten.test | RUN | 1.386080 | 5.158475 | 6.270446 | 0.003972 | 0.004116 | 0.004044 |
| switch.test | RUN | 0.762247 | 1.932015 | 2.553958 | 0.003910 | 0.003572 | 0.003855 |
| toy_spirit.test | RUN | 0.848344 | 2.314034 | 3.200532 | 0.003583 | 0.003845 | 0.003864 |
| toy_spirit2.test | RUN | 0.899410 | 2.424611 | 3.325087 | 0.003438 | 0.003808 | 0.003625 |
| make.test | RUN | 0.745363 | 2.348223 | 2.487447 | 0.004220 | 0.004340 | 0.004351 |
| mem_ptr.test | RUN | 0.945054 | 3.893313 | 3.651847 | 0.004695 | 0.004580 | 0.004214 |
| mpl.test | RUN | 0.841844 | 1.974057 | 2.731470 | 0.003234 | 0.003837 | 0.004279 |
| noinvoke.test | RUN | 0.746742 | 1.658061 | 2.301331 | 0.003649 | 0.004034 | 0.003598 |
| pack_expansion.test | RUN | 0.905201 | 2.310745 | 2.820636 | 0.002763 | 0.002823 | 0.002568 |
| protect.test | RUN | 0.633362 | 1.777894 | 1.627592 | 0.002583 | 0.002794 | 0.002628 |
| bug2407.test | COMPILE | 0.434863 | 1.204184 | 1.376115 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.996×, 0.985× | 0.985× |
| clang | 0.983× | 0.962×, 1.005× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002142s | 0.002030s | 0.002043s | byte equality observed |
| constrained_ops.test | 10 | 0.002077s | 0.002037s | 0.002002s | byte equality observed |
| cpp-next_bug.test | 10 | 0.002032s | 0.002000s | 0.001961s | byte equality observed |
| deduce_domain.test | 10 | 0.002035s | 0.002092s | 0.002088s | byte equality observed |
| deep_copy.test | 9 | 0.002050s | 0.002046s | 0.002019s | byte equality observed |
| display_expr.test | 9 | 0.002072s | 0.002037s | 0.001928s | byte equality observed |
| env_var.test | 8 | 0.002421s | 0.002430s | 0.002482s | byte equality observed |
| examples.test | 9 | 0.002035s | 0.002081s | 0.002018s | byte equality observed |
| external_transforms.test | 9 | 0.002129s | 0.002042s | 0.002028s | byte equality observed |
| flatten.test | 8 | 0.002130s | 0.002113s | 0.002120s | byte equality observed |
| lambda.test | 9 | 0.002125s | 0.002082s | 0.002042s | byte equality observed |
| make.test | 8 | 0.002259s | 0.002198s | 0.002187s | byte equality observed |
| make_expr.test | 6 | 0.002635s | 0.002624s | 0.002632s | byte equality observed |
| matches.test | 9 | 0.002031s | 0.002006s | 0.001961s | byte equality observed |
| mem_ptr.test | 8 | 0.002442s | 0.002412s | 0.002393s | byte equality observed |
| mpl.test | 8 | 0.002044s | 0.002026s | 0.002004s | byte equality observed |
| noinvoke.test | 9 | 0.001960s | 0.002057s | 0.002113s | byte equality observed |
| pack_expansion.test | 9 | 0.002130s | 0.002119s | 0.002081s | byte equality observed |
| protect.test | 9 | 0.002126s | 0.002080s | 0.002083s | byte equality observed |
| switch.test | 9 | 0.002035s | 0.002020s | 0.001939s | byte equality observed |
| toy_spirit.test | 8 | 0.002009s | 0.002161s | 0.002047s | byte equality observed |
| toy_spirit2.test | 9 | 0.002108s | 0.002060s | 0.002017s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
