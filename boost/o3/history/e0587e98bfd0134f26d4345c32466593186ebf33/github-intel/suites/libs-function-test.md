# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.236472 | 1.338959 | 1.127935 | 0.001303 | 0.001235 | 0.001136 |
| function_test_no_rtti.test | RUN | 0.233584 | 1.318423 | 1.127991 | 0.001315 | 0.001399 | 0.001169 |
| function_n_test.test | RUN | 0.221617 | 1.097334 | 0.954610 | 0.000903 | 0.001307 | 0.001142 |
| allocator_test.test | RUN | 0.169465 | 0.606069 | 0.617243 | 0.001329 | 0.001352 | 0.001266 |
| stateless_test.test | RUN | 0.128848 | 0.320421 | 0.393430 | 0.001234 | 0.001147 | 0.001063 |
| lambda_test.test | RUN | 0.277483 | 0.791673 | 0.848838 | 0.001268 | 0.001296 | 0.001235 |
| function_test_fail1.test | COMPILE_FAIL | 0.095447 | 0.211712 | 0.263127 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.098618 | 0.217818 | 0.269110 | — | — | — |
| function_30.test | COMPILE | 0.097823 | 0.222742 | 0.279323 | — | — | — |
| function_30_repeat.test | COMPILE | 0.096627 | 0.226840 | 0.279273 | — | — | — |
| function_arith_cxx98.test | RUN | 0.131847 | 0.390656 | 0.423262 | 0.001240 | 0.001093 | 0.001066 |
| function_arith_portable.test | RUN | 0.126826 | 0.361934 | 0.403798 | 0.001105 | 0.001269 | 0.001194 |
| sum_avg_cxx98.test | RUN | 0.121822 | 0.319441 | 0.372215 | 0.001230 | 0.001056 | 0.001133 |
| sum_avg_portable.test | RUN | 0.123326 | 0.290213 | 0.369778 | 0.001113 | 0.001149 | 0.001157 |
| mem_fun_cxx98.test | RUN | 0.144390 | 0.456927 | 0.477548 | 0.001206 | 0.001168 | 0.001143 |
| mem_fun_portable.test | RUN | 0.140727 | 0.421132 | 0.444806 | 0.001227 | 0.001103 | 0.001132 |
| std_bind_cxx98.test | RUN | 0.131861 | 0.381452 | 0.422578 | 0.001124 | 0.001191 | 0.001197 |
| std_bind_portable.test | RUN | 0.124146 | 0.351853 | 0.385946 | 0.001139 | 0.001327 | 0.001294 |
| function_ref_cxx98.test | RUN | 0.126649 | 0.313323 | 0.372738 | 0.001133 | 0.001226 | 0.001158 |
| function_ref_portable.test | RUN | 0.120556 | 0.287364 | 0.355165 | 0.001179 | 0.001242 | 0.001186 |
| contains_test.test | RUN | 0.156857 | 0.615131 | 0.599502 | 0.001096 | 0.001189 | 0.001009 |
| contains2_test.test | RUN | 0.136556 | 0.445134 | 0.461409 | 0.001101 | 0.001380 | 0.001028 |
| nothrow_swap.test | RUN | 0.133620 | 0.415703 | 0.457325 | 0.001186 | 0.001265 | 0.001113 |
| rvalues_test.test | RUN | 0.146795 | 0.499992 | 0.525137 | 0.001136 | 0.001250 | 0.001146 |
| function_typeof_test.test | COMPILE | 0.097474 | 0.221609 | 0.264462 | — | — | — |
| result_arg_types_test.test | RUN | 0.142215 | 0.347295 | 0.456472 | 0.001144 | 0.001121 | 0.001253 |
| result_arg_n_types_test.test | RUN | 0.153330 | 0.381551 | 0.544004 | 0.001035 | 0.001363 | 0.001242 |
| test_bad_function_call_shared.test | RUN | 0.127434 | 0.318952 | 0.392954 | 0.001261 | 0.001027 | 0.001220 |
| test_bad_function_call_static.test | RUN | 0.120634 | 0.312600 | 0.379040 | 0.001086 | 0.001381 | 0.001179 |
| mixed_cxxstd_shared.test | RUN | 0.133829 | 0.384770 | 0.437675 | 0.001263 | 0.001386 | 0.001214 |
| mixed_cxxstd_static.test | RUN | 0.133449 | 0.379158 | 0.433813 | 0.001243 | 0.001152 | 0.001176 |
| mixed_cxxstd_shared_0x.test | RUN | 0.134414 | 0.375650 | 0.435244 | 0.001220 | 0.001366 | 0.001404 |
| mixed_cxxstd_static_0x.test | RUN | 0.133479 | 0.377587 | 0.443057 | 0.001368 | 0.001236 | 0.001253 |
| mixed_cxxstd_shared_14.test | RUN | 0.133290 | 0.380699 | 0.440437 | 0.001143 | 0.001174 | 0.001176 |
| mixed_cxxstd_static_14.test | RUN | 0.137458 | 0.384006 | 0.429254 | 0.001129 | 0.001347 | 0.001128 |
| return_function_shared.test | RUN | 0.135048 | 0.385028 | 0.421335 | 0.001229 | 0.001353 | 0.001303 |
| return_function_static.test | RUN | 0.126864 | 0.379869 | 0.421502 | 0.001065 | 0.001299 | 0.001105 |
| return_function_shared_0x.test | RUN | 0.134918 | 0.382453 | 0.425998 | 0.001251 | 0.001290 | 0.001219 |
| return_function_static_0x.test | RUN | 0.134532 | 0.374242 | 0.413989 | 0.001170 | 0.001187 | 0.001235 |
| return_function_shared_14.test | RUN | 0.134735 | 0.382252 | 0.428109 | 0.001252 | 0.001324 | 0.001174 |
| return_function_static_14.test | RUN | 0.132691 | 0.375700 | 0.418504 | 0.001202 | 0.001321 | 0.001085 |
| quick.test | RUN | 0.133964 | 0.383209 | 0.422025 | 0.001248 | 0.001211 | 0.001178 |
| issue_42.test | COMPILE | 0.102796 | 0.244756 | 0.289192 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.170465 | 0.527492 | 0.621346 | 0.001079 | 0.001368 | 0.001096 |
| contains_test_no_rtti.test | RUN | 0.162330 | 0.605974 | 0.604662 | 0.001178 | 0.001132 | 0.001039 |
| contains2_test_no_rtti.test | RUN | 0.143002 | 0.436690 | 0.469080 | 0.000945 | 0.001312 | 0.001104 |
| contains3_test.test | RUN | 0.131416 | 0.342324 | 0.414640 | 0.001068 | 0.001318 | 0.001023 |
| contains3_test_no_rtti.test | RUN | 0.089961 | 0.285304 | 0.273035 | 0.000783 | 0.000876 | 0.000858 |
| issue_53.test | COMPILE | 0.084015 | 0.181330 | 0.200200 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.992×, 1.004× | 1.001× |
| clang | 0.968× | 0.970×, 0.966× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000734s | 0.000748s | 0.000715s | byte equality observed |
| contains2_test.test | 10 | 0.000744s | 0.000746s | 0.000699s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000735s | 0.000739s | 0.000699s | byte equality observed |
| contains3_test.test | 10 | 0.000713s | 0.000725s | 0.000703s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000722s | 0.000732s | 0.000702s | byte equality observed |
| contains_test.test | 10 | 0.000733s | 0.000741s | 0.000706s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000735s | 0.000734s | 0.000719s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000736s | 0.000731s | 0.000700s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000735s | 0.000736s | 0.000713s | byte equality observed |
| function_arith_portable.test | 10 | 0.000723s | 0.000741s | 0.000721s | byte equality observed |
| function_n_test.test | 10 | 0.000734s | 0.000730s | 0.000730s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000710s | 0.000700s | 0.000694s | byte equality observed |
| function_ref_portable.test | 10 | 0.000710s | 0.000684s | 0.000700s | byte equality observed |
| function_test.test | 10 | 0.000762s | 0.000746s | 0.000758s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000756s | 0.000746s | 0.000741s | byte equality observed |
| lambda_test.test | 10 | 0.000761s | 0.000710s | 0.000707s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000803s | 0.000781s | 0.000711s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000797s | 0.000791s | 0.000721s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000840s | 0.000855s | 0.000757s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000842s | 0.000842s | 0.000756s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000830s | 0.000830s | 0.000759s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000810s | 0.000796s | 0.000721s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000805s | 0.000793s | 0.000726s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000793s | 0.000827s | 0.000809s | byte equality observed |
| nothrow_swap.test | 10 | 0.000788s | 0.000797s | 0.000777s | byte equality observed |
| quick.test | 10 | 0.000791s | 0.000760s | 0.000792s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000787s | 0.000783s | 0.000813s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000778s | 0.000781s | 0.000785s | byte equality observed |
| return_function_shared.test | 10 | 0.000827s | 0.000840s | 0.000837s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000850s | 0.000829s | 0.000852s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000854s | 0.000842s | 0.000833s | byte equality observed |
| return_function_static.test | 10 | 0.000826s | 0.000805s | 0.000788s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000794s | 0.000812s | 0.000795s | byte equality observed |
| return_function_static_14.test | 10 | 0.000802s | 0.000771s | 0.000802s | byte equality observed |
| rvalues_test.test | 10 | 0.000791s | 0.000796s | 0.000763s | byte equality observed |
| stateless_test.test | 10 | 0.000785s | 0.000804s | 0.000794s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000787s | 0.000771s | 0.000755s | byte equality observed |
| std_bind_portable.test | 10 | 0.000755s | 0.000755s | 0.000750s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000767s | 0.000759s | 0.000783s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000776s | 0.000762s | 0.000793s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000844s | 0.000821s | 0.000844s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000816s | 0.000813s | 0.000812s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
