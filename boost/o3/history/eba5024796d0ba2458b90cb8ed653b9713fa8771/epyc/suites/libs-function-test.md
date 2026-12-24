# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.383046 | 1.980259 | 1.987930 | 0.001404 | 0.002126 | 0.001800 |
| function_test_no_rtti.test | RUN | 0.380988 | 1.962842 | 2.010409 | 0.001720 | 0.001814 | 0.001666 |
| function_n_test.test | RUN | 0.350350 | 1.608772 | 1.684619 | 0.001816 | 0.001938 | 0.001955 |
| allocator_test.test | RUN | 0.283273 | 0.905620 | 1.195474 | 0.001882 | 0.002028 | 0.001976 |
| stateless_test.test | RUN | 0.227256 | 0.506886 | 0.755942 | 0.002028 | 0.001873 | 0.002004 |
| lambda_test.test | RUN | 0.476589 | 1.254177 | 1.712925 | 0.001970 | 0.001922 | 0.001771 |
| function_test_fail1.test | COMPILE_FAIL | 0.172482 | 0.354978 | 0.516149 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.183100 | 0.356280 | 0.576109 | — | — | — |
| function_30.test | COMPILE | 0.179251 | 0.381348 | 0.561137 | — | — | — |
| function_30_repeat.test | COMPILE | 0.181136 | 0.384231 | 0.555563 | — | — | — |
| function_arith_cxx98.test | RUN | 0.229236 | 0.627591 | 0.827711 | 0.001977 | 0.001766 | 0.001954 |
| function_arith_portable.test | RUN | 0.232640 | 0.581163 | 0.815758 | 0.002004 | 0.002028 | 0.002048 |
| sum_avg_cxx98.test | RUN | 0.219624 | 0.532542 | 0.754305 | 0.001702 | 0.001921 | 0.002004 |
| sum_avg_portable.test | RUN | 0.222312 | 0.464135 | 0.763172 | 0.001923 | 0.002040 | 0.002008 |
| mem_fun_cxx98.test | RUN | 0.247381 | 0.714846 | 0.930636 | 0.001902 | 0.001596 | 0.001898 |
| mem_fun_portable.test | RUN | 0.258289 | 0.655677 | 0.869626 | 0.001872 | 0.001726 | 0.001932 |
| std_bind_cxx98.test | RUN | 0.235708 | 0.597632 | 0.860922 | 0.001788 | 0.001903 | 0.001994 |
| std_bind_portable.test | RUN | 0.238001 | 0.557673 | 0.793850 | 0.001958 | 0.001966 | 0.001881 |
| function_ref_cxx98.test | RUN | 0.230446 | 0.515994 | 0.743920 | 0.001850 | 0.001884 | 0.001607 |
| function_ref_portable.test | RUN | 0.225797 | 0.471132 | 0.694872 | 0.001808 | 0.001978 | 0.001706 |
| contains_test.test | RUN | 0.277660 | 0.954684 | 1.169255 | 0.001744 | 0.002116 | 0.001562 |
| contains2_test.test | RUN | 0.253449 | 0.691201 | 0.894722 | 0.002074 | 0.002092 | 0.002002 |
| nothrow_swap.test | RUN | 0.253183 | 0.678255 | 0.867995 | 0.001781 | 0.002180 | 0.002106 |
| rvalues_test.test | RUN | 0.262534 | 0.775254 | 1.014208 | 0.001733 | 0.001878 | 0.002040 |
| function_typeof_test.test | COMPILE | 0.181156 | 0.370796 | 0.530159 | — | — | — |
| result_arg_types_test.test | RUN | 0.248148 | 0.562245 | 0.897657 | 0.001766 | 0.001917 | 0.001892 |
| result_arg_n_types_test.test | RUN | 0.275637 | 0.608985 | 1.050281 | 0.001907 | 0.002110 | 0.002047 |
| test_bad_function_call_shared.test | RUN | 0.224777 | 0.510850 | 0.763172 | 0.002056 | 0.002192 | 0.002294 |
| test_bad_function_call_static.test | RUN | 0.232539 | 0.518387 | 0.755460 | 0.001758 | 0.001768 | 0.002101 |
| mixed_cxxstd_shared.test | RUN | 0.239084 | 0.607609 | 0.798007 | 0.002038 | 0.002031 | 0.002300 |
| mixed_cxxstd_static.test | RUN | 0.243974 | 0.603096 | 0.875961 | 0.002012 | 0.001796 | 0.001677 |
| mixed_cxxstd_shared_0x.test | RUN | 0.240671 | 0.601697 | 0.870369 | 0.002113 | 0.002323 | 0.002335 |
| mixed_cxxstd_static_0x.test | RUN | 0.238229 | 0.610533 | 0.821804 | 0.001854 | 0.001673 | 0.001808 |
| mixed_cxxstd_shared_14.test | RUN | 0.248274 | 0.618950 | 0.854075 | 0.002150 | 0.002109 | 0.002240 |
| mixed_cxxstd_static_14.test | RUN | 0.235784 | 0.605458 | 0.886191 | 0.001784 | 0.002010 | 0.001645 |
| return_function_shared.test | RUN | 0.236172 | 0.597140 | 0.839019 | 0.002116 | 0.001926 | 0.002240 |
| return_function_static.test | RUN | 0.240521 | 0.605701 | 0.867194 | 0.001946 | 0.001966 | 0.002026 |
| return_function_shared_0x.test | RUN | 0.226186 | 0.621173 | 0.854744 | 0.002088 | 0.002236 | 0.002344 |
| return_function_static_0x.test | RUN | 0.228073 | 0.605769 | 0.807189 | 0.002022 | 0.001936 | 0.002028 |
| return_function_shared_14.test | RUN | 0.231116 | 0.614584 | 0.854582 | 0.001776 | 0.002130 | 0.002235 |
| return_function_static_14.test | RUN | 0.236168 | 0.606212 | 0.859337 | 0.001867 | 0.001900 | 0.002067 |
| quick.test | RUN | 0.241580 | 0.616180 | 0.820426 | 0.001753 | 0.001719 | 0.001688 |
| issue_42.test | COMPILE | 0.180174 | 0.410402 | 0.576852 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.309602 | 0.842570 | 1.207475 | 0.001945 | 0.001926 | 0.001819 |
| contains_test_no_rtti.test | RUN | 0.281401 | 0.952306 | 1.117500 | 0.001700 | 0.001571 | 0.001956 |
| contains2_test_no_rtti.test | RUN | 0.254458 | 0.685595 | 0.940872 | 0.001822 | 0.002030 | 0.001760 |
| contains3_test.test | RUN | 0.236618 | 0.554393 | 0.824487 | 0.001341 | 0.001907 | 0.001614 |
| contains3_test_no_rtti.test | RUN | 0.139345 | 0.432219 | 0.558721 | 0.001540 | 0.001343 | 0.001296 |
| issue_53.test | COMPILE | 0.121421 | 0.286261 | 0.421831 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.002×, 1.000× | 0.996× |
| clang | 1.001× | 0.998×, 1.004× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001129s | 0.001109s | 0.001116s | byte equality observed |
| contains2_test.test | 10 | 0.001118s | 0.001114s | 0.001097s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001120s | 0.001130s | 0.001083s | byte equality observed |
| contains3_test.test | 10 | 0.001111s | 0.001102s | 0.001100s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001093s | 0.001110s | 0.001106s | byte equality observed |
| contains_test.test | 10 | 0.001105s | 0.001123s | 0.001209s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001113s | 0.001167s | 0.001239s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001113s | 0.001152s | 0.001201s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001206s | 0.001217s | 0.001193s | byte equality observed |
| function_arith_portable.test | 10 | 0.001219s | 0.001240s | 0.001225s | byte equality observed |
| function_n_test.test | 10 | 0.001206s | 0.001184s | 0.001197s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001193s | 0.001199s | 0.001215s | byte equality observed |
| function_ref_portable.test | 10 | 0.001192s | 0.001174s | 0.001159s | byte equality observed |
| function_test.test | 10 | 0.001239s | 0.001266s | 0.001196s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001241s | 0.001263s | 0.001259s | byte equality observed |
| lambda_test.test | 10 | 0.001222s | 0.001227s | 0.001172s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001201s | 0.001189s | 0.001157s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001212s | 0.001169s | 0.001225s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001323s | 0.001312s | 0.001282s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001327s | 0.001286s | 0.001396s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001312s | 0.001267s | 0.001324s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001257s | 0.001185s | 0.001181s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001240s | 0.001268s | 0.001197s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001229s | 0.001216s | 0.001240s | byte equality observed |
| nothrow_swap.test | 10 | 0.001212s | 0.001248s | 0.001223s | byte equality observed |
| quick.test | 10 | 0.001234s | 0.001266s | 0.001226s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001206s | 0.001227s | 0.001223s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001208s | 0.001228s | 0.001248s | byte equality observed |
| return_function_shared.test | 10 | 0.001301s | 0.001316s | 0.001301s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001303s | 0.001308s | 0.001369s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001305s | 0.001348s | 0.001301s | byte equality observed |
| return_function_static.test | 10 | 0.001187s | 0.001217s | 0.001226s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001241s | 0.001182s | 0.001210s | byte equality observed |
| return_function_static_14.test | 10 | 0.001246s | 0.001235s | 0.001238s | byte equality observed |
| rvalues_test.test | 10 | 0.001223s | 0.001208s | 0.001176s | byte equality observed |
| stateless_test.test | 10 | 0.001220s | 0.001192s | 0.001171s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001167s | 0.001221s | 0.001193s | byte equality observed |
| std_bind_portable.test | 10 | 0.001178s | 0.001161s | 0.001207s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001195s | 0.001172s | 0.001151s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001182s | 0.001152s | 0.001206s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001338s | 0.001307s | 0.001310s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001228s | 0.001241s | 0.001242s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
