# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.416435 | 1.565994 | 1.334150 | 0.003298 | 0.003137 | 0.003220 |
| test_increment.test | RUN | 0.397909 | 1.185674 | 1.164084 | 0.002944 | 0.003078 | 0.002847 |
| test_add.test | RUN | 0.536059 | 1.890765 | 1.747658 | 0.003191 | 0.003374 | 0.003320 |
| test_add_assign.test | RUN | 0.528224 | 2.010932 | 1.784881 | 0.003003 | 0.003275 | 0.003107 |
| test_callable.test | RUN | 0.848516 | 3.682113 | 4.194268 | 0.005205 | 0.005505 | 0.005728 |
| test_reference.test | RUN | 0.428853 | 1.446644 | 1.249325 | 0.003444 | 0.003338 | 0.003413 |
| test_construct.test | RUN | 1.622085 | 19.563773 | 12.124337 | 0.007010 | 0.007126 | 0.007057 |
| test_relaxed.test | RUN | 0.386602 | 1.028315 | 1.183371 | 0.003010 | 0.002853 | 0.002908 |
| test_assign.test | RUN | 4.122013 | 56.361140 | 43.338637 | 0.010235 | 0.006721 | 0.007155 |
| test_construct_ref.test | RUN | 0.502658 | 2.552668 | 1.804111 | 0.004368 | 0.004143 | 0.004308 |
| test_construct_cref.test | RUN | 0.554414 | 2.278787 | 2.329312 | 0.004365 | 0.004911 | 0.004901 |
| test_any_cast.test | RUN | 0.467106 | 2.386603 | 1.640928 | 0.003685 | 0.003796 | 0.003989 |
| test_binding_of.test | RUN | 0.377684 | 0.937792 | 1.022830 | 0.002874 | 0.002822 | 0.002894 |
| test_typeid_of.test | RUN | 0.404237 | 1.368617 | 1.165428 | 0.003374 | 0.003358 | 0.003169 |
| test_nested.test | RUN | 0.452216 | 1.249949 | 1.326063 | 0.003114 | 0.003221 | 0.003059 |
| test_less.test | RUN | 0.583004 | 2.612866 | 2.208599 | 0.004484 | 0.004446 | 0.004278 |
| test_equal.test | RUN | 0.535134 | 2.480779 | 1.848882 | 0.003905 | 0.003792 | 0.003839 |
| test_negate.test | RUN | 0.404645 | 0.996857 | 1.038512 | 0.003006 | 0.003063 | 0.002931 |
| test_dereference.test | RUN | 0.442494 | 1.272255 | 1.127070 | 0.003224 | 0.003180 | 0.002923 |
| test_subscript.test | RUN | 0.449381 | 1.445180 | 1.334460 | 0.003182 | 0.003350 | 0.003054 |
| test_forward_iterator.test | RUN | 0.514389 | 1.613259 | 1.472891 | 0.003082 | 0.003062 | 0.003051 |
| test_tuple.test | RUN | 0.455985 | 1.639324 | 1.404060 | 0.003467 | 0.003273 | 0.003254 |
| test_stream.test | RUN | 0.592306 | 2.716088 | 2.270056 | 0.004197 | 0.004512 | 0.004661 |
| test_deduced.test | RUN | 0.379016 | 0.982058 | 0.977974 | 0.002552 | 0.002915 | 0.002919 |
| test_same_type.test | RUN | 0.420170 | 1.318853 | 1.312223 | 0.003055 | 0.002999 | 0.003233 |
| test_member.test | RUN | 0.542054 | 2.552093 | 1.987160 | 0.004556 | 0.004914 | 0.004770 |
| test_null.test | RUN | 0.379627 | 1.196852 | 1.123548 | 0.002946 | 0.003125 | 0.003201 |
| test_free.test | RUN | 0.464601 | 2.141861 | 1.654520 | 0.003788 | 0.003820 | 0.003906 |
| test_is_empty.test | RUN | 0.376216 | 1.077156 | 1.086539 | 0.002620 | 0.003231 | 0.002916 |
| test_dynamic_any_cast.test | RUN | 0.696798 | 3.316635 | 2.799063 | 0.004794 | 0.004762 | 0.004659 |
| test_limits.test | RUN | 0.629127 | 2.294144 | 2.048379 | 0.003112 | 0.003046 | 0.003328 |
| test_param.test | COMPILE | 0.255686 | 0.592480 | 0.664853 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.241097 | 0.453524 | 0.565030 | — | — | — |
| test_sfinae.test | COMPILE | 0.246322 | 0.467768 | 0.590566 | — | — | — |
| test_interface_order.test | COMPILE | 0.247210 | 0.465784 | 0.552497 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.032518 | 0.049729 | 0.056653 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.232837 | 0.458646 | 0.500243 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.231728 | 0.461884 | 0.537734 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.230437 | 0.456171 | 0.538407 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.229660 | 0.451926 | 0.515294 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.233146 | 0.464593 | 0.547485 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.220060 | 0.443448 | 0.542110 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.230519 | 0.464329 | 0.506296 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.240804 | 0.475638 | 0.634172 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.231610 | 0.447882 | 0.591781 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.226372 | 0.414522 | 0.546346 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.228546 | 0.441615 | 0.532631 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.227463 | 0.460322 | 0.553070 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.232851 | 0.454768 | 0.534907 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.229723 | 0.486430 | 0.521043 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.232771 | 0.481619 | 0.583480 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.225682 | 0.446669 | 0.540454 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.232172 | 0.463601 | 0.512232 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.231497 | 0.457341 | 0.571247 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.232747 | 0.454523 | 0.569922 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.234086 | 0.468824 | 0.512208 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.233291 | 0.463306 | 0.622479 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.229477 | 0.458880 | 0.630009 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.200543 | 0.459838 | 0.599196 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.173700 | 0.321318 | 0.375232 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014×† | 0.981×, 1.047× | 0.983× |
| clang | 0.972× | 0.981×, 0.964× | 0.978× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001906s | 0.002008s | 0.001791s | byte equality observed |
| test_add_assign.test | 9 | 0.001853s | 0.001954s | 0.001732s | byte equality observed |
| test_any_cast.test | 9 | 0.002144s | 0.002221s | 0.002028s | byte equality observed |
| test_assign.test | 4 | 0.005419s | 0.005296s | 0.005195s | byte equality observed |
| test_binding.test | 10 | 0.001710s | 0.001809s | 0.001640s | byte equality observed |
| test_binding_of.test | 10 | 0.001554s | 0.001671s | 0.001526s | byte equality observed |
| test_callable.test | 7 | 0.002861s | 0.003002s | 0.002720s | byte equality observed |
| test_construct.test | 6 | 0.003609s | 0.003984s | 0.003547s | byte equality observed |
| test_construct_cref.test | 7 | 0.002535s | 0.002715s | 0.002436s | byte equality observed |
| test_construct_ref.test | 8 | 0.002230s | 0.002368s | 0.002161s | byte equality observed |
| test_deduced.test | 10 | 0.001569s | 0.001682s | 0.001535s | byte equality observed |
| test_dereference.test | 10 | 0.001688s | 0.001831s | 0.001615s | byte equality observed |
| test_dynamic_any_cast.test | 8 | 0.002495s | 0.002708s | 0.002380s | byte equality observed |
| test_equal.test | 9 | 0.002091s | 0.002309s | 0.001978s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001711s | 0.001837s | 0.001630s | byte equality observed |
| test_free.test | 9 | 0.002041s | 0.002178s | 0.001955s | byte equality observed |
| test_increment.test | 10 | 0.001681s | 0.001745s | 0.001552s | byte equality observed |
| test_is_empty.test | 10 | 0.001628s | 0.001723s | 0.001542s | byte equality observed |
| test_less.test | 8 | 0.002293s | 0.002348s | 0.002181s | byte equality observed |
| test_limits.test | 10 | 0.001793s | 0.001824s | 0.001706s | byte equality observed |
| test_member.test | 8 | 0.002614s | 0.002687s | 0.002496s | byte equality observed |
| test_negate.test | 10 | 0.001582s | 0.001634s | 0.001516s | byte equality observed |
| test_nested.test | 10 | 0.001646s | 0.001718s | 0.001562s | byte equality observed |
| test_null.test | 10 | 0.001740s | 0.001789s | 0.001631s | byte equality observed |
| test_reference.test | 10 | 0.001779s | 0.001821s | 0.001679s | byte equality observed |
| test_relaxed.test | 10 | 0.001664s | 0.001688s | 0.001543s | byte equality observed |
| test_same_type.test | 10 | 0.001708s | 0.001772s | 0.001616s | byte equality observed |
| test_stream.test | 8 | 0.002422s | 0.002535s | 0.002305s | byte equality observed |
| test_subscript.test | 10 | 0.001773s | 0.001884s | 0.001668s | byte equality observed |
| test_tuple.test | 10 | 0.001722s | 0.001878s | 0.001649s | byte equality observed |
| test_typeid_of.test | 10 | 0.001760s | 0.001847s | 0.001704s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
