# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.098932 | 0.276388 | 0.383539 | 0.001257 | 0.001317 | 0.001290 |
| type_traits_test.test | RUN | 0.127741 | 0.279699 | 0.375544 | 0.000487 | 0.000452 | 0.001218 |
| type_identity_test.test | RUN | 0.285223 | 0.947605 | 1.967416 | 0.001261 | 0.001163 | 0.001240 |
| tricky_rvalue_test.test | RUN | 0.086333 | 0.216178 | 0.295770 | 0.001213 | 0.001244 | 0.001163 |
| tricky_partial_spec_test.test | RUN | 0.107250 | 0.305787 | 0.486664 | 0.001230 | 0.001143 | 0.001259 |
| tricky_is_enum_test.test | RUN | 0.083867 | 0.209087 | 0.275542 | 0.001182 | 0.001343 | 0.001237 |
| tricky_incomplete_type_test.test | RUN | 0.135132 | 0.315606 | 0.442925 | 0.001096 | 0.001173 | 0.001118 |
| tricky_function_type_test.test | RUN | 0.108257 | 0.330128 | 0.518504 | 0.001020 | 0.001049 | 0.001249 |
| tricky_add_pointer_test.test | RUN | 0.182396 | 0.570905 | 1.134390 | 0.001204 | 0.001344 | 0.001162 |
| tricky_abstract_type_test.test | RUN | 0.089472 | 0.210943 | 0.283617 | 0.001108 | 0.001136 | 0.001286 |
| remove_volatile_test.test | RUN | 0.250528 | 0.825138 | 1.727476 | 0.001098 | 0.001314 | 0.001253 |
| remove_reference_test.test | RUN | 0.262234 | 0.860337 | 1.837647 | 0.001240 | 0.001193 | 0.001151 |
| remove_pointer_test.test | RUN | 0.272836 | 0.882030 | 1.895628 | 0.001118 | 0.001191 | 0.001186 |
| remove_extent_test.test | RUN | 0.263122 | 0.866859 | 1.859852 | 0.001198 | 0.001272 | 0.001178 |
| remove_cv_test.test | RUN | 0.254916 | 0.862970 | 1.869514 | 0.001155 | 0.001207 | 0.001156 |
| remove_cv_ref_test.test | RUN | 0.585738 | 2.108784 | 4.537110 | 0.001110 | 0.001113 | 0.001107 |
| remove_const_test.test | RUN | 0.247368 | 0.815901 | 1.753485 | 0.001188 | 0.001356 | 0.001195 |
| remove_bounds_test.test | RUN | 0.266165 | 0.865657 | 1.849621 | 0.001105 | 0.001319 | 0.001129 |
| remove_all_extents_test.test | RUN | 0.266700 | 0.867253 | 1.883642 | 0.001140 | 0.001065 | 0.001173 |
| rank_test.test | RUN | 0.083903 | 0.218059 | 0.288767 | 0.001049 | 0.001166 | 0.001144 |
| promote_mpl_test.test | RUN | 0.072229 | 0.194192 | 0.208302 | 0.000473 | 0.000440 | 0.001247 |
| promote_enum_test.test | RUN | 0.015606 | 0.047810 | 0.051007 | 0.000432 | 0.000482 | 0.001359 |
| promote_enum_msvc_bug_test.test | RUN | 0.013902 | 0.041135 | 0.044768 | 0.000478 | 0.000477 | 0.001471 |
| promote_basic_test.test | RUN | 0.015801 | 0.053449 | 0.052562 | 0.000460 | 0.000455 | 0.001069 |
| negation_test.test | RUN | 0.080967 | 0.199769 | 0.258821 | 0.000895 | 0.001201 | 0.001151 |
| mpl_interop_test3.test | RUN | 0.066246 | 0.194814 | 0.201324 | 0.000448 | 0.000501 | 0.000975 |
| mpl_interop_test2.test | RUN | 0.023924 | 0.052644 | 0.054127 | 0.000471 | 0.000399 | 0.001151 |
| mpl_interop_test1.test | RUN | 0.012017 | 0.039158 | 0.038278 | 0.000463 | 0.000482 | 0.001240 |
| make_void_test.test | RUN | 0.087427 | 0.218099 | 0.299479 | 0.001214 | 0.000956 | 0.001320 |
| make_unsigned_test.test | RUN | 0.104610 | 0.284591 | 0.399234 | 0.001109 | 0.001235 | 0.001160 |
| make_signed_test.test | RUN | 0.102861 | 0.286995 | 0.413626 | 0.000984 | 0.001248 | 0.001029 |
| is_volatile_test.test | RUN | 0.089124 | 0.242065 | 0.338749 | 0.001294 | 0.001082 | 0.001163 |
| is_void_test.test | RUN | 0.086462 | 0.225978 | 0.306386 | 0.001116 | 0.001300 | 0.001339 |
| is_virtual_base_of_test.test | RUN | 0.100673 | 0.289954 | 0.443585 | 0.001053 | 0.001056 | 0.001093 |
| is_unsigned_test.test | RUN | 0.089910 | 0.231868 | 0.328072 | 0.000962 | 0.001327 | 0.001114 |
| is_unscoped_enum_test.test | RUN | 0.082568 | 0.212805 | 0.275233 | 0.001224 | 0.001270 | 0.001280 |
| is_union_test.test | RUN | 0.093556 | 0.265539 | 0.397350 | 0.001191 | 0.001155 | 0.001030 |
| is_unbounded_array_test.test | RUN | 0.084743 | 0.226926 | 0.317356 | 0.001286 | 0.001208 | 0.001216 |
| is_trivially_copyable_test.test | RUN | 0.141022 | 0.472076 | 0.790242 | 0.000983 | 0.001216 | 0.001232 |
| is_swappable_test.test | RUN | 0.116761 | 0.353336 | 0.594218 | 0.001080 | 0.001103 | 0.001307 |
| is_stateless_test.test | RUN | 0.127332 | 0.404886 | 0.662513 | 0.001099 | 0.001228 | 0.001057 |
| is_signed_test.test | RUN | 0.088326 | 0.240430 | 0.332195 | 0.001298 | 0.001349 | 0.001269 |
| is_scoped_enum_test.test | RUN | 0.085526 | 0.211733 | 0.269495 | 0.001306 | 0.001238 | 0.001098 |
| is_scalar_test.test | RUN | 0.113716 | 0.368919 | 0.588868 | 0.001033 | 0.001380 | 0.001110 |
| is_same_test.test | RUN | 0.086330 | 0.225129 | 0.311146 | 0.001279 | 0.001070 | 0.001247 |
| is_rvalue_reference_test.test | RUN | 0.089726 | 0.251393 | 0.355180 | 0.001144 | 0.001216 | 0.001110 |
| is_reference_test.test | RUN | 0.092682 | 0.251139 | 0.351181 | 0.001231 | 0.001125 | 0.001030 |
| is_polymorphic_test.test | RUN | 0.096445 | 0.264993 | 0.379448 | 0.000976 | 0.001278 | 0.001148 |
| is_pointer_test.test | RUN | 0.094900 | 0.260922 | 0.378695 | 0.001121 | 0.001104 | 0.001191 |
| is_pod_test.test | RUN | 0.126228 | 0.407116 | 0.673932 | 0.001120 | 0.001273 | 0.001314 |
| is_object_test.test | RUN | 0.084718 | 0.220423 | 0.289429 | 0.001112 | 0.001120 | 0.001235 |
| is_nothrow_swappable_test.test | RUN | 0.128520 | 0.389367 | 0.622921 | 0.001005 | 0.001307 | 0.001316 |
| is_nothrow_move_constructible_test.test | RUN | 0.119750 | 0.406893 | 0.658325 | 0.001188 | 0.001148 | 0.001231 |
| is_nothrow_move_assignable_test.test | RUN | 0.121678 | 0.409163 | 0.670737 | 0.001118 | 0.001168 | 0.001090 |
| is_noncopyable_test.test | RUN | 0.082032 | 0.219033 | 0.294426 | 0.001043 | 0.001360 | 0.001121 |
| is_member_pointer_test.test | RUN | 0.086805 | 0.223888 | 0.306468 | 0.000978 | 0.001220 | 0.001203 |
| is_member_obj_test.test | RUN | 0.087992 | 0.225028 | 0.308737 | 0.001146 | 0.001265 | 0.001176 |
| is_member_func_test.test | RUN | 0.091266 | 0.241942 | 0.336962 | 0.001073 | 0.001255 | 0.001260 |
| is_lvalue_reference_test.test | RUN | 0.092021 | 0.252168 | 0.361161 | 0.001135 | 0.001218 | 0.001240 |
| is_list_constructible_test.test | RUN | 0.111269 | 0.302425 | 0.401022 | 0.001139 | 0.001306 | 0.001326 |
| is_integral_test.test | RUN | 0.111289 | 0.345983 | 0.556348 | 0.001250 | 0.001194 | 0.001213 |
| is_fundamental_test.test | RUN | 0.114117 | 0.362150 | 0.577553 | 0.001087 | 0.001137 | 0.001207 |
| is_function_test.test | RUN | 0.091662 | 0.239809 | 0.336951 | 0.001095 | 0.001382 | 0.001270 |
| is_floating_point_test.test | RUN | 0.093582 | 0.257208 | 0.373478 | 0.001066 | 0.001155 | 0.001070 |
| is_float_test.test | RUN | 0.092755 | 0.256611 | 0.375373 | 0.001158 | 0.001157 | 0.001307 |
| is_final_test.test | RUN | 0.095019 | 0.259622 | 0.378905 | 0.001305 | 0.001106 | 0.001141 |
| is_enum_test.test | RUN | 0.084535 | 0.216177 | 0.294777 | 0.001035 | 0.001074 | 0.001214 |
| is_empty_test.test | RUN | 0.090915 | 0.239117 | 0.334897 | 0.001101 | 0.001252 | 0.001025 |
| is_detected_test.test | RUN | 0.085211 | 0.205209 | 0.274772 | 0.001349 | 0.001147 | 0.001312 |
| is_detected_exact_test.test | RUN | 0.085180 | 0.207166 | 0.271708 | 0.001080 | 0.001168 | 0.001133 |
| is_destructible_test.test | RUN | 0.124208 | 0.396538 | 0.670482 | 0.001080 | 0.001361 | 0.001063 |
| is_default_constr_test.test | RUN | 0.127271 | 0.412963 | 0.684498 | 0.001085 | 0.001304 | 0.001070 |
| is_copy_constructible_test.test | RUN | 0.130492 | 0.422304 | 0.720632 | 0.001301 | 0.001161 | 0.001317 |
| is_copy_assignable_test.test | RUN | 0.131193 | 0.418886 | 0.714911 | 0.001257 | 0.001010 | 0.001192 |
| is_convertible_test.test | RUN | 0.125267 | 0.378700 | 0.583641 | 0.001166 | 0.001323 | 0.001122 |
| is_constructible_test.test | RUN | 0.101424 | 0.275139 | 0.422222 | 0.001075 | 0.001232 | 0.001106 |
| is_const_test.test | RUN | 0.090592 | 0.237839 | 0.340182 | 0.001300 | 0.001094 | 0.000998 |
| is_compound_test.test | RUN | 0.084352 | 0.211210 | 0.285022 | 0.001244 | 0.001160 | 0.001125 |
| is_complex_test.test | RUN | 0.117339 | 0.278005 | 0.384989 | 0.001114 | 0.001173 | 0.001103 |
| is_complete_test.test | RUN | 0.104135 | 0.279808 | 0.423315 | 0.001068 | 0.001167 | 0.001110 |
| is_class_test.test | RUN | 0.093178 | 0.251555 | 0.367248 | 0.001172 | 0.001128 | 0.001194 |
| is_bounded_array_test.test | RUN | 0.087562 | 0.222691 | 0.312284 | 0.001244 | 0.001204 | 0.001268 |
| is_base_of_test.test | RUN | 0.094159 | 0.249404 | 0.350619 | 0.001122 | 0.001378 | 0.001225 |
| is_base_and_derived_test.test | RUN | 0.093853 | 0.245414 | 0.336830 | 0.001109 | 0.001087 | 0.001216 |
| is_assignable_test.test | RUN | 0.114411 | 0.342403 | 0.521919 | 0.001235 | 0.001249 | 0.001208 |
| is_array_test.test | RUN | 0.088849 | 0.238092 | 0.332753 | 0.001133 | 0.000888 | 0.001182 |
| is_arithmetic_test.test | RUN | 0.114285 | 0.348884 | 0.538074 | 0.001254 | 0.001284 | 0.001390 |
| is_abstract_test.test | RUN | 0.214639 | 0.923412 | 1.964693 | 0.001143 | 0.001295 | 0.001182 |
| integral_constant_test.test | RUN | 0.012826 | 0.036451 | 0.041541 | 0.000487 | 0.000502 | 0.001209 |
| has_virtual_destructor_test.test | RUN | 0.098116 | 0.274086 | 0.422494 | 0.001167 | 0.001253 | 0.001194 |
| has_unary_plus_test.test | RUN | 0.192464 | 0.979812 | 1.468637 | 0.001173 | 0.001362 | 0.001256 |
| has_unary_minus_test.test | RUN | 0.191076 | 0.957736 | 1.459103 | 0.001181 | 0.001235 | 0.001176 |
| has_trivial_move_constructor_test.test | RUN | 0.125927 | 0.419866 | 0.675666 | 0.001249 | 0.001157 | 0.001337 |
| has_trivial_move_assign_test.test | RUN | 0.127094 | 0.400992 | 0.658251 | 0.001169 | 0.001298 | 0.001260 |
| has_trivial_destructor_test.test | RUN | 0.127142 | 0.407897 | 0.683910 | 0.001203 | 0.001232 | 0.001124 |
| has_trivial_copy_test.test | RUN | 0.131357 | 0.433019 | 0.684048 | 0.001150 | 0.001435 | 0.001251 |
| has_trivial_constr_test.test | RUN | 0.131220 | 0.442339 | 0.701599 | 0.001392 | 0.001307 | 0.001286 |
| has_trivial_assign_test.test | RUN | 0.130230 | 0.431897 | 0.699131 | 0.001247 | 0.001298 | 0.001267 |
| has_right_shift_test.test | RUN | 0.206412 | 0.784255 | 1.555008 | 0.001124 | 0.001186 | 0.001186 |
| has_right_shift_assign_test.test | RUN | 0.192847 | 0.744556 | 1.439205 | 0.001001 | 0.001280 | 0.001238 |
| has_prefix_classes3_test.test | RUN | 0.136618 | 0.444977 | 0.746954 | 0.001270 | 0.001167 | 0.001189 |
| has_prefix_classes2_test.test | RUN | 0.141641 | 0.447513 | 0.733789 | 0.001042 | 0.001197 | 0.001383 |
| has_prefix_classes1_test.test | RUN | 0.137734 | 0.445013 | 0.696517 | 0.001244 | 0.001207 | 0.001186 |
| has_prefix_classes0_test.test | RUN | 0.137097 | 0.450222 | 0.735200 | 0.001095 | 0.001261 | 0.001305 |
| has_pre_increment_test.test | RUN | 0.194710 | 0.964179 | 1.433553 | 0.001232 | 0.001111 | 0.001133 |
| has_pre_decrement_test.test | RUN | 0.195196 | 0.965869 | 1.429940 | 0.001166 | 0.001080 | 0.001023 |
| has_postfix_classes3_test.test | RUN | 0.138490 | 0.446945 | 0.756492 | 0.001156 | 0.001200 | 0.001286 |
| has_postfix_classes2_test.test | RUN | 0.136498 | 0.438482 | 0.719835 | 0.001357 | 0.001250 | 0.001100 |
| has_postfix_classes1_test.test | RUN | 0.139597 | 0.459301 | 0.727815 | 0.001070 | 0.001238 | 0.001183 |
| has_postfix_classes0_test.test | RUN | 0.138219 | 0.449768 | 0.744259 | 0.001043 | 0.001271 | 0.001142 |
| has_post_increment_test.test | RUN | 0.194954 | 0.985874 | 1.457606 | 0.001314 | 0.001108 | 0.001151 |
| has_post_decrement_test.test | RUN | 0.192457 | 0.975512 | 1.433574 | 0.001108 | 0.001199 | 0.001096 |
| has_plus_test.test | RUN | 0.192146 | 0.749325 | 1.431470 | 0.001043 | 0.001224 | 0.001217 |
| has_plus_assign_test.test | RUN | 0.199430 | 0.753241 | 1.442766 | 0.001092 | 0.001144 | 0.001140 |
| has_operator_new_test.test | RUN | 0.126793 | 0.398281 | 0.657995 | 0.001250 | 0.001402 | 0.001121 |
| has_nothrow_destructor_test.test | RUN | 0.131624 | 0.434054 | 0.684132 | 0.001151 | 0.001257 | 0.001185 |
| has_nothrow_copy_test.test | RUN | 0.128011 | 0.417662 | 0.677815 | 0.001097 | 0.001181 | 0.001170 |
| has_nothrow_constr_test.test | RUN | 0.124688 | 0.406476 | 0.687990 | 0.001153 | 0.001277 | 0.001088 |
| has_nothrow_assign_test.test | RUN | 0.123901 | 0.410804 | 0.650620 | 0.001192 | 0.001479 | 0.001131 |
| has_not_equal_to_test.test | RUN | 0.195604 | 0.977052 | 1.484442 | 0.001273 | 0.001273 | 0.001238 |
| has_negate_test.test | RUN | 0.186854 | 0.732316 | 1.402993 | 0.001079 | 0.001349 | 0.001306 |
| has_multiplies_test.test | RUN | 0.196203 | 0.762978 | 1.451964 | 0.001070 | 0.001248 | 0.001077 |
| has_multiplies_assign_test.test | RUN | 0.189022 | 0.753779 | 1.427751 | 0.001396 | 0.001334 | 0.001173 |
| has_modulus_test.test | RUN | 0.189627 | 0.745239 | 1.423105 | 0.001142 | 0.001339 | 0.001290 |
| has_modulus_assign_test.test | RUN | 0.191919 | 0.750955 | 1.499658 | 0.001060 | 0.001338 | 0.001190 |
| has_minus_test.test | RUN | 0.198653 | 0.761545 | 1.452543 | 0.000792 | 0.001090 | 0.001182 |
| has_minus_assign_test.test | RUN | 0.191157 | 0.748094 | 1.508010 | 0.001136 | 0.001200 | 0.001159 |
| has_logical_or_test.test | RUN | 0.190569 | 0.746855 | 1.444196 | 0.001120 | 0.001400 | 0.001196 |
| has_logical_not_test.test | RUN | 0.187374 | 0.726621 | 1.421520 | 0.001192 | 0.001359 | 0.001166 |
| has_logical_and_test.test | RUN | 0.192643 | 0.755790 | 1.433160 | 0.001185 | 0.001115 | 0.001151 |
| has_less_test.test | RUN | 0.196948 | 0.949972 | 1.451767 | 0.001383 | 0.001208 | 0.001109 |
| has_less_equal_test.test | RUN | 0.192623 | 0.937362 | 1.437886 | 0.001089 | 0.001195 | 0.001099 |
| has_left_shift_test.test | RUN | 0.211547 | 0.939383 | 1.853672 | 0.001051 | 0.001331 | 0.000950 |
| has_left_shift_assign_test.test | RUN | 0.191522 | 0.749429 | 1.409338 | 0.001061 | 0.001369 | 0.001131 |
| has_greater_test.test | RUN | 0.191463 | 0.944613 | 1.477609 | 0.001226 | 0.001256 | 0.001040 |
| has_greater_equal_test.test | RUN | 0.189840 | 0.960869 | 1.419749 | 0.001373 | 0.001224 | 0.001208 |
| has_equal_to_test.test | RUN | 0.189744 | 0.944785 | 1.445286 | 0.001160 | 0.001164 | 0.001172 |
| has_divides_test.test | RUN | 0.194290 | 0.736080 | 1.481326 | 0.001059 | 0.001193 | 0.001010 |
| has_divides_assign_test.test | RUN | 0.197464 | 0.742757 | 1.477312 | 0.001259 | 0.001199 | 0.001016 |
| has_dereference_test.test | RUN | 0.190064 | 0.725063 | 1.351131 | 0.001202 | 0.001329 | 0.001272 |
| has_complement_test.test | RUN | 0.192133 | 0.961403 | 1.405353 | 0.001177 | 0.001348 | 0.001166 |
| has_bit_xor_test.test | RUN | 0.193796 | 0.740858 | 1.479646 | 0.001061 | 0.001206 | 0.001011 |
| has_bit_xor_assign_test.test | RUN | 0.189685 | 0.740603 | 1.479982 | 0.001423 | 0.001348 | 0.001012 |
| has_bit_or_test.test | RUN | 0.192489 | 0.733112 | 1.405395 | 0.001072 | 0.001334 | 0.001250 |
| has_bit_or_assign_test.test | RUN | 0.190388 | 0.753093 | 1.413823 | 0.001176 | 0.001308 | 0.001170 |
| has_bit_and_test.test | RUN | 0.189325 | 0.746064 | 1.480681 | 0.001034 | 0.001336 | 0.001034 |
| has_bit_and_assign_test.test | RUN | 0.188423 | 0.751427 | 1.484595 | 0.001085 | 0.001250 | 0.001021 |
| has_binary_classes9_test.test | RUN | 0.211192 | 0.895741 | 1.612035 | 0.001139 | 0.001310 | 0.001169 |
| has_binary_classes8_test.test | RUN | 0.202924 | 0.893216 | 1.614035 | 0.001009 | 0.001327 | 0.001298 |
| has_binary_classes7_test.test | RUN | 0.206707 | 0.907250 | 1.669160 | 0.001106 | 0.001455 | 0.001030 |
| has_binary_classes6_test.test | RUN | 0.194432 | 0.867166 | 1.679797 | 0.001226 | 0.001345 | 0.001040 |
| has_binary_classes5_test.test | RUN | 0.201631 | 0.864202 | 1.619487 | 0.001265 | 0.001251 | 0.001187 |
| has_binary_classes4_test.test | RUN | 0.206232 | 0.889586 | 1.623836 | 0.001248 | 0.001278 | 0.001182 |
| has_binary_classes3_test.test | RUN | 0.204036 | 0.894723 | 1.748976 | 0.001068 | 0.001316 | 0.001236 |
| has_binary_classes2_test.test | RUN | 0.210956 | 0.904638 | 1.740168 | 0.001164 | 0.001296 | 0.001215 |
| has_binary_classes1_test.test | RUN | 0.205165 | 0.894019 | 1.617356 | 0.001097 | 0.001194 | 0.001145 |
| has_binary_classes0_test.test | RUN | 0.211293 | 0.903026 | 1.615155 | 0.001065 | 0.001382 | 0.001187 |
| function_traits_test.test | RUN | 0.093941 | 0.244735 | 0.341502 | 0.001182 | 0.001396 | 0.000972 |
| floating_point_promotion_test.test | RUN | 0.087918 | 0.234070 | 0.320259 | 0.001163 | 0.001250 | 0.001071 |
| extent_test.test | RUN | 0.088215 | 0.237865 | 0.336453 | 0.001090 | 0.001179 | 0.001107 |
| enable_if_test.test | RUN | 0.081435 | 0.201808 | 0.261759 | 0.001042 | 0.001279 | 0.001301 |
| disjunction_test.test | RUN | 0.083532 | 0.211373 | 0.276992 | 0.001094 | 0.001369 | 0.001316 |
| detected_test.test | RUN | 0.084403 | 0.199459 | 0.259671 | 0.001149 | 0.001255 | 0.001210 |
| detected_or_test.test | RUN | 0.083976 | 0.212142 | 0.278633 | 0.001139 | 0.001107 | 0.001122 |
| decay_test.test | RUN | 0.245397 | 0.809170 | 1.580076 | 0.001214 | 0.001337 | 0.001148 |
| cxx14_aliases_test.test | RUN | 0.140546 | 0.306319 | 0.435686 | 0.001335 | 0.001125 | 0.001034 |
| copy_reference_test.test | RUN | 0.084582 | 0.206819 | 0.284725 | 0.001264 | 0.001165 | 0.001112 |
| copy_cv_test.test | RUN | 0.088928 | 0.224105 | 0.310189 | 0.001085 | 0.001196 | 0.001083 |
| copy_cv_ref_test.test | RUN | 0.127706 | 0.367328 | 0.666463 | 0.001195 | 0.001225 | 0.001263 |
| conjunction_test.test | RUN | 0.086119 | 0.206682 | 0.283344 | 0.001041 | 0.001140 | 0.001065 |
| conditional_test.test | RUN | 0.079879 | 0.209337 | 0.272268 | 0.001004 | 0.001005 | 0.001186 |
| common_type_test.test | RUN | 0.117731 | 0.321227 | 0.528367 | 0.001036 | 0.001240 | 0.001328 |
| common_type_sfinae_test.test | RUN | 0.079264 | 0.199156 | 0.260262 | 0.001220 | 0.001356 | 0.001232 |
| common_type_sfinae2_test.test | RUN | 0.084998 | 0.208379 | 0.279556 | 0.001036 | 0.001183 | 0.001112 |
| common_type_6_test.test | RUN | 0.085104 | 0.215443 | 0.291717 | 0.000990 | 0.001217 | 0.001106 |
| common_type_5_test.test | RUN | 0.085430 | 0.215294 | 0.287641 | 0.001184 | 0.001426 | 0.001317 |
| common_type_4_test.test | RUN | 0.097506 | 0.232437 | 0.347184 | 0.001278 | 0.001139 | 0.001114 |
| common_type_3_test.test | RUN | 0.082748 | 0.196115 | 0.256601 | 0.001266 | 0.001014 | 0.001236 |
| common_type_2_test.test | RUN | 0.113780 | 0.312801 | 0.512198 | 0.001144 | 0.001254 | 0.001107 |
| alignment_of_test.test | RUN | 0.091768 | 0.254787 | 0.340828 | 0.001162 | 0.001299 | 0.001119 |
| alignment_of_a2_test.test | RUN | 0.091230 | 0.252279 | 0.341105 | 0.001152 | 0.001101 | 0.001080 |
| aligned_storage_test.test | RUN | 0.092193 | 0.248710 | 0.309514 | 0.001203 | 0.001258 | 0.001394 |
| aligned_storage_empy_test.test | RUN | 0.105476 | 0.275805 | 0.423614 | 0.001111 | 0.001229 | 0.001128 |
| aligned_storage_a2_test.test | RUN | 0.092538 | 0.246714 | 0.305576 | 0.001094 | 0.001360 | 0.001343 |
| add_volatile_test.test | RUN | 0.218228 | 0.706123 | 1.463715 | 0.001243 | 0.001193 | 0.001254 |
| add_rvalue_reference_test.test | RUN | 0.254127 | 0.802350 | 1.708224 | 0.000948 | 0.001209 | 0.001241 |
| add_reference_test.test | RUN | 0.242881 | 0.784816 | 1.671512 | 0.001129 | 0.001176 | 0.001130 |
| add_pointer_test.test | RUN | 0.148802 | 0.448790 | 0.878591 | 0.001077 | 0.001125 | 0.001292 |
| add_lvalue_reference_test.test | RUN | 0.223925 | 0.786683 | 1.675204 | 0.001164 | 0.001330 | 0.001333 |
| add_cv_test.test | RUN | 0.230805 | 0.735750 | 1.560952 | 0.001215 | 0.001158 | 0.001113 |
| add_const_test.test | RUN | 0.229877 | 0.742253 | 1.530596 | 0.001060 | 0.001110 | 0.001110 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.079599 | 0.196395 | 0.256063 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.078717 | 0.200481 | 0.264204 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.076482 | 0.186941 | 0.249779 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.078812 | 0.188841 | 0.258152 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.078057 | 0.191743 | 0.243625 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.079131 | 0.192100 | 0.237662 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.079888 | 0.186647 | 0.242672 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.079247 | 0.187481 | 0.246813 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.078515 | 0.186612 | 0.246468 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.079478 | 0.193774 | 0.248197 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.077289 | 0.188980 | 0.239356 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.079369 | 0.190392 | 0.245004 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.078064 | 0.190137 | 0.244201 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.078494 | 0.191082 | 0.245936 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.077689 | 0.189992 | 0.242287 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.078853 | 0.187667 | 0.245332 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.078845 | 0.190742 | 0.245476 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.080654 | 0.193104 | 0.246336 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.078385 | 0.191231 | 0.244392 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.079061 | 0.175522 | 0.248374 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.078394 | 0.176398 | 0.247232 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.079461 | 0.189056 | 0.248379 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.125010 | 0.408874 | 0.681848 | 0.001168 | 0.001340 | 0.001161 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.120155 | 0.409267 | 0.665566 | 0.001073 | 0.001370 | 0.001098 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.122930 | 0.417251 | 0.678059 | 0.001124 | 0.000872 | 0.001130 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.122043 | 0.406358 | 0.662969 | 0.001102 | 0.000887 | 0.000839 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.085178 | 0.291954 | 0.430694 | 0.000779 | 0.000925 | 0.000908 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.998×, 0.994× | 1.006× |
| clang | 1.025× | 1.028×, 1.023× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000767s | 0.000759s | 0.000770s | byte equality observed |
| add_cv_test.test | 10 | 0.000764s | 0.000761s | 0.000739s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000749s | 0.000770s | 0.000761s | byte equality observed |
| add_pointer_test.test | 10 | 0.000755s | 0.000764s | 0.000779s | byte equality observed |
| add_reference_test.test | 10 | 0.000770s | 0.000755s | 0.000775s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000784s | 0.000760s | 0.000752s | byte equality observed |
| add_volatile_test.test | 10 | 0.000768s | 0.000788s | 0.000779s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000799s | 0.000812s | 0.000813s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000745s | 0.000767s | 0.000787s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000794s | 0.000806s | 0.000790s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000745s | 0.000777s | 0.000772s | byte equality observed |
| alignment_of_test.test | 10 | 0.000754s | 0.000767s | 0.000734s | byte equality observed |
| common_type_2_test.test | 10 | 0.000765s | 0.000736s | 0.000756s | byte equality observed |
| common_type_3_test.test | 10 | 0.000757s | 0.000752s | 0.000762s | byte equality observed |
| common_type_4_test.test | 10 | 0.000788s | 0.000744s | 0.000786s | byte equality observed |
| common_type_5_test.test | 10 | 0.000767s | 0.000778s | 0.000764s | byte equality observed |
| common_type_6_test.test | 10 | 0.000739s | 0.000780s | 0.000774s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000763s | 0.000776s | 0.000757s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000759s | 0.000789s | 0.000751s | byte equality observed |
| common_type_test.test | 10 | 0.000761s | 0.000770s | 0.000785s | byte equality observed |
| conditional_test.test | 10 | 0.000765s | 0.000751s | 0.000772s | byte equality observed |
| conjunction_test.test | 10 | 0.000742s | 0.000748s | 0.000767s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000781s | 0.000769s | 0.000756s | byte equality observed |
| copy_cv_test.test | 10 | 0.000786s | 0.000787s | 0.000787s | byte equality observed |
| copy_reference_test.test | 10 | 0.000774s | 0.000770s | 0.000770s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000771s | 0.000767s | 0.000766s | byte equality observed |
| decay_test.test | 10 | 0.000776s | 0.000783s | 0.000750s | byte equality observed |
| detected_or_test.test | 10 | 0.000770s | 0.000761s | 0.000772s | byte equality observed |
| detected_test.test | 10 | 0.000784s | 0.000741s | 0.000778s | byte equality observed |
| disjunction_test.test | 10 | 0.000769s | 0.000764s | 0.000776s | byte equality observed |
| enable_if_test.test | 10 | 0.000778s | 0.000759s | 0.000765s | byte equality observed |
| extent_test.test | 10 | 0.000782s | 0.000765s | 0.000752s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000784s | 0.000770s | 0.000736s | byte equality observed |
| function_traits_test.test | 10 | 0.000768s | 0.000760s | 0.000752s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000759s | 0.000772s | 0.000785s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000779s | 0.000762s | 0.000776s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000754s | 0.000752s | 0.000767s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000786s | 0.000737s | 0.000792s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000790s | 0.000765s | 0.000775s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000775s | 0.000751s | 0.000758s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000769s | 0.000755s | 0.000765s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000750s | 0.000737s | 0.000766s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000760s | 0.000750s | 0.000753s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000782s | 0.000750s | 0.000764s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000773s | 0.000780s | 0.000765s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000776s | 0.000780s | 0.000766s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000783s | 0.000765s | 0.000779s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000776s | 0.000745s | 0.000760s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000771s | 0.000757s | 0.000770s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000780s | 0.000763s | 0.000748s | byte equality observed |
| has_complement_test.test | 10 | 0.000785s | 0.000760s | 0.000778s | byte equality observed |
| has_dereference_test.test | 10 | 0.000760s | 0.000766s | 0.000771s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000766s | 0.000761s | 0.000786s | byte equality observed |
| has_divides_test.test | 10 | 0.000774s | 0.000753s | 0.000798s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000770s | 0.000769s | 0.000797s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000784s | 0.000751s | 0.000782s | byte equality observed |
| has_greater_test.test | 10 | 0.000759s | 0.000734s | 0.000757s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000775s | 0.000763s | 0.000780s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000786s | 0.000763s | 0.000770s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000771s | 0.000776s | 0.000771s | byte equality observed |
| has_less_test.test | 10 | 0.000766s | 0.000789s | 0.000794s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000780s | 0.000803s | 0.000777s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000775s | 0.000772s | 0.000738s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000765s | 0.000743s | 0.000757s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000779s | 0.000758s | 0.000769s | byte equality observed |
| has_minus_test.test | 10 | 0.000768s | 0.000760s | 0.000765s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000781s | 0.000765s | 0.000771s | byte equality observed |
| has_modulus_test.test | 10 | 0.000765s | 0.000792s | 0.000755s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000771s | 0.000753s | 0.000765s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000781s | 0.000767s | 0.000779s | byte equality observed |
| has_negate_test.test | 10 | 0.000790s | 0.000776s | 0.000778s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000775s | 0.000792s | 0.000799s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000771s | 0.000801s | 0.000783s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000778s | 0.000782s | 0.000777s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000760s | 0.000778s | 0.000777s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000761s | 0.000761s | 0.000806s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000761s | 0.000799s | 0.000798s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000763s | 0.000768s | 0.000771s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000749s | 0.000770s | 0.000770s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000779s | 0.000755s | 0.000817s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000787s | 0.000768s | 0.000767s | byte equality observed |
| has_plus_test.test | 10 | 0.000772s | 0.000736s | 0.000755s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000789s | 0.000739s | 0.000739s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000765s | 0.000758s | 0.000772s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000771s | 0.000760s | 0.000781s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000778s | 0.000766s | 0.000770s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000768s | 0.000786s | 0.000766s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000775s | 0.000788s | 0.000756s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000781s | 0.000762s | 0.000749s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000773s | 0.000766s | 0.000755s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000785s | 0.000767s | 0.000767s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000785s | 0.000775s | 0.000777s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000773s | 0.000765s | 0.000754s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000763s | 0.000762s | 0.000787s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000776s | 0.000770s | 0.000797s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000777s | 0.000751s | 0.000790s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000784s | 0.000790s | 0.000795s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000788s | 0.000788s | 0.000815s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000818s | 0.000804s | 0.000823s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000762s | 0.000782s | 0.000738s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000769s | 0.000732s | 0.000762s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000792s | 0.000769s | 0.000779s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000754s | 0.000790s | 0.000750s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000774s | 0.000757s | 0.000766s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000756s | 0.000795s | 0.000752s | byte equality observed |
| integral_constant_test.test | 10 | 0.000357s | 0.000357s | 0.000752s | byte equality observed |
| is_abstract_test.test | 10 | 0.000766s | 0.000741s | 0.000759s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000769s | 0.000778s | 0.000766s | byte equality observed |
| is_array_test.test | 10 | 0.000767s | 0.000723s | 0.000769s | byte equality observed |
| is_assignable_test.test | 10 | 0.000735s | 0.000744s | 0.000756s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000742s | 0.000787s | 0.000780s | byte equality observed |
| is_base_of_test.test | 10 | 0.000754s | 0.000758s | 0.000757s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000766s | 0.000757s | 0.000769s | byte equality observed |
| is_class_test.test | 10 | 0.000780s | 0.000801s | 0.000769s | byte equality observed |
| is_complete_test.test | 10 | 0.000773s | 0.000776s | 0.000781s | byte equality observed |
| is_complex_test.test | 10 | 0.000768s | 0.000762s | 0.000774s | byte equality observed |
| is_compound_test.test | 10 | 0.000770s | 0.000760s | 0.000770s | byte equality observed |
| is_const_test.test | 10 | 0.000790s | 0.000736s | 0.000763s | byte equality observed |
| is_constructible_test.test | 10 | 0.000787s | 0.000751s | 0.000772s | byte equality observed |
| is_convertible_test.test | 10 | 0.000767s | 0.000745s | 0.000760s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000770s | 0.000745s | 0.000776s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000777s | 0.000744s | 0.000755s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000783s | 0.000746s | 0.000780s | byte equality observed |
| is_destructible_test.test | 10 | 0.000777s | 0.000746s | 0.000786s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000767s | 0.000756s | 0.000770s | byte equality observed |
| is_detected_test.test | 10 | 0.000762s | 0.000768s | 0.000761s | byte equality observed |
| is_empty_test.test | 10 | 0.000770s | 0.000779s | 0.000773s | byte equality observed |
| is_enum_test.test | 10 | 0.000768s | 0.000788s | 0.000806s | byte equality observed |
| is_final_test.test | 10 | 0.000763s | 0.000743s | 0.000794s | byte equality observed |
| is_float_test.test | 10 | 0.000760s | 0.000762s | 0.000769s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000752s | 0.000770s | 0.000781s | byte equality observed |
| is_function_test.test | 10 | 0.000750s | 0.000740s | 0.000773s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000763s | 0.000763s | 0.000780s | byte equality observed |
| is_integral_test.test | 10 | 0.000742s | 0.000742s | 0.000785s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000760s | 0.000762s | 0.000747s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000760s | 0.000755s | 0.000753s | byte equality observed |
| is_member_func_test.test | 10 | 0.000742s | 0.000739s | 0.000769s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000740s | 0.000735s | 0.000762s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000740s | 0.000758s | 0.000727s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000760s | 0.000740s | 0.000752s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000764s | 0.000753s | 0.000754s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000759s | 0.000767s | 0.000746s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000771s | 0.000743s | 0.000755s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000774s | 0.000764s | 0.000760s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000760s | 0.000761s | 0.000772s | byte equality observed |
| is_object_test.test | 10 | 0.000749s | 0.000760s | 0.000750s | byte equality observed |
| is_pod_test.test | 10 | 0.000747s | 0.000770s | 0.000753s | byte equality observed |
| is_pointer_test.test | 10 | 0.000761s | 0.000750s | 0.000732s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000752s | 0.000761s | 0.000749s | byte equality observed |
| is_reference_test.test | 10 | 0.000749s | 0.000776s | 0.000770s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000775s | 0.000790s | 0.000776s | byte equality observed |
| is_same_test.test | 10 | 0.000770s | 0.000774s | 0.000749s | byte equality observed |
| is_scalar_test.test | 10 | 0.000755s | 0.000765s | 0.000768s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000757s | 0.000765s | 0.000766s | byte equality observed |
| is_signed_test.test | 10 | 0.000765s | 0.000764s | 0.000762s | byte equality observed |
| is_stateless_test.test | 10 | 0.000758s | 0.000780s | 0.000754s | byte equality observed |
| is_swappable_test.test | 10 | 0.000750s | 0.000762s | 0.000747s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000779s | 0.000778s | 0.000771s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000768s | 0.000784s | 0.000812s | byte equality observed |
| is_union_test.test | 10 | 0.000762s | 0.000775s | 0.000756s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000775s | 0.000765s | 0.000771s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000777s | 0.000752s | 0.000755s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000759s | 0.000789s | 0.000776s | byte equality observed |
| is_void_test.test | 10 | 0.000743s | 0.000784s | 0.000788s | byte equality observed |
| is_volatile_test.test | 10 | 0.000760s | 0.000800s | 0.000774s | byte equality observed |
| make_signed_test.test | 10 | 0.000774s | 0.000792s | 0.000752s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000772s | 0.000775s | 0.000786s | byte equality observed |
| make_void_test.test | 10 | 0.000773s | 0.000772s | 0.000780s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000360s | 0.000361s | 0.000780s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000357s | 0.000351s | 0.000740s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000357s | 0.000353s | 0.000750s | byte equality observed |
| negation_test.test | 10 | 0.000763s | 0.000765s | 0.000756s | byte equality observed |
| promote_basic_test.test | 10 | 0.000358s | 0.000364s | 0.000774s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000360s | 0.000361s | 0.000753s | byte equality observed |
| promote_enum_test.test | 10 | 0.000357s | 0.000359s | 0.000752s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000355s | 0.000363s | 0.000788s | byte equality observed |
| rank_test.test | 10 | 0.000759s | 0.000765s | 0.000751s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000754s | 0.000744s | 0.000750s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000764s | 0.000760s | 0.000760s | byte equality observed |
| remove_const_test.test | 10 | 0.000779s | 0.000769s | 0.000763s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000759s | 0.000762s | 0.000759s | byte equality observed |
| remove_cv_test.test | 10 | 0.000757s | 0.000766s | 0.000788s | byte equality observed |
| remove_extent_test.test | 10 | 0.000776s | 0.000746s | 0.000748s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000767s | 0.000757s | 0.000749s | byte equality observed |
| remove_reference_test.test | 10 | 0.000755s | 0.000777s | 0.000772s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000763s | 0.000786s | 0.000748s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000772s | 0.000764s | 0.000759s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000799s | 0.000785s | 0.000780s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000762s | 0.000765s | 0.000770s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000768s | 0.000745s | 0.000793s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000748s | 0.000775s | 0.000768s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000755s | 0.000758s | 0.000772s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000776s | 0.000766s | 0.000771s | byte equality observed |
| type_identity_test.test | 10 | 0.000784s | 0.000736s | 0.000771s | byte equality observed |
| type_traits_test.test | 10 | 0.000361s | 0.000368s | 0.000783s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000823s | 0.000814s | 0.000817s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
