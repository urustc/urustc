# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.731981 | 2.880968 | 2.862349 | 0.004737 | 0.004491 | 0.004114 |
| test_increment.test | RUN | 0.707689 | 2.141665 | 2.518456 | 0.004229 | 0.003965 | 0.004082 |
| test_add.test | RUN | 0.894250 | 3.398873 | 3.656486 | 0.004631 | 0.004077 | 0.005248 |
| test_add_assign.test | RUN | 0.983240 | 3.640596 | 3.753884 | 0.004368 | 0.004417 | 0.005089 |
| test_callable.test | RUN | 1.499618 | 6.142483 | 8.197248 | 0.007694 | 0.008336 | 0.008539 |
| test_reference.test | RUN | 0.754364 | 2.564767 | 2.621012 | 0.004440 | 0.004437 | 0.004668 |
| test_construct.test | RUN | 3.156041 | 29.904121 | 23.239481 | 0.011566 | 0.009950 | 0.011329 |
| test_relaxed.test | RUN | 0.685350 | 1.792347 | 2.388098 | 0.003893 | 0.003856 | 0.004286 |
| test_assign.test | RUN | 7.828925 | 97.339735 | 78.180944 | 0.014921 | 0.009237 | 0.009347 |
| test_construct_ref.test | RUN | 0.897366 | 4.392915 | 3.710955 | 0.006005 | 0.005861 | 0.006496 |
| test_construct_cref.test | RUN | 0.985785 | 4.119840 | 4.574125 | 0.006660 | 0.006702 | 0.006997 |
| test_any_cast.test | RUN | 0.827204 | 4.296382 | 3.612732 | 0.005568 | 0.005848 | 0.005932 |
| test_binding_of.test | RUN | 0.708042 | 1.667728 | 2.143961 | 0.003848 | 0.004163 | 0.004060 |
| test_typeid_of.test | RUN | 0.709571 | 2.322786 | 2.478744 | 0.004463 | 0.004410 | 0.004677 |
| test_nested.test | RUN | 0.783561 | 2.315506 | 2.793318 | 0.004144 | 0.003862 | 0.003752 |
| test_less.test | RUN | 0.972963 | 4.526629 | 4.646852 | 0.005761 | 0.005490 | 0.006050 |
| test_equal.test | RUN | 0.946859 | 4.280087 | 3.848328 | 0.005048 | 0.005017 | 0.005209 |
| test_negate.test | RUN | 0.713675 | 1.689387 | 2.276012 | 0.003733 | 0.003745 | 0.003459 |
| test_dereference.test | RUN | 0.757808 | 2.351098 | 2.582540 | 0.003968 | 0.003996 | 0.004447 |
| test_subscript.test | RUN | 0.752222 | 2.635916 | 2.434308 | 0.004037 | 0.004437 | 0.003879 |
| test_forward_iterator.test | RUN | 0.933304 | 2.681148 | 3.354725 | 0.004164 | 0.004029 | 0.004416 |
| test_tuple.test | RUN | 0.804308 | 2.737577 | 3.013787 | 0.004530 | 0.004750 | 0.004165 |
| test_stream.test | RUN | 0.997234 | 4.718576 | 4.433115 | 0.006004 | 0.006221 | 0.006031 |
| test_deduced.test | RUN | 0.697843 | 1.853181 | 2.241318 | 0.003580 | 0.004003 | 0.003954 |
| test_same_type.test | RUN | 0.756031 | 2.320740 | 2.537162 | 0.004073 | 0.004009 | 0.004030 |
| test_member.test | RUN | 1.004055 | 4.523568 | 4.386356 | 0.007421 | 0.006960 | 0.006552 |
| test_null.test | RUN | 0.664288 | 2.274682 | 2.052328 | 0.004085 | 0.004003 | 0.003763 |
| test_free.test | RUN | 0.876026 | 3.704642 | 3.366553 | 0.005616 | 0.004722 | 0.004799 |
| test_is_empty.test | RUN | 0.681807 | 1.803635 | 1.982358 | 0.004152 | 0.003832 | 0.003505 |
| test_dynamic_any_cast.test | RUN | 1.218821 | 5.148897 | 5.752035 | 0.006966 | 0.006897 | 0.006829 |
| test_limits.test | RUN | 1.184900 | 3.827481 | 4.457037 | 0.004628 | 0.004150 | 0.004697 |
| test_param.test | COMPILE | 0.453048 | 1.121407 | 1.289795 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.454674 | 0.839243 | 1.331408 | — | — | — |
| test_sfinae.test | COMPILE | 0.434170 | 0.881779 | 1.356038 | — | — | — |
| test_interface_order.test | COMPILE | 0.448360 | 0.828122 | 1.242107 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.053118 | 0.079730 | 0.104345 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.433059 | 0.814859 | 1.193705 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.439582 | 0.853925 | 1.051393 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.428504 | 0.767530 | 1.221206 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.430629 | 0.822650 | 1.249240 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.428688 | 0.828285 | 1.039352 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.420596 | 0.756872 | 1.176287 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.429047 | 0.810402 | 1.219240 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.444521 | 0.820431 | 1.200072 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.440765 | 0.751812 | 1.181824 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.427204 | 0.799924 | 1.226217 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.430027 | 0.832535 | 1.051028 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.443872 | 0.759898 | 1.240452 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.442494 | 0.872123 | 1.142813 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.443084 | 0.896452 | 1.293208 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.436188 | 0.807781 | 1.263864 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.422472 | 0.825883 | 1.030892 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.431343 | 0.862884 | 1.279476 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.425481 | 0.827992 | 1.243613 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.437424 | 0.838350 | 1.206188 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.434944 | 0.865835 | 1.284619 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.438751 | 0.801961 | 1.243007 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.437270 | 0.851933 | 1.065994 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.346472 | 0.739394 | 1.001444 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.320974 | 0.752577 | 0.905401 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.971× | 0.972×, 0.969× | 0.977× |
| clang | 0.978× | 0.976×, 0.979× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.003122s | 0.003018s | 0.002974s | byte equality observed |
| test_add_assign.test | 7 | 0.003089s | 0.003072s | 0.003048s | byte equality observed |
| test_any_cast.test | 7 | 0.003667s | 0.003501s | 0.003584s | byte equality observed |
| test_assign.test | 3 | 0.010884s | 0.009412s | 0.010208s | byte equality observed |
| test_binding.test | 9 | 0.002876s | 0.002869s | 0.002810s | byte equality observed |
| test_binding_of.test | 9 | 0.002657s | 0.002607s | 0.002582s | byte equality observed |
| test_callable.test | 5 | 0.004949s | 0.004875s | 0.004855s | byte equality observed |
| test_construct.test | 4 | 0.006583s | 0.006484s | 0.006273s | byte equality observed |
| test_construct_cref.test | 6 | 0.004290s | 0.004403s | 0.004325s | byte equality observed |
| test_construct_ref.test | 6 | 0.003917s | 0.003910s | 0.003776s | byte equality observed |
| test_deduced.test | 8 | 0.002683s | 0.002615s | 0.002622s | byte equality observed |
| test_dereference.test | 8 | 0.002889s | 0.002763s | 0.002810s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004337s | 0.004337s | 0.004275s | byte equality observed |
| test_equal.test | 4 | 0.003565s | 0.003503s | 0.003445s | byte equality observed |
| test_forward_iterator.test | 6 | 0.002880s | 0.002884s | 0.002809s | byte equality observed |
| test_free.test | 6 | 0.003460s | 0.003447s | 0.003521s | byte equality observed |
| test_increment.test | 8 | 0.002830s | 0.002747s | 0.002716s | byte equality observed |
| test_is_empty.test | 7 | 0.002742s | 0.002709s | 0.002707s | byte equality observed |
| test_less.test | 6 | 0.003950s | 0.003809s | 0.003844s | byte equality observed |
| test_limits.test | 8 | 0.003087s | 0.002961s | 0.003037s | byte equality observed |
| test_member.test | 5 | 0.004575s | 0.004434s | 0.004534s | byte equality observed |
| test_negate.test | 8 | 0.002662s | 0.002590s | 0.002645s | byte equality observed |
| test_nested.test | 8 | 0.002809s | 0.002758s | 0.002738s | byte equality observed |
| test_null.test | 7 | 0.002928s | 0.002832s | 0.002830s | byte equality observed |
| test_reference.test | 8 | 0.002997s | 0.002952s | 0.002907s | byte equality observed |
| test_relaxed.test | 8 | 0.002759s | 0.002679s | 0.002651s | byte equality observed |
| test_same_type.test | 9 | 0.002917s | 0.002921s | 0.002748s | byte equality observed |
| test_stream.test | 6 | 0.004154s | 0.004120s | 0.004115s | byte equality observed |
| test_subscript.test | 7 | 0.002989s | 0.002979s | 0.002940s | byte equality observed |
| test_tuple.test | 8 | 0.003047s | 0.002999s | 0.002963s | byte equality observed |
| test_typeid_of.test | 7 | 0.003031s | 0.002961s | 0.002995s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
