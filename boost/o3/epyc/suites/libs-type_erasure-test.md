# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.536877 | 2.100443 | 1.917238 | 0.003478 | 0.003604 | 0.003447 |
| test_increment.test | RUN | 0.511295 | 1.525776 | 1.646617 | 0.003265 | 0.003288 | 0.003423 |
| test_add.test | RUN | 0.678089 | 2.411183 | 2.448035 | 0.003866 | 0.003813 | 0.003603 |
| test_add_assign.test | RUN | 0.665995 | 2.599162 | 2.619721 | 0.003851 | 0.003689 | 0.003705 |
| test_callable.test | RUN | 1.060148 | 4.533945 | 5.628017 | 0.006507 | 0.006604 | 0.006419 |
| test_reference.test | RUN | 0.548774 | 1.833017 | 1.753327 | 0.003445 | 0.003618 | 0.003559 |
| test_construct.test | RUN | 2.206494 | 22.102843 | 16.007174 | 0.008402 | 0.006789 | 0.007301 |
| test_relaxed.test | RUN | 0.493775 | 1.312417 | 1.575439 | 0.003262 | 0.003270 | 0.003146 |
| test_assign.test | RUN | 5.559613 | 73.857576 | 57.342526 | 0.011159 | 0.007778 | 0.007853 |
| test_construct_ref.test | RUN | 0.628602 | 3.132493 | 2.541024 | 0.005129 | 0.004393 | 0.004951 |
| test_construct_cref.test | RUN | 0.727552 | 3.023584 | 3.065638 | 0.005055 | 0.005346 | 0.005720 |
| test_any_cast.test | RUN | 0.615465 | 3.074134 | 2.490503 | 0.004336 | 0.004356 | 0.004624 |
| test_binding_of.test | RUN | 0.504692 | 1.164310 | 1.494673 | 0.002968 | 0.003076 | 0.003157 |
| test_typeid_of.test | RUN | 0.536585 | 1.645969 | 1.640595 | 0.003392 | 0.003295 | 0.003612 |
| test_nested.test | RUN | 0.565580 | 1.681824 | 1.857599 | 0.003238 | 0.003283 | 0.003361 |
| test_less.test | RUN | 0.728030 | 3.253225 | 3.122677 | 0.005285 | 0.005020 | 0.004942 |
| test_equal.test | RUN | 0.686444 | 3.127384 | 2.457686 | 0.004169 | 0.004097 | 0.004332 |
| test_negate.test | RUN | 0.513880 | 1.257857 | 1.471952 | 0.002846 | 0.002991 | 0.003120 |
| test_dereference.test | RUN | 0.554468 | 1.682752 | 1.742300 | 0.003488 | 0.003255 | 0.003762 |
| test_subscript.test | RUN | 0.569737 | 1.860243 | 1.935035 | 0.003410 | 0.003484 | 0.003676 |
| test_forward_iterator.test | RUN | 0.656561 | 2.150348 | 2.310818 | 0.003490 | 0.003429 | 0.003410 |
| test_tuple.test | RUN | 0.587300 | 2.163123 | 1.658932 | 0.003589 | 0.003650 | 0.003459 |
| test_stream.test | RUN | 0.743882 | 3.605422 | 3.099216 | 0.005056 | 0.005158 | 0.005331 |
| test_deduced.test | RUN | 0.499288 | 1.331207 | 1.512657 | 0.002920 | 0.003210 | 0.003025 |
| test_same_type.test | RUN | 0.544069 | 1.738276 | 1.601867 | 0.003148 | 0.003294 | 0.003092 |
| test_member.test | RUN | 0.708433 | 3.393905 | 2.967349 | 0.005240 | 0.005458 | 0.005385 |
| test_null.test | RUN | 0.507827 | 1.648794 | 1.339697 | 0.003569 | 0.003397 | 0.003130 |
| test_free.test | RUN | 0.601216 | 2.689687 | 2.262108 | 0.004192 | 0.004196 | 0.004222 |
| test_is_empty.test | RUN | 0.485682 | 1.364386 | 1.256591 | 0.003147 | 0.003144 | 0.002669 |
| test_dynamic_any_cast.test | RUN | 0.868840 | 3.874229 | 4.234211 | 0.004976 | 0.005578 | 0.005508 |
| test_limits.test | RUN | 0.820117 | 2.771776 | 3.000057 | 0.003425 | 0.003298 | 0.003628 |
| test_param.test | COMPILE | 0.331831 | 0.796088 | 0.810896 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.323061 | 0.597484 | 0.784613 | — | — | — |
| test_sfinae.test | COMPILE | 0.324458 | 0.625284 | 0.761711 | — | — | — |
| test_interface_order.test | COMPILE | 0.317143 | 0.593083 | 0.776772 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.040863 | 0.058990 | 0.071643 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.303784 | 0.561057 | 0.715042 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.305268 | 0.578388 | 0.797497 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.299852 | 0.591783 | 0.692954 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.304773 | 0.591174 | 0.807673 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.302878 | 0.543603 | 0.807882 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.291522 | 0.568211 | 0.655223 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.301049 | 0.567914 | 0.829956 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.320329 | 0.528872 | 0.865701 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.299314 | 0.578469 | 0.649332 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.301473 | 0.580691 | 0.806868 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.301151 | 0.535602 | 0.801289 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.307561 | 0.620542 | 0.676620 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.313152 | 0.640682 | 0.820291 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.311218 | 0.583257 | 0.833620 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.311783 | 0.621614 | 0.696966 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.311245 | 0.592177 | 0.712200 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.314442 | 0.599320 | 0.832139 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.313412 | 0.601672 | 0.835847 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.315149 | 0.598767 | 0.699369 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.317351 | 0.572688 | 0.830622 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.308826 | 0.511291 | 0.841339 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.307411 | 0.504456 | 0.703660 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.304438 | 0.456656 | 0.822172 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.278065 | 0.519984 | 0.775281 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.944×† | 0.965×, 0.923× | 1.179× |
| clang | 1.031×† | 1.079×, 0.983× | 0.898× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.002065s | 0.002064s | 0.002233s | byte equality observed |
| test_add_assign.test | 9 | 0.002089s | 0.001997s | 0.002167s | byte equality observed |
| test_any_cast.test | 7 | 0.002365s | 0.002338s | 0.002599s | byte equality observed |
| test_assign.test | 3 | 0.006555s | 0.005535s | 0.006665s | byte equality observed |
| test_binding.test | 9 | 0.001930s | 0.001864s | 0.002095s | byte equality observed |
| test_binding_of.test | 10 | 0.001802s | 0.001736s | 0.001909s | byte equality observed |
| test_callable.test | 6 | 0.003234s | 0.003144s | 0.003312s | byte equality observed |
| test_construct.test | 5 | 0.004171s | 0.004062s | 0.004452s | byte equality observed |
| test_construct_cref.test | 7 | 0.002873s | 0.002837s | 0.003082s | byte equality observed |
| test_construct_ref.test | 7 | 0.002537s | 0.002468s | 0.002709s | byte equality observed |
| test_deduced.test | 10 | 0.001761s | 0.001748s | 0.001828s | byte equality observed |
| test_dereference.test | 9 | 0.001921s | 0.001873s | 0.002015s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002826s | 0.002754s | 0.003014s | byte equality observed |
| test_equal.test | 8 | 0.002416s | 0.002275s | 0.002468s | byte equality observed |
| test_forward_iterator.test | 9 | 0.001990s | 0.001848s | 0.002018s | byte equality observed |
| test_free.test | 8 | 0.002375s | 0.002302s | 0.002492s | byte equality observed |
| test_increment.test | 10 | 0.001850s | 0.001765s | 0.001980s | byte equality observed |
| test_is_empty.test | 10 | 0.001864s | 0.001769s | 0.001976s | byte equality observed |
| test_less.test | 7 | 0.002572s | 0.002496s | 0.002694s | byte equality observed |
| test_limits.test | 8 | 0.002038s | 0.001974s | 0.002139s | byte equality observed |
| test_member.test | 7 | 0.002981s | 0.002891s | 0.003066s | byte equality observed |
| test_negate.test | 10 | 0.001786s | 0.001713s | 0.001845s | byte equality observed |
| test_nested.test | 9 | 0.001830s | 0.001791s | 0.001961s | byte equality observed |
| test_null.test | 10 | 0.001930s | 0.001926s | 0.002098s | byte equality observed |
| test_reference.test | 9 | 0.002002s | 0.001975s | 0.002058s | byte equality observed |
| test_relaxed.test | 10 | 0.001821s | 0.001749s | 0.001935s | byte equality observed |
| test_same_type.test | 9 | 0.001922s | 0.001845s | 0.002050s | byte equality observed |
| test_stream.test | 7 | 0.002717s | 0.002723s | 0.002906s | byte equality observed |
| test_subscript.test | 9 | 0.002023s | 0.001964s | 0.002139s | byte equality observed |
| test_tuple.test | 9 | 0.001955s | 0.001946s | 0.002119s | byte equality observed |
| test_typeid_of.test | 9 | 0.001969s | 0.001966s | 0.002156s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
