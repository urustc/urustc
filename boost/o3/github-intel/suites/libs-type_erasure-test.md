# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.516975 | 2.031900 | 1.647096 | 0.002714 | 0.003123 | 0.002696 |
| test_increment.test | RUN | 0.485703 | 1.543877 | 1.460226 | 0.002519 | 0.002883 | 0.002542 |
| test_add.test | RUN | 0.615246 | 2.507369 | 2.157819 | 0.002693 | 0.003098 | 0.002776 |
| test_add_assign.test | RUN | 0.648545 | 2.662977 | 2.323629 | 0.002577 | 0.002833 | 0.002816 |
| test_callable.test | RUN | 1.017558 | 4.726066 | 4.956790 | 0.004223 | 0.004327 | 0.004128 |
| test_reference.test | RUN | 0.508126 | 1.885484 | 1.578357 | 0.003151 | 0.003006 | 0.002656 |
| test_construct.test | RUN | 2.329835 | 24.266600 | 15.073566 | 0.005669 | 0.005100 | 0.004843 |
| test_relaxed.test | RUN | 0.480976 | 1.309180 | 1.375908 | 0.002581 | 0.003008 | 0.002640 |
| test_assign.test | RUN | 6.607786 | 78.178013 | 55.265061 | 0.007810 | 0.004816 | 0.005218 |
| test_construct_ref.test | RUN | 0.606163 | 3.326268 | 2.250920 | 0.004063 | 0.003268 | 0.003013 |
| test_construct_cref.test | RUN | 0.722593 | 3.008534 | 2.722060 | 0.003994 | 0.003920 | 0.003675 |
| test_any_cast.test | RUN | 0.604434 | 3.151737 | 2.183204 | 0.003195 | 0.003082 | 0.003228 |
| test_binding_of.test | RUN | 0.445992 | 1.172564 | 1.299482 | 0.002342 | 0.002678 | 0.002596 |
| test_typeid_of.test | RUN | 0.485154 | 1.799797 | 1.481549 | 0.002819 | 0.003123 | 0.002627 |
| test_nested.test | RUN | 0.521699 | 1.670996 | 1.679182 | 0.002766 | 0.002846 | 0.002414 |
| test_less.test | RUN | 0.719706 | 3.412838 | 2.759231 | 0.003544 | 0.003478 | 0.003434 |
| test_equal.test | RUN | 0.643073 | 3.245442 | 2.281714 | 0.003103 | 0.003078 | 0.003182 |
| test_negate.test | RUN | 0.449184 | 1.294218 | 1.354076 | 0.002867 | 0.002899 | 0.002649 |
| test_dereference.test | RUN | 0.539791 | 1.650052 | 1.613776 | 0.002633 | 0.002810 | 0.002825 |
| test_subscript.test | RUN | 0.537103 | 1.858540 | 1.695831 | 0.002751 | 0.002981 | 0.002707 |
| test_forward_iterator.test | RUN | 0.617073 | 2.066834 | 2.052776 | 0.003128 | 0.002900 | 0.002597 |
| test_tuple.test | RUN | 0.571666 | 2.134776 | 1.764831 | 0.002906 | 0.002858 | 0.002704 |
| test_stream.test | RUN | 0.745292 | 3.546031 | 2.645230 | 0.003839 | 0.003568 | 0.003458 |
| test_deduced.test | RUN | 0.460702 | 1.252516 | 1.296483 | 0.003172 | 0.002796 | 0.002358 |
| test_same_type.test | RUN | 0.556951 | 1.718892 | 1.624187 | 0.002999 | 0.002709 | 0.002450 |
| test_member.test | RUN | 0.744129 | 3.341672 | 2.732950 | 0.003625 | 0.004024 | 0.003605 |
| test_null.test | RUN | 0.476929 | 1.612361 | 1.279278 | 0.002800 | 0.002594 | 0.002832 |
| test_free.test | RUN | 0.587327 | 2.864437 | 2.029576 | 0.003235 | 0.003307 | 0.003000 |
| test_is_empty.test | RUN | 0.472512 | 1.384405 | 1.230594 | 0.002826 | 0.002735 | 0.002739 |
| test_dynamic_any_cast.test | RUN | 0.912628 | 4.197310 | 3.948808 | 0.003438 | 0.003678 | 0.003774 |
| test_limits.test | RUN | 0.775149 | 2.847844 | 2.529662 | 0.003071 | 0.003085 | 0.002865 |
| test_param.test | COMPILE | 0.306176 | 0.768268 | 0.853233 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.286486 | 0.589193 | 0.724790 | — | — | — |
| test_sfinae.test | COMPILE | 0.303631 | 0.594549 | 0.783892 | — | — | — |
| test_interface_order.test | COMPILE | 0.286911 | 0.596852 | 0.759122 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.032462 | 0.054457 | 0.060153 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.276016 | 0.554837 | 0.685384 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.276174 | 0.577461 | 0.682198 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.271078 | 0.563071 | 0.648267 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.272506 | 0.589155 | 0.694178 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.271485 | 0.578624 | 0.698548 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.262571 | 0.567125 | 0.614239 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.274295 | 0.564843 | 0.676166 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.289436 | 0.585870 | 0.718563 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.274710 | 0.555042 | 0.650965 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.274399 | 0.549084 | 0.648075 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.273214 | 0.552490 | 0.658783 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.269845 | 0.578755 | 0.673911 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.274594 | 0.589448 | 0.678112 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.272029 | 0.597932 | 0.701730 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.273933 | 0.605551 | 0.694161 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.270703 | 0.542441 | 0.624089 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.275965 | 0.580084 | 0.724662 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.282390 | 0.579465 | 0.715054 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.276313 | 0.576480 | 0.668770 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.280523 | 0.579868 | 0.686900 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.278818 | 0.585778 | 0.680004 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.278605 | 0.573683 | 0.694216 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.277131 | 0.582585 | 0.623685 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.273242 | 0.554039 | 0.505618 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.971× | 0.969×, 0.972× | 0.993× |
| clang | 0.959× | 0.956×, 0.962× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.001592s | 0.001552s | 0.001520s | byte equality observed |
| test_add_assign.test | 10 | 0.001545s | 0.001511s | 0.001525s | byte equality observed |
| test_any_cast.test | 10 | 0.001720s | 0.001678s | 0.001674s | byte equality observed |
| test_assign.test | 4 | 0.004472s | 0.003797s | 0.004321s | byte equality observed |
| test_binding.test | 10 | 0.001484s | 0.001478s | 0.001421s | byte equality observed |
| test_binding_of.test | 10 | 0.001424s | 0.001369s | 0.001378s | byte equality observed |
| test_callable.test | 7 | 0.002100s | 0.002076s | 0.001975s | byte equality observed |
| test_construct.test | 7 | 0.002578s | 0.002622s | 0.002608s | byte equality observed |
| test_construct_cref.test | 10 | 0.001899s | 0.001904s | 0.001846s | byte equality observed |
| test_construct_ref.test | 10 | 0.001767s | 0.001757s | 0.001775s | byte equality observed |
| test_deduced.test | 10 | 0.001434s | 0.001401s | 0.001381s | byte equality observed |
| test_dereference.test | 10 | 0.001480s | 0.001450s | 0.001432s | byte equality observed |
| test_dynamic_any_cast.test | 9 | 0.001918s | 0.001889s | 0.001912s | byte equality observed |
| test_equal.test | 10 | 0.001673s | 0.001648s | 0.001617s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001484s | 0.001445s | 0.001433s | byte equality observed |
| test_free.test | 10 | 0.001671s | 0.001625s | 0.001618s | byte equality observed |
| test_increment.test | 10 | 0.001475s | 0.001401s | 0.001431s | byte equality observed |
| test_is_empty.test | 10 | 0.001463s | 0.001417s | 0.001390s | byte equality observed |
| test_less.test | 10 | 0.001795s | 0.001725s | 0.001706s | byte equality observed |
| test_limits.test | 10 | 0.001542s | 0.001517s | 0.001471s | byte equality observed |
| test_member.test | 8 | 0.001962s | 0.001911s | 0.001885s | byte equality observed |
| test_negate.test | 10 | 0.001426s | 0.001377s | 0.001356s | byte equality observed |
| test_nested.test | 10 | 0.001480s | 0.001447s | 0.001412s | byte equality observed |
| test_null.test | 10 | 0.001475s | 0.001472s | 0.001405s | byte equality observed |
| test_reference.test | 10 | 0.001514s | 0.001490s | 0.001505s | byte equality observed |
| test_relaxed.test | 10 | 0.001441s | 0.001423s | 0.001412s | byte equality observed |
| test_same_type.test | 10 | 0.001503s | 0.001471s | 0.001417s | byte equality observed |
| test_stream.test | 9 | 0.001902s | 0.001831s | 0.001803s | byte equality observed |
| test_subscript.test | 10 | 0.001542s | 0.001458s | 0.001446s | byte equality observed |
| test_tuple.test | 10 | 0.001530s | 0.001506s | 0.001476s | byte equality observed |
| test_typeid_of.test | 9 | 0.001540s | 0.001513s | 0.001481s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
