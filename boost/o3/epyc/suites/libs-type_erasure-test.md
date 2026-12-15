# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.706513 | 2.926293 | 2.809652 | 0.004494 | 0.004766 | 0.004131 |
| test_increment.test | RUN | 0.674308 | 2.220143 | 2.444895 | 0.003925 | 0.004222 | 0.004078 |
| test_add.test | RUN | 0.918371 | 3.537493 | 3.543457 | 0.004647 | 0.004336 | 0.004575 |
| test_add_assign.test | RUN | 0.882596 | 3.687846 | 3.668775 | 0.004105 | 0.004514 | 0.004869 |
| test_callable.test | RUN | 1.443932 | 6.265441 | 7.685846 | 0.007345 | 0.008478 | 0.008349 |
| test_reference.test | RUN | 0.731969 | 2.618902 | 2.554784 | 0.004127 | 0.004156 | 0.003688 |
| test_construct.test | RUN | 3.015816 | 30.817073 | 22.128033 | 0.011201 | 0.010871 | 0.010755 |
| test_relaxed.test | RUN | 0.685434 | 1.818598 | 2.333088 | 0.003769 | 0.004186 | 0.003882 |
| test_assign.test | RUN | 7.011076 | 95.771114 | 75.418064 | 0.015188 | 0.009062 | 0.009336 |
| test_construct_ref.test | RUN | 0.849816 | 4.426834 | 3.605969 | 0.006488 | 0.005673 | 0.006497 |
| test_construct_cref.test | RUN | 0.901789 | 4.250586 | 4.469199 | 0.006632 | 0.007128 | 0.007375 |
| test_any_cast.test | RUN | 0.818517 | 4.362613 | 3.586529 | 0.006048 | 0.005225 | 0.005857 |
| test_binding_of.test | RUN | 0.673437 | 1.621926 | 2.188621 | 0.003981 | 0.004160 | 0.003807 |
| test_typeid_of.test | RUN | 0.707926 | 2.367546 | 2.498283 | 0.004401 | 0.004629 | 0.004440 |
| test_nested.test | RUN | 0.744688 | 2.326076 | 2.725133 | 0.004182 | 0.004109 | 0.003910 |
| test_less.test | RUN | 0.975346 | 4.470690 | 4.578040 | 0.006175 | 0.006591 | 0.005735 |
| test_equal.test | RUN | 0.900191 | 4.297499 | 3.808463 | 0.004961 | 0.004804 | 0.005313 |
| test_negate.test | RUN | 0.645388 | 1.727159 | 2.226894 | 0.003560 | 0.003619 | 0.003771 |
| test_dereference.test | RUN | 0.720068 | 2.062699 | 2.721471 | 0.004167 | 0.003969 | 0.004657 |
| test_subscript.test | RUN | 0.750164 | 2.393682 | 2.461886 | 0.004176 | 0.004006 | 0.004652 |
| test_forward_iterator.test | RUN | 0.880658 | 2.765015 | 3.317602 | 0.004094 | 0.003769 | 0.004115 |
| test_tuple.test | RUN | 0.782073 | 2.702354 | 2.715652 | 0.004482 | 0.005005 | 0.003749 |
| test_stream.test | RUN | 0.992060 | 4.534077 | 4.518880 | 0.006260 | 0.006425 | 0.005779 |
| test_deduced.test | RUN | 0.648002 | 1.575825 | 2.012236 | 0.003734 | 0.003373 | 0.003218 |
| test_same_type.test | RUN | 0.751350 | 2.200200 | 2.724851 | 0.003996 | 0.003974 | 0.004486 |
| test_member.test | RUN | 0.960483 | 4.302035 | 3.787339 | 0.007036 | 0.006358 | 0.007230 |
| test_null.test | RUN | 0.684848 | 2.180115 | 2.368611 | 0.004037 | 0.004238 | 0.003673 |
| test_free.test | RUN | 0.821136 | 3.801557 | 3.279298 | 0.005253 | 0.005436 | 0.005196 |
| test_is_empty.test | RUN | 0.646040 | 1.923811 | 1.989948 | 0.003832 | 0.003797 | 0.003779 |
| test_dynamic_any_cast.test | RUN | 1.163789 | 5.265197 | 6.010370 | 0.006935 | 0.007263 | 0.006841 |
| test_limits.test | RUN | 1.111113 | 3.778960 | 4.306112 | 0.004347 | 0.004775 | 0.004496 |
| test_param.test | COMPILE | 0.471216 | 1.133121 | 1.331022 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.438083 | 0.840915 | 1.143446 | — | — | — |
| test_sfinae.test | COMPILE | 0.433751 | 0.799171 | 1.168444 | — | — | — |
| test_interface_order.test | COMPILE | 0.429730 | 0.839607 | 1.224009 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.051847 | 0.085120 | 0.084807 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.402121 | 0.807759 | 1.033989 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.403568 | 0.844312 | 1.247327 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.398710 | 0.828114 | 1.202352 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.407015 | 0.761279 | 1.051732 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.398669 | 0.825288 | 1.189708 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.390802 | 0.764603 | 1.177854 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.399144 | 0.815443 | 1.041120 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.426608 | 0.842206 | 1.284515 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.398305 | 0.745262 | 1.176074 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.395114 | 0.807791 | 1.079167 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.398590 | 0.815115 | 1.034693 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.406309 | 0.710573 | 1.216139 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.410317 | 0.864791 | 1.264496 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.407864 | 0.870067 | 1.111062 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.406044 | 0.779521 | 1.265091 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.412309 | 0.824676 | 1.169587 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.409940 | 0.764573 | 1.199784 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.406095 | 0.847116 | 1.262993 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.407726 | 0.835546 | 1.256832 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.415619 | 0.868710 | 1.084621 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.408249 | 0.826410 | 1.267570 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.408566 | 0.856590 | 1.246034 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.404909 | 0.784103 | 1.057663 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.362275 | 0.767152 | 0.742761 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974× | 0.987×, 0.962× | 1.002× |
| clang | 0.973× | 0.975×, 0.970× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.003021s | 0.003095s | 0.002948s | byte equality observed |
| test_add_assign.test | 8 | 0.003096s | 0.002986s | 0.003005s | byte equality observed |
| test_any_cast.test | 7 | 0.003663s | 0.003544s | 0.003501s | byte equality observed |
| test_assign.test | 3 | 0.011119s | 0.009473s | 0.010313s | byte equality observed |
| test_binding.test | 9 | 0.002822s | 0.002854s | 0.002745s | byte equality observed |
| test_binding_of.test | 9 | 0.002571s | 0.002536s | 0.002528s | byte equality observed |
| test_callable.test | 5 | 0.004803s | 0.004701s | 0.004727s | byte equality observed |
| test_construct.test | 4 | 0.006320s | 0.006370s | 0.006247s | byte equality observed |
| test_construct_cref.test | 5 | 0.004320s | 0.004237s | 0.004120s | byte equality observed |
| test_construct_ref.test | 6 | 0.003820s | 0.003780s | 0.003704s | byte equality observed |
| test_deduced.test | 8 | 0.002592s | 0.002611s | 0.002483s | byte equality observed |
| test_dereference.test | 8 | 0.002830s | 0.002824s | 0.002754s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004266s | 0.004156s | 0.004177s | byte equality observed |
| test_equal.test | 7 | 0.003479s | 0.003470s | 0.003431s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002823s | 0.002768s | 0.002802s | byte equality observed |
| test_free.test | 6 | 0.003407s | 0.003507s | 0.003438s | byte equality observed |
| test_increment.test | 8 | 0.002756s | 0.002682s | 0.002692s | byte equality observed |
| test_is_empty.test | 8 | 0.002746s | 0.002713s | 0.002686s | byte equality observed |
| test_less.test | 6 | 0.003833s | 0.003773s | 0.003739s | byte equality observed |
| test_limits.test | 7 | 0.002989s | 0.002922s | 0.002989s | byte equality observed |
| test_member.test | 5 | 0.004499s | 0.004385s | 0.004268s | byte equality observed |
| test_negate.test | 8 | 0.002656s | 0.002564s | 0.002604s | byte equality observed |
| test_nested.test | 8 | 0.002753s | 0.002696s | 0.002635s | byte equality observed |
| test_null.test | 8 | 0.002894s | 0.002797s | 0.002721s | byte equality observed |
| test_reference.test | 7 | 0.003004s | 0.002905s | 0.002918s | byte equality observed |
| test_relaxed.test | 8 | 0.002649s | 0.002570s | 0.002616s | byte equality observed |
| test_same_type.test | 8 | 0.002835s | 0.002818s | 0.002694s | byte equality observed |
| test_stream.test | 6 | 0.004067s | 0.004032s | 0.003955s | byte equality observed |
| test_subscript.test | 8 | 0.002924s | 0.002863s | 0.002817s | byte equality observed |
| test_tuple.test | 8 | 0.003010s | 0.002895s | 0.002918s | byte equality observed |
| test_typeid_of.test | 8 | 0.002925s | 0.002933s | 0.002925s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
