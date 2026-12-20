# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.727445 | 2.842342 | 2.857621 | 0.003900 | 0.003848 | 0.003912 |
| test_increment.test | RUN | 0.688050 | 2.108888 | 2.509682 | 0.003664 | 0.003869 | 0.004190 |
| test_add.test | RUN | 0.923376 | 3.369206 | 3.635390 | 0.004378 | 0.004897 | 0.004123 |
| test_add_assign.test | RUN | 0.904356 | 3.677402 | 3.739651 | 0.004179 | 0.004699 | 0.003974 |
| test_callable.test | RUN | 1.449910 | 6.160584 | 7.928749 | 0.007784 | 0.008498 | 0.008262 |
| test_reference.test | RUN | 0.742060 | 2.542770 | 2.530044 | 0.004130 | 0.004467 | 0.004328 |
| test_construct.test | RUN | 3.076520 | 29.551942 | 22.420547 | 0.010005 | 0.011182 | 0.010712 |
| test_relaxed.test | RUN | 0.667250 | 1.776225 | 2.311534 | 0.004170 | 0.004029 | 0.004014 |
| test_assign.test | RUN | 7.415274 | 94.288494 | 73.370848 | 0.015121 | 0.008845 | 0.009016 |
| test_construct_ref.test | RUN | 0.866244 | 4.485463 | 3.748943 | 0.005738 | 0.005885 | 0.006316 |
| test_construct_cref.test | RUN | 1.004947 | 4.022119 | 4.616160 | 0.007124 | 0.006469 | 0.007236 |
| test_any_cast.test | RUN | 0.787569 | 4.275801 | 3.505839 | 0.005871 | 0.005398 | 0.005859 |
| test_binding_of.test | RUN | 0.652525 | 1.697731 | 2.124923 | 0.003873 | 0.003863 | 0.003978 |
| test_typeid_of.test | RUN | 0.707980 | 2.398461 | 2.439934 | 0.004356 | 0.004418 | 0.004811 |
| test_nested.test | RUN | 0.735920 | 2.270568 | 2.718889 | 0.004324 | 0.003973 | 0.003977 |
| test_less.test | RUN | 0.976569 | 4.516158 | 4.573980 | 0.006247 | 0.005544 | 0.006275 |
| test_equal.test | RUN | 0.892386 | 4.180881 | 3.587944 | 0.005076 | 0.004981 | 0.005201 |
| test_negate.test | RUN | 0.670617 | 1.681829 | 2.289977 | 0.003787 | 0.003493 | 0.003986 |
| test_dereference.test | RUN | 0.722372 | 2.134795 | 2.607794 | 0.004178 | 0.004015 | 0.004162 |
| test_subscript.test | RUN | 0.760114 | 2.322406 | 2.466079 | 0.004033 | 0.003915 | 0.003733 |
| test_forward_iterator.test | RUN | 0.877545 | 2.811206 | 3.396678 | 0.004023 | 0.003779 | 0.003797 |
| test_tuple.test | RUN | 0.756760 | 2.686536 | 2.966823 | 0.004300 | 0.004365 | 0.004602 |
| test_stream.test | RUN | 1.020934 | 4.370796 | 4.109266 | 0.006399 | 0.005665 | 0.006280 |
| test_deduced.test | RUN | 0.695621 | 1.606631 | 2.271817 | 0.003574 | 0.003309 | 0.002933 |
| test_same_type.test | RUN | 0.719750 | 2.170871 | 2.697111 | 0.003816 | 0.004178 | 0.004292 |
| test_member.test | RUN | 0.971250 | 4.346215 | 4.343422 | 0.008992 | 0.007111 | 0.006843 |
| test_null.test | RUN | 0.692546 | 2.234425 | 2.052838 | 0.003868 | 0.004314 | 0.003582 |
| test_free.test | RUN | 0.827689 | 3.873097 | 3.318811 | 0.005483 | 0.005178 | 0.005546 |
| test_is_empty.test | RUN | 0.662956 | 1.923122 | 2.029626 | 0.003803 | 0.003715 | 0.003672 |
| test_dynamic_any_cast.test | RUN | 1.193175 | 5.079407 | 6.199459 | 0.006975 | 0.006198 | 0.006547 |
| test_limits.test | RUN | 1.103111 | 3.772338 | 4.207774 | 0.004470 | 0.004677 | 0.003843 |
| test_param.test | COMPILE | 0.481382 | 1.095764 | 1.342589 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.452375 | 0.857445 | 1.270897 | — | — | — |
| test_sfinae.test | COMPILE | 0.434916 | 0.899204 | 1.377600 | — | — | — |
| test_interface_order.test | COMPILE | 0.434534 | 0.839054 | 1.131463 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.052894 | 0.081030 | 0.093077 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.414343 | 0.823469 | 1.185560 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.411848 | 0.842041 | 1.175571 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.406694 | 0.817235 | 1.058348 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.405864 | 0.777644 | 1.228998 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.408573 | 0.831531 | 1.223761 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.396428 | 0.733730 | 1.050586 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.407345 | 0.814653 | 1.221291 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.430606 | 0.861809 | 1.167636 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.405112 | 0.739958 | 1.171771 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.402832 | 0.809949 | 1.227863 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.402735 | 0.838035 | 1.068828 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.410665 | 0.757239 | 1.247421 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.408327 | 0.862009 | 1.251719 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.412635 | 0.882663 | 1.191790 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.412932 | 0.806302 | 1.264044 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.409992 | 0.824786 | 1.204715 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.412563 | 0.849164 | 1.081312 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.412119 | 0.816558 | 1.284487 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.414731 | 0.846147 | 1.262263 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.412977 | 0.862792 | 1.096988 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.413960 | 0.794928 | 1.291643 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.412429 | 0.833635 | 1.108578 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.401689 | 0.763548 | 1.271548 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.382099 | 0.715678 | 0.965644 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.976×, 0.964× | 1.013× |
| clang | 0.963× | 0.956×, 0.969× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.003060s | 0.002985s | 0.002965s | byte equality observed |
| test_add_assign.test | 7 | 0.003081s | 0.003063s | 0.002947s | byte equality observed |
| test_any_cast.test | 6 | 0.003591s | 0.003470s | 0.003388s | byte equality observed |
| test_assign.test | 3 | 0.010877s | 0.009428s | 0.010210s | byte equality observed |
| test_binding.test | 9 | 0.002844s | 0.002735s | 0.002726s | byte equality observed |
| test_binding_of.test | 7 | 0.002657s | 0.002450s | 0.002535s | byte equality observed |
| test_callable.test | 5 | 0.004850s | 0.004773s | 0.004703s | byte equality observed |
| test_construct.test | 4 | 0.006409s | 0.006303s | 0.006214s | byte equality observed |
| test_construct_cref.test | 6 | 0.004289s | 0.004269s | 0.004295s | byte equality observed |
| test_construct_ref.test | 6 | 0.003762s | 0.003825s | 0.003715s | byte equality observed |
| test_deduced.test | 7 | 0.002572s | 0.002627s | 0.002574s | byte equality observed |
| test_dereference.test | 7 | 0.002839s | 0.002798s | 0.002744s | byte equality observed |
| test_dynamic_any_cast.test | 5 | 0.004340s | 0.004276s | 0.004229s | byte equality observed |
| test_equal.test | 6 | 0.003514s | 0.003521s | 0.003446s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002882s | 0.002832s | 0.002763s | byte equality observed |
| test_free.test | 7 | 0.003499s | 0.003441s | 0.003353s | byte equality observed |
| test_increment.test | 8 | 0.002768s | 0.002693s | 0.002646s | byte equality observed |
| test_is_empty.test | 8 | 0.002765s | 0.002654s | 0.002638s | byte equality observed |
| test_less.test | 7 | 0.003856s | 0.003699s | 0.003789s | byte equality observed |
| test_limits.test | 8 | 0.003073s | 0.002932s | 0.002929s | byte equality observed |
| test_member.test | 5 | 0.004402s | 0.004399s | 0.004143s | byte equality observed |
| test_negate.test | 8 | 0.002646s | 0.002590s | 0.002532s | byte equality observed |
| test_nested.test | 8 | 0.002725s | 0.002713s | 0.002624s | byte equality observed |
| test_null.test | 8 | 0.002844s | 0.002793s | 0.002767s | byte equality observed |
| test_reference.test | 8 | 0.002972s | 0.002975s | 0.002849s | byte equality observed |
| test_relaxed.test | 8 | 0.002708s | 0.002618s | 0.002577s | byte equality observed |
| test_same_type.test | 7 | 0.002874s | 0.002803s | 0.002762s | byte equality observed |
| test_stream.test | 6 | 0.004068s | 0.004111s | 0.004086s | byte equality observed |
| test_subscript.test | 8 | 0.002969s | 0.002976s | 0.002791s | byte equality observed |
| test_tuple.test | 8 | 0.003034s | 0.002947s | 0.002881s | byte equality observed |
| test_typeid_of.test | 8 | 0.002982s | 0.002973s | 0.002902s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
