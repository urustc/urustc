# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.703673 | 2.831724 | 2.832694 | 0.003694 | 0.003968 | 0.003964 |
| test_increment.test | RUN | 0.680113 | 2.124963 | 2.467456 | 0.003721 | 0.003991 | 0.004099 |
| test_add.test | RUN | 0.915341 | 3.370043 | 3.556112 | 0.004891 | 0.004675 | 0.004566 |
| test_add_assign.test | RUN | 0.897964 | 3.617344 | 3.625481 | 0.004203 | 0.004474 | 0.004739 |
| test_callable.test | RUN | 1.465855 | 6.112386 | 7.856917 | 0.007567 | 0.008513 | 0.007955 |
| test_reference.test | RUN | 0.749211 | 2.486044 | 2.541663 | 0.004815 | 0.004576 | 0.004495 |
| test_construct.test | RUN | 3.086688 | 28.851245 | 22.340742 | 0.011028 | 0.010396 | 0.009488 |
| test_relaxed.test | RUN | 0.663907 | 1.751403 | 2.362807 | 0.004056 | 0.003990 | 0.003956 |
| test_assign.test | RUN | 7.302107 | 89.106278 | 71.803412 | 0.014814 | 0.008770 | 0.009413 |
| test_construct_ref.test | RUN | 0.850928 | 4.308782 | 3.568193 | 0.005622 | 0.005133 | 0.006141 |
| test_construct_cref.test | RUN | 0.989236 | 4.210843 | 4.535452 | 0.006778 | 0.007250 | 0.007334 |
| test_any_cast.test | RUN | 0.817551 | 4.044722 | 3.490225 | 0.005543 | 0.005503 | 0.005818 |
| test_binding_of.test | RUN | 0.686418 | 1.682091 | 2.221263 | 0.003695 | 0.003624 | 0.003834 |
| test_typeid_of.test | RUN | 0.697391 | 2.342618 | 2.537701 | 0.004259 | 0.004197 | 0.004537 |
| test_nested.test | RUN | 0.731060 | 2.282856 | 2.706793 | 0.004149 | 0.004201 | 0.004036 |
| test_less.test | RUN | 0.971231 | 4.527552 | 4.478037 | 0.005472 | 0.005707 | 0.006355 |
| test_equal.test | RUN | 0.892825 | 4.267780 | 3.694175 | 0.005193 | 0.005724 | 0.005751 |
| test_negate.test | RUN | 0.692050 | 1.705319 | 2.303000 | 0.003774 | 0.003361 | 0.003292 |
| test_dereference.test | RUN | 0.736167 | 2.131964 | 2.660845 | 0.004056 | 0.004060 | 0.003638 |
| test_subscript.test | RUN | 0.756389 | 2.364871 | 2.526154 | 0.004316 | 0.003961 | 0.004799 |
| test_forward_iterator.test | RUN | 0.884429 | 2.772682 | 3.144769 | 0.004159 | 0.003609 | 0.004325 |
| test_tuple.test | RUN | 0.766328 | 2.714432 | 2.865820 | 0.004780 | 0.003945 | 0.004103 |
| test_stream.test | RUN | 0.959184 | 4.405014 | 4.283212 | 0.005782 | 0.006073 | 0.005611 |
| test_deduced.test | RUN | 0.661151 | 1.551188 | 2.137472 | 0.003514 | 0.003703 | 0.004053 |
| test_same_type.test | RUN | 0.720334 | 2.216477 | 2.741411 | 0.004298 | 0.004167 | 0.004529 |
| test_member.test | RUN | 0.911231 | 4.597961 | 4.314906 | 0.007182 | 0.007238 | 0.006844 |
| test_null.test | RUN | 0.669693 | 2.262754 | 2.068160 | 0.003976 | 0.004221 | 0.003548 |
| test_free.test | RUN | 0.797292 | 3.560459 | 3.323113 | 0.005739 | 0.004935 | 0.004753 |
| test_is_empty.test | RUN | 0.629081 | 1.867778 | 2.026585 | 0.004178 | 0.003686 | 0.003505 |
| test_dynamic_any_cast.test | RUN | 1.231718 | 5.181895 | 6.118857 | 0.006254 | 0.006233 | 0.006436 |
| test_limits.test | RUN | 1.131814 | 3.682372 | 4.313710 | 0.004320 | 0.004475 | 0.004428 |
| test_param.test | COMPILE | 0.476005 | 1.136825 | 1.347176 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.435776 | 0.833432 | 1.176835 | — | — | — |
| test_sfinae.test | COMPILE | 0.428396 | 0.819060 | 1.151748 | — | — | — |
| test_interface_order.test | COMPILE | 0.426908 | 0.804301 | 1.256659 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.050952 | 0.082628 | 0.086200 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.410575 | 0.796310 | 1.056134 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.414460 | 0.831655 | 1.178431 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.407202 | 0.733412 | 1.142975 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.411776 | 0.816277 | 1.240568 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.401328 | 0.823298 | 1.064136 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.393205 | 0.734348 | 1.200747 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.404184 | 0.820649 | 1.193707 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.429089 | 0.850534 | 1.165290 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.403365 | 0.750205 | 1.176721 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.405781 | 0.818808 | 1.220302 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.408205 | 0.781944 | 1.118821 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.410764 | 0.808341 | 1.229251 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.407363 | 0.820366 | 1.263549 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.416193 | 0.830949 | 1.104346 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.410412 | 0.864706 | 1.252541 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.408336 | 0.753521 | 1.199483 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.414501 | 0.847138 | 1.070681 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.417103 | 0.822179 | 1.277075 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.413164 | 0.766825 | 1.279342 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.419618 | 0.843697 | 1.091423 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.409244 | 0.825013 | 1.271367 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.377913 | 0.808475 | 1.297435 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.376197 | 0.833574 | 1.077790 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.325279 | 0.702046 | 0.900487 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.971× | 0.969×, 0.973× | 1.009× |
| clang | 0.964× | 0.965×, 0.963× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.003114s | 0.002935s | 0.002991s | byte equality observed |
| test_add_assign.test | 7 | 0.003027s | 0.002920s | 0.002922s | byte equality observed |
| test_any_cast.test | 7 | 0.003564s | 0.003499s | 0.003496s | byte equality observed |
| test_assign.test | 3 | 0.011167s | 0.009354s | 0.009981s | byte equality observed |
| test_binding.test | 9 | 0.002773s | 0.002776s | 0.002731s | byte equality observed |
| test_binding_of.test | 9 | 0.002602s | 0.002568s | 0.002478s | byte equality observed |
| test_callable.test | 5 | 0.004765s | 0.004839s | 0.004672s | byte equality observed |
| test_construct.test | 4 | 0.006297s | 0.006245s | 0.006253s | byte equality observed |
| test_construct_cref.test | 6 | 0.004362s | 0.004249s | 0.004259s | byte equality observed |
| test_construct_ref.test | 6 | 0.003738s | 0.003755s | 0.003727s | byte equality observed |
| test_deduced.test | 8 | 0.002644s | 0.002574s | 0.002572s | byte equality observed |
| test_dereference.test | 7 | 0.002843s | 0.002800s | 0.002737s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004111s | 0.004180s | 0.004181s | byte equality observed |
| test_equal.test | 5 | 0.003499s | 0.003419s | 0.003304s | byte equality observed |
| test_forward_iterator.test | 7 | 0.002863s | 0.002781s | 0.002753s | byte equality observed |
| test_free.test | 6 | 0.003488s | 0.003335s | 0.003358s | byte equality observed |
| test_increment.test | 8 | 0.002721s | 0.002653s | 0.002618s | byte equality observed |
| test_is_empty.test | 6 | 0.002765s | 0.002784s | 0.002617s | byte equality observed |
| test_less.test | 6 | 0.003856s | 0.003676s | 0.003734s | byte equality observed |
| test_limits.test | 8 | 0.003015s | 0.002957s | 0.002926s | byte equality observed |
| test_member.test | 6 | 0.004433s | 0.004348s | 0.004307s | byte equality observed |
| test_negate.test | 8 | 0.002588s | 0.002572s | 0.002561s | byte equality observed |
| test_nested.test | 9 | 0.002742s | 0.002644s | 0.002639s | byte equality observed |
| test_null.test | 8 | 0.002888s | 0.002735s | 0.002814s | byte equality observed |
| test_reference.test | 8 | 0.002977s | 0.002974s | 0.002878s | byte equality observed |
| test_relaxed.test | 8 | 0.002664s | 0.002608s | 0.002556s | byte equality observed |
| test_same_type.test | 9 | 0.002847s | 0.002747s | 0.002812s | byte equality observed |
| test_stream.test | 6 | 0.004051s | 0.003970s | 0.003906s | byte equality observed |
| test_subscript.test | 8 | 0.002959s | 0.002901s | 0.002887s | byte equality observed |
| test_tuple.test | 7 | 0.002958s | 0.002894s | 0.002812s | byte equality observed |
| test_typeid_of.test | 5 | 0.002946s | 0.002931s | 0.002820s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
