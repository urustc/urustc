# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.422684 | 1.805676 | 1.505932 | 0.002290 | 0.002189 | 0.002290 |
| test_increment.test | RUN | 0.409680 | 1.340966 | 1.293184 | 0.002305 | 0.002324 | 0.002125 |
| test_add.test | RUN | 0.527506 | 2.171484 | 1.940248 | 0.002359 | 0.002352 | 0.002400 |
| test_add_assign.test | RUN | 0.534105 | 2.340464 | 2.024059 | 0.002300 | 0.002164 | 0.002282 |
| test_callable.test | RUN | 0.904591 | 4.047797 | 4.460701 | 0.003207 | 0.003300 | 0.003144 |
| test_reference.test | RUN | 0.425760 | 1.636237 | 1.353383 | 0.002309 | 0.002344 | 0.002364 |
| test_construct.test | RUN | 1.930289 | 18.742581 | 13.755378 | 0.004055 | 0.004160 | 0.004061 |
| test_relaxed.test | RUN | 0.396318 | 1.158691 | 1.225224 | 0.002134 | 0.002343 | 0.002238 |
| test_assign.test | RUN | 5.177201 | 61.748488 | 47.441975 | 0.007114 | 0.004004 | 0.004513 |
| test_construct_ref.test | RUN | 0.514356 | 2.901180 | 1.984108 | 0.002934 | 0.002667 | 0.002670 |
| test_construct_cref.test | RUN | 0.588120 | 2.605772 | 2.533021 | 0.002829 | 0.002907 | 0.002933 |
| test_any_cast.test | RUN | 0.496523 | 2.741662 | 1.949719 | 0.002686 | 0.002480 | 0.002737 |
| test_binding_of.test | RUN | 0.376050 | 1.024481 | 1.124740 | 0.002075 | 0.002093 | 0.002082 |
| test_typeid_of.test | RUN | 0.414405 | 1.545295 | 1.354391 | 0.002129 | 0.002359 | 0.002435 |
| test_nested.test | RUN | 0.443568 | 1.466491 | 1.502141 | 0.002267 | 0.002205 | 0.002165 |
| test_less.test | RUN | 0.620319 | 2.954846 | 2.511297 | 0.003134 | 0.002761 | 0.002711 |
| test_equal.test | RUN | 0.550795 | 2.814764 | 2.035890 | 0.002402 | 0.002782 | 0.002583 |
| test_negate.test | RUN | 0.386697 | 1.104634 | 1.193380 | 0.002163 | 0.002264 | 0.002119 |
| test_dereference.test | RUN | 0.452194 | 1.470213 | 1.322150 | 0.002416 | 0.002142 | 0.002355 |
| test_subscript.test | RUN | 0.443960 | 1.633331 | 1.507948 | 0.002085 | 0.002409 | 0.002412 |
| test_forward_iterator.test | RUN | 0.521456 | 1.874589 | 1.655223 | 0.002372 | 0.002209 | 0.002294 |
| test_tuple.test | RUN | 0.493877 | 1.870680 | 1.581106 | 0.002327 | 0.002262 | 0.002308 |
| test_stream.test | RUN | 0.628184 | 3.071913 | 2.535322 | 0.002711 | 0.002856 | 0.002917 |
| test_deduced.test | RUN | 0.390551 | 1.089519 | 1.145033 | 0.002039 | 0.002204 | 0.002154 |
| test_same_type.test | RUN | 0.470058 | 1.498139 | 1.481203 | 0.002315 | 0.002281 | 0.002225 |
| test_member.test | RUN | 0.585096 | 3.021936 | 2.281073 | 0.002905 | 0.002990 | 0.003075 |
| test_null.test | RUN | 0.403707 | 1.433670 | 1.261982 | 0.002227 | 0.002532 | 0.002137 |
| test_free.test | RUN | 0.514898 | 2.501460 | 1.816261 | 0.002400 | 0.002237 | 0.002594 |
| test_is_empty.test | RUN | 0.379310 | 1.188421 | 1.181423 | 0.002057 | 0.002192 | 0.002049 |
| test_dynamic_any_cast.test | RUN | 0.723459 | 3.591997 | 3.332260 | 0.003018 | 0.003075 | 0.002931 |
| test_limits.test | RUN | 0.639957 | 2.472259 | 2.365471 | 0.002321 | 0.002402 | 0.002276 |
| test_param.test | COMPILE | 0.260673 | 0.655434 | 0.740626 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.250466 | 0.509633 | 0.636487 | — | — | — |
| test_sfinae.test | COMPILE | 0.245203 | 0.508185 | 0.664441 | — | — | — |
| test_interface_order.test | COMPILE | 0.241754 | 0.506895 | 0.609403 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027285 | 0.044876 | 0.055518 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.235951 | 0.496476 | 0.601737 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.232151 | 0.503806 | 0.614614 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.229146 | 0.487778 | 0.570232 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.233212 | 0.482289 | 0.605163 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.231773 | 0.486603 | 0.611141 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.224944 | 0.484820 | 0.556873 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.229043 | 0.482970 | 0.606569 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.244191 | 0.509258 | 0.650933 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.229633 | 0.476024 | 0.594428 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.229776 | 0.489565 | 0.609399 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.230370 | 0.497321 | 0.613147 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.231503 | 0.497404 | 0.584333 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.232419 | 0.513109 | 0.634716 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.233083 | 0.522391 | 0.636534 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.232373 | 0.520718 | 0.616446 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.231877 | 0.489855 | 0.598835 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.233398 | 0.499233 | 0.627922 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.233751 | 0.505540 | 0.602792 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.233940 | 0.501785 | 0.629372 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.235842 | 0.505517 | 0.634460 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.236892 | 0.498522 | 0.618891 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.191648 | 0.502943 | 0.638292 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.213886 | 0.501330 | 0.571839 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.197918 | 0.486295 | 0.580709 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974× | 0.968×, 0.979× | 0.996× |
| clang | 0.964× | 0.961×, 0.966× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001417s | 0.001364s | 0.001388s | byte equality observed |
| test_add_assign.test | 10 | 0.001398s | 0.001387s | 0.001371s | byte equality observed |
| test_any_cast.test | 10 | 0.001522s | 0.001488s | 0.001463s | byte equality observed |
| test_assign.test | 5 | 0.004076s | 0.003460s | 0.003900s | byte equality observed |
| test_binding.test | 10 | 0.001298s | 0.001300s | 0.001261s | byte equality observed |
| test_binding_of.test | 10 | 0.001257s | 0.001231s | 0.001207s | byte equality observed |
| test_callable.test | 10 | 0.001833s | 0.001798s | 0.001770s | byte equality observed |
| test_construct.test | 8 | 0.002286s | 0.002318s | 0.002262s | byte equality observed |
| test_construct_cref.test | 10 | 0.001704s | 0.001662s | 0.001622s | byte equality observed |
| test_construct_ref.test | 10 | 0.001544s | 0.001556s | 0.001497s | byte equality observed |
| test_deduced.test | 10 | 0.001265s | 0.001271s | 0.001214s | byte equality observed |
| test_dereference.test | 10 | 0.001310s | 0.001331s | 0.001259s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001691s | 0.001673s | 0.001639s | byte equality observed |
| test_equal.test | 10 | 0.001477s | 0.001466s | 0.001423s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001333s | 0.001280s | 0.001257s | byte equality observed |
| test_free.test | 10 | 0.001458s | 0.001450s | 0.001405s | byte equality observed |
| test_increment.test | 10 | 0.001323s | 0.001292s | 0.001281s | byte equality observed |
| test_is_empty.test | 10 | 0.001295s | 0.001287s | 0.001244s | byte equality observed |
| test_less.test | 10 | 0.001560s | 0.001531s | 0.001522s | byte equality observed |
| test_limits.test | 10 | 0.001397s | 0.001407s | 0.001327s | byte equality observed |
| test_member.test | 10 | 0.001722s | 0.001693s | 0.001645s | byte equality observed |
| test_negate.test | 10 | 0.001272s | 0.001259s | 0.001243s | byte equality observed |
| test_nested.test | 10 | 0.001271s | 0.001290s | 0.001237s | byte equality observed |
| test_null.test | 10 | 0.001331s | 0.001309s | 0.001269s | byte equality observed |
| test_reference.test | 10 | 0.001349s | 0.001305s | 0.001289s | byte equality observed |
| test_relaxed.test | 10 | 0.001322s | 0.001258s | 0.001272s | byte equality observed |
| test_same_type.test | 10 | 0.001320s | 0.001294s | 0.001281s | byte equality observed |
| test_stream.test | 10 | 0.001626s | 0.001600s | 0.001558s | byte equality observed |
| test_subscript.test | 10 | 0.001363s | 0.001360s | 0.001315s | byte equality observed |
| test_tuple.test | 10 | 0.001346s | 0.001292s | 0.001285s | byte equality observed |
| test_typeid_of.test | 10 | 0.001367s | 0.001345s | 0.001317s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
