# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.409503 | 1.771846 | 1.492057 | 0.002221 | 0.002092 | 0.002164 |
| test_increment.test | RUN | 0.392759 | 1.331251 | 1.263228 | 0.002182 | 0.002151 | 0.002001 |
| test_add.test | RUN | 0.513087 | 2.153302 | 1.900993 | 0.002396 | 0.002332 | 0.002127 |
| test_add_assign.test | RUN | 0.516112 | 2.311738 | 2.002226 | 0.002410 | 0.002329 | 0.002122 |
| test_callable.test | RUN | 0.861350 | 3.946820 | 4.332812 | 0.003129 | 0.003207 | 0.003099 |
| test_reference.test | RUN | 0.413092 | 1.604476 | 1.362350 | 0.002196 | 0.002196 | 0.002153 |
| test_construct.test | RUN | 1.961250 | 18.279579 | 13.198144 | 0.004197 | 0.004068 | 0.004150 |
| test_relaxed.test | RUN | 0.383865 | 1.119416 | 1.200340 | 0.001878 | 0.002222 | 0.002137 |
| test_assign.test | RUN | 5.043508 | 61.096756 | 45.868623 | 0.006548 | 0.003966 | 0.004487 |
| test_construct_ref.test | RUN | 0.489681 | 2.898307 | 1.974452 | 0.002593 | 0.002707 | 0.002447 |
| test_construct_cref.test | RUN | 0.560998 | 2.582602 | 2.482921 | 0.002771 | 0.003021 | 0.002800 |
| test_any_cast.test | RUN | 0.473770 | 2.724682 | 1.905660 | 0.002547 | 0.002781 | 0.002494 |
| test_binding_of.test | RUN | 0.365447 | 1.027813 | 1.118782 | 0.001894 | 0.002038 | 0.002071 |
| test_typeid_of.test | RUN | 0.410504 | 1.520697 | 1.292353 | 0.002572 | 0.002186 | 0.002049 |
| test_nested.test | RUN | 0.437895 | 1.464451 | 1.469564 | 0.002192 | 0.002213 | 0.001984 |
| test_less.test | RUN | 0.568680 | 2.890206 | 2.444967 | 0.002604 | 0.002583 | 0.002672 |
| test_equal.test | RUN | 0.558244 | 2.767541 | 2.033379 | 0.002723 | 0.002554 | 0.002389 |
| test_negate.test | RUN | 0.375630 | 1.105760 | 1.181785 | 0.001985 | 0.001765 | 0.002103 |
| test_dereference.test | RUN | 0.416282 | 1.459965 | 1.416079 | 0.002186 | 0.002249 | 0.002133 |
| test_subscript.test | RUN | 0.455243 | 1.645820 | 1.493495 | 0.002342 | 0.002177 | 0.002188 |
| test_forward_iterator.test | RUN | 0.506432 | 1.843952 | 1.789236 | 0.002204 | 0.002202 | 0.002173 |
| test_tuple.test | RUN | 0.450877 | 1.882014 | 1.443382 | 0.002135 | 0.002222 | 0.002138 |
| test_stream.test | RUN | 0.634689 | 3.023948 | 2.418429 | 0.002831 | 0.002651 | 0.002593 |
| test_deduced.test | RUN | 0.372984 | 1.108556 | 1.159659 | 0.002066 | 0.002142 | 0.001951 |
| test_same_type.test | RUN | 0.420227 | 1.488392 | 1.353303 | 0.002083 | 0.002116 | 0.002024 |
| test_member.test | RUN | 0.565517 | 2.936347 | 2.310372 | 0.002880 | 0.002805 | 0.002640 |
| test_null.test | RUN | 0.418620 | 1.418954 | 1.226632 | 0.002406 | 0.001948 | 0.002203 |
| test_free.test | RUN | 0.478226 | 2.478615 | 1.630392 | 0.002382 | 0.002540 | 0.002333 |
| test_is_empty.test | RUN | 0.366775 | 1.163167 | 1.154631 | 0.002141 | 0.002104 | 0.002023 |
| test_dynamic_any_cast.test | RUN | 0.722034 | 3.515093 | 3.246539 | 0.002746 | 0.002740 | 0.002773 |
| test_limits.test | RUN | 0.633068 | 2.438258 | 2.259617 | 0.002290 | 0.002348 | 0.002104 |
| test_param.test | COMPILE | 0.250592 | 0.671134 | 0.730512 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.242546 | 0.507690 | 0.629624 | — | — | — |
| test_sfinae.test | COMPILE | 0.244368 | 0.518052 | 0.645510 | — | — | — |
| test_interface_order.test | COMPILE | 0.232363 | 0.502799 | 0.619945 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027272 | 0.047321 | 0.051920 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.227498 | 0.487254 | 0.586915 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.227873 | 0.491834 | 0.597145 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.228661 | 0.480777 | 0.585971 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.226668 | 0.479866 | 0.558015 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.223085 | 0.487918 | 0.582153 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.214248 | 0.477409 | 0.549074 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.225207 | 0.498836 | 0.593235 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.239923 | 0.488528 | 0.620496 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.220052 | 0.481090 | 0.578084 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.224333 | 0.481384 | 0.586949 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.225854 | 0.483371 | 0.581529 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.224814 | 0.492040 | 0.568315 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.226342 | 0.520188 | 0.607500 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.227852 | 0.519663 | 0.605280 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.229291 | 0.507295 | 0.602778 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.223862 | 0.500652 | 0.577412 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.228120 | 0.504816 | 0.608835 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.229832 | 0.494672 | 0.578721 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.231756 | 0.506148 | 0.618534 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.226376 | 0.492498 | 0.608305 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.231555 | 0.493285 | 0.624881 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.229575 | 0.505406 | 0.615699 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.212917 | 0.489296 | 0.596208 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.176345 | 0.355386 | 0.405911 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.968× | 0.970×, 0.966× | 0.999× |
| clang | 0.960× | 0.961×, 0.959× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001398s | 0.001356s | 0.001327s | byte equality observed |
| test_add_assign.test | 10 | 0.001393s | 0.001352s | 0.001376s | byte equality observed |
| test_any_cast.test | 10 | 0.001533s | 0.001497s | 0.001458s | byte equality observed |
| test_assign.test | 5 | 0.004054s | 0.003319s | 0.003860s | byte equality observed |
| test_binding.test | 10 | 0.001311s | 0.001288s | 0.001250s | byte equality observed |
| test_binding_of.test | 10 | 0.001274s | 0.001232s | 0.001232s | byte equality observed |
| test_callable.test | 8 | 0.001837s | 0.001782s | 0.001776s | byte equality observed |
| test_construct.test | 7 | 0.002378s | 0.002316s | 0.002216s | byte equality observed |
| test_construct_cref.test | 10 | 0.001687s | 0.001671s | 0.001656s | byte equality observed |
| test_construct_ref.test | 10 | 0.001569s | 0.001539s | 0.001529s | byte equality observed |
| test_deduced.test | 10 | 0.001258s | 0.001263s | 0.001233s | byte equality observed |
| test_dereference.test | 10 | 0.001315s | 0.001279s | 0.001268s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001677s | 0.001654s | 0.001644s | byte equality observed |
| test_equal.test | 10 | 0.001487s | 0.001471s | 0.001400s | byte equality observed |
| test_forward_iterator.test | 6 | 0.001315s | 0.001278s | 0.001262s | byte equality observed |
| test_free.test | 10 | 0.001461s | 0.001442s | 0.001399s | byte equality observed |
| test_increment.test | 10 | 0.001299s | 0.001271s | 0.001253s | byte equality observed |
| test_is_empty.test | 10 | 0.001319s | 0.001272s | 0.001240s | byte equality observed |
| test_less.test | 10 | 0.001573s | 0.001521s | 0.001511s | byte equality observed |
| test_limits.test | 10 | 0.001390s | 0.001365s | 0.001314s | byte equality observed |
| test_member.test | 10 | 0.001687s | 0.001677s | 0.001665s | byte equality observed |
| test_negate.test | 10 | 0.001275s | 0.001254s | 0.001226s | byte equality observed |
| test_nested.test | 10 | 0.001283s | 0.001257s | 0.001244s | byte equality observed |
| test_null.test | 10 | 0.001311s | 0.001295s | 0.001256s | byte equality observed |
| test_reference.test | 10 | 0.001321s | 0.001299s | 0.001278s | byte equality observed |
| test_relaxed.test | 10 | 0.001302s | 0.001266s | 0.001222s | byte equality observed |
| test_same_type.test | 10 | 0.001311s | 0.001270s | 0.001297s | byte equality observed |
| test_stream.test | 10 | 0.001634s | 0.001577s | 0.001567s | byte equality observed |
| test_subscript.test | 10 | 0.001348s | 0.001356s | 0.001290s | byte equality observed |
| test_tuple.test | 10 | 0.001346s | 0.001368s | 0.001286s | byte equality observed |
| test_typeid_of.test | 10 | 0.001343s | 0.001347s | 0.001335s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
