# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.282709 | 1.467577 | 1.340802 | 0.001566 | 0.001648 | 0.001607 |
| function_test_no_rtti.test | RUN | 0.279201 | 1.464549 | 1.342175 | 0.001566 | 0.001547 | 0.001598 |
| function_n_test.test | RUN | 0.255865 | 1.214431 | 1.113005 | 0.001613 | 0.001757 | 0.001664 |
| allocator_test.test | RUN | 0.213198 | 0.695719 | 0.777433 | 0.001682 | 0.001680 | 0.001678 |
| stateless_test.test | RUN | 0.162720 | 0.380811 | 0.491425 | 0.001833 | 0.001497 | 0.001652 |
| lambda_test.test | RUN | 0.353708 | 0.905541 | 1.053820 | 0.001821 | 0.001752 | 0.001723 |
| function_test_fail1.test | COMPILE_FAIL | 0.123367 | 0.260216 | 0.353312 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.126894 | 0.258755 | 0.371031 | — | — | — |
| function_30.test | COMPILE | 0.132991 | 0.266914 | 0.360957 | — | — | — |
| function_30_repeat.test | COMPILE | 0.126532 | 0.282783 | 0.381152 | — | — | — |
| function_arith_cxx98.test | RUN | 0.174055 | 0.449958 | 0.555730 | 0.001682 | 0.001544 | 0.001721 |
| function_arith_portable.test | RUN | 0.171061 | 0.425625 | 0.514087 | 0.001656 | 0.001584 | 0.001695 |
| sum_avg_cxx98.test | RUN | 0.156780 | 0.362431 | 0.450644 | 0.001451 | 0.001633 | 0.001634 |
| sum_avg_portable.test | RUN | 0.162771 | 0.341661 | 0.450927 | 0.001650 | 0.001752 | 0.001564 |
| mem_fun_cxx98.test | RUN | 0.179998 | 0.524583 | 0.629845 | 0.001614 | 0.001683 | 0.001735 |
| mem_fun_portable.test | RUN | 0.179304 | 0.479124 | 0.596932 | 0.001676 | 0.001737 | 0.001466 |
| std_bind_cxx98.test | RUN | 0.174349 | 0.446031 | 0.504034 | 0.001306 | 0.001461 | 0.001545 |
| std_bind_portable.test | RUN | 0.171051 | 0.406069 | 0.479718 | 0.001676 | 0.001825 | 0.001654 |
| function_ref_cxx98.test | RUN | 0.155573 | 0.369162 | 0.459915 | 0.001447 | 0.001672 | 0.001582 |
| function_ref_portable.test | RUN | 0.158174 | 0.340237 | 0.469685 | 0.001502 | 0.001346 | 0.001645 |
| contains_test.test | RUN | 0.192219 | 0.708918 | 0.709079 | 0.001597 | 0.001576 | 0.001428 |
| contains2_test.test | RUN | 0.176701 | 0.508762 | 0.599146 | 0.001759 | 0.001539 | 0.001600 |
| nothrow_swap.test | RUN | 0.173068 | 0.465950 | 0.583814 | 0.001630 | 0.001572 | 0.001450 |
| rvalues_test.test | RUN | 0.193665 | 0.582040 | 0.624556 | 0.001648 | 0.001634 | 0.001631 |
| function_typeof_test.test | COMPILE | 0.131341 | 0.270161 | 0.358900 | — | — | — |
| result_arg_types_test.test | RUN | 0.176962 | 0.404665 | 0.586534 | 0.001494 | 0.001722 | 0.001445 |
| result_arg_n_types_test.test | RUN | 0.192894 | 0.445916 | 0.710830 | 0.001970 | 0.001727 | 0.001599 |
| test_bad_function_call_shared.test | RUN | 0.162567 | 0.374793 | 0.523795 | 0.001646 | 0.001604 | 0.001922 |
| test_bad_function_call_static.test | RUN | 0.164346 | 0.375957 | 0.528205 | 0.001688 | 0.001711 | 0.001569 |
| mixed_cxxstd_shared.test | RUN | 0.172805 | 0.449008 | 0.551163 | 0.001794 | 0.001822 | 0.001949 |
| mixed_cxxstd_static.test | RUN | 0.172843 | 0.445123 | 0.572768 | 0.001545 | 0.001536 | 0.001631 |
| mixed_cxxstd_shared_0x.test | RUN | 0.169247 | 0.438992 | 0.573445 | 0.001764 | 0.001944 | 0.001851 |
| mixed_cxxstd_static_0x.test | RUN | 0.170682 | 0.438447 | 0.564094 | 0.001550 | 0.001730 | 0.001455 |
| mixed_cxxstd_shared_14.test | RUN | 0.172545 | 0.441241 | 0.558397 | 0.001795 | 0.001660 | 0.001770 |
| mixed_cxxstd_static_14.test | RUN | 0.166571 | 0.445292 | 0.563014 | 0.001612 | 0.001694 | 0.001658 |
| return_function_shared.test | RUN | 0.171275 | 0.428563 | 0.548562 | 0.001806 | 0.001916 | 0.001706 |
| return_function_static.test | RUN | 0.172845 | 0.440101 | 0.541203 | 0.001606 | 0.001631 | 0.001694 |
| return_function_shared_0x.test | RUN | 0.162818 | 0.448108 | 0.522234 | 0.001603 | 0.001933 | 0.001390 |
| return_function_static_0x.test | RUN | 0.162907 | 0.442077 | 0.567789 | 0.001615 | 0.001576 | 0.001680 |
| return_function_shared_14.test | RUN | 0.175575 | 0.438522 | 0.537155 | 0.001905 | 0.001862 | 0.001796 |
| return_function_static_14.test | RUN | 0.174231 | 0.444797 | 0.545398 | 0.001761 | 0.001562 | 0.001678 |
| quick.test | RUN | 0.166997 | 0.431703 | 0.536809 | 0.001574 | 0.001782 | 0.001692 |
| issue_42.test | COMPILE | 0.133506 | 0.286263 | 0.381869 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.219044 | 0.615957 | 0.804844 | 0.001575 | 0.001834 | 0.001526 |
| contains_test_no_rtti.test | RUN | 0.200998 | 0.693999 | 0.746928 | 0.001571 | 0.001773 | 0.001451 |
| contains2_test_no_rtti.test | RUN | 0.180406 | 0.493111 | 0.602642 | 0.001588 | 0.001636 | 0.001224 |
| contains3_test.test | RUN | 0.166408 | 0.389240 | 0.530684 | 0.001351 | 0.001562 | 0.001578 |
| contains3_test_no_rtti.test | RUN | 0.118114 | 0.300719 | 0.333116 | 0.001251 | 0.001250 | 0.001176 |
| issue_53.test | COMPILE | 0.101527 | 0.251533 | 0.254188 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.005×, 0.997× | 0.983× |
| clang | 0.985× | 0.992×, 0.977× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000959s | 0.000940s | 0.000950s | byte equality observed |
| contains2_test.test | 10 | 0.000960s | 0.000952s | 0.000947s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000966s | 0.000941s | 0.000949s | byte equality observed |
| contains3_test.test | 10 | 0.001005s | 0.000963s | 0.000999s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000975s | 0.000971s | 0.000988s | byte equality observed |
| contains_test.test | 10 | 0.000985s | 0.001017s | 0.001027s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000993s | 0.000987s | 0.001018s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001017s | 0.001012s | 0.000974s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001012s | 0.001048s | 0.000999s | byte equality observed |
| function_arith_portable.test | 10 | 0.001047s | 0.001065s | 0.000976s | byte equality observed |
| function_n_test.test | 10 | 0.001045s | 0.000994s | 0.000993s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000968s | 0.000979s | 0.000976s | byte equality observed |
| function_ref_portable.test | 10 | 0.000989s | 0.000992s | 0.000960s | byte equality observed |
| function_test.test | 10 | 0.001033s | 0.001026s | 0.001028s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001034s | 0.001048s | 0.001032s | byte equality observed |
| lambda_test.test | 10 | 0.001025s | 0.001035s | 0.000977s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001005s | 0.000992s | 0.000988s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001000s | 0.001000s | 0.000972s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001106s | 0.001090s | 0.001089s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001083s | 0.001077s | 0.001074s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001068s | 0.001099s | 0.001084s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001010s | 0.000982s | 0.000993s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001011s | 0.000991s | 0.000972s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000989s | 0.000992s | 0.000999s | byte equality observed |
| nothrow_swap.test | 10 | 0.001003s | 0.000995s | 0.001030s | byte equality observed |
| quick.test | 10 | 0.001010s | 0.000987s | 0.000977s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000978s | 0.000972s | 0.000990s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000996s | 0.000994s | 0.000981s | byte equality observed |
| return_function_shared.test | 10 | 0.001100s | 0.001074s | 0.001065s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001091s | 0.001064s | 0.001076s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001068s | 0.001106s | 0.001056s | byte equality observed |
| return_function_static.test | 10 | 0.000999s | 0.000968s | 0.000982s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001023s | 0.000976s | 0.000975s | byte equality observed |
| return_function_static_14.test | 10 | 0.000975s | 0.000987s | 0.000993s | byte equality observed |
| rvalues_test.test | 10 | 0.001002s | 0.000970s | 0.000986s | byte equality observed |
| stateless_test.test | 10 | 0.000988s | 0.000994s | 0.001005s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000989s | 0.000953s | 0.000944s | byte equality observed |
| std_bind_portable.test | 10 | 0.000983s | 0.000994s | 0.000988s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000958s | 0.000982s | 0.000952s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000952s | 0.000966s | 0.000979s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001100s | 0.001090s | 0.001105s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001009s | 0.001050s | 0.001004s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
