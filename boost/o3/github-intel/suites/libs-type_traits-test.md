# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.103329 | 0.279081 | 0.381022 | 0.001244 | 0.001353 | 0.001040 |
| type_traits_test.test | RUN | 0.132535 | 0.279893 | 0.377371 | 0.000588 | 0.000524 | 0.001102 |
| type_identity_test.test | RUN | 0.269249 | 0.968408 | 1.982929 | 0.001206 | 0.001410 | 0.001156 |
| tricky_rvalue_test.test | RUN | 0.090813 | 0.221274 | 0.294719 | 0.001294 | 0.001324 | 0.001273 |
| tricky_partial_spec_test.test | RUN | 0.110365 | 0.315017 | 0.475338 | 0.001072 | 0.001201 | 0.001179 |
| tricky_is_enum_test.test | RUN | 0.087165 | 0.209098 | 0.274212 | 0.001203 | 0.001196 | 0.001186 |
| tricky_incomplete_type_test.test | RUN | 0.140973 | 0.323122 | 0.446420 | 0.001223 | 0.001237 | 0.001191 |
| tricky_function_type_test.test | RUN | 0.117600 | 0.339016 | 0.517305 | 0.001193 | 0.001361 | 0.001164 |
| tricky_add_pointer_test.test | RUN | 0.179921 | 0.580289 | 1.130414 | 0.001204 | 0.001314 | 0.001326 |
| tricky_abstract_type_test.test | RUN | 0.092227 | 0.211685 | 0.287170 | 0.001340 | 0.001230 | 0.001357 |
| remove_volatile_test.test | RUN | 0.247832 | 0.827873 | 1.782774 | 0.001272 | 0.001421 | 0.001100 |
| remove_reference_test.test | RUN | 0.255503 | 0.882137 | 1.870109 | 0.001276 | 0.001488 | 0.001171 |
| remove_pointer_test.test | RUN | 0.263671 | 0.926580 | 1.948078 | 0.001654 | 0.001335 | 0.001167 |
| remove_extent_test.test | RUN | 0.257021 | 0.889688 | 1.845122 | 0.001262 | 0.001364 | 0.001172 |
| remove_cv_test.test | RUN | 0.243543 | 0.881773 | 1.944145 | 0.001368 | 0.001365 | 0.001243 |
| remove_cv_ref_test.test | RUN | 0.540976 | 2.189634 | 4.660353 | 0.001222 | 0.001236 | 0.001157 |
| remove_const_test.test | RUN | 0.249592 | 0.834206 | 1.770324 | 0.001420 | 0.001443 | 0.001156 |
| remove_bounds_test.test | RUN | 0.256784 | 0.877796 | 1.857747 | 0.001246 | 0.001326 | 0.001238 |
| remove_all_extents_test.test | RUN | 0.262904 | 0.887510 | 1.880735 | 0.001143 | 0.001146 | 0.001127 |
| rank_test.test | RUN | 0.091740 | 0.225947 | 0.288945 | 0.001176 | 0.001334 | 0.001212 |
| promote_mpl_test.test | RUN | 0.075482 | 0.192457 | 0.208899 | 0.000437 | 0.000512 | 0.001192 |
| promote_enum_test.test | RUN | 0.017547 | 0.046305 | 0.050978 | 0.000489 | 0.000551 | 0.001056 |
| promote_enum_msvc_bug_test.test | RUN | 0.015370 | 0.041274 | 0.043930 | 0.000514 | 0.000503 | 0.001090 |
| promote_basic_test.test | RUN | 0.019159 | 0.055513 | 0.050221 | 0.000517 | 0.000543 | 0.001040 |
| negation_test.test | RUN | 0.084718 | 0.202560 | 0.256740 | 0.001256 | 0.001108 | 0.001202 |
| mpl_interop_test3.test | RUN | 0.070580 | 0.189635 | 0.199905 | 0.000503 | 0.000517 | 0.001341 |
| mpl_interop_test2.test | RUN | 0.025483 | 0.055616 | 0.054430 | 0.000504 | 0.000519 | 0.001166 |
| mpl_interop_test1.test | RUN | 0.014266 | 0.037598 | 0.039174 | 0.000528 | 0.000578 | 0.001002 |
| make_void_test.test | RUN | 0.091323 | 0.218546 | 0.304437 | 0.001460 | 0.001368 | 0.001174 |
| make_unsigned_test.test | RUN | 0.108883 | 0.289029 | 0.417902 | 0.001249 | 0.001240 | 0.000990 |
| make_signed_test.test | RUN | 0.107597 | 0.288148 | 0.404816 | 0.001206 | 0.001386 | 0.001125 |
| is_volatile_test.test | RUN | 0.093571 | 0.245331 | 0.344844 | 0.001205 | 0.001209 | 0.001141 |
| is_void_test.test | RUN | 0.093219 | 0.232474 | 0.317653 | 0.001400 | 0.001393 | 0.001154 |
| is_virtual_base_of_test.test | RUN | 0.105461 | 0.294234 | 0.430260 | 0.001207 | 0.001083 | 0.001204 |
| is_unsigned_test.test | RUN | 0.093243 | 0.236399 | 0.320987 | 0.001258 | 0.001193 | 0.001089 |
| is_unscoped_enum_test.test | RUN | 0.093086 | 0.216445 | 0.269516 | 0.001180 | 0.001036 | 0.001099 |
| is_union_test.test | RUN | 0.098515 | 0.267959 | 0.399349 | 0.001304 | 0.001338 | 0.001194 |
| is_unbounded_array_test.test | RUN | 0.090381 | 0.231175 | 0.304980 | 0.001475 | 0.001482 | 0.001089 |
| is_trivially_copyable_test.test | RUN | 0.148172 | 0.477577 | 0.773960 | 0.001240 | 0.001447 | 0.001301 |
| is_swappable_test.test | RUN | 0.123141 | 0.362573 | 0.582337 | 0.001147 | 0.001188 | 0.001080 |
| is_stateless_test.test | RUN | 0.137678 | 0.414599 | 0.649874 | 0.001312 | 0.001390 | 0.001204 |
| is_signed_test.test | RUN | 0.093337 | 0.236941 | 0.334444 | 0.001203 | 0.001412 | 0.000939 |
| is_scoped_enum_test.test | RUN | 0.091354 | 0.213887 | 0.279408 | 0.001405 | 0.001288 | 0.001057 |
| is_scalar_test.test | RUN | 0.121537 | 0.373679 | 0.605424 | 0.001183 | 0.001237 | 0.001253 |
| is_same_test.test | RUN | 0.090796 | 0.228095 | 0.299890 | 0.001406 | 0.000901 | 0.001027 |
| is_rvalue_reference_test.test | RUN | 0.094878 | 0.255054 | 0.352709 | 0.001232 | 0.001454 | 0.001042 |
| is_reference_test.test | RUN | 0.097034 | 0.260037 | 0.359941 | 0.001402 | 0.001309 | 0.001160 |
| is_polymorphic_test.test | RUN | 0.101376 | 0.271149 | 0.384425 | 0.001149 | 0.001222 | 0.001191 |
| is_pointer_test.test | RUN | 0.098298 | 0.264479 | 0.382458 | 0.001634 | 0.000917 | 0.001099 |
| is_pod_test.test | RUN | 0.126190 | 0.428018 | 0.667703 | 0.001193 | 0.001261 | 0.001178 |
| is_object_test.test | RUN | 0.090461 | 0.225262 | 0.290326 | 0.001194 | 0.001164 | 0.001142 |
| is_nothrow_swappable_test.test | RUN | 0.133712 | 0.390036 | 0.649753 | 0.001406 | 0.001279 | 0.001219 |
| is_nothrow_move_constructible_test.test | RUN | 0.131132 | 0.405552 | 0.644538 | 0.001262 | 0.001073 | 0.001103 |
| is_nothrow_move_assignable_test.test | RUN | 0.128488 | 0.409422 | 0.664455 | 0.001070 | 0.001315 | 0.001166 |
| is_noncopyable_test.test | RUN | 0.090653 | 0.227833 | 0.312833 | 0.001129 | 0.001312 | 0.000976 |
| is_member_pointer_test.test | RUN | 0.093247 | 0.227754 | 0.302983 | 0.001258 | 0.001340 | 0.001205 |
| is_member_obj_test.test | RUN | 0.092738 | 0.228147 | 0.321233 | 0.001167 | 0.001053 | 0.001158 |
| is_member_func_test.test | RUN | 0.094026 | 0.244003 | 0.334588 | 0.001135 | 0.001193 | 0.001127 |
| is_lvalue_reference_test.test | RUN | 0.094241 | 0.261007 | 0.361464 | 0.000963 | 0.001352 | 0.001305 |
| is_list_constructible_test.test | RUN | 0.115341 | 0.302952 | 0.408004 | 0.001344 | 0.001241 | 0.001178 |
| is_integral_test.test | RUN | 0.114541 | 0.355098 | 0.556291 | 0.001296 | 0.001308 | 0.001297 |
| is_fundamental_test.test | RUN | 0.115975 | 0.362963 | 0.574538 | 0.001068 | 0.001173 | 0.001077 |
| is_function_test.test | RUN | 0.093440 | 0.240384 | 0.336356 | 0.001314 | 0.001166 | 0.001179 |
| is_floating_point_test.test | RUN | 0.100306 | 0.262251 | 0.365634 | 0.001291 | 0.001324 | 0.001110 |
| is_float_test.test | RUN | 0.097627 | 0.260854 | 0.373398 | 0.001011 | 0.001249 | 0.000951 |
| is_final_test.test | RUN | 0.097649 | 0.268051 | 0.381929 | 0.000989 | 0.001105 | 0.001148 |
| is_enum_test.test | RUN | 0.088900 | 0.223114 | 0.292761 | 0.001322 | 0.000911 | 0.001184 |
| is_empty_test.test | RUN | 0.100057 | 0.241244 | 0.336987 | 0.001308 | 0.001493 | 0.001340 |
| is_detected_test.test | RUN | 0.088183 | 0.212330 | 0.275558 | 0.001311 | 0.001122 | 0.001334 |
| is_detected_exact_test.test | RUN | 0.087928 | 0.210406 | 0.275537 | 0.001112 | 0.001153 | 0.001214 |
| is_destructible_test.test | RUN | 0.124332 | 0.403696 | 0.647326 | 0.001008 | 0.001387 | 0.001163 |
| is_default_constr_test.test | RUN | 0.129167 | 0.417838 | 0.661601 | 0.001403 | 0.001506 | 0.001200 |
| is_copy_constructible_test.test | RUN | 0.135048 | 0.442228 | 0.694899 | 0.001424 | 0.000857 | 0.001247 |
| is_copy_assignable_test.test | RUN | 0.134779 | 0.426058 | 0.693952 | 0.001167 | 0.001263 | 0.001120 |
| is_convertible_test.test | RUN | 0.129769 | 0.392523 | 0.568679 | 0.001243 | 0.001360 | 0.001237 |
| is_constructible_test.test | RUN | 0.109385 | 0.277864 | 0.398980 | 0.001288 | 0.001276 | 0.001276 |
| is_const_test.test | RUN | 0.093384 | 0.245815 | 0.331022 | 0.001073 | 0.001164 | 0.001171 |
| is_compound_test.test | RUN | 0.089783 | 0.212733 | 0.271393 | 0.001221 | 0.001199 | 0.001191 |
| is_complex_test.test | RUN | 0.119636 | 0.281291 | 0.370752 | 0.001292 | 0.001264 | 0.001288 |
| is_complete_test.test | RUN | 0.106689 | 0.283020 | 0.438127 | 0.001141 | 0.001201 | 0.001075 |
| is_class_test.test | RUN | 0.096130 | 0.253181 | 0.363705 | 0.001220 | 0.001404 | 0.001158 |
| is_bounded_array_test.test | RUN | 0.091718 | 0.229027 | 0.303461 | 0.001413 | 0.001198 | 0.001254 |
| is_base_of_test.test | RUN | 0.096561 | 0.251532 | 0.356259 | 0.001180 | 0.001450 | 0.001210 |
| is_base_and_derived_test.test | RUN | 0.098210 | 0.250595 | 0.340106 | 0.001296 | 0.001209 | 0.001088 |
| is_assignable_test.test | RUN | 0.117673 | 0.350836 | 0.550021 | 0.001197 | 0.001306 | 0.001138 |
| is_array_test.test | RUN | 0.095715 | 0.244244 | 0.335121 | 0.001099 | 0.001372 | 0.001159 |
| is_arithmetic_test.test | RUN | 0.116585 | 0.355624 | 0.536280 | 0.001237 | 0.001406 | 0.001288 |
| is_abstract_test.test | RUN | 0.215269 | 0.970058 | 2.016267 | 0.001296 | 0.001202 | 0.001190 |
| integral_constant_test.test | RUN | 0.013031 | 0.036538 | 0.040893 | 0.000573 | 0.000556 | 0.001101 |
| has_virtual_destructor_test.test | RUN | 0.105920 | 0.273327 | 0.393205 | 0.001363 | 0.001400 | 0.001170 |
| has_unary_plus_test.test | RUN | 0.198313 | 0.983756 | 1.501578 | 0.001242 | 0.001316 | 0.001304 |
| has_unary_minus_test.test | RUN | 0.196812 | 0.991593 | 1.469179 | 0.001237 | 0.001407 | 0.001082 |
| has_trivial_move_constructor_test.test | RUN | 0.132774 | 0.430791 | 0.680743 | 0.001142 | 0.001140 | 0.001380 |
| has_trivial_move_assign_test.test | RUN | 0.127471 | 0.410207 | 0.664570 | 0.001123 | 0.001398 | 0.001433 |
| has_trivial_destructor_test.test | RUN | 0.129150 | 0.423172 | 0.681038 | 0.001278 | 0.001250 | 0.001248 |
| has_trivial_copy_test.test | RUN | 0.138092 | 0.442914 | 0.703342 | 0.001193 | 0.001503 | 0.001217 |
| has_trivial_constr_test.test | RUN | 0.133647 | 0.447676 | 0.708230 | 0.001296 | 0.001455 | 0.001216 |
| has_trivial_assign_test.test | RUN | 0.134290 | 0.440979 | 0.696592 | 0.001389 | 0.001508 | 0.001214 |
| has_right_shift_test.test | RUN | 0.205128 | 0.817968 | 1.557964 | 0.001201 | 0.001314 | 0.001216 |
| has_right_shift_assign_test.test | RUN | 0.192349 | 0.767642 | 1.460881 | 0.001280 | 0.001405 | 0.001286 |
| has_prefix_classes3_test.test | RUN | 0.139958 | 0.452605 | 0.757983 | 0.001414 | 0.001340 | 0.001163 |
| has_prefix_classes2_test.test | RUN | 0.141109 | 0.449212 | 0.744771 | 0.001133 | 0.001440 | 0.001012 |
| has_prefix_classes1_test.test | RUN | 0.141375 | 0.456022 | 0.698491 | 0.001423 | 0.001328 | 0.001284 |
| has_prefix_classes0_test.test | RUN | 0.140912 | 0.452884 | 0.726575 | 0.001045 | 0.001186 | 0.001274 |
| has_pre_increment_test.test | RUN | 0.194497 | 0.996594 | 1.496415 | 0.001159 | 0.001241 | 0.001355 |
| has_pre_decrement_test.test | RUN | 0.192969 | 0.997848 | 1.482144 | 0.001135 | 0.001262 | 0.001256 |
| has_postfix_classes3_test.test | RUN | 0.141723 | 0.460845 | 0.738317 | 0.001067 | 0.001308 | 0.001255 |
| has_postfix_classes2_test.test | RUN | 0.137734 | 0.448457 | 0.721874 | 0.001165 | 0.001278 | 0.001091 |
| has_postfix_classes1_test.test | RUN | 0.142972 | 0.462233 | 0.727139 | 0.001288 | 0.001268 | 0.001195 |
| has_postfix_classes0_test.test | RUN | 0.139509 | 0.457861 | 0.768394 | 0.001118 | 0.001341 | 0.001418 |
| has_post_increment_test.test | RUN | 0.196402 | 0.994708 | 1.478496 | 0.001159 | 0.001213 | 0.001168 |
| has_post_decrement_test.test | RUN | 0.194500 | 1.002032 | 1.485877 | 0.001307 | 0.001318 | 0.001504 |
| has_plus_test.test | RUN | 0.198462 | 0.765581 | 1.446360 | 0.001170 | 0.001255 | 0.001186 |
| has_plus_assign_test.test | RUN | 0.203586 | 0.764692 | 1.476839 | 0.001091 | 0.001307 | 0.001193 |
| has_operator_new_test.test | RUN | 0.129215 | 0.399947 | 0.623871 | 0.001306 | 0.001326 | 0.001193 |
| has_nothrow_destructor_test.test | RUN | 0.133303 | 0.442619 | 0.703417 | 0.001077 | 0.001411 | 0.001245 |
| has_nothrow_copy_test.test | RUN | 0.129496 | 0.420579 | 0.665214 | 0.001346 | 0.001087 | 0.001202 |
| has_nothrow_constr_test.test | RUN | 0.124090 | 0.408960 | 0.688449 | 0.001292 | 0.001302 | 0.001216 |
| has_nothrow_assign_test.test | RUN | 0.109912 | 0.407884 | 0.647751 | 0.001260 | 0.001403 | 0.001197 |
| has_not_equal_to_test.test | RUN | 0.182895 | 0.991162 | 1.485364 | 0.001171 | 0.001263 | 0.001240 |
| has_negate_test.test | RUN | 0.185821 | 0.751067 | 1.431749 | 0.001267 | 0.001418 | 0.001273 |
| has_multiplies_test.test | RUN | 0.192152 | 0.768588 | 1.471198 | 0.001300 | 0.001124 | 0.001180 |
| has_multiplies_assign_test.test | RUN | 0.192989 | 0.766242 | 1.444208 | 0.001321 | 0.001253 | 0.001103 |
| has_modulus_test.test | RUN | 0.194721 | 0.757090 | 1.436400 | 0.001252 | 0.001087 | 0.001322 |
| has_modulus_assign_test.test | RUN | 0.194356 | 0.756598 | 1.470992 | 0.001300 | 0.001351 | 0.001294 |
| has_minus_test.test | RUN | 0.201363 | 0.781999 | 1.478483 | 0.001243 | 0.001155 | 0.001153 |
| has_minus_assign_test.test | RUN | 0.201446 | 0.782754 | 1.450664 | 0.001355 | 0.001362 | 0.001262 |
| has_logical_or_test.test | RUN | 0.197608 | 0.782724 | 1.477060 | 0.001157 | 0.001326 | 0.001345 |
| has_logical_not_test.test | RUN | 0.189747 | 0.757089 | 1.394713 | 0.001250 | 0.001370 | 0.001189 |
| has_logical_and_test.test | RUN | 0.196899 | 0.768087 | 1.505672 | 0.001147 | 0.001190 | 0.001396 |
| has_less_test.test | RUN | 0.198685 | 0.970125 | 1.492439 | 0.001311 | 0.001426 | 0.001105 |
| has_less_equal_test.test | RUN | 0.196737 | 0.968172 | 1.509409 | 0.001305 | 0.001261 | 0.001212 |
| has_left_shift_test.test | RUN | 0.216140 | 0.964418 | 1.843194 | 0.001158 | 0.001193 | 0.001200 |
| has_left_shift_assign_test.test | RUN | 0.193909 | 0.764402 | 1.497456 | 0.001229 | 0.001438 | 0.001262 |
| has_greater_test.test | RUN | 0.198501 | 0.963935 | 1.495968 | 0.001359 | 0.001403 | 0.001105 |
| has_greater_equal_test.test | RUN | 0.196928 | 0.986961 | 1.430705 | 0.001375 | 0.001226 | 0.001155 |
| has_equal_to_test.test | RUN | 0.195416 | 0.967853 | 1.502680 | 0.001174 | 0.001339 | 0.001015 |
| has_divides_test.test | RUN | 0.195019 | 0.772376 | 1.430463 | 0.001192 | 0.001388 | 0.001080 |
| has_divides_assign_test.test | RUN | 0.198504 | 0.756814 | 1.467056 | 0.001698 | 0.001300 | 0.001093 |
| has_dereference_test.test | RUN | 0.192850 | 0.750020 | 1.378164 | 0.001223 | 0.001221 | 0.001311 |
| has_complement_test.test | RUN | 0.193937 | 0.985803 | 1.484686 | 0.001142 | 0.001216 | 0.001207 |
| has_bit_xor_test.test | RUN | 0.194894 | 0.770914 | 1.431334 | 0.001310 | 0.001358 | 0.001196 |
| has_bit_xor_assign_test.test | RUN | 0.201215 | 0.761574 | 1.468707 | 0.001491 | 0.001385 | 0.001185 |
| has_bit_or_test.test | RUN | 0.191536 | 0.763478 | 1.413753 | 0.001219 | 0.001470 | 0.001178 |
| has_bit_or_assign_test.test | RUN | 0.194464 | 0.779373 | 1.503777 | 0.001308 | 0.001490 | 0.001044 |
| has_bit_and_test.test | RUN | 0.194174 | 0.777961 | 1.425498 | 0.001284 | 0.001350 | 0.001207 |
| has_bit_and_assign_test.test | RUN | 0.198581 | 0.762846 | 1.476437 | 0.001458 | 0.001320 | 0.001106 |
| has_binary_classes9_test.test | RUN | 0.209742 | 0.919112 | 1.636148 | 0.001221 | 0.001464 | 0.001094 |
| has_binary_classes8_test.test | RUN | 0.211518 | 0.925751 | 1.644165 | 0.001082 | 0.001277 | 0.001169 |
| has_binary_classes7_test.test | RUN | 0.209689 | 0.908641 | 1.672454 | 0.001082 | 0.001290 | 0.001129 |
| has_binary_classes6_test.test | RUN | 0.209968 | 0.887448 | 1.690201 | 0.001321 | 0.001260 | 0.001233 |
| has_binary_classes5_test.test | RUN | 0.209844 | 0.894851 | 1.630241 | 0.001157 | 0.001484 | 0.001147 |
| has_binary_classes4_test.test | RUN | 0.216026 | 0.924045 | 1.686159 | 0.001255 | 0.001327 | 0.001003 |
| has_binary_classes3_test.test | RUN | 0.204499 | 0.919795 | 1.636111 | 0.001278 | 0.001281 | 0.001189 |
| has_binary_classes2_test.test | RUN | 0.215662 | 0.935712 | 1.672177 | 0.001159 | 0.001292 | 0.001246 |
| has_binary_classes1_test.test | RUN | 0.211892 | 0.914511 | 1.639885 | 0.001146 | 0.001190 | 0.001177 |
| has_binary_classes0_test.test | RUN | 0.216390 | 0.925997 | 1.604419 | 0.001191 | 0.001194 | 0.001233 |
| function_traits_test.test | RUN | 0.095727 | 0.248481 | 0.341013 | 0.001231 | 0.001421 | 0.001117 |
| floating_point_promotion_test.test | RUN | 0.093590 | 0.240695 | 0.315254 | 0.001389 | 0.001329 | 0.001193 |
| extent_test.test | RUN | 0.096463 | 0.239565 | 0.341020 | 0.001246 | 0.001347 | 0.001215 |
| enable_if_test.test | RUN | 0.086664 | 0.205700 | 0.269382 | 0.001247 | 0.001243 | 0.001102 |
| disjunction_test.test | RUN | 0.091190 | 0.217849 | 0.280966 | 0.001371 | 0.001208 | 0.001216 |
| detected_test.test | RUN | 0.089009 | 0.203817 | 0.260781 | 0.001065 | 0.001136 | 0.001261 |
| detected_or_test.test | RUN | 0.092642 | 0.214852 | 0.277293 | 0.001202 | 0.001208 | 0.001252 |
| decay_test.test | RUN | 0.245041 | 0.819841 | 1.578261 | 0.001306 | 0.001462 | 0.001102 |
| cxx14_aliases_test.test | RUN | 0.143216 | 0.320269 | 0.451752 | 0.001207 | 0.001242 | 0.001161 |
| copy_reference_test.test | RUN | 0.088331 | 0.208904 | 0.274575 | 0.001182 | 0.001173 | 0.001150 |
| copy_cv_test.test | RUN | 0.093584 | 0.220757 | 0.299684 | 0.001202 | 0.001295 | 0.001166 |
| copy_cv_ref_test.test | RUN | 0.131223 | 0.371896 | 0.643401 | 0.001180 | 0.001255 | 0.001229 |
| conjunction_test.test | RUN | 0.088193 | 0.212669 | 0.289881 | 0.001162 | 0.001260 | 0.001097 |
| conditional_test.test | RUN | 0.086482 | 0.216385 | 0.282201 | 0.001137 | 0.001402 | 0.001117 |
| common_type_test.test | RUN | 0.121985 | 0.325230 | 0.523587 | 0.001201 | 0.001048 | 0.001096 |
| common_type_sfinae_test.test | RUN | 0.087663 | 0.200345 | 0.253249 | 0.001360 | 0.001196 | 0.001099 |
| common_type_sfinae2_test.test | RUN | 0.090881 | 0.212570 | 0.276052 | 0.001155 | 0.001201 | 0.001083 |
| common_type_6_test.test | RUN | 0.092566 | 0.215341 | 0.286659 | 0.001169 | 0.001240 | 0.001158 |
| common_type_5_test.test | RUN | 0.097047 | 0.215812 | 0.287600 | 0.001216 | 0.001254 | 0.001236 |
| common_type_4_test.test | RUN | 0.095978 | 0.232792 | 0.341432 | 0.001211 | 0.001269 | 0.001134 |
| common_type_3_test.test | RUN | 0.086595 | 0.201734 | 0.241266 | 0.001235 | 0.001299 | 0.001124 |
| common_type_2_test.test | RUN | 0.118262 | 0.318214 | 0.522870 | 0.001280 | 0.001368 | 0.001089 |
| alignment_of_test.test | RUN | 0.097835 | 0.257180 | 0.350799 | 0.001193 | 0.000984 | 0.001178 |
| alignment_of_a2_test.test | RUN | 0.096780 | 0.257097 | 0.347428 | 0.001146 | 0.001208 | 0.001073 |
| aligned_storage_test.test | RUN | 0.098442 | 0.254655 | 0.323228 | 0.001240 | 0.001387 | 0.001169 |
| aligned_storage_empy_test.test | RUN | 0.112206 | 0.283744 | 0.422695 | 0.001250 | 0.001232 | 0.001199 |
| aligned_storage_a2_test.test | RUN | 0.099460 | 0.250243 | 0.319072 | 0.001294 | 0.001433 | 0.001191 |
| add_volatile_test.test | RUN | 0.222072 | 0.718433 | 1.462818 | 0.001185 | 0.001187 | 0.001104 |
| add_rvalue_reference_test.test | RUN | 0.246017 | 0.818146 | 1.682168 | 0.001190 | 0.001106 | 0.001101 |
| add_reference_test.test | RUN | 0.241833 | 0.804635 | 1.671724 | 0.001159 | 0.001272 | 0.001192 |
| add_pointer_test.test | RUN | 0.152938 | 0.450515 | 0.882626 | 0.001143 | 0.001188 | 0.001135 |
| add_lvalue_reference_test.test | RUN | 0.241177 | 0.791737 | 1.658286 | 0.001268 | 0.001291 | 0.001089 |
| add_cv_test.test | RUN | 0.229928 | 0.771105 | 1.538508 | 0.001260 | 0.001216 | 0.001227 |
| add_const_test.test | RUN | 0.228087 | 0.761887 | 1.551990 | 0.001143 | 0.001092 | 0.001087 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.081701 | 0.198242 | 0.259933 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.087555 | 0.200564 | 0.264489 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.080523 | 0.191237 | 0.247441 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.082589 | 0.191107 | 0.247333 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.082670 | 0.192824 | 0.247005 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.080983 | 0.188106 | 0.236098 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.083434 | 0.195560 | 0.249325 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.081261 | 0.191274 | 0.246914 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.080601 | 0.183507 | 0.248994 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.082436 | 0.183288 | 0.248921 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.081782 | 0.191639 | 0.249829 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.083444 | 0.192162 | 0.246839 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.082820 | 0.192814 | 0.246969 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.082727 | 0.194219 | 0.249527 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.081634 | 0.194185 | 0.249770 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.082378 | 0.193844 | 0.248725 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.081885 | 0.190978 | 0.249092 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.082018 | 0.194484 | 0.251167 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.082299 | 0.196186 | 0.251060 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.081020 | 0.193594 | 0.248813 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.082348 | 0.191924 | 0.249482 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.081581 | 0.193459 | 0.248718 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.131344 | 0.412766 | 0.681143 | 0.001402 | 0.001425 | 0.001429 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.125568 | 0.411708 | 0.672679 | 0.001217 | 0.001460 | 0.001220 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.129620 | 0.421192 | 0.684385 | 0.000849 | 0.000904 | 0.001073 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.129729 | 0.417403 | 0.670694 | 0.000890 | 0.000814 | 0.001094 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.082694 | 0.310970 | 0.376799 | 0.000948 | 0.000921 | 0.000851 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.989×, 0.995× | 0.992× |
| clang | 1.027× | 1.028×, 1.027× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000778s | 0.000769s | 0.000782s | byte equality observed |
| add_cv_test.test | 10 | 0.000798s | 0.000760s | 0.000787s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000790s | 0.000791s | 0.000794s | byte equality observed |
| add_pointer_test.test | 10 | 0.000787s | 0.000797s | 0.000829s | byte equality observed |
| add_reference_test.test | 10 | 0.000800s | 0.000811s | 0.000812s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000795s | 0.000809s | 0.000801s | byte equality observed |
| add_volatile_test.test | 10 | 0.000805s | 0.000803s | 0.000766s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000835s | 0.000849s | 0.000840s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000793s | 0.000800s | 0.000798s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000837s | 0.000835s | 0.000846s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000797s | 0.000787s | 0.000770s | byte equality observed |
| alignment_of_test.test | 10 | 0.000777s | 0.000808s | 0.000818s | byte equality observed |
| common_type_2_test.test | 10 | 0.000788s | 0.000783s | 0.000828s | byte equality observed |
| common_type_3_test.test | 10 | 0.000789s | 0.000778s | 0.000827s | byte equality observed |
| common_type_4_test.test | 10 | 0.000797s | 0.000760s | 0.000805s | byte equality observed |
| common_type_5_test.test | 10 | 0.000799s | 0.000760s | 0.000794s | byte equality observed |
| common_type_6_test.test | 10 | 0.000807s | 0.000772s | 0.000796s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000809s | 0.000796s | 0.000804s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000802s | 0.000804s | 0.000785s | byte equality observed |
| common_type_test.test | 10 | 0.000806s | 0.000798s | 0.000784s | byte equality observed |
| conditional_test.test | 10 | 0.000795s | 0.000824s | 0.000785s | byte equality observed |
| conjunction_test.test | 10 | 0.000768s | 0.000789s | 0.000768s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000803s | 0.000768s | 0.000790s | byte equality observed |
| copy_cv_test.test | 10 | 0.000784s | 0.000770s | 0.000794s | byte equality observed |
| copy_reference_test.test | 10 | 0.000787s | 0.000773s | 0.000808s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000792s | 0.000806s | 0.000781s | byte equality observed |
| decay_test.test | 10 | 0.000795s | 0.000790s | 0.000791s | byte equality observed |
| detected_or_test.test | 10 | 0.000808s | 0.000786s | 0.000803s | byte equality observed |
| detected_test.test | 10 | 0.000798s | 0.000759s | 0.000817s | byte equality observed |
| disjunction_test.test | 10 | 0.000792s | 0.000786s | 0.000821s | byte equality observed |
| enable_if_test.test | 10 | 0.000793s | 0.000785s | 0.000812s | byte equality observed |
| extent_test.test | 10 | 0.000766s | 0.000770s | 0.000806s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000795s | 0.000800s | 0.000813s | byte equality observed |
| function_traits_test.test | 10 | 0.000782s | 0.000774s | 0.000828s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000797s | 0.000786s | 0.000823s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000801s | 0.000771s | 0.000767s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000759s | 0.000797s | 0.000787s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000789s | 0.000790s | 0.000784s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000804s | 0.000774s | 0.000768s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000779s | 0.000774s | 0.000804s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000787s | 0.000779s | 0.000794s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000768s | 0.000775s | 0.000812s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000765s | 0.000789s | 0.000823s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000761s | 0.000773s | 0.000774s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000771s | 0.000784s | 0.000790s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000785s | 0.000781s | 0.000785s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000811s | 0.000766s | 0.000779s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000764s | 0.000815s | 0.000815s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000794s | 0.000817s | 0.000795s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000801s | 0.000806s | 0.000804s | byte equality observed |
| has_complement_test.test | 10 | 0.000787s | 0.000781s | 0.000804s | byte equality observed |
| has_dereference_test.test | 10 | 0.000810s | 0.000770s | 0.000770s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000815s | 0.000780s | 0.000765s | byte equality observed |
| has_divides_test.test | 10 | 0.000799s | 0.000768s | 0.000796s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000799s | 0.000743s | 0.000800s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000795s | 0.000771s | 0.000781s | byte equality observed |
| has_greater_test.test | 10 | 0.000780s | 0.000778s | 0.000775s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000782s | 0.000758s | 0.000794s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000786s | 0.000779s | 0.000812s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000796s | 0.000791s | 0.000818s | byte equality observed |
| has_less_test.test | 10 | 0.000832s | 0.000791s | 0.000822s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000792s | 0.000802s | 0.000788s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000782s | 0.000808s | 0.000803s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000788s | 0.000791s | 0.000787s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000758s | 0.000785s | 0.000806s | byte equality observed |
| has_minus_test.test | 10 | 0.000811s | 0.000770s | 0.000792s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000810s | 0.000790s | 0.000775s | byte equality observed |
| has_modulus_test.test | 10 | 0.000791s | 0.000826s | 0.000811s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000796s | 0.000784s | 0.000787s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000800s | 0.000815s | 0.000789s | byte equality observed |
| has_negate_test.test | 10 | 0.000793s | 0.000814s | 0.000809s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000788s | 0.000801s | 0.000819s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000774s | 0.000754s | 0.000807s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000795s | 0.000783s | 0.000825s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000775s | 0.000764s | 0.000825s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000793s | 0.000778s | 0.000814s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000815s | 0.000790s | 0.000838s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000783s | 0.000791s | 0.000789s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000798s | 0.000804s | 0.000788s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000784s | 0.000777s | 0.000776s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000782s | 0.000780s | 0.000788s | byte equality observed |
| has_plus_test.test | 10 | 0.000802s | 0.000779s | 0.000807s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000823s | 0.000761s | 0.000816s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000786s | 0.000781s | 0.000801s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000787s | 0.000788s | 0.000807s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000794s | 0.000803s | 0.000812s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000794s | 0.000771s | 0.000816s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000806s | 0.000773s | 0.000804s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000810s | 0.000763s | 0.000768s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000809s | 0.000752s | 0.000780s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000812s | 0.000760s | 0.000804s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000785s | 0.000797s | 0.000813s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000791s | 0.000789s | 0.000788s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000800s | 0.000800s | 0.000810s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000826s | 0.000809s | 0.000803s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000792s | 0.000769s | 0.000792s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000810s | 0.000810s | 0.000812s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000830s | 0.000817s | 0.000810s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000829s | 0.000809s | 0.000826s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000770s | 0.000768s | 0.000799s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000817s | 0.000776s | 0.000791s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000788s | 0.000782s | 0.000806s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000796s | 0.000795s | 0.000810s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000793s | 0.000789s | 0.000787s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000790s | 0.000794s | 0.000801s | byte equality observed |
| integral_constant_test.test | 10 | 0.000365s | 0.000372s | 0.000796s | byte equality observed |
| is_abstract_test.test | 10 | 0.000784s | 0.000773s | 0.000783s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000756s | 0.000784s | 0.000772s | byte equality observed |
| is_array_test.test | 10 | 0.000781s | 0.000764s | 0.000783s | byte equality observed |
| is_assignable_test.test | 10 | 0.000790s | 0.000783s | 0.000793s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000787s | 0.000769s | 0.000778s | byte equality observed |
| is_base_of_test.test | 10 | 0.000818s | 0.000777s | 0.000785s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000809s | 0.000763s | 0.000799s | byte equality observed |
| is_class_test.test | 10 | 0.000805s | 0.000764s | 0.000813s | byte equality observed |
| is_complete_test.test | 10 | 0.000799s | 0.000804s | 0.000813s | byte equality observed |
| is_complex_test.test | 10 | 0.000804s | 0.000820s | 0.000806s | byte equality observed |
| is_compound_test.test | 10 | 0.000793s | 0.000794s | 0.000799s | byte equality observed |
| is_const_test.test | 10 | 0.000803s | 0.000780s | 0.000809s | byte equality observed |
| is_constructible_test.test | 10 | 0.000785s | 0.000787s | 0.000827s | byte equality observed |
| is_convertible_test.test | 10 | 0.000794s | 0.000800s | 0.000812s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000781s | 0.000795s | 0.000816s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000786s | 0.000788s | 0.000776s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000808s | 0.000788s | 0.000777s | byte equality observed |
| is_destructible_test.test | 10 | 0.000770s | 0.000804s | 0.000793s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000778s | 0.000786s | 0.000801s | byte equality observed |
| is_detected_test.test | 10 | 0.000790s | 0.000768s | 0.000791s | byte equality observed |
| is_empty_test.test | 10 | 0.000779s | 0.000781s | 0.000800s | byte equality observed |
| is_enum_test.test | 10 | 0.000802s | 0.000785s | 0.000783s | byte equality observed |
| is_final_test.test | 10 | 0.000792s | 0.000802s | 0.000777s | byte equality observed |
| is_float_test.test | 10 | 0.000802s | 0.000800s | 0.000777s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000774s | 0.000750s | 0.000775s | byte equality observed |
| is_function_test.test | 10 | 0.000772s | 0.000767s | 0.000793s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000810s | 0.000779s | 0.000780s | byte equality observed |
| is_integral_test.test | 10 | 0.000816s | 0.000775s | 0.000782s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000828s | 0.000777s | 0.000801s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000773s | 0.000797s | 0.000793s | byte equality observed |
| is_member_func_test.test | 10 | 0.000794s | 0.000775s | 0.000775s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000796s | 0.000774s | 0.000804s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000794s | 0.000802s | 0.000790s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000800s | 0.000783s | 0.000809s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000803s | 0.000802s | 0.000778s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000785s | 0.000793s | 0.000779s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000820s | 0.000784s | 0.000776s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000800s | 0.000774s | 0.000793s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000800s | 0.000785s | 0.000757s | byte equality observed |
| is_object_test.test | 10 | 0.000781s | 0.000776s | 0.000778s | byte equality observed |
| is_pod_test.test | 10 | 0.000782s | 0.000786s | 0.000780s | byte equality observed |
| is_pointer_test.test | 10 | 0.000773s | 0.000816s | 0.000793s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000790s | 0.000773s | 0.000784s | byte equality observed |
| is_reference_test.test | 10 | 0.000802s | 0.000765s | 0.000805s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000786s | 0.000770s | 0.000812s | byte equality observed |
| is_same_test.test | 10 | 0.000784s | 0.000778s | 0.000807s | byte equality observed |
| is_scalar_test.test | 10 | 0.000789s | 0.000796s | 0.000774s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000790s | 0.000791s | 0.000780s | byte equality observed |
| is_signed_test.test | 10 | 0.000799s | 0.000767s | 0.000783s | byte equality observed |
| is_stateless_test.test | 10 | 0.000806s | 0.000792s | 0.000778s | byte equality observed |
| is_swappable_test.test | 10 | 0.000801s | 0.000803s | 0.000798s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000816s | 0.000816s | 0.000825s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000788s | 0.000779s | 0.000807s | byte equality observed |
| is_union_test.test | 10 | 0.000791s | 0.000781s | 0.000764s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000807s | 0.000801s | 0.000803s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000795s | 0.000792s | 0.000792s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000808s | 0.000782s | 0.000814s | byte equality observed |
| is_void_test.test | 10 | 0.000791s | 0.000811s | 0.000790s | byte equality observed |
| is_volatile_test.test | 10 | 0.000781s | 0.000806s | 0.000802s | byte equality observed |
| make_signed_test.test | 10 | 0.000790s | 0.000795s | 0.000808s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000806s | 0.000802s | 0.000794s | byte equality observed |
| make_void_test.test | 10 | 0.000782s | 0.000795s | 0.000816s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000372s | 0.000368s | 0.000782s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000371s | 0.000371s | 0.000788s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000363s | 0.000362s | 0.000765s | byte equality observed |
| negation_test.test | 10 | 0.000789s | 0.000777s | 0.000790s | byte equality observed |
| promote_basic_test.test | 10 | 0.000373s | 0.000369s | 0.000760s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000376s | 0.000370s | 0.000807s | byte equality observed |
| promote_enum_test.test | 10 | 0.000371s | 0.000364s | 0.000805s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000366s | 0.000368s | 0.000825s | byte equality observed |
| rank_test.test | 10 | 0.000769s | 0.000766s | 0.000803s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000798s | 0.000795s | 0.000804s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000775s | 0.000791s | 0.000813s | byte equality observed |
| remove_const_test.test | 10 | 0.000786s | 0.000795s | 0.000784s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000772s | 0.000806s | 0.000795s | byte equality observed |
| remove_cv_test.test | 10 | 0.000788s | 0.000780s | 0.000803s | byte equality observed |
| remove_extent_test.test | 10 | 0.000796s | 0.000775s | 0.000803s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000792s | 0.000760s | 0.000755s | byte equality observed |
| remove_reference_test.test | 10 | 0.000795s | 0.000776s | 0.000801s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000774s | 0.000794s | 0.000792s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000779s | 0.000779s | 0.000804s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000796s | 0.000781s | 0.000777s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000810s | 0.000768s | 0.000798s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000815s | 0.000798s | 0.000798s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000814s | 0.000750s | 0.000770s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000800s | 0.000798s | 0.000790s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000776s | 0.000800s | 0.000773s | byte equality observed |
| type_identity_test.test | 10 | 0.000793s | 0.000773s | 0.000775s | byte equality observed |
| type_traits_test.test | 10 | 0.000370s | 0.000377s | 0.000780s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000847s | 0.000842s | 0.000837s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
