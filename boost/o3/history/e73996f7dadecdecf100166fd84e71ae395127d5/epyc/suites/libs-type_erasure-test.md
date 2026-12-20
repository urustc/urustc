# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.525123 | 2.045388 | 1.902521 | 0.004253 | 0.003644 | 0.003404 |
| test_increment.test | RUN | 0.509056 | 1.535428 | 1.612900 | 0.003330 | 0.003437 | 0.003179 |
| test_add.test | RUN | 0.641361 | 2.412240 | 2.442829 | 0.003340 | 0.003968 | 0.003402 |
| test_add_assign.test | RUN | 0.705927 | 2.629122 | 2.544016 | 0.003941 | 0.004884 | 0.003758 |
| test_callable.test | RUN | 1.066242 | 4.527428 | 5.533956 | 0.006326 | 0.006581 | 0.006542 |
| test_reference.test | RUN | 0.530700 | 1.875553 | 1.721064 | 0.003658 | 0.003639 | 0.003740 |
| test_construct.test | RUN | 2.265750 | 23.023557 | 16.018767 | 0.008303 | 0.008156 | 0.008461 |
| test_relaxed.test | RUN | 0.508104 | 1.322867 | 1.565696 | 0.003316 | 0.003327 | 0.003334 |
| test_assign.test | RUN | 5.550492 | 71.508679 | 57.073392 | 0.011801 | 0.007589 | 0.007858 |
| test_construct_ref.test | RUN | 0.658908 | 3.225809 | 2.473390 | 0.004971 | 0.004359 | 0.004729 |
| test_construct_cref.test | RUN | 0.709737 | 2.885795 | 3.189599 | 0.005643 | 0.005348 | 0.005713 |
| test_any_cast.test | RUN | 0.619666 | 3.043786 | 2.372938 | 0.004682 | 0.003995 | 0.004373 |
| test_binding_of.test | RUN | 0.482053 | 1.162156 | 1.469070 | 0.003286 | 0.002971 | 0.003273 |
| test_typeid_of.test | RUN | 0.511566 | 1.750442 | 1.665548 | 0.003739 | 0.003831 | 0.003505 |
| test_nested.test | RUN | 0.554056 | 1.636134 | 1.950215 | 0.003413 | 0.003775 | 0.003372 |
| test_less.test | RUN | 0.722389 | 3.254504 | 3.067092 | 0.004667 | 0.004979 | 0.004375 |
| test_equal.test | RUN | 0.672509 | 3.107811 | 2.576879 | 0.004332 | 0.004291 | 0.004438 |
| test_negate.test | RUN | 0.507400 | 1.236718 | 1.524073 | 0.003278 | 0.003095 | 0.003121 |
| test_dereference.test | RUN | 0.544138 | 1.649908 | 1.597059 | 0.003414 | 0.003423 | 0.003150 |
| test_subscript.test | RUN | 0.563552 | 1.747379 | 1.849050 | 0.003630 | 0.003564 | 0.003793 |
| test_forward_iterator.test | RUN | 0.665257 | 1.956091 | 1.883103 | 0.003540 | 0.003537 | 0.003104 |
| test_tuple.test | RUN | 0.569604 | 2.058633 | 1.977019 | 0.003692 | 0.003832 | 0.003776 |
| test_stream.test | RUN | 0.747778 | 3.368386 | 3.145182 | 0.004780 | 0.005172 | 0.005242 |
| test_deduced.test | RUN | 0.491286 | 1.165319 | 1.359357 | 0.003126 | 0.003184 | 0.002866 |
| test_same_type.test | RUN | 0.547779 | 1.662601 | 1.808211 | 0.003381 | 0.003378 | 0.003505 |
| test_member.test | RUN | 0.716021 | 3.305484 | 2.619482 | 0.006626 | 0.005610 | 0.005212 |
| test_null.test | RUN | 0.483343 | 1.457783 | 1.575543 | 0.003556 | 0.003447 | 0.003299 |
| test_free.test | RUN | 0.613804 | 2.765936 | 2.268230 | 0.004361 | 0.004505 | 0.004618 |
| test_is_empty.test | RUN | 0.479517 | 1.357340 | 1.451816 | 0.003394 | 0.003126 | 0.003053 |
| test_dynamic_any_cast.test | RUN | 0.901541 | 4.025195 | 4.038740 | 0.005425 | 0.005168 | 0.005010 |
| test_limits.test | RUN | 0.810838 | 2.702965 | 2.985571 | 0.003278 | 0.003142 | 0.003299 |
| test_param.test | COMPILE | 0.337014 | 0.751048 | 0.887541 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.329607 | 0.571984 | 0.738995 | — | — | — |
| test_sfinae.test | COMPILE | 0.318537 | 0.573000 | 0.802857 | — | — | — |
| test_interface_order.test | COMPILE | 0.310655 | 0.584330 | 0.753745 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.038899 | 0.063865 | 0.065293 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.302709 | 0.580621 | 0.798153 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.309711 | 0.575910 | 0.812468 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.299129 | 0.588524 | 0.702340 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.302623 | 0.597980 | 0.803910 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.301121 | 0.575000 | 0.806811 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.292117 | 0.575137 | 0.642155 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.300199 | 0.596968 | 0.803128 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.319357 | 0.580393 | 0.842199 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.300771 | 0.566619 | 0.649252 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.299313 | 0.581348 | 0.802543 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.298497 | 0.516648 | 0.794465 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.303997 | 0.599942 | 0.678526 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.300036 | 0.639866 | 0.831040 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.304728 | 0.572696 | 0.830883 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.304182 | 0.630341 | 0.701875 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.308063 | 0.606591 | 0.779897 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.305068 | 0.560973 | 0.765587 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.303879 | 0.595412 | 0.835196 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.310178 | 0.595934 | 0.708526 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.320099 | 0.589989 | 0.814738 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.308483 | 0.604533 | 0.834880 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.318614 | 0.597216 | 0.750559 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.306051 | 0.558914 | 0.815379 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.262459 | 0.410317 | 0.745410 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.908×† | 0.990×, 0.826× | 1.153× |
| clang | 1.055× | 1.060×, 1.049× | 0.978× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.002311s | 0.002088s | 0.002329s | byte equality observed |
| test_add_assign.test | 9 | 0.002357s | 0.002151s | 0.002300s | byte equality observed |
| test_any_cast.test | 8 | 0.002657s | 0.002529s | 0.002688s | byte equality observed |
| test_assign.test | 3 | 0.007378s | 0.006057s | 0.007437s | byte equality observed |
| test_binding.test | 10 | 0.002139s | 0.001991s | 0.002144s | byte equality observed |
| test_binding_of.test | 10 | 0.001993s | 0.001819s | 0.001969s | byte equality observed |
| test_callable.test | 6 | 0.003757s | 0.003426s | 0.003613s | byte equality observed |
| test_construct.test | 5 | 0.004912s | 0.004380s | 0.004842s | byte equality observed |
| test_construct_cref.test | 7 | 0.003259s | 0.002935s | 0.003259s | byte equality observed |
| test_construct_ref.test | 8 | 0.002855s | 0.002628s | 0.002855s | byte equality observed |
| test_deduced.test | 10 | 0.001985s | 0.001867s | 0.001994s | byte equality observed |
| test_dereference.test | 10 | 0.002162s | 0.001981s | 0.002109s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.003226s | 0.002975s | 0.003218s | byte equality observed |
| test_equal.test | 8 | 0.002636s | 0.002456s | 0.002656s | byte equality observed |
| test_forward_iterator.test | 10 | 0.002172s | 0.002004s | 0.002145s | byte equality observed |
| test_free.test | 8 | 0.002647s | 0.002390s | 0.002624s | byte equality observed |
| test_increment.test | 10 | 0.002049s | 0.001896s | 0.002065s | byte equality observed |
| test_is_empty.test | 10 | 0.002081s | 0.001923s | 0.002026s | byte equality observed |
| test_less.test | 7 | 0.002962s | 0.002720s | 0.002898s | byte equality observed |
| test_limits.test | 9 | 0.002341s | 0.002108s | 0.002275s | byte equality observed |
| test_member.test | 7 | 0.003283s | 0.003185s | 0.003408s | byte equality observed |
| test_negate.test | 9 | 0.001997s | 0.001832s | 0.001993s | byte equality observed |
| test_nested.test | 10 | 0.002050s | 0.001924s | 0.002071s | byte equality observed |
| test_null.test | 10 | 0.002176s | 0.001964s | 0.002129s | byte equality observed |
| test_reference.test | 10 | 0.002258s | 0.002071s | 0.002213s | byte equality observed |
| test_relaxed.test | 10 | 0.002013s | 0.001827s | 0.001989s | byte equality observed |
| test_same_type.test | 10 | 0.002200s | 0.002036s | 0.002064s | byte equality observed |
| test_stream.test | 7 | 0.003117s | 0.002868s | 0.002974s | byte equality observed |
| test_subscript.test | 9 | 0.002302s | 0.002104s | 0.002135s | byte equality observed |
| test_tuple.test | 10 | 0.002297s | 0.002119s | 0.002300s | byte equality observed |
| test_typeid_of.test | 9 | 0.002276s | 0.002087s | 0.002281s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
