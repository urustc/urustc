# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.535832 | 2.075137 | 1.880345 | 0.004405 | 0.003608 | 0.003522 |
| test_increment.test | RUN | 0.501458 | 1.516351 | 1.611577 | 0.003155 | 0.003159 | 0.003309 |
| test_add.test | RUN | 0.664338 | 2.455129 | 2.389748 | 0.003466 | 0.003843 | 0.003629 |
| test_add_assign.test | RUN | 0.651941 | 2.628312 | 2.474270 | 0.003548 | 0.003730 | 0.003859 |
| test_callable.test | RUN | 1.061389 | 4.553916 | 5.385497 | 0.005671 | 0.006447 | 0.006389 |
| test_reference.test | RUN | 0.547074 | 1.819115 | 1.679629 | 0.003332 | 0.003639 | 0.003687 |
| test_construct.test | RUN | 2.140066 | 23.400808 | 15.354022 | 0.008275 | 0.007907 | 0.008180 |
| test_relaxed.test | RUN | 0.488714 | 1.305672 | 1.527759 | 0.003299 | 0.003136 | 0.003262 |
| test_assign.test | RUN | 5.107020 | 75.938025 | 52.910008 | 0.010899 | 0.007646 | 0.007873 |
| test_construct_ref.test | RUN | 0.625902 | 3.254660 | 2.520768 | 0.004313 | 0.004374 | 0.005000 |
| test_construct_cref.test | RUN | 0.704254 | 2.908440 | 2.981522 | 0.005408 | 0.005833 | 0.005545 |
| test_any_cast.test | RUN | 0.608470 | 3.042017 | 2.397655 | 0.004289 | 0.004048 | 0.004563 |
| test_binding_of.test | RUN | 0.485770 | 1.146601 | 1.435637 | 0.003063 | 0.003256 | 0.002865 |
| test_typeid_of.test | RUN | 0.518877 | 1.742199 | 1.644896 | 0.003700 | 0.003620 | 0.003617 |
| test_nested.test | RUN | 0.550143 | 1.577434 | 1.783143 | 0.003740 | 0.003277 | 0.003258 |
| test_less.test | RUN | 0.732751 | 3.321044 | 3.022302 | 0.004975 | 0.005023 | 0.004683 |
| test_equal.test | RUN | 0.671491 | 3.174602 | 2.471684 | 0.004385 | 0.004449 | 0.004253 |
| test_negate.test | RUN | 0.482765 | 1.310301 | 1.433352 | 0.003032 | 0.003274 | 0.003178 |
| test_dereference.test | RUN | 0.552770 | 1.699150 | 1.740442 | 0.003630 | 0.003581 | 0.002969 |
| test_subscript.test | RUN | 0.575991 | 1.924459 | 1.807154 | 0.003638 | 0.003761 | 0.003731 |
| test_forward_iterator.test | RUN | 0.638087 | 2.135758 | 1.872758 | 0.003557 | 0.003573 | 0.003647 |
| test_tuple.test | RUN | 0.597342 | 2.079301 | 1.969959 | 0.003627 | 0.003412 | 0.003558 |
| test_stream.test | RUN | 0.736157 | 3.242200 | 3.052341 | 0.004734 | 0.004736 | 0.004967 |
| test_deduced.test | RUN | 0.488884 | 1.214650 | 1.335399 | 0.003247 | 0.003309 | 0.003094 |
| test_same_type.test | RUN | 0.560460 | 1.627672 | 1.789928 | 0.003457 | 0.003455 | 0.003100 |
| test_member.test | RUN | 0.704369 | 3.269043 | 2.788148 | 0.005091 | 0.005576 | 0.005661 |
| test_null.test | RUN | 0.491938 | 1.481856 | 1.570039 | 0.003508 | 0.003151 | 0.003082 |
| test_free.test | RUN | 0.607332 | 2.787329 | 1.890542 | 0.004033 | 0.004267 | 0.004172 |
| test_is_empty.test | RUN | 0.479422 | 1.384654 | 1.439437 | 0.003291 | 0.003173 | 0.003267 |
| test_dynamic_any_cast.test | RUN | 0.862907 | 4.093176 | 4.255157 | 0.004844 | 0.005018 | 0.005333 |
| test_limits.test | RUN | 0.807786 | 2.760388 | 2.631694 | 0.003416 | 0.003693 | 0.003644 |
| test_param.test | COMPILE | 0.322483 | 0.748012 | 0.974321 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.331592 | 0.576298 | 0.879650 | — | — | — |
| test_sfinae.test | COMPILE | 0.324276 | 0.575331 | 0.767103 | — | — | — |
| test_interface_order.test | COMPILE | 0.322411 | 0.626890 | 0.845683 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.039176 | 0.059365 | 0.061704 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.304208 | 0.553537 | 0.672807 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.300413 | 0.580813 | 0.764014 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.302928 | 0.592378 | 0.795407 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.305495 | 0.578147 | 0.671488 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.298415 | 0.586640 | 0.786463 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.294368 | 0.584956 | 0.656730 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.304526 | 0.566565 | 0.798433 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.317652 | 0.616806 | 0.829771 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.300715 | 0.584565 | 0.720133 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.298642 | 0.560657 | 0.771010 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.308012 | 0.593453 | 0.772520 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.303460 | 0.611923 | 0.783025 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.307428 | 0.586796 | 0.702506 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.308945 | 0.629754 | 0.813706 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.308773 | 0.551901 | 0.807936 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.302111 | 0.624037 | 0.704392 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.304431 | 0.619385 | 0.810664 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.302762 | 0.555434 | 0.760772 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.309976 | 0.621956 | 0.813322 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.307286 | 0.601704 | 0.695622 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.306701 | 0.559413 | 0.818577 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.306003 | 0.610582 | 0.820539 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.264268 | 0.554615 | 0.694397 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.257432 | 0.440292 | 0.495202 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.979× | 0.979×, 0.979× | 1.002× |
| clang | 0.954× | 0.934×, 0.973× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.002009s | 0.001974s | 0.001997s | byte equality observed |
| test_add_assign.test | 9 | 0.002005s | 0.002003s | 0.001949s | byte equality observed |
| test_any_cast.test | 8 | 0.002335s | 0.002271s | 0.002281s | byte equality observed |
| test_assign.test | 3 | 0.006219s | 0.005461s | 0.005878s | byte equality observed |
| test_binding.test | 10 | 0.001863s | 0.001823s | 0.001842s | byte equality observed |
| test_binding_of.test | 10 | 0.001702s | 0.001661s | 0.001692s | byte equality observed |
| test_callable.test | 6 | 0.003151s | 0.003079s | 0.003115s | byte equality observed |
| test_construct.test | 5 | 0.004094s | 0.004038s | 0.003996s | byte equality observed |
| test_construct_cref.test | 7 | 0.002782s | 0.002776s | 0.002738s | byte equality observed |
| test_construct_ref.test | 8 | 0.002489s | 0.002397s | 0.002469s | byte equality observed |
| test_deduced.test | 10 | 0.001718s | 0.001752s | 0.001660s | byte equality observed |
| test_dereference.test | 10 | 0.001850s | 0.001784s | 0.001852s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002771s | 0.002664s | 0.002719s | byte equality observed |
| test_equal.test | 8 | 0.002251s | 0.002260s | 0.002241s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001855s | 0.001816s | 0.001796s | byte equality observed |
| test_free.test | 8 | 0.002258s | 0.002255s | 0.002273s | byte equality observed |
| test_increment.test | 10 | 0.001805s | 0.001784s | 0.001740s | byte equality observed |
| test_is_empty.test | 10 | 0.001785s | 0.001756s | 0.001742s | byte equality observed |
| test_less.test | 8 | 0.002480s | 0.002455s | 0.002472s | byte equality observed |
| test_limits.test | 9 | 0.001958s | 0.001898s | 0.001932s | byte equality observed |
| test_member.test | 6 | 0.002908s | 0.002819s | 0.002836s | byte equality observed |
| test_negate.test | 9 | 0.001695s | 0.001696s | 0.001675s | byte equality observed |
| test_nested.test | 10 | 0.001791s | 0.001771s | 0.001733s | byte equality observed |
| test_null.test | 9 | 0.001891s | 0.001810s | 0.001798s | byte equality observed |
| test_reference.test | 10 | 0.001986s | 0.001896s | 0.001888s | byte equality observed |
| test_relaxed.test | 10 | 0.001756s | 0.001704s | 0.001703s | byte equality observed |
| test_same_type.test | 10 | 0.001876s | 0.001856s | 0.001866s | byte equality observed |
| test_stream.test | 7 | 0.002638s | 0.002619s | 0.002598s | byte equality observed |
| test_subscript.test | 9 | 0.001953s | 0.001864s | 0.001868s | byte equality observed |
| test_tuple.test | 9 | 0.001983s | 0.001947s | 0.001860s | byte equality observed |
| test_typeid_of.test | 8 | 0.001992s | 0.001936s | 0.001912s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
