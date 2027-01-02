# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.404097 | 1.831623 | 1.324974 | 0.003262 | 0.003401 | 0.003116 |
| test_increment.test | RUN | 0.416732 | 1.368972 | 1.133188 | 0.002703 | 0.003278 | 0.003056 |
| test_add.test | RUN | 0.507274 | 2.173182 | 1.733537 | 0.003125 | 0.003547 | 0.003270 |
| test_add_assign.test | RUN | 0.514748 | 2.315580 | 1.796038 | 0.003237 | 0.003673 | 0.003400 |
| test_callable.test | RUN | 0.882114 | 3.949621 | 4.068622 | 0.005581 | 0.005406 | 0.005468 |
| test_reference.test | RUN | 0.406837 | 1.583962 | 1.236726 | 0.003156 | 0.003222 | 0.002951 |
| test_construct.test | RUN | 1.591598 | 19.872273 | 12.441641 | 0.006991 | 0.006577 | 0.006742 |
| test_relaxed.test | RUN | 0.390734 | 1.062615 | 1.077464 | 0.003137 | 0.002815 | 0.002930 |
| test_assign.test | RUN | 4.149836 | 57.020861 | 42.350208 | 0.009673 | 0.006713 | 0.006830 |
| test_construct_ref.test | RUN | 0.495052 | 2.430708 | 1.808088 | 0.004370 | 0.004077 | 0.003971 |
| test_construct_cref.test | RUN | 0.561623 | 2.285832 | 2.213063 | 0.004780 | 0.004938 | 0.005042 |
| test_any_cast.test | RUN | 0.481062 | 2.342490 | 1.789230 | 0.003664 | 0.003909 | 0.004050 |
| test_binding_of.test | RUN | 0.383085 | 0.949879 | 1.065444 | 0.002429 | 0.002868 | 0.003003 |
| test_typeid_of.test | RUN | 0.415200 | 1.297769 | 1.209023 | 0.003298 | 0.003078 | 0.003189 |
| test_nested.test | RUN | 0.447273 | 1.275524 | 1.356250 | 0.003164 | 0.002880 | 0.002676 |
| test_less.test | RUN | 0.558373 | 2.526051 | 2.253918 | 0.004515 | 0.004325 | 0.004355 |
| test_equal.test | RUN | 0.523853 | 2.369946 | 1.861915 | 0.004240 | 0.005287 | 0.003970 |
| test_negate.test | RUN | 0.398426 | 1.084610 | 1.136056 | 0.002990 | 0.002714 | 0.002945 |
| test_dereference.test | RUN | 0.429649 | 1.200101 | 1.163486 | 0.003179 | 0.003048 | 0.002998 |
| test_subscript.test | RUN | 0.452506 | 1.412391 | 1.372016 | 0.003327 | 0.005008 | 0.003352 |
| test_forward_iterator.test | RUN | 0.543468 | 1.888038 | 1.508167 | 0.003180 | 0.003247 | 0.003221 |
| test_tuple.test | RUN | 0.467055 | 2.017037 | 1.409948 | 0.003160 | 0.003301 | 0.003278 |
| test_stream.test | RUN | 0.604840 | 2.767683 | 2.134703 | 0.004351 | 0.004502 | 0.004328 |
| test_deduced.test | RUN | 0.384476 | 0.997109 | 1.081799 | 0.002868 | 0.002800 | 0.002915 |
| test_same_type.test | RUN | 0.449689 | 1.337325 | 1.281354 | 0.002966 | 0.003081 | 0.003072 |
| test_member.test | RUN | 0.566535 | 2.576366 | 2.199156 | 0.004555 | 0.004705 | 0.004698 |
| test_null.test | RUN | 0.383679 | 1.171536 | 1.000412 | 0.003237 | 0.003190 | 0.003087 |
| test_free.test | RUN | 0.472749 | 2.069037 | 1.629303 | 0.003473 | 0.003949 | 0.003752 |
| test_is_empty.test | RUN | 0.389240 | 1.035317 | 0.943185 | 0.002881 | 0.002937 | 0.002752 |
| test_dynamic_any_cast.test | RUN | 0.711632 | 3.190417 | 3.040784 | 0.004697 | 0.004492 | 0.004461 |
| test_limits.test | RUN | 0.639517 | 2.155273 | 1.910213 | 0.002965 | 0.002792 | 0.003253 |
| test_param.test | COMPILE | 0.246793 | 0.580032 | 0.667098 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.251682 | 0.444221 | 0.571383 | — | — | — |
| test_sfinae.test | COMPILE | 0.251122 | 0.458755 | 0.618384 | — | — | — |
| test_interface_order.test | COMPILE | 0.254588 | 0.460600 | 0.565862 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.032774 | 0.046327 | 0.051545 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.237348 | 0.455308 | 0.512757 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.236601 | 0.443843 | 0.518862 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.234437 | 0.437698 | 0.531335 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.233227 | 0.439337 | 0.474900 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.233921 | 0.448891 | 0.518884 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.221350 | 0.435937 | 0.451723 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.231715 | 0.452817 | 0.518703 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.244292 | 0.461418 | 0.551843 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.240067 | 0.428699 | 0.461990 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.237980 | 0.438095 | 0.536926 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.238643 | 0.428995 | 0.474740 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.243337 | 0.443387 | 0.532816 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.241632 | 0.464414 | 0.544994 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.247635 | 0.446881 | 0.524695 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.244785 | 0.456248 | 0.545834 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.236415 | 0.440726 | 0.518706 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.238433 | 0.411831 | 0.500815 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.238942 | 0.429688 | 0.536291 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.234607 | 0.452611 | 0.543044 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.234646 | 0.457951 | 0.511652 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.241600 | 0.445655 | 0.554926 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.239652 | 0.492427 | 0.552829 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.194837 | 0.491300 | 0.508417 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.182749 | 0.319165 | 0.358996 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.023×† | 1.055×, 0.991× | 0.948× |
| clang | 1.006×† | 0.957×, 1.056× | 1.030× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001815s | 0.001817s | 0.001902s | byte equality observed |
| test_add_assign.test | 10 | 0.001818s | 0.001783s | 0.001918s | byte equality observed |
| test_any_cast.test | 9 | 0.002074s | 0.002044s | 0.002248s | byte equality observed |
| test_assign.test | 4 | 0.005342s | 0.004855s | 0.005576s | byte equality observed |
| test_binding.test | 10 | 0.001694s | 0.001664s | 0.001767s | byte equality observed |
| test_binding_of.test | 10 | 0.001613s | 0.001551s | 0.001652s | byte equality observed |
| test_callable.test | 7 | 0.002897s | 0.002751s | 0.002962s | byte equality observed |
| test_construct.test | 6 | 0.003749s | 0.003627s | 0.003964s | byte equality observed |
| test_construct_cref.test | 8 | 0.002610s | 0.002442s | 0.002631s | byte equality observed |
| test_construct_ref.test | 9 | 0.002295s | 0.002206s | 0.002373s | byte equality observed |
| test_deduced.test | 10 | 0.001591s | 0.001528s | 0.001651s | byte equality observed |
| test_dereference.test | 10 | 0.001719s | 0.001597s | 0.001764s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002494s | 0.002439s | 0.002647s | byte equality observed |
| test_equal.test | 9 | 0.002096s | 0.001986s | 0.002162s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001722s | 0.001659s | 0.001756s | byte equality observed |
| test_free.test | 9 | 0.002036s | 0.002022s | 0.002135s | byte equality observed |
| test_increment.test | 9 | 0.001619s | 0.001647s | 0.001660s | byte equality observed |
| test_is_empty.test | 10 | 0.001654s | 0.001588s | 0.001678s | byte equality observed |
| test_less.test | 8 | 0.002250s | 0.002245s | 0.002353s | byte equality observed |
| test_limits.test | 9 | 0.001809s | 0.001825s | 0.001880s | byte equality observed |
| test_member.test | 7 | 0.002567s | 0.002652s | 0.002685s | byte equality observed |
| test_negate.test | 10 | 0.001549s | 0.001583s | 0.001694s | byte equality observed |
| test_nested.test | 10 | 0.001651s | 0.001650s | 0.001782s | byte equality observed |
| test_null.test | 10 | 0.001658s | 0.001687s | 0.001823s | byte equality observed |
| test_reference.test | 10 | 0.001754s | 0.001781s | 0.001821s | byte equality observed |
| test_relaxed.test | 10 | 0.001615s | 0.001595s | 0.001718s | byte equality observed |
| test_same_type.test | 10 | 0.001685s | 0.001679s | 0.001787s | byte equality observed |
| test_stream.test | 8 | 0.002398s | 0.002393s | 0.002507s | byte equality observed |
| test_subscript.test | 10 | 0.001789s | 0.001758s | 0.001847s | byte equality observed |
| test_tuple.test | 10 | 0.001821s | 0.001769s | 0.001853s | byte equality observed |
| test_typeid_of.test | 10 | 0.001792s | 0.001774s | 0.001897s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
