# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.548607 | 2.005013 | 1.850698 | 0.003526 | 0.003300 | 0.003236 |
| test_increment.test | RUN | 0.528301 | 1.514457 | 1.615301 | 0.003380 | 0.003245 | 0.003258 |
| test_add.test | RUN | 0.667889 | 2.411426 | 2.333115 | 0.003726 | 0.003836 | 0.003454 |
| test_add_assign.test | RUN | 0.728022 | 2.562688 | 2.455532 | 0.003869 | 0.003785 | 0.003845 |
| test_callable.test | RUN | 1.096417 | 4.474057 | 5.286493 | 0.006670 | 0.006274 | 0.006391 |
| test_reference.test | RUN | 0.542519 | 1.794506 | 1.657380 | 0.003332 | 0.003674 | 0.003589 |
| test_construct.test | RUN | 2.258555 | 22.080882 | 15.349945 | 0.008186 | 0.008409 | 0.006973 |
| test_relaxed.test | RUN | 0.526582 | 1.277391 | 1.509581 | 0.003269 | 0.003061 | 0.003162 |
| test_assign.test | RUN | 5.634825 | 69.563613 | 51.699599 | 0.011745 | 0.007361 | 0.007695 |
| test_construct_ref.test | RUN | 0.649416 | 3.201685 | 2.409550 | 0.004825 | 0.004282 | 0.004853 |
| test_construct_cref.test | RUN | 0.724791 | 2.869163 | 3.073405 | 0.005540 | 0.005771 | 0.005636 |
| test_any_cast.test | RUN | 0.629292 | 3.000097 | 2.293282 | 0.004581 | 0.003912 | 0.004419 |
| test_binding_of.test | RUN | 0.489348 | 1.132877 | 1.403610 | 0.003244 | 0.003088 | 0.003085 |
| test_typeid_of.test | RUN | 0.543748 | 1.722401 | 1.591815 | 0.003597 | 0.003543 | 0.003623 |
| test_nested.test | RUN | 0.566825 | 1.611659 | 1.832109 | 0.003236 | 0.003473 | 0.003187 |
| test_less.test | RUN | 0.745023 | 3.242088 | 2.956160 | 0.004988 | 0.004866 | 0.004908 |
| test_equal.test | RUN | 0.694643 | 3.063833 | 2.495715 | 0.004031 | 0.004389 | 0.004219 |
| test_negate.test | RUN | 0.497974 | 1.229870 | 1.516879 | 0.003258 | 0.003097 | 0.002942 |
| test_dereference.test | RUN | 0.556008 | 1.678380 | 1.693961 | 0.003429 | 0.003454 | 0.003501 |
| test_subscript.test | RUN | 0.574133 | 1.909943 | 1.579887 | 0.003616 | 0.003586 | 0.003680 |
| test_forward_iterator.test | RUN | 0.661827 | 2.064481 | 2.184509 | 0.003532 | 0.003289 | 0.003487 |
| test_tuple.test | RUN | 0.602377 | 2.029231 | 1.698709 | 0.003658 | 0.003778 | 0.003233 |
| test_stream.test | RUN | 0.771585 | 3.338037 | 2.891063 | 0.004701 | 0.005037 | 0.004538 |
| test_deduced.test | RUN | 0.519383 | 1.177543 | 1.476267 | 0.003130 | 0.003101 | 0.003195 |
| test_same_type.test | RUN | 0.560611 | 1.706123 | 1.783269 | 0.003244 | 0.003504 | 0.003506 |
| test_member.test | RUN | 0.719399 | 3.232636 | 2.515223 | 0.005624 | 0.005653 | 0.005357 |
| test_null.test | RUN | 0.509796 | 1.600156 | 1.523278 | 0.003456 | 0.003499 | 0.003415 |
| test_free.test | RUN | 0.614940 | 2.758579 | 2.195462 | 0.004290 | 0.004053 | 0.003993 |
| test_is_empty.test | RUN | 0.486180 | 1.401619 | 1.496303 | 0.003221 | 0.003220 | 0.003227 |
| test_dynamic_any_cast.test | RUN | 0.893456 | 3.845491 | 3.932908 | 0.005258 | 0.005275 | 0.004318 |
| test_limits.test | RUN | 0.864060 | 2.772263 | 2.740288 | 0.003293 | 0.003310 | 0.003728 |
| test_param.test | COMPILE | 0.343921 | 0.792316 | 0.960530 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.330765 | 0.594787 | 0.844417 | — | — | — |
| test_sfinae.test | COMPILE | 0.339506 | 0.628557 | 0.820486 | — | — | — |
| test_interface_order.test | COMPILE | 0.325154 | 0.592505 | 0.833819 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.040366 | 0.060605 | 0.072760 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.315180 | 0.576706 | 0.776305 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.310376 | 0.601437 | 0.688115 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.305291 | 0.582180 | 0.790217 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.308419 | 0.596409 | 0.714746 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.308178 | 0.553767 | 0.799395 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.304497 | 0.564679 | 0.769950 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.305725 | 0.594480 | 0.686194 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.328092 | 0.536774 | 0.819699 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.306312 | 0.573949 | 0.775602 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.307083 | 0.535142 | 0.717003 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.306083 | 0.585029 | 0.772945 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.305196 | 0.596295 | 0.794185 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.311142 | 0.571279 | 0.706030 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.309009 | 0.625686 | 0.820024 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.312326 | 0.616094 | 0.824021 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.305851 | 0.557710 | 0.731582 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.307950 | 0.561107 | 0.808256 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.308435 | 0.575900 | 0.817079 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.317116 | 0.603953 | 0.696109 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.312685 | 0.597688 | 0.815781 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.321191 | 0.584874 | 0.819269 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.311712 | 0.596993 | 0.702513 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.301232 | 0.577997 | 0.812682 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.305696 | 0.419488 | 0.747573 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981×† | 0.900×, 1.062× | 0.929× |
| clang | 1.005×† | 0.971×, 1.039× | 1.076× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.002043s | 0.002005s | 0.002011s | byte equality observed |
| test_add_assign.test | 9 | 0.001982s | 0.001963s | 0.001949s | byte equality observed |
| test_any_cast.test | 8 | 0.002289s | 0.002261s | 0.002313s | byte equality observed |
| test_assign.test | 4 | 0.006301s | 0.005486s | 0.005807s | byte equality observed |
| test_binding.test | 10 | 0.001834s | 0.001860s | 0.001849s | byte equality observed |
| test_binding_of.test | 9 | 0.001726s | 0.001746s | 0.001683s | byte equality observed |
| test_callable.test | 6 | 0.003173s | 0.003113s | 0.003101s | byte equality observed |
| test_construct.test | 5 | 0.004041s | 0.003993s | 0.003958s | byte equality observed |
| test_construct_cref.test | 7 | 0.002769s | 0.002812s | 0.002763s | byte equality observed |
| test_construct_ref.test | 8 | 0.002504s | 0.002481s | 0.002432s | byte equality observed |
| test_deduced.test | 10 | 0.001719s | 0.001690s | 0.001699s | byte equality observed |
| test_dereference.test | 10 | 0.001835s | 0.001848s | 0.001865s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002763s | 0.002742s | 0.002687s | byte equality observed |
| test_equal.test | 8 | 0.002260s | 0.002235s | 0.002237s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001875s | 0.001844s | 0.001814s | byte equality observed |
| test_free.test | 8 | 0.002299s | 0.002260s | 0.002229s | byte equality observed |
| test_increment.test | 10 | 0.001787s | 0.001766s | 0.001719s | byte equality observed |
| test_is_empty.test | 10 | 0.001782s | 0.001821s | 0.001725s | byte equality observed |
| test_less.test | 7 | 0.002521s | 0.002543s | 0.002471s | byte equality observed |
| test_limits.test | 9 | 0.001949s | 0.001933s | 0.001910s | byte equality observed |
| test_member.test | 7 | 0.002903s | 0.002884s | 0.002855s | byte equality observed |
| test_negate.test | 10 | 0.001707s | 0.001728s | 0.001703s | byte equality observed |
| test_nested.test | 9 | 0.001768s | 0.001746s | 0.001780s | byte equality observed |
| test_null.test | 10 | 0.001841s | 0.001903s | 0.001808s | byte equality observed |
| test_reference.test | 9 | 0.001899s | 0.001912s | 0.001878s | byte equality observed |
| test_relaxed.test | 10 | 0.001771s | 0.001723s | 0.001748s | byte equality observed |
| test_same_type.test | 10 | 0.001864s | 0.001860s | 0.001852s | byte equality observed |
| test_stream.test | 7 | 0.002642s | 0.002616s | 0.002607s | byte equality observed |
| test_subscript.test | 9 | 0.001947s | 0.001919s | 0.001937s | byte equality observed |
| test_tuple.test | 9 | 0.001918s | 0.001935s | 0.001921s | byte equality observed |
| test_typeid_of.test | 9 | 0.001984s | 0.001937s | 0.001898s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
