# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.327943 | 2.029826 | 1.372735 | 0.002212 | 0.002244 | 0.002414 |
| optional_test_assign.test | RUN | 0.180845 | 0.443294 | 0.660629 | 0.001979 | 0.002146 | 0.002101 |
| optional_test_swap.test | RUN | 0.192545 | 0.534778 | 0.754209 | 0.001670 | 0.002024 | 0.001984 |
| optional_test_constexpr.test | COMPILE | 0.132534 | 0.301312 | 0.444475 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.190705 | 0.724139 | 0.682762 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.129718 | 0.300190 | 0.424271 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.209223 | 0.560657 | 0.811174 | 0.002054 | 0.001967 | 0.002046 |
| optional_test_constructors.test | RUN | 0.416234 | 2.086582 | 2.105672 | 0.001877 | 0.002014 | 0.001769 |
| optional_test_convert_from_T.test | RUN | 0.201596 | 0.481984 | 0.703180 | 0.001870 | 0.002094 | 0.002021 |
| optional_test_convert_assign.test | RUN | 0.184087 | 0.441652 | 0.720178 | 0.001866 | 0.001888 | 0.002092 |
| optional_test_empty_braces.test | RUN | 0.176593 | 0.444207 | 0.629835 | 0.001988 | 0.002177 | 0.002162 |
| optional_test_make_optional.test | RUN | 0.258861 | 0.681881 | 1.040624 | 0.001741 | 0.001924 | 0.001726 |
| optional_test_flat_map.test | RUN | 0.273227 | 0.804771 | 1.165464 | 0.002024 | 0.001898 | 0.001812 |
| optional_test_hash.test | RUN | 0.235485 | 0.660809 | 0.894003 | 0.001776 | 0.002133 | 0.002098 |
| optional_test_map.test | RUN | 0.276586 | 0.776476 | 1.191119 | 0.001996 | 0.001875 | 0.001999 |
| optional_test_tie.test | RUN | 0.207614 | 0.507153 | 0.767653 | 0.001988 | 0.001978 | 0.001972 |
| optional_test_ranges_find.test | RUN | 0.180025 | 0.444495 | 0.645303 | 0.002026 | 0.002081 | 0.001753 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.227100 | 1.281248 | 0.975246 | 0.001961 | 0.001966 | 0.002173 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.189514 | 0.546198 | 0.717880 | 0.001969 | 0.001782 | 0.002118 |
| optional_test_ref_assign_const_int.test | RUN | 0.192611 | 0.566029 | 0.721701 | 0.001954 | 0.001832 | 0.001994 |
| optional_test_ref_converting_ctor.test | RUN | 0.215620 | 0.785603 | 0.789943 | 0.001779 | 0.002066 | 0.002368 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.190834 | 0.512880 | 0.712840 | 0.001784 | 0.001934 | 0.002101 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.185606 | 0.459458 | 0.650649 | 0.002036 | 0.001668 | 0.002120 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.193103 | 0.475389 | 0.650343 | 0.001785 | 0.002076 | 0.002182 |
| optional_test_ref_portable_minimum.test | RUN | 0.670376 | 2.515960 | 2.434624 | 0.002062 | 0.002164 | 0.001694 |
| optional_test_ref_move.test | RUN | 0.199674 | 0.499648 | 0.692309 | 0.002182 | 0.002116 | 0.002124 |
| optional_test_ref_to_val.test | RUN | 0.229930 | 1.020197 | 1.003683 | 0.001849 | 0.002140 | 0.001837 |
| optional_test_inplace_factory.test | RUN | 0.232498 | 0.911163 | 0.881503 | 0.002090 | 0.001909 | 0.002043 |
| optional_test_io.test | RUN | 0.215660 | 1.009363 | 0.904310 | 0.001847 | 0.002098 | 0.001719 |
| optional_test_move.test | RUN | 0.219448 | 0.692570 | 0.764368 | 0.001897 | 0.002140 | 0.001992 |
| optional_test_noexcept_move.test | RUN | 0.138078 | 0.304847 | 0.410216 | 0.000908 | 0.000818 | 0.001809 |
| optional_test_cmp_none.test | RUN | 0.181932 | 0.480410 | 0.647267 | 0.001898 | 0.002110 | 0.002056 |
| optional_test_value_access.test | RUN | 0.222744 | 0.804790 | 0.909789 | 0.002089 | 0.002204 | 0.001775 |
| optional_test_emplace.test | RUN | 0.223152 | 0.800235 | 0.924940 | 0.001698 | 0.002159 | 0.001606 |
| optional_test_minimum_requirements.test | RUN | 0.201584 | 0.612199 | 0.778249 | 0.001954 | 0.001935 | 0.002162 |
| optional_test_msvc_bug_workaround.test | RUN | 0.185398 | 0.445471 | 0.695892 | 0.001996 | 0.002104 | 0.002013 |
| optional_test_member_T.test | RUN | 0.180442 | 0.444588 | 0.663414 | 0.001791 | 0.001774 | 0.001420 |
| optional_test_tc_base.test | RUN | 0.185848 | 0.455851 | 0.671232 | 0.001760 | 0.001934 | 0.001910 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.139903 | 0.322562 | 0.420207 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.134570 | 0.317121 | 0.391219 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.115892 | 0.281646 | 0.373776 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.173656 | 0.396127 | 0.603906 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.125954 | 0.289186 | 0.385347 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.124191 | 0.294789 | 0.424911 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.129113 | 0.285383 | 0.428257 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.127842 | 0.289650 | 0.414022 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.123057 | 0.280556 | 0.403977 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.127914 | 0.287174 | 0.415113 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.123605 | 0.276682 | 0.420646 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.204133 | 0.449369 | 0.670376 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.202542 | 0.446821 | 0.686846 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.122881 | 0.279607 | 0.409157 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.126261 | 0.291398 | 0.422620 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.122957 | 0.276270 | 0.417817 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.124101 | 0.281813 | 0.404306 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.122322 | 0.291505 | 0.420703 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.124110 | 0.282436 | 0.405426 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.126174 | 0.278015 | 0.420132 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.116771 | 0.282874 | 0.415939 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.116986 | 0.291394 | 0.401245 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.122820 | 0.287594 | 0.406782 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.167721 | 0.368796 | 0.576133 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.131936 | 0.317905 | 0.473866 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.126599 | 0.278958 | 0.429344 | — | — | — |
| optional_test_static_properties.test | RUN | 0.298751 | 0.633921 | 1.062346 | 0.002006 | 0.002216 | 0.002117 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.133478 | 0.305795 | 0.445113 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.131637 | 0.316413 | 0.450057 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.126045 | 0.298870 | 0.430444 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.150208 | 0.376471 | 0.533727 | 0.001851 | 0.001739 | 0.002164 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.150217 | 0.384564 | 0.579207 | 0.002076 | 0.001750 | 0.001662 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.149054 | 0.363967 | 0.585232 | 0.001765 | 0.001866 | 0.001600 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.151260 | 0.373491 | 0.532757 | 0.002116 | 0.002038 | 0.002270 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.093706 | 0.235589 | 0.424399 | 0.001483 | 0.001578 | 0.001491 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.082329 | 0.273082 | 0.351303 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.009×, 0.997× | 0.998× |
| clang | 1.018× | 1.011×, 1.025× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001276s | 0.001285s | 0.001321s | byte equality observed |
| optional_test_assign.test | 10 | 0.001269s | 0.001262s | 0.001228s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001229s | 0.001211s | 0.001242s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001277s | 0.001226s | 0.001211s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001240s | 0.001200s | 0.001270s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001230s | 0.001196s | 0.001237s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001199s | 0.001216s | 0.001253s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001232s | 0.001237s | 0.001293s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001215s | 0.001245s | 0.001256s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001224s | 0.001199s | 0.001226s | byte equality observed |
| optional_test_hash.test | 10 | 0.001241s | 0.001230s | 0.001214s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001219s | 0.001278s | 0.001199s | byte equality observed |
| optional_test_io.test | 10 | 0.001221s | 0.001225s | 0.001285s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001193s | 0.001236s | 0.001233s | byte equality observed |
| optional_test_map.test | 10 | 0.001213s | 0.001236s | 0.001209s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001247s | 0.001193s | 0.001222s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001259s | 0.001259s | 0.001243s | byte equality observed |
| optional_test_move.test | 10 | 0.001213s | 0.001229s | 0.001266s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001220s | 0.001193s | 0.001219s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000566s | 0.000578s | 0.001157s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001261s | 0.001210s | 0.001239s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001211s | 0.001237s | 0.001211s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001189s | 0.001253s | 0.001239s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001209s | 0.001221s | 0.001269s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001226s | 0.001309s | 0.001237s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001228s | 0.001196s | 0.001224s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001215s | 0.001240s | 0.001287s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001249s | 0.001182s | 0.001222s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001233s | 0.001174s | 0.001202s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001290s | 0.001281s | 0.001276s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001210s | 0.001190s | 0.001189s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001209s | 0.001227s | 0.001188s | byte equality observed |
| optional_test_swap.test | 10 | 0.001195s | 0.001225s | 0.001201s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001188s | 0.001262s | 0.001229s | byte equality observed |
| optional_test_tie.test | 10 | 0.001195s | 0.001264s | 0.001236s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001269s | 0.001241s | 0.001290s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001183s | 0.001212s | 0.001235s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001199s | 0.001205s | 0.001171s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001183s | 0.001159s | 0.001210s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
