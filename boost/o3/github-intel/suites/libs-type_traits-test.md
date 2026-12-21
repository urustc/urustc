# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.098782 | 0.267964 | 0.370199 | 0.001086 | 0.001296 | 0.001009 |
| type_traits_test.test | RUN | 0.127017 | 0.279601 | 0.363565 | 0.000494 | 0.000505 | 0.000968 |
| type_identity_test.test | RUN | 0.287362 | 0.942853 | 1.900216 | 0.001246 | 0.001180 | 0.001019 |
| tricky_rvalue_test.test | RUN | 0.087752 | 0.212540 | 0.286452 | 0.001258 | 0.001371 | 0.001026 |
| tricky_partial_spec_test.test | RUN | 0.107846 | 0.307132 | 0.445165 | 0.001135 | 0.001082 | 0.000906 |
| tricky_is_enum_test.test | RUN | 0.084019 | 0.206618 | 0.257422 | 0.001149 | 0.001228 | 0.001128 |
| tricky_incomplete_type_test.test | RUN | 0.135637 | 0.315281 | 0.440738 | 0.001140 | 0.001149 | 0.000988 |
| tricky_function_type_test.test | RUN | 0.111568 | 0.336216 | 0.496481 | 0.001191 | 0.001063 | 0.001004 |
| tricky_add_pointer_test.test | RUN | 0.177492 | 0.564871 | 1.101832 | 0.001096 | 0.001285 | 0.000975 |
| tricky_abstract_type_test.test | RUN | 0.087439 | 0.206933 | 0.272539 | 0.001322 | 0.001187 | 0.001014 |
| remove_volatile_test.test | RUN | 0.250522 | 0.809437 | 1.701611 | 0.001098 | 0.001220 | 0.001075 |
| remove_reference_test.test | RUN | 0.259540 | 0.860450 | 1.800125 | 0.001200 | 0.001240 | 0.001076 |
| remove_pointer_test.test | RUN | 0.275572 | 0.895950 | 1.870856 | 0.001530 | 0.001272 | 0.001019 |
| remove_extent_test.test | RUN | 0.265284 | 0.864093 | 1.793044 | 0.001115 | 0.001318 | 0.000989 |
| remove_cv_test.test | RUN | 0.260707 | 0.859367 | 1.812272 | 0.001172 | 0.001212 | 0.001066 |
| remove_cv_ref_test.test | RUN | 0.591390 | 2.127915 | 4.315956 | 0.001180 | 0.001123 | 0.000803 |
| remove_const_test.test | RUN | 0.252250 | 0.822750 | 1.724734 | 0.001269 | 0.001229 | 0.001045 |
| remove_bounds_test.test | RUN | 0.264760 | 0.860886 | 1.818739 | 0.001198 | 0.001068 | 0.001012 |
| remove_all_extents_test.test | RUN | 0.265121 | 0.854389 | 1.729790 | 0.001274 | 0.001155 | 0.000739 |
| rank_test.test | RUN | 0.089220 | 0.212677 | 0.285029 | 0.001241 | 0.001211 | 0.001008 |
| promote_mpl_test.test | RUN | 0.074405 | 0.193106 | 0.203310 | 0.000484 | 0.000441 | 0.001002 |
| promote_enum_test.test | RUN | 0.016692 | 0.046589 | 0.046618 | 0.000484 | 0.000481 | 0.001029 |
| promote_enum_msvc_bug_test.test | RUN | 0.014654 | 0.040565 | 0.042016 | 0.000468 | 0.000484 | 0.001079 |
| promote_basic_test.test | RUN | 0.017641 | 0.054836 | 0.050553 | 0.000389 | 0.000506 | 0.001023 |
| negation_test.test | RUN | 0.080040 | 0.193585 | 0.259451 | 0.001179 | 0.001197 | 0.000976 |
| mpl_interop_test3.test | RUN | 0.068515 | 0.190404 | 0.194726 | 0.000420 | 0.000493 | 0.001046 |
| mpl_interop_test2.test | RUN | 0.024469 | 0.052722 | 0.050884 | 0.000501 | 0.000547 | 0.000984 |
| mpl_interop_test1.test | RUN | 0.012996 | 0.037948 | 0.034111 | 0.000461 | 0.000508 | 0.000953 |
| make_void_test.test | RUN | 0.078975 | 0.214778 | 0.281320 | 0.001298 | 0.001278 | 0.000954 |
| make_unsigned_test.test | RUN | 0.105952 | 0.285046 | 0.387233 | 0.001104 | 0.001280 | 0.000887 |
| make_signed_test.test | RUN | 0.104744 | 0.281633 | 0.388120 | 0.000910 | 0.001160 | 0.000922 |
| is_volatile_test.test | RUN | 0.093461 | 0.244262 | 0.307701 | 0.001133 | 0.001107 | 0.000942 |
| is_void_test.test | RUN | 0.089143 | 0.227004 | 0.304702 | 0.001197 | 0.001247 | 0.001024 |
| is_virtual_base_of_test.test | RUN | 0.102632 | 0.286610 | 0.418570 | 0.001088 | 0.001292 | 0.000988 |
| is_unsigned_test.test | RUN | 0.088060 | 0.231419 | 0.315755 | 0.001129 | 0.001041 | 0.000958 |
| is_unscoped_enum_test.test | RUN | 0.090069 | 0.212505 | 0.265929 | 0.001089 | 0.001068 | 0.000985 |
| is_union_test.test | RUN | 0.099067 | 0.263799 | 0.377749 | 0.001129 | 0.001200 | 0.001020 |
| is_unbounded_array_test.test | RUN | 0.089660 | 0.225583 | 0.300793 | 0.001216 | 0.001243 | 0.000978 |
| is_trivially_copyable_test.test | RUN | 0.148343 | 0.470442 | 0.752581 | 0.001204 | 0.001257 | 0.001079 |
| is_swappable_test.test | RUN | 0.124246 | 0.357120 | 0.557451 | 0.001231 | 0.001184 | 0.000988 |
| is_stateless_test.test | RUN | 0.133236 | 0.393048 | 0.636276 | 0.001139 | 0.001176 | 0.001022 |
| is_signed_test.test | RUN | 0.091314 | 0.232224 | 0.303184 | 0.001193 | 0.001356 | 0.000961 |
| is_scoped_enum_test.test | RUN | 0.088403 | 0.210117 | 0.256740 | 0.001133 | 0.001254 | 0.000986 |
| is_scalar_test.test | RUN | 0.118928 | 0.361415 | 0.575917 | 0.001163 | 0.001181 | 0.000972 |
| is_same_test.test | RUN | 0.089267 | 0.224904 | 0.285145 | 0.001264 | 0.001073 | 0.000996 |
| is_rvalue_reference_test.test | RUN | 0.091431 | 0.251589 | 0.331571 | 0.001093 | 0.001118 | 0.000957 |
| is_reference_test.test | RUN | 0.095226 | 0.248704 | 0.350083 | 0.001327 | 0.001274 | 0.001026 |
| is_polymorphic_test.test | RUN | 0.098843 | 0.260736 | 0.370732 | 0.001064 | 0.001234 | 0.000965 |
| is_pointer_test.test | RUN | 0.095431 | 0.256988 | 0.366058 | 0.001204 | 0.001171 | 0.000996 |
| is_pod_test.test | RUN | 0.126176 | 0.412977 | 0.646759 | 0.001148 | 0.001225 | 0.001040 |
| is_object_test.test | RUN | 0.086728 | 0.217806 | 0.260272 | 0.001121 | 0.001183 | 0.001004 |
| is_nothrow_swappable_test.test | RUN | 0.131103 | 0.395795 | 0.617410 | 0.001182 | 0.001221 | 0.000962 |
| is_nothrow_move_constructible_test.test | RUN | 0.123820 | 0.397093 | 0.629026 | 0.001191 | 0.001322 | 0.000970 |
| is_nothrow_move_assignable_test.test | RUN | 0.125432 | 0.403623 | 0.622093 | 0.000960 | 0.001269 | 0.000992 |
| is_noncopyable_test.test | RUN | 0.088164 | 0.221375 | 0.286086 | 0.001163 | 0.001097 | 0.001050 |
| is_member_pointer_test.test | RUN | 0.090350 | 0.224777 | 0.285976 | 0.001117 | 0.001204 | 0.000977 |
| is_member_obj_test.test | RUN | 0.089372 | 0.223797 | 0.304967 | 0.001171 | 0.001118 | 0.000967 |
| is_member_func_test.test | RUN | 0.092762 | 0.243686 | 0.317878 | 0.001254 | 0.001185 | 0.000966 |
| is_lvalue_reference_test.test | RUN | 0.096137 | 0.253224 | 0.349519 | 0.001160 | 0.001174 | 0.000966 |
| is_list_constructible_test.test | RUN | 0.112890 | 0.292708 | 0.383443 | 0.001231 | 0.001315 | 0.000967 |
| is_integral_test.test | RUN | 0.116747 | 0.337701 | 0.548021 | 0.001238 | 0.001292 | 0.000988 |
| is_fundamental_test.test | RUN | 0.114691 | 0.360890 | 0.561905 | 0.001234 | 0.001187 | 0.000868 |
| is_function_test.test | RUN | 0.091615 | 0.238501 | 0.302906 | 0.001124 | 0.001101 | 0.001009 |
| is_floating_point_test.test | RUN | 0.089145 | 0.250607 | 0.347872 | 0.001227 | 0.001252 | 0.001012 |
| is_float_test.test | RUN | 0.094852 | 0.255134 | 0.349234 | 0.001444 | 0.001312 | 0.000955 |
| is_final_test.test | RUN | 0.093400 | 0.262431 | 0.363082 | 0.001137 | 0.001048 | 0.000965 |
| is_enum_test.test | RUN | 0.088253 | 0.210355 | 0.286352 | 0.001239 | 0.001094 | 0.000984 |
| is_empty_test.test | RUN | 0.097488 | 0.239846 | 0.319070 | 0.001255 | 0.001356 | 0.000961 |
| is_detected_test.test | RUN | 0.087284 | 0.199646 | 0.258903 | 0.001177 | 0.001165 | 0.000970 |
| is_detected_exact_test.test | RUN | 0.086347 | 0.203538 | 0.262803 | 0.001166 | 0.001088 | 0.000983 |
| is_destructible_test.test | RUN | 0.123851 | 0.393139 | 0.636249 | 0.001188 | 0.001329 | 0.000956 |
| is_default_constr_test.test | RUN | 0.129343 | 0.414060 | 0.628393 | 0.001214 | 0.001287 | 0.001017 |
| is_copy_constructible_test.test | RUN | 0.134545 | 0.431746 | 0.665520 | 0.001355 | 0.001327 | 0.000983 |
| is_copy_assignable_test.test | RUN | 0.133256 | 0.426236 | 0.670122 | 0.001141 | 0.001209 | 0.000961 |
| is_convertible_test.test | RUN | 0.126453 | 0.376579 | 0.549117 | 0.001222 | 0.001316 | 0.000999 |
| is_constructible_test.test | RUN | 0.105259 | 0.273017 | 0.382410 | 0.001108 | 0.001163 | 0.000947 |
| is_const_test.test | RUN | 0.093201 | 0.238748 | 0.322472 | 0.001223 | 0.001195 | 0.000999 |
| is_compound_test.test | RUN | 0.086339 | 0.204009 | 0.256334 | 0.001090 | 0.001241 | 0.000963 |
| is_complex_test.test | RUN | 0.112639 | 0.271866 | 0.353203 | 0.001284 | 0.001324 | 0.001012 |
| is_complete_test.test | RUN | 0.103493 | 0.281045 | 0.407229 | 0.001171 | 0.001186 | 0.001001 |
| is_class_test.test | RUN | 0.094114 | 0.248001 | 0.349715 | 0.001120 | 0.001046 | 0.001013 |
| is_bounded_array_test.test | RUN | 0.087924 | 0.224511 | 0.303339 | 0.001049 | 0.001278 | 0.000931 |
| is_base_of_test.test | RUN | 0.095915 | 0.248081 | 0.346608 | 0.001205 | 0.001333 | 0.000991 |
| is_base_and_derived_test.test | RUN | 0.090985 | 0.241016 | 0.338744 | 0.001195 | 0.001317 | 0.001013 |
| is_assignable_test.test | RUN | 0.114615 | 0.344053 | 0.512814 | 0.001104 | 0.001070 | 0.000978 |
| is_array_test.test | RUN | 0.090566 | 0.238252 | 0.317780 | 0.001203 | 0.001077 | 0.001011 |
| is_arithmetic_test.test | RUN | 0.114025 | 0.340602 | 0.549729 | 0.001210 | 0.001215 | 0.000995 |
| is_abstract_test.test | RUN | 0.213473 | 0.948319 | 1.982384 | 0.001129 | 0.001434 | 0.000958 |
| integral_constant_test.test | RUN | 0.012422 | 0.036407 | 0.034448 | 0.000502 | 0.000494 | 0.000956 |
| has_virtual_destructor_test.test | RUN | 0.092797 | 0.269398 | 0.393883 | 0.001081 | 0.001304 | 0.001040 |
| has_unary_plus_test.test | RUN | 0.192764 | 0.975445 | 1.429323 | 0.001030 | 0.001338 | 0.001029 |
| has_unary_minus_test.test | RUN | 0.194554 | 0.962041 | 1.404767 | 0.001243 | 0.001399 | 0.000915 |
| has_trivial_move_constructor_test.test | RUN | 0.129127 | 0.420700 | 0.685094 | 0.001105 | 0.001141 | 0.001076 |
| has_trivial_move_assign_test.test | RUN | 0.128498 | 0.404466 | 0.658307 | 0.001083 | 0.001299 | 0.000979 |
| has_trivial_destructor_test.test | RUN | 0.128990 | 0.407450 | 0.653866 | 0.001291 | 0.001211 | 0.001002 |
| has_trivial_copy_test.test | RUN | 0.131308 | 0.442501 | 0.698095 | 0.001137 | 0.001266 | 0.001023 |
| has_trivial_constr_test.test | RUN | 0.131901 | 0.435056 | 0.698255 | 0.001298 | 0.001221 | 0.000989 |
| has_trivial_assign_test.test | RUN | 0.132523 | 0.438780 | 0.696910 | 0.001162 | 0.001374 | 0.001037 |
| has_right_shift_test.test | RUN | 0.200331 | 0.778562 | 1.543714 | 0.001223 | 0.001266 | 0.000994 |
| has_right_shift_assign_test.test | RUN | 0.194508 | 0.746495 | 1.409971 | 0.001137 | 0.001163 | 0.001013 |
| has_prefix_classes3_test.test | RUN | 0.135623 | 0.441869 | 0.729012 | 0.001219 | 0.001198 | 0.001089 |
| has_prefix_classes2_test.test | RUN | 0.138770 | 0.433445 | 0.705705 | 0.001116 | 0.001159 | 0.001024 |
| has_prefix_classes1_test.test | RUN | 0.139177 | 0.440614 | 0.678785 | 0.001191 | 0.001234 | 0.001038 |
| has_prefix_classes0_test.test | RUN | 0.138900 | 0.441630 | 0.721305 | 0.001217 | 0.001190 | 0.001013 |
| has_pre_increment_test.test | RUN | 0.196022 | 0.957627 | 1.417616 | 0.001127 | 0.001115 | 0.001063 |
| has_pre_decrement_test.test | RUN | 0.193991 | 0.962257 | 1.401755 | 0.000798 | 0.001074 | 0.000987 |
| has_postfix_classes3_test.test | RUN | 0.134481 | 0.447314 | 0.735654 | 0.001122 | 0.001156 | 0.000939 |
| has_postfix_classes2_test.test | RUN | 0.139855 | 0.443982 | 0.694446 | 0.001162 | 0.001259 | 0.000946 |
| has_postfix_classes1_test.test | RUN | 0.137838 | 0.447532 | 0.691324 | 0.001109 | 0.001315 | 0.000993 |
| has_postfix_classes0_test.test | RUN | 0.137282 | 0.446795 | 0.726726 | 0.001129 | 0.001167 | 0.001016 |
| has_post_increment_test.test | RUN | 0.196088 | 0.955001 | 1.421215 | 0.001246 | 0.001366 | 0.001159 |
| has_post_decrement_test.test | RUN | 0.194205 | 0.958539 | 1.435122 | 0.001038 | 0.001139 | 0.001003 |
| has_plus_test.test | RUN | 0.196476 | 0.736948 | 1.398890 | 0.001178 | 0.001126 | 0.001078 |
| has_plus_assign_test.test | RUN | 0.202260 | 0.740928 | 1.400449 | 0.001123 | 0.001214 | 0.001018 |
| has_operator_new_test.test | RUN | 0.125836 | 0.386038 | 0.623593 | 0.001219 | 0.001315 | 0.001067 |
| has_nothrow_destructor_test.test | RUN | 0.130578 | 0.431496 | 0.676119 | 0.001202 | 0.001211 | 0.000995 |
| has_nothrow_copy_test.test | RUN | 0.127134 | 0.403471 | 0.644000 | 0.001075 | 0.001238 | 0.001061 |
| has_nothrow_constr_test.test | RUN | 0.125955 | 0.397645 | 0.647275 | 0.001048 | 0.001298 | 0.001024 |
| has_nothrow_assign_test.test | RUN | 0.125037 | 0.398057 | 0.646669 | 0.001161 | 0.001231 | 0.000992 |
| has_not_equal_to_test.test | RUN | 0.198499 | 0.960419 | 1.441929 | 0.001328 | 0.001291 | 0.001117 |
| has_negate_test.test | RUN | 0.188236 | 0.710623 | 1.351503 | 0.001123 | 0.001157 | 0.001045 |
| has_multiplies_test.test | RUN | 0.194689 | 0.754593 | 1.436392 | 0.001077 | 0.001156 | 0.001010 |
| has_multiplies_assign_test.test | RUN | 0.197409 | 0.746385 | 1.432170 | 0.001228 | 0.001322 | 0.001026 |
| has_modulus_test.test | RUN | 0.196532 | 0.743013 | 1.431521 | 0.001234 | 0.001311 | 0.001107 |
| has_modulus_assign_test.test | RUN | 0.195773 | 0.736931 | 1.406416 | 0.001254 | 0.001288 | 0.001045 |
| has_minus_test.test | RUN | 0.195236 | 0.758651 | 1.439475 | 0.001138 | 0.001220 | 0.001012 |
| has_minus_assign_test.test | RUN | 0.201206 | 0.740019 | 1.450417 | 0.001329 | 0.001290 | 0.000995 |
| has_logical_or_test.test | RUN | 0.196789 | 0.766625 | 1.430276 | 0.001167 | 0.001304 | 0.001149 |
| has_logical_not_test.test | RUN | 0.190107 | 0.724168 | 1.374441 | 0.001150 | 0.001171 | 0.001034 |
| has_logical_and_test.test | RUN | 0.195426 | 0.752888 | 1.437118 | 0.001108 | 0.001079 | 0.000979 |
| has_less_test.test | RUN | 0.194615 | 0.945359 | 1.446363 | 0.001213 | 0.001327 | 0.001022 |
| has_less_equal_test.test | RUN | 0.196355 | 0.954066 | 1.440185 | 0.001409 | 0.001128 | 0.001116 |
| has_left_shift_test.test | RUN | 0.212696 | 0.950599 | 1.775141 | 0.001064 | 0.001085 | 0.001078 |
| has_left_shift_assign_test.test | RUN | 0.195717 | 0.737045 | 1.468818 | 0.001207 | 0.001242 | 0.000988 |
| has_greater_test.test | RUN | 0.197841 | 0.949777 | 1.475176 | 0.001189 | 0.001296 | 0.000978 |
| has_greater_equal_test.test | RUN | 0.199122 | 0.945628 | 1.408739 | 0.001416 | 0.001319 | 0.001027 |
| has_equal_to_test.test | RUN | 0.194136 | 0.944107 | 1.393518 | 0.001231 | 0.001349 | 0.001056 |
| has_divides_test.test | RUN | 0.194463 | 0.750242 | 1.445360 | 0.001176 | 0.001236 | 0.000912 |
| has_divides_assign_test.test | RUN | 0.195881 | 0.737865 | 1.437032 | 0.001199 | 0.001254 | 0.000977 |
| has_dereference_test.test | RUN | 0.189614 | 0.738992 | 1.353243 | 0.001271 | 0.001312 | 0.001114 |
| has_complement_test.test | RUN | 0.194147 | 0.962877 | 1.378277 | 0.001202 | 0.001138 | 0.001068 |
| has_bit_xor_test.test | RUN | 0.192973 | 0.734821 | 1.448830 | 0.001105 | 0.001312 | 0.001026 |
| has_bit_xor_assign_test.test | RUN | 0.196267 | 0.744943 | 1.425674 | 0.001032 | 0.001299 | 0.000987 |
| has_bit_or_test.test | RUN | 0.192848 | 0.728681 | 1.398904 | 0.001178 | 0.001491 | 0.001076 |
| has_bit_or_assign_test.test | RUN | 0.194394 | 0.747137 | 1.375780 | 0.001099 | 0.001241 | 0.001093 |
| has_bit_and_test.test | RUN | 0.195408 | 0.732897 | 1.439743 | 0.001183 | 0.001149 | 0.001007 |
| has_bit_and_assign_test.test | RUN | 0.192428 | 0.729443 | 1.435225 | 0.001164 | 0.001288 | 0.000852 |
| has_binary_classes9_test.test | RUN | 0.207032 | 0.867114 | 1.596363 | 0.001302 | 0.001278 | 0.001059 |
| has_binary_classes8_test.test | RUN | 0.208178 | 0.879655 | 1.588816 | 0.001204 | 0.000845 | 0.001087 |
| has_binary_classes7_test.test | RUN | 0.213326 | 0.859137 | 1.624987 | 0.001128 | 0.001268 | 0.000999 |
| has_binary_classes6_test.test | RUN | 0.205953 | 0.822527 | 1.634530 | 0.001337 | 0.001245 | 0.000941 |
| has_binary_classes5_test.test | RUN | 0.210267 | 0.862280 | 1.614990 | 0.001294 | 0.001234 | 0.001032 |
| has_binary_classes4_test.test | RUN | 0.209056 | 0.874858 | 1.583414 | 0.001156 | 0.001202 | 0.001022 |
| has_binary_classes3_test.test | RUN | 0.211306 | 0.863092 | 1.621984 | 0.001049 | 0.001082 | 0.000967 |
| has_binary_classes2_test.test | RUN | 0.213733 | 0.881425 | 1.619571 | 0.001144 | 0.001270 | 0.000924 |
| has_binary_classes1_test.test | RUN | 0.211212 | 0.861662 | 1.614128 | 0.001070 | 0.001267 | 0.000961 |
| has_binary_classes0_test.test | RUN | 0.212744 | 0.888319 | 1.593470 | 0.001212 | 0.001183 | 0.001001 |
| function_traits_test.test | RUN | 0.091892 | 0.231720 | 0.329810 | 0.001320 | 0.001222 | 0.000998 |
| floating_point_promotion_test.test | RUN | 0.086862 | 0.219541 | 0.303663 | 0.001230 | 0.001220 | 0.000962 |
| extent_test.test | RUN | 0.088282 | 0.230818 | 0.324665 | 0.001290 | 0.001251 | 0.000962 |
| enable_if_test.test | RUN | 0.082266 | 0.199510 | 0.252722 | 0.001116 | 0.001141 | 0.000923 |
| disjunction_test.test | RUN | 0.087648 | 0.203633 | 0.267926 | 0.001171 | 0.001256 | 0.000993 |
| detected_test.test | RUN | 0.085499 | 0.192574 | 0.246207 | 0.001395 | 0.001145 | 0.000989 |
| detected_or_test.test | RUN | 0.082910 | 0.204739 | 0.261716 | 0.001111 | 0.001135 | 0.000956 |
| decay_test.test | RUN | 0.248884 | 0.782491 | 1.525408 | 0.001062 | 0.001246 | 0.000951 |
| cxx14_aliases_test.test | RUN | 0.135460 | 0.298575 | 0.416732 | 0.001248 | 0.001155 | 0.000960 |
| copy_reference_test.test | RUN | 0.088271 | 0.208010 | 0.269898 | 0.001145 | 0.001170 | 0.000945 |
| copy_cv_test.test | RUN | 0.092556 | 0.215343 | 0.294720 | 0.001075 | 0.001193 | 0.001046 |
| copy_cv_ref_test.test | RUN | 0.129737 | 0.354449 | 0.602896 | 0.001204 | 0.001210 | 0.000974 |
| conjunction_test.test | RUN | 0.084875 | 0.205114 | 0.279334 | 0.001109 | 0.001148 | 0.001048 |
| conditional_test.test | RUN | 0.084826 | 0.201963 | 0.263224 | 0.001149 | 0.001037 | 0.001000 |
| common_type_test.test | RUN | 0.119054 | 0.310194 | 0.527356 | 0.001199 | 0.001080 | 0.001000 |
| common_type_sfinae_test.test | RUN | 0.084509 | 0.191943 | 0.240693 | 0.001313 | 0.001259 | 0.000963 |
| common_type_sfinae2_test.test | RUN | 0.085785 | 0.206602 | 0.262127 | 0.001176 | 0.001069 | 0.000970 |
| common_type_6_test.test | RUN | 0.088819 | 0.211096 | 0.275751 | 0.001047 | 0.001042 | 0.000982 |
| common_type_5_test.test | RUN | 0.089501 | 0.208449 | 0.281455 | 0.001096 | 0.001347 | 0.000965 |
| common_type_4_test.test | RUN | 0.096130 | 0.228503 | 0.327264 | 0.001129 | 0.001113 | 0.000957 |
| common_type_3_test.test | RUN | 0.084269 | 0.191747 | 0.239933 | 0.001148 | 0.001047 | 0.000902 |
| common_type_2_test.test | RUN | 0.117031 | 0.308822 | 0.500872 | 0.001130 | 0.001160 | 0.000951 |
| alignment_of_test.test | RUN | 0.094335 | 0.251167 | 0.336756 | 0.001236 | 0.001310 | 0.000931 |
| alignment_of_a2_test.test | RUN | 0.093008 | 0.250195 | 0.330330 | 0.001326 | 0.001032 | 0.001028 |
| aligned_storage_test.test | RUN | 0.092905 | 0.243908 | 0.312413 | 0.001098 | 0.001243 | 0.001042 |
| aligned_storage_empy_test.test | RUN | 0.104459 | 0.272651 | 0.407119 | 0.001198 | 0.001128 | 0.000935 |
| aligned_storage_a2_test.test | RUN | 0.095612 | 0.241910 | 0.314565 | 0.001180 | 0.001286 | 0.001068 |
| add_volatile_test.test | RUN | 0.225022 | 0.694063 | 1.468884 | 0.001358 | 0.001183 | 0.001026 |
| add_rvalue_reference_test.test | RUN | 0.252052 | 0.780891 | 1.655448 | 0.001224 | 0.001061 | 0.000982 |
| add_reference_test.test | RUN | 0.246944 | 0.767992 | 1.614390 | 0.001180 | 0.001194 | 0.000979 |
| add_pointer_test.test | RUN | 0.151838 | 0.442874 | 0.851955 | 0.001127 | 0.001110 | 0.001119 |
| add_lvalue_reference_test.test | RUN | 0.246501 | 0.766904 | 1.627869 | 0.001245 | 0.001288 | 0.001033 |
| add_cv_test.test | RUN | 0.234331 | 0.735132 | 1.498669 | 0.001183 | 0.001246 | 0.001047 |
| add_const_test.test | RUN | 0.236191 | 0.730084 | 1.522346 | 0.001251 | 0.001035 | 0.000951 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.079345 | 0.190577 | 0.245318 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.082996 | 0.195492 | 0.252235 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.076915 | 0.183570 | 0.238946 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.077848 | 0.181636 | 0.233863 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.080717 | 0.184115 | 0.231396 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.079515 | 0.184094 | 0.238684 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.079549 | 0.186602 | 0.240244 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.078175 | 0.181070 | 0.236877 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.080027 | 0.184872 | 0.239355 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.077339 | 0.184740 | 0.237140 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.076629 | 0.187414 | 0.236859 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.081731 | 0.183596 | 0.237074 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.080897 | 0.185014 | 0.238259 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.079601 | 0.184904 | 0.237935 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.078138 | 0.182234 | 0.238156 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.078516 | 0.184357 | 0.233553 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.079022 | 0.184624 | 0.235760 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.076526 | 0.185876 | 0.241590 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.080008 | 0.185038 | 0.237900 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.078186 | 0.184940 | 0.236630 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.081235 | 0.183878 | 0.243789 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.081162 | 0.186665 | 0.238604 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.128010 | 0.398107 | 0.673467 | 0.001249 | 0.001204 | 0.001051 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.125187 | 0.396284 | 0.659563 | 0.001225 | 0.001213 | 0.001079 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.129616 | 0.406516 | 0.656846 | 0.000811 | 0.000835 | 0.000741 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.127934 | 0.401030 | 0.653195 | 0.000855 | 0.000915 | 0.000716 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.094180 | 0.297709 | 0.394673 | 0.000807 | 0.000778 | 0.000752 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.011× | 0.997×, 1.025× | 1.006× |
| clang | 1.025× | 1.032×, 1.018× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000772s | 0.000768s | 0.000756s | byte equality observed |
| add_cv_test.test | 10 | 0.000781s | 0.000760s | 0.000742s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000794s | 0.000790s | 0.000760s | byte equality observed |
| add_pointer_test.test | 10 | 0.000782s | 0.000773s | 0.000751s | byte equality observed |
| add_reference_test.test | 10 | 0.000778s | 0.000775s | 0.000755s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000764s | 0.000776s | 0.000769s | byte equality observed |
| add_volatile_test.test | 10 | 0.000765s | 0.000783s | 0.000749s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000824s | 0.000807s | 0.000796s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000788s | 0.000758s | 0.000775s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000806s | 0.000800s | 0.000810s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000779s | 0.000797s | 0.000762s | byte equality observed |
| alignment_of_test.test | 10 | 0.000757s | 0.000756s | 0.000732s | byte equality observed |
| common_type_2_test.test | 10 | 0.000763s | 0.000760s | 0.000760s | byte equality observed |
| common_type_3_test.test | 10 | 0.000753s | 0.000784s | 0.000745s | byte equality observed |
| common_type_4_test.test | 10 | 0.000767s | 0.000798s | 0.000770s | byte equality observed |
| common_type_5_test.test | 10 | 0.000777s | 0.000770s | 0.000794s | byte equality observed |
| common_type_6_test.test | 10 | 0.000771s | 0.000769s | 0.000794s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000781s | 0.000774s | 0.000763s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000755s | 0.000785s | 0.000780s | byte equality observed |
| common_type_test.test | 10 | 0.000778s | 0.000783s | 0.000764s | byte equality observed |
| conditional_test.test | 10 | 0.000780s | 0.000772s | 0.000764s | byte equality observed |
| conjunction_test.test | 10 | 0.000757s | 0.000758s | 0.000760s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000773s | 0.000756s | 0.000786s | byte equality observed |
| copy_cv_test.test | 10 | 0.000764s | 0.000780s | 0.000766s | byte equality observed |
| copy_reference_test.test | 10 | 0.000778s | 0.000776s | 0.000788s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000788s | 0.000787s | 0.000752s | byte equality observed |
| decay_test.test | 10 | 0.000780s | 0.000773s | 0.000779s | byte equality observed |
| detected_or_test.test | 10 | 0.000770s | 0.000750s | 0.000762s | byte equality observed |
| detected_test.test | 10 | 0.000750s | 0.000782s | 0.000748s | byte equality observed |
| disjunction_test.test | 10 | 0.000778s | 0.000771s | 0.000780s | byte equality observed |
| enable_if_test.test | 10 | 0.000786s | 0.000784s | 0.000777s | byte equality observed |
| extent_test.test | 10 | 0.000768s | 0.000782s | 0.000775s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000774s | 0.000770s | 0.000782s | byte equality observed |
| function_traits_test.test | 10 | 0.000787s | 0.000793s | 0.000789s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000779s | 0.000765s | 0.000765s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000772s | 0.000732s | 0.000796s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000777s | 0.000778s | 0.000760s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000767s | 0.000789s | 0.000779s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000776s | 0.000783s | 0.000767s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000761s | 0.000776s | 0.000794s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000764s | 0.000791s | 0.000792s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000760s | 0.000775s | 0.000766s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000754s | 0.000768s | 0.000791s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000775s | 0.000794s | 0.000771s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000767s | 0.000799s | 0.000774s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000777s | 0.000775s | 0.000764s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000757s | 0.000768s | 0.000765s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000765s | 0.000765s | 0.000766s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000747s | 0.000767s | 0.000759s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000779s | 0.000792s | 0.000774s | byte equality observed |
| has_complement_test.test | 10 | 0.000806s | 0.000774s | 0.000788s | byte equality observed |
| has_dereference_test.test | 10 | 0.000761s | 0.000765s | 0.000773s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000779s | 0.000769s | 0.000767s | byte equality observed |
| has_divides_test.test | 10 | 0.000788s | 0.000772s | 0.000749s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000774s | 0.000788s | 0.000775s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000780s | 0.000812s | 0.000765s | byte equality observed |
| has_greater_test.test | 10 | 0.000786s | 0.000786s | 0.000770s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000758s | 0.000793s | 0.000784s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000770s | 0.000791s | 0.000782s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000775s | 0.000759s | 0.000790s | byte equality observed |
| has_less_test.test | 10 | 0.000765s | 0.000766s | 0.000784s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000776s | 0.000767s | 0.000770s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000747s | 0.000765s | 0.000740s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000759s | 0.000785s | 0.000793s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000777s | 0.000759s | 0.000780s | byte equality observed |
| has_minus_test.test | 10 | 0.000770s | 0.000768s | 0.000782s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000789s | 0.000790s | 0.000799s | byte equality observed |
| has_modulus_test.test | 10 | 0.000762s | 0.000777s | 0.000789s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000747s | 0.000776s | 0.000778s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000774s | 0.000772s | 0.000751s | byte equality observed |
| has_negate_test.test | 10 | 0.000772s | 0.000788s | 0.000782s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000786s | 0.000763s | 0.000756s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000785s | 0.000784s | 0.000743s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000749s | 0.000757s | 0.000770s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000757s | 0.000751s | 0.000784s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000767s | 0.000757s | 0.000769s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000783s | 0.000767s | 0.000740s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000779s | 0.000775s | 0.000766s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000759s | 0.000774s | 0.000760s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000770s | 0.000773s | 0.000762s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000783s | 0.000770s | 0.000765s | byte equality observed |
| has_plus_test.test | 10 | 0.000768s | 0.000786s | 0.000787s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000759s | 0.000794s | 0.000792s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000761s | 0.000780s | 0.000800s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000758s | 0.000772s | 0.000786s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000773s | 0.000777s | 0.000799s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000778s | 0.000793s | 0.000779s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000766s | 0.000772s | 0.000760s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000773s | 0.000784s | 0.000773s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000770s | 0.000762s | 0.000758s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000785s | 0.000773s | 0.000765s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000761s | 0.000784s | 0.000761s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000760s | 0.000774s | 0.000784s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000759s | 0.000803s | 0.000783s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000765s | 0.000811s | 0.000776s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000748s | 0.000799s | 0.000799s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000781s | 0.000800s | 0.000803s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000799s | 0.000792s | 0.000777s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000802s | 0.000832s | 0.000783s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000774s | 0.000767s | 0.000755s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000769s | 0.000748s | 0.000756s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000775s | 0.000781s | 0.000765s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000775s | 0.000794s | 0.000756s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000761s | 0.000787s | 0.000763s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000758s | 0.000775s | 0.000778s | byte equality observed |
| integral_constant_test.test | 10 | 0.000361s | 0.000364s | 0.000749s | byte equality observed |
| is_abstract_test.test | 10 | 0.000765s | 0.000776s | 0.000786s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000781s | 0.000799s | 0.000770s | byte equality observed |
| is_array_test.test | 10 | 0.000772s | 0.000766s | 0.000745s | byte equality observed |
| is_assignable_test.test | 10 | 0.000773s | 0.000771s | 0.000763s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000745s | 0.000788s | 0.000775s | byte equality observed |
| is_base_of_test.test | 10 | 0.000758s | 0.000800s | 0.000787s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000764s | 0.000771s | 0.000766s | byte equality observed |
| is_class_test.test | 10 | 0.000765s | 0.000772s | 0.000762s | byte equality observed |
| is_complete_test.test | 10 | 0.000765s | 0.000800s | 0.000764s | byte equality observed |
| is_complex_test.test | 10 | 0.000762s | 0.000785s | 0.000755s | byte equality observed |
| is_compound_test.test | 10 | 0.000763s | 0.000778s | 0.000749s | byte equality observed |
| is_const_test.test | 10 | 0.000772s | 0.000806s | 0.000777s | byte equality observed |
| is_constructible_test.test | 10 | 0.000765s | 0.000782s | 0.000763s | byte equality observed |
| is_convertible_test.test | 10 | 0.000765s | 0.000785s | 0.000767s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000751s | 0.000741s | 0.000772s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000744s | 0.000770s | 0.000762s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000763s | 0.000766s | 0.000769s | byte equality observed |
| is_destructible_test.test | 10 | 0.000756s | 0.000750s | 0.000738s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000763s | 0.000773s | 0.000753s | byte equality observed |
| is_detected_test.test | 10 | 0.000776s | 0.000778s | 0.000780s | byte equality observed |
| is_empty_test.test | 10 | 0.000749s | 0.000792s | 0.000758s | byte equality observed |
| is_enum_test.test | 10 | 0.000754s | 0.000772s | 0.000780s | byte equality observed |
| is_final_test.test | 10 | 0.000772s | 0.000742s | 0.000766s | byte equality observed |
| is_float_test.test | 10 | 0.000769s | 0.000749s | 0.000761s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000766s | 0.000761s | 0.000762s | byte equality observed |
| is_function_test.test | 10 | 0.000769s | 0.000780s | 0.000783s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000777s | 0.000759s | 0.000782s | byte equality observed |
| is_integral_test.test | 10 | 0.000786s | 0.000781s | 0.000792s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000769s | 0.000774s | 0.000769s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000758s | 0.000777s | 0.000763s | byte equality observed |
| is_member_func_test.test | 10 | 0.000774s | 0.000779s | 0.000768s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000779s | 0.000778s | 0.000766s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000775s | 0.000764s | 0.000785s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000773s | 0.000748s | 0.000757s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000757s | 0.000790s | 0.000779s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000756s | 0.000759s | 0.000763s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000766s | 0.000781s | 0.000750s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000785s | 0.000773s | 0.000764s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000769s | 0.000778s | 0.000766s | byte equality observed |
| is_object_test.test | 10 | 0.000779s | 0.000744s | 0.000768s | byte equality observed |
| is_pod_test.test | 10 | 0.000754s | 0.000767s | 0.000797s | byte equality observed |
| is_pointer_test.test | 10 | 0.000768s | 0.000769s | 0.000765s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000765s | 0.000768s | 0.000776s | byte equality observed |
| is_reference_test.test | 10 | 0.000767s | 0.000793s | 0.000763s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000765s | 0.000763s | 0.000747s | byte equality observed |
| is_same_test.test | 10 | 0.000758s | 0.000766s | 0.000757s | byte equality observed |
| is_scalar_test.test | 10 | 0.000763s | 0.000761s | 0.000750s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000780s | 0.000760s | 0.000745s | byte equality observed |
| is_signed_test.test | 10 | 0.000766s | 0.000763s | 0.000751s | byte equality observed |
| is_stateless_test.test | 10 | 0.000739s | 0.000791s | 0.000767s | byte equality observed |
| is_swappable_test.test | 10 | 0.000765s | 0.000775s | 0.000756s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000767s | 0.000772s | 0.000792s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000777s | 0.000787s | 0.000793s | byte equality observed |
| is_union_test.test | 10 | 0.000740s | 0.000773s | 0.000767s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000767s | 0.000774s | 0.000748s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000771s | 0.000766s | 0.000763s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000743s | 0.000773s | 0.000761s | byte equality observed |
| is_void_test.test | 10 | 0.000765s | 0.000767s | 0.000759s | byte equality observed |
| is_volatile_test.test | 10 | 0.000755s | 0.000749s | 0.000784s | byte equality observed |
| make_signed_test.test | 10 | 0.000760s | 0.000760s | 0.000767s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000731s | 0.000770s | 0.000758s | byte equality observed |
| make_void_test.test | 10 | 0.000758s | 0.000780s | 0.000765s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000362s | 0.000360s | 0.000750s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000358s | 0.000362s | 0.000745s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000357s | 0.000369s | 0.000759s | byte equality observed |
| negation_test.test | 10 | 0.000759s | 0.000763s | 0.000768s | byte equality observed |
| promote_basic_test.test | 10 | 0.000359s | 0.000371s | 0.000763s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000360s | 0.000357s | 0.000757s | byte equality observed |
| promote_enum_test.test | 10 | 0.000352s | 0.000363s | 0.000763s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000355s | 0.000363s | 0.000785s | byte equality observed |
| rank_test.test | 10 | 0.000764s | 0.000771s | 0.000781s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000750s | 0.000764s | 0.000792s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000789s | 0.000793s | 0.000764s | byte equality observed |
| remove_const_test.test | 10 | 0.000771s | 0.000797s | 0.000769s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000767s | 0.000812s | 0.000775s | byte equality observed |
| remove_cv_test.test | 10 | 0.000756s | 0.000798s | 0.000783s | byte equality observed |
| remove_extent_test.test | 10 | 0.000776s | 0.000773s | 0.000766s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000791s | 0.000772s | 0.000766s | byte equality observed |
| remove_reference_test.test | 10 | 0.000764s | 0.000768s | 0.000767s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000747s | 0.000799s | 0.000804s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000768s | 0.000796s | 0.000786s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000779s | 0.000786s | 0.000781s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000773s | 0.000784s | 0.000772s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000780s | 0.000766s | 0.000772s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000778s | 0.000762s | 0.000771s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000781s | 0.000758s | 0.000771s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000765s | 0.000777s | 0.000794s | byte equality observed |
| type_identity_test.test | 10 | 0.000781s | 0.000773s | 0.000787s | byte equality observed |
| type_traits_test.test | 10 | 0.000360s | 0.000370s | 0.000798s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000819s | 0.000803s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
