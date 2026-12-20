# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.316164 | 1.772206 | 1.448086 | 0.001381 | 0.001543 | 0.001224 |
| function_test_no_rtti.test | RUN | 0.310768 | 1.759862 | 1.472541 | 0.001554 | 0.001612 | 0.001405 |
| function_n_test.test | RUN | 0.288094 | 1.448225 | 1.223565 | 0.001472 | 0.001563 | 0.001473 |
| allocator_test.test | RUN | 0.230773 | 0.818517 | 0.814472 | 0.001436 | 0.001525 | 0.001526 |
| stateless_test.test | RUN | 0.164522 | 0.428426 | 0.506461 | 0.001309 | 0.001436 | 0.001368 |
| lambda_test.test | RUN | 0.363120 | 1.054487 | 1.108280 | 0.001490 | 0.001491 | 0.001556 |
| function_test_fail1.test | COMPILE_FAIL | 0.124140 | 0.292513 | 0.346185 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.126364 | 0.288159 | 0.354125 | — | — | — |
| function_30.test | COMPILE | 0.133397 | 0.297897 | 0.371353 | — | — | — |
| function_30_repeat.test | COMPILE | 0.133483 | 0.305550 | 0.370055 | — | — | — |
| function_arith_cxx98.test | RUN | 0.178796 | 0.532156 | 0.568702 | 0.001467 | 0.001444 | 0.001459 |
| function_arith_portable.test | RUN | 0.180677 | 0.500537 | 0.520699 | 0.001300 | 0.001385 | 0.001511 |
| sum_avg_cxx98.test | RUN | 0.173627 | 0.426666 | 0.499624 | 0.001232 | 0.001254 | 0.001375 |
| sum_avg_portable.test | RUN | 0.181491 | 0.385225 | 0.478111 | 0.001368 | 0.001440 | 0.001430 |
| mem_fun_cxx98.test | RUN | 0.188510 | 0.606080 | 0.602426 | 0.001364 | 0.001488 | 0.001408 |
| mem_fun_portable.test | RUN | 0.185101 | 0.556467 | 0.592090 | 0.001428 | 0.001417 | 0.001294 |
| std_bind_cxx98.test | RUN | 0.173101 | 0.508317 | 0.543142 | 0.001313 | 0.001417 | 0.001400 |
| std_bind_portable.test | RUN | 0.175275 | 0.470187 | 0.497113 | 0.001445 | 0.001530 | 0.001402 |
| function_ref_cxx98.test | RUN | 0.160757 | 0.433840 | 0.477725 | 0.001260 | 0.001416 | 0.001398 |
| function_ref_portable.test | RUN | 0.163280 | 0.396276 | 0.453520 | 0.001503 | 0.001471 | 0.001502 |
| contains_test.test | RUN | 0.210158 | 0.831560 | 0.758671 | 0.001300 | 0.001434 | 0.001403 |
| contains2_test.test | RUN | 0.185384 | 0.573941 | 0.586518 | 0.001469 | 0.001436 | 0.001432 |
| nothrow_swap.test | RUN | 0.180378 | 0.551615 | 0.566514 | 0.001323 | 0.001464 | 0.001374 |
| rvalues_test.test | RUN | 0.199247 | 0.669333 | 0.647610 | 0.001405 | 0.001432 | 0.001442 |
| function_typeof_test.test | COMPILE | 0.130381 | 0.282941 | 0.337756 | — | — | — |
| result_arg_types_test.test | RUN | 0.183285 | 0.452741 | 0.599019 | 0.001352 | 0.001428 | 0.001427 |
| result_arg_n_types_test.test | RUN | 0.202663 | 0.505940 | 0.712468 | 0.001005 | 0.001482 | 0.001483 |
| test_bad_function_call_shared.test | RUN | 0.169006 | 0.440549 | 0.519606 | 0.001753 | 0.001759 | 0.001626 |
| test_bad_function_call_static.test | RUN | 0.168812 | 0.428836 | 0.502411 | 0.001494 | 0.001492 | 0.001500 |
| mixed_cxxstd_shared.test | RUN | 0.184196 | 0.511124 | 0.572468 | 0.001512 | 0.001374 | 0.001568 |
| mixed_cxxstd_static.test | RUN | 0.176269 | 0.505112 | 0.568057 | 0.001416 | 0.001300 | 0.001369 |
| mixed_cxxstd_shared_0x.test | RUN | 0.174997 | 0.508467 | 0.586370 | 0.001511 | 0.001700 | 0.001662 |
| mixed_cxxstd_static_0x.test | RUN | 0.176796 | 0.505382 | 0.588625 | 0.001481 | 0.001495 | 0.001381 |
| mixed_cxxstd_shared_14.test | RUN | 0.184245 | 0.506953 | 0.584505 | 0.001458 | 0.001613 | 0.001662 |
| mixed_cxxstd_static_14.test | RUN | 0.178753 | 0.510613 | 0.577654 | 0.001561 | 0.001578 | 0.001450 |
| return_function_shared.test | RUN | 0.174146 | 0.500157 | 0.571107 | 0.001493 | 0.001689 | 0.001674 |
| return_function_static.test | RUN | 0.178324 | 0.507027 | 0.561660 | 0.001436 | 0.001492 | 0.001502 |
| return_function_shared_0x.test | RUN | 0.178660 | 0.517554 | 0.555385 | 0.001375 | 0.001474 | 0.001532 |
| return_function_static_0x.test | RUN | 0.169166 | 0.508900 | 0.552653 | 0.001619 | 0.001626 | 0.001428 |
| return_function_shared_14.test | RUN | 0.168818 | 0.516964 | 0.552756 | 0.001519 | 0.001595 | 0.001298 |
| return_function_static_14.test | RUN | 0.175572 | 0.510850 | 0.559785 | 0.001383 | 0.001439 | 0.001512 |
| quick.test | RUN | 0.175166 | 0.514294 | 0.545549 | 0.001449 | 0.001495 | 0.001415 |
| issue_42.test | COMPILE | 0.131632 | 0.331143 | 0.379638 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.239084 | 0.692227 | 0.819103 | 0.001293 | 0.001435 | 0.001484 |
| contains_test_no_rtti.test | RUN | 0.219947 | 0.803863 | 0.779738 | 0.001311 | 0.001341 | 0.001317 |
| contains2_test_no_rtti.test | RUN | 0.194609 | 0.601048 | 0.609653 | 0.001390 | 0.001411 | 0.001138 |
| contains3_test.test | RUN | 0.177496 | 0.460124 | 0.538602 | 0.001014 | 0.001513 | 0.001439 |
| contains3_test_no_rtti.test | RUN | 0.128688 | 0.370310 | 0.365524 | 0.000995 | 0.001067 | 0.001038 |
| issue_53.test | COMPILE | 0.113795 | 0.244996 | 0.259597 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.998×, 0.983× | 0.966× |
| clang | 1.002× | 0.999×, 1.004× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000926s | 0.001003s | 0.000954s | byte equality observed |
| contains2_test.test | 10 | 0.000934s | 0.001007s | 0.000926s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000948s | 0.000998s | 0.000931s | byte equality observed |
| contains3_test.test | 10 | 0.000945s | 0.001013s | 0.000934s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000947s | 0.000948s | 0.000943s | byte equality observed |
| contains_test.test | 10 | 0.001002s | 0.000992s | 0.000977s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000989s | 0.000960s | 0.001021s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001000s | 0.000973s | 0.001036s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000994s | 0.001017s | 0.001004s | byte equality observed |
| function_arith_portable.test | 10 | 0.001028s | 0.001009s | 0.001026s | byte equality observed |
| function_n_test.test | 10 | 0.001000s | 0.000991s | 0.000997s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000963s | 0.000969s | 0.001008s | byte equality observed |
| function_ref_portable.test | 10 | 0.000968s | 0.000957s | 0.000980s | byte equality observed |
| function_test.test | 10 | 0.001034s | 0.001019s | 0.001022s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001057s | 0.001059s | 0.001064s | byte equality observed |
| lambda_test.test | 10 | 0.000992s | 0.001015s | 0.000991s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001045s | 0.000972s | 0.001049s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001007s | 0.000971s | 0.001034s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001060s | 0.001076s | 0.001078s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001079s | 0.001073s | 0.001050s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001078s | 0.001011s | 0.001085s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000981s | 0.001040s | 0.000975s | byte equality observed |
| mixed_cxxstd_static_0x.test | 9 | 0.001001s | 0.001000s | 0.001007s | byte equality observed |
| mixed_cxxstd_static_14.test | 9 | 0.000990s | 0.000987s | 0.001004s | byte equality observed |
| nothrow_swap.test | 10 | 0.001012s | 0.001005s | 0.000999s | byte equality observed |
| quick.test | 10 | 0.001033s | 0.000963s | 0.000971s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000967s | 0.001009s | 0.000955s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000969s | 0.000996s | 0.000951s | byte equality observed |
| return_function_shared.test | 10 | 0.001048s | 0.001032s | 0.001058s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001077s | 0.001084s | 0.001037s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001075s | 0.001087s | 0.001067s | byte equality observed |
| return_function_static.test | 10 | 0.001008s | 0.000987s | 0.001000s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001021s | 0.000992s | 0.000961s | byte equality observed |
| return_function_static_14.test | 10 | 0.000982s | 0.000976s | 0.000979s | byte equality observed |
| rvalues_test.test | 10 | 0.000993s | 0.000986s | 0.000960s | byte equality observed |
| stateless_test.test | 10 | 0.000963s | 0.000997s | 0.000978s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000966s | 0.000980s | 0.001009s | byte equality observed |
| std_bind_portable.test | 10 | 0.000995s | 0.000962s | 0.000961s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001008s | 0.000989s | 0.000966s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000943s | 0.000944s | 0.000980s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001077s | 0.001079s | 0.001072s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000993s | 0.001017s | 0.000998s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
