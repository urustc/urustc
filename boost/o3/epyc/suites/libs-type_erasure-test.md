# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.399306 | 1.556358 | 1.349159 | 0.003563 | 0.002925 | 0.002796 |
| test_increment.test | RUN | 0.391811 | 1.163718 | 1.101818 | 0.002831 | 0.002645 | 0.003043 |
| test_add.test | RUN | 0.481021 | 1.848892 | 1.669414 | 0.003155 | 0.003106 | 0.002805 |
| test_add_assign.test | RUN | 0.533018 | 1.969411 | 1.716954 | 0.003195 | 0.003093 | 0.002693 |
| test_callable.test | RUN | 0.812890 | 3.487671 | 3.884691 | 0.005627 | 0.005353 | 0.005320 |
| test_reference.test | RUN | 0.405173 | 1.410015 | 1.165651 | 0.003106 | 0.003292 | 0.003151 |
| test_construct.test | RUN | 1.614325 | 18.563427 | 11.214936 | 0.006994 | 0.006778 | 0.006183 |
| test_relaxed.test | RUN | 0.377529 | 1.002310 | 1.029808 | 0.002920 | 0.002882 | 0.002568 |
| test_assign.test | RUN | 3.992944 | 54.337759 | 38.185465 | 0.009902 | 0.006729 | 0.006516 |
| test_construct_ref.test | RUN | 0.483116 | 2.393740 | 1.715990 | 0.004421 | 0.004092 | 0.003833 |
| test_construct_cref.test | RUN | 0.549526 | 2.288596 | 2.167424 | 0.004703 | 0.004740 | 0.004688 |
| test_any_cast.test | RUN | 0.432878 | 2.309523 | 1.594838 | 0.003756 | 0.003912 | 0.003708 |
| test_binding_of.test | RUN | 0.377280 | 0.924176 | 0.965040 | 0.003003 | 0.002678 | 0.002696 |
| test_typeid_of.test | RUN | 0.400182 | 1.229498 | 1.110562 | 0.003304 | 0.003463 | 0.003007 |
| test_nested.test | RUN | 0.440090 | 1.282711 | 1.302898 | 0.003039 | 0.003082 | 0.002829 |
| test_less.test | RUN | 0.564608 | 2.609580 | 2.051136 | 0.004315 | 0.004242 | 0.004027 |
| test_equal.test | RUN | 0.500881 | 2.435973 | 1.779623 | 0.004033 | 0.003839 | 0.003813 |
| test_negate.test | RUN | 0.375010 | 0.977894 | 1.023455 | 0.002854 | 0.002805 | 0.002841 |
| test_dereference.test | RUN | 0.442283 | 1.287021 | 1.210435 | 0.003258 | 0.002909 | 0.002921 |
| test_subscript.test | RUN | 0.437731 | 1.379334 | 1.243848 | 0.003292 | 0.003276 | 0.002876 |
| test_forward_iterator.test | RUN | 0.500393 | 1.583098 | 1.532855 | 0.004507 | 0.003143 | 0.002994 |
| test_tuple.test | RUN | 0.469988 | 1.626183 | 1.347268 | 0.003829 | 0.003217 | 0.003090 |
| test_stream.test | RUN | 0.585111 | 2.846876 | 1.971361 | 0.004313 | 0.004010 | 0.004297 |
| test_deduced.test | RUN | 0.360645 | 1.039580 | 0.987828 | 0.003335 | 0.002949 | 0.002820 |
| test_same_type.test | RUN | 0.418388 | 1.358107 | 1.236325 | 0.003136 | 0.003025 | 0.003031 |
| test_member.test | RUN | 0.510221 | 2.653396 | 1.836353 | 0.004496 | 0.004788 | 0.004496 |
| test_null.test | RUN | 0.380884 | 1.239072 | 1.056889 | 0.002805 | 0.003069 | 0.003002 |
| test_free.test | RUN | 0.462325 | 2.113823 | 1.505113 | 0.003644 | 0.003948 | 0.003637 |
| test_is_empty.test | RUN | 0.360681 | 1.060747 | 0.962039 | 0.002983 | 0.002850 | 0.002745 |
| test_dynamic_any_cast.test | RUN | 0.659395 | 3.209743 | 2.906300 | 0.004287 | 0.004858 | 0.004860 |
| test_limits.test | RUN | 0.606227 | 2.192008 | 2.009964 | 0.003070 | 0.003349 | 0.003073 |
| test_param.test | COMPILE | 0.245205 | 0.580143 | 0.590334 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.237759 | 0.446084 | 0.511127 | — | — | — |
| test_sfinae.test | COMPILE | 0.239452 | 0.457973 | 0.559295 | — | — | — |
| test_interface_order.test | COMPILE | 0.239429 | 0.474108 | 0.558111 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.031272 | 0.049844 | 0.053492 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.226532 | 0.459511 | 0.513958 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.226597 | 0.481631 | 0.475287 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.229046 | 0.479871 | 0.512971 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.237056 | 0.475010 | 0.529143 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.228093 | 0.469650 | 0.470972 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.227657 | 0.454662 | 0.509919 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.227243 | 0.472639 | 0.514401 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.252352 | 0.485176 | 0.572733 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.226243 | 0.443215 | 0.514305 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.230456 | 0.451220 | 0.489736 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.226214 | 0.410285 | 0.506416 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.229405 | 0.447880 | 0.520329 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.234649 | 0.494823 | 0.493848 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.233764 | 0.463568 | 0.530870 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.233668 | 0.485744 | 0.538298 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.228066 | 0.472387 | 0.478501 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.232251 | 0.450770 | 0.536606 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.231439 | 0.464379 | 0.522499 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.232605 | 0.466784 | 0.533811 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.233792 | 0.455673 | 0.527343 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.232329 | 0.448841 | 0.533545 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.233238 | 0.457307 | 0.491362 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.229540 | 0.461731 | 0.538253 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.193983 | 0.370384 | 0.446269 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.972×† | 0.940×, 1.003× | 0.974× |
| clang | 0.970× | 0.984×, 0.956× | 1.022× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001800s | 0.001746s | 0.001745s | byte equality observed |
| test_add_assign.test | 10 | 0.001764s | 0.001743s | 0.001717s | byte equality observed |
| test_any_cast.test | 9 | 0.002048s | 0.002045s | 0.002016s | byte equality observed |
| test_assign.test | 4 | 0.005122s | 0.004778s | 0.004941s | byte equality observed |
| test_binding.test | 10 | 0.001645s | 0.001625s | 0.001608s | byte equality observed |
| test_binding_of.test | 10 | 0.001526s | 0.001518s | 0.001487s | byte equality observed |
| test_callable.test | 7 | 0.002750s | 0.002746s | 0.002705s | byte equality observed |
| test_construct.test | 5 | 0.003609s | 0.003535s | 0.003519s | byte equality observed |
| test_construct_cref.test | 8 | 0.002466s | 0.002468s | 0.002445s | byte equality observed |
| test_construct_ref.test | 8 | 0.002176s | 0.002125s | 0.002126s | byte equality observed |
| test_deduced.test | 10 | 0.001548s | 0.001510s | 0.001533s | byte equality observed |
| test_dereference.test | 10 | 0.001639s | 0.001637s | 0.001623s | byte equality observed |
| test_dynamic_any_cast.test | 4 | 0.002425s | 0.002379s | 0.002418s | byte equality observed |
| test_equal.test | 9 | 0.001996s | 0.001937s | 0.001980s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001652s | 0.001629s | 0.001585s | byte equality observed |
| test_free.test | 9 | 0.001993s | 0.001979s | 0.001989s | byte equality observed |
| test_increment.test | 10 | 0.001627s | 0.001591s | 0.001528s | byte equality observed |
| test_is_empty.test | 10 | 0.001600s | 0.001542s | 0.001564s | byte equality observed |
| test_less.test | 8 | 0.002209s | 0.002215s | 0.002154s | byte equality observed |
| test_limits.test | 10 | 0.001766s | 0.001713s | 0.001704s | byte equality observed |
| test_member.test | 7 | 0.002541s | 0.002542s | 0.002461s | byte equality observed |
| test_negate.test | 10 | 0.001550s | 0.001497s | 0.001486s | byte equality observed |
| test_nested.test | 10 | 0.001616s | 0.001550s | 0.001550s | byte equality observed |
| test_null.test | 10 | 0.001697s | 0.001596s | 0.001587s | byte equality observed |
| test_reference.test | 10 | 0.001728s | 0.001671s | 0.001667s | byte equality observed |
| test_relaxed.test | 10 | 0.001642s | 0.001502s | 0.001507s | byte equality observed |
| test_same_type.test | 10 | 0.001703s | 0.001636s | 0.001621s | byte equality observed |
| test_stream.test | 7 | 0.002339s | 0.002286s | 0.002285s | byte equality observed |
| test_subscript.test | 10 | 0.001693s | 0.001647s | 0.001677s | byte equality observed |
| test_tuple.test | 10 | 0.001764s | 0.001678s | 0.001669s | byte equality observed |
| test_typeid_of.test | 10 | 0.001709s | 0.001681s | 0.001721s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
