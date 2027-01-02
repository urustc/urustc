# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.430796 | 1.835257 | 1.541880 | 0.002533 | 0.002420 | 0.002236 |
| test_increment.test | RUN | 0.419613 | 1.371931 | 1.304223 | 0.002300 | 0.002324 | 0.002246 |
| test_add.test | RUN | 0.540838 | 2.231248 | 1.944042 | 0.002505 | 0.002472 | 0.002205 |
| test_add_assign.test | RUN | 0.569882 | 2.412741 | 2.062913 | 0.002508 | 0.002564 | 0.002322 |
| test_callable.test | RUN | 0.940377 | 4.165566 | 4.512425 | 0.003441 | 0.003620 | 0.003232 |
| test_reference.test | RUN | 0.439469 | 1.672711 | 1.412639 | 0.002354 | 0.002671 | 0.002240 |
| test_construct.test | RUN | 1.897970 | 21.275501 | 14.016475 | 0.004168 | 0.004420 | 0.004311 |
| test_relaxed.test | RUN | 0.408274 | 1.183460 | 1.242965 | 0.002151 | 0.002225 | 0.002149 |
| test_assign.test | RUN | 5.305555 | 68.076682 | 49.215811 | 0.006981 | 0.004168 | 0.004473 |
| test_construct_ref.test | RUN | 0.537332 | 2.912380 | 2.032013 | 0.002768 | 0.002817 | 0.002770 |
| test_construct_cref.test | RUN | 0.602496 | 2.746586 | 2.567591 | 0.003163 | 0.003347 | 0.002913 |
| test_any_cast.test | RUN | 0.486285 | 2.826639 | 1.963004 | 0.003039 | 0.002887 | 0.002556 |
| test_binding_of.test | RUN | 0.383257 | 1.078647 | 1.151039 | 0.002109 | 0.002114 | 0.002289 |
| test_typeid_of.test | RUN | 0.430231 | 1.510273 | 1.332801 | 0.002478 | 0.002602 | 0.002261 |
| test_nested.test | RUN | 0.452997 | 1.553635 | 1.513053 | 0.002407 | 0.002552 | 0.002247 |
| test_less.test | RUN | 0.607098 | 3.029969 | 2.478506 | 0.002821 | 0.003034 | 0.002774 |
| test_equal.test | RUN | 0.588756 | 2.926425 | 2.089566 | 0.002810 | 0.002899 | 0.002615 |
| test_negate.test | RUN | 0.387031 | 1.154687 | 1.210570 | 0.002497 | 0.002280 | 0.002248 |
| test_dereference.test | RUN | 0.443694 | 1.475723 | 1.392395 | 0.002245 | 0.002335 | 0.002287 |
| test_subscript.test | RUN | 0.487987 | 1.695634 | 1.521042 | 0.002770 | 0.002562 | 0.002519 |
| test_forward_iterator.test | RUN | 0.532867 | 1.895746 | 1.670648 | 0.002599 | 0.002472 | 0.002333 |
| test_tuple.test | RUN | 0.474598 | 1.980672 | 1.598086 | 0.002649 | 0.002643 | 0.002400 |
| test_stream.test | RUN | 0.685276 | 3.232946 | 2.535288 | 0.003419 | 0.003287 | 0.003060 |
| test_deduced.test | RUN | 0.395350 | 1.115698 | 1.169589 | 0.002354 | 0.002496 | 0.002167 |
| test_same_type.test | RUN | 0.450680 | 1.541810 | 1.483182 | 0.002438 | 0.002371 | 0.002084 |
| test_member.test | RUN | 0.591953 | 3.117649 | 2.332704 | 0.003591 | 0.002970 | 0.002970 |
| test_null.test | RUN | 0.428846 | 1.466862 | 1.255120 | 0.002381 | 0.002404 | 0.002285 |
| test_free.test | RUN | 0.507509 | 2.577196 | 1.783147 | 0.002793 | 0.002810 | 0.002639 |
| test_is_empty.test | RUN | 0.382976 | 1.240173 | 1.190434 | 0.002242 | 0.002162 | 0.002336 |
| test_dynamic_any_cast.test | RUN | 0.764191 | 3.691859 | 3.383373 | 0.003087 | 0.003364 | 0.003044 |
| test_limits.test | RUN | 0.673004 | 2.538879 | 2.382462 | 0.002497 | 0.002400 | 0.002540 |
| test_param.test | COMPILE | 0.259482 | 0.675231 | 0.744361 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.256956 | 0.507782 | 0.664647 | — | — | — |
| test_sfinae.test | COMPILE | 0.257291 | 0.522691 | 0.670357 | — | — | — |
| test_interface_order.test | COMPILE | 0.249588 | 0.521398 | 0.655424 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.028197 | 0.043068 | 0.053583 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.236814 | 0.498552 | 0.614365 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.238721 | 0.503993 | 0.582696 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.235346 | 0.499427 | 0.611099 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.235669 | 0.499525 | 0.572732 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.232575 | 0.508828 | 0.603358 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.224369 | 0.503895 | 0.592768 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.233199 | 0.503091 | 0.608754 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.249784 | 0.515362 | 0.604979 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.235984 | 0.490568 | 0.597166 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.235466 | 0.493600 | 0.576062 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.234890 | 0.480118 | 0.606385 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.237650 | 0.511236 | 0.622166 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.239985 | 0.532447 | 0.630527 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.238434 | 0.515154 | 0.633021 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.240133 | 0.529418 | 0.641346 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.239691 | 0.505631 | 0.592163 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.238008 | 0.512380 | 0.604315 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.236700 | 0.517679 | 0.634931 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.238993 | 0.509265 | 0.643607 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.243695 | 0.504465 | 0.632316 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.240634 | 0.523179 | 0.649568 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.239015 | 0.509668 | 0.611631 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.239071 | 0.512771 | 0.633879 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.217376 | 0.473829 | 0.589714 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.976× | 0.976×, 0.976× | 0.990× |
| clang | 0.971× | 0.971×, 0.970× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001405s | 0.001409s | 0.001393s | byte equality observed |
| test_add_assign.test | 10 | 0.001408s | 0.001381s | 0.001368s | byte equality observed |
| test_any_cast.test | 10 | 0.001526s | 0.001512s | 0.001529s | byte equality observed |
| test_assign.test | 5 | 0.004158s | 0.003482s | 0.003972s | byte equality observed |
| test_binding.test | 10 | 0.001312s | 0.001313s | 0.001304s | byte equality observed |
| test_binding_of.test | 10 | 0.001306s | 0.001261s | 0.001266s | byte equality observed |
| test_callable.test | 10 | 0.001865s | 0.001819s | 0.001794s | byte equality observed |
| test_construct.test | 8 | 0.002328s | 0.002339s | 0.002298s | byte equality observed |
| test_construct_cref.test | 10 | 0.001746s | 0.001689s | 0.001668s | byte equality observed |
| test_construct_ref.test | 10 | 0.001580s | 0.001563s | 0.001543s | byte equality observed |
| test_deduced.test | 10 | 0.001304s | 0.001263s | 0.001261s | byte equality observed |
| test_dereference.test | 10 | 0.001336s | 0.001340s | 0.001320s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001735s | 0.001673s | 0.001670s | byte equality observed |
| test_equal.test | 10 | 0.001525s | 0.001486s | 0.001489s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001367s | 0.001335s | 0.001303s | byte equality observed |
| test_free.test | 10 | 0.001507s | 0.001458s | 0.001467s | byte equality observed |
| test_increment.test | 10 | 0.001330s | 0.001329s | 0.001293s | byte equality observed |
| test_is_empty.test | 10 | 0.001329s | 0.001266s | 0.001281s | byte equality observed |
| test_less.test | 10 | 0.001600s | 0.001543s | 0.001563s | byte equality observed |
| test_limits.test | 10 | 0.001414s | 0.001383s | 0.001394s | byte equality observed |
| test_member.test | 10 | 0.001735s | 0.001719s | 0.001685s | byte equality observed |
| test_negate.test | 10 | 0.001300s | 0.001277s | 0.001270s | byte equality observed |
| test_nested.test | 10 | 0.001294s | 0.001327s | 0.001296s | byte equality observed |
| test_null.test | 10 | 0.001326s | 0.001304s | 0.001310s | byte equality observed |
| test_reference.test | 10 | 0.001343s | 0.001354s | 0.001329s | byte equality observed |
| test_relaxed.test | 10 | 0.001314s | 0.001280s | 0.001290s | byte equality observed |
| test_same_type.test | 10 | 0.001351s | 0.001347s | 0.001321s | byte equality observed |
| test_stream.test | 9 | 0.001640s | 0.001620s | 0.001589s | byte equality observed |
| test_subscript.test | 10 | 0.001403s | 0.001360s | 0.001342s | byte equality observed |
| test_tuple.test | 10 | 0.001368s | 0.001325s | 0.001318s | byte equality observed |
| test_typeid_of.test | 10 | 0.001386s | 0.001378s | 0.001364s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
