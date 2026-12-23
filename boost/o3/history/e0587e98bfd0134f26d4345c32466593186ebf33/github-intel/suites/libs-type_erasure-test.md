# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.412215 | 1.789376 | 1.498788 | 0.002026 | 0.002320 | 0.002100 |
| test_increment.test | RUN | 0.394510 | 1.355518 | 1.284709 | 0.001973 | 0.002328 | 0.002197 |
| test_add.test | RUN | 0.513040 | 2.215608 | 1.921779 | 0.002064 | 0.002577 | 0.002301 |
| test_add_assign.test | RUN | 0.524411 | 2.350689 | 1.984300 | 0.001999 | 0.002462 | 0.002098 |
| test_callable.test | RUN | 0.863832 | 4.101323 | 4.358205 | 0.003012 | 0.003447 | 0.003095 |
| test_reference.test | RUN | 0.420085 | 1.630193 | 1.328254 | 0.001907 | 0.002361 | 0.002153 |
| test_construct.test | RUN | 1.905282 | 19.621386 | 13.333642 | 0.003978 | 0.004085 | 0.004092 |
| test_relaxed.test | RUN | 0.394609 | 1.158182 | 1.186899 | 0.001932 | 0.002265 | 0.001985 |
| test_assign.test | RUN | 5.218517 | 64.326468 | 45.809011 | 0.006727 | 0.004104 | 0.004547 |
| test_construct_ref.test | RUN | 0.449499 | 2.856532 | 1.922704 | 0.002746 | 0.002847 | 0.002703 |
| test_construct_cref.test | RUN | 0.593190 | 2.647184 | 2.498017 | 0.003004 | 0.003148 | 0.002914 |
| test_any_cast.test | RUN | 0.496081 | 2.791849 | 1.881949 | 0.002582 | 0.002662 | 0.002614 |
| test_binding_of.test | RUN | 0.370676 | 1.064476 | 1.112369 | 0.002208 | 0.002308 | 0.001977 |
| test_typeid_of.test | RUN | 0.400786 | 1.546946 | 1.314394 | 0.002176 | 0.002258 | 0.002186 |
| test_nested.test | RUN | 0.446584 | 1.507257 | 1.459762 | 0.002221 | 0.002258 | 0.002083 |
| test_less.test | RUN | 0.611499 | 2.952438 | 2.417712 | 0.002970 | 0.002813 | 0.002601 |
| test_equal.test | RUN | 0.536733 | 2.873549 | 1.984447 | 0.002821 | 0.002784 | 0.002387 |
| test_negate.test | RUN | 0.395158 | 1.114499 | 1.158770 | 0.002277 | 0.002422 | 0.001994 |
| test_dereference.test | RUN | 0.428058 | 1.506233 | 1.332031 | 0.002528 | 0.002435 | 0.002070 |
| test_subscript.test | RUN | 0.483521 | 1.638724 | 1.457018 | 0.002513 | 0.002361 | 0.002287 |
| test_forward_iterator.test | RUN | 0.534602 | 1.899869 | 1.596695 | 0.002381 | 0.002358 | 0.002069 |
| test_tuple.test | RUN | 0.465675 | 1.876542 | 1.536870 | 0.002474 | 0.002208 | 0.002292 |
| test_stream.test | RUN | 0.666147 | 3.155470 | 2.429223 | 0.002756 | 0.002744 | 0.002893 |
| test_deduced.test | RUN | 0.396351 | 1.101020 | 1.138532 | 0.002097 | 0.002327 | 0.001991 |
| test_same_type.test | RUN | 0.428628 | 1.429168 | 1.422057 | 0.002379 | 0.002460 | 0.002161 |
| test_member.test | RUN | 0.579809 | 3.064445 | 2.251850 | 0.003094 | 0.003230 | 0.002754 |
| test_null.test | RUN | 0.428295 | 1.449032 | 1.212951 | 0.002378 | 0.002382 | 0.002039 |
| test_free.test | RUN | 0.485115 | 2.495579 | 1.744956 | 0.002641 | 0.002661 | 0.002418 |
| test_is_empty.test | RUN | 0.396574 | 1.217093 | 1.142108 | 0.002216 | 0.002150 | 0.002025 |
| test_dynamic_any_cast.test | RUN | 0.728643 | 3.610546 | 3.287791 | 0.002849 | 0.002939 | 0.002672 |
| test_limits.test | RUN | 0.646499 | 2.503174 | 2.312559 | 0.002318 | 0.002568 | 0.002114 |
| test_param.test | COMPILE | 0.255457 | 0.663568 | 0.721554 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.247057 | 0.519348 | 0.635912 | — | — | — |
| test_sfinae.test | COMPILE | 0.246530 | 0.512172 | 0.641087 | — | — | — |
| test_interface_order.test | COMPILE | 0.243095 | 0.514401 | 0.637221 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.029661 | 0.045257 | 0.053204 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.229011 | 0.503295 | 0.585329 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.232122 | 0.499669 | 0.571922 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.231200 | 0.485438 | 0.592935 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.230213 | 0.492281 | 0.566534 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.227956 | 0.499560 | 0.602785 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.221995 | 0.494922 | 0.583243 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.227932 | 0.499729 | 0.596918 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.242085 | 0.491167 | 0.616778 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.231069 | 0.489671 | 0.587672 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.231043 | 0.487836 | 0.565767 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.229994 | 0.499944 | 0.579456 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.231238 | 0.510046 | 0.603611 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.230125 | 0.534508 | 0.609742 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.231233 | 0.520909 | 0.608675 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.231368 | 0.524948 | 0.621242 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.226452 | 0.509093 | 0.557408 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.231026 | 0.520043 | 0.614087 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.232000 | 0.513860 | 0.624928 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.234138 | 0.519044 | 0.628884 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.231450 | 0.515866 | 0.615711 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.234264 | 0.507087 | 0.621647 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.233105 | 0.522935 | 0.597014 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.216082 | 0.509888 | 0.617261 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.200241 | 0.351320 | 0.462284 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.972× | 0.972×, 0.972× | 0.998× |
| clang | 0.966× | 0.963×, 0.968× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001400s | 0.001376s | 0.001348s | byte equality observed |
| test_add_assign.test | 10 | 0.001382s | 0.001359s | 0.001348s | byte equality observed |
| test_any_cast.test | 10 | 0.001494s | 0.001446s | 0.001460s | byte equality observed |
| test_assign.test | 5 | 0.004018s | 0.003403s | 0.003871s | byte equality observed |
| test_binding.test | 10 | 0.001304s | 0.001305s | 0.001249s | byte equality observed |
| test_binding_of.test | 10 | 0.001257s | 0.001256s | 0.001208s | byte equality observed |
| test_callable.test | 10 | 0.001803s | 0.001762s | 0.001770s | byte equality observed |
| test_construct.test | 8 | 0.002319s | 0.002292s | 0.002294s | byte equality observed |
| test_construct_cref.test | 10 | 0.001672s | 0.001676s | 0.001627s | byte equality observed |
| test_construct_ref.test | 10 | 0.001554s | 0.001537s | 0.001503s | byte equality observed |
| test_deduced.test | 10 | 0.001286s | 0.001250s | 0.001212s | byte equality observed |
| test_dereference.test | 10 | 0.001289s | 0.001286s | 0.001276s | byte equality observed |
| test_dynamic_any_cast.test | 9 | 0.001677s | 0.001642s | 0.001669s | byte equality observed |
| test_equal.test | 10 | 0.001474s | 0.001460s | 0.001434s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001333s | 0.001302s | 0.001250s | byte equality observed |
| test_free.test | 10 | 0.001453s | 0.001430s | 0.001412s | byte equality observed |
| test_increment.test | 10 | 0.001310s | 0.001272s | 0.001241s | byte equality observed |
| test_is_empty.test | 10 | 0.001289s | 0.001274s | 0.001247s | byte equality observed |
| test_less.test | 10 | 0.001529s | 0.001508s | 0.001499s | byte equality observed |
| test_limits.test | 10 | 0.001359s | 0.001358s | 0.001327s | byte equality observed |
| test_member.test | 10 | 0.001684s | 0.001650s | 0.001618s | byte equality observed |
| test_negate.test | 10 | 0.001261s | 0.001247s | 0.001254s | byte equality observed |
| test_nested.test | 10 | 0.001286s | 0.001242s | 0.001216s | byte equality observed |
| test_null.test | 10 | 0.001288s | 0.001271s | 0.001264s | byte equality observed |
| test_reference.test | 10 | 0.001335s | 0.001331s | 0.001262s | byte equality observed |
| test_relaxed.test | 10 | 0.001283s | 0.001255s | 0.001233s | byte equality observed |
| test_same_type.test | 10 | 0.001305s | 0.001279s | 0.001258s | byte equality observed |
| test_stream.test | 10 | 0.001611s | 0.001580s | 0.001571s | byte equality observed |
| test_subscript.test | 10 | 0.001363s | 0.001319s | 0.001307s | byte equality observed |
| test_tuple.test | 9 | 0.001360s | 0.001299s | 0.001283s | byte equality observed |
| test_typeid_of.test | 10 | 0.001348s | 0.001324s | 0.001307s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
