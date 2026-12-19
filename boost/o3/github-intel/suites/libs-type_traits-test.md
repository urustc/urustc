# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.094602 | 0.270806 | 0.383768 | 0.001264 | 0.001357 | 0.001026 |
| type_traits_test.test | RUN | 0.125528 | 0.286687 | 0.383065 | 0.000430 | 0.000411 | 0.001136 |
| type_identity_test.test | RUN | 0.252175 | 0.949195 | 1.979721 | 0.001261 | 0.001416 | 0.001214 |
| tricky_rvalue_test.test | RUN | 0.085252 | 0.214263 | 0.302050 | 0.001207 | 0.001264 | 0.001211 |
| tricky_partial_spec_test.test | RUN | 0.101362 | 0.307555 | 0.492326 | 0.000979 | 0.001168 | 0.001347 |
| tricky_is_enum_test.test | RUN | 0.079262 | 0.208545 | 0.277158 | 0.001063 | 0.001478 | 0.001346 |
| tricky_incomplete_type_test.test | RUN | 0.131255 | 0.318575 | 0.449078 | 0.001057 | 0.001232 | 0.001179 |
| tricky_function_type_test.test | RUN | 0.109025 | 0.338696 | 0.538117 | 0.001162 | 0.001290 | 0.001037 |
| tricky_add_pointer_test.test | RUN | 0.164707 | 0.574080 | 1.135767 | 0.001016 | 0.001322 | 0.001243 |
| tricky_abstract_type_test.test | RUN | 0.085799 | 0.209026 | 0.285960 | 0.001214 | 0.001345 | 0.001197 |
| remove_volatile_test.test | RUN | 0.225829 | 0.833959 | 1.765466 | 0.001110 | 0.001294 | 0.001195 |
| remove_reference_test.test | RUN | 0.231870 | 0.873062 | 1.819030 | 0.001148 | 0.001457 | 0.001239 |
| remove_pointer_test.test | RUN | 0.246916 | 0.922220 | 1.934571 | 0.001093 | 0.001366 | 0.001274 |
| remove_extent_test.test | RUN | 0.232502 | 0.881945 | 1.822063 | 0.001153 | 0.001309 | 0.001277 |
| remove_cv_test.test | RUN | 0.228431 | 0.879083 | 1.853740 | 0.001157 | 0.001333 | 0.001314 |
| remove_cv_ref_test.test | RUN | 0.485165 | 2.169987 | 4.509998 | 0.001036 | 0.001187 | 0.001048 |
| remove_const_test.test | RUN | 0.228106 | 0.830730 | 1.736354 | 0.001292 | 0.001372 | 0.001368 |
| remove_bounds_test.test | RUN | 0.233350 | 0.872811 | 1.917607 | 0.001197 | 0.001415 | 0.001090 |
| remove_all_extents_test.test | RUN | 0.235661 | 0.884631 | 1.734768 | 0.001075 | 0.001190 | 0.001255 |
| rank_test.test | RUN | 0.084168 | 0.220684 | 0.302770 | 0.001131 | 0.001328 | 0.001123 |
| promote_mpl_test.test | RUN | 0.069686 | 0.194461 | 0.215705 | 0.000435 | 0.000547 | 0.001222 |
| promote_enum_test.test | RUN | 0.015868 | 0.046706 | 0.053939 | 0.000475 | 0.000485 | 0.001148 |
| promote_enum_msvc_bug_test.test | RUN | 0.015165 | 0.041473 | 0.045189 | 0.000457 | 0.000485 | 0.001162 |
| promote_basic_test.test | RUN | 0.016494 | 0.054638 | 0.053255 | 0.000453 | 0.000471 | 0.001271 |
| negation_test.test | RUN | 0.078325 | 0.203095 | 0.277551 | 0.001236 | 0.001256 | 0.001046 |
| mpl_interop_test3.test | RUN | 0.063981 | 0.194431 | 0.195382 | 0.000480 | 0.000448 | 0.000933 |
| mpl_interop_test2.test | RUN | 0.024357 | 0.052563 | 0.053582 | 0.000445 | 0.000415 | 0.001357 |
| mpl_interop_test1.test | RUN | 0.012782 | 0.036398 | 0.041632 | 0.000452 | 0.000441 | 0.001253 |
| make_void_test.test | RUN | 0.083101 | 0.219916 | 0.298599 | 0.001098 | 0.001253 | 0.001310 |
| make_unsigned_test.test | RUN | 0.101104 | 0.287005 | 0.403889 | 0.001072 | 0.001197 | 0.001309 |
| make_signed_test.test | RUN | 0.097594 | 0.286546 | 0.418133 | 0.001134 | 0.001173 | 0.001146 |
| is_volatile_test.test | RUN | 0.086706 | 0.243089 | 0.339807 | 0.001031 | 0.001164 | 0.001431 |
| is_void_test.test | RUN | 0.083055 | 0.225750 | 0.308164 | 0.001265 | 0.001403 | 0.001149 |
| is_virtual_base_of_test.test | RUN | 0.098726 | 0.287032 | 0.444667 | 0.001236 | 0.001095 | 0.001094 |
| is_unsigned_test.test | RUN | 0.091974 | 0.235648 | 0.337608 | 0.001036 | 0.001036 | 0.001285 |
| is_unscoped_enum_test.test | RUN | 0.087665 | 0.215131 | 0.272672 | 0.001036 | 0.001240 | 0.001151 |
| is_union_test.test | RUN | 0.094005 | 0.254252 | 0.380775 | 0.001250 | 0.001372 | 0.001469 |
| is_unbounded_array_test.test | RUN | 0.087231 | 0.226391 | 0.315646 | 0.001290 | 0.001333 | 0.001218 |
| is_trivially_copyable_test.test | RUN | 0.142462 | 0.479290 | 0.802732 | 0.001111 | 0.001391 | 0.001135 |
| is_swappable_test.test | RUN | 0.117045 | 0.354562 | 0.591113 | 0.001140 | 0.001118 | 0.001314 |
| is_stateless_test.test | RUN | 0.127923 | 0.413826 | 0.654839 | 0.001166 | 0.001355 | 0.001147 |
| is_signed_test.test | RUN | 0.087026 | 0.241356 | 0.335875 | 0.000981 | 0.001319 | 0.001092 |
| is_scoped_enum_test.test | RUN | 0.090077 | 0.212590 | 0.279726 | 0.001078 | 0.001236 | 0.001083 |
| is_scalar_test.test | RUN | 0.118644 | 0.365519 | 0.590789 | 0.001100 | 0.001292 | 0.001420 |
| is_same_test.test | RUN | 0.088613 | 0.226816 | 0.294824 | 0.001127 | 0.001477 | 0.001283 |
| is_rvalue_reference_test.test | RUN | 0.089456 | 0.250083 | 0.360508 | 0.001076 | 0.001204 | 0.001282 |
| is_reference_test.test | RUN | 0.090678 | 0.255557 | 0.366937 | 0.001048 | 0.001374 | 0.001136 |
| is_polymorphic_test.test | RUN | 0.091143 | 0.265423 | 0.387213 | 0.001113 | 0.001158 | 0.001171 |
| is_pointer_test.test | RUN | 0.089575 | 0.264072 | 0.389045 | 0.001128 | 0.001229 | 0.001275 |
| is_pod_test.test | RUN | 0.118054 | 0.426174 | 0.671196 | 0.001189 | 0.001484 | 0.001306 |
| is_object_test.test | RUN | 0.081904 | 0.220244 | 0.290829 | 0.001050 | 0.000950 | 0.001155 |
| is_nothrow_swappable_test.test | RUN | 0.120197 | 0.391678 | 0.640400 | 0.001096 | 0.001226 | 0.001204 |
| is_nothrow_move_constructible_test.test | RUN | 0.110216 | 0.407793 | 0.644510 | 0.001190 | 0.001157 | 0.001058 |
| is_nothrow_move_assignable_test.test | RUN | 0.116338 | 0.402052 | 0.644454 | 0.001092 | 0.001287 | 0.001153 |
| is_noncopyable_test.test | RUN | 0.085193 | 0.223320 | 0.303474 | 0.001087 | 0.001240 | 0.001214 |
| is_member_pointer_test.test | RUN | 0.085174 | 0.226032 | 0.307048 | 0.001038 | 0.001228 | 0.001326 |
| is_member_obj_test.test | RUN | 0.083189 | 0.230112 | 0.322765 | 0.001369 | 0.001231 | 0.001502 |
| is_member_func_test.test | RUN | 0.086533 | 0.242006 | 0.343521 | 0.001113 | 0.001416 | 0.001229 |
| is_lvalue_reference_test.test | RUN | 0.086954 | 0.251177 | 0.372449 | 0.000955 | 0.001155 | 0.001312 |
| is_list_constructible_test.test | RUN | 0.103242 | 0.300070 | 0.401051 | 0.001096 | 0.001349 | 0.001267 |
| is_integral_test.test | RUN | 0.105453 | 0.351165 | 0.559572 | 0.001153 | 0.001230 | 0.001221 |
| is_fundamental_test.test | RUN | 0.109949 | 0.358845 | 0.581554 | 0.000995 | 0.001118 | 0.001308 |
| is_function_test.test | RUN | 0.088676 | 0.242870 | 0.341530 | 0.001075 | 0.001232 | 0.001198 |
| is_floating_point_test.test | RUN | 0.093544 | 0.251018 | 0.374927 | 0.001028 | 0.001248 | 0.001215 |
| is_float_test.test | RUN | 0.089532 | 0.257883 | 0.378191 | 0.001186 | 0.001460 | 0.001268 |
| is_final_test.test | RUN | 0.089500 | 0.261452 | 0.376398 | 0.001100 | 0.001120 | 0.001217 |
| is_enum_test.test | RUN | 0.077463 | 0.217731 | 0.297475 | 0.001068 | 0.001251 | 0.001197 |
| is_empty_test.test | RUN | 0.089156 | 0.238250 | 0.340377 | 0.001070 | 0.001281 | 0.001162 |
| is_detected_test.test | RUN | 0.080829 | 0.205054 | 0.273425 | 0.001221 | 0.001344 | 0.001262 |
| is_detected_exact_test.test | RUN | 0.077215 | 0.210053 | 0.276768 | 0.001100 | 0.001302 | 0.001193 |
| is_destructible_test.test | RUN | 0.116568 | 0.398680 | 0.644708 | 0.001072 | 0.001306 | 0.001480 |
| is_default_constr_test.test | RUN | 0.118937 | 0.412542 | 0.658019 | 0.001126 | 0.001238 | 0.001078 |
| is_copy_constructible_test.test | RUN | 0.122680 | 0.429756 | 0.733370 | 0.001151 | 0.001305 | 0.001453 |
| is_copy_assignable_test.test | RUN | 0.123220 | 0.430770 | 0.729952 | 0.001105 | 0.001152 | 0.001295 |
| is_convertible_test.test | RUN | 0.117199 | 0.386918 | 0.557411 | 0.001025 | 0.001309 | 0.001231 |
| is_constructible_test.test | RUN | 0.094908 | 0.282067 | 0.407226 | 0.001107 | 0.001174 | 0.001261 |
| is_const_test.test | RUN | 0.087301 | 0.240297 | 0.339950 | 0.001137 | 0.001085 | 0.001188 |
| is_compound_test.test | RUN | 0.079801 | 0.215794 | 0.276752 | 0.001060 | 0.001193 | 0.001260 |
| is_complex_test.test | RUN | 0.107336 | 0.281863 | 0.380908 | 0.001115 | 0.001444 | 0.001314 |
| is_complete_test.test | RUN | 0.097858 | 0.285515 | 0.431246 | 0.001080 | 0.001154 | 0.001219 |
| is_class_test.test | RUN | 0.090609 | 0.254030 | 0.359078 | 0.001080 | 0.001090 | 0.001206 |
| is_bounded_array_test.test | RUN | 0.084917 | 0.227306 | 0.306809 | 0.001028 | 0.001256 | 0.001214 |
| is_base_of_test.test | RUN | 0.085573 | 0.250181 | 0.363351 | 0.001072 | 0.001462 | 0.001156 |
| is_base_and_derived_test.test | RUN | 0.090456 | 0.244397 | 0.347418 | 0.001089 | 0.001234 | 0.001270 |
| is_assignable_test.test | RUN | 0.108343 | 0.348229 | 0.539204 | 0.001044 | 0.001183 | 0.001423 |
| is_array_test.test | RUN | 0.083764 | 0.242672 | 0.350940 | 0.001038 | 0.001152 | 0.001267 |
| is_arithmetic_test.test | RUN | 0.108183 | 0.355664 | 0.573594 | 0.001051 | 0.001353 | 0.001261 |
| is_abstract_test.test | RUN | 0.197274 | 0.955819 | 2.027504 | 0.001191 | 0.001432 | 0.001085 |
| integral_constant_test.test | RUN | 0.012368 | 0.039476 | 0.042816 | 0.000461 | 0.000615 | 0.001351 |
| has_virtual_destructor_test.test | RUN | 0.089822 | 0.278160 | 0.412393 | 0.001085 | 0.001400 | 0.001294 |
| has_unary_plus_test.test | RUN | 0.177906 | 1.003012 | 1.461263 | 0.001204 | 0.001518 | 0.001222 |
| has_unary_minus_test.test | RUN | 0.175968 | 0.976034 | 1.447016 | 0.001181 | 0.001466 | 0.001249 |
| has_trivial_move_constructor_test.test | RUN | 0.122655 | 0.424814 | 0.709255 | 0.001081 | 0.001181 | 0.001394 |
| has_trivial_move_assign_test.test | RUN | 0.119604 | 0.408649 | 0.677533 | 0.001075 | 0.001457 | 0.001312 |
| has_trivial_destructor_test.test | RUN | 0.121746 | 0.424307 | 0.674864 | 0.001112 | 0.001272 | 0.001304 |
| has_trivial_copy_test.test | RUN | 0.126249 | 0.441631 | 0.727848 | 0.001122 | 0.001366 | 0.001210 |
| has_trivial_constr_test.test | RUN | 0.126878 | 0.439522 | 0.730006 | 0.001087 | 0.001359 | 0.001217 |
| has_trivial_assign_test.test | RUN | 0.125383 | 0.436311 | 0.703091 | 0.001055 | 0.001508 | 0.001286 |
| has_right_shift_test.test | RUN | 0.187953 | 0.813711 | 1.568819 | 0.001155 | 0.001208 | 0.001204 |
| has_right_shift_assign_test.test | RUN | 0.180098 | 0.779088 | 1.450469 | 0.001031 | 0.001218 | 0.001324 |
| has_prefix_classes3_test.test | RUN | 0.131285 | 0.453403 | 0.752690 | 0.001160 | 0.001193 | 0.001249 |
| has_prefix_classes2_test.test | RUN | 0.134332 | 0.449753 | 0.746308 | 0.001015 | 0.001117 | 0.001451 |
| has_prefix_classes1_test.test | RUN | 0.132083 | 0.455705 | 0.706763 | 0.001262 | 0.001289 | 0.001296 |
| has_prefix_classes0_test.test | RUN | 0.132256 | 0.449043 | 0.759849 | 0.001115 | 0.001080 | 0.001487 |
| has_pre_increment_test.test | RUN | 0.180764 | 1.048078 | 1.447979 | 0.001181 | 0.001202 | 0.001235 |
| has_pre_decrement_test.test | RUN | 0.180419 | 1.040213 | 1.484283 | 0.000997 | 0.001220 | 0.001136 |
| has_postfix_classes3_test.test | RUN | 0.129938 | 0.453619 | 0.772845 | 0.001257 | 0.001290 | 0.001378 |
| has_postfix_classes2_test.test | RUN | 0.130664 | 0.446254 | 0.740792 | 0.001106 | 0.001117 | 0.001029 |
| has_postfix_classes1_test.test | RUN | 0.131032 | 0.450113 | 0.730453 | 0.001022 | 0.001244 | 0.001371 |
| has_postfix_classes0_test.test | RUN | 0.130856 | 0.450474 | 0.759913 | 0.001152 | 0.001052 | 0.001361 |
| has_post_increment_test.test | RUN | 0.176182 | 1.059344 | 1.458869 | 0.001297 | 0.001223 | 0.001226 |
| has_post_decrement_test.test | RUN | 0.182182 | 1.038795 | 1.460985 | 0.001115 | 0.001243 | 0.001150 |
| has_plus_test.test | RUN | 0.180570 | 0.771579 | 1.452583 | 0.001142 | 0.001056 | 0.001362 |
| has_plus_assign_test.test | RUN | 0.185013 | 0.770339 | 1.455637 | 0.001124 | 0.001125 | 0.001024 |
| has_operator_new_test.test | RUN | 0.122651 | 0.401995 | 0.651218 | 0.001215 | 0.001584 | 0.001541 |
| has_nothrow_destructor_test.test | RUN | 0.124954 | 0.435528 | 0.685820 | 0.001181 | 0.001226 | 0.001240 |
| has_nothrow_copy_test.test | RUN | 0.121887 | 0.407038 | 0.679814 | 0.001131 | 0.001272 | 0.001472 |
| has_nothrow_constr_test.test | RUN | 0.116506 | 0.402533 | 0.690789 | 0.000964 | 0.001239 | 0.001277 |
| has_nothrow_assign_test.test | RUN | 0.114336 | 0.407590 | 0.685847 | 0.001137 | 0.001388 | 0.001154 |
| has_not_equal_to_test.test | RUN | 0.181146 | 0.974993 | 1.491180 | 0.001236 | 0.001158 | 0.001214 |
| has_negate_test.test | RUN | 0.174805 | 0.740013 | 1.400252 | 0.001079 | 0.001188 | 0.001543 |
| has_multiplies_test.test | RUN | 0.181563 | 0.768164 | 1.514479 | 0.001067 | 0.001399 | 0.001423 |
| has_multiplies_assign_test.test | RUN | 0.182558 | 0.749033 | 1.510897 | 0.001140 | 0.001453 | 0.001143 |
| has_modulus_test.test | RUN | 0.181334 | 0.752951 | 1.467994 | 0.001158 | 0.001138 | 0.001515 |
| has_modulus_assign_test.test | RUN | 0.177060 | 0.754458 | 1.454114 | 0.001017 | 0.001140 | 0.001305 |
| has_minus_test.test | RUN | 0.187829 | 0.787438 | 1.560305 | 0.001081 | 0.001422 | 0.001260 |
| has_minus_assign_test.test | RUN | 0.190011 | 0.770733 | 1.566316 | 0.001165 | 0.001402 | 0.001216 |
| has_logical_or_test.test | RUN | 0.181468 | 0.763136 | 1.483698 | 0.001228 | 0.001342 | 0.001406 |
| has_logical_not_test.test | RUN | 0.175981 | 0.739070 | 1.426872 | 0.001134 | 0.001088 | 0.001338 |
| has_logical_and_test.test | RUN | 0.178067 | 0.781839 | 1.523718 | 0.001065 | 0.001334 | 0.001259 |
| has_less_test.test | RUN | 0.175309 | 0.952540 | 1.524750 | 0.001245 | 0.001272 | 0.001168 |
| has_less_equal_test.test | RUN | 0.185938 | 0.977329 | 1.483207 | 0.001235 | 0.001169 | 0.001344 |
| has_left_shift_test.test | RUN | 0.199700 | 0.962272 | 1.825953 | 0.001010 | 0.001237 | 0.001466 |
| has_left_shift_assign_test.test | RUN | 0.182406 | 0.765395 | 1.538832 | 0.001087 | 0.001372 | 0.001441 |
| has_greater_test.test | RUN | 0.179745 | 0.956374 | 1.548410 | 0.001102 | 0.001317 | 0.001211 |
| has_greater_equal_test.test | RUN | 0.183972 | 0.960435 | 1.454119 | 0.001157 | 0.001239 | 0.001374 |
| has_equal_to_test.test | RUN | 0.182950 | 0.964081 | 1.459032 | 0.001254 | 0.001182 | 0.001388 |
| has_divides_test.test | RUN | 0.173628 | 0.763528 | 1.516296 | 0.001064 | 0.001232 | 0.001525 |
| has_divides_assign_test.test | RUN | 0.185826 | 0.750985 | 1.506953 | 0.001124 | 0.001378 | 0.001259 |
| has_dereference_test.test | RUN | 0.178373 | 0.734267 | 1.392415 | 0.001270 | 0.001439 | 0.001500 |
| has_complement_test.test | RUN | 0.177332 | 0.994318 | 1.435694 | 0.001035 | 0.001324 | 0.001488 |
| has_bit_xor_test.test | RUN | 0.179366 | 0.745140 | 1.514370 | 0.001067 | 0.001309 | 0.001364 |
| has_bit_xor_assign_test.test | RUN | 0.178940 | 0.752676 | 1.499293 | 0.001196 | 0.001338 | 0.001172 |
| has_bit_or_test.test | RUN | 0.178120 | 0.741388 | 1.443864 | 0.001192 | 0.001374 | 0.001310 |
| has_bit_or_assign_test.test | RUN | 0.180516 | 0.754959 | 1.449058 | 0.001039 | 0.001274 | 0.001380 |
| has_bit_and_test.test | RUN | 0.180433 | 0.750713 | 1.520949 | 0.001095 | 0.001357 | 0.001089 |
| has_bit_and_assign_test.test | RUN | 0.183043 | 0.754054 | 1.500567 | 0.001204 | 0.001382 | 0.001213 |
| has_binary_classes9_test.test | RUN | 0.196356 | 0.914513 | 1.648051 | 0.001204 | 0.001349 | 0.001492 |
| has_binary_classes8_test.test | RUN | 0.199037 | 0.929593 | 1.646651 | 0.001195 | 0.001512 | 0.001476 |
| has_binary_classes7_test.test | RUN | 0.198105 | 0.896747 | 1.716997 | 0.001092 | 0.001322 | 0.001331 |
| has_binary_classes6_test.test | RUN | 0.196111 | 0.871142 | 1.707332 | 0.001231 | 0.001404 | 0.001360 |
| has_binary_classes5_test.test | RUN | 0.199684 | 0.892152 | 1.650072 | 0.001228 | 0.001270 | 0.001369 |
| has_binary_classes4_test.test | RUN | 0.196559 | 0.920622 | 1.646010 | 0.001061 | 0.001330 | 0.001406 |
| has_binary_classes3_test.test | RUN | 0.198252 | 0.909676 | 1.722364 | 0.001086 | 0.001491 | 0.001567 |
| has_binary_classes2_test.test | RUN | 0.196565 | 0.914092 | 1.719314 | 0.001262 | 0.001396 | 0.001291 |
| has_binary_classes1_test.test | RUN | 0.194580 | 0.905863 | 1.647062 | 0.001014 | 0.001374 | 0.001436 |
| has_binary_classes0_test.test | RUN | 0.198704 | 0.930900 | 1.637378 | 0.000976 | 0.001086 | 0.001514 |
| function_traits_test.test | RUN | 0.087599 | 0.241219 | 0.333651 | 0.001176 | 0.001449 | 0.001326 |
| floating_point_promotion_test.test | RUN | 0.083605 | 0.240312 | 0.333721 | 0.001109 | 0.001388 | 0.001294 |
| extent_test.test | RUN | 0.086891 | 0.236323 | 0.346885 | 0.001070 | 0.001170 | 0.001320 |
| enable_if_test.test | RUN | 0.078734 | 0.204587 | 0.264213 | 0.001100 | 0.001158 | 0.001339 |
| disjunction_test.test | RUN | 0.081914 | 0.209650 | 0.286294 | 0.000978 | 0.001391 | 0.001241 |
| detected_test.test | RUN | 0.080186 | 0.200502 | 0.271614 | 0.001096 | 0.001263 | 0.001295 |
| detected_or_test.test | RUN | 0.082797 | 0.210971 | 0.287725 | 0.001181 | 0.001161 | 0.001324 |
| decay_test.test | RUN | 0.225762 | 0.808694 | 1.594878 | 0.001217 | 0.001341 | 0.001408 |
| cxx14_aliases_test.test | RUN | 0.134730 | 0.308339 | 0.460233 | 0.000888 | 0.001293 | 0.001349 |
| copy_reference_test.test | RUN | 0.085231 | 0.210482 | 0.286206 | 0.001058 | 0.001287 | 0.001202 |
| copy_cv_test.test | RUN | 0.086118 | 0.217190 | 0.307375 | 0.001128 | 0.001157 | 0.001398 |
| copy_cv_ref_test.test | RUN | 0.121645 | 0.371493 | 0.660057 | 0.001154 | 0.001266 | 0.001308 |
| conjunction_test.test | RUN | 0.082223 | 0.208257 | 0.295355 | 0.001229 | 0.001250 | 0.001231 |
| conditional_test.test | RUN | 0.082813 | 0.207861 | 0.290209 | 0.001081 | 0.001079 | 0.001034 |
| common_type_test.test | RUN | 0.109871 | 0.316490 | 0.540564 | 0.001165 | 0.001066 | 0.001271 |
| common_type_sfinae_test.test | RUN | 0.081584 | 0.201240 | 0.273453 | 0.001249 | 0.001472 | 0.001457 |
| common_type_sfinae2_test.test | RUN | 0.084477 | 0.208808 | 0.288369 | 0.001175 | 0.001138 | 0.001232 |
| common_type_6_test.test | RUN | 0.086398 | 0.212845 | 0.296479 | 0.001099 | 0.001058 | 0.001208 |
| common_type_5_test.test | RUN | 0.089995 | 0.211257 | 0.274932 | 0.001159 | 0.001177 | 0.001266 |
| common_type_4_test.test | RUN | 0.093724 | 0.233139 | 0.351879 | 0.001153 | 0.001159 | 0.001213 |
| common_type_3_test.test | RUN | 0.083273 | 0.196204 | 0.255816 | 0.001197 | 0.001105 | 0.001269 |
| common_type_2_test.test | RUN | 0.111916 | 0.317771 | 0.551795 | 0.000968 | 0.001320 | 0.001232 |
| alignment_of_test.test | RUN | 0.090913 | 0.253370 | 0.364110 | 0.001060 | 0.001221 | 0.001315 |
| alignment_of_a2_test.test | RUN | 0.089010 | 0.256115 | 0.361770 | 0.001145 | 0.001118 | 0.001335 |
| aligned_storage_test.test | RUN | 0.091422 | 0.250551 | 0.335905 | 0.001167 | 0.001226 | 0.001576 |
| aligned_storage_empy_test.test | RUN | 0.104121 | 0.280510 | 0.430503 | 0.001053 | 0.001348 | 0.001281 |
| aligned_storage_a2_test.test | RUN | 0.090835 | 0.245821 | 0.329662 | 0.001129 | 0.001382 | 0.001349 |
| add_volatile_test.test | RUN | 0.197836 | 0.716387 | 1.521534 | 0.001149 | 0.001278 | 0.001523 |
| add_rvalue_reference_test.test | RUN | 0.227962 | 0.799803 | 1.744443 | 0.001285 | 0.001153 | 0.001382 |
| add_reference_test.test | RUN | 0.217884 | 0.798437 | 1.709454 | 0.001064 | 0.001337 | 0.001415 |
| add_pointer_test.test | RUN | 0.139622 | 0.451968 | 0.904762 | 0.001101 | 0.001194 | 0.001378 |
| add_lvalue_reference_test.test | RUN | 0.220011 | 0.791117 | 1.673526 | 0.001348 | 0.001247 | 0.001235 |
| add_cv_test.test | RUN | 0.208790 | 0.746232 | 1.602247 | 0.001201 | 0.001139 | 0.001492 |
| add_const_test.test | RUN | 0.210697 | 0.733711 | 1.592384 | 0.001127 | 0.001137 | 0.001289 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.080424 | 0.194195 | 0.264881 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.081788 | 0.198139 | 0.273482 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.075533 | 0.182756 | 0.260748 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.080658 | 0.189557 | 0.256573 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.078171 | 0.191992 | 0.254279 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.077610 | 0.192500 | 0.245119 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.076633 | 0.188901 | 0.250844 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.076860 | 0.187747 | 0.251758 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.079673 | 0.181470 | 0.251337 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.077074 | 0.181140 | 0.253165 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.077533 | 0.189622 | 0.251993 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.077438 | 0.190927 | 0.253831 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.078882 | 0.191789 | 0.252909 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.076064 | 0.192888 | 0.253923 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.074888 | 0.187973 | 0.252969 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.076739 | 0.189859 | 0.255144 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.076078 | 0.190509 | 0.251330 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.076041 | 0.189642 | 0.254461 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.075776 | 0.191005 | 0.253070 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.076603 | 0.193430 | 0.252216 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.077087 | 0.192527 | 0.252905 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.076928 | 0.192873 | 0.255046 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.122194 | 0.404146 | 0.696368 | 0.001278 | 0.001422 | 0.001508 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.121145 | 0.411739 | 0.674240 | 0.001182 | 0.001120 | 0.001380 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.122067 | 0.412320 | 0.697916 | 0.000808 | 0.001254 | 0.001286 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.123130 | 0.414206 | 0.676865 | 0.000792 | 0.000835 | 0.000966 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.077281 | 0.316938 | 0.426282 | 0.000819 | 0.000919 | 0.001047 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.997×, 0.998× | 1.003× |
| clang | 1.024× | 1.027×, 1.022× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000766s | 0.000755s | 0.000779s | byte equality observed |
| add_cv_test.test | 10 | 0.000777s | 0.000781s | 0.000819s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000793s | 0.000754s | 0.000758s | byte equality observed |
| add_pointer_test.test | 10 | 0.000778s | 0.000744s | 0.000787s | byte equality observed |
| add_reference_test.test | 10 | 0.000753s | 0.000759s | 0.000777s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000762s | 0.000750s | 0.000757s | byte equality observed |
| add_volatile_test.test | 10 | 0.000761s | 0.000762s | 0.000778s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000816s | 0.000781s | 0.000823s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000784s | 0.000796s | 0.000809s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000820s | 0.000810s | 0.000803s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000757s | 0.000769s | 0.000777s | byte equality observed |
| alignment_of_test.test | 10 | 0.000756s | 0.000752s | 0.000769s | byte equality observed |
| common_type_2_test.test | 10 | 0.000767s | 0.000749s | 0.000768s | byte equality observed |
| common_type_3_test.test | 10 | 0.000760s | 0.000762s | 0.000795s | byte equality observed |
| common_type_4_test.test | 10 | 0.000777s | 0.000769s | 0.000792s | byte equality observed |
| common_type_5_test.test | 10 | 0.000781s | 0.000763s | 0.000781s | byte equality observed |
| common_type_6_test.test | 10 | 0.000763s | 0.000751s | 0.000784s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000776s | 0.000770s | 0.000804s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000765s | 0.000783s | 0.000768s | byte equality observed |
| common_type_test.test | 10 | 0.000770s | 0.000786s | 0.000762s | byte equality observed |
| conditional_test.test | 10 | 0.000746s | 0.000786s | 0.000758s | byte equality observed |
| conjunction_test.test | 10 | 0.000756s | 0.000748s | 0.000748s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000772s | 0.000749s | 0.000769s | byte equality observed |
| copy_cv_test.test | 10 | 0.000770s | 0.000744s | 0.000807s | byte equality observed |
| copy_reference_test.test | 10 | 0.000754s | 0.000755s | 0.000816s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000775s | 0.000764s | 0.000768s | byte equality observed |
| decay_test.test | 10 | 0.000766s | 0.000779s | 0.000769s | byte equality observed |
| detected_or_test.test | 10 | 0.000779s | 0.000788s | 0.000774s | byte equality observed |
| detected_test.test | 10 | 0.000779s | 0.000749s | 0.000763s | byte equality observed |
| disjunction_test.test | 10 | 0.000759s | 0.000757s | 0.000769s | byte equality observed |
| enable_if_test.test | 10 | 0.000776s | 0.000774s | 0.000763s | byte equality observed |
| extent_test.test | 10 | 0.000756s | 0.000761s | 0.000786s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000780s | 0.000763s | 0.000773s | byte equality observed |
| function_traits_test.test | 10 | 0.000774s | 0.000786s | 0.000765s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000784s | 0.000781s | 0.000811s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000766s | 0.000755s | 0.000768s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000785s | 0.000798s | 0.000748s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000789s | 0.000775s | 0.000780s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000782s | 0.000781s | 0.000803s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000775s | 0.000777s | 0.000797s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000766s | 0.000769s | 0.000781s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000772s | 0.000763s | 0.000790s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000769s | 0.000747s | 0.000787s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000783s | 0.000788s | 0.000773s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000772s | 0.000768s | 0.000789s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000782s | 0.000778s | 0.000795s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000774s | 0.000772s | 0.000785s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000757s | 0.000767s | 0.000773s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000792s | 0.000772s | 0.000761s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000765s | 0.000802s | 0.000766s | byte equality observed |
| has_complement_test.test | 10 | 0.000746s | 0.000795s | 0.000763s | byte equality observed |
| has_dereference_test.test | 10 | 0.000771s | 0.000795s | 0.000786s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000779s | 0.000778s | 0.000773s | byte equality observed |
| has_divides_test.test | 10 | 0.000774s | 0.000779s | 0.000779s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000786s | 0.000748s | 0.000789s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000783s | 0.000791s | 0.000774s | byte equality observed |
| has_greater_test.test | 10 | 0.000761s | 0.000782s | 0.000775s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000773s | 0.000787s | 0.000763s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000776s | 0.000776s | 0.000760s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000768s | 0.000773s | 0.000771s | byte equality observed |
| has_less_test.test | 10 | 0.000747s | 0.000754s | 0.000745s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000775s | 0.000762s | 0.000765s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000787s | 0.000735s | 0.000784s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000767s | 0.000763s | 0.000755s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000779s | 0.000782s | 0.000761s | byte equality observed |
| has_minus_test.test | 10 | 0.000786s | 0.000777s | 0.000780s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000774s | 0.000751s | 0.000789s | byte equality observed |
| has_modulus_test.test | 10 | 0.000784s | 0.000758s | 0.000770s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000776s | 0.000772s | 0.000772s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000762s | 0.000751s | 0.000777s | byte equality observed |
| has_negate_test.test | 10 | 0.000766s | 0.000760s | 0.000781s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000783s | 0.000764s | 0.000744s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000790s | 0.000744s | 0.000776s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000778s | 0.000744s | 0.000763s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000760s | 0.000746s | 0.000766s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000757s | 0.000756s | 0.000790s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000775s | 0.000756s | 0.000804s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000752s | 0.000750s | 0.000771s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000776s | 0.000767s | 0.000761s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000770s | 0.000751s | 0.000778s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000766s | 0.000751s | 0.000788s | byte equality observed |
| has_plus_test.test | 10 | 0.000787s | 0.000758s | 0.000784s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000784s | 0.000786s | 0.000761s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000769s | 0.000743s | 0.000763s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000803s | 0.000755s | 0.000783s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000790s | 0.000762s | 0.000779s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000782s | 0.000755s | 0.000762s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000785s | 0.000736s | 0.000766s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000757s | 0.000741s | 0.000759s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000765s | 0.000750s | 0.000771s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000768s | 0.000757s | 0.000783s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000775s | 0.000772s | 0.000780s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000758s | 0.000783s | 0.000762s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000764s | 0.000768s | 0.000782s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000764s | 0.000744s | 0.000780s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000764s | 0.000779s | 0.000773s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000810s | 0.000791s | 0.000784s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000788s | 0.000816s | 0.000820s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000800s | 0.000805s | 0.000837s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000775s | 0.000774s | 0.000808s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000792s | 0.000756s | 0.000783s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000769s | 0.000769s | 0.000786s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000772s | 0.000756s | 0.000765s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000779s | 0.000753s | 0.000795s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000759s | 0.000770s | 0.000798s | byte equality observed |
| integral_constant_test.test | 10 | 0.000366s | 0.000362s | 0.000791s | byte equality observed |
| is_abstract_test.test | 10 | 0.000760s | 0.000774s | 0.000779s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000771s | 0.000744s | 0.000780s | byte equality observed |
| is_array_test.test | 10 | 0.000761s | 0.000761s | 0.000776s | byte equality observed |
| is_assignable_test.test | 10 | 0.000776s | 0.000725s | 0.000743s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000754s | 0.000755s | 0.000764s | byte equality observed |
| is_base_of_test.test | 10 | 0.000769s | 0.000755s | 0.000748s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000782s | 0.000775s | 0.000755s | byte equality observed |
| is_class_test.test | 10 | 0.000767s | 0.000785s | 0.000753s | byte equality observed |
| is_complete_test.test | 10 | 0.000757s | 0.000765s | 0.000769s | byte equality observed |
| is_complex_test.test | 10 | 0.000770s | 0.000770s | 0.000816s | byte equality observed |
| is_compound_test.test | 10 | 0.000781s | 0.000773s | 0.000792s | byte equality observed |
| is_const_test.test | 10 | 0.000785s | 0.000779s | 0.000791s | byte equality observed |
| is_constructible_test.test | 10 | 0.000766s | 0.000764s | 0.000779s | byte equality observed |
| is_convertible_test.test | 10 | 0.000769s | 0.000763s | 0.000763s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000785s | 0.000751s | 0.000757s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000790s | 0.000763s | 0.000781s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000770s | 0.000770s | 0.000769s | byte equality observed |
| is_destructible_test.test | 10 | 0.000771s | 0.000763s | 0.000777s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000777s | 0.000785s | 0.000783s | byte equality observed |
| is_detected_test.test | 10 | 0.000782s | 0.000771s | 0.000784s | byte equality observed |
| is_empty_test.test | 10 | 0.000771s | 0.000768s | 0.000799s | byte equality observed |
| is_enum_test.test | 10 | 0.000772s | 0.000750s | 0.000772s | byte equality observed |
| is_final_test.test | 10 | 0.000779s | 0.000755s | 0.000777s | byte equality observed |
| is_float_test.test | 10 | 0.000787s | 0.000758s | 0.000787s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000767s | 0.000773s | 0.000785s | byte equality observed |
| is_function_test.test | 10 | 0.000772s | 0.000774s | 0.000784s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000753s | 0.000780s | 0.000768s | byte equality observed |
| is_integral_test.test | 10 | 0.000775s | 0.000750s | 0.000789s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000753s | 0.000752s | 0.000772s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000769s | 0.000769s | 0.000770s | byte equality observed |
| is_member_func_test.test | 10 | 0.000762s | 0.000803s | 0.000768s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000759s | 0.000773s | 0.000778s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000770s | 0.000787s | 0.000789s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000775s | 0.000745s | 0.000767s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000782s | 0.000764s | 0.000775s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000778s | 0.000749s | 0.000823s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000788s | 0.000763s | 0.000796s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000757s | 0.000762s | 0.000778s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000779s | 0.000791s | 0.000759s | byte equality observed |
| is_object_test.test | 10 | 0.000770s | 0.000765s | 0.000765s | byte equality observed |
| is_pod_test.test | 10 | 0.000758s | 0.000789s | 0.000762s | byte equality observed |
| is_pointer_test.test | 10 | 0.000762s | 0.000736s | 0.000778s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000782s | 0.000772s | 0.000762s | byte equality observed |
| is_reference_test.test | 10 | 0.000796s | 0.000740s | 0.000785s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000762s | 0.000767s | 0.000769s | byte equality observed |
| is_same_test.test | 10 | 0.000786s | 0.000757s | 0.000772s | byte equality observed |
| is_scalar_test.test | 10 | 0.000788s | 0.000754s | 0.000788s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000759s | 0.000790s | 0.000775s | byte equality observed |
| is_signed_test.test | 10 | 0.000758s | 0.000757s | 0.000790s | byte equality observed |
| is_stateless_test.test | 10 | 0.000754s | 0.000772s | 0.000767s | byte equality observed |
| is_swappable_test.test | 10 | 0.000784s | 0.000758s | 0.000755s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000790s | 0.000772s | 0.000785s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000781s | 0.000763s | 0.000749s | byte equality observed |
| is_union_test.test | 10 | 0.000759s | 0.000798s | 0.000804s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000768s | 0.000784s | 0.000780s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000775s | 0.000770s | 0.000771s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000782s | 0.000757s | 0.000770s | byte equality observed |
| is_void_test.test | 10 | 0.000779s | 0.000752s | 0.000768s | byte equality observed |
| is_volatile_test.test | 10 | 0.000769s | 0.000786s | 0.000794s | byte equality observed |
| make_signed_test.test | 10 | 0.000785s | 0.000758s | 0.000756s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000755s | 0.000741s | 0.000785s | byte equality observed |
| make_void_test.test | 10 | 0.000770s | 0.000751s | 0.000768s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000364s | 0.000352s | 0.000791s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000361s | 0.000353s | 0.000797s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000359s | 0.000358s | 0.000800s | byte equality observed |
| negation_test.test | 10 | 0.000765s | 0.000760s | 0.000797s | byte equality observed |
| promote_basic_test.test | 10 | 0.000360s | 0.000357s | 0.000812s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000365s | 0.000359s | 0.000776s | byte equality observed |
| promote_enum_test.test | 10 | 0.000355s | 0.000354s | 0.000795s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000357s | 0.000355s | 0.000783s | byte equality observed |
| rank_test.test | 10 | 0.000752s | 0.000765s | 0.000790s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000788s | 0.000763s | 0.000787s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000750s | 0.000775s | 0.000773s | byte equality observed |
| remove_const_test.test | 10 | 0.000776s | 0.000750s | 0.000776s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000768s | 0.000751s | 0.000745s | byte equality observed |
| remove_cv_test.test | 10 | 0.000758s | 0.000752s | 0.000742s | byte equality observed |
| remove_extent_test.test | 10 | 0.000778s | 0.000743s | 0.000746s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000783s | 0.000729s | 0.000768s | byte equality observed |
| remove_reference_test.test | 10 | 0.000754s | 0.000770s | 0.000788s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000770s | 0.000772s | 0.000781s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000758s | 0.000763s | 0.000766s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000780s | 0.000789s | 0.000771s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000781s | 0.000776s | 0.000780s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000765s | 0.000764s | 0.000800s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000759s | 0.000752s | 0.000761s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000777s | 0.000769s | 0.000784s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000754s | 0.000757s | 0.000794s | byte equality observed |
| type_identity_test.test | 10 | 0.000778s | 0.000756s | 0.000789s | byte equality observed |
| type_traits_test.test | 10 | 0.000360s | 0.000358s | 0.000778s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000812s | 0.000795s | 0.000818s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
