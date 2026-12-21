# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.426673 | 1.793542 | 1.470134 | 0.002376 | 0.002087 | 0.001858 |
| test_increment.test | RUN | 0.418047 | 1.364071 | 1.281075 | 0.002356 | 0.002204 | 0.001915 |
| test_add.test | RUN | 0.519831 | 2.197659 | 1.874440 | 0.002298 | 0.002430 | 0.002061 |
| test_add_assign.test | RUN | 0.534781 | 2.336130 | 1.986809 | 0.002428 | 0.002302 | 0.002127 |
| test_callable.test | RUN | 0.913423 | 4.056160 | 4.320871 | 0.003238 | 0.003363 | 0.002974 |
| test_reference.test | RUN | 0.414715 | 1.637377 | 1.344653 | 0.002273 | 0.002318 | 0.001883 |
| test_construct.test | RUN | 1.904229 | 19.210060 | 13.200032 | 0.004245 | 0.004352 | 0.004012 |
| test_relaxed.test | RUN | 0.406622 | 1.160739 | 1.176557 | 0.002090 | 0.002294 | 0.001890 |
| test_assign.test | RUN | 5.317013 | 62.929163 | 44.508781 | 0.006910 | 0.003932 | 0.004403 |
| test_construct_ref.test | RUN | 0.510467 | 2.860423 | 1.950865 | 0.002805 | 0.002800 | 0.002642 |
| test_construct_cref.test | RUN | 0.592319 | 2.663386 | 2.419689 | 0.002935 | 0.002931 | 0.002750 |
| test_any_cast.test | RUN | 0.488113 | 2.812665 | 1.910717 | 0.002272 | 0.002751 | 0.002340 |
| test_binding_of.test | RUN | 0.376472 | 1.073998 | 1.109869 | 0.001941 | 0.002184 | 0.001825 |
| test_typeid_of.test | RUN | 0.422313 | 1.543355 | 1.286251 | 0.002086 | 0.002398 | 0.002038 |
| test_nested.test | RUN | 0.448897 | 1.517965 | 1.442609 | 0.001973 | 0.002120 | 0.001707 |
| test_less.test | RUN | 0.628011 | 2.951170 | 2.431139 | 0.002730 | 0.002685 | 0.002610 |
| test_equal.test | RUN | 0.547164 | 2.834415 | 1.952015 | 0.002861 | 0.002735 | 0.002335 |
| test_negate.test | RUN | 0.387589 | 1.133159 | 1.162920 | 0.002216 | 0.002191 | 0.001871 |
| test_dereference.test | RUN | 0.436999 | 1.504710 | 1.344319 | 0.002051 | 0.002285 | 0.002031 |
| test_subscript.test | RUN | 0.475069 | 1.691713 | 1.468657 | 0.002283 | 0.002372 | 0.002063 |
| test_forward_iterator.test | RUN | 0.520159 | 1.882765 | 1.582305 | 0.002287 | 0.002483 | 0.002232 |
| test_tuple.test | RUN | 0.470468 | 1.925352 | 1.536801 | 0.002312 | 0.002360 | 0.002124 |
| test_stream.test | RUN | 0.666579 | 3.091986 | 2.337011 | 0.003095 | 0.002829 | 0.002687 |
| test_deduced.test | RUN | 0.391163 | 1.127082 | 1.164275 | 0.002445 | 0.002188 | 0.001927 |
| test_same_type.test | RUN | 0.440513 | 1.533065 | 1.394866 | 0.002462 | 0.002292 | 0.002049 |
| test_member.test | RUN | 0.592741 | 3.031692 | 2.216687 | 0.003231 | 0.002752 | 0.002710 |
| test_null.test | RUN | 0.423019 | 1.460165 | 1.224926 | 0.002315 | 0.002067 | 0.002100 |
| test_free.test | RUN | 0.501895 | 2.509207 | 1.738748 | 0.002712 | 0.002410 | 0.002396 |
| test_is_empty.test | RUN | 0.379556 | 1.212394 | 1.101598 | 0.002236 | 0.002143 | 0.001843 |
| test_dynamic_any_cast.test | RUN | 0.750447 | 3.646724 | 3.392418 | 0.002562 | 0.003110 | 0.002842 |
| test_limits.test | RUN | 0.661119 | 2.503910 | 2.198042 | 0.002405 | 0.002326 | 0.002331 |
| test_param.test | COMPILE | 0.262846 | 0.687481 | 0.739938 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.253568 | 0.512093 | 0.667104 | — | — | — |
| test_sfinae.test | COMPILE | 0.257446 | 0.532351 | 0.654269 | — | — | — |
| test_interface_order.test | COMPILE | 0.242388 | 0.518346 | 0.606074 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.028350 | 0.047019 | 0.054437 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.239739 | 0.496769 | 0.589753 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.238478 | 0.510049 | 0.601193 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.236699 | 0.493369 | 0.566452 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.231819 | 0.507016 | 0.595516 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.233905 | 0.479517 | 0.594995 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.227683 | 0.491126 | 0.552327 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.236110 | 0.499543 | 0.596007 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.243996 | 0.514971 | 0.625775 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.234736 | 0.471398 | 0.573870 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.233249 | 0.505160 | 0.593313 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.235762 | 0.490504 | 0.592521 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.232780 | 0.506441 | 0.569381 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.240839 | 0.531890 | 0.615792 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.239344 | 0.526319 | 0.602081 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.244515 | 0.524081 | 0.613797 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.235835 | 0.514656 | 0.578643 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.246137 | 0.509057 | 0.580300 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.246362 | 0.507453 | 0.610989 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.248626 | 0.513750 | 0.618756 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.244093 | 0.508296 | 0.617617 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.246298 | 0.508407 | 0.615775 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.245576 | 0.509453 | 0.626623 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.225137 | 0.360587 | 0.586653 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.182877 | 0.475236 | 0.522748 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.982× | 0.982×, 0.983× | 1.003× |
| clang | 0.965× | 0.968×, 0.962× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001406s | 0.001378s | 0.001356s | byte equality observed |
| test_add_assign.test | 10 | 0.001402s | 0.001401s | 0.001347s | byte equality observed |
| test_any_cast.test | 10 | 0.001528s | 0.001471s | 0.001476s | byte equality observed |
| test_assign.test | 5 | 0.004048s | 0.003476s | 0.003896s | byte equality observed |
| test_binding.test | 10 | 0.001312s | 0.001288s | 0.001278s | byte equality observed |
| test_binding_of.test | 10 | 0.001295s | 0.001240s | 0.001239s | byte equality observed |
| test_callable.test | 10 | 0.001813s | 0.001824s | 0.001783s | byte equality observed |
| test_construct.test | 8 | 0.002307s | 0.002330s | 0.002285s | byte equality observed |
| test_construct_cref.test | 10 | 0.001684s | 0.001691s | 0.001674s | byte equality observed |
| test_construct_ref.test | 10 | 0.001571s | 0.001537s | 0.001510s | byte equality observed |
| test_deduced.test | 10 | 0.001280s | 0.001251s | 0.001230s | byte equality observed |
| test_dereference.test | 10 | 0.001336s | 0.001290s | 0.001289s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001667s | 0.001682s | 0.001638s | byte equality observed |
| test_equal.test | 10 | 0.001497s | 0.001489s | 0.001437s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001341s | 0.001317s | 0.001254s | byte equality observed |
| test_free.test | 10 | 0.001473s | 0.001464s | 0.001404s | byte equality observed |
| test_increment.test | 10 | 0.001316s | 0.001299s | 0.001290s | byte equality observed |
| test_is_empty.test | 10 | 0.001299s | 0.001303s | 0.001277s | byte equality observed |
| test_less.test | 10 | 0.001567s | 0.001546s | 0.001512s | byte equality observed |
| test_limits.test | 10 | 0.001375s | 0.001387s | 0.001344s | byte equality observed |
| test_member.test | 9 | 0.001704s | 0.001675s | 0.001637s | byte equality observed |
| test_negate.test | 10 | 0.001255s | 0.001270s | 0.001237s | byte equality observed |
| test_nested.test | 10 | 0.001260s | 0.001266s | 0.001228s | byte equality observed |
| test_null.test | 10 | 0.001310s | 0.001297s | 0.001281s | byte equality observed |
| test_reference.test | 10 | 0.001344s | 0.001323s | 0.001298s | byte equality observed |
| test_relaxed.test | 10 | 0.001318s | 0.001277s | 0.001224s | byte equality observed |
| test_same_type.test | 10 | 0.001319s | 0.001301s | 0.001305s | byte equality observed |
| test_stream.test | 8 | 0.001631s | 0.001627s | 0.001573s | byte equality observed |
| test_subscript.test | 10 | 0.001360s | 0.001334s | 0.001369s | byte equality observed |
| test_tuple.test | 10 | 0.001342s | 0.001292s | 0.001290s | byte equality observed |
| test_typeid_of.test | 10 | 0.001370s | 0.001347s | 0.001308s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
