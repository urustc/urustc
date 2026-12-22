# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.437844 | 1.790387 | 1.500393 | 0.002440 | 0.002240 | 0.002452 |
| test_increment.test | RUN | 0.422828 | 1.349975 | 1.295230 | 0.002116 | 0.002455 | 0.002042 |
| test_add.test | RUN | 0.534725 | 2.187267 | 1.964915 | 0.002137 | 0.002140 | 0.002345 |
| test_add_assign.test | RUN | 0.555452 | 2.337460 | 2.024182 | 0.002800 | 0.002274 | 0.002130 |
| test_callable.test | RUN | 0.953493 | 4.069495 | 4.510434 | 0.003472 | 0.003478 | 0.003306 |
| test_reference.test | RUN | 0.428961 | 1.651634 | 1.338200 | 0.002461 | 0.002317 | 0.002198 |
| test_construct.test | RUN | 1.981133 | 19.634650 | 13.609550 | 0.004109 | 0.004121 | 0.003829 |
| test_relaxed.test | RUN | 0.417882 | 1.147894 | 1.215904 | 0.002217 | 0.002115 | 0.001975 |
| test_assign.test | RUN | 5.616689 | 65.027329 | 47.657687 | 0.007011 | 0.004151 | 0.004483 |
| test_construct_ref.test | RUN | 0.517984 | 2.864151 | 1.974462 | 0.002861 | 0.002645 | 0.002782 |
| test_construct_cref.test | RUN | 0.624064 | 2.698345 | 2.563199 | 0.003324 | 0.003056 | 0.002950 |
| test_any_cast.test | RUN | 0.506427 | 2.780118 | 1.941995 | 0.002980 | 0.002765 | 0.002752 |
| test_binding_of.test | RUN | 0.386922 | 1.072482 | 1.134670 | 0.002299 | 0.001973 | 0.002225 |
| test_typeid_of.test | RUN | 0.424517 | 1.502205 | 1.357175 | 0.002278 | 0.002408 | 0.002436 |
| test_nested.test | RUN | 0.477393 | 1.525307 | 1.508411 | 0.002533 | 0.002220 | 0.002165 |
| test_less.test | RUN | 0.613975 | 2.982752 | 2.502974 | 0.003109 | 0.002774 | 0.002901 |
| test_equal.test | RUN | 0.571431 | 2.868167 | 2.074516 | 0.002543 | 0.002913 | 0.002504 |
| test_negate.test | RUN | 0.431732 | 1.127907 | 1.185409 | 0.002349 | 0.002382 | 0.001986 |
| test_dereference.test | RUN | 0.449283 | 1.492347 | 1.408014 | 0.002786 | 0.002273 | 0.002053 |
| test_subscript.test | RUN | 0.464943 | 1.683235 | 1.477299 | 0.002504 | 0.002442 | 0.002089 |
| test_forward_iterator.test | RUN | 0.577728 | 1.892858 | 1.796638 | 0.002738 | 0.002456 | 0.002058 |
| test_tuple.test | RUN | 0.485251 | 1.892970 | 1.552087 | 0.002590 | 0.002379 | 0.002143 |
| test_stream.test | RUN | 0.663058 | 3.114736 | 2.392554 | 0.003231 | 0.002898 | 0.002951 |
| test_deduced.test | RUN | 0.438990 | 1.106683 | 1.172081 | 0.002464 | 0.002212 | 0.001852 |
| test_same_type.test | RUN | 0.461384 | 1.529390 | 1.434349 | 0.002982 | 0.001701 | 0.002100 |
| test_member.test | RUN | 0.613534 | 3.027939 | 2.393256 | 0.003205 | 0.002950 | 0.002956 |
| test_null.test | RUN | 0.422263 | 1.409430 | 1.190022 | 0.002419 | 0.002246 | 0.002172 |
| test_free.test | RUN | 0.547817 | 2.490770 | 1.759422 | 0.003190 | 0.002468 | 0.002535 |
| test_is_empty.test | RUN | 0.391157 | 1.207227 | 1.135234 | 0.002214 | 0.002502 | 0.002230 |
| test_dynamic_any_cast.test | RUN | 0.764619 | 3.624508 | 3.404495 | 0.003256 | 0.002891 | 0.002865 |
| test_limits.test | RUN | 0.698343 | 2.495128 | 2.327720 | 0.002346 | 0.002447 | 0.002372 |
| test_param.test | COMPILE | 0.265584 | 0.684603 | 0.720767 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.251000 | 0.509939 | 0.636774 | — | — | — |
| test_sfinae.test | COMPILE | 0.258200 | 0.527340 | 0.676167 | — | — | — |
| test_interface_order.test | COMPILE | 0.253498 | 0.517234 | 0.661271 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.029282 | 0.048032 | 0.053150 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.241577 | 0.494441 | 0.576758 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.242771 | 0.511936 | 0.600679 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.239074 | 0.492705 | 0.597400 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.242478 | 0.488222 | 0.576562 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.238522 | 0.496081 | 0.610924 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.230474 | 0.479806 | 0.587714 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.238079 | 0.499029 | 0.573514 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.259175 | 0.519702 | 0.637185 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.240150 | 0.489889 | 0.583645 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.238751 | 0.464813 | 0.598528 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.240727 | 0.493221 | 0.595413 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.243975 | 0.499980 | 0.606602 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.244040 | 0.529458 | 0.601565 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.243887 | 0.518285 | 0.625004 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.245117 | 0.510849 | 0.622244 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.243635 | 0.503281 | 0.582292 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.245237 | 0.511471 | 0.619560 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.243307 | 0.516738 | 0.623794 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.243808 | 0.510001 | 0.604899 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.248019 | 0.516971 | 0.623449 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.244356 | 0.509370 | 0.623409 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.244410 | 0.517363 | 0.645183 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.221459 | 0.412680 | 0.432819 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.183341 | 0.420852 | 0.503485 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.975×, 0.976× | 1.004× |
| clang | 0.972× | 0.977×, 0.967× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001435s | 0.001370s | 0.001365s | byte equality observed |
| test_add_assign.test | 10 | 0.001402s | 0.001358s | 0.001395s | byte equality observed |
| test_any_cast.test | 10 | 0.001557s | 0.001510s | 0.001489s | byte equality observed |
| test_assign.test | 5 | 0.004031s | 0.003433s | 0.003917s | byte equality observed |
| test_binding.test | 10 | 0.001318s | 0.001304s | 0.001261s | byte equality observed |
| test_binding_of.test | 10 | 0.001278s | 0.001250s | 0.001252s | byte equality observed |
| test_callable.test | 10 | 0.001817s | 0.001800s | 0.001804s | byte equality observed |
| test_construct.test | 6 | 0.002350s | 0.002302s | 0.002285s | byte equality observed |
| test_construct_cref.test | 10 | 0.001690s | 0.001682s | 0.001660s | byte equality observed |
| test_construct_ref.test | 10 | 0.001569s | 0.001524s | 0.001549s | byte equality observed |
| test_deduced.test | 10 | 0.001278s | 0.001291s | 0.001235s | byte equality observed |
| test_dereference.test | 10 | 0.001326s | 0.001269s | 0.001303s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001670s | 0.001657s | 0.001685s | byte equality observed |
| test_equal.test | 10 | 0.001509s | 0.001504s | 0.001454s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001328s | 0.001326s | 0.001309s | byte equality observed |
| test_free.test | 10 | 0.001468s | 0.001456s | 0.001432s | byte equality observed |
| test_increment.test | 10 | 0.001318s | 0.001316s | 0.001300s | byte equality observed |
| test_is_empty.test | 10 | 0.001310s | 0.001266s | 0.001247s | byte equality observed |
| test_less.test | 10 | 0.001564s | 0.001545s | 0.001546s | byte equality observed |
| test_limits.test | 10 | 0.001394s | 0.001396s | 0.001357s | byte equality observed |
| test_member.test | 10 | 0.001696s | 0.001708s | 0.001662s | byte equality observed |
| test_negate.test | 10 | 0.001286s | 0.001244s | 0.001233s | byte equality observed |
| test_nested.test | 10 | 0.001297s | 0.001290s | 0.001255s | byte equality observed |
| test_null.test | 10 | 0.001303s | 0.001265s | 0.001282s | byte equality observed |
| test_reference.test | 10 | 0.001334s | 0.001307s | 0.001301s | byte equality observed |
| test_relaxed.test | 10 | 0.001285s | 0.001259s | 0.001230s | byte equality observed |
| test_same_type.test | 10 | 0.001332s | 0.001318s | 0.001318s | byte equality observed |
| test_stream.test | 10 | 0.001654s | 0.001593s | 0.001595s | byte equality observed |
| test_subscript.test | 10 | 0.001352s | 0.001362s | 0.001316s | byte equality observed |
| test_tuple.test | 10 | 0.001361s | 0.001298s | 0.001310s | byte equality observed |
| test_typeid_of.test | 10 | 0.001370s | 0.001346s | 0.001341s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
