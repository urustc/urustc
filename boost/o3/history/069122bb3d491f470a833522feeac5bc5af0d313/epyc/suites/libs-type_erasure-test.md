# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.530099 | 2.006766 | 1.859288 | 0.003516 | 0.003680 | 0.003227 |
| test_increment.test | RUN | 0.533811 | 1.506285 | 1.633946 | 0.003089 | 0.003422 | 0.003234 |
| test_add.test | RUN | 0.642722 | 2.409650 | 2.391192 | 0.003879 | 0.003790 | 0.003559 |
| test_add_assign.test | RUN | 0.660293 | 2.594266 | 2.424381 | 0.003353 | 0.003690 | 0.003764 |
| test_callable.test | RUN | 1.080442 | 4.444814 | 5.329898 | 0.006267 | 0.006333 | 0.006414 |
| test_reference.test | RUN | 0.519741 | 1.801951 | 1.702121 | 0.003478 | 0.003645 | 0.003318 |
| test_construct.test | RUN | 2.187435 | 22.554677 | 15.421740 | 0.008108 | 0.008409 | 0.008531 |
| test_relaxed.test | RUN | 0.490758 | 1.312633 | 1.517848 | 0.003433 | 0.003255 | 0.003077 |
| test_assign.test | RUN | 5.268873 | 68.702371 | 53.211223 | 0.011839 | 0.007408 | 0.007708 |
| test_construct_ref.test | RUN | 0.648235 | 3.216185 | 2.401522 | 0.004815 | 0.004329 | 0.004368 |
| test_construct_cref.test | RUN | 0.702639 | 2.857010 | 2.996573 | 0.005607 | 0.005174 | 0.005585 |
| test_any_cast.test | RUN | 0.602337 | 3.017355 | 2.383744 | 0.004626 | 0.004031 | 0.004585 |
| test_binding_of.test | RUN | 0.489809 | 1.164218 | 1.445167 | 0.003236 | 0.003081 | 0.003189 |
| test_typeid_of.test | RUN | 0.520821 | 1.745358 | 1.630503 | 0.003566 | 0.003669 | 0.003633 |
| test_nested.test | RUN | 0.574568 | 1.593875 | 1.861445 | 0.003530 | 0.003445 | 0.003313 |
| test_less.test | RUN | 0.736949 | 3.246284 | 2.938100 | 0.005794 | 0.004889 | 0.004191 |
| test_equal.test | RUN | 0.674859 | 3.145868 | 2.462683 | 0.004224 | 0.004512 | 0.004395 |
| test_negate.test | RUN | 0.494301 | 1.297339 | 1.440267 | 0.003313 | 0.003092 | 0.003258 |
| test_dereference.test | RUN | 0.556454 | 1.557929 | 1.664180 | 0.003512 | 0.003471 | 0.003019 |
| test_subscript.test | RUN | 0.549639 | 1.766772 | 1.805747 | 0.003680 | 0.003484 | 0.003658 |
| test_forward_iterator.test | RUN | 0.664131 | 2.028839 | 1.856508 | 0.003472 | 0.003335 | 0.003434 |
| test_tuple.test | RUN | 0.593255 | 1.944071 | 1.930811 | 0.003700 | 0.003613 | 0.003591 |
| test_stream.test | RUN | 0.741005 | 3.363502 | 3.040988 | 0.004502 | 0.004602 | 0.005303 |
| test_deduced.test | RUN | 0.493888 | 1.298783 | 1.339550 | 0.002720 | 0.002968 | 0.003173 |
| test_same_type.test | RUN | 0.542964 | 1.549526 | 1.681206 | 0.004317 | 0.003119 | 0.003056 |
| test_member.test | RUN | 0.678987 | 3.243316 | 2.866770 | 0.005396 | 0.005236 | 0.005697 |
| test_null.test | RUN | 0.509260 | 1.536659 | 1.371986 | 0.003507 | 0.003502 | 0.003514 |
| test_free.test | RUN | 0.620375 | 2.748542 | 2.043506 | 0.004052 | 0.004205 | 0.004437 |
| test_is_empty.test | RUN | 0.464089 | 1.376834 | 1.401327 | 0.003258 | 0.003220 | 0.003370 |
| test_dynamic_any_cast.test | RUN | 0.896332 | 3.915450 | 3.893965 | 0.005480 | 0.005589 | 0.005343 |
| test_limits.test | RUN | 0.859903 | 2.709911 | 2.960705 | 0.003484 | 0.002990 | 0.003358 |
| test_param.test | COMPILE | 0.341264 | 0.795430 | 0.976638 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.340008 | 0.609555 | 0.864997 | — | — | — |
| test_sfinae.test | COMPILE | 0.326511 | 0.604993 | 0.853639 | — | — | — |
| test_interface_order.test | COMPILE | 0.323105 | 0.591075 | 0.723694 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.040988 | 0.058145 | 0.074505 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.308359 | 0.588675 | 0.773669 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.306601 | 0.582365 | 0.823356 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.306483 | 0.565804 | 0.670976 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.305228 | 0.567675 | 0.806098 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.303495 | 0.534763 | 0.796503 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.293348 | 0.574579 | 0.649121 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.302883 | 0.518235 | 0.799779 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.318278 | 0.604025 | 0.713166 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.303466 | 0.583051 | 0.778182 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.301623 | 0.536580 | 0.735763 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.301662 | 0.575012 | 0.785002 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.301467 | 0.600761 | 0.821922 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.302465 | 0.583238 | 0.697839 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.303974 | 0.614710 | 0.838725 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.310002 | 0.627132 | 0.846386 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.303267 | 0.586773 | 0.710102 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.307887 | 0.594747 | 0.831611 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.312130 | 0.611503 | 0.842396 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.316419 | 0.578380 | 0.716828 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.314050 | 0.592388 | 0.829679 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.312448 | 0.583255 | 0.843098 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.314291 | 0.595211 | 0.798173 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.296375 | 0.505478 | 0.824363 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.289170 | 0.519770 | 0.746433 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.051×† | 1.017×, 1.085× | 1.089× |
| clang | 0.978× | 0.983×, 0.972× | 0.953× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.002046s | 0.001978s | 0.001995s | byte equality observed |
| test_add_assign.test | 9 | 0.001995s | 0.001980s | 0.002000s | byte equality observed |
| test_any_cast.test | 8 | 0.002321s | 0.002294s | 0.002285s | byte equality observed |
| test_assign.test | 3 | 0.006365s | 0.005767s | 0.005900s | byte equality observed |
| test_binding.test | 10 | 0.001860s | 0.001851s | 0.001827s | byte equality observed |
| test_binding_of.test | 10 | 0.001710s | 0.001741s | 0.001687s | byte equality observed |
| test_callable.test | 6 | 0.003129s | 0.003108s | 0.003117s | byte equality observed |
| test_construct.test | 5 | 0.004121s | 0.003986s | 0.003980s | byte equality observed |
| test_construct_cref.test | 7 | 0.002807s | 0.002758s | 0.002765s | byte equality observed |
| test_construct_ref.test | 8 | 0.002519s | 0.002504s | 0.002507s | byte equality observed |
| test_deduced.test | 10 | 0.001725s | 0.001827s | 0.001744s | byte equality observed |
| test_dereference.test | 10 | 0.001883s | 0.001888s | 0.001903s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002766s | 0.002951s | 0.002744s | byte equality observed |
| test_equal.test | 8 | 0.002298s | 0.002451s | 0.002246s | byte equality observed |
| test_forward_iterator.test | 8 | 0.001850s | 0.002054s | 0.001824s | byte equality observed |
| test_free.test | 8 | 0.002286s | 0.002469s | 0.002231s | byte equality observed |
| test_increment.test | 7 | 0.001806s | 0.001951s | 0.001764s | byte equality observed |
| test_is_empty.test | 10 | 0.001786s | 0.001925s | 0.001766s | byte equality observed |
| test_less.test | 8 | 0.002524s | 0.002673s | 0.002469s | byte equality observed |
| test_limits.test | 9 | 0.001971s | 0.002107s | 0.001967s | byte equality observed |
| test_member.test | 7 | 0.002894s | 0.003149s | 0.002953s | byte equality observed |
| test_negate.test | 10 | 0.001714s | 0.001844s | 0.001717s | byte equality observed |
| test_nested.test | 10 | 0.001776s | 0.001966s | 0.001765s | byte equality observed |
| test_null.test | 9 | 0.001855s | 0.002010s | 0.001816s | byte equality observed |
| test_reference.test | 9 | 0.001962s | 0.002034s | 0.001975s | byte equality observed |
| test_relaxed.test | 9 | 0.001745s | 0.001846s | 0.001737s | byte equality observed |
| test_same_type.test | 10 | 0.001862s | 0.001994s | 0.001831s | byte equality observed |
| test_stream.test | 7 | 0.002673s | 0.002882s | 0.002649s | byte equality observed |
| test_subscript.test | 9 | 0.001934s | 0.002070s | 0.001921s | byte equality observed |
| test_tuple.test | 9 | 0.001944s | 0.002060s | 0.001976s | byte equality observed |
| test_typeid_of.test | 9 | 0.001953s | 0.002131s | 0.001972s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
