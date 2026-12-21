# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.098955 | 0.278828 | 0.370424 | 0.000892 | 0.001247 | 0.001193 |
| type_traits_test.test | RUN | 0.129119 | 0.280213 | 0.372867 | 0.000471 | 0.000452 | 0.000817 |
| type_identity_test.test | RUN | 0.288378 | 0.945482 | 1.969704 | 0.001215 | 0.001171 | 0.001057 |
| tricky_rvalue_test.test | RUN | 0.087704 | 0.220205 | 0.292754 | 0.001205 | 0.001226 | 0.000773 |
| tricky_partial_spec_test.test | RUN | 0.106961 | 0.311644 | 0.481855 | 0.001238 | 0.001194 | 0.001042 |
| tricky_is_enum_test.test | RUN | 0.084318 | 0.205097 | 0.264104 | 0.001321 | 0.001226 | 0.001130 |
| tricky_incomplete_type_test.test | RUN | 0.137045 | 0.315617 | 0.426246 | 0.001141 | 0.001250 | 0.001086 |
| tricky_function_type_test.test | RUN | 0.107688 | 0.342469 | 0.509844 | 0.001193 | 0.001320 | 0.001028 |
| tricky_add_pointer_test.test | RUN | 0.182315 | 0.557785 | 1.102197 | 0.001269 | 0.001222 | 0.001083 |
| tricky_abstract_type_test.test | RUN | 0.085577 | 0.207748 | 0.282127 | 0.001152 | 0.001222 | 0.001060 |
| remove_volatile_test.test | RUN | 0.249565 | 0.819764 | 1.760772 | 0.001157 | 0.001319 | 0.001120 |
| remove_reference_test.test | RUN | 0.261153 | 0.855020 | 1.830985 | 0.001326 | 0.001281 | 0.001036 |
| remove_pointer_test.test | RUN | 0.277148 | 0.907436 | 1.944321 | 0.001201 | 0.001175 | 0.001062 |
| remove_extent_test.test | RUN | 0.268118 | 0.852856 | 1.826812 | 0.001120 | 0.001291 | 0.001019 |
| remove_cv_test.test | RUN | 0.253946 | 0.868702 | 1.836980 | 0.001119 | 0.001206 | 0.001087 |
| remove_cv_ref_test.test | RUN | 0.594105 | 2.118315 | 4.390601 | 0.001186 | 0.001075 | 0.000967 |
| remove_const_test.test | RUN | 0.254451 | 0.817442 | 1.739097 | 0.001226 | 0.001291 | 0.001080 |
| remove_bounds_test.test | RUN | 0.264273 | 0.872023 | 1.835515 | 0.001262 | 0.001146 | 0.001091 |
| remove_all_extents_test.test | RUN | 0.265273 | 0.863373 | 1.741445 | 0.001329 | 0.001231 | 0.001020 |
| rank_test.test | RUN | 0.088597 | 0.222166 | 0.293205 | 0.001115 | 0.001231 | 0.001033 |
| promote_mpl_test.test | RUN | 0.076298 | 0.198336 | 0.211407 | 0.000506 | 0.000510 | 0.000972 |
| promote_enum_test.test | RUN | 0.017498 | 0.044665 | 0.050025 | 0.000481 | 0.000499 | 0.000990 |
| promote_enum_msvc_bug_test.test | RUN | 0.015513 | 0.041309 | 0.039372 | 0.000501 | 0.000452 | 0.001027 |
| promote_basic_test.test | RUN | 0.018914 | 0.054349 | 0.049038 | 0.000481 | 0.000472 | 0.000958 |
| negation_test.test | RUN | 0.090547 | 0.201395 | 0.253552 | 0.001196 | 0.001096 | 0.000970 |
| mpl_interop_test3.test | RUN | 0.067939 | 0.192940 | 0.195774 | 0.000477 | 0.000462 | 0.001020 |
| mpl_interop_test2.test | RUN | 0.025971 | 0.052873 | 0.049024 | 0.000469 | 0.000379 | 0.000948 |
| mpl_interop_test1.test | RUN | 0.013882 | 0.037438 | 0.032947 | 0.000453 | 0.000439 | 0.001005 |
| make_void_test.test | RUN | 0.093546 | 0.215112 | 0.288096 | 0.001239 | 0.001298 | 0.000964 |
| make_unsigned_test.test | RUN | 0.108005 | 0.290544 | 0.399217 | 0.001246 | 0.001150 | 0.000964 |
| make_signed_test.test | RUN | 0.110488 | 0.284002 | 0.393685 | 0.001073 | 0.001063 | 0.001009 |
| is_volatile_test.test | RUN | 0.096329 | 0.243686 | 0.332170 | 0.001140 | 0.001002 | 0.001010 |
| is_void_test.test | RUN | 0.094384 | 0.225868 | 0.308907 | 0.001458 | 0.001235 | 0.001010 |
| is_virtual_base_of_test.test | RUN | 0.108819 | 0.289971 | 0.436177 | 0.001153 | 0.001136 | 0.001132 |
| is_unsigned_test.test | RUN | 0.095416 | 0.224375 | 0.315910 | 0.001025 | 0.001092 | 0.000986 |
| is_unscoped_enum_test.test | RUN | 0.090928 | 0.202726 | 0.277049 | 0.001077 | 0.001178 | 0.000963 |
| is_union_test.test | RUN | 0.103759 | 0.267603 | 0.389948 | 0.001409 | 0.001264 | 0.000963 |
| is_unbounded_array_test.test | RUN | 0.092735 | 0.227865 | 0.305305 | 0.001195 | 0.001201 | 0.000958 |
| is_trivially_copyable_test.test | RUN | 0.155933 | 0.470067 | 0.788439 | 0.001283 | 0.001270 | 0.001019 |
| is_swappable_test.test | RUN | 0.123962 | 0.357429 | 0.596581 | 0.001185 | 0.001278 | 0.001072 |
| is_stateless_test.test | RUN | 0.141987 | 0.399710 | 0.642535 | 0.001237 | 0.001244 | 0.001000 |
| is_signed_test.test | RUN | 0.098714 | 0.231559 | 0.321265 | 0.001226 | 0.001207 | 0.001054 |
| is_scoped_enum_test.test | RUN | 0.093611 | 0.207847 | 0.259102 | 0.001273 | 0.001246 | 0.001007 |
| is_scalar_test.test | RUN | 0.124569 | 0.368567 | 0.578361 | 0.001192 | 0.001202 | 0.001028 |
| is_same_test.test | RUN | 0.096130 | 0.220405 | 0.306018 | 0.001411 | 0.001155 | 0.001016 |
| is_rvalue_reference_test.test | RUN | 0.098941 | 0.247619 | 0.350069 | 0.001283 | 0.001275 | 0.000920 |
| is_reference_test.test | RUN | 0.098283 | 0.254019 | 0.349703 | 0.001265 | 0.001142 | 0.001008 |
| is_polymorphic_test.test | RUN | 0.106479 | 0.263719 | 0.383009 | 0.001125 | 0.001262 | 0.000952 |
| is_pointer_test.test | RUN | 0.099425 | 0.257532 | 0.361790 | 0.001377 | 0.000977 | 0.000984 |
| is_pod_test.test | RUN | 0.129967 | 0.408589 | 0.669711 | 0.001314 | 0.001231 | 0.001039 |
| is_object_test.test | RUN | 0.089687 | 0.213303 | 0.287999 | 0.001263 | 0.001188 | 0.001034 |
| is_nothrow_swappable_test.test | RUN | 0.133864 | 0.398039 | 0.625803 | 0.001184 | 0.001076 | 0.000964 |
| is_nothrow_move_constructible_test.test | RUN | 0.127064 | 0.399731 | 0.641542 | 0.001269 | 0.001178 | 0.000887 |
| is_nothrow_move_assignable_test.test | RUN | 0.126521 | 0.406415 | 0.633554 | 0.001235 | 0.001067 | 0.000996 |
| is_noncopyable_test.test | RUN | 0.089461 | 0.222246 | 0.292075 | 0.001106 | 0.001097 | 0.000977 |
| is_member_pointer_test.test | RUN | 0.094723 | 0.228562 | 0.286912 | 0.001137 | 0.001150 | 0.001054 |
| is_member_obj_test.test | RUN | 0.092663 | 0.224258 | 0.309674 | 0.001264 | 0.001126 | 0.001053 |
| is_member_func_test.test | RUN | 0.091440 | 0.239194 | 0.334133 | 0.001252 | 0.001094 | 0.000970 |
| is_lvalue_reference_test.test | RUN | 0.094486 | 0.253432 | 0.348915 | 0.000940 | 0.001133 | 0.000967 |
| is_list_constructible_test.test | RUN | 0.112981 | 0.301426 | 0.387149 | 0.001206 | 0.000923 | 0.000980 |
| is_integral_test.test | RUN | 0.116572 | 0.352429 | 0.555500 | 0.001273 | 0.001083 | 0.000992 |
| is_fundamental_test.test | RUN | 0.119429 | 0.360528 | 0.566537 | 0.001137 | 0.001132 | 0.001027 |
| is_function_test.test | RUN | 0.093370 | 0.236985 | 0.308499 | 0.001277 | 0.001109 | 0.000973 |
| is_floating_point_test.test | RUN | 0.101871 | 0.255039 | 0.344421 | 0.001137 | 0.001114 | 0.001005 |
| is_float_test.test | RUN | 0.098116 | 0.251600 | 0.365835 | 0.001062 | 0.001296 | 0.001190 |
| is_final_test.test | RUN | 0.097213 | 0.264883 | 0.371306 | 0.001167 | 0.001213 | 0.001108 |
| is_enum_test.test | RUN | 0.091402 | 0.220229 | 0.287415 | 0.001268 | 0.001148 | 0.001047 |
| is_empty_test.test | RUN | 0.101947 | 0.229446 | 0.329777 | 0.001304 | 0.001312 | 0.001127 |
| is_detected_test.test | RUN | 0.089105 | 0.203504 | 0.274299 | 0.001274 | 0.001168 | 0.001188 |
| is_detected_exact_test.test | RUN | 0.087301 | 0.206343 | 0.269023 | 0.001146 | 0.001138 | 0.001068 |
| is_destructible_test.test | RUN | 0.125583 | 0.397607 | 0.653098 | 0.001119 | 0.001335 | 0.001103 |
| is_default_constr_test.test | RUN | 0.135433 | 0.406628 | 0.650551 | 0.001295 | 0.001255 | 0.001185 |
| is_copy_constructible_test.test | RUN | 0.135739 | 0.421294 | 0.722202 | 0.001168 | 0.001171 | 0.000944 |
| is_copy_assignable_test.test | RUN | 0.136171 | 0.423855 | 0.708806 | 0.001095 | 0.001004 | 0.000949 |
| is_convertible_test.test | RUN | 0.124747 | 0.382472 | 0.584055 | 0.001026 | 0.001273 | 0.000909 |
| is_constructible_test.test | RUN | 0.108980 | 0.272810 | 0.424326 | 0.001128 | 0.001109 | 0.001052 |
| is_const_test.test | RUN | 0.093236 | 0.237044 | 0.335953 | 0.001075 | 0.001191 | 0.001015 |
| is_compound_test.test | RUN | 0.086496 | 0.209178 | 0.273993 | 0.001398 | 0.001034 | 0.000976 |
| is_complex_test.test | RUN | 0.115751 | 0.277812 | 0.378241 | 0.001082 | 0.001314 | 0.000965 |
| is_complete_test.test | RUN | 0.104180 | 0.283897 | 0.424129 | 0.001252 | 0.001145 | 0.000967 |
| is_class_test.test | RUN | 0.094481 | 0.250486 | 0.365489 | 0.001125 | 0.001189 | 0.001013 |
| is_bounded_array_test.test | RUN | 0.088170 | 0.224922 | 0.316355 | 0.001150 | 0.000791 | 0.000986 |
| is_base_of_test.test | RUN | 0.095543 | 0.249301 | 0.346261 | 0.001070 | 0.001124 | 0.000986 |
| is_base_and_derived_test.test | RUN | 0.096515 | 0.241763 | 0.338633 | 0.001200 | 0.001264 | 0.001052 |
| is_assignable_test.test | RUN | 0.114946 | 0.340553 | 0.528409 | 0.001153 | 0.001178 | 0.000966 |
| is_array_test.test | RUN | 0.087770 | 0.243512 | 0.326638 | 0.001186 | 0.001080 | 0.000998 |
| is_arithmetic_test.test | RUN | 0.113501 | 0.352273 | 0.539406 | 0.001062 | 0.001271 | 0.001191 |
| is_abstract_test.test | RUN | 0.217091 | 0.923856 | 1.972176 | 0.001248 | 0.001083 | 0.001129 |
| integral_constant_test.test | RUN | 0.012586 | 0.035931 | 0.037112 | 0.000518 | 0.000500 | 0.000998 |
| has_virtual_destructor_test.test | RUN | 0.096337 | 0.273285 | 0.412997 | 0.001186 | 0.001161 | 0.001051 |
| has_unary_plus_test.test | RUN | 0.194617 | 0.993590 | 1.460403 | 0.001360 | 0.001146 | 0.001177 |
| has_unary_minus_test.test | RUN | 0.193225 | 0.982101 | 1.452399 | 0.001144 | 0.001239 | 0.001099 |
| has_trivial_move_constructor_test.test | RUN | 0.131348 | 0.413111 | 0.666652 | 0.001354 | 0.001202 | 0.001258 |
| has_trivial_move_assign_test.test | RUN | 0.125122 | 0.410577 | 0.653500 | 0.001090 | 0.001273 | 0.001141 |
| has_trivial_destructor_test.test | RUN | 0.128653 | 0.416392 | 0.665563 | 0.001130 | 0.001191 | 0.001273 |
| has_trivial_copy_test.test | RUN | 0.135319 | 0.431294 | 0.692639 | 0.001232 | 0.001223 | 0.001211 |
| has_trivial_constr_test.test | RUN | 0.131761 | 0.434383 | 0.698849 | 0.001160 | 0.001241 | 0.001202 |
| has_trivial_assign_test.test | RUN | 0.130183 | 0.434945 | 0.681683 | 0.001248 | 0.001218 | 0.001199 |
| has_right_shift_test.test | RUN | 0.207769 | 0.786239 | 1.562751 | 0.001287 | 0.001058 | 0.001173 |
| has_right_shift_assign_test.test | RUN | 0.196882 | 0.750818 | 1.435921 | 0.001164 | 0.001167 | 0.001133 |
| has_prefix_classes3_test.test | RUN | 0.138955 | 0.444951 | 0.747933 | 0.001305 | 0.001144 | 0.001060 |
| has_prefix_classes2_test.test | RUN | 0.137253 | 0.445211 | 0.736115 | 0.001190 | 0.001083 | 0.001094 |
| has_prefix_classes1_test.test | RUN | 0.138435 | 0.455163 | 0.695862 | 0.001201 | 0.001137 | 0.001168 |
| has_prefix_classes0_test.test | RUN | 0.136335 | 0.455107 | 0.724291 | 0.001150 | 0.001131 | 0.001147 |
| has_pre_increment_test.test | RUN | 0.197478 | 0.990544 | 1.422442 | 0.001254 | 0.001246 | 0.001085 |
| has_pre_decrement_test.test | RUN | 0.196548 | 1.019717 | 1.455061 | 0.001162 | 0.001121 | 0.001019 |
| has_postfix_classes3_test.test | RUN | 0.144215 | 0.458276 | 0.765414 | 0.001263 | 0.001353 | 0.001247 |
| has_postfix_classes2_test.test | RUN | 0.141430 | 0.450315 | 0.721280 | 0.001294 | 0.001103 | 0.001145 |
| has_postfix_classes1_test.test | RUN | 0.145627 | 0.456577 | 0.738067 | 0.001170 | 0.001231 | 0.001278 |
| has_postfix_classes0_test.test | RUN | 0.144350 | 0.443437 | 0.743564 | 0.001144 | 0.001185 | 0.001172 |
| has_post_increment_test.test | RUN | 0.197412 | 0.957321 | 1.450189 | 0.001275 | 0.001250 | 0.001178 |
| has_post_decrement_test.test | RUN | 0.194395 | 0.961743 | 1.475784 | 0.001247 | 0.001235 | 0.001104 |
| has_plus_test.test | RUN | 0.202523 | 0.741687 | 1.473947 | 0.001137 | 0.001317 | 0.001228 |
| has_plus_assign_test.test | RUN | 0.198869 | 0.743940 | 1.431010 | 0.001112 | 0.001091 | 0.001047 |
| has_operator_new_test.test | RUN | 0.131044 | 0.391656 | 0.625987 | 0.001341 | 0.001160 | 0.001086 |
| has_nothrow_destructor_test.test | RUN | 0.130397 | 0.433500 | 0.695255 | 0.001143 | 0.001219 | 0.001118 |
| has_nothrow_copy_test.test | RUN | 0.129484 | 0.416595 | 0.686213 | 0.001142 | 0.001286 | 0.001101 |
| has_nothrow_constr_test.test | RUN | 0.126229 | 0.400889 | 0.665872 | 0.001152 | 0.001180 | 0.001140 |
| has_nothrow_assign_test.test | RUN | 0.127188 | 0.406377 | 0.657132 | 0.001167 | 0.001242 | 0.001042 |
| has_not_equal_to_test.test | RUN | 0.202707 | 0.956225 | 1.487570 | 0.001143 | 0.001220 | 0.001104 |
| has_negate_test.test | RUN | 0.190940 | 0.724113 | 1.365657 | 0.001253 | 0.001304 | 0.001183 |
| has_multiplies_test.test | RUN | 0.195361 | 0.745521 | 1.467248 | 0.001076 | 0.001138 | 0.001031 |
| has_multiplies_assign_test.test | RUN | 0.199756 | 0.728296 | 1.463623 | 0.001264 | 0.001284 | 0.001045 |
| has_modulus_test.test | RUN | 0.198991 | 0.735473 | 1.433292 | 0.001191 | 0.001073 | 0.001147 |
| has_modulus_assign_test.test | RUN | 0.197990 | 0.739587 | 1.499564 | 0.001181 | 0.001270 | 0.001067 |
| has_minus_test.test | RUN | 0.201524 | 0.758578 | 1.442709 | 0.001166 | 0.001211 | 0.001022 |
| has_minus_assign_test.test | RUN | 0.201646 | 0.747910 | 1.520963 | 0.001245 | 0.001256 | 0.001050 |
| has_logical_or_test.test | RUN | 0.196597 | 0.753710 | 1.411864 | 0.001246 | 0.001291 | 0.001201 |
| has_logical_not_test.test | RUN | 0.191412 | 0.722959 | 1.441220 | 0.001127 | 0.001139 | 0.000978 |
| has_logical_and_test.test | RUN | 0.198699 | 0.754463 | 1.468988 | 0.001092 | 0.001222 | 0.001057 |
| has_less_test.test | RUN | 0.197961 | 0.941388 | 1.412534 | 0.001141 | 0.001285 | 0.001059 |
| has_less_equal_test.test | RUN | 0.195288 | 0.947308 | 1.422775 | 0.001250 | 0.001183 | 0.001116 |
| has_left_shift_test.test | RUN | 0.221125 | 0.947526 | 1.821039 | 0.001146 | 0.001106 | 0.001018 |
| has_left_shift_assign_test.test | RUN | 0.201067 | 0.734040 | 1.449734 | 0.001112 | 0.001327 | 0.001114 |
| has_greater_test.test | RUN | 0.197158 | 0.934726 | 1.415314 | 0.001125 | 0.001267 | 0.001075 |
| has_greater_equal_test.test | RUN | 0.197974 | 0.983106 | 1.413972 | 0.001210 | 0.001444 | 0.001091 |
| has_equal_to_test.test | RUN | 0.197641 | 0.959003 | 1.481689 | 0.001169 | 0.001105 | 0.001091 |
| has_divides_test.test | RUN | 0.193986 | 0.738770 | 1.410536 | 0.001148 | 0.001176 | 0.001114 |
| has_divides_assign_test.test | RUN | 0.198705 | 0.736233 | 1.442919 | 0.001166 | 0.001242 | 0.000997 |
| has_dereference_test.test | RUN | 0.190002 | 0.720477 | 1.350876 | 0.001068 | 0.001256 | 0.001043 |
| has_complement_test.test | RUN | 0.191134 | 0.964331 | 1.404658 | 0.001111 | 0.001286 | 0.001131 |
| has_bit_xor_test.test | RUN | 0.193120 | 0.747180 | 1.450621 | 0.001118 | 0.001314 | 0.001110 |
| has_bit_xor_assign_test.test | RUN | 0.197481 | 0.738533 | 1.442412 | 0.001123 | 0.001156 | 0.001007 |
| has_bit_or_test.test | RUN | 0.193652 | 0.732573 | 1.395297 | 0.001236 | 0.001281 | 0.001133 |
| has_bit_or_assign_test.test | RUN | 0.195877 | 0.750945 | 1.400627 | 0.001160 | 0.001296 | 0.001151 |
| has_bit_and_test.test | RUN | 0.193944 | 0.746337 | 1.461070 | 0.001116 | 0.001222 | 0.001140 |
| has_bit_and_assign_test.test | RUN | 0.193639 | 0.736861 | 1.434370 | 0.001172 | 0.001268 | 0.001113 |
| has_binary_classes9_test.test | RUN | 0.202209 | 0.882892 | 1.603869 | 0.001197 | 0.001299 | 0.001134 |
| has_binary_classes8_test.test | RUN | 0.201173 | 0.899556 | 1.684771 | 0.001148 | 0.001282 | 0.001127 |
| has_binary_classes7_test.test | RUN | 0.211067 | 0.885081 | 1.674120 | 0.001158 | 0.001065 | 0.001017 |
| has_binary_classes6_test.test | RUN | 0.203585 | 0.850506 | 1.653517 | 0.001119 | 0.001322 | 0.001046 |
| has_binary_classes5_test.test | RUN | 0.207438 | 0.861818 | 1.631897 | 0.001168 | 0.001240 | 0.001120 |
| has_binary_classes4_test.test | RUN | 0.206485 | 0.887873 | 1.661433 | 0.001128 | 0.001400 | 0.001076 |
| has_binary_classes3_test.test | RUN | 0.207896 | 0.886363 | 1.658251 | 0.001188 | 0.001176 | 0.001012 |
| has_binary_classes2_test.test | RUN | 0.216282 | 0.899198 | 1.627486 | 0.001203 | 0.001209 | 0.001020 |
| has_binary_classes1_test.test | RUN | 0.211182 | 0.884179 | 1.630217 | 0.001127 | 0.001279 | 0.000980 |
| has_binary_classes0_test.test | RUN | 0.215098 | 0.905255 | 1.613426 | 0.001172 | 0.001052 | 0.001031 |
| function_traits_test.test | RUN | 0.097430 | 0.242939 | 0.335542 | 0.001126 | 0.001274 | 0.001014 |
| floating_point_promotion_test.test | RUN | 0.094159 | 0.232265 | 0.293026 | 0.001179 | 0.001046 | 0.001018 |
| extent_test.test | RUN | 0.092570 | 0.238960 | 0.322119 | 0.001252 | 0.001190 | 0.001024 |
| enable_if_test.test | RUN | 0.085187 | 0.199514 | 0.261487 | 0.001198 | 0.001319 | 0.000983 |
| disjunction_test.test | RUN | 0.089475 | 0.211281 | 0.265690 | 0.001189 | 0.001105 | 0.000996 |
| detected_test.test | RUN | 0.085583 | 0.200279 | 0.254780 | 0.001133 | 0.001224 | 0.000972 |
| detected_or_test.test | RUN | 0.082815 | 0.211330 | 0.274409 | 0.001256 | 0.001230 | 0.000980 |
| decay_test.test | RUN | 0.245600 | 0.799717 | 1.530316 | 0.001021 | 0.001142 | 0.001028 |
| cxx14_aliases_test.test | RUN | 0.141303 | 0.313188 | 0.424566 | 0.001075 | 0.001261 | 0.001019 |
| copy_reference_test.test | RUN | 0.089140 | 0.206241 | 0.274278 | 0.001159 | 0.001254 | 0.001124 |
| copy_cv_test.test | RUN | 0.094925 | 0.220367 | 0.308580 | 0.001094 | 0.001132 | 0.000959 |
| copy_cv_ref_test.test | RUN | 0.128973 | 0.363135 | 0.623515 | 0.001012 | 0.001075 | 0.001012 |
| conjunction_test.test | RUN | 0.086848 | 0.209223 | 0.280514 | 0.001391 | 0.001242 | 0.001018 |
| conditional_test.test | RUN | 0.087407 | 0.206443 | 0.269498 | 0.001184 | 0.001108 | 0.001060 |
| common_type_test.test | RUN | 0.124654 | 0.321463 | 0.523351 | 0.001159 | 0.001139 | 0.000971 |
| common_type_sfinae_test.test | RUN | 0.086098 | 0.192931 | 0.246624 | 0.001341 | 0.001320 | 0.000957 |
| common_type_sfinae2_test.test | RUN | 0.089875 | 0.211283 | 0.276082 | 0.001123 | 0.000888 | 0.000973 |
| common_type_6_test.test | RUN | 0.090960 | 0.214495 | 0.283000 | 0.001186 | 0.001092 | 0.000950 |
| common_type_5_test.test | RUN | 0.092281 | 0.212961 | 0.277838 | 0.001152 | 0.001323 | 0.001022 |
| common_type_4_test.test | RUN | 0.099729 | 0.232580 | 0.329423 | 0.001256 | 0.001072 | 0.000921 |
| common_type_3_test.test | RUN | 0.084305 | 0.193922 | 0.252206 | 0.001168 | 0.001222 | 0.000937 |
| common_type_2_test.test | RUN | 0.116553 | 0.315746 | 0.514933 | 0.001150 | 0.001257 | 0.000925 |
| alignment_of_test.test | RUN | 0.098303 | 0.251407 | 0.346404 | 0.001174 | 0.001309 | 0.000978 |
| alignment_of_a2_test.test | RUN | 0.094374 | 0.251430 | 0.337689 | 0.001142 | 0.001189 | 0.001034 |
| aligned_storage_test.test | RUN | 0.094874 | 0.252452 | 0.316388 | 0.001206 | 0.001146 | 0.001002 |
| aligned_storage_empy_test.test | RUN | 0.109699 | 0.273739 | 0.424057 | 0.001125 | 0.001286 | 0.000926 |
| aligned_storage_a2_test.test | RUN | 0.097968 | 0.249039 | 0.320314 | 0.001177 | 0.001215 | 0.001108 |
| add_volatile_test.test | RUN | 0.225240 | 0.700980 | 1.467441 | 0.001405 | 0.001199 | 0.001046 |
| add_rvalue_reference_test.test | RUN | 0.252453 | 0.793151 | 1.674495 | 0.001207 | 0.001162 | 0.000969 |
| add_reference_test.test | RUN | 0.245870 | 0.786251 | 1.653953 | 0.001126 | 0.001213 | 0.001022 |
| add_pointer_test.test | RUN | 0.152564 | 0.454398 | 0.873881 | 0.001111 | 0.001073 | 0.001095 |
| add_lvalue_reference_test.test | RUN | 0.241249 | 0.788254 | 1.632901 | 0.001335 | 0.000995 | 0.001016 |
| add_cv_test.test | RUN | 0.235716 | 0.740108 | 1.551848 | 0.001274 | 0.001274 | 0.001046 |
| add_const_test.test | RUN | 0.237919 | 0.735540 | 1.541394 | 0.001104 | 0.001044 | 0.001008 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.080480 | 0.194965 | 0.250897 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.084337 | 0.201119 | 0.259159 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.081528 | 0.185129 | 0.243574 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.080958 | 0.152697 | 0.245213 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.080221 | 0.188798 | 0.244603 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.080560 | 0.189838 | 0.233572 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.081508 | 0.190943 | 0.241875 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.081224 | 0.191084 | 0.243836 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.082095 | 0.188136 | 0.238420 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.080457 | 0.189739 | 0.243995 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.080136 | 0.190235 | 0.240879 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.081207 | 0.191165 | 0.243174 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.081492 | 0.191147 | 0.240473 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.079360 | 0.189006 | 0.245217 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.078856 | 0.190690 | 0.239193 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.078070 | 0.191068 | 0.237906 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.077785 | 0.189798 | 0.244655 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.079569 | 0.188407 | 0.240411 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.077956 | 0.186802 | 0.244078 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.076588 | 0.192020 | 0.245507 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.077686 | 0.188701 | 0.240077 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.081523 | 0.188844 | 0.241307 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.125075 | 0.397840 | 0.668453 | 0.001251 | 0.001222 | 0.001064 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.120362 | 0.411160 | 0.665345 | 0.001155 | 0.001184 | 0.001065 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.123050 | 0.411058 | 0.668604 | 0.000865 | 0.000841 | 0.000957 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.125094 | 0.387456 | 0.657020 | 0.000839 | 0.000880 | 0.000737 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.083955 | 0.296312 | 0.386969 | 0.000839 | 0.000798 | 0.000734 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.000×, 1.003× | 0.995× |
| clang | 1.019× | 1.027×, 1.011× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000778s | 0.000755s | 0.000787s | byte equality observed |
| add_cv_test.test | 10 | 0.000768s | 0.000760s | 0.000758s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000784s | 0.000787s | 0.000761s | byte equality observed |
| add_pointer_test.test | 10 | 0.000773s | 0.000765s | 0.000773s | byte equality observed |
| add_reference_test.test | 10 | 0.000755s | 0.000774s | 0.000806s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000772s | 0.000793s | 0.000809s | byte equality observed |
| add_volatile_test.test | 10 | 0.000769s | 0.000780s | 0.000776s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000809s | 0.000811s | 0.000811s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000772s | 0.000771s | 0.000769s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000811s | 0.000822s | 0.000804s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000788s | 0.000812s | 0.000788s | byte equality observed |
| alignment_of_test.test | 10 | 0.000769s | 0.000780s | 0.000756s | byte equality observed |
| common_type_2_test.test | 10 | 0.000794s | 0.000804s | 0.000781s | byte equality observed |
| common_type_3_test.test | 10 | 0.000766s | 0.000772s | 0.000785s | byte equality observed |
| common_type_4_test.test | 10 | 0.000784s | 0.000761s | 0.000784s | byte equality observed |
| common_type_5_test.test | 10 | 0.000788s | 0.000777s | 0.000773s | byte equality observed |
| common_type_6_test.test | 10 | 0.000779s | 0.000768s | 0.000774s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000786s | 0.000782s | 0.000767s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000796s | 0.000781s | 0.000758s | byte equality observed |
| common_type_test.test | 10 | 0.000795s | 0.000775s | 0.000804s | byte equality observed |
| conditional_test.test | 10 | 0.000790s | 0.000786s | 0.000769s | byte equality observed |
| conjunction_test.test | 10 | 0.000775s | 0.000776s | 0.000768s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000777s | 0.000759s | 0.000768s | byte equality observed |
| copy_cv_test.test | 10 | 0.000781s | 0.000760s | 0.000766s | byte equality observed |
| copy_reference_test.test | 10 | 0.000781s | 0.000771s | 0.000762s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000810s | 0.000782s | 0.000778s | byte equality observed |
| decay_test.test | 10 | 0.000807s | 0.000793s | 0.000760s | byte equality observed |
| detected_or_test.test | 10 | 0.000770s | 0.000762s | 0.000769s | byte equality observed |
| detected_test.test | 10 | 0.000762s | 0.000768s | 0.000771s | byte equality observed |
| disjunction_test.test | 10 | 0.000782s | 0.000789s | 0.000790s | byte equality observed |
| enable_if_test.test | 10 | 0.000781s | 0.000754s | 0.000780s | byte equality observed |
| extent_test.test | 10 | 0.000780s | 0.000770s | 0.000781s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000781s | 0.000770s | 0.000753s | byte equality observed |
| function_traits_test.test | 10 | 0.000805s | 0.000786s | 0.000800s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000795s | 0.000752s | 0.000805s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000782s | 0.000763s | 0.000757s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000788s | 0.000777s | 0.000759s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000785s | 0.000776s | 0.000765s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000757s | 0.000787s | 0.000751s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000788s | 0.000770s | 0.000754s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000753s | 0.000776s | 0.000772s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000782s | 0.000790s | 0.000751s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000771s | 0.000788s | 0.000750s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000804s | 0.000799s | 0.000777s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000784s | 0.000802s | 0.000779s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000788s | 0.000778s | 0.000782s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000768s | 0.000758s | 0.000764s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000759s | 0.000773s | 0.000743s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000763s | 0.000778s | 0.000790s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000788s | 0.000775s | 0.000792s | byte equality observed |
| has_complement_test.test | 10 | 0.000785s | 0.000758s | 0.000769s | byte equality observed |
| has_dereference_test.test | 10 | 0.000750s | 0.000785s | 0.000797s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000781s | 0.000772s | 0.000802s | byte equality observed |
| has_divides_test.test | 10 | 0.000777s | 0.000777s | 0.000772s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000784s | 0.000745s | 0.000770s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000794s | 0.000758s | 0.000801s | byte equality observed |
| has_greater_test.test | 10 | 0.000764s | 0.000771s | 0.000809s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000782s | 0.000785s | 0.000764s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000770s | 0.000769s | 0.000748s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000779s | 0.000764s | 0.000795s | byte equality observed |
| has_less_test.test | 10 | 0.000778s | 0.000758s | 0.000758s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000776s | 0.000776s | 0.000743s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000782s | 0.000758s | 0.000762s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000779s | 0.000804s | 0.000788s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000769s | 0.000795s | 0.000757s | byte equality observed |
| has_minus_test.test | 10 | 0.000771s | 0.000761s | 0.000754s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000759s | 0.000773s | 0.000776s | byte equality observed |
| has_modulus_test.test | 10 | 0.000777s | 0.000761s | 0.000765s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000775s | 0.000767s | 0.000742s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000776s | 0.000772s | 0.000770s | byte equality observed |
| has_negate_test.test | 10 | 0.000795s | 0.000769s | 0.000784s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000765s | 0.000782s | 0.000761s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000769s | 0.000764s | 0.000759s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000775s | 0.000793s | 0.000770s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000769s | 0.000789s | 0.000747s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000758s | 0.000767s | 0.000759s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000784s | 0.000766s | 0.000783s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000780s | 0.000761s | 0.000797s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000757s | 0.000757s | 0.000791s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000771s | 0.000779s | 0.000791s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000773s | 0.000779s | 0.000802s | byte equality observed |
| has_plus_test.test | 10 | 0.000764s | 0.000782s | 0.000808s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000751s | 0.000778s | 0.000815s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000754s | 0.000768s | 0.000778s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000763s | 0.000774s | 0.000748s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000754s | 0.000752s | 0.000780s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000764s | 0.000768s | 0.000793s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000787s | 0.000753s | 0.000792s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000789s | 0.000755s | 0.000768s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000788s | 0.000774s | 0.000764s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000783s | 0.000735s | 0.000783s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000762s | 0.000778s | 0.000760s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000777s | 0.000754s | 0.000795s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000776s | 0.000756s | 0.000794s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000791s | 0.000755s | 0.000788s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000783s | 0.000803s | 0.000772s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000783s | 0.000806s | 0.000829s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000825s | 0.000800s | 0.000805s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000823s | 0.000794s | 0.000816s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000797s | 0.000753s | 0.000799s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000784s | 0.000778s | 0.000770s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000767s | 0.000793s | 0.000785s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000766s | 0.000780s | 0.000752s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000785s | 0.000794s | 0.000791s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000782s | 0.000778s | 0.000773s | byte equality observed |
| integral_constant_test.test | 10 | 0.000365s | 0.000363s | 0.000799s | byte equality observed |
| is_abstract_test.test | 10 | 0.000774s | 0.000748s | 0.000807s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000783s | 0.000766s | 0.000798s | byte equality observed |
| is_array_test.test | 10 | 0.000761s | 0.000788s | 0.000802s | byte equality observed |
| is_assignable_test.test | 10 | 0.000773s | 0.000794s | 0.000806s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000780s | 0.000783s | 0.000762s | byte equality observed |
| is_base_of_test.test | 10 | 0.000764s | 0.000757s | 0.000791s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000764s | 0.000754s | 0.000783s | byte equality observed |
| is_class_test.test | 10 | 0.000753s | 0.000772s | 0.000770s | byte equality observed |
| is_complete_test.test | 10 | 0.000769s | 0.000813s | 0.000763s | byte equality observed |
| is_complex_test.test | 10 | 0.000757s | 0.000804s | 0.000760s | byte equality observed |
| is_compound_test.test | 10 | 0.000780s | 0.000782s | 0.000752s | byte equality observed |
| is_const_test.test | 10 | 0.000765s | 0.000773s | 0.000741s | byte equality observed |
| is_constructible_test.test | 10 | 0.000775s | 0.000760s | 0.000771s | byte equality observed |
| is_convertible_test.test | 10 | 0.000765s | 0.000755s | 0.000774s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000770s | 0.000751s | 0.000749s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000773s | 0.000793s | 0.000773s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000771s | 0.000784s | 0.000792s | byte equality observed |
| is_destructible_test.test | 10 | 0.000781s | 0.000769s | 0.000774s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000788s | 0.000769s | 0.000775s | byte equality observed |
| is_detected_test.test | 10 | 0.000775s | 0.000766s | 0.000767s | byte equality observed |
| is_empty_test.test | 10 | 0.000785s | 0.000767s | 0.000791s | byte equality observed |
| is_enum_test.test | 10 | 0.000775s | 0.000750s | 0.000792s | byte equality observed |
| is_final_test.test | 10 | 0.000767s | 0.000777s | 0.000773s | byte equality observed |
| is_float_test.test | 10 | 0.000772s | 0.000766s | 0.000773s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000777s | 0.000784s | 0.000765s | byte equality observed |
| is_function_test.test | 10 | 0.000766s | 0.000758s | 0.000763s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000777s | 0.000755s | 0.000754s | byte equality observed |
| is_integral_test.test | 10 | 0.000771s | 0.000788s | 0.000759s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000775s | 0.000780s | 0.000785s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000745s | 0.000784s | 0.000748s | byte equality observed |
| is_member_func_test.test | 10 | 0.000783s | 0.000783s | 0.000766s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000785s | 0.000774s | 0.000749s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000771s | 0.000790s | 0.000767s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000773s | 0.000773s | 0.000764s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000762s | 0.000758s | 0.000768s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000765s | 0.000767s | 0.000767s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000773s | 0.000764s | 0.000787s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000752s | 0.000747s | 0.000772s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000764s | 0.000759s | 0.000791s | byte equality observed |
| is_object_test.test | 10 | 0.000772s | 0.000778s | 0.000803s | byte equality observed |
| is_pod_test.test | 10 | 0.000775s | 0.000765s | 0.000773s | byte equality observed |
| is_pointer_test.test | 10 | 0.000779s | 0.000774s | 0.000755s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000790s | 0.000772s | 0.000761s | byte equality observed |
| is_reference_test.test | 10 | 0.000771s | 0.000802s | 0.000758s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000764s | 0.000783s | 0.000773s | byte equality observed |
| is_same_test.test | 10 | 0.000775s | 0.000757s | 0.000778s | byte equality observed |
| is_scalar_test.test | 10 | 0.000762s | 0.000774s | 0.000765s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000751s | 0.000758s | 0.000790s | byte equality observed |
| is_signed_test.test | 10 | 0.000758s | 0.000785s | 0.000767s | byte equality observed |
| is_stateless_test.test | 10 | 0.000739s | 0.000784s | 0.000785s | byte equality observed |
| is_swappable_test.test | 10 | 0.000782s | 0.000781s | 0.000772s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000797s | 0.000793s | 0.000788s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000785s | 0.000789s | 0.000771s | byte equality observed |
| is_union_test.test | 10 | 0.000767s | 0.000786s | 0.000751s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000748s | 0.000761s | 0.000757s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000765s | 0.000757s | 0.000784s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000771s | 0.000764s | 0.000750s | byte equality observed |
| is_void_test.test | 10 | 0.000789s | 0.000770s | 0.000771s | byte equality observed |
| is_volatile_test.test | 10 | 0.000784s | 0.000741s | 0.000807s | byte equality observed |
| make_signed_test.test | 10 | 0.000791s | 0.000762s | 0.000800s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000761s | 0.000742s | 0.000804s | byte equality observed |
| make_void_test.test | 10 | 0.000769s | 0.000766s | 0.000768s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000363s | 0.000348s | 0.000772s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000363s | 0.000362s | 0.000779s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000362s | 0.000367s | 0.000778s | byte equality observed |
| negation_test.test | 10 | 0.000767s | 0.000773s | 0.000760s | byte equality observed |
| promote_basic_test.test | 10 | 0.000369s | 0.000365s | 0.000770s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000372s | 0.000368s | 0.000769s | byte equality observed |
| promote_enum_test.test | 10 | 0.000355s | 0.000352s | 0.000776s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000366s | 0.000365s | 0.000766s | byte equality observed |
| rank_test.test | 10 | 0.000787s | 0.000782s | 0.000733s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000793s | 0.000767s | 0.000761s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000786s | 0.000774s | 0.000745s | byte equality observed |
| remove_const_test.test | 10 | 0.000785s | 0.000792s | 0.000761s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000795s | 0.000807s | 0.000773s | byte equality observed |
| remove_cv_test.test | 10 | 0.000797s | 0.000781s | 0.000761s | byte equality observed |
| remove_extent_test.test | 10 | 0.000787s | 0.000800s | 0.000776s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000785s | 0.000779s | 0.000813s | byte equality observed |
| remove_reference_test.test | 10 | 0.000761s | 0.000767s | 0.000773s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000773s | 0.000787s | 0.000774s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000802s | 0.000768s | 0.000770s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000784s | 0.000782s | 0.000765s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000780s | 0.000759s | 0.000771s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000775s | 0.000765s | 0.000794s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000752s | 0.000751s | 0.000776s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000758s | 0.000780s | 0.000766s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000772s | 0.000795s | 0.000760s | byte equality observed |
| type_identity_test.test | 10 | 0.000758s | 0.000778s | 0.000761s | byte equality observed |
| type_traits_test.test | 10 | 0.000371s | 0.000363s | 0.000742s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000813s | 0.000815s | 0.000812s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
