# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.420532 | 1.806789 | 1.538251 | 0.002293 | 0.002025 | 0.002218 |
| test_increment.test | RUN | 0.404809 | 1.350993 | 1.298880 | 0.002344 | 0.002172 | 0.002059 |
| test_add.test | RUN | 0.527490 | 2.169411 | 1.988619 | 0.002469 | 0.002434 | 0.002300 |
| test_add_assign.test | RUN | 0.533546 | 2.350139 | 2.044009 | 0.002603 | 0.002218 | 0.002163 |
| test_callable.test | RUN | 0.899037 | 4.011814 | 4.549226 | 0.003212 | 0.003420 | 0.003375 |
| test_reference.test | RUN | 0.423407 | 1.640368 | 1.394195 | 0.002184 | 0.002242 | 0.002358 |
| test_construct.test | RUN | 2.010827 | 18.716709 | 13.436609 | 0.004251 | 0.004234 | 0.004204 |
| test_relaxed.test | RUN | 0.400557 | 1.145482 | 1.223180 | 0.002265 | 0.002135 | 0.002330 |
| test_assign.test | RUN | 5.157947 | 62.225928 | 48.270944 | 0.006838 | 0.004073 | 0.004487 |
| test_construct_ref.test | RUN | 0.505366 | 2.942644 | 2.056275 | 0.002848 | 0.002623 | 0.002276 |
| test_construct_cref.test | RUN | 0.585761 | 2.608307 | 2.563156 | 0.003072 | 0.002947 | 0.002991 |
| test_any_cast.test | RUN | 0.489260 | 2.802039 | 1.955036 | 0.002799 | 0.002732 | 0.002626 |
| test_binding_of.test | RUN | 0.397783 | 1.052104 | 1.132630 | 0.002055 | 0.002281 | 0.002209 |
| test_typeid_of.test | RUN | 0.418482 | 1.566408 | 1.320430 | 0.002525 | 0.002240 | 0.002113 |
| test_nested.test | RUN | 0.466364 | 1.514616 | 1.482421 | 0.002425 | 0.002204 | 0.002118 |
| test_less.test | RUN | 0.584498 | 2.964844 | 2.501359 | 0.002994 | 0.002821 | 0.002728 |
| test_equal.test | RUN | 0.538730 | 2.808255 | 2.091291 | 0.002622 | 0.002686 | 0.002591 |
| test_negate.test | RUN | 0.387039 | 1.136560 | 1.216594 | 0.002374 | 0.002034 | 0.002137 |
| test_dereference.test | RUN | 0.455800 | 1.476549 | 1.447118 | 0.002192 | 0.002379 | 0.002218 |
| test_subscript.test | RUN | 0.450630 | 1.660219 | 1.533235 | 0.002365 | 0.002244 | 0.002245 |
| test_forward_iterator.test | RUN | 0.523528 | 1.865806 | 1.856708 | 0.002331 | 0.002394 | 0.002138 |
| test_tuple.test | RUN | 0.481812 | 1.899725 | 1.613434 | 0.002611 | 0.002570 | 0.002338 |
| test_stream.test | RUN | 0.613381 | 3.056575 | 2.394941 | 0.002966 | 0.002781 | 0.002904 |
| test_deduced.test | RUN | 0.400537 | 1.130496 | 1.214927 | 0.002289 | 0.002310 | 0.002233 |
| test_same_type.test | RUN | 0.473688 | 1.516639 | 1.491974 | 0.002356 | 0.002187 | 0.002408 |
| test_member.test | RUN | 0.580428 | 3.043310 | 2.443018 | 0.003207 | 0.002986 | 0.003004 |
| test_null.test | RUN | 0.405550 | 1.423745 | 1.189012 | 0.001875 | 0.002328 | 0.002489 |
| test_free.test | RUN | 0.516707 | 2.500062 | 1.810190 | 0.002784 | 0.002487 | 0.002502 |
| test_is_empty.test | RUN | 0.384067 | 1.190038 | 1.125176 | 0.002186 | 0.002083 | 0.002054 |
| test_dynamic_any_cast.test | RUN | 0.751964 | 3.562838 | 3.487851 | 0.003016 | 0.002924 | 0.002970 |
| test_limits.test | RUN | 0.656694 | 2.495340 | 2.396495 | 0.002430 | 0.002404 | 0.002356 |
| test_param.test | COMPILE | 0.258686 | 0.665080 | 0.718218 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.249411 | 0.516039 | 0.643447 | — | — | — |
| test_sfinae.test | COMPILE | 0.251207 | 0.509828 | 0.670305 | — | — | — |
| test_interface_order.test | COMPILE | 0.243089 | 0.510903 | 0.632998 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.028127 | 0.048478 | 0.057774 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.236318 | 0.503642 | 0.631161 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.234852 | 0.497035 | 0.588594 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.231152 | 0.496877 | 0.625015 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.232828 | 0.492268 | 0.626921 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.231981 | 0.500014 | 0.583344 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.223495 | 0.466587 | 0.600001 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.228225 | 0.495240 | 0.614674 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.244784 | 0.524200 | 0.608656 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.234296 | 0.467167 | 0.598547 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.228906 | 0.486807 | 0.614504 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.232108 | 0.498887 | 0.599641 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.231562 | 0.502201 | 0.624565 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.233695 | 0.520562 | 0.646149 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.235897 | 0.527159 | 0.609546 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.235782 | 0.523234 | 0.649527 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.232834 | 0.495384 | 0.605328 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.229518 | 0.515925 | 0.625719 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.233954 | 0.508632 | 0.647694 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.239595 | 0.503261 | 0.650107 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.235724 | 0.512527 | 0.622249 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.237103 | 0.503738 | 0.650164 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.236822 | 0.498425 | 0.649058 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.182013 | 0.463927 | 0.622938 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.184683 | 0.369621 | 0.423606 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.968×, 0.973× | 0.995× |
| clang | 0.964× | 0.961×, 0.966× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001419s | 0.001412s | 0.001378s | byte equality observed |
| test_add_assign.test | 10 | 0.001443s | 0.001380s | 0.001365s | byte equality observed |
| test_any_cast.test | 10 | 0.001550s | 0.001532s | 0.001515s | byte equality observed |
| test_assign.test | 5 | 0.004123s | 0.003479s | 0.003979s | byte equality observed |
| test_binding.test | 10 | 0.001348s | 0.001338s | 0.001296s | byte equality observed |
| test_binding_of.test | 10 | 0.001298s | 0.001246s | 0.001253s | byte equality observed |
| test_callable.test | 10 | 0.001847s | 0.001827s | 0.001841s | byte equality observed |
| test_construct.test | 8 | 0.002416s | 0.002352s | 0.002324s | byte equality observed |
| test_construct_cref.test | 10 | 0.001737s | 0.001667s | 0.001670s | byte equality observed |
| test_construct_ref.test | 10 | 0.001583s | 0.001587s | 0.001547s | byte equality observed |
| test_deduced.test | 10 | 0.001316s | 0.001251s | 0.001276s | byte equality observed |
| test_dereference.test | 10 | 0.001350s | 0.001309s | 0.001302s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001739s | 0.001703s | 0.001675s | byte equality observed |
| test_equal.test | 10 | 0.001504s | 0.001476s | 0.001468s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001340s | 0.001321s | 0.001316s | byte equality observed |
| test_free.test | 10 | 0.001499s | 0.001461s | 0.001441s | byte equality observed |
| test_increment.test | 10 | 0.001330s | 0.001289s | 0.001313s | byte equality observed |
| test_is_empty.test | 10 | 0.001332s | 0.001277s | 0.001298s | byte equality observed |
| test_less.test | 10 | 0.001582s | 0.001547s | 0.001529s | byte equality observed |
| test_limits.test | 10 | 0.001409s | 0.001412s | 0.001400s | byte equality observed |
| test_member.test | 10 | 0.001730s | 0.001730s | 0.001675s | byte equality observed |
| test_negate.test | 10 | 0.001325s | 0.001279s | 0.001247s | byte equality observed |
| test_nested.test | 10 | 0.001332s | 0.001292s | 0.001280s | byte equality observed |
| test_null.test | 10 | 0.001362s | 0.001303s | 0.001289s | byte equality observed |
| test_reference.test | 10 | 0.001389s | 0.001350s | 0.001354s | byte equality observed |
| test_relaxed.test | 10 | 0.001326s | 0.001265s | 0.001299s | byte equality observed |
| test_same_type.test | 10 | 0.001349s | 0.001323s | 0.001299s | byte equality observed |
| test_stream.test | 10 | 0.001638s | 0.001623s | 0.001597s | byte equality observed |
| test_subscript.test | 10 | 0.001393s | 0.001330s | 0.001349s | byte equality observed |
| test_tuple.test | 10 | 0.001374s | 0.001337s | 0.001309s | byte equality observed |
| test_typeid_of.test | 10 | 0.001382s | 0.001358s | 0.001322s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
