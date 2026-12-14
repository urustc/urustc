# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.411251 | 1.801229 | 1.477190 | 0.002242 | 0.002256 | 0.002041 |
| test_increment.test | RUN | 0.396526 | 1.377551 | 1.310925 | 0.002154 | 0.002406 | 0.001836 |
| test_add.test | RUN | 0.498565 | 2.241828 | 1.949562 | 0.002428 | 0.002527 | 0.002425 |
| test_add_assign.test | RUN | 0.534697 | 2.364072 | 1.958461 | 0.002446 | 0.002444 | 0.002154 |
| test_callable.test | RUN | 0.867223 | 4.139616 | 4.351965 | 0.003165 | 0.003708 | 0.003115 |
| test_reference.test | RUN | 0.413022 | 1.641038 | 1.374196 | 0.002367 | 0.002378 | 0.002254 |
| test_construct.test | RUN | 1.993269 | 21.046727 | 13.428829 | 0.004227 | 0.004452 | 0.004093 |
| test_relaxed.test | RUN | 0.389938 | 1.165327 | 1.206899 | 0.001940 | 0.002333 | 0.002274 |
| test_assign.test | RUN | 5.110478 | 68.354683 | 46.995903 | 0.006619 | 0.004214 | 0.004393 |
| test_construct_ref.test | RUN | 0.520268 | 2.906269 | 1.998380 | 0.002658 | 0.002904 | 0.002678 |
| test_construct_cref.test | RUN | 0.568966 | 2.710158 | 2.444626 | 0.003029 | 0.003436 | 0.002842 |
| test_any_cast.test | RUN | 0.480581 | 2.838651 | 1.942824 | 0.002529 | 0.003091 | 0.002675 |
| test_binding_of.test | RUN | 0.385560 | 1.085036 | 1.161345 | 0.002107 | 0.002419 | 0.002024 |
| test_typeid_of.test | RUN | 0.409051 | 1.581960 | 1.304413 | 0.002528 | 0.002729 | 0.002089 |
| test_nested.test | RUN | 0.434971 | 1.533584 | 1.474102 | 0.002124 | 0.002664 | 0.002088 |
| test_less.test | RUN | 0.574419 | 3.058804 | 2.460263 | 0.002786 | 0.003070 | 0.002830 |
| test_equal.test | RUN | 0.563937 | 2.897477 | 1.998500 | 0.002438 | 0.002807 | 0.002436 |
| test_negate.test | RUN | 0.373128 | 1.147994 | 1.177765 | 0.002126 | 0.002235 | 0.002179 |
| test_dereference.test | RUN | 0.414066 | 1.507338 | 1.362408 | 0.002314 | 0.002508 | 0.002184 |
| test_subscript.test | RUN | 0.436942 | 1.709435 | 1.483074 | 0.002186 | 0.002651 | 0.002305 |
| test_forward_iterator.test | RUN | 0.532944 | 1.926958 | 1.603786 | 0.002531 | 0.002511 | 0.002221 |
| test_tuple.test | RUN | 0.442173 | 1.952309 | 1.554667 | 0.002375 | 0.002588 | 0.002310 |
| test_stream.test | RUN | 0.595265 | 3.186518 | 2.415149 | 0.002850 | 0.003089 | 0.002741 |
| test_deduced.test | RUN | 0.409063 | 1.144894 | 1.152712 | 0.002703 | 0.002390 | 0.002120 |
| test_same_type.test | RUN | 0.431404 | 1.536876 | 1.424640 | 0.002290 | 0.002680 | 0.001985 |
| test_member.test | RUN | 0.567998 | 3.009577 | 2.391737 | 0.003301 | 0.003407 | 0.003080 |
| test_null.test | RUN | 0.422137 | 1.408111 | 1.188547 | 0.002556 | 0.002672 | 0.002208 |
| test_free.test | RUN | 0.482099 | 2.560980 | 1.765045 | 0.002345 | 0.002880 | 0.002623 |
| test_is_empty.test | RUN | 0.370635 | 1.245417 | 1.121332 | 0.002124 | 0.002587 | 0.002310 |
| test_dynamic_any_cast.test | RUN | 0.721655 | 3.748842 | 3.382641 | 0.002798 | 0.003609 | 0.002743 |
| test_limits.test | RUN | 0.644067 | 2.578029 | 2.331844 | 0.002096 | 0.002630 | 0.002270 |
| test_param.test | COMPILE | 0.245117 | 0.677009 | 0.713523 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.240850 | 0.513313 | 0.633981 | — | — | — |
| test_sfinae.test | COMPILE | 0.242538 | 0.525770 | 0.654296 | — | — | — |
| test_interface_order.test | COMPILE | 0.235179 | 0.528412 | 0.644002 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027605 | 0.049075 | 0.054140 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.229495 | 0.507029 | 0.575019 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.229552 | 0.501784 | 0.596911 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.229257 | 0.513933 | 0.599303 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.227400 | 0.497875 | 0.571911 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.227584 | 0.510278 | 0.585838 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.223016 | 0.483239 | 0.581040 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.227176 | 0.506235 | 0.575000 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.238101 | 0.522402 | 0.628953 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.226357 | 0.488389 | 0.563571 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.226531 | 0.498051 | 0.615763 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.230484 | 0.484709 | 0.591704 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.226148 | 0.498827 | 0.599315 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.230386 | 0.530063 | 0.605557 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.232970 | 0.522233 | 0.621402 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.229917 | 0.533234 | 0.627101 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.224757 | 0.515908 | 0.567534 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.231276 | 0.517657 | 0.619994 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.233358 | 0.516809 | 0.622229 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.231068 | 0.516920 | 0.605871 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.233585 | 0.513703 | 0.618719 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.234990 | 0.516481 | 0.620678 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.234168 | 0.522265 | 0.623031 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.217355 | 0.522964 | 0.394151 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.177505 | 0.418262 | 0.520961 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.971×, 0.969× | 1.005× |
| clang | 0.966× | 0.969×, 0.963× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001415s | 0.001384s | 0.001372s | byte equality observed |
| test_add_assign.test | 10 | 0.001417s | 0.001369s | 0.001332s | byte equality observed |
| test_any_cast.test | 10 | 0.001512s | 0.001498s | 0.001477s | byte equality observed |
| test_assign.test | 5 | 0.004067s | 0.003425s | 0.003861s | byte equality observed |
| test_binding.test | 10 | 0.001305s | 0.001303s | 0.001248s | byte equality observed |
| test_binding_of.test | 10 | 0.001255s | 0.001236s | 0.001234s | byte equality observed |
| test_callable.test | 9 | 0.001832s | 0.001781s | 0.001766s | byte equality observed |
| test_construct.test | 8 | 0.002344s | 0.002277s | 0.002252s | byte equality observed |
| test_construct_cref.test | 10 | 0.001687s | 0.001679s | 0.001626s | byte equality observed |
| test_construct_ref.test | 10 | 0.001534s | 0.001525s | 0.001486s | byte equality observed |
| test_deduced.test | 10 | 0.001279s | 0.001254s | 0.001233s | byte equality observed |
| test_dereference.test | 10 | 0.001319s | 0.001296s | 0.001273s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001666s | 0.001637s | 0.001649s | byte equality observed |
| test_equal.test | 10 | 0.001494s | 0.001433s | 0.001433s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001353s | 0.001292s | 0.001288s | byte equality observed |
| test_free.test | 9 | 0.001457s | 0.001411s | 0.001436s | byte equality observed |
| test_increment.test | 10 | 0.001318s | 0.001303s | 0.001264s | byte equality observed |
| test_is_empty.test | 10 | 0.001278s | 0.001261s | 0.001277s | byte equality observed |
| test_less.test | 8 | 0.001568s | 0.001579s | 0.001553s | byte equality observed |
| test_limits.test | 10 | 0.001395s | 0.001346s | 0.001342s | byte equality observed |
| test_member.test | 10 | 0.001690s | 0.001678s | 0.001646s | byte equality observed |
| test_negate.test | 10 | 0.001288s | 0.001232s | 0.001230s | byte equality observed |
| test_nested.test | 10 | 0.001299s | 0.001253s | 0.001224s | byte equality observed |
| test_null.test | 10 | 0.001306s | 0.001274s | 0.001284s | byte equality observed |
| test_reference.test | 10 | 0.001323s | 0.001293s | 0.001316s | byte equality observed |
| test_relaxed.test | 10 | 0.001273s | 0.001266s | 0.001274s | byte equality observed |
| test_same_type.test | 10 | 0.001318s | 0.001305s | 0.001277s | byte equality observed |
| test_stream.test | 10 | 0.001622s | 0.001596s | 0.001573s | byte equality observed |
| test_subscript.test | 10 | 0.001369s | 0.001321s | 0.001283s | byte equality observed |
| test_tuple.test | 10 | 0.001374s | 0.001285s | 0.001318s | byte equality observed |
| test_typeid_of.test | 10 | 0.001346s | 0.001320s | 0.001318s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
