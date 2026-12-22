# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.529138 | 2.022175 | 1.871885 | 0.003419 | 0.003473 | 0.003311 |
| test_increment.test | RUN | 0.535434 | 1.505689 | 1.624037 | 0.003235 | 0.003351 | 0.003199 |
| test_add.test | RUN | 0.644062 | 2.431184 | 2.385196 | 0.003470 | 0.003718 | 0.003906 |
| test_add_assign.test | RUN | 0.658947 | 2.612302 | 2.456964 | 0.003356 | 0.003527 | 0.003681 |
| test_callable.test | RUN | 1.091785 | 4.477615 | 5.352173 | 0.006190 | 0.006644 | 0.006420 |
| test_reference.test | RUN | 0.514203 | 1.826690 | 1.688453 | 0.003444 | 0.003570 | 0.003514 |
| test_construct.test | RUN | 2.147045 | 22.699356 | 15.333594 | 0.007944 | 0.008314 | 0.008082 |
| test_relaxed.test | RUN | 0.483530 | 1.320515 | 1.511344 | 0.003377 | 0.003298 | 0.003157 |
| test_assign.test | RUN | 5.492838 | 69.585734 | 52.850491 | 0.011657 | 0.007526 | 0.007626 |
| test_construct_ref.test | RUN | 0.627507 | 3.090799 | 2.401825 | 0.004709 | 0.004696 | 0.004868 |
| test_construct_cref.test | RUN | 0.714064 | 2.977488 | 3.094308 | 0.005486 | 0.005288 | 0.005595 |
| test_any_cast.test | RUN | 0.601813 | 3.032237 | 2.315875 | 0.004390 | 0.004012 | 0.004535 |
| test_binding_of.test | RUN | 0.492432 | 1.165650 | 1.464484 | 0.003147 | 0.003089 | 0.003004 |
| test_typeid_of.test | RUN | 0.529976 | 1.733377 | 1.598329 | 0.003847 | 0.003647 | 0.003715 |
| test_nested.test | RUN | 0.576558 | 1.578638 | 1.890586 | 0.003356 | 0.003299 | 0.003391 |
| test_less.test | RUN | 0.726059 | 3.279425 | 3.040388 | 0.004817 | 0.004916 | 0.004704 |
| test_equal.test | RUN | 0.660766 | 3.073450 | 2.530913 | 0.004330 | 0.004690 | 0.004415 |
| test_negate.test | RUN | 0.494600 | 1.276775 | 1.448529 | 0.003097 | 0.003407 | 0.003325 |
| test_dereference.test | RUN | 0.547824 | 1.652385 | 1.771706 | 0.003624 | 0.003235 | 0.003259 |
| test_subscript.test | RUN | 0.559750 | 1.815896 | 1.763875 | 0.003541 | 0.003398 | 0.003390 |
| test_forward_iterator.test | RUN | 0.657782 | 2.048114 | 2.210853 | 0.003475 | 0.003153 | 0.002968 |
| test_tuple.test | RUN | 0.586843 | 1.985939 | 1.944851 | 0.003282 | 0.003489 | 0.003322 |
| test_stream.test | RUN | 0.763496 | 3.307240 | 2.742311 | 0.004799 | 0.004817 | 0.004548 |
| test_deduced.test | RUN | 0.511243 | 1.152358 | 1.481160 | 0.002864 | 0.002952 | 0.003094 |
| test_same_type.test | RUN | 0.543572 | 1.562112 | 1.767076 | 0.003432 | 0.003231 | 0.003272 |
| test_member.test | RUN | 0.706420 | 3.148368 | 2.823642 | 0.005767 | 0.005548 | 0.005887 |
| test_null.test | RUN | 0.500066 | 1.561096 | 1.533787 | 0.003361 | 0.003589 | 0.003492 |
| test_free.test | RUN | 0.599464 | 2.753265 | 1.884340 | 0.004325 | 0.004481 | 0.003871 |
| test_is_empty.test | RUN | 0.473644 | 1.399366 | 1.398915 | 0.003155 | 0.003392 | 0.003048 |
| test_dynamic_any_cast.test | RUN | 0.885682 | 3.791932 | 4.107091 | 0.005200 | 0.004931 | 0.005197 |
| test_limits.test | RUN | 0.826997 | 2.820720 | 2.941550 | 0.003542 | 0.003576 | 0.003386 |
| test_param.test | COMPILE | 0.342709 | 0.815807 | 0.850205 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.329062 | 0.609017 | 0.744379 | — | — | — |
| test_sfinae.test | COMPILE | 0.328500 | 0.619665 | 0.812468 | — | — | — |
| test_interface_order.test | COMPILE | 0.309257 | 0.586158 | 0.818545 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.040621 | 0.060607 | 0.065507 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.304245 | 0.570964 | 0.675936 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.305548 | 0.588636 | 0.801154 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.301377 | 0.582251 | 0.789317 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.298926 | 0.565326 | 0.671429 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.301433 | 0.559487 | 0.781877 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.292167 | 0.567997 | 0.742287 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.299200 | 0.593930 | 0.701637 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.314444 | 0.542923 | 0.762904 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.300462 | 0.575621 | 0.768562 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.300254 | 0.580626 | 0.792376 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.297305 | 0.524156 | 0.792646 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.298278 | 0.606172 | 0.801030 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.305465 | 0.629119 | 0.708994 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.304073 | 0.574593 | 0.827165 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.303965 | 0.628862 | 0.738273 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.297911 | 0.592250 | 0.780938 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.304772 | 0.564355 | 0.822803 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.303747 | 0.600382 | 0.829327 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.304324 | 0.602300 | 0.762550 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.306523 | 0.579531 | 0.693403 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.305827 | 0.599888 | 0.822827 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.303138 | 0.607140 | 0.831368 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.308731 | 0.573769 | 0.681419 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.304981 | 0.517272 | 0.500571 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.969×† | 1.062×, 0.877× | 1.103× |
| clang | 0.974×† | 0.974×, 0.975× | 0.896× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.002077s | 0.002038s | 0.001979s | byte equality observed |
| test_add_assign.test | 9 | 0.002044s | 0.002006s | 0.001959s | byte equality observed |
| test_any_cast.test | 8 | 0.002343s | 0.002339s | 0.002256s | byte equality observed |
| test_assign.test | 3 | 0.006396s | 0.005712s | 0.005983s | byte equality observed |
| test_binding.test | 10 | 0.001874s | 0.001904s | 0.001815s | byte equality observed |
| test_binding_of.test | 10 | 0.001773s | 0.001768s | 0.001663s | byte equality observed |
| test_callable.test | 6 | 0.003158s | 0.003179s | 0.003105s | byte equality observed |
| test_construct.test | 5 | 0.004077s | 0.004185s | 0.004013s | byte equality observed |
| test_construct_cref.test | 7 | 0.002838s | 0.002874s | 0.002748s | byte equality observed |
| test_construct_ref.test | 8 | 0.002507s | 0.002497s | 0.002467s | byte equality observed |
| test_deduced.test | 10 | 0.001795s | 0.001753s | 0.001669s | byte equality observed |
| test_dereference.test | 10 | 0.001898s | 0.001886s | 0.001826s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002745s | 0.002790s | 0.002702s | byte equality observed |
| test_equal.test | 8 | 0.002257s | 0.002359s | 0.002242s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001895s | 0.001843s | 0.001842s | byte equality observed |
| test_free.test | 8 | 0.002297s | 0.002300s | 0.002223s | byte equality observed |
| test_increment.test | 10 | 0.001808s | 0.001813s | 0.001736s | byte equality observed |
| test_is_empty.test | 10 | 0.001864s | 0.001780s | 0.001747s | byte equality observed |
| test_less.test | 8 | 0.002534s | 0.002546s | 0.002454s | byte equality observed |
| test_limits.test | 9 | 0.001966s | 0.001960s | 0.001944s | byte equality observed |
| test_member.test | 7 | 0.002956s | 0.002901s | 0.002857s | byte equality observed |
| test_negate.test | 10 | 0.001738s | 0.001740s | 0.001694s | byte equality observed |
| test_nested.test | 9 | 0.001804s | 0.001797s | 0.001740s | byte equality observed |
| test_null.test | 10 | 0.001888s | 0.001882s | 0.001852s | byte equality observed |
| test_reference.test | 8 | 0.001957s | 0.001945s | 0.001890s | byte equality observed |
| test_relaxed.test | 9 | 0.001812s | 0.001818s | 0.001712s | byte equality observed |
| test_same_type.test | 8 | 0.001893s | 0.001886s | 0.001837s | byte equality observed |
| test_stream.test | 7 | 0.002669s | 0.002675s | 0.002607s | byte equality observed |
| test_subscript.test | 9 | 0.001966s | 0.001957s | 0.001979s | byte equality observed |
| test_tuple.test | 9 | 0.001966s | 0.001987s | 0.001913s | byte equality observed |
| test_typeid_of.test | 9 | 0.001964s | 0.002022s | 0.001963s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
