# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.669531 | 2.654658 | 2.425137 | 0.003946 | 0.003998 | 0.004189 |
| test_increment.test | RUN | 0.686005 | 1.954028 | 2.073971 | 0.004084 | 0.004084 | 0.004064 |
| test_add.test | RUN | 0.818731 | 3.108149 | 3.081844 | 0.005002 | 0.004770 | 0.004085 |
| test_add_assign.test | RUN | 0.832982 | 3.326589 | 3.207634 | 0.004023 | 0.004937 | 0.004891 |
| test_callable.test | RUN | 1.397407 | 5.723631 | 6.906909 | 0.007937 | 0.007975 | 0.008227 |
| test_reference.test | RUN | 0.663151 | 2.317191 | 2.206523 | 0.004126 | 0.004430 | 0.004493 |
| test_construct.test | RUN | 2.649443 | 28.070259 | 20.009562 | 0.010338 | 0.009726 | 0.010305 |
| test_relaxed.test | RUN | 0.651197 | 1.694718 | 1.971400 | 0.003575 | 0.003853 | 0.003785 |
| test_assign.test | RUN | 6.701736 | 90.751766 | 69.214341 | 0.014475 | 0.009797 | 0.009839 |
| test_construct_ref.test | RUN | 0.794416 | 4.042348 | 3.172375 | 0.005542 | 0.006057 | 0.005791 |
| test_construct_cref.test | RUN | 0.884679 | 3.781331 | 3.946842 | 0.006774 | 0.006712 | 0.006827 |
| test_any_cast.test | RUN | 0.778034 | 3.958228 | 2.982361 | 0.005022 | 0.005444 | 0.005853 |
| test_binding_of.test | RUN | 0.622485 | 1.582569 | 1.783749 | 0.004012 | 0.003783 | 0.003978 |
| test_typeid_of.test | RUN | 0.669665 | 2.195763 | 2.071558 | 0.004071 | 0.004634 | 0.004320 |
| test_nested.test | RUN | 0.705166 | 2.156849 | 2.440002 | 0.004098 | 0.004283 | 0.004118 |
| test_less.test | RUN | 0.909710 | 4.198581 | 3.755629 | 0.005747 | 0.005782 | 0.005372 |
| test_equal.test | RUN | 0.846000 | 3.999572 | 3.301773 | 0.004761 | 0.005282 | 0.005366 |
| test_negate.test | RUN | 0.629636 | 1.637363 | 1.930614 | 0.003699 | 0.003665 | 0.003637 |
| test_dereference.test | RUN | 0.677911 | 2.167219 | 2.183475 | 0.004261 | 0.004286 | 0.004332 |
| test_subscript.test | RUN | 0.733683 | 2.434718 | 2.050986 | 0.004193 | 0.004207 | 0.004014 |
| test_forward_iterator.test | RUN | 0.814729 | 2.762904 | 2.870211 | 0.003294 | 0.004224 | 0.003879 |
| test_tuple.test | RUN | 0.726274 | 2.757011 | 2.509143 | 0.004465 | 0.004071 | 0.004482 |
| test_stream.test | RUN | 0.942695 | 4.315872 | 3.678981 | 0.006402 | 0.006229 | 0.006818 |
| test_deduced.test | RUN | 0.615603 | 1.492333 | 1.746565 | 0.004079 | 0.003596 | 0.003452 |
| test_same_type.test | RUN | 0.688936 | 2.208150 | 2.319255 | 0.004405 | 0.004132 | 0.004342 |
| test_member.test | RUN | 0.889190 | 4.183487 | 3.810693 | 0.006651 | 0.006538 | 0.006880 |
| test_null.test | RUN | 0.616607 | 2.089856 | 1.718629 | 0.004185 | 0.004294 | 0.003771 |
| test_free.test | RUN | 0.766056 | 3.615952 | 2.858166 | 0.005110 | 0.005127 | 0.005290 |
| test_is_empty.test | RUN | 0.608516 | 1.806830 | 1.627685 | 0.003850 | 0.003872 | 0.003754 |
| test_dynamic_any_cast.test | RUN | 1.109147 | 4.936067 | 5.408927 | 0.006286 | 0.006274 | 0.006712 |
| test_limits.test | RUN | 1.027333 | 3.552130 | 3.803858 | 0.004506 | 0.004333 | 0.004049 |
| test_param.test | COMPILE | 0.428383 | 1.038330 | 1.099831 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.421106 | 0.784339 | 0.995517 | — | — | — |
| test_sfinae.test | COMPILE | 0.413473 | 0.796360 | 0.978543 | — | — | — |
| test_interface_order.test | COMPILE | 0.409029 | 0.781831 | 1.116682 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.051142 | 0.076246 | 0.078746 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.400460 | 0.722983 | 0.975866 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.386287 | 0.768448 | 0.906928 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.380673 | 0.721915 | 0.867410 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.383035 | 0.745311 | 1.023311 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.388541 | 0.714937 | 1.029925 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.377195 | 0.727467 | 0.842264 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.390147 | 0.755301 | 1.019505 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.405998 | 0.687308 | 1.073022 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.385707 | 0.741446 | 0.838476 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.384752 | 0.758471 | 1.006608 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.385596 | 0.687542 | 1.015955 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.384224 | 0.752739 | 0.954922 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.388256 | 0.741390 | 1.052773 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.389294 | 0.802533 | 0.910209 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.386598 | 0.794096 | 1.076829 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.381115 | 0.723099 | 1.004626 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.388324 | 0.775338 | 0.950217 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.387365 | 0.766362 | 1.068586 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.388229 | 0.737885 | 0.949132 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.390737 | 0.778951 | 1.063265 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.389846 | 0.770271 | 1.077239 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.403471 | 0.723864 | 0.949254 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.379834 | 0.773748 | 1.056065 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.382328 | 0.643282 | 0.943543 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973× | 0.972×, 0.973× | 0.998× |
| clang | 0.974× | 0.959×, 0.989× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.003097s | 0.003071s | 0.003107s | byte equality observed |
| test_add_assign.test | 7 | 0.003094s | 0.003049s | 0.003116s | byte equality observed |
| test_any_cast.test | 6 | 0.003675s | 0.003640s | 0.003582s | byte equality observed |
| test_assign.test | 3 | 0.010569s | 0.009048s | 0.009593s | byte equality observed |
| test_binding.test | 8 | 0.002938s | 0.002847s | 0.002824s | byte equality observed |
| test_binding_of.test | 8 | 0.002665s | 0.002616s | 0.002608s | byte equality observed |
| test_callable.test | 5 | 0.004967s | 0.004830s | 0.004939s | byte equality observed |
| test_construct.test | 4 | 0.006464s | 0.006534s | 0.006331s | byte equality observed |
| test_construct_cref.test | 5 | 0.004420s | 0.004370s | 0.004380s | byte equality observed |
| test_construct_ref.test | 6 | 0.003884s | 0.003898s | 0.003811s | byte equality observed |
| test_deduced.test | 8 | 0.002652s | 0.002627s | 0.002607s | byte equality observed |
| test_dereference.test | 7 | 0.002877s | 0.002861s | 0.002819s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004325s | 0.004249s | 0.004270s | byte equality observed |
| test_equal.test | 6 | 0.003581s | 0.003549s | 0.003518s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002913s | 0.002876s | 0.002797s | byte equality observed |
| test_free.test | 7 | 0.003563s | 0.003473s | 0.003466s | byte equality observed |
| test_increment.test | 8 | 0.002798s | 0.002763s | 0.002700s | byte equality observed |
| test_is_empty.test | 8 | 0.002807s | 0.002704s | 0.002641s | byte equality observed |
| test_less.test | 6 | 0.003914s | 0.003898s | 0.003839s | byte equality observed |
| test_limits.test | 7 | 0.003090s | 0.002995s | 0.002973s | byte equality observed |
| test_member.test | 5 | 0.004515s | 0.004554s | 0.004449s | byte equality observed |
| test_negate.test | 8 | 0.002671s | 0.002660s | 0.002597s | byte equality observed |
| test_nested.test | 7 | 0.002791s | 0.002717s | 0.002733s | byte equality observed |
| test_null.test | 7 | 0.002889s | 0.002866s | 0.002816s | byte equality observed |
| test_reference.test | 7 | 0.003033s | 0.002990s | 0.002982s | byte equality observed |
| test_relaxed.test | 8 | 0.002729s | 0.002706s | 0.002639s | byte equality observed |
| test_same_type.test | 7 | 0.002893s | 0.002862s | 0.002827s | byte equality observed |
| test_stream.test | 6 | 0.004169s | 0.004065s | 0.004070s | byte equality observed |
| test_subscript.test | 7 | 0.002991s | 0.002947s | 0.002912s | byte equality observed |
| test_tuple.test | 8 | 0.003022s | 0.003034s | 0.002883s | byte equality observed |
| test_typeid_of.test | 7 | 0.003021s | 0.002933s | 0.002945s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
