# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.418237 | 1.780091 | 1.456412 | 0.002304 | 0.002336 | 0.002020 |
| test_increment.test | RUN | 0.394361 | 1.344034 | 1.268891 | 0.002145 | 0.002120 | 0.001986 |
| test_add.test | RUN | 0.501851 | 2.156547 | 1.876282 | 0.002353 | 0.002484 | 0.002124 |
| test_add_assign.test | RUN | 0.533093 | 2.330056 | 1.958254 | 0.002340 | 0.002367 | 0.002108 |
| test_callable.test | RUN | 0.859706 | 4.035538 | 4.260618 | 0.003180 | 0.003373 | 0.003137 |
| test_reference.test | RUN | 0.412772 | 1.646235 | 1.318270 | 0.002281 | 0.002217 | 0.002101 |
| test_construct.test | RUN | 1.988154 | 18.887972 | 13.214351 | 0.004257 | 0.004132 | 0.004137 |
| test_relaxed.test | RUN | 0.390623 | 1.134411 | 1.191578 | 0.001939 | 0.002089 | 0.002116 |
| test_assign.test | RUN | 5.050473 | 62.719965 | 45.550550 | 0.006547 | 0.003981 | 0.004433 |
| test_construct_ref.test | RUN | 0.518839 | 2.929786 | 1.959844 | 0.002798 | 0.002639 | 0.002646 |
| test_construct_cref.test | RUN | 0.572331 | 2.591850 | 2.412721 | 0.002930 | 0.003165 | 0.002857 |
| test_any_cast.test | RUN | 0.474763 | 2.770494 | 1.910873 | 0.002536 | 0.003083 | 0.002413 |
| test_binding_of.test | RUN | 0.371735 | 1.008304 | 1.116208 | 0.001870 | 0.002185 | 0.001873 |
| test_typeid_of.test | RUN | 0.411377 | 1.546289 | 1.253745 | 0.002730 | 0.002388 | 0.001956 |
| test_nested.test | RUN | 0.437776 | 1.485241 | 1.461304 | 0.002078 | 0.002210 | 0.001938 |
| test_less.test | RUN | 0.573171 | 2.934207 | 2.366180 | 0.002596 | 0.002863 | 0.002504 |
| test_equal.test | RUN | 0.560288 | 2.862258 | 1.993905 | 0.002654 | 0.002671 | 0.002422 |
| test_negate.test | RUN | 0.374818 | 1.106007 | 1.178651 | 0.001974 | 0.002235 | 0.001823 |
| test_dereference.test | RUN | 0.421527 | 1.465287 | 1.367025 | 0.002125 | 0.002391 | 0.002137 |
| test_subscript.test | RUN | 0.456425 | 1.653831 | 1.344152 | 0.002195 | 0.002375 | 0.001894 |
| test_forward_iterator.test | RUN | 0.505630 | 1.859110 | 1.805258 | 0.002266 | 0.002158 | 0.002260 |
| test_tuple.test | RUN | 0.455590 | 1.872570 | 1.519682 | 0.002097 | 0.002409 | 0.002113 |
| test_stream.test | RUN | 0.638993 | 3.107317 | 2.326236 | 0.002802 | 0.002720 | 0.002723 |
| test_deduced.test | RUN | 0.379431 | 1.090940 | 1.142995 | 0.001964 | 0.002242 | 0.001960 |
| test_same_type.test | RUN | 0.431479 | 1.466131 | 1.411145 | 0.002103 | 0.002090 | 0.002139 |
| test_member.test | RUN | 0.564740 | 2.995648 | 2.334835 | 0.003268 | 0.002626 | 0.002596 |
| test_null.test | RUN | 0.417672 | 1.406152 | 1.158581 | 0.002474 | 0.002139 | 0.002156 |
| test_free.test | RUN | 0.481756 | 2.486523 | 1.728585 | 0.002448 | 0.002441 | 0.002360 |
| test_is_empty.test | RUN | 0.384040 | 1.211218 | 1.087137 | 0.002009 | 0.002094 | 0.001968 |
| test_dynamic_any_cast.test | RUN | 0.727833 | 3.614536 | 3.333916 | 0.002903 | 0.003088 | 0.002904 |
| test_limits.test | RUN | 0.655169 | 2.475517 | 2.266629 | 0.002278 | 0.002179 | 0.002085 |
| test_param.test | COMPILE | 0.250366 | 0.675728 | 0.710551 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.244212 | 0.499278 | 0.623790 | — | — | — |
| test_sfinae.test | COMPILE | 0.248092 | 0.521195 | 0.630054 | — | — | — |
| test_interface_order.test | COMPILE | 0.241623 | 0.509366 | 0.645227 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027757 | 0.044819 | 0.054354 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.227126 | 0.493741 | 0.573331 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.230447 | 0.510685 | 0.587416 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.225792 | 0.496132 | 0.596224 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.228949 | 0.495491 | 0.566308 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.224575 | 0.494780 | 0.589241 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.221559 | 0.483418 | 0.576710 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.226447 | 0.499244 | 0.562312 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.241730 | 0.513374 | 0.607289 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.226410 | 0.461947 | 0.576796 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.228692 | 0.497068 | 0.579658 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.226805 | 0.477961 | 0.576051 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.231103 | 0.505604 | 0.569820 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.233364 | 0.524311 | 0.607474 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.234468 | 0.521960 | 0.601818 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.231391 | 0.525175 | 0.597101 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.230135 | 0.497648 | 0.574157 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.228350 | 0.506555 | 0.606928 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.232328 | 0.509308 | 0.610096 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.230304 | 0.506566 | 0.586553 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.235112 | 0.510009 | 0.610698 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.230711 | 0.503995 | 0.626293 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.219144 | 0.505733 | 0.612247 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.221975 | 0.505901 | 0.433747 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.204924 | 0.488420 | 0.487082 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.968× | 0.968×, 0.968× | 0.999× |
| clang | 0.963× | 0.964×, 0.962× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001407s | 0.001362s | 0.001349s | byte equality observed |
| test_add_assign.test | 10 | 0.001400s | 0.001345s | 0.001344s | byte equality observed |
| test_any_cast.test | 10 | 0.001522s | 0.001461s | 0.001438s | byte equality observed |
| test_assign.test | 5 | 0.004063s | 0.003379s | 0.003877s | byte equality observed |
| test_binding.test | 10 | 0.001296s | 0.001275s | 0.001253s | byte equality observed |
| test_binding_of.test | 10 | 0.001257s | 0.001239s | 0.001232s | byte equality observed |
| test_callable.test | 9 | 0.001819s | 0.001782s | 0.001728s | byte equality observed |
| test_construct.test | 8 | 0.002329s | 0.002304s | 0.002299s | byte equality observed |
| test_construct_cref.test | 10 | 0.001666s | 0.001663s | 0.001596s | byte equality observed |
| test_construct_ref.test | 10 | 0.001522s | 0.001535s | 0.001503s | byte equality observed |
| test_deduced.test | 10 | 0.001269s | 0.001225s | 0.001205s | byte equality observed |
| test_dereference.test | 9 | 0.001311s | 0.001289s | 0.001270s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001656s | 0.001635s | 0.001647s | byte equality observed |
| test_equal.test | 10 | 0.001498s | 0.001449s | 0.001428s | byte equality observed |
| test_forward_iterator.test | 8 | 0.001318s | 0.001311s | 0.001297s | byte equality observed |
| test_free.test | 10 | 0.001439s | 0.001400s | 0.001418s | byte equality observed |
| test_increment.test | 10 | 0.001304s | 0.001267s | 0.001255s | byte equality observed |
| test_is_empty.test | 10 | 0.001278s | 0.001256s | 0.001253s | byte equality observed |
| test_less.test | 10 | 0.001575s | 0.001494s | 0.001482s | byte equality observed |
| test_limits.test | 10 | 0.001374s | 0.001346s | 0.001328s | byte equality observed |
| test_member.test | 10 | 0.001700s | 0.001668s | 0.001626s | byte equality observed |
| test_negate.test | 10 | 0.001267s | 0.001228s | 0.001234s | byte equality observed |
| test_nested.test | 10 | 0.001296s | 0.001241s | 0.001236s | byte equality observed |
| test_null.test | 10 | 0.001305s | 0.001286s | 0.001244s | byte equality observed |
| test_reference.test | 10 | 0.001319s | 0.001283s | 0.001276s | byte equality observed |
| test_relaxed.test | 10 | 0.001290s | 0.001259s | 0.001223s | byte equality observed |
| test_same_type.test | 10 | 0.001296s | 0.001280s | 0.001268s | byte equality observed |
| test_stream.test | 10 | 0.001602s | 0.001586s | 0.001543s | byte equality observed |
| test_subscript.test | 10 | 0.001350s | 0.001295s | 0.001286s | byte equality observed |
| test_tuple.test | 10 | 0.001337s | 0.001337s | 0.001269s | byte equality observed |
| test_typeid_of.test | 10 | 0.001330s | 0.001302s | 0.001271s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
