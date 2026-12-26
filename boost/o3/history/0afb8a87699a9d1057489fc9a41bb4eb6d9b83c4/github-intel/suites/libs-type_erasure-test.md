# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.421482 | 1.816175 | 1.480516 | 0.002283 | 0.002202 | 0.002033 |
| test_increment.test | RUN | 0.405579 | 1.360978 | 1.284102 | 0.002410 | 0.002288 | 0.002144 |
| test_add.test | RUN | 0.528618 | 2.199927 | 1.941594 | 0.002215 | 0.002337 | 0.002183 |
| test_add_assign.test | RUN | 0.531719 | 2.365089 | 1.994666 | 0.002243 | 0.002442 | 0.002105 |
| test_callable.test | RUN | 0.909684 | 4.114999 | 4.389217 | 0.003308 | 0.003531 | 0.003079 |
| test_reference.test | RUN | 0.426746 | 1.648657 | 1.368457 | 0.002198 | 0.002451 | 0.002124 |
| test_construct.test | RUN | 1.692210 | 19.991369 | 13.591680 | 0.004485 | 0.003963 | 0.004246 |
| test_relaxed.test | RUN | 0.401532 | 1.168207 | 1.194284 | 0.001976 | 0.002300 | 0.002040 |
| test_assign.test | RUN | 5.166262 | 64.944874 | 47.308455 | 0.006659 | 0.004147 | 0.004456 |
| test_construct_ref.test | RUN | 0.519048 | 2.933418 | 1.984957 | 0.002859 | 0.002819 | 0.002730 |
| test_construct_cref.test | RUN | 0.590443 | 2.676018 | 2.537929 | 0.003100 | 0.002996 | 0.002832 |
| test_any_cast.test | RUN | 0.483979 | 2.794096 | 1.917119 | 0.002945 | 0.002518 | 0.002499 |
| test_binding_of.test | RUN | 0.390467 | 1.065942 | 1.143305 | 0.002014 | 0.002110 | 0.002152 |
| test_typeid_of.test | RUN | 0.417643 | 1.566962 | 1.332629 | 0.002378 | 0.002374 | 0.002292 |
| test_nested.test | RUN | 0.444668 | 1.489475 | 1.503097 | 0.002145 | 0.002127 | 0.001862 |
| test_less.test | RUN | 0.625520 | 3.008359 | 2.456480 | 0.003186 | 0.002867 | 0.002642 |
| test_equal.test | RUN | 0.552156 | 2.896653 | 2.019592 | 0.002475 | 0.002792 | 0.002408 |
| test_negate.test | RUN | 0.390750 | 1.136629 | 1.177020 | 0.002140 | 0.001722 | 0.001902 |
| test_dereference.test | RUN | 0.429185 | 1.521754 | 1.328761 | 0.002262 | 0.002628 | 0.002216 |
| test_subscript.test | RUN | 0.479867 | 1.704356 | 1.471921 | 0.002273 | 0.002355 | 0.002109 |
| test_forward_iterator.test | RUN | 0.528745 | 1.916864 | 1.657219 | 0.002379 | 0.002340 | 0.002189 |
| test_tuple.test | RUN | 0.470276 | 1.919018 | 1.513315 | 0.002326 | 0.002382 | 0.002061 |
| test_stream.test | RUN | 0.661179 | 3.244317 | 2.420853 | 0.003213 | 0.002954 | 0.002876 |
| test_deduced.test | RUN | 0.389542 | 1.142997 | 1.155612 | 0.002074 | 0.002320 | 0.001973 |
| test_same_type.test | RUN | 0.441307 | 1.550650 | 1.396470 | 0.002221 | 0.002347 | 0.001984 |
| test_member.test | RUN | 0.583393 | 3.069810 | 2.382681 | 0.003257 | 0.003000 | 0.002780 |
| test_null.test | RUN | 0.435468 | 1.461394 | 1.171480 | 0.002574 | 0.002202 | 0.001951 |
| test_free.test | RUN | 0.504243 | 2.527330 | 1.741364 | 0.002626 | 0.002681 | 0.002410 |
| test_is_empty.test | RUN | 0.402353 | 1.237118 | 1.128766 | 0.002336 | 0.002280 | 0.002016 |
| test_dynamic_any_cast.test | RUN | 0.732020 | 3.741446 | 3.391527 | 0.002883 | 0.003338 | 0.002920 |
| test_limits.test | RUN | 0.652514 | 2.552995 | 2.310342 | 0.002145 | 0.002377 | 0.002234 |
| test_param.test | COMPILE | 0.259278 | 0.682704 | 0.704285 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.253702 | 0.525085 | 0.614231 | — | — | — |
| test_sfinae.test | COMPILE | 0.250353 | 0.527765 | 0.662298 | — | — | — |
| test_interface_order.test | COMPILE | 0.246844 | 0.525343 | 0.654095 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.028585 | 0.048925 | 0.054727 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.235757 | 0.496075 | 0.575140 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.237260 | 0.510776 | 0.607279 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.235664 | 0.497474 | 0.600408 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.232767 | 0.509968 | 0.572735 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.235417 | 0.503503 | 0.609250 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.230394 | 0.483994 | 0.585502 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.235338 | 0.509671 | 0.587488 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.248262 | 0.501092 | 0.632951 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.231706 | 0.485173 | 0.587701 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.237100 | 0.490690 | 0.606433 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.236485 | 0.501889 | 0.598871 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.232088 | 0.506702 | 0.600436 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.235591 | 0.540370 | 0.590378 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.239603 | 0.533349 | 0.620449 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.238449 | 0.530061 | 0.619216 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.231861 | 0.504699 | 0.575574 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.236130 | 0.519594 | 0.623427 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.236391 | 0.515208 | 0.616085 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.239489 | 0.519392 | 0.607659 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.237752 | 0.517714 | 0.626659 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.236096 | 0.515261 | 0.629799 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.229845 | 0.516517 | 0.631265 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.227566 | 0.516200 | 0.623571 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.201190 | 0.509772 | 0.609675 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.972× | 0.977×, 0.968× | 1.002× |
| clang | 0.967× | 0.968×, 0.965× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001437s | 0.001387s | 0.001381s | byte equality observed |
| test_add_assign.test | 10 | 0.001418s | 0.001395s | 0.001356s | byte equality observed |
| test_any_cast.test | 10 | 0.001532s | 0.001502s | 0.001502s | byte equality observed |
| test_assign.test | 5 | 0.004045s | 0.003514s | 0.003860s | byte equality observed |
| test_binding.test | 10 | 0.001330s | 0.001318s | 0.001260s | byte equality observed |
| test_binding_of.test | 10 | 0.001284s | 0.001268s | 0.001232s | byte equality observed |
| test_callable.test | 10 | 0.001855s | 0.001805s | 0.001764s | byte equality observed |
| test_construct.test | 8 | 0.002344s | 0.002351s | 0.002344s | byte equality observed |
| test_construct_cref.test | 10 | 0.001703s | 0.001688s | 0.001664s | byte equality observed |
| test_construct_ref.test | 10 | 0.001572s | 0.001550s | 0.001517s | byte equality observed |
| test_deduced.test | 10 | 0.001314s | 0.001267s | 0.001247s | byte equality observed |
| test_dereference.test | 10 | 0.001327s | 0.001322s | 0.001282s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001696s | 0.001673s | 0.001667s | byte equality observed |
| test_equal.test | 10 | 0.001513s | 0.001523s | 0.001433s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001356s | 0.001325s | 0.001278s | byte equality observed |
| test_free.test | 10 | 0.001472s | 0.001487s | 0.001417s | byte equality observed |
| test_increment.test | 10 | 0.001311s | 0.001319s | 0.001288s | byte equality observed |
| test_is_empty.test | 10 | 0.001339s | 0.001294s | 0.001257s | byte equality observed |
| test_less.test | 10 | 0.001582s | 0.001570s | 0.001552s | byte equality observed |
| test_limits.test | 10 | 0.001418s | 0.001380s | 0.001349s | byte equality observed |
| test_member.test | 9 | 0.001723s | 0.001697s | 0.001657s | byte equality observed |
| test_negate.test | 10 | 0.001300s | 0.001286s | 0.001232s | byte equality observed |
| test_nested.test | 10 | 0.001291s | 0.001354s | 0.001287s | byte equality observed |
| test_null.test | 10 | 0.001351s | 0.001346s | 0.001274s | byte equality observed |
| test_reference.test | 10 | 0.001372s | 0.001346s | 0.001302s | byte equality observed |
| test_relaxed.test | 10 | 0.001352s | 0.001255s | 0.001240s | byte equality observed |
| test_same_type.test | 10 | 0.001340s | 0.001323s | 0.001290s | byte equality observed |
| test_stream.test | 10 | 0.001626s | 0.001667s | 0.001568s | byte equality observed |
| test_subscript.test | 10 | 0.001372s | 0.001355s | 0.001315s | byte equality observed |
| test_tuple.test | 10 | 0.001359s | 0.001352s | 0.001327s | byte equality observed |
| test_typeid_of.test | 10 | 0.001380s | 0.001352s | 0.001310s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
