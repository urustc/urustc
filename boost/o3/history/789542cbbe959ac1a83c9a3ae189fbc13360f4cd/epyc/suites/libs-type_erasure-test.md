# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.534393 | 2.075141 | 1.959173 | 0.003559 | 0.005400 | 0.003546 |
| test_increment.test | RUN | 0.554407 | 1.586888 | 1.681762 | 0.003383 | 0.003469 | 0.003578 |
| test_add.test | RUN | 0.651104 | 2.492483 | 2.482278 | 0.003890 | 0.003499 | 0.003709 |
| test_add_assign.test | RUN | 0.677860 | 2.668028 | 2.553380 | 0.003510 | 0.003717 | 0.003992 |
| test_callable.test | RUN | 1.136345 | 4.605510 | 5.587317 | 0.005927 | 0.006751 | 0.006404 |
| test_reference.test | RUN | 0.537971 | 1.855925 | 1.713374 | 0.003764 | 0.003814 | 0.003708 |
| test_construct.test | RUN | 2.175711 | 24.327937 | 16.494623 | 0.008162 | 0.007318 | 0.007370 |
| test_relaxed.test | RUN | 0.494477 | 1.337173 | 1.572185 | 0.003272 | 0.003417 | 0.003311 |
| test_assign.test | RUN | 5.590677 | 78.225334 | 60.821134 | 0.011974 | 0.007515 | 0.007974 |
| test_construct_ref.test | RUN | 0.645520 | 3.149254 | 2.532648 | 0.004831 | 0.005206 | 0.004790 |
| test_construct_cref.test | RUN | 0.757637 | 3.052689 | 3.097093 | 0.005567 | 0.005900 | 0.005826 |
| test_any_cast.test | RUN | 0.589873 | 3.080006 | 2.532992 | 0.004486 | 0.004318 | 0.004629 |
| test_binding_of.test | RUN | 0.515448 | 1.266870 | 1.501926 | 0.003512 | 0.003153 | 0.003353 |
| test_typeid_of.test | RUN | 0.540980 | 1.676080 | 1.719672 | 0.003775 | 0.003558 | 0.003648 |
| test_nested.test | RUN | 0.568879 | 1.723413 | 1.855558 | 0.003362 | 0.003528 | 0.003271 |
| test_less.test | RUN | 0.736827 | 3.331639 | 3.155276 | 0.005036 | 0.004587 | 0.004964 |
| test_equal.test | RUN | 0.679728 | 3.228060 | 2.602875 | 0.004286 | 0.004233 | 0.004353 |
| test_negate.test | RUN | 0.505008 | 1.243707 | 1.583991 | 0.003247 | 0.003075 | 0.002899 |
| test_dereference.test | RUN | 0.535263 | 1.692564 | 1.755218 | 0.003554 | 0.003238 | 0.003656 |
| test_subscript.test | RUN | 0.572589 | 1.801156 | 1.684058 | 0.003688 | 0.003688 | 0.003645 |
| test_forward_iterator.test | RUN | 0.659197 | 2.187567 | 2.049684 | 0.003684 | 0.003272 | 0.003520 |
| test_tuple.test | RUN | 0.586736 | 2.134547 | 1.989705 | 0.003585 | 0.003744 | 0.003747 |
| test_stream.test | RUN | 0.768226 | 3.560971 | 3.170084 | 0.006502 | 0.004651 | 0.008661 |
| test_deduced.test | RUN | 0.492546 | 1.240648 | 1.358391 | 0.003320 | 0.003366 | 0.002915 |
| test_same_type.test | RUN | 0.565810 | 1.815320 | 1.832899 | 0.004413 | 0.003168 | 0.003640 |
| test_member.test | RUN | 0.775608 | 3.423304 | 2.932253 | 0.005922 | 0.005574 | 0.006090 |
| test_null.test | RUN | 0.521422 | 1.627425 | 1.576217 | 0.003579 | 0.003476 | 0.003145 |
| test_free.test | RUN | 0.622896 | 2.756683 | 2.035033 | 0.004476 | 0.004498 | 0.004582 |
| test_is_empty.test | RUN | 0.478128 | 1.388244 | 1.281524 | 0.003419 | 0.003150 | 0.003041 |
| test_dynamic_any_cast.test | RUN | 0.881883 | 4.075192 | 4.249201 | 0.005158 | 0.005425 | 0.005377 |
| test_limits.test | RUN | 0.839035 | 2.858021 | 3.017983 | 0.003405 | 0.003818 | 0.003676 |
| test_param.test | COMPILE | 0.344697 | 0.761841 | 0.839291 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.331256 | 0.591794 | 0.781058 | — | — | — |
| test_sfinae.test | COMPILE | 0.329534 | 0.594167 | 0.776217 | — | — | — |
| test_interface_order.test | COMPILE | 0.321502 | 0.623972 | 0.780086 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.040200 | 0.059003 | 0.071143 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.307055 | 0.555371 | 0.771975 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.307237 | 0.618781 | 0.749444 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.301474 | 0.611989 | 0.786607 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.312535 | 0.570853 | 0.822826 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.304451 | 0.600825 | 0.676842 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.294582 | 0.575807 | 0.783729 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.303928 | 0.567930 | 0.799418 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.321208 | 0.596400 | 0.712982 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.304135 | 0.504286 | 0.782124 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.304717 | 0.610603 | 0.806459 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.303098 | 0.608907 | 0.670905 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.307400 | 0.621792 | 0.807300 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.309075 | 0.594912 | 0.829527 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.308940 | 0.629040 | 0.699990 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.306730 | 0.639841 | 0.835366 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.307779 | 0.548749 | 0.664073 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.311310 | 0.615731 | 0.841531 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.305652 | 0.624914 | 0.840775 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.306511 | 0.557348 | 0.769978 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.320424 | 0.587256 | 0.827071 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.318880 | 0.624789 | 0.863057 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.308368 | 0.561788 | 0.838859 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.312568 | 0.525672 | 0.768937 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.290623 | 0.526178 | 0.655262 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.960×, 0.981× | 0.964× |
| clang | 0.975× | 0.990×, 0.960× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 8 | 0.002392s | 0.002256s | 0.002340s | byte equality observed |
| test_add_assign.test | 7 | 0.002410s | 0.002318s | 0.002340s | byte equality observed |
| test_any_cast.test | 7 | 0.002827s | 0.002659s | 0.002763s | byte equality observed |
| test_assign.test | 3 | 0.008115s | 0.006405s | 0.007663s | byte equality observed |
| test_binding.test | 10 | 0.002214s | 0.002033s | 0.002176s | byte equality observed |
| test_binding_of.test | 9 | 0.002065s | 0.001954s | 0.002029s | byte equality observed |
| test_callable.test | 6 | 0.003809s | 0.003776s | 0.003768s | byte equality observed |
| test_construct.test | 5 | 0.004896s | 0.004904s | 0.004901s | byte equality observed |
| test_construct_cref.test | 7 | 0.003331s | 0.003232s | 0.003339s | byte equality observed |
| test_construct_ref.test | 8 | 0.002941s | 0.002900s | 0.002937s | byte equality observed |
| test_deduced.test | 10 | 0.002030s | 0.002028s | 0.001951s | byte equality observed |
| test_dereference.test | 9 | 0.002182s | 0.002192s | 0.002151s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.003137s | 0.003254s | 0.003282s | byte equality observed |
| test_equal.test | 8 | 0.002608s | 0.002604s | 0.002695s | byte equality observed |
| test_forward_iterator.test | 10 | 0.002188s | 0.002191s | 0.002193s | byte equality observed |
| test_free.test | 8 | 0.002616s | 0.002540s | 0.002674s | byte equality observed |
| test_increment.test | 9 | 0.002105s | 0.002059s | 0.002090s | byte equality observed |
| test_is_empty.test | 10 | 0.002011s | 0.002114s | 0.002078s | byte equality observed |
| test_less.test | 8 | 0.003020s | 0.002881s | 0.002946s | byte equality observed |
| test_limits.test | 9 | 0.002346s | 0.002320s | 0.002316s | byte equality observed |
| test_member.test | 6 | 0.003338s | 0.003364s | 0.003360s | byte equality observed |
| test_negate.test | 9 | 0.002019s | 0.002042s | 0.002000s | byte equality observed |
| test_nested.test | 10 | 0.002120s | 0.002050s | 0.002080s | byte equality observed |
| test_null.test | 10 | 0.002222s | 0.002117s | 0.002147s | byte equality observed |
| test_reference.test | 10 | 0.002265s | 0.002253s | 0.002331s | byte equality observed |
| test_relaxed.test | 10 | 0.002046s | 0.002064s | 0.002061s | byte equality observed |
| test_same_type.test | 9 | 0.002243s | 0.002173s | 0.002091s | byte equality observed |
| test_stream.test | 7 | 0.002989s | 0.003149s | 0.003083s | byte equality observed |
| test_subscript.test | 9 | 0.002306s | 0.002284s | 0.002299s | byte equality observed |
| test_tuple.test | 9 | 0.002327s | 0.002269s | 0.002301s | byte equality observed |
| test_typeid_of.test | 9 | 0.002352s | 0.002195s | 0.002334s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
