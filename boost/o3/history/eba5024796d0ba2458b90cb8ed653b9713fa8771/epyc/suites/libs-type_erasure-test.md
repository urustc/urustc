# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.718252 | 2.804231 | 2.811321 | 0.004363 | 0.004465 | 0.004053 |
| test_increment.test | RUN | 0.676846 | 2.125862 | 2.384596 | 0.004004 | 0.003966 | 0.003952 |
| test_add.test | RUN | 0.911190 | 3.278366 | 3.528702 | 0.004106 | 0.004742 | 0.004715 |
| test_add_assign.test | RUN | 0.881108 | 3.571293 | 3.701910 | 0.004880 | 0.004749 | 0.004589 |
| test_callable.test | RUN | 1.426972 | 6.077565 | 7.780139 | 0.007592 | 0.008378 | 0.007604 |
| test_reference.test | RUN | 0.723632 | 2.478407 | 2.528540 | 0.004384 | 0.004637 | 0.004363 |
| test_construct.test | RUN | 2.871886 | 28.698746 | 21.926962 | 0.010733 | 0.010288 | 0.008632 |
| test_relaxed.test | RUN | 0.679384 | 1.811228 | 2.320942 | 0.003691 | 0.003703 | 0.003849 |
| test_assign.test | RUN | 7.164468 | 88.567685 | 74.687493 | 0.016427 | 0.008641 | 0.009249 |
| test_construct_ref.test | RUN | 0.853450 | 4.308975 | 3.605985 | 0.006233 | 0.005919 | 0.006059 |
| test_construct_cref.test | RUN | 0.927524 | 4.041007 | 4.616713 | 0.006585 | 0.007306 | 0.007193 |
| test_any_cast.test | RUN | 0.860173 | 4.160209 | 3.457353 | 0.005795 | 0.005304 | 0.004841 |
| test_binding_of.test | RUN | 0.637664 | 1.691960 | 2.224516 | 0.003793 | 0.003689 | 0.003798 |
| test_typeid_of.test | RUN | 0.698378 | 2.368862 | 2.436030 | 0.004053 | 0.004544 | 0.004237 |
| test_nested.test | RUN | 0.789574 | 2.331647 | 2.855421 | 0.003958 | 0.004103 | 0.003466 |
| test_less.test | RUN | 0.989384 | 4.555796 | 4.313540 | 0.005704 | 0.005812 | 0.005348 |
| test_equal.test | RUN | 0.880088 | 4.324157 | 3.804996 | 0.005076 | 0.005701 | 0.005462 |
| test_negate.test | RUN | 0.658964 | 1.760270 | 2.228613 | 0.003726 | 0.003812 | 0.003990 |
| test_dereference.test | RUN | 0.741472 | 2.258806 | 2.694039 | 0.004444 | 0.003898 | 0.004103 |
| test_subscript.test | RUN | 0.767559 | 2.547250 | 2.802992 | 0.004450 | 0.003902 | 0.004520 |
| test_forward_iterator.test | RUN | 0.894061 | 2.741592 | 2.959317 | 0.004186 | 0.003869 | 0.003627 |
| test_tuple.test | RUN | 0.784550 | 2.720980 | 2.931328 | 0.004582 | 0.004021 | 0.004429 |
| test_stream.test | RUN | 0.997802 | 4.506678 | 4.499604 | 0.006418 | 0.005898 | 0.006102 |
| test_deduced.test | RUN | 0.655226 | 1.617593 | 2.047063 | 0.003355 | 0.003661 | 0.003204 |
| test_same_type.test | RUN | 0.740590 | 2.307095 | 2.718169 | 0.004150 | 0.004179 | 0.004554 |
| test_member.test | RUN | 0.942718 | 4.572271 | 3.802376 | 0.006533 | 0.006409 | 0.006514 |
| test_null.test | RUN | 0.670513 | 2.263146 | 2.357408 | 0.004224 | 0.004003 | 0.004405 |
| test_free.test | RUN | 0.843155 | 3.628652 | 3.369257 | 0.004992 | 0.004881 | 0.004609 |
| test_is_empty.test | RUN | 0.648376 | 1.806476 | 2.217374 | 0.003716 | 0.003733 | 0.004242 |
| test_dynamic_any_cast.test | RUN | 1.167172 | 5.047921 | 6.142212 | 0.006686 | 0.006074 | 0.006324 |
| test_limits.test | RUN | 1.105234 | 3.796087 | 3.958546 | 0.004232 | 0.004129 | 0.004093 |
| test_param.test | COMPILE | 0.473251 | 1.082049 | 1.483422 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.437645 | 0.878261 | 1.341737 | — | — | — |
| test_sfinae.test | COMPILE | 0.425244 | 0.871750 | 1.301615 | — | — | — |
| test_interface_order.test | COMPILE | 0.434428 | 0.842859 | 1.119061 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.052436 | 0.078314 | 0.086853 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.406149 | 0.793115 | 1.157962 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.404498 | 0.789621 | 1.047443 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.402912 | 0.708158 | 1.206867 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.402446 | 0.795416 | 1.040258 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.403858 | 0.792641 | 1.267024 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.397103 | 0.741317 | 1.211680 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.427029 | 0.792837 | 1.087062 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.428302 | 0.840502 | 1.301668 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.405009 | 0.770945 | 1.202981 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.398893 | 0.808018 | 1.109217 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.411385 | 0.767621 | 1.216318 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.395763 | 0.804004 | 1.246710 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.409367 | 0.862672 | 1.104006 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.405315 | 0.816172 | 1.259668 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.410989 | 0.850247 | 1.283448 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.399720 | 0.768011 | 1.142126 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.406901 | 0.860418 | 1.273962 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.407259 | 0.835694 | 1.269987 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.421398 | 0.760177 | 1.063335 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.421696 | 0.851455 | 1.255948 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.413353 | 0.829173 | 1.091248 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.406724 | 0.768623 | 1.289158 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.376736 | 0.843956 | 1.052390 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.369358 | 0.609697 | 0.845182 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974× | 0.975×, 0.973× | 1.003× |
| clang | 0.964× | 0.961×, 0.966× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.003083s | 0.002945s | 0.002921s | byte equality observed |
| test_add_assign.test | 7 | 0.003054s | 0.002896s | 0.002932s | byte equality observed |
| test_any_cast.test | 7 | 0.003568s | 0.003514s | 0.003409s | byte equality observed |
| test_assign.test | 3 | 0.011064s | 0.009181s | 0.009929s | byte equality observed |
| test_binding.test | 9 | 0.002848s | 0.002774s | 0.002712s | byte equality observed |
| test_binding_of.test | 8 | 0.002593s | 0.002534s | 0.002483s | byte equality observed |
| test_callable.test | 6 | 0.004708s | 0.004765s | 0.004660s | byte equality observed |
| test_construct.test | 4 | 0.006269s | 0.006337s | 0.005837s | byte equality observed |
| test_construct_cref.test | 6 | 0.004323s | 0.004314s | 0.004206s | byte equality observed |
| test_construct_ref.test | 7 | 0.003790s | 0.003756s | 0.003658s | byte equality observed |
| test_deduced.test | 9 | 0.002596s | 0.002538s | 0.002509s | byte equality observed |
| test_dereference.test | 8 | 0.002823s | 0.002748s | 0.002690s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004174s | 0.004129s | 0.004079s | byte equality observed |
| test_equal.test | 7 | 0.003483s | 0.003430s | 0.003368s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002803s | 0.002783s | 0.002726s | byte equality observed |
| test_free.test | 7 | 0.003475s | 0.003375s | 0.003416s | byte equality observed |
| test_increment.test | 8 | 0.002689s | 0.002617s | 0.002624s | byte equality observed |
| test_is_empty.test | 8 | 0.002736s | 0.002679s | 0.002633s | byte equality observed |
| test_less.test | 6 | 0.003756s | 0.003680s | 0.003706s | byte equality observed |
| test_limits.test | 8 | 0.002955s | 0.002914s | 0.002857s | byte equality observed |
| test_member.test | 5 | 0.004371s | 0.004230s | 0.004314s | byte equality observed |
| test_negate.test | 8 | 0.002622s | 0.002563s | 0.002555s | byte equality observed |
| test_nested.test | 9 | 0.002684s | 0.002674s | 0.002633s | byte equality observed |
| test_null.test | 8 | 0.002826s | 0.002823s | 0.002687s | byte equality observed |
| test_reference.test | 8 | 0.002923s | 0.002892s | 0.002870s | byte equality observed |
| test_relaxed.test | 9 | 0.002634s | 0.002555s | 0.002540s | byte equality observed |
| test_same_type.test | 9 | 0.002845s | 0.002762s | 0.002720s | byte equality observed |
| test_stream.test | 6 | 0.004058s | 0.004044s | 0.004003s | byte equality observed |
| test_subscript.test | 8 | 0.002920s | 0.002919s | 0.002838s | byte equality observed |
| test_tuple.test | 8 | 0.002899s | 0.002942s | 0.002771s | byte equality observed |
| test_typeid_of.test | 8 | 0.002936s | 0.002877s | 0.002828s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
