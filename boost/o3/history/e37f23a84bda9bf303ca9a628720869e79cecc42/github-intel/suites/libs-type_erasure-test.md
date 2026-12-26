# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.595762 | 2.489388 | 2.077013 | 0.003219 | 0.003133 | 0.002992 |
| test_increment.test | RUN | 0.572655 | 1.881974 | 1.793189 | 0.003028 | 0.003008 | 0.002995 |
| test_add.test | RUN | 0.747467 | 3.044901 | 2.698832 | 0.003226 | 0.003509 | 0.003138 |
| test_add_assign.test | RUN | 0.752089 | 3.268345 | 2.807264 | 0.003315 | 0.003389 | 0.003230 |
| test_callable.test | RUN | 1.245084 | 5.569256 | 6.189980 | 0.004775 | 0.005039 | 0.004781 |
| test_reference.test | RUN | 0.604054 | 2.260264 | 1.891675 | 0.003087 | 0.003264 | 0.003211 |
| test_construct.test | RUN | 2.558033 | 26.848822 | 19.018181 | 0.006295 | 0.006286 | 0.006068 |
| test_relaxed.test | RUN | 0.554704 | 1.615071 | 1.685111 | 0.003026 | 0.002954 | 0.003049 |
| test_assign.test | RUN | 6.967833 | 87.056769 | 69.999675 | 0.009116 | 0.005826 | 0.006518 |
| test_construct_ref.test | RUN | 0.744097 | 3.913515 | 2.748684 | 0.003720 | 0.003974 | 0.003883 |
| test_construct_cref.test | RUN | 0.840806 | 3.758004 | 3.601688 | 0.004313 | 0.004548 | 0.004436 |
| test_any_cast.test | RUN | 0.695482 | 3.831355 | 2.676605 | 0.003797 | 0.003942 | 0.003772 |
| test_binding_of.test | RUN | 0.542501 | 1.502455 | 1.596620 | 0.002823 | 0.002926 | 0.002875 |
| test_typeid_of.test | RUN | 0.585424 | 2.076840 | 1.845728 | 0.003226 | 0.003182 | 0.003243 |
| test_nested.test | RUN | 0.654440 | 2.088589 | 2.120657 | 0.003084 | 0.003023 | 0.002943 |
| test_less.test | RUN | 0.812465 | 4.062486 | 3.440183 | 0.004123 | 0.004026 | 0.003831 |
| test_equal.test | RUN | 0.786644 | 3.955574 | 2.923062 | 0.003557 | 0.003552 | 0.003850 |
| test_negate.test | RUN | 0.540479 | 1.580393 | 1.632302 | 0.003055 | 0.002444 | 0.002940 |
| test_dereference.test | RUN | 0.612327 | 2.039371 | 1.975582 | 0.003258 | 0.003284 | 0.003067 |
| test_subscript.test | RUN | 0.629225 | 2.289549 | 1.910534 | 0.003345 | 0.003206 | 0.003007 |
| test_forward_iterator.test | RUN | 0.743096 | 2.545237 | 2.546078 | 0.003183 | 0.002918 | 0.003027 |
| test_tuple.test | RUN | 0.648879 | 2.592945 | 2.111134 | 0.003234 | 0.003248 | 0.003223 |
| test_stream.test | RUN | 0.866546 | 4.181639 | 3.486726 | 0.004416 | 0.004067 | 0.004074 |
| test_deduced.test | RUN | 0.540312 | 1.476975 | 1.553530 | 0.002850 | 0.003059 | 0.002880 |
| test_same_type.test | RUN | 0.606048 | 2.050013 | 2.046697 | 0.003036 | 0.003055 | 0.002781 |
| test_member.test | RUN | 0.838840 | 4.157119 | 3.084413 | 0.004510 | 0.004417 | 0.004215 |
| test_null.test | RUN | 0.554791 | 1.986860 | 1.766113 | 0.003013 | 0.002998 | 0.002870 |
| test_free.test | RUN | 0.693875 | 3.471426 | 2.532527 | 0.003752 | 0.003738 | 0.003672 |
| test_is_empty.test | RUN | 0.539358 | 1.696778 | 1.642162 | 0.003008 | 0.002959 | 0.002977 |
| test_dynamic_any_cast.test | RUN | 0.995550 | 4.895274 | 4.577125 | 0.004243 | 0.004151 | 0.003901 |
| test_limits.test | RUN | 0.917853 | 3.397609 | 3.303570 | 0.003393 | 0.003354 | 0.003225 |
| test_param.test | COMPILE | 0.354137 | 0.962527 | 1.053133 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.346400 | 0.711646 | 0.936199 | — | — | — |
| test_sfinae.test | COMPILE | 0.353451 | 0.750999 | 0.938059 | — | — | — |
| test_interface_order.test | COMPILE | 0.346029 | 0.732431 | 0.918214 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.040659 | 0.066230 | 0.073931 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.338615 | 0.698119 | 0.865271 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.339723 | 0.703108 | 0.859540 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.335133 | 0.697514 | 0.859498 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.332555 | 0.697797 | 0.783735 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.334891 | 0.675965 | 0.864887 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.326068 | 0.688225 | 0.854098 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.332938 | 0.702745 | 0.784898 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.346336 | 0.711744 | 0.912104 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.330395 | 0.694303 | 0.847048 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.332604 | 0.691151 | 0.775354 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.333441 | 0.685223 | 0.846766 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.329827 | 0.713567 | 0.866488 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.336998 | 0.743871 | 0.806377 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.337806 | 0.737752 | 0.891652 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.339179 | 0.743195 | 0.892763 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.330059 | 0.711356 | 0.769515 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.335860 | 0.694933 | 0.892591 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.335177 | 0.490423 | 0.900061 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.338309 | 0.718271 | 0.847721 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.336111 | 0.698478 | 0.902730 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.342060 | 0.723601 | 0.903654 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.341598 | 0.700200 | 0.809083 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.301550 | 0.719212 | 0.899698 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.269673 | 0.692725 | 0.849336 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.927×† | 0.888×, 0.967× | 0.996× |
| clang | 0.975× | 0.987×, 0.963× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.002309s | 0.002263s | 0.002252s | byte equality observed |
| test_add_assign.test | 10 | 0.002340s | 0.002256s | 0.002222s | byte equality observed |
| test_any_cast.test | 9 | 0.002647s | 0.002484s | 0.002522s | byte equality observed |
| test_assign.test | 4 | 0.007400s | 0.005992s | 0.007095s | byte equality observed |
| test_binding.test | 10 | 0.002214s | 0.002108s | 0.002135s | byte equality observed |
| test_binding_of.test | 10 | 0.002128s | 0.002027s | 0.002010s | byte equality observed |
| test_callable.test | 8 | 0.003201s | 0.003062s | 0.003062s | byte equality observed |
| test_construct.test | 6 | 0.003996s | 0.004078s | 0.003950s | byte equality observed |
| test_construct_cref.test | 8 | 0.002915s | 0.002861s | 0.002783s | byte equality observed |
| test_construct_ref.test | 9 | 0.002658s | 0.002589s | 0.002519s | byte equality observed |
| test_deduced.test | 10 | 0.002091s | 0.002076s | 0.002012s | byte equality observed |
| test_dereference.test | 10 | 0.002198s | 0.002117s | 0.002126s | byte equality observed |
| test_dynamic_any_cast.test | 8 | 0.002880s | 0.002865s | 0.002886s | byte equality observed |
| test_equal.test | 9 | 0.002490s | 0.002457s | 0.002410s | byte equality observed |
| test_forward_iterator.test | 10 | 0.002190s | 0.002103s | 0.002141s | byte equality observed |
| test_free.test | 8 | 0.002495s | 0.002416s | 0.002446s | byte equality observed |
| test_increment.test | 10 | 0.002136s | 0.002067s | 0.002065s | byte equality observed |
| test_is_empty.test | 9 | 0.002135s | 0.002084s | 0.002069s | byte equality observed |
| test_less.test | 8 | 0.002661s | 0.002557s | 0.002599s | byte equality observed |
| test_limits.test | 10 | 0.002283s | 0.002247s | 0.002226s | byte equality observed |
| test_member.test | 7 | 0.002936s | 0.002894s | 0.002884s | byte equality observed |
| test_negate.test | 10 | 0.002068s | 0.002056s | 0.002033s | byte equality observed |
| test_nested.test | 10 | 0.002150s | 0.002045s | 0.002052s | byte equality observed |
| test_null.test | 9 | 0.002180s | 0.002112s | 0.002085s | byte equality observed |
| test_reference.test | 9 | 0.002250s | 0.002188s | 0.002190s | byte equality observed |
| test_relaxed.test | 10 | 0.002125s | 0.002064s | 0.002022s | byte equality observed |
| test_same_type.test | 10 | 0.002184s | 0.002159s | 0.002133s | byte equality observed |
| test_stream.test | 8 | 0.002782s | 0.002675s | 0.002702s | byte equality observed |
| test_subscript.test | 10 | 0.002249s | 0.002175s | 0.002162s | byte equality observed |
| test_tuple.test | 10 | 0.002247s | 0.002201s | 0.002173s | byte equality observed |
| test_typeid_of.test | 4 | 0.002249s | 0.002155s | 0.002188s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
