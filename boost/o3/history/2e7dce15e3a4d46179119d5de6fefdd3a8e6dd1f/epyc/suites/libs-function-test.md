# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.354332 | 1.871467 | 1.713860 | 0.001815 | 0.002180 | 0.002254 |
| function_test_no_rtti.test | RUN | 0.347972 | 1.874329 | 1.769481 | 0.001882 | 0.001981 | 0.001801 |
| function_n_test.test | RUN | 0.334533 | 1.542103 | 1.461919 | 0.001958 | 0.001988 | 0.002173 |
| allocator_test.test | RUN | 0.266388 | 0.884795 | 1.026185 | 0.002034 | 0.002096 | 0.002136 |
| stateless_test.test | RUN | 0.205760 | 0.490189 | 0.644182 | 0.002056 | 0.001775 | 0.002165 |
| lambda_test.test | RUN | 0.442925 | 1.165633 | 1.384613 | 0.002070 | 0.001996 | 0.002213 |
| function_test_fail1.test | COMPILE_FAIL | 0.155193 | 0.323276 | 0.463945 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.162321 | 0.339407 | 0.450736 | — | — | — |
| function_30.test | COMPILE | 0.165761 | 0.338120 | 0.474752 | — | — | — |
| function_30_repeat.test | COMPILE | 0.163613 | 0.340364 | 0.488487 | — | — | — |
| function_arith_cxx98.test | RUN | 0.213162 | 0.583532 | 0.715711 | 0.001901 | 0.001880 | 0.001918 |
| function_arith_portable.test | RUN | 0.208360 | 0.546648 | 0.672177 | 0.001946 | 0.001980 | 0.002240 |
| sum_avg_cxx98.test | RUN | 0.205763 | 0.484472 | 0.617875 | 0.001672 | 0.001956 | 0.002063 |
| sum_avg_portable.test | RUN | 0.195798 | 0.437785 | 0.610268 | 0.002074 | 0.002091 | 0.002028 |
| mem_fun_cxx98.test | RUN | 0.226869 | 0.678136 | 0.797864 | 0.002094 | 0.001748 | 0.001768 |
| mem_fun_portable.test | RUN | 0.226820 | 0.613197 | 0.760231 | 0.001754 | 0.002066 | 0.001912 |
| std_bind_cxx98.test | RUN | 0.215719 | 0.578363 | 0.680868 | 0.001883 | 0.001818 | 0.002071 |
| std_bind_portable.test | RUN | 0.205159 | 0.517468 | 0.651180 | 0.002077 | 0.002056 | 0.001987 |
| function_ref_cxx98.test | RUN | 0.202874 | 0.479155 | 0.626558 | 0.001998 | 0.001908 | 0.001800 |
| function_ref_portable.test | RUN | 0.201974 | 0.434245 | 0.617519 | 0.001892 | 0.001970 | 0.001802 |
| contains_test.test | RUN | 0.248527 | 0.890258 | 0.961420 | 0.001810 | 0.002226 | 0.001729 |
| contains2_test.test | RUN | 0.230855 | 0.643542 | 0.779310 | 0.002128 | 0.002114 | 0.001700 |
| nothrow_swap.test | RUN | 0.222288 | 0.614500 | 0.746393 | 0.002066 | 0.002262 | 0.002098 |
| rvalues_test.test | RUN | 0.244252 | 0.728398 | 0.850232 | 0.002034 | 0.001962 | 0.002132 |
| function_typeof_test.test | COMPILE | 0.173190 | 0.349053 | 0.485113 | — | — | — |
| result_arg_types_test.test | RUN | 0.227478 | 0.520231 | 0.805162 | 0.001834 | 0.001764 | 0.001703 |
| result_arg_n_types_test.test | RUN | 0.240314 | 0.562371 | 0.899496 | 0.002053 | 0.001981 | 0.002152 |
| test_bad_function_call_shared.test | RUN | 0.209681 | 0.488677 | 0.685438 | 0.001992 | 0.002202 | 0.002187 |
| test_bad_function_call_static.test | RUN | 0.208754 | 0.474586 | 0.683578 | 0.001892 | 0.001940 | 0.001642 |
| mixed_cxxstd_shared.test | RUN | 0.215772 | 0.568771 | 0.731223 | 0.002405 | 0.002049 | 0.001889 |
| mixed_cxxstd_static.test | RUN | 0.218320 | 0.568751 | 0.749206 | 0.002028 | 0.001662 | 0.002096 |
| mixed_cxxstd_shared_0x.test | RUN | 0.219782 | 0.564690 | 0.732938 | 0.002352 | 0.002292 | 0.002412 |
| mixed_cxxstd_static_0x.test | RUN | 0.221261 | 0.549796 | 0.666818 | 0.001888 | 0.001942 | 0.002227 |
| mixed_cxxstd_shared_14.test | RUN | 0.227878 | 0.571163 | 0.753809 | 0.002296 | 0.002231 | 0.002482 |
| mixed_cxxstd_static_14.test | RUN | 0.222278 | 0.557744 | 0.702310 | 0.002190 | 0.002084 | 0.002158 |
| return_function_shared.test | RUN | 0.218343 | 0.564717 | 0.725688 | 0.002035 | 0.002034 | 0.002133 |
| return_function_static.test | RUN | 0.218526 | 0.561373 | 0.710618 | 0.001898 | 0.001990 | 0.002334 |
| return_function_shared_0x.test | RUN | 0.219594 | 0.565316 | 0.710330 | 0.002142 | 0.002377 | 0.002478 |
| return_function_static_0x.test | RUN | 0.219760 | 0.566212 | 0.712509 | 0.002128 | 0.002158 | 0.002159 |
| return_function_shared_14.test | RUN | 0.211181 | 0.555835 | 0.667955 | 0.002286 | 0.002102 | 0.002108 |
| return_function_static_14.test | RUN | 0.215213 | 0.572306 | 0.720183 | 0.001749 | 0.002152 | 0.001713 |
| quick.test | RUN | 0.215508 | 0.548905 | 0.651238 | 0.002042 | 0.002023 | 0.001760 |
| issue_42.test | COMPILE | 0.173883 | 0.379713 | 0.503959 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.279954 | 0.780797 | 1.061220 | 0.001885 | 0.002114 | 0.001801 |
| contains_test_no_rtti.test | RUN | 0.256657 | 0.880410 | 0.979542 | 0.001920 | 0.001958 | 0.002019 |
| contains2_test_no_rtti.test | RUN | 0.232588 | 0.650963 | 0.801985 | 0.001906 | 0.001880 | 0.001712 |
| contains3_test.test | RUN | 0.215637 | 0.528455 | 0.693038 | 0.001725 | 0.002030 | 0.002240 |
| contains3_test_no_rtti.test | RUN | 0.167222 | 0.420719 | 0.457279 | 0.001546 | 0.001531 | 0.001542 |
| issue_53.test | COMPILE | 0.152206 | 0.278994 | 0.350677 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 1.002×, 0.983× | 1.002× |
| clang | 1.009× | 1.008×, 1.010× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001232s | 0.001206s | 0.001229s | byte equality observed |
| contains2_test.test | 10 | 0.001215s | 0.001193s | 0.001244s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001200s | 0.001197s | 0.001187s | byte equality observed |
| contains3_test.test | 10 | 0.001207s | 0.001200s | 0.001216s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001192s | 0.001211s | 0.001202s | byte equality observed |
| contains_test.test | 10 | 0.001205s | 0.001244s | 0.001210s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001217s | 0.001218s | 0.001223s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001210s | 0.001200s | 0.001303s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001238s | 0.001246s | 0.001302s | byte equality observed |
| function_arith_portable.test | 10 | 0.001252s | 0.001247s | 0.001330s | byte equality observed |
| function_n_test.test | 10 | 0.001282s | 0.001270s | 0.001302s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001285s | 0.001301s | 0.001295s | byte equality observed |
| function_ref_portable.test | 10 | 0.001271s | 0.001260s | 0.001236s | byte equality observed |
| function_test.test | 10 | 0.001335s | 0.001323s | 0.001318s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001330s | 0.001373s | 0.001380s | byte equality observed |
| lambda_test.test | 10 | 0.001326s | 0.001302s | 0.001299s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001295s | 0.001286s | 0.001273s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001305s | 0.001291s | 0.001295s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001406s | 0.001388s | 0.001400s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001408s | 0.001355s | 0.001401s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001401s | 0.001432s | 0.001390s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001285s | 0.001266s | 0.001346s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001286s | 0.001295s | 0.001281s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001278s | 0.001305s | 0.001345s | byte equality observed |
| nothrow_swap.test | 10 | 0.001296s | 0.001286s | 0.001304s | byte equality observed |
| quick.test | 10 | 0.001290s | 0.001257s | 0.001283s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001284s | 0.001241s | 0.001301s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001271s | 0.001229s | 0.001299s | byte equality observed |
| return_function_shared.test | 10 | 0.001362s | 0.001363s | 0.001370s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001363s | 0.001360s | 0.001334s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001393s | 0.001373s | 0.001343s | byte equality observed |
| return_function_static.test | 10 | 0.001280s | 0.001258s | 0.001250s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001277s | 0.001300s | 0.001294s | byte equality observed |
| return_function_static_14.test | 10 | 0.001280s | 0.001286s | 0.001347s | byte equality observed |
| rvalues_test.test | 10 | 0.001295s | 0.001288s | 0.001288s | byte equality observed |
| stateless_test.test | 10 | 0.001280s | 0.001242s | 0.001240s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001255s | 0.001266s | 0.001269s | byte equality observed |
| std_bind_portable.test | 10 | 0.001239s | 0.001247s | 0.001219s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001225s | 0.001233s | 0.001248s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001233s | 0.001236s | 0.001257s | byte equality observed |
| test_bad_function_call_shared.test | 8 | 0.001408s | 0.001393s | 0.001413s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001276s | 0.001306s | 0.001327s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
