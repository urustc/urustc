# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.409009 | 1.838961 | 1.451024 | 0.001982 | 0.002476 | 0.002002 |
| test_increment.test | RUN | 0.401557 | 1.362620 | 1.266046 | 0.001886 | 0.002430 | 0.001976 |
| test_add.test | RUN | 0.499490 | 2.230337 | 1.882357 | 0.002299 | 0.002577 | 0.002218 |
| test_add_assign.test | RUN | 0.517852 | 2.406895 | 1.968779 | 0.002068 | 0.002470 | 0.002035 |
| test_callable.test | RUN | 0.905836 | 4.125736 | 4.281476 | 0.003018 | 0.003597 | 0.003039 |
| test_reference.test | RUN | 0.405764 | 1.658200 | 1.351792 | 0.001939 | 0.002603 | 0.002148 |
| test_construct.test | RUN | 1.782099 | 20.106768 | 13.015120 | 0.004220 | 0.004244 | 0.003894 |
| test_relaxed.test | RUN | 0.393791 | 1.177463 | 1.179755 | 0.002125 | 0.002226 | 0.001884 |
| test_assign.test | RUN | 5.031685 | 64.392855 | 47.208666 | 0.006843 | 0.004060 | 0.004496 |
| test_construct_ref.test | RUN | 0.500438 | 2.871568 | 1.949262 | 0.002741 | 0.002809 | 0.002618 |
| test_construct_cref.test | RUN | 0.569676 | 2.712747 | 2.420764 | 0.002968 | 0.003427 | 0.003024 |
| test_any_cast.test | RUN | 0.482892 | 2.806574 | 1.916087 | 0.002664 | 0.002849 | 0.002507 |
| test_binding_of.test | RUN | 0.361744 | 1.071865 | 1.119919 | 0.002090 | 0.002412 | 0.001818 |
| test_typeid_of.test | RUN | 0.402954 | 1.569090 | 1.264736 | 0.002274 | 0.002636 | 0.002099 |
| test_nested.test | RUN | 0.434678 | 1.521441 | 1.457990 | 0.002380 | 0.002415 | 0.002010 |
| test_less.test | RUN | 0.618281 | 3.006362 | 2.387499 | 0.002947 | 0.002762 | 0.002452 |
| test_equal.test | RUN | 0.539189 | 2.915383 | 1.983874 | 0.002394 | 0.002824 | 0.002294 |
| test_negate.test | RUN | 0.370182 | 1.125441 | 1.176373 | 0.002148 | 0.002284 | 0.001930 |
| test_dereference.test | RUN | 0.451184 | 1.500249 | 1.383795 | 0.002363 | 0.002286 | 0.002082 |
| test_subscript.test | RUN | 0.431473 | 1.672743 | 1.466282 | 0.002265 | 0.002548 | 0.002038 |
| test_forward_iterator.test | RUN | 0.525582 | 1.864430 | 1.789189 | 0.002392 | 0.002376 | 0.002189 |
| test_tuple.test | RUN | 0.466817 | 1.896097 | 1.543858 | 0.002534 | 0.002377 | 0.002190 |
| test_stream.test | RUN | 0.658330 | 3.156995 | 2.305785 | 0.003197 | 0.002629 | 0.002679 |
| test_deduced.test | RUN | 0.391988 | 1.088418 | 1.156862 | 0.002285 | 0.002241 | 0.001898 |
| test_same_type.test | RUN | 0.475088 | 1.526932 | 1.427595 | 0.002653 | 0.002182 | 0.002176 |
| test_member.test | RUN | 0.581977 | 3.010453 | 2.355093 | 0.003032 | 0.003048 | 0.003012 |
| test_null.test | RUN | 0.398830 | 1.442946 | 1.161518 | 0.002212 | 0.002340 | 0.002215 |
| test_free.test | RUN | 0.517894 | 2.507137 | 1.727623 | 0.002895 | 0.002692 | 0.002288 |
| test_is_empty.test | RUN | 0.378739 | 1.231163 | 1.087760 | 0.002228 | 0.002239 | 0.001904 |
| test_dynamic_any_cast.test | RUN | 0.742896 | 3.632229 | 3.451366 | 0.003063 | 0.003144 | 0.002898 |
| test_limits.test | RUN | 0.650984 | 2.510548 | 2.269764 | 0.002384 | 0.002326 | 0.002247 |
| test_param.test | COMPILE | 0.259465 | 0.676809 | 0.737518 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.246681 | 0.508741 | 0.639722 | — | — | — |
| test_sfinae.test | COMPILE | 0.249673 | 0.523092 | 0.661299 | — | — | — |
| test_interface_order.test | COMPILE | 0.245394 | 0.515087 | 0.637051 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027624 | 0.048055 | 0.051528 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.234920 | 0.501851 | 0.594039 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.234162 | 0.498182 | 0.608141 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.230974 | 0.494832 | 0.577057 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.231593 | 0.489118 | 0.602226 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.230528 | 0.497440 | 0.599899 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.222048 | 0.486899 | 0.552588 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.227890 | 0.496567 | 0.604334 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.242055 | 0.515757 | 0.632861 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.229444 | 0.481094 | 0.596830 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.228477 | 0.467862 | 0.595086 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.228172 | 0.490345 | 0.589162 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.230050 | 0.494565 | 0.579647 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.233643 | 0.533224 | 0.617130 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.231542 | 0.521896 | 0.627121 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.231684 | 0.528482 | 0.619143 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.228102 | 0.500202 | 0.592328 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.230023 | 0.508377 | 0.628763 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.232934 | 0.513038 | 0.600737 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.231179 | 0.519129 | 0.622290 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.233971 | 0.510782 | 0.624684 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.233485 | 0.515478 | 0.635359 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.210083 | 0.511372 | 0.627158 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.194786 | 0.517821 | 0.562420 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.184868 | 0.513845 | 0.590460 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977× | 0.980×, 0.973× | 0.990× |
| clang | 0.974× | 0.972×, 0.977× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001398s | 0.001374s | 0.001353s | byte equality observed |
| test_add_assign.test | 10 | 0.001387s | 0.001347s | 0.001371s | byte equality observed |
| test_any_cast.test | 10 | 0.001502s | 0.001468s | 0.001468s | byte equality observed |
| test_assign.test | 5 | 0.003941s | 0.003386s | 0.003869s | byte equality observed |
| test_binding.test | 10 | 0.001294s | 0.001287s | 0.001244s | byte equality observed |
| test_binding_of.test | 10 | 0.001258s | 0.001229s | 0.001215s | byte equality observed |
| test_callable.test | 10 | 0.001789s | 0.001766s | 0.001760s | byte equality observed |
| test_construct.test | 8 | 0.002289s | 0.002281s | 0.002282s | byte equality observed |
| test_construct_cref.test | 10 | 0.001663s | 0.001675s | 0.001637s | byte equality observed |
| test_construct_ref.test | 10 | 0.001535s | 0.001506s | 0.001499s | byte equality observed |
| test_deduced.test | 10 | 0.001258s | 0.001251s | 0.001237s | byte equality observed |
| test_dereference.test | 10 | 0.001302s | 0.001266s | 0.001285s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001634s | 0.001622s | 0.001621s | byte equality observed |
| test_equal.test | 10 | 0.001475s | 0.001453s | 0.001420s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001302s | 0.001292s | 0.001267s | byte equality observed |
| test_free.test | 10 | 0.001446s | 0.001417s | 0.001418s | byte equality observed |
| test_increment.test | 10 | 0.001286s | 0.001246s | 0.001244s | byte equality observed |
| test_is_empty.test | 10 | 0.001290s | 0.001241s | 0.001267s | byte equality observed |
| test_less.test | 10 | 0.001538s | 0.001514s | 0.001498s | byte equality observed |
| test_limits.test | 10 | 0.001373s | 0.001316s | 0.001351s | byte equality observed |
| test_member.test | 10 | 0.001677s | 0.001663s | 0.001634s | byte equality observed |
| test_negate.test | 10 | 0.001270s | 0.001231s | 0.001216s | byte equality observed |
| test_nested.test | 10 | 0.001272s | 0.001279s | 0.001263s | byte equality observed |
| test_null.test | 10 | 0.001290s | 0.001263s | 0.001258s | byte equality observed |
| test_reference.test | 10 | 0.001323s | 0.001296s | 0.001283s | byte equality observed |
| test_relaxed.test | 10 | 0.001269s | 0.001245s | 0.001202s | byte equality observed |
| test_same_type.test | 10 | 0.001305s | 0.001292s | 0.001275s | byte equality observed |
| test_stream.test | 10 | 0.001590s | 0.001573s | 0.001571s | byte equality observed |
| test_subscript.test | 10 | 0.001336s | 0.001306s | 0.001274s | byte equality observed |
| test_tuple.test | 10 | 0.001312s | 0.001310s | 0.001305s | byte equality observed |
| test_typeid_of.test | 10 | 0.001328s | 0.001323s | 0.001288s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
