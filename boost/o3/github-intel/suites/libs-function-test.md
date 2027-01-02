# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.260501 | 1.385710 | 1.160133 | 0.001269 | 0.001359 | 0.001343 |
| function_test_no_rtti.test | RUN | 0.257217 | 1.380834 | 1.175410 | 0.001359 | 0.001450 | 0.001050 |
| function_n_test.test | RUN | 0.233137 | 1.127175 | 0.972151 | 0.001256 | 0.001174 | 0.001309 |
| allocator_test.test | RUN | 0.179986 | 0.630578 | 0.645400 | 0.001403 | 0.001332 | 0.001443 |
| stateless_test.test | RUN | 0.133451 | 0.328059 | 0.412899 | 0.001391 | 0.001212 | 0.001303 |
| lambda_test.test | RUN | 0.288788 | 0.816586 | 0.863174 | 0.001398 | 0.001227 | 0.001418 |
| function_test_fail1.test | COMPILE_FAIL | 0.100964 | 0.219719 | 0.270967 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.101876 | 0.222804 | 0.277115 | — | — | — |
| function_30.test | COMPILE | 0.102861 | 0.233214 | 0.283969 | — | — | — |
| function_30_repeat.test | COMPILE | 0.103046 | 0.232420 | 0.289151 | — | — | — |
| function_arith_cxx98.test | RUN | 0.138031 | 0.398361 | 0.443610 | 0.001230 | 0.001205 | 0.001201 |
| function_arith_portable.test | RUN | 0.136334 | 0.377310 | 0.409765 | 0.001171 | 0.001278 | 0.001173 |
| sum_avg_cxx98.test | RUN | 0.132261 | 0.329467 | 0.391937 | 0.001155 | 0.001243 | 0.001314 |
| sum_avg_portable.test | RUN | 0.132635 | 0.297836 | 0.376456 | 0.001298 | 0.001314 | 0.001336 |
| mem_fun_cxx98.test | RUN | 0.151017 | 0.468604 | 0.494257 | 0.001479 | 0.001385 | 0.001168 |
| mem_fun_portable.test | RUN | 0.147472 | 0.433978 | 0.459195 | 0.001197 | 0.001278 | 0.001304 |
| std_bind_cxx98.test | RUN | 0.139957 | 0.389027 | 0.433830 | 0.001263 | 0.001086 | 0.001250 |
| std_bind_portable.test | RUN | 0.141839 | 0.366983 | 0.397665 | 0.001347 | 0.001409 | 0.001366 |
| function_ref_cxx98.test | RUN | 0.131214 | 0.327615 | 0.387475 | 0.001302 | 0.000947 | 0.001351 |
| function_ref_portable.test | RUN | 0.128030 | 0.297396 | 0.368319 | 0.001450 | 0.001252 | 0.001233 |
| contains_test.test | RUN | 0.171122 | 0.639784 | 0.611581 | 0.000926 | 0.001212 | 0.001522 |
| contains2_test.test | RUN | 0.150782 | 0.454845 | 0.473594 | 0.001386 | 0.001328 | 0.001277 |
| nothrow_swap.test | RUN | 0.144355 | 0.424202 | 0.461643 | 0.001189 | 0.001310 | 0.001243 |
| rvalues_test.test | RUN | 0.163832 | 0.510892 | 0.538444 | 0.001376 | 0.001188 | 0.001284 |
| function_typeof_test.test | COMPILE | 0.105392 | 0.231523 | 0.273938 | — | — | — |
| result_arg_types_test.test | RUN | 0.148685 | 0.352860 | 0.469710 | 0.001324 | 0.001431 | 0.001469 |
| result_arg_n_types_test.test | RUN | 0.164212 | 0.388946 | 0.561856 | 0.001397 | 0.001382 | 0.001542 |
| test_bad_function_call_shared.test | RUN | 0.132597 | 0.327353 | 0.398945 | 0.001426 | 0.001368 | 0.001613 |
| test_bad_function_call_static.test | RUN | 0.133011 | 0.327245 | 0.399958 | 0.001191 | 0.001394 | 0.001366 |
| mixed_cxxstd_shared.test | RUN | 0.144209 | 0.392056 | 0.451792 | 0.001332 | 0.001257 | 0.001627 |
| mixed_cxxstd_static.test | RUN | 0.142158 | 0.397023 | 0.449783 | 0.001464 | 0.001278 | 0.001278 |
| mixed_cxxstd_shared_0x.test | RUN | 0.142082 | 0.395248 | 0.456635 | 0.001356 | 0.001491 | 0.001490 |
| mixed_cxxstd_static_0x.test | RUN | 0.140889 | 0.392432 | 0.444196 | 0.001283 | 0.001387 | 0.001507 |
| mixed_cxxstd_shared_14.test | RUN | 0.141502 | 0.394770 | 0.458765 | 0.001413 | 0.001348 | 0.001354 |
| mixed_cxxstd_static_14.test | RUN | 0.141165 | 0.397508 | 0.455405 | 0.001327 | 0.001391 | 0.001331 |
| return_function_shared.test | RUN | 0.137199 | 0.392994 | 0.432372 | 0.001396 | 0.001418 | 0.001396 |
| return_function_static.test | RUN | 0.140489 | 0.397183 | 0.436757 | 0.001428 | 0.001314 | 0.001309 |
| return_function_shared_0x.test | RUN | 0.138353 | 0.395542 | 0.442073 | 0.001461 | 0.001514 | 0.001503 |
| return_function_static_0x.test | RUN | 0.145369 | 0.391658 | 0.439132 | 0.001338 | 0.001473 | 0.001342 |
| return_function_shared_14.test | RUN | 0.140363 | 0.392972 | 0.443004 | 0.001478 | 0.001550 | 0.001394 |
| return_function_static_14.test | RUN | 0.143914 | 0.394003 | 0.439947 | 0.001486 | 0.001528 | 0.001437 |
| quick.test | RUN | 0.146755 | 0.394802 | 0.424250 | 0.001474 | 0.001510 | 0.001506 |
| issue_42.test | COMPILE | 0.111096 | 0.252835 | 0.297163 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.187321 | 0.551178 | 0.641544 | 0.001243 | 0.001401 | 0.001252 |
| contains_test_no_rtti.test | RUN | 0.173291 | 0.623972 | 0.626968 | 0.001407 | 0.001361 | 0.001305 |
| contains2_test_no_rtti.test | RUN | 0.151590 | 0.447702 | 0.476899 | 0.001470 | 0.001474 | 0.001195 |
| contains3_test.test | RUN | 0.145770 | 0.349560 | 0.422986 | 0.001317 | 0.001305 | 0.001500 |
| contains3_test_no_rtti.test | RUN | 0.097501 | 0.283251 | 0.308034 | 0.001029 | 0.000968 | 0.000950 |
| issue_53.test | COMPILE | 0.091836 | 0.214847 | 0.211924 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.998×, 0.980× | 0.972× |
| clang | 0.985× | 0.983×, 0.987× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000777s | 0.000768s | 0.000742s | byte equality observed |
| contains2_test.test | 10 | 0.000759s | 0.000750s | 0.000741s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000761s | 0.000758s | 0.000739s | byte equality observed |
| contains3_test.test | 10 | 0.000748s | 0.000734s | 0.000737s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000765s | 0.000747s | 0.000744s | byte equality observed |
| contains_test.test | 10 | 0.000757s | 0.000746s | 0.000748s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000757s | 0.000755s | 0.000751s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000744s | 0.000737s | 0.000757s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000763s | 0.000747s | 0.000758s | byte equality observed |
| function_arith_portable.test | 10 | 0.000759s | 0.000759s | 0.000745s | byte equality observed |
| function_n_test.test | 10 | 0.000768s | 0.000765s | 0.000744s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000730s | 0.000730s | 0.000729s | byte equality observed |
| function_ref_portable.test | 10 | 0.000734s | 0.000729s | 0.000725s | byte equality observed |
| function_test.test | 10 | 0.000803s | 0.000790s | 0.000781s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000834s | 0.000771s | 0.000777s | byte equality observed |
| lambda_test.test | 10 | 0.000824s | 0.000800s | 0.000748s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000833s | 0.000850s | 0.000757s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000824s | 0.000807s | 0.000751s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000876s | 0.000888s | 0.000820s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000854s | 0.000894s | 0.000850s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000865s | 0.000866s | 0.000867s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000817s | 0.000842s | 0.000830s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000826s | 0.000812s | 0.000842s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000833s | 0.000833s | 0.000811s | byte equality observed |
| nothrow_swap.test | 10 | 0.000835s | 0.000821s | 0.000817s | byte equality observed |
| quick.test | 10 | 0.000852s | 0.000796s | 0.000834s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000822s | 0.000803s | 0.000863s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000826s | 0.000821s | 0.000849s | byte equality observed |
| return_function_shared.test | 10 | 0.000887s | 0.000863s | 0.000848s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000862s | 0.000862s | 0.000868s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000864s | 0.000839s | 0.000866s | byte equality observed |
| return_function_static.test | 10 | 0.000820s | 0.000798s | 0.000830s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000819s | 0.000791s | 0.000820s | byte equality observed |
| return_function_static_14.test | 10 | 0.000822s | 0.000835s | 0.000839s | byte equality observed |
| rvalues_test.test | 10 | 0.000833s | 0.000800s | 0.000808s | byte equality observed |
| stateless_test.test | 10 | 0.000824s | 0.000792s | 0.000798s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000805s | 0.000770s | 0.000815s | byte equality observed |
| std_bind_portable.test | 10 | 0.000812s | 0.000808s | 0.000815s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000814s | 0.000820s | 0.000830s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000781s | 0.000798s | 0.000817s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000879s | 0.000868s | 0.000864s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000849s | 0.000848s | 0.000861s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
