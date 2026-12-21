# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.419895 | 1.760631 | 1.463317 | 0.002239 | 0.002097 | 0.001939 |
| test_increment.test | RUN | 0.418286 | 1.326166 | 1.275105 | 0.002261 | 0.002347 | 0.001865 |
| test_add.test | RUN | 0.519315 | 2.163708 | 1.921299 | 0.002314 | 0.002472 | 0.002283 |
| test_add_assign.test | RUN | 0.536799 | 2.330332 | 1.969570 | 0.002332 | 0.002230 | 0.002021 |
| test_callable.test | RUN | 0.909124 | 4.018056 | 4.312662 | 0.003546 | 0.003300 | 0.003117 |
| test_reference.test | RUN | 0.407322 | 1.622602 | 1.353147 | 0.002229 | 0.002382 | 0.002099 |
| test_construct.test | RUN | 1.912744 | 19.194912 | 13.150702 | 0.004120 | 0.003913 | 0.004024 |
| test_relaxed.test | RUN | 0.401896 | 1.127803 | 1.185259 | 0.002076 | 0.002177 | 0.001975 |
| test_assign.test | RUN | 5.258205 | 62.556313 | 44.179407 | 0.006725 | 0.004062 | 0.004294 |
| test_construct_ref.test | RUN | 0.509387 | 2.922901 | 1.973304 | 0.002791 | 0.002515 | 0.002381 |
| test_construct_cref.test | RUN | 0.597459 | 2.609792 | 2.477792 | 0.002980 | 0.003031 | 0.002908 |
| test_any_cast.test | RUN | 0.496369 | 2.775763 | 1.907681 | 0.002647 | 0.002938 | 0.002515 |
| test_binding_of.test | RUN | 0.372528 | 1.028011 | 1.101210 | 0.001963 | 0.002056 | 0.002036 |
| test_typeid_of.test | RUN | 0.407524 | 1.563785 | 1.276485 | 0.002115 | 0.002507 | 0.002118 |
| test_nested.test | RUN | 0.445365 | 1.486546 | 1.449343 | 0.002123 | 0.002221 | 0.001915 |
| test_less.test | RUN | 0.622640 | 2.976844 | 2.393498 | 0.002803 | 0.002800 | 0.002547 |
| test_equal.test | RUN | 0.543884 | 2.885127 | 1.949293 | 0.002462 | 0.002629 | 0.002354 |
| test_negate.test | RUN | 0.379296 | 1.117247 | 1.155699 | 0.002322 | 0.002201 | 0.002034 |
| test_dereference.test | RUN | 0.452935 | 1.476479 | 1.389088 | 0.002172 | 0.002296 | 0.002166 |
| test_subscript.test | RUN | 0.448207 | 1.670009 | 1.473665 | 0.002363 | 0.002500 | 0.002246 |
| test_forward_iterator.test | RUN | 0.511285 | 1.869930 | 1.779764 | 0.002374 | 0.002378 | 0.002167 |
| test_tuple.test | RUN | 0.488973 | 1.891945 | 1.550377 | 0.002470 | 0.002305 | 0.002298 |
| test_stream.test | RUN | 0.623225 | 3.194963 | 2.342111 | 0.003028 | 0.002536 | 0.002602 |
| test_deduced.test | RUN | 0.396031 | 1.125705 | 1.149009 | 0.002210 | 0.002281 | 0.001908 |
| test_same_type.test | RUN | 0.465200 | 1.532038 | 1.407467 | 0.002620 | 0.002380 | 0.002138 |
| test_member.test | RUN | 0.577268 | 3.001950 | 2.346166 | 0.003090 | 0.003222 | 0.002982 |
| test_null.test | RUN | 0.399857 | 1.446603 | 1.173651 | 0.002130 | 0.002246 | 0.002154 |
| test_free.test | RUN | 0.515455 | 2.522341 | 1.722246 | 0.002782 | 0.002778 | 0.002311 |
| test_is_empty.test | RUN | 0.373701 | 1.212167 | 1.116827 | 0.002221 | 0.002345 | 0.001908 |
| test_dynamic_any_cast.test | RUN | 0.727333 | 3.670275 | 3.334121 | 0.002935 | 0.003178 | 0.002791 |
| test_limits.test | RUN | 0.647579 | 2.487123 | 2.275923 | 0.002322 | 0.002157 | 0.002046 |
| test_param.test | COMPILE | 0.255207 | 0.679550 | 0.694876 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.247366 | 0.499617 | 0.621455 | — | — | — |
| test_sfinae.test | COMPILE | 0.245089 | 0.528730 | 0.657394 | — | — | — |
| test_interface_order.test | COMPILE | 0.244581 | 0.516768 | 0.646625 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.026509 | 0.046647 | 0.053327 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.240300 | 0.492931 | 0.592291 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.234439 | 0.508662 | 0.590187 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.233567 | 0.496000 | 0.562498 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.227784 | 0.497867 | 0.591286 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.232601 | 0.491057 | 0.590791 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.224474 | 0.481992 | 0.553373 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.231566 | 0.499265 | 0.593705 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.239877 | 0.496336 | 0.624615 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.230760 | 0.481418 | 0.581830 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.232352 | 0.493705 | 0.586436 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.233615 | 0.496601 | 0.564609 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.228039 | 0.498127 | 0.596943 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.233741 | 0.528986 | 0.609110 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.232833 | 0.519737 | 0.606229 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.234232 | 0.520534 | 0.612380 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.226941 | 0.500202 | 0.575891 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.232092 | 0.507697 | 0.588588 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.234867 | 0.513913 | 0.615485 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.235779 | 0.515507 | 0.614751 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.235128 | 0.508278 | 0.615548 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.235784 | 0.516432 | 0.613317 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.238238 | 0.507750 | 0.603059 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.201365 | 0.506534 | 0.409017 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.178629 | 0.488848 | 0.493712 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.979×, 1.000× | 1.006× |
| clang | 0.968× | 0.972×, 0.963× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001405s | 0.001383s | 0.001345s | byte equality observed |
| test_add_assign.test | 10 | 0.001375s | 0.001389s | 0.001347s | byte equality observed |
| test_any_cast.test | 10 | 0.001507s | 0.001486s | 0.001472s | byte equality observed |
| test_assign.test | 5 | 0.004019s | 0.003417s | 0.003820s | byte equality observed |
| test_binding.test | 10 | 0.001279s | 0.001313s | 0.001262s | byte equality observed |
| test_binding_of.test | 10 | 0.001245s | 0.001256s | 0.001205s | byte equality observed |
| test_callable.test | 10 | 0.001815s | 0.001802s | 0.001752s | byte equality observed |
| test_construct.test | 8 | 0.002301s | 0.002345s | 0.002236s | byte equality observed |
| test_construct_cref.test | 10 | 0.001697s | 0.001658s | 0.001603s | byte equality observed |
| test_construct_ref.test | 10 | 0.001532s | 0.001563s | 0.001519s | byte equality observed |
| test_deduced.test | 10 | 0.001264s | 0.001279s | 0.001204s | byte equality observed |
| test_dereference.test | 10 | 0.001302s | 0.001296s | 0.001278s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001669s | 0.001684s | 0.001646s | byte equality observed |
| test_equal.test | 10 | 0.001479s | 0.001462s | 0.001405s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001341s | 0.001302s | 0.001269s | byte equality observed |
| test_free.test | 10 | 0.001426s | 0.001443s | 0.001401s | byte equality observed |
| test_increment.test | 10 | 0.001295s | 0.001304s | 0.001234s | byte equality observed |
| test_is_empty.test | 10 | 0.001299s | 0.001267s | 0.001222s | byte equality observed |
| test_less.test | 10 | 0.001536s | 0.001584s | 0.001505s | byte equality observed |
| test_limits.test | 10 | 0.001384s | 0.001376s | 0.001334s | byte equality observed |
| test_member.test | 10 | 0.001656s | 0.001690s | 0.001599s | byte equality observed |
| test_negate.test | 10 | 0.001267s | 0.001268s | 0.001236s | byte equality observed |
| test_nested.test | 10 | 0.001319s | 0.001289s | 0.001213s | byte equality observed |
| test_null.test | 10 | 0.001318s | 0.001309s | 0.001296s | byte equality observed |
| test_reference.test | 10 | 0.001320s | 0.001309s | 0.001257s | byte equality observed |
| test_relaxed.test | 10 | 0.001265s | 0.001255s | 0.001258s | byte equality observed |
| test_same_type.test | 10 | 0.001315s | 0.001318s | 0.001297s | byte equality observed |
| test_stream.test | 10 | 0.001605s | 0.001610s | 0.001584s | byte equality observed |
| test_subscript.test | 10 | 0.001336s | 0.001349s | 0.001314s | byte equality observed |
| test_tuple.test | 10 | 0.001328s | 0.001340s | 0.001316s | byte equality observed |
| test_typeid_of.test | 10 | 0.001332s | 0.001357s | 0.001278s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
