# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.624832 | 2.616112 | 2.275576 | 0.003171 | 0.002995 | 0.002961 |
| test_increment.test | RUN | 0.620478 | 1.993154 | 1.970621 | 0.002860 | 0.003018 | 0.002870 |
| test_add.test | RUN | 0.771486 | 3.161728 | 2.947653 | 0.003077 | 0.003290 | 0.003077 |
| test_add_assign.test | RUN | 0.797143 | 3.422885 | 3.067461 | 0.003434 | 0.003335 | 0.003168 |
| test_callable.test | RUN | 1.327705 | 5.802766 | 6.667685 | 0.004896 | 0.005091 | 0.004768 |
| test_reference.test | RUN | 0.611323 | 2.368607 | 2.093657 | 0.002900 | 0.003194 | 0.003141 |
| test_construct.test | RUN | 2.612111 | 27.746125 | 19.335663 | 0.006118 | 0.005826 | 0.005676 |
| test_relaxed.test | RUN | 0.576109 | 1.712513 | 1.842843 | 0.002978 | 0.002948 | 0.002810 |
| test_assign.test | RUN | 7.087463 | 88.255796 | 68.843531 | 0.010333 | 0.005563 | 0.006475 |
| test_construct_ref.test | RUN | 0.750424 | 4.167928 | 2.948844 | 0.003807 | 0.004021 | 0.003829 |
| test_construct_cref.test | RUN | 0.847592 | 3.913219 | 3.859455 | 0.004445 | 0.004409 | 0.004423 |
| test_any_cast.test | RUN | 0.709478 | 4.045433 | 2.954089 | 0.003630 | 0.003790 | 0.003774 |
| test_binding_of.test | RUN | 0.569713 | 1.569334 | 1.751972 | 0.002610 | 0.002851 | 0.002837 |
| test_typeid_of.test | RUN | 0.616296 | 2.137410 | 2.014972 | 0.003228 | 0.003091 | 0.003058 |
| test_nested.test | RUN | 0.658487 | 2.217433 | 2.278913 | 0.002772 | 0.002992 | 0.003019 |
| test_less.test | RUN | 0.851810 | 4.221147 | 3.783339 | 0.003986 | 0.003641 | 0.004039 |
| test_equal.test | RUN | 0.787025 | 4.113409 | 3.150349 | 0.003496 | 0.003757 | 0.003651 |
| test_negate.test | RUN | 0.565236 | 1.610026 | 1.840907 | 0.002943 | 0.002796 | 0.002860 |
| test_dereference.test | RUN | 0.644009 | 2.034137 | 2.184766 | 0.003082 | 0.002915 | 0.003088 |
| test_subscript.test | RUN | 0.657856 | 2.335516 | 2.327105 | 0.003144 | 0.003031 | 0.003111 |
| test_forward_iterator.test | RUN | 0.782104 | 2.684390 | 2.791208 | 0.003165 | 0.002956 | 0.003026 |
| test_tuple.test | RUN | 0.678123 | 2.663390 | 2.252740 | 0.003146 | 0.003188 | 0.003178 |
| test_stream.test | RUN | 0.892334 | 4.286650 | 3.615298 | 0.004159 | 0.004114 | 0.003917 |
| test_deduced.test | RUN | 0.586151 | 1.585289 | 1.803983 | 0.003124 | 0.002782 | 0.002814 |
| test_same_type.test | RUN | 0.643931 | 2.128501 | 2.220444 | 0.003087 | 0.003045 | 0.003018 |
| test_member.test | RUN | 0.850688 | 4.287245 | 3.218038 | 0.004833 | 0.004151 | 0.003844 |
| test_null.test | RUN | 0.600444 | 2.084787 | 1.918502 | 0.003339 | 0.003224 | 0.003102 |
| test_free.test | RUN | 0.706187 | 3.599364 | 2.732394 | 0.004475 | 0.003716 | 0.003648 |
| test_is_empty.test | RUN | 0.572662 | 1.803332 | 1.800003 | 0.003042 | 0.002997 | 0.002794 |
| test_dynamic_any_cast.test | RUN | 1.057259 | 5.031979 | 4.819771 | 0.004000 | 0.004058 | 0.003737 |
| test_limits.test | RUN | 0.954163 | 3.528842 | 3.586588 | 0.002980 | 0.002843 | 0.003159 |
| test_param.test | COMPILE | 0.387772 | 1.020385 | 1.167972 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.368583 | 0.781742 | 1.009645 | — | — | — |
| test_sfinae.test | COMPILE | 0.380099 | 0.793512 | 1.059589 | — | — | — |
| test_interface_order.test | COMPILE | 0.374241 | 0.772499 | 1.024888 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.043495 | 0.072357 | 0.081343 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.355921 | 0.753114 | 0.963025 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.363081 | 0.747459 | 0.861001 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.357041 | 0.762466 | 0.958931 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.349605 | 0.746521 | 0.961342 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.353695 | 0.687274 | 0.850811 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.348180 | 0.747134 | 0.928129 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.358549 | 0.715459 | 0.958134 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.371692 | 0.777658 | 0.896674 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.356376 | 0.704886 | 0.931989 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.356165 | 0.744901 | 0.956494 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.352768 | 0.746658 | 0.842527 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.359755 | 0.765605 | 0.956479 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.353928 | 0.794448 | 0.941158 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.369542 | 0.789591 | 0.998138 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.359865 | 0.772162 | 1.005239 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.366408 | 0.758074 | 0.844242 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.357134 | 0.771963 | 0.999405 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.362532 | 0.728393 | 0.986357 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.362685 | 0.773122 | 0.915074 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.359544 | 0.767860 | 0.999968 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.358465 | 0.743450 | 0.902494 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.362663 | 0.759810 | 0.988306 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.290901 | 0.744404 | 0.829337 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.335732 | 0.522956 | 0.692581 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.997×, 0.954× | 0.999× |
| clang | 0.961× | 0.967×, 0.955× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001784s | 0.001797s | 0.001753s | byte equality observed |
| test_add_assign.test | 10 | 0.001829s | 0.001767s | 0.001657s | byte equality observed |
| test_any_cast.test | 9 | 0.001974s | 0.001938s | 0.001874s | byte equality observed |
| test_assign.test | 3 | 0.005541s | 0.004764s | 0.005194s | byte equality observed |
| test_binding.test | 10 | 0.001696s | 0.001616s | 0.001605s | byte equality observed |
| test_binding_of.test | 10 | 0.001631s | 0.001539s | 0.001493s | byte equality observed |
| test_callable.test | 8 | 0.002346s | 0.002472s | 0.002349s | byte equality observed |
| test_construct.test | 6 | 0.003127s | 0.003200s | 0.002986s | byte equality observed |
| test_construct_cref.test | 8 | 0.002277s | 0.002238s | 0.002170s | byte equality observed |
| test_construct_ref.test | 9 | 0.002090s | 0.002048s | 0.002044s | byte equality observed |
| test_deduced.test | 9 | 0.001599s | 0.001573s | 0.001539s | byte equality observed |
| test_dereference.test | 10 | 0.001678s | 0.001690s | 0.001608s | byte equality observed |
| test_dynamic_any_cast.test | 9 | 0.002189s | 0.002241s | 0.002163s | byte equality observed |
| test_equal.test | 9 | 0.001977s | 0.001864s | 0.001868s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001687s | 0.001650s | 0.001680s | byte equality observed |
| test_free.test | 7 | 0.001923s | 0.001870s | 0.001821s | byte equality observed |
| test_increment.test | 10 | 0.001653s | 0.001588s | 0.001598s | byte equality observed |
| test_is_empty.test | 10 | 0.001626s | 0.001654s | 0.001583s | byte equality observed |
| test_less.test | 10 | 0.002039s | 0.001982s | 0.001959s | byte equality observed |
| test_limits.test | 10 | 0.001761s | 0.001744s | 0.001705s | byte equality observed |
| test_member.test | 9 | 0.002315s | 0.002225s | 0.002163s | byte equality observed |
| test_negate.test | 10 | 0.001583s | 0.001572s | 0.001554s | byte equality observed |
| test_nested.test | 10 | 0.001690s | 0.001696s | 0.001601s | byte equality observed |
| test_null.test | 10 | 0.001723s | 0.001614s | 0.001639s | byte equality observed |
| test_reference.test | 10 | 0.001734s | 0.001742s | 0.001650s | byte equality observed |
| test_relaxed.test | 10 | 0.001633s | 0.001564s | 0.001577s | byte equality observed |
| test_same_type.test | 9 | 0.001694s | 0.001649s | 0.001686s | byte equality observed |
| test_stream.test | 9 | 0.002126s | 0.002151s | 0.002168s | byte equality observed |
| test_subscript.test | 9 | 0.001807s | 0.001744s | 0.001629s | byte equality observed |
| test_tuple.test | 10 | 0.001686s | 0.001713s | 0.001642s | byte equality observed |
| test_typeid_of.test | 10 | 0.001738s | 0.001700s | 0.001675s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
