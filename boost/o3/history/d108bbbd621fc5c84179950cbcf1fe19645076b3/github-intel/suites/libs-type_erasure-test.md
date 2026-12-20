# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.553232 | 2.353190 | 1.931295 | 0.002835 | 0.002731 | 0.002678 |
| test_increment.test | RUN | 0.542576 | 1.762830 | 1.660455 | 0.002736 | 0.002717 | 0.002720 |
| test_add.test | RUN | 0.688305 | 2.847626 | 2.491438 | 0.003191 | 0.002694 | 0.002713 |
| test_add_assign.test | RUN | 0.715871 | 3.034389 | 2.593161 | 0.003061 | 0.002898 | 0.002770 |
| test_callable.test | RUN | 1.188906 | 5.200158 | 5.615523 | 0.004447 | 0.004573 | 0.004138 |
| test_reference.test | RUN | 0.577620 | 2.186497 | 1.742183 | 0.003096 | 0.002895 | 0.002983 |
| test_construct.test | RUN | 2.451618 | 24.259848 | 16.940468 | 0.004869 | 0.005712 | 0.005310 |
| test_relaxed.test | RUN | 0.507103 | 1.505120 | 1.545423 | 0.002792 | 0.002756 | 0.002580 |
| test_assign.test | RUN | 6.506998 | 76.942112 | 56.505281 | 0.009618 | 0.005467 | 0.005542 |
| test_construct_ref.test | RUN | 0.669233 | 3.727739 | 2.565803 | 0.003362 | 0.003698 | 0.003266 |
| test_construct_cref.test | RUN | 0.769130 | 3.540928 | 3.171942 | 0.003910 | 0.003947 | 0.003658 |
| test_any_cast.test | RUN | 0.609317 | 3.666371 | 2.424478 | 0.003463 | 0.003721 | 0.003291 |
| test_binding_of.test | RUN | 0.480657 | 1.375594 | 1.460643 | 0.002557 | 0.002852 | 0.002341 |
| test_typeid_of.test | RUN | 0.541826 | 2.053635 | 1.670636 | 0.003067 | 0.002915 | 0.002738 |
| test_nested.test | RUN | 0.574380 | 2.007118 | 1.911972 | 0.003064 | 0.002793 | 0.002627 |
| test_less.test | RUN | 0.795234 | 3.914193 | 3.135555 | 0.003432 | 0.003702 | 0.003457 |
| test_equal.test | RUN | 0.746448 | 3.797543 | 2.611470 | 0.003384 | 0.003274 | 0.003385 |
| test_negate.test | RUN | 0.523649 | 1.502392 | 1.538381 | 0.002798 | 0.002581 | 0.002390 |
| test_dereference.test | RUN | 0.541787 | 1.914201 | 1.783536 | 0.002733 | 0.002841 | 0.002733 |
| test_subscript.test | RUN | 0.565290 | 2.183096 | 1.688300 | 0.002561 | 0.002993 | 0.002504 |
| test_forward_iterator.test | RUN | 0.691092 | 2.478238 | 2.268812 | 0.003081 | 0.002819 | 0.002583 |
| test_tuple.test | RUN | 0.581869 | 2.497776 | 1.894857 | 0.003083 | 0.002978 | 0.002596 |
| test_stream.test | RUN | 0.783333 | 4.073928 | 3.105123 | 0.003627 | 0.003888 | 0.003616 |
| test_deduced.test | RUN | 0.516907 | 1.461503 | 1.462606 | 0.002900 | 0.002732 | 0.002641 |
| test_same_type.test | RUN | 0.565201 | 2.031585 | 1.797369 | 0.002580 | 0.002832 | 0.002687 |
| test_member.test | RUN | 0.797447 | 3.998453 | 2.852412 | 0.004178 | 0.004106 | 0.003656 |
| test_null.test | RUN | 0.528199 | 1.935475 | 1.601611 | 0.002600 | 0.003204 | 0.002618 |
| test_free.test | RUN | 0.681525 | 3.324593 | 2.264610 | 0.003263 | 0.003502 | 0.003387 |
| test_is_empty.test | RUN | 0.512155 | 1.637509 | 1.518642 | 0.002721 | 0.002897 | 0.002446 |
| test_dynamic_any_cast.test | RUN | 0.974109 | 4.708007 | 4.359948 | 0.004040 | 0.004180 | 0.003885 |
| test_limits.test | RUN | 0.875021 | 3.240287 | 2.790488 | 0.003094 | 0.002813 | 0.002937 |
| test_param.test | COMPILE | 0.346193 | 0.908239 | 0.953009 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.327902 | 0.711919 | 0.850064 | — | — | — |
| test_sfinae.test | COMPILE | 0.330079 | 0.713719 | 0.867754 | — | — | — |
| test_interface_order.test | COMPILE | 0.334415 | 0.707530 | 0.768170 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.037833 | 0.063267 | 0.069038 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.316419 | 0.649686 | 0.768907 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.317681 | 0.676414 | 0.730477 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.309295 | 0.667593 | 0.772144 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.305600 | 0.656007 | 0.791991 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.307138 | 0.689683 | 0.754139 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.302605 | 0.665996 | 0.761216 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.313839 | 0.668604 | 0.730857 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.327924 | 0.712733 | 0.814946 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.314598 | 0.653612 | 0.757122 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.310218 | 0.667696 | 0.736840 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.315382 | 0.679950 | 0.764626 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.312607 | 0.677519 | 0.781297 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.312265 | 0.708848 | 0.755302 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.311453 | 0.709182 | 0.805052 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.314439 | 0.714976 | 0.796639 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.307300 | 0.683212 | 0.762167 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.315011 | 0.682718 | 0.796750 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.311233 | 0.694448 | 0.796424 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.319983 | 0.693439 | 0.753208 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.320730 | 0.687504 | 0.811518 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.322572 | 0.685822 | 0.802236 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.320628 | 0.688570 | 0.744774 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.258698 | 0.680283 | 0.798426 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.258244 | 0.438605 | 0.652794 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009×† | 0.968×, 1.049× | 0.996× |
| clang | 1.007×† | 1.017×, 0.997× | 1.056× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001796s | 0.001783s | 0.001694s | byte equality observed |
| test_add_assign.test | 10 | 0.001757s | 0.001733s | 0.001694s | byte equality observed |
| test_any_cast.test | 8 | 0.001967s | 0.001947s | 0.001926s | byte equality observed |
| test_assign.test | 4 | 0.005244s | 0.004553s | 0.005222s | byte equality observed |
| test_binding.test | 10 | 0.001636s | 0.001645s | 0.001607s | byte equality observed |
| test_binding_of.test | 10 | 0.001592s | 0.001527s | 0.001600s | byte equality observed |
| test_callable.test | 8 | 0.002394s | 0.002267s | 0.002252s | byte equality observed |
| test_construct.test | 6 | 0.002943s | 0.003037s | 0.002959s | byte equality observed |
| test_construct_cref.test | 8 | 0.002201s | 0.002097s | 0.002038s | byte equality observed |
| test_construct_ref.test | 9 | 0.002028s | 0.001931s | 0.001927s | byte equality observed |
| test_deduced.test | 9 | 0.001585s | 0.001503s | 0.001573s | byte equality observed |
| test_dereference.test | 9 | 0.001701s | 0.001670s | 0.001691s | byte equality observed |
| test_dynamic_any_cast.test | 8 | 0.002190s | 0.002163s | 0.002171s | byte equality observed |
| test_equal.test | 9 | 0.001897s | 0.001827s | 0.001966s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001693s | 0.001646s | 0.001808s | byte equality observed |
| test_free.test | 9 | 0.001927s | 0.001906s | 0.002044s | byte equality observed |
| test_increment.test | 10 | 0.001632s | 0.001598s | 0.001730s | byte equality observed |
| test_is_empty.test | 10 | 0.001635s | 0.001582s | 0.001681s | byte equality observed |
| test_less.test | 9 | 0.002035s | 0.001966s | 0.002124s | byte equality observed |
| test_limits.test | 9 | 0.001705s | 0.001750s | 0.001865s | byte equality observed |
| test_member.test | 8 | 0.002229s | 0.002177s | 0.002400s | byte equality observed |
| test_negate.test | 10 | 0.001556s | 0.001579s | 0.001724s | byte equality observed |
| test_nested.test | 10 | 0.001627s | 0.001557s | 0.001760s | byte equality observed |
| test_null.test | 10 | 0.001662s | 0.001608s | 0.001798s | byte equality observed |
| test_reference.test | 10 | 0.001726s | 0.001641s | 0.001825s | byte equality observed |
| test_relaxed.test | 10 | 0.001606s | 0.001536s | 0.001733s | byte equality observed |
| test_same_type.test | 10 | 0.001660s | 0.001621s | 0.001776s | byte equality observed |
| test_stream.test | 8 | 0.002068s | 0.002157s | 0.002237s | byte equality observed |
| test_subscript.test | 9 | 0.001725s | 0.001679s | 0.001855s | byte equality observed |
| test_tuple.test | 10 | 0.001760s | 0.001659s | 0.001825s | byte equality observed |
| test_typeid_of.test | 10 | 0.001754s | 0.001725s | 0.001870s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
