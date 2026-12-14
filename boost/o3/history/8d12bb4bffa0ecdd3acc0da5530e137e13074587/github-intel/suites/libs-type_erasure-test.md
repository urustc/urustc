# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.433524 | 1.820496 | 1.504470 | 0.002542 | 0.002234 | 0.002188 |
| test_increment.test | RUN | 0.431522 | 1.377792 | 1.289363 | 0.002187 | 0.002314 | 0.001950 |
| test_add.test | RUN | 0.542402 | 2.247112 | 1.903311 | 0.002316 | 0.002716 | 0.002217 |
| test_add_assign.test | RUN | 0.563015 | 2.395730 | 1.983254 | 0.002987 | 0.002747 | 0.002270 |
| test_callable.test | RUN | 0.936320 | 4.150043 | 4.389858 | 0.003297 | 0.003716 | 0.003388 |
| test_reference.test | RUN | 0.421310 | 1.655254 | 1.347128 | 0.002245 | 0.002581 | 0.002119 |
| test_construct.test | RUN | 2.036192 | 20.557708 | 13.352547 | 0.004285 | 0.004302 | 0.004092 |
| test_relaxed.test | RUN | 0.413463 | 1.181629 | 1.192342 | 0.002278 | 0.002365 | 0.001983 |
| test_assign.test | RUN | 5.316388 | 66.534183 | 47.393852 | 0.006663 | 0.004203 | 0.004489 |
| test_construct_ref.test | RUN | 0.511375 | 2.908277 | 1.934212 | 0.003069 | 0.002901 | 0.002589 |
| test_construct_cref.test | RUN | 0.601503 | 2.714710 | 2.536769 | 0.003173 | 0.003461 | 0.002806 |
| test_any_cast.test | RUN | 0.504404 | 2.852515 | 1.911817 | 0.002742 | 0.002913 | 0.002676 |
| test_binding_of.test | RUN | 0.382307 | 1.084950 | 1.126983 | 0.002165 | 0.002240 | 0.002100 |
| test_typeid_of.test | RUN | 0.420405 | 1.590690 | 1.316241 | 0.002423 | 0.002532 | 0.002079 |
| test_nested.test | RUN | 0.471961 | 1.533949 | 1.472994 | 0.002676 | 0.002449 | 0.002121 |
| test_less.test | RUN | 0.599379 | 3.039433 | 2.434607 | 0.002876 | 0.002987 | 0.002648 |
| test_equal.test | RUN | 0.555832 | 2.904724 | 1.996107 | 0.002635 | 0.003015 | 0.002526 |
| test_negate.test | RUN | 0.415823 | 1.157740 | 1.163531 | 0.002694 | 0.002457 | 0.002043 |
| test_dereference.test | RUN | 0.443772 | 1.494829 | 1.352187 | 0.002277 | 0.002708 | 0.002136 |
| test_subscript.test | RUN | 0.461789 | 1.690144 | 1.472792 | 0.002513 | 0.002625 | 0.002188 |
| test_forward_iterator.test | RUN | 0.551463 | 1.931556 | 1.609794 | 0.002580 | 0.002573 | 0.002247 |
| test_tuple.test | RUN | 0.478081 | 1.893033 | 1.551850 | 0.002737 | 0.002547 | 0.002322 |
| test_stream.test | RUN | 0.623552 | 3.123907 | 2.449838 | 0.002980 | 0.002693 | 0.002902 |
| test_deduced.test | RUN | 0.425430 | 1.112813 | 1.136996 | 0.002567 | 0.002411 | 0.002023 |
| test_same_type.test | RUN | 0.445014 | 1.521903 | 1.432255 | 0.002445 | 0.001992 | 0.002094 |
| test_member.test | RUN | 0.600120 | 3.030229 | 2.353156 | 0.003377 | 0.003193 | 0.003002 |
| test_null.test | RUN | 0.445231 | 1.422277 | 1.186247 | 0.002657 | 0.002474 | 0.001961 |
| test_free.test | RUN | 0.516956 | 2.516738 | 1.690064 | 0.002909 | 0.002761 | 0.002446 |
| test_is_empty.test | RUN | 0.388014 | 1.219564 | 1.144017 | 0.002356 | 0.002229 | 0.001991 |
| test_dynamic_any_cast.test | RUN | 0.757072 | 3.642545 | 3.361177 | 0.003259 | 0.003255 | 0.002777 |
| test_limits.test | RUN | 0.668412 | 2.520926 | 2.317858 | 0.002546 | 0.002247 | 0.002239 |
| test_param.test | COMPILE | 0.262669 | 0.676742 | 0.741158 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.252732 | 0.513598 | 0.643150 | — | — | — |
| test_sfinae.test | COMPILE | 0.258183 | 0.515526 | 0.670000 | — | — | — |
| test_interface_order.test | COMPILE | 0.252198 | 0.518067 | 0.649003 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.028616 | 0.048426 | 0.056466 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.240699 | 0.505012 | 0.610852 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.239419 | 0.502937 | 0.607607 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.234809 | 0.490246 | 0.572863 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.236887 | 0.499591 | 0.600275 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.237512 | 0.490686 | 0.596962 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.231387 | 0.481581 | 0.557379 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.237338 | 0.506674 | 0.599196 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.251279 | 0.513976 | 0.623827 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.238144 | 0.485601 | 0.555992 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.239004 | 0.473976 | 0.602827 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.236161 | 0.492460 | 0.591182 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.239008 | 0.507523 | 0.607562 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.241039 | 0.536267 | 0.616695 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.241873 | 0.522811 | 0.611784 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.241814 | 0.527236 | 0.591471 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.236733 | 0.505956 | 0.573238 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.242933 | 0.519388 | 0.606401 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.242586 | 0.515292 | 0.602671 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.244411 | 0.508190 | 0.616178 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.244258 | 0.518137 | 0.612578 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.245077 | 0.515984 | 0.623045 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.245226 | 0.510961 | 0.623098 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.237450 | 0.423958 | 0.480429 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.237215 | 0.408524 | 0.566593 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.971× | 0.971×, 0.971× | 0.986× |
| clang | 0.964× | 0.961×, 0.967× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001423s | 0.001393s | 0.001382s | byte equality observed |
| test_add_assign.test | 10 | 0.001396s | 0.001363s | 0.001357s | byte equality observed |
| test_any_cast.test | 10 | 0.001542s | 0.001481s | 0.001503s | byte equality observed |
| test_assign.test | 5 | 0.004140s | 0.003394s | 0.003946s | byte equality observed |
| test_binding.test | 10 | 0.001300s | 0.001321s | 0.001238s | byte equality observed |
| test_binding_of.test | 10 | 0.001282s | 0.001257s | 0.001223s | byte equality observed |
| test_callable.test | 9 | 0.001846s | 0.001822s | 0.001790s | byte equality observed |
| test_construct.test | 8 | 0.002347s | 0.002298s | 0.002264s | byte equality observed |
| test_construct_cref.test | 10 | 0.001712s | 0.001697s | 0.001646s | byte equality observed |
| test_construct_ref.test | 10 | 0.001564s | 0.001556s | 0.001498s | byte equality observed |
| test_deduced.test | 10 | 0.001273s | 0.001288s | 0.001240s | byte equality observed |
| test_dereference.test | 10 | 0.001327s | 0.001313s | 0.001285s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001709s | 0.001648s | 0.001658s | byte equality observed |
| test_equal.test | 10 | 0.001485s | 0.001504s | 0.001408s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001354s | 0.001278s | 0.001291s | byte equality observed |
| test_free.test | 10 | 0.001458s | 0.001438s | 0.001397s | byte equality observed |
| test_increment.test | 10 | 0.001324s | 0.001310s | 0.001262s | byte equality observed |
| test_is_empty.test | 10 | 0.001308s | 0.001259s | 0.001247s | byte equality observed |
| test_less.test | 10 | 0.001548s | 0.001531s | 0.001513s | byte equality observed |
| test_limits.test | 10 | 0.001385s | 0.001363s | 0.001344s | byte equality observed |
| test_member.test | 9 | 0.001709s | 0.001710s | 0.001638s | byte equality observed |
| test_negate.test | 10 | 0.001258s | 0.001255s | 0.001245s | byte equality observed |
| test_nested.test | 10 | 0.001284s | 0.001313s | 0.001262s | byte equality observed |
| test_null.test | 10 | 0.001321s | 0.001271s | 0.001273s | byte equality observed |
| test_reference.test | 10 | 0.001329s | 0.001327s | 0.001303s | byte equality observed |
| test_relaxed.test | 10 | 0.001313s | 0.001252s | 0.001235s | byte equality observed |
| test_same_type.test | 10 | 0.001303s | 0.001294s | 0.001279s | byte equality observed |
| test_stream.test | 10 | 0.001638s | 0.001634s | 0.001574s | byte equality observed |
| test_subscript.test | 10 | 0.001360s | 0.001336s | 0.001326s | byte equality observed |
| test_tuple.test | 10 | 0.001352s | 0.001342s | 0.001290s | byte equality observed |
| test_typeid_of.test | 10 | 0.001355s | 0.001341s | 0.001282s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
