# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.093894 | 0.268845 | 0.380636 | 0.001191 | 0.001202 | 0.001103 |
| type_traits_test.test | RUN | 0.129351 | 0.275232 | 0.370900 | 0.000477 | 0.000515 | 0.001063 |
| type_identity_test.test | RUN | 0.247527 | 0.920952 | 1.929144 | 0.001163 | 0.001186 | 0.001125 |
| tricky_rvalue_test.test | RUN | 0.085244 | 0.215456 | 0.296048 | 0.001237 | 0.001201 | 0.001132 |
| tricky_partial_spec_test.test | RUN | 0.100837 | 0.303501 | 0.480570 | 0.001019 | 0.001132 | 0.001178 |
| tricky_is_enum_test.test | RUN | 0.080886 | 0.198975 | 0.265913 | 0.001116 | 0.000863 | 0.001173 |
| tricky_incomplete_type_test.test | RUN | 0.129049 | 0.301600 | 0.428515 | 0.001019 | 0.001110 | 0.000985 |
| tricky_function_type_test.test | RUN | 0.106063 | 0.325922 | 0.511437 | 0.001077 | 0.001155 | 0.001132 |
| tricky_add_pointer_test.test | RUN | 0.157551 | 0.548760 | 1.092245 | 0.001102 | 0.001150 | 0.001126 |
| tricky_abstract_type_test.test | RUN | 0.082111 | 0.203498 | 0.282173 | 0.001096 | 0.001108 | 0.001095 |
| remove_volatile_test.test | RUN | 0.217498 | 0.798461 | 1.735746 | 0.001074 | 0.001226 | 0.001135 |
| remove_reference_test.test | RUN | 0.219227 | 0.835797 | 1.817001 | 0.001037 | 0.001217 | 0.001075 |
| remove_pointer_test.test | RUN | 0.238306 | 0.881613 | 1.907918 | 0.001152 | 0.001173 | 0.001104 |
| remove_extent_test.test | RUN | 0.229526 | 0.839022 | 1.819829 | 0.001154 | 0.001196 | 0.001117 |
| remove_cv_test.test | RUN | 0.224619 | 0.845734 | 1.838797 | 0.001109 | 0.001257 | 0.001101 |
| remove_cv_ref_test.test | RUN | 0.470923 | 2.063317 | 4.394363 | 0.001022 | 0.001214 | 0.001062 |
| remove_const_test.test | RUN | 0.218163 | 0.797181 | 1.744615 | 0.001232 | 0.001143 | 0.001180 |
| remove_bounds_test.test | RUN | 0.226042 | 0.844384 | 1.834205 | 0.001235 | 0.001166 | 0.001092 |
| remove_all_extents_test.test | RUN | 0.229104 | 0.841569 | 1.750558 | 0.001063 | 0.001313 | 0.000988 |
| rank_test.test | RUN | 0.081741 | 0.206353 | 0.299662 | 0.001009 | 0.001043 | 0.001090 |
| promote_mpl_test.test | RUN | 0.068978 | 0.189993 | 0.211450 | 0.000451 | 0.000442 | 0.001155 |
| promote_enum_test.test | RUN | 0.014575 | 0.042173 | 0.051267 | 0.000429 | 0.000489 | 0.001103 |
| promote_enum_msvc_bug_test.test | RUN | 0.013133 | 0.037973 | 0.045008 | 0.000459 | 0.000516 | 0.001092 |
| promote_basic_test.test | RUN | 0.016851 | 0.051293 | 0.051590 | 0.000448 | 0.000467 | 0.000949 |
| negation_test.test | RUN | 0.077613 | 0.191359 | 0.263602 | 0.001082 | 0.001315 | 0.001032 |
| mpl_interop_test3.test | RUN | 0.065849 | 0.193807 | 0.197127 | 0.000372 | 0.000490 | 0.001164 |
| mpl_interop_test2.test | RUN | 0.023381 | 0.050287 | 0.053543 | 0.000454 | 0.000443 | 0.001016 |
| mpl_interop_test1.test | RUN | 0.012135 | 0.035156 | 0.036309 | 0.000464 | 0.000456 | 0.001141 |
| make_void_test.test | RUN | 0.084144 | 0.201862 | 0.290804 | 0.001129 | 0.001207 | 0.001192 |
| make_unsigned_test.test | RUN | 0.096153 | 0.274354 | 0.400097 | 0.001195 | 0.001091 | 0.001042 |
| make_signed_test.test | RUN | 0.095662 | 0.276984 | 0.396957 | 0.001037 | 0.001195 | 0.001020 |
| is_volatile_test.test | RUN | 0.088400 | 0.239593 | 0.331418 | 0.000968 | 0.001126 | 0.001059 |
| is_void_test.test | RUN | 0.081511 | 0.213032 | 0.313800 | 0.001133 | 0.001122 | 0.001162 |
| is_virtual_base_of_test.test | RUN | 0.093863 | 0.283346 | 0.424866 | 0.001055 | 0.001004 | 0.001083 |
| is_unsigned_test.test | RUN | 0.086529 | 0.230231 | 0.313478 | 0.001029 | 0.001111 | 0.001127 |
| is_unscoped_enum_test.test | RUN | 0.084388 | 0.207706 | 0.261980 | 0.001031 | 0.001010 | 0.001068 |
| is_union_test.test | RUN | 0.088332 | 0.253359 | 0.387235 | 0.001182 | 0.001221 | 0.001104 |
| is_unbounded_array_test.test | RUN | 0.082568 | 0.221066 | 0.308943 | 0.001100 | 0.001183 | 0.001106 |
| is_trivially_copyable_test.test | RUN | 0.132524 | 0.454198 | 0.772471 | 0.001097 | 0.001197 | 0.000980 |
| is_swappable_test.test | RUN | 0.113158 | 0.345378 | 0.566204 | 0.000924 | 0.001207 | 0.001182 |
| is_stateless_test.test | RUN | 0.123074 | 0.400063 | 0.663172 | 0.001151 | 0.001100 | 0.001246 |
| is_signed_test.test | RUN | 0.087821 | 0.225934 | 0.317212 | 0.001020 | 0.001305 | 0.001031 |
| is_scoped_enum_test.test | RUN | 0.081724 | 0.206268 | 0.272537 | 0.001145 | 0.000996 | 0.001020 |
| is_scalar_test.test | RUN | 0.108969 | 0.361725 | 0.577837 | 0.001005 | 0.001143 | 0.001084 |
| is_same_test.test | RUN | 0.082410 | 0.218106 | 0.309994 | 0.001041 | 0.001062 | 0.001126 |
| is_rvalue_reference_test.test | RUN | 0.088740 | 0.244588 | 0.355585 | 0.001015 | 0.001017 | 0.001168 |
| is_reference_test.test | RUN | 0.087013 | 0.245894 | 0.359677 | 0.001097 | 0.000963 | 0.001012 |
| is_polymorphic_test.test | RUN | 0.091940 | 0.256097 | 0.380721 | 0.000975 | 0.001231 | 0.001120 |
| is_pointer_test.test | RUN | 0.088733 | 0.255983 | 0.362855 | 0.001130 | 0.001066 | 0.001108 |
| is_pod_test.test | RUN | 0.118095 | 0.399280 | 0.659812 | 0.001194 | 0.001085 | 0.001169 |
| is_object_test.test | RUN | 0.082319 | 0.215653 | 0.287716 | 0.000958 | 0.001203 | 0.001163 |
| is_nothrow_swappable_test.test | RUN | 0.118573 | 0.385312 | 0.647494 | 0.001077 | 0.001260 | 0.001141 |
| is_nothrow_move_constructible_test.test | RUN | 0.115462 | 0.388886 | 0.650726 | 0.001147 | 0.001155 | 0.001320 |
| is_nothrow_move_assignable_test.test | RUN | 0.116605 | 0.394153 | 0.642624 | 0.001052 | 0.001067 | 0.001082 |
| is_noncopyable_test.test | RUN | 0.082704 | 0.215586 | 0.299832 | 0.001017 | 0.001061 | 0.001079 |
| is_member_pointer_test.test | RUN | 0.082602 | 0.218653 | 0.301568 | 0.000993 | 0.001204 | 0.001072 |
| is_member_obj_test.test | RUN | 0.081743 | 0.217809 | 0.314878 | 0.001157 | 0.001174 | 0.001030 |
| is_member_func_test.test | RUN | 0.088468 | 0.236236 | 0.328389 | 0.001061 | 0.001099 | 0.001176 |
| is_lvalue_reference_test.test | RUN | 0.084058 | 0.243879 | 0.346728 | 0.001082 | 0.000979 | 0.000968 |
| is_list_constructible_test.test | RUN | 0.102084 | 0.286788 | 0.402434 | 0.001041 | 0.001117 | 0.001186 |
| is_integral_test.test | RUN | 0.104865 | 0.340476 | 0.544752 | 0.001196 | 0.001054 | 0.001083 |
| is_fundamental_test.test | RUN | 0.106000 | 0.350725 | 0.564778 | 0.000964 | 0.000974 | 0.001226 |
| is_function_test.test | RUN | 0.085322 | 0.232068 | 0.329266 | 0.001086 | 0.001249 | 0.001169 |
| is_floating_point_test.test | RUN | 0.089279 | 0.238189 | 0.366087 | 0.000954 | 0.001137 | 0.001198 |
| is_float_test.test | RUN | 0.086024 | 0.246654 | 0.369833 | 0.001055 | 0.001043 | 0.001211 |
| is_final_test.test | RUN | 0.093349 | 0.251825 | 0.366077 | 0.001056 | 0.001125 | 0.001007 |
| is_enum_test.test | RUN | 0.079877 | 0.211465 | 0.288959 | 0.000924 | 0.001071 | 0.001233 |
| is_empty_test.test | RUN | 0.089257 | 0.232817 | 0.329445 | 0.000993 | 0.001259 | 0.001248 |
| is_detected_test.test | RUN | 0.079512 | 0.197070 | 0.268149 | 0.001219 | 0.001044 | 0.001239 |
| is_detected_exact_test.test | RUN | 0.080763 | 0.197875 | 0.264196 | 0.001025 | 0.000961 | 0.001167 |
| is_destructible_test.test | RUN | 0.113794 | 0.383420 | 0.652350 | 0.001039 | 0.001197 | 0.001142 |
| is_default_constr_test.test | RUN | 0.116538 | 0.395032 | 0.652195 | 0.001041 | 0.001090 | 0.001143 |
| is_copy_constructible_test.test | RUN | 0.122317 | 0.418125 | 0.714774 | 0.001266 | 0.001201 | 0.001003 |
| is_copy_assignable_test.test | RUN | 0.121829 | 0.420820 | 0.703215 | 0.001039 | 0.001100 | 0.001068 |
| is_convertible_test.test | RUN | 0.111783 | 0.369819 | 0.580271 | 0.001040 | 0.001151 | 0.001104 |
| is_constructible_test.test | RUN | 0.096196 | 0.269264 | 0.411748 | 0.001043 | 0.001243 | 0.001151 |
| is_const_test.test | RUN | 0.085520 | 0.231688 | 0.332161 | 0.001100 | 0.001164 | 0.001054 |
| is_compound_test.test | RUN | 0.081451 | 0.206708 | 0.274565 | 0.001080 | 0.000994 | 0.001075 |
| is_complex_test.test | RUN | 0.106722 | 0.267780 | 0.379186 | 0.001054 | 0.001217 | 0.001050 |
| is_complete_test.test | RUN | 0.095280 | 0.276414 | 0.428390 | 0.001063 | 0.001144 | 0.001220 |
| is_class_test.test | RUN | 0.086137 | 0.245995 | 0.358704 | 0.000940 | 0.001036 | 0.001094 |
| is_bounded_array_test.test | RUN | 0.084412 | 0.219035 | 0.299324 | 0.001009 | 0.001162 | 0.001073 |
| is_base_of_test.test | RUN | 0.085992 | 0.239080 | 0.354332 | 0.000926 | 0.001105 | 0.001225 |
| is_base_and_derived_test.test | RUN | 0.086190 | 0.235921 | 0.344354 | 0.000964 | 0.001251 | 0.001075 |
| is_assignable_test.test | RUN | 0.108358 | 0.338152 | 0.521379 | 0.001116 | 0.001070 | 0.001174 |
| is_array_test.test | RUN | 0.085845 | 0.231850 | 0.327193 | 0.001029 | 0.001055 | 0.001049 |
| is_arithmetic_test.test | RUN | 0.103438 | 0.340174 | 0.560810 | 0.001220 | 0.001138 | 0.001160 |
| is_abstract_test.test | RUN | 0.196785 | 0.916046 | 2.002726 | 0.001065 | 0.001146 | 0.001074 |
| integral_constant_test.test | RUN | 0.012205 | 0.036239 | 0.036591 | 0.000438 | 0.000492 | 0.001056 |
| has_virtual_destructor_test.test | RUN | 0.090363 | 0.263616 | 0.405984 | 0.001042 | 0.001126 | 0.001136 |
| has_unary_plus_test.test | RUN | 0.172446 | 0.939677 | 1.454583 | 0.001103 | 0.001140 | 0.001046 |
| has_unary_minus_test.test | RUN | 0.177399 | 0.937169 | 1.414041 | 0.001152 | 0.001118 | 0.001117 |
| has_trivial_move_constructor_test.test | RUN | 0.122535 | 0.414212 | 0.679886 | 0.001074 | 0.001133 | 0.001230 |
| has_trivial_move_assign_test.test | RUN | 0.120068 | 0.397439 | 0.671014 | 0.001043 | 0.001271 | 0.001170 |
| has_trivial_destructor_test.test | RUN | 0.116152 | 0.403585 | 0.669133 | 0.000841 | 0.001179 | 0.001121 |
| has_trivial_copy_test.test | RUN | 0.120391 | 0.426447 | 0.710127 | 0.001235 | 0.001306 | 0.001194 |
| has_trivial_constr_test.test | RUN | 0.121563 | 0.428444 | 0.714239 | 0.001045 | 0.001219 | 0.001109 |
| has_trivial_assign_test.test | RUN | 0.114626 | 0.421723 | 0.702691 | 0.001118 | 0.001247 | 0.001231 |
| has_right_shift_test.test | RUN | 0.188995 | 0.767101 | 1.589093 | 0.001240 | 0.001042 | 0.001133 |
| has_right_shift_assign_test.test | RUN | 0.178946 | 0.733480 | 1.433716 | 0.001083 | 0.001259 | 0.001069 |
| has_prefix_classes3_test.test | RUN | 0.128526 | 0.443001 | 0.742725 | 0.001084 | 0.001049 | 0.001172 |
| has_prefix_classes2_test.test | RUN | 0.127390 | 0.432903 | 0.747311 | 0.000962 | 0.001142 | 0.001172 |
| has_prefix_classes1_test.test | RUN | 0.130312 | 0.429290 | 0.688332 | 0.001313 | 0.001128 | 0.001165 |
| has_prefix_classes0_test.test | RUN | 0.129785 | 0.431117 | 0.732034 | 0.001056 | 0.001296 | 0.001190 |
| has_pre_increment_test.test | RUN | 0.175032 | 0.987149 | 1.436423 | 0.001030 | 0.001153 | 0.001140 |
| has_pre_decrement_test.test | RUN | 0.177727 | 0.963491 | 1.413574 | 0.000976 | 0.001114 | 0.001184 |
| has_postfix_classes3_test.test | RUN | 0.129198 | 0.428148 | 0.750892 | 0.001136 | 0.001092 | 0.001174 |
| has_postfix_classes2_test.test | RUN | 0.130666 | 0.420202 | 0.709418 | 0.001168 | 0.001208 | 0.001026 |
| has_postfix_classes1_test.test | RUN | 0.130257 | 0.445241 | 0.723296 | 0.001040 | 0.001181 | 0.001278 |
| has_postfix_classes0_test.test | RUN | 0.130291 | 0.441134 | 0.746661 | 0.001001 | 0.001225 | 0.001112 |
| has_post_increment_test.test | RUN | 0.176841 | 0.940568 | 1.458777 | 0.001132 | 0.001184 | 0.001164 |
| has_post_decrement_test.test | RUN | 0.177451 | 0.933474 | 1.449191 | 0.001054 | 0.001164 | 0.001048 |
| has_plus_test.test | RUN | 0.180750 | 0.716868 | 1.436592 | 0.001103 | 0.001138 | 0.001219 |
| has_plus_assign_test.test | RUN | 0.188789 | 0.732792 | 1.416255 | 0.001012 | 0.001179 | 0.001019 |
| has_operator_new_test.test | RUN | 0.117309 | 0.376247 | 0.658842 | 0.001276 | 0.001262 | 0.001130 |
| has_nothrow_destructor_test.test | RUN | 0.125817 | 0.426830 | 0.709895 | 0.001142 | 0.001104 | 0.001100 |
| has_nothrow_copy_test.test | RUN | 0.119169 | 0.403906 | 0.682248 | 0.001084 | 0.001218 | 0.001228 |
| has_nothrow_constr_test.test | RUN | 0.115019 | 0.395908 | 0.664888 | 0.001001 | 0.001120 | 0.001062 |
| has_nothrow_assign_test.test | RUN | 0.114832 | 0.386869 | 0.645688 | 0.001170 | 0.001156 | 0.001104 |
| has_not_equal_to_test.test | RUN | 0.180878 | 0.941655 | 1.471155 | 0.001099 | 0.001284 | 0.001262 |
| has_negate_test.test | RUN | 0.171542 | 0.718795 | 1.372074 | 0.001133 | 0.001139 | 0.001344 |
| has_multiplies_test.test | RUN | 0.177175 | 0.723488 | 1.482413 | 0.001062 | 0.000943 | 0.001192 |
| has_multiplies_assign_test.test | RUN | 0.179429 | 0.727239 | 1.477191 | 0.001169 | 0.001183 | 0.001161 |
| has_modulus_test.test | RUN | 0.178079 | 0.727925 | 1.379888 | 0.001196 | 0.001270 | 0.001114 |
| has_modulus_assign_test.test | RUN | 0.178323 | 0.723359 | 1.464714 | 0.001085 | 0.001190 | 0.001252 |
| has_minus_test.test | RUN | 0.180431 | 0.735555 | 1.432412 | 0.001065 | 0.001021 | 0.001201 |
| has_minus_assign_test.test | RUN | 0.182105 | 0.734415 | 1.478031 | 0.001140 | 0.001319 | 0.001152 |
| has_logical_or_test.test | RUN | 0.177647 | 0.744255 | 1.409960 | 0.001184 | 0.001293 | 0.001242 |
| has_logical_not_test.test | RUN | 0.174065 | 0.715975 | 1.419355 | 0.001016 | 0.001124 | 0.001109 |
| has_logical_and_test.test | RUN | 0.180362 | 0.736367 | 1.425382 | 0.001018 | 0.000934 | 0.001098 |
| has_less_test.test | RUN | 0.175884 | 0.913647 | 1.438544 | 0.001088 | 0.001144 | 0.001078 |
| has_less_equal_test.test | RUN | 0.179404 | 0.929885 | 1.431082 | 0.001160 | 0.001276 | 0.001163 |
| has_left_shift_test.test | RUN | 0.206379 | 0.927053 | 1.840170 | 0.001002 | 0.001109 | 0.000992 |
| has_left_shift_assign_test.test | RUN | 0.178229 | 0.744891 | 1.424394 | 0.000964 | 0.001428 | 0.001248 |
| has_greater_test.test | RUN | 0.178527 | 0.917549 | 1.461762 | 0.001150 | 0.001147 | 0.001113 |
| has_greater_equal_test.test | RUN | 0.179810 | 0.930865 | 1.409582 | 0.001042 | 0.001240 | 0.001159 |
| has_equal_to_test.test | RUN | 0.179975 | 0.934825 | 1.440297 | 0.001083 | 0.001299 | 0.001137 |
| has_divides_test.test | RUN | 0.178116 | 0.721594 | 1.490849 | 0.001168 | 0.001124 | 0.001029 |
| has_divides_assign_test.test | RUN | 0.183113 | 0.730156 | 1.479099 | 0.001149 | 0.001240 | 0.000956 |
| has_dereference_test.test | RUN | 0.177062 | 0.711982 | 1.344459 | 0.001133 | 0.001131 | 0.001246 |
| has_complement_test.test | RUN | 0.174224 | 0.942214 | 1.510347 | 0.001136 | 0.001133 | 0.001057 |
| has_bit_xor_test.test | RUN | 0.178752 | 0.732650 | 1.428830 | 0.000984 | 0.001141 | 0.001087 |
| has_bit_xor_assign_test.test | RUN | 0.179191 | 0.724992 | 1.487256 | 0.001197 | 0.001263 | 0.001043 |
| has_bit_or_test.test | RUN | 0.180469 | 0.734637 | 1.416333 | 0.001123 | 0.001274 | 0.001119 |
| has_bit_or_assign_test.test | RUN | 0.181347 | 0.719774 | 1.425360 | 0.001128 | 0.001227 | 0.001182 |
| has_bit_and_test.test | RUN | 0.175588 | 0.738111 | 1.468727 | 0.001023 | 0.001159 | 0.001116 |
| has_bit_and_assign_test.test | RUN | 0.179541 | 0.717310 | 1.477181 | 0.001066 | 0.001238 | 0.001054 |
| has_binary_classes9_test.test | RUN | 0.197778 | 0.871900 | 1.618389 | 0.001149 | 0.001343 | 0.001180 |
| has_binary_classes8_test.test | RUN | 0.196438 | 0.886592 | 1.618793 | 0.001101 | 0.001097 | 0.001164 |
| has_binary_classes7_test.test | RUN | 0.193169 | 0.858356 | 1.707649 | 0.001077 | 0.001177 | 0.000966 |
| has_binary_classes6_test.test | RUN | 0.192890 | 0.835618 | 1.711768 | 0.001145 | 0.001148 | 0.001092 |
| has_binary_classes5_test.test | RUN | 0.194459 | 0.858715 | 1.618413 | 0.001047 | 0.001351 | 0.001153 |
| has_binary_classes4_test.test | RUN | 0.194969 | 0.870984 | 1.678002 | 0.001097 | 0.001326 | 0.001074 |
| has_binary_classes3_test.test | RUN | 0.197530 | 0.883761 | 1.656563 | 0.001081 | 0.001206 | 0.001070 |
| has_binary_classes2_test.test | RUN | 0.196298 | 0.888997 | 1.659197 | 0.001227 | 0.001283 | 0.001129 |
| has_binary_classes1_test.test | RUN | 0.195117 | 0.872565 | 1.629416 | 0.001067 | 0.001243 | 0.001044 |
| has_binary_classes0_test.test | RUN | 0.198593 | 0.895083 | 1.627670 | 0.001032 | 0.001126 | 0.001202 |
| function_traits_test.test | RUN | 0.088562 | 0.238430 | 0.320698 | 0.001032 | 0.001241 | 0.001069 |
| floating_point_promotion_test.test | RUN | 0.085561 | 0.226137 | 0.329100 | 0.001095 | 0.001246 | 0.001104 |
| extent_test.test | RUN | 0.087310 | 0.235218 | 0.337452 | 0.001034 | 0.001219 | 0.001012 |
| enable_if_test.test | RUN | 0.079776 | 0.197556 | 0.268004 | 0.001049 | 0.001252 | 0.001183 |
| disjunction_test.test | RUN | 0.078756 | 0.205809 | 0.284855 | 0.001022 | 0.001042 | 0.001037 |
| detected_test.test | RUN | 0.076204 | 0.196871 | 0.259265 | 0.001049 | 0.001129 | 0.001071 |
| detected_or_test.test | RUN | 0.080966 | 0.209108 | 0.272256 | 0.001106 | 0.001119 | 0.001159 |
| decay_test.test | RUN | 0.218625 | 0.780199 | 1.561734 | 0.001180 | 0.001167 | 0.001200 |
| cxx14_aliases_test.test | RUN | 0.128738 | 0.296374 | 0.450825 | 0.001158 | 0.001080 | 0.001077 |
| copy_reference_test.test | RUN | 0.084864 | 0.203651 | 0.268169 | 0.001088 | 0.001135 | 0.001157 |
| copy_cv_test.test | RUN | 0.084580 | 0.217884 | 0.291444 | 0.001006 | 0.001150 | 0.001125 |
| copy_cv_ref_test.test | RUN | 0.116946 | 0.354339 | 0.645699 | 0.001086 | 0.001129 | 0.001071 |
| conjunction_test.test | RUN | 0.080260 | 0.209085 | 0.287449 | 0.001177 | 0.001001 | 0.001080 |
| conditional_test.test | RUN | 0.082571 | 0.197041 | 0.281313 | 0.001022 | 0.001098 | 0.001000 |
| common_type_test.test | RUN | 0.110464 | 0.311313 | 0.529139 | 0.001065 | 0.001134 | 0.001157 |
| common_type_sfinae_test.test | RUN | 0.080452 | 0.192875 | 0.256819 | 0.001043 | 0.001077 | 0.001106 |
| common_type_sfinae2_test.test | RUN | 0.081332 | 0.205697 | 0.275893 | 0.001063 | 0.001140 | 0.001133 |
| common_type_6_test.test | RUN | 0.087116 | 0.210453 | 0.295911 | 0.000967 | 0.000839 | 0.001124 |
| common_type_5_test.test | RUN | 0.084342 | 0.207199 | 0.288641 | 0.001058 | 0.001210 | 0.001128 |
| common_type_4_test.test | RUN | 0.089526 | 0.229237 | 0.351494 | 0.001027 | 0.001090 | 0.001054 |
| common_type_3_test.test | RUN | 0.077970 | 0.188776 | 0.249516 | 0.001129 | 0.001037 | 0.001064 |
| common_type_2_test.test | RUN | 0.109236 | 0.309143 | 0.519604 | 0.001082 | 0.001156 | 0.001143 |
| alignment_of_test.test | RUN | 0.083655 | 0.247776 | 0.345788 | 0.001068 | 0.001192 | 0.001001 |
| alignment_of_a2_test.test | RUN | 0.086714 | 0.251496 | 0.338823 | 0.001122 | 0.001056 | 0.001113 |
| aligned_storage_test.test | RUN | 0.087762 | 0.242176 | 0.313282 | 0.001064 | 0.001236 | 0.001068 |
| aligned_storage_empy_test.test | RUN | 0.103112 | 0.270838 | 0.424906 | 0.001040 | 0.001242 | 0.001074 |
| aligned_storage_a2_test.test | RUN | 0.089184 | 0.240422 | 0.319664 | 0.001089 | 0.001274 | 0.000998 |
| add_volatile_test.test | RUN | 0.191294 | 0.694825 | 1.480178 | 0.001266 | 0.001121 | 0.001107 |
| add_rvalue_reference_test.test | RUN | 0.218866 | 0.783323 | 1.678567 | 0.001152 | 0.001014 | 0.001081 |
| add_reference_test.test | RUN | 0.212530 | 0.765590 | 1.662054 | 0.000995 | 0.001136 | 0.001098 |
| add_pointer_test.test | RUN | 0.137261 | 0.439970 | 0.873996 | 0.001033 | 0.001157 | 0.001124 |
| add_lvalue_reference_test.test | RUN | 0.211970 | 0.761108 | 1.656606 | 0.001211 | 0.001202 | 0.001226 |
| add_cv_test.test | RUN | 0.201195 | 0.722639 | 1.561513 | 0.001084 | 0.001133 | 0.001190 |
| add_const_test.test | RUN | 0.202042 | 0.725864 | 1.551606 | 0.000996 | 0.001016 | 0.001150 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.079415 | 0.190597 | 0.254277 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.078196 | 0.193855 | 0.259922 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.073591 | 0.184868 | 0.247288 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.075117 | 0.186811 | 0.247136 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.076285 | 0.185487 | 0.245575 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.076008 | 0.183670 | 0.248074 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.075680 | 0.187541 | 0.247678 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.075812 | 0.181196 | 0.251805 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.072442 | 0.184005 | 0.249931 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.076226 | 0.186420 | 0.249561 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.073593 | 0.184284 | 0.245812 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.075879 | 0.184044 | 0.247112 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.076291 | 0.183769 | 0.246428 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.074838 | 0.188054 | 0.249125 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.073704 | 0.184133 | 0.244655 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.075082 | 0.181690 | 0.249686 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.075710 | 0.184211 | 0.249477 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.075385 | 0.189084 | 0.253239 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.073737 | 0.187250 | 0.247397 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.075151 | 0.182647 | 0.247251 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.074792 | 0.184319 | 0.247919 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.077043 | 0.186464 | 0.247677 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.117968 | 0.398875 | 0.665664 | 0.001258 | 0.001159 | 0.001205 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.113383 | 0.399447 | 0.671328 | 0.001106 | 0.001311 | 0.001153 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.118248 | 0.402805 | 0.681283 | 0.001059 | 0.001275 | 0.001039 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.117400 | 0.401046 | 0.640455 | 0.000742 | 0.000781 | 0.000784 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.074498 | 0.298626 | 0.410642 | 0.000707 | 0.000773 | 0.000840 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.007×, 0.993× | 1.006× |
| clang | 1.022× | 1.023×, 1.022× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000774s | 0.000773s | 0.000773s | byte equality observed |
| add_cv_test.test | 10 | 0.000763s | 0.000789s | 0.000751s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000763s | 0.000793s | 0.000760s | byte equality observed |
| add_pointer_test.test | 10 | 0.000773s | 0.000790s | 0.000786s | byte equality observed |
| add_reference_test.test | 10 | 0.000794s | 0.000791s | 0.000753s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000782s | 0.000800s | 0.000759s | byte equality observed |
| add_volatile_test.test | 10 | 0.000770s | 0.000776s | 0.000786s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000805s | 0.000797s | 0.000804s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000771s | 0.000759s | 0.000778s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000806s | 0.000826s | 0.000829s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000789s | 0.000788s | 0.000784s | byte equality observed |
| alignment_of_test.test | 10 | 0.000761s | 0.000766s | 0.000758s | byte equality observed |
| common_type_2_test.test | 10 | 0.000773s | 0.000772s | 0.000748s | byte equality observed |
| common_type_3_test.test | 10 | 0.000752s | 0.000766s | 0.000759s | byte equality observed |
| common_type_4_test.test | 10 | 0.000770s | 0.000782s | 0.000751s | byte equality observed |
| common_type_5_test.test | 10 | 0.000771s | 0.000763s | 0.000751s | byte equality observed |
| common_type_6_test.test | 10 | 0.000774s | 0.000790s | 0.000751s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000777s | 0.000766s | 0.000731s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000772s | 0.000791s | 0.000753s | byte equality observed |
| common_type_test.test | 10 | 0.000772s | 0.000774s | 0.000779s | byte equality observed |
| conditional_test.test | 10 | 0.000765s | 0.000777s | 0.000797s | byte equality observed |
| conjunction_test.test | 10 | 0.000772s | 0.000742s | 0.000774s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000781s | 0.000744s | 0.000774s | byte equality observed |
| copy_cv_test.test | 10 | 0.000769s | 0.000775s | 0.000766s | byte equality observed |
| copy_reference_test.test | 10 | 0.000776s | 0.000768s | 0.000760s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000773s | 0.000781s | 0.000752s | byte equality observed |
| decay_test.test | 10 | 0.000797s | 0.000786s | 0.000776s | byte equality observed |
| detected_or_test.test | 10 | 0.000762s | 0.000792s | 0.000786s | byte equality observed |
| detected_test.test | 10 | 0.000768s | 0.000787s | 0.000780s | byte equality observed |
| disjunction_test.test | 10 | 0.000752s | 0.000787s | 0.000775s | byte equality observed |
| enable_if_test.test | 10 | 0.000766s | 0.000737s | 0.000792s | byte equality observed |
| extent_test.test | 10 | 0.000786s | 0.000775s | 0.000792s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000780s | 0.000773s | 0.000805s | byte equality observed |
| function_traits_test.test | 10 | 0.000785s | 0.000769s | 0.000786s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000784s | 0.000750s | 0.000781s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000775s | 0.000774s | 0.000796s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000742s | 0.000762s | 0.000780s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000753s | 0.000784s | 0.000771s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000749s | 0.000773s | 0.000779s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000754s | 0.000790s | 0.000797s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000763s | 0.000779s | 0.000754s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000794s | 0.000740s | 0.000781s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000766s | 0.000752s | 0.000770s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000777s | 0.000778s | 0.000752s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000760s | 0.000765s | 0.000785s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000765s | 0.000774s | 0.000765s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000786s | 0.000736s | 0.000769s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000784s | 0.000753s | 0.000789s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000791s | 0.000785s | 0.000788s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000764s | 0.000784s | 0.000776s | byte equality observed |
| has_complement_test.test | 10 | 0.000767s | 0.000755s | 0.000795s | byte equality observed |
| has_dereference_test.test | 10 | 0.000791s | 0.000770s | 0.000798s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000769s | 0.000795s | 0.000774s | byte equality observed |
| has_divides_test.test | 10 | 0.000774s | 0.000753s | 0.000784s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000764s | 0.000772s | 0.000774s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000782s | 0.000774s | 0.000756s | byte equality observed |
| has_greater_test.test | 10 | 0.000777s | 0.000770s | 0.000765s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000775s | 0.000789s | 0.000781s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000777s | 0.000782s | 0.000798s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000754s | 0.000763s | 0.000788s | byte equality observed |
| has_less_test.test | 10 | 0.000760s | 0.000781s | 0.000765s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000766s | 0.000763s | 0.000752s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000782s | 0.000749s | 0.000761s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000771s | 0.000772s | 0.000769s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000753s | 0.000783s | 0.000775s | byte equality observed |
| has_minus_test.test | 10 | 0.000770s | 0.000753s | 0.000745s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000768s | 0.000781s | 0.000777s | byte equality observed |
| has_modulus_test.test | 10 | 0.000778s | 0.000796s | 0.000772s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000765s | 0.000798s | 0.000780s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000754s | 0.000770s | 0.000752s | byte equality observed |
| has_negate_test.test | 10 | 0.000762s | 0.000744s | 0.000773s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000752s | 0.000747s | 0.000772s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000776s | 0.000760s | 0.000762s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000769s | 0.000780s | 0.000784s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000768s | 0.000760s | 0.000783s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000767s | 0.000776s | 0.000763s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000760s | 0.000780s | 0.000756s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000751s | 0.000773s | 0.000764s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000767s | 0.000767s | 0.000749s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000759s | 0.000765s | 0.000760s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000770s | 0.000749s | 0.000766s | byte equality observed |
| has_plus_test.test | 10 | 0.000793s | 0.000764s | 0.000763s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000776s | 0.000774s | 0.000773s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000772s | 0.000787s | 0.000782s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000776s | 0.000794s | 0.000783s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000792s | 0.000767s | 0.000794s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000775s | 0.000774s | 0.000792s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000779s | 0.000761s | 0.000775s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000757s | 0.000762s | 0.000779s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000759s | 0.000773s | 0.000731s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000782s | 0.000779s | 0.000756s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000766s | 0.000763s | 0.000776s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000753s | 0.000769s | 0.000771s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000788s | 0.000780s | 0.000779s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000763s | 0.000764s | 0.000811s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000780s | 0.000769s | 0.000780s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000790s | 0.000797s | 0.000812s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000787s | 0.000812s | 0.000787s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000804s | 0.000810s | 0.000808s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000760s | 0.000768s | 0.000793s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000768s | 0.000750s | 0.000745s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000764s | 0.000747s | 0.000767s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000775s | 0.000783s | 0.000791s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000781s | 0.000773s | 0.000750s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000768s | 0.000753s | 0.000764s | byte equality observed |
| integral_constant_test.test | 10 | 0.000366s | 0.000363s | 0.000772s | byte equality observed |
| is_abstract_test.test | 10 | 0.000791s | 0.000760s | 0.000746s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000776s | 0.000751s | 0.000738s | byte equality observed |
| is_array_test.test | 10 | 0.000783s | 0.000753s | 0.000753s | byte equality observed |
| is_assignable_test.test | 10 | 0.000793s | 0.000750s | 0.000759s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000785s | 0.000772s | 0.000741s | byte equality observed |
| is_base_of_test.test | 10 | 0.000787s | 0.000763s | 0.000790s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000779s | 0.000757s | 0.000785s | byte equality observed |
| is_class_test.test | 10 | 0.000768s | 0.000743s | 0.000764s | byte equality observed |
| is_complete_test.test | 10 | 0.000765s | 0.000767s | 0.000758s | byte equality observed |
| is_complex_test.test | 10 | 0.000765s | 0.000764s | 0.000759s | byte equality observed |
| is_compound_test.test | 10 | 0.000748s | 0.000762s | 0.000795s | byte equality observed |
| is_const_test.test | 10 | 0.000771s | 0.000750s | 0.000752s | byte equality observed |
| is_constructible_test.test | 10 | 0.000771s | 0.000789s | 0.000765s | byte equality observed |
| is_convertible_test.test | 10 | 0.000757s | 0.000783s | 0.000761s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000771s | 0.000772s | 0.000766s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000779s | 0.000780s | 0.000745s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000785s | 0.000760s | 0.000776s | byte equality observed |
| is_destructible_test.test | 10 | 0.000780s | 0.000749s | 0.000757s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000789s | 0.000765s | 0.000773s | byte equality observed |
| is_detected_test.test | 10 | 0.000791s | 0.000773s | 0.000769s | byte equality observed |
| is_empty_test.test | 10 | 0.000760s | 0.000763s | 0.000775s | byte equality observed |
| is_enum_test.test | 10 | 0.000760s | 0.000756s | 0.000785s | byte equality observed |
| is_final_test.test | 10 | 0.000780s | 0.000780s | 0.000779s | byte equality observed |
| is_float_test.test | 10 | 0.000762s | 0.000773s | 0.000742s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000773s | 0.000802s | 0.000746s | byte equality observed |
| is_function_test.test | 10 | 0.000762s | 0.000781s | 0.000775s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000776s | 0.000793s | 0.000774s | byte equality observed |
| is_integral_test.test | 10 | 0.000800s | 0.000780s | 0.000786s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000759s | 0.000785s | 0.000801s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000752s | 0.000789s | 0.000795s | byte equality observed |
| is_member_func_test.test | 10 | 0.000767s | 0.000782s | 0.000787s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000752s | 0.000777s | 0.000781s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000771s | 0.000768s | 0.000762s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000777s | 0.000774s | 0.000749s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000760s | 0.000777s | 0.000749s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000766s | 0.000771s | 0.000751s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000773s | 0.000767s | 0.000762s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000764s | 0.000798s | 0.000753s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000799s | 0.000792s | 0.000807s | byte equality observed |
| is_object_test.test | 10 | 0.000786s | 0.000788s | 0.000791s | byte equality observed |
| is_pod_test.test | 10 | 0.000774s | 0.000792s | 0.000790s | byte equality observed |
| is_pointer_test.test | 10 | 0.000772s | 0.000794s | 0.000766s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000787s | 0.000777s | 0.000778s | byte equality observed |
| is_reference_test.test | 10 | 0.000780s | 0.000764s | 0.000764s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000775s | 0.000737s | 0.000769s | byte equality observed |
| is_same_test.test | 10 | 0.000792s | 0.000757s | 0.000775s | byte equality observed |
| is_scalar_test.test | 10 | 0.000769s | 0.000754s | 0.000758s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000778s | 0.000781s | 0.000796s | byte equality observed |
| is_signed_test.test | 10 | 0.000784s | 0.000748s | 0.000785s | byte equality observed |
| is_stateless_test.test | 10 | 0.000782s | 0.000754s | 0.000769s | byte equality observed |
| is_swappable_test.test | 10 | 0.000755s | 0.000760s | 0.000765s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000780s | 0.000777s | 0.000773s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000778s | 0.000776s | 0.000750s | byte equality observed |
| is_union_test.test | 10 | 0.000770s | 0.000786s | 0.000745s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000778s | 0.000773s | 0.000756s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000769s | 0.000772s | 0.000758s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000766s | 0.000787s | 0.000751s | byte equality observed |
| is_void_test.test | 10 | 0.000787s | 0.000789s | 0.000768s | byte equality observed |
| is_volatile_test.test | 10 | 0.000770s | 0.000781s | 0.000748s | byte equality observed |
| make_signed_test.test | 10 | 0.000774s | 0.000759s | 0.000737s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000780s | 0.000766s | 0.000761s | byte equality observed |
| make_void_test.test | 10 | 0.000768s | 0.000758s | 0.000797s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000366s | 0.000364s | 0.000754s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000362s | 0.000351s | 0.000768s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000351s | 0.000361s | 0.000771s | byte equality observed |
| negation_test.test | 10 | 0.000764s | 0.000765s | 0.000764s | byte equality observed |
| promote_basic_test.test | 10 | 0.000365s | 0.000363s | 0.000761s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000368s | 0.000369s | 0.000781s | byte equality observed |
| promote_enum_test.test | 10 | 0.000358s | 0.000360s | 0.000779s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000361s | 0.000357s | 0.000751s | byte equality observed |
| rank_test.test | 10 | 0.000756s | 0.000745s | 0.000788s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000783s | 0.000766s | 0.000784s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000771s | 0.000778s | 0.000762s | byte equality observed |
| remove_const_test.test | 10 | 0.000749s | 0.000766s | 0.000768s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000768s | 0.000774s | 0.000775s | byte equality observed |
| remove_cv_test.test | 10 | 0.000785s | 0.000781s | 0.000763s | byte equality observed |
| remove_extent_test.test | 10 | 0.000764s | 0.000770s | 0.000782s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000765s | 0.000757s | 0.000774s | byte equality observed |
| remove_reference_test.test | 10 | 0.000766s | 0.000781s | 0.000761s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000757s | 0.000792s | 0.000775s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000775s | 0.000802s | 0.000791s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000761s | 0.000759s | 0.000765s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000782s | 0.000787s | 0.000760s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000770s | 0.000751s | 0.000783s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000772s | 0.000773s | 0.000778s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000791s | 0.000774s | 0.000773s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000786s | 0.000743s | 0.000768s | byte equality observed |
| type_identity_test.test | 10 | 0.000774s | 0.000753s | 0.000781s | byte equality observed |
| type_traits_test.test | 10 | 0.000361s | 0.000356s | 0.000789s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000807s | 0.000810s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
