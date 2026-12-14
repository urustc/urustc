# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.096982 | 0.283408 | 0.381177 | 0.001247 | 0.001289 | 0.000924 |
| type_traits_test.test | RUN | 0.133748 | 0.286790 | 0.380029 | 0.000473 | 0.000487 | 0.001021 |
| type_identity_test.test | RUN | 0.254700 | 0.987029 | 2.014036 | 0.001283 | 0.001395 | 0.001281 |
| tricky_rvalue_test.test | RUN | 0.090497 | 0.226273 | 0.296051 | 0.001148 | 0.001339 | 0.001129 |
| tricky_partial_spec_test.test | RUN | 0.108471 | 0.316254 | 0.491127 | 0.001193 | 0.001328 | 0.001144 |
| tricky_is_enum_test.test | RUN | 0.085928 | 0.208974 | 0.270690 | 0.001256 | 0.001106 | 0.001436 |
| tricky_incomplete_type_test.test | RUN | 0.141971 | 0.319636 | 0.440557 | 0.001095 | 0.001229 | 0.001103 |
| tricky_function_type_test.test | RUN | 0.118467 | 0.343966 | 0.514866 | 0.001219 | 0.001235 | 0.001365 |
| tricky_add_pointer_test.test | RUN | 0.167517 | 0.577896 | 1.151159 | 0.001328 | 0.001252 | 0.001271 |
| tricky_abstract_type_test.test | RUN | 0.089779 | 0.215299 | 0.282678 | 0.001317 | 0.001384 | 0.001135 |
| remove_volatile_test.test | RUN | 0.232854 | 0.837015 | 1.770198 | 0.001432 | 0.001388 | 0.001201 |
| remove_reference_test.test | RUN | 0.237442 | 0.882246 | 1.865556 | 0.001264 | 0.001428 | 0.001276 |
| remove_pointer_test.test | RUN | 0.251014 | 0.923089 | 1.960532 | 0.001224 | 0.001298 | 0.001052 |
| remove_extent_test.test | RUN | 0.241025 | 0.904221 | 1.871896 | 0.001301 | 0.001359 | 0.001269 |
| remove_cv_test.test | RUN | 0.238332 | 0.898572 | 1.885733 | 0.001273 | 0.001470 | 0.001392 |
| remove_cv_ref_test.test | RUN | 0.492831 | 2.223395 | 4.668944 | 0.001257 | 0.001217 | 0.001124 |
| remove_const_test.test | RUN | 0.229388 | 0.830742 | 1.785504 | 0.001596 | 0.001406 | 0.001355 |
| remove_bounds_test.test | RUN | 0.240576 | 0.903856 | 1.889555 | 0.001148 | 0.001329 | 0.001338 |
| remove_all_extents_test.test | RUN | 0.239275 | 0.893834 | 1.975829 | 0.001235 | 0.001296 | 0.001225 |
| rank_test.test | RUN | 0.092186 | 0.224650 | 0.285239 | 0.001438 | 0.001317 | 0.001216 |
| promote_mpl_test.test | RUN | 0.073688 | 0.199067 | 0.211333 | 0.000420 | 0.000581 | 0.001050 |
| promote_enum_test.test | RUN | 0.016890 | 0.047779 | 0.053639 | 0.000390 | 0.000655 | 0.001280 |
| promote_enum_msvc_bug_test.test | RUN | 0.015637 | 0.039747 | 0.045510 | 0.000448 | 0.000465 | 0.001222 |
| promote_basic_test.test | RUN | 0.018775 | 0.055876 | 0.050683 | 0.000535 | 0.000664 | 0.001142 |
| negation_test.test | RUN | 0.084579 | 0.207386 | 0.275746 | 0.001107 | 0.001285 | 0.001290 |
| mpl_interop_test3.test | RUN | 0.069717 | 0.195697 | 0.200647 | 0.000511 | 0.000539 | 0.001193 |
| mpl_interop_test2.test | RUN | 0.024747 | 0.051644 | 0.055150 | 0.000501 | 0.000502 | 0.001389 |
| mpl_interop_test1.test | RUN | 0.014710 | 0.038203 | 0.041749 | 0.000490 | 0.000620 | 0.001135 |
| make_void_test.test | RUN | 0.091164 | 0.221102 | 0.300592 | 0.001297 | 0.001272 | 0.001204 |
| make_unsigned_test.test | RUN | 0.104832 | 0.292461 | 0.408133 | 0.001242 | 0.001184 | 0.001345 |
| make_signed_test.test | RUN | 0.104353 | 0.299136 | 0.413107 | 0.001215 | 0.001190 | 0.001109 |
| is_volatile_test.test | RUN | 0.095968 | 0.246676 | 0.338440 | 0.001187 | 0.001408 | 0.001362 |
| is_void_test.test | RUN | 0.092409 | 0.233721 | 0.307022 | 0.001234 | 0.001253 | 0.001148 |
| is_virtual_base_of_test.test | RUN | 0.105030 | 0.295354 | 0.444074 | 0.001087 | 0.001144 | 0.001218 |
| is_unsigned_test.test | RUN | 0.092617 | 0.240988 | 0.336625 | 0.001238 | 0.000931 | 0.001251 |
| is_unscoped_enum_test.test | RUN | 0.094209 | 0.217519 | 0.264785 | 0.001253 | 0.001157 | 0.001150 |
| is_union_test.test | RUN | 0.099173 | 0.273637 | 0.399573 | 0.001275 | 0.001240 | 0.001188 |
| is_unbounded_array_test.test | RUN | 0.091229 | 0.232552 | 0.309954 | 0.001112 | 0.001216 | 0.001318 |
| is_trivially_copyable_test.test | RUN | 0.144562 | 0.484738 | 0.794899 | 0.001282 | 0.001263 | 0.001160 |
| is_swappable_test.test | RUN | 0.121807 | 0.365122 | 0.583850 | 0.001060 | 0.001398 | 0.001208 |
| is_stateless_test.test | RUN | 0.135385 | 0.418830 | 0.676703 | 0.000906 | 0.001397 | 0.001395 |
| is_signed_test.test | RUN | 0.092762 | 0.238218 | 0.324746 | 0.001320 | 0.001327 | 0.001153 |
| is_scoped_enum_test.test | RUN | 0.090248 | 0.216401 | 0.284384 | 0.001342 | 0.001326 | 0.001202 |
| is_scalar_test.test | RUN | 0.120372 | 0.378497 | 0.589028 | 0.001262 | 0.001181 | 0.001246 |
| is_same_test.test | RUN | 0.090800 | 0.229734 | 0.316783 | 0.001142 | 0.001252 | 0.001206 |
| is_rvalue_reference_test.test | RUN | 0.093697 | 0.257558 | 0.367543 | 0.001024 | 0.001184 | 0.001225 |
| is_reference_test.test | RUN | 0.095092 | 0.258455 | 0.366427 | 0.000863 | 0.001227 | 0.001116 |
| is_polymorphic_test.test | RUN | 0.099156 | 0.270443 | 0.374647 | 0.001238 | 0.001208 | 0.001356 |
| is_pointer_test.test | RUN | 0.096962 | 0.262843 | 0.377956 | 0.001132 | 0.001258 | 0.001364 |
| is_pod_test.test | RUN | 0.121445 | 0.421177 | 0.676805 | 0.001116 | 0.001263 | 0.001240 |
| is_object_test.test | RUN | 0.087637 | 0.219568 | 0.284846 | 0.001142 | 0.001288 | 0.001323 |
| is_nothrow_swappable_test.test | RUN | 0.132661 | 0.388649 | 0.619532 | 0.001274 | 0.001355 | 0.001281 |
| is_nothrow_move_constructible_test.test | RUN | 0.126092 | 0.402167 | 0.625959 | 0.001233 | 0.001191 | 0.001360 |
| is_nothrow_move_assignable_test.test | RUN | 0.124890 | 0.410221 | 0.660388 | 0.001162 | 0.001212 | 0.001072 |
| is_noncopyable_test.test | RUN | 0.089023 | 0.222743 | 0.305038 | 0.001192 | 0.001218 | 0.001075 |
| is_member_pointer_test.test | RUN | 0.093378 | 0.225037 | 0.301195 | 0.001205 | 0.001289 | 0.001347 |
| is_member_obj_test.test | RUN | 0.092353 | 0.223510 | 0.320600 | 0.001215 | 0.001044 | 0.001093 |
| is_member_func_test.test | RUN | 0.092830 | 0.242198 | 0.344515 | 0.001022 | 0.001196 | 0.001103 |
| is_lvalue_reference_test.test | RUN | 0.092307 | 0.253543 | 0.361036 | 0.001189 | 0.001296 | 0.001073 |
| is_list_constructible_test.test | RUN | 0.113117 | 0.296368 | 0.399151 | 0.001304 | 0.001214 | 0.001336 |
| is_integral_test.test | RUN | 0.110826 | 0.341563 | 0.562989 | 0.001214 | 0.001222 | 0.001093 |
| is_fundamental_test.test | RUN | 0.112632 | 0.357681 | 0.588823 | 0.001065 | 0.001127 | 0.001160 |
| is_function_test.test | RUN | 0.094002 | 0.238346 | 0.337920 | 0.001290 | 0.001326 | 0.001091 |
| is_floating_point_test.test | RUN | 0.099267 | 0.254539 | 0.389497 | 0.001345 | 0.001189 | 0.001295 |
| is_float_test.test | RUN | 0.094827 | 0.255102 | 0.378961 | 0.001322 | 0.001181 | 0.001170 |
| is_final_test.test | RUN | 0.096141 | 0.256827 | 0.386734 | 0.001495 | 0.000922 | 0.001347 |
| is_enum_test.test | RUN | 0.087022 | 0.219209 | 0.301017 | 0.000947 | 0.001191 | 0.001240 |
| is_empty_test.test | RUN | 0.100260 | 0.241142 | 0.337702 | 0.001255 | 0.001130 | 0.001170 |
| is_detected_test.test | RUN | 0.087444 | 0.206644 | 0.280488 | 0.001312 | 0.001122 | 0.001357 |
| is_detected_exact_test.test | RUN | 0.086339 | 0.206790 | 0.279997 | 0.001309 | 0.001152 | 0.001326 |
| is_destructible_test.test | RUN | 0.121809 | 0.390336 | 0.653762 | 0.001209 | 0.001226 | 0.001471 |
| is_default_constr_test.test | RUN | 0.125245 | 0.412458 | 0.674565 | 0.001247 | 0.001246 | 0.001173 |
| is_copy_constructible_test.test | RUN | 0.129562 | 0.431879 | 0.721168 | 0.001042 | 0.001220 | 0.001413 |
| is_copy_assignable_test.test | RUN | 0.128832 | 0.419714 | 0.709249 | 0.001055 | 0.001259 | 0.001177 |
| is_convertible_test.test | RUN | 0.125111 | 0.376934 | 0.570362 | 0.001117 | 0.001288 | 0.001482 |
| is_constructible_test.test | RUN | 0.103956 | 0.274926 | 0.407181 | 0.001144 | 0.001270 | 0.001243 |
| is_const_test.test | RUN | 0.092203 | 0.241358 | 0.336499 | 0.001404 | 0.001295 | 0.001137 |
| is_compound_test.test | RUN | 0.087189 | 0.214063 | 0.269415 | 0.001083 | 0.001137 | 0.001351 |
| is_complex_test.test | RUN | 0.117710 | 0.279594 | 0.384631 | 0.001254 | 0.001346 | 0.001455 |
| is_complete_test.test | RUN | 0.101696 | 0.284079 | 0.438312 | 0.001264 | 0.000961 | 0.001336 |
| is_class_test.test | RUN | 0.096654 | 0.251342 | 0.368762 | 0.001323 | 0.001065 | 0.001293 |
| is_bounded_array_test.test | RUN | 0.090561 | 0.225311 | 0.306005 | 0.001272 | 0.001271 | 0.001164 |
| is_base_of_test.test | RUN | 0.096298 | 0.247819 | 0.342782 | 0.001314 | 0.001320 | 0.001264 |
| is_base_and_derived_test.test | RUN | 0.095742 | 0.244904 | 0.352893 | 0.001270 | 0.001182 | 0.001333 |
| is_assignable_test.test | RUN | 0.114621 | 0.349246 | 0.532919 | 0.001161 | 0.001118 | 0.001176 |
| is_array_test.test | RUN | 0.092517 | 0.242327 | 0.333252 | 0.001231 | 0.001156 | 0.001134 |
| is_arithmetic_test.test | RUN | 0.114510 | 0.347614 | 0.541513 | 0.001123 | 0.001192 | 0.001300 |
| is_abstract_test.test | RUN | 0.207297 | 0.936462 | 1.999373 | 0.001422 | 0.001232 | 0.001346 |
| integral_constant_test.test | RUN | 0.012937 | 0.036894 | 0.043962 | 0.000562 | 0.000470 | 0.001312 |
| has_virtual_destructor_test.test | RUN | 0.099691 | 0.271605 | 0.425856 | 0.001184 | 0.001268 | 0.001393 |
| has_unary_plus_test.test | RUN | 0.190387 | 0.988300 | 1.486151 | 0.001268 | 0.001342 | 0.001394 |
| has_unary_minus_test.test | RUN | 0.193086 | 0.965708 | 1.473884 | 0.001182 | 0.001307 | 0.001194 |
| has_trivial_move_constructor_test.test | RUN | 0.129323 | 0.423491 | 0.688028 | 0.001416 | 0.001188 | 0.001397 |
| has_trivial_move_assign_test.test | RUN | 0.131210 | 0.394276 | 0.661546 | 0.001248 | 0.001196 | 0.001309 |
| has_trivial_destructor_test.test | RUN | 0.128631 | 0.414771 | 0.701418 | 0.001293 | 0.001236 | 0.001442 |
| has_trivial_copy_test.test | RUN | 0.131844 | 0.448997 | 0.710891 | 0.001245 | 0.001312 | 0.001345 |
| has_trivial_constr_test.test | RUN | 0.133832 | 0.444156 | 0.710332 | 0.001381 | 0.001241 | 0.001208 |
| has_trivial_assign_test.test | RUN | 0.130591 | 0.439657 | 0.686824 | 0.001140 | 0.001320 | 0.001437 |
| has_right_shift_test.test | RUN | 0.202036 | 0.795223 | 1.623029 | 0.001452 | 0.001302 | 0.001387 |
| has_right_shift_assign_test.test | RUN | 0.191215 | 0.751868 | 1.491986 | 0.001185 | 0.001272 | 0.001225 |
| has_prefix_classes3_test.test | RUN | 0.139855 | 0.447945 | 0.722444 | 0.001316 | 0.001113 | 0.001269 |
| has_prefix_classes2_test.test | RUN | 0.139557 | 0.441285 | 0.711689 | 0.001129 | 0.001123 | 0.001256 |
| has_prefix_classes1_test.test | RUN | 0.140651 | 0.444090 | 0.727597 | 0.001672 | 0.001237 | 0.001346 |
| has_prefix_classes0_test.test | RUN | 0.140074 | 0.445347 | 0.720917 | 0.001186 | 0.001219 | 0.001320 |
| has_pre_increment_test.test | RUN | 0.189162 | 0.979563 | 1.503103 | 0.001322 | 0.001121 | 0.001253 |
| has_pre_decrement_test.test | RUN | 0.187866 | 0.954576 | 1.485380 | 0.001141 | 0.001166 | 0.001210 |
| has_postfix_classes3_test.test | RUN | 0.141432 | 0.448112 | 0.733345 | 0.001371 | 0.001091 | 0.001338 |
| has_postfix_classes2_test.test | RUN | 0.139552 | 0.439300 | 0.720712 | 0.001186 | 0.001296 | 0.001225 |
| has_postfix_classes1_test.test | RUN | 0.138824 | 0.447347 | 0.739117 | 0.001258 | 0.001203 | 0.001232 |
| has_postfix_classes0_test.test | RUN | 0.139371 | 0.447024 | 0.730466 | 0.001166 | 0.001158 | 0.001363 |
| has_post_increment_test.test | RUN | 0.189112 | 1.026519 | 1.530431 | 0.001369 | 0.001224 | 0.001221 |
| has_post_decrement_test.test | RUN | 0.191194 | 1.023972 | 1.521535 | 0.001216 | 0.001131 | 0.000897 |
| has_plus_test.test | RUN | 0.192415 | 0.761276 | 1.494581 | 0.001189 | 0.001224 | 0.001293 |
| has_plus_assign_test.test | RUN | 0.198486 | 0.760614 | 1.480810 | 0.001236 | 0.001136 | 0.001279 |
| has_operator_new_test.test | RUN | 0.129776 | 0.402669 | 0.677781 | 0.001438 | 0.001384 | 0.001482 |
| has_nothrow_destructor_test.test | RUN | 0.131532 | 0.434677 | 0.733499 | 0.001346 | 0.001243 | 0.001156 |
| has_nothrow_copy_test.test | RUN | 0.129229 | 0.419287 | 0.685722 | 0.001197 | 0.001192 | 0.001392 |
| has_nothrow_constr_test.test | RUN | 0.124386 | 0.405087 | 0.653594 | 0.001209 | 0.001073 | 0.001260 |
| has_nothrow_assign_test.test | RUN | 0.128779 | 0.407042 | 0.688598 | 0.001229 | 0.001268 | 0.001314 |
| has_not_equal_to_test.test | RUN | 0.194016 | 0.957691 | 1.487319 | 0.001310 | 0.001313 | 0.001262 |
| has_negate_test.test | RUN | 0.189148 | 0.724509 | 1.458654 | 0.001274 | 0.001100 | 0.001265 |
| has_multiplies_test.test | RUN | 0.187749 | 0.746913 | 1.482367 | 0.001195 | 0.001158 | 0.001246 |
| has_multiplies_assign_test.test | RUN | 0.193217 | 0.746337 | 1.453188 | 0.001219 | 0.001267 | 0.001362 |
| has_modulus_test.test | RUN | 0.191160 | 0.759408 | 1.459902 | 0.001262 | 0.001183 | 0.001344 |
| has_modulus_assign_test.test | RUN | 0.193275 | 0.768287 | 1.420483 | 0.001134 | 0.001302 | 0.001336 |
| has_minus_test.test | RUN | 0.197751 | 0.767500 | 1.522355 | 0.001186 | 0.001033 | 0.001144 |
| has_minus_assign_test.test | RUN | 0.201228 | 0.762526 | 1.535005 | 0.001243 | 0.001217 | 0.001237 |
| has_logical_or_test.test | RUN | 0.191542 | 0.766875 | 1.471559 | 0.001356 | 0.001269 | 0.001321 |
| has_logical_not_test.test | RUN | 0.188226 | 0.742029 | 1.414581 | 0.001134 | 0.001402 | 0.001162 |
| has_logical_and_test.test | RUN | 0.190983 | 0.757449 | 1.497628 | 0.001198 | 0.001168 | 0.001265 |
| has_less_test.test | RUN | 0.191863 | 0.947008 | 1.501859 | 0.001268 | 0.001343 | 0.001296 |
| has_less_equal_test.test | RUN | 0.194923 | 0.961398 | 1.490336 | 0.001433 | 0.001200 | 0.001349 |
| has_left_shift_test.test | RUN | 0.210187 | 0.953652 | 1.823068 | 0.001184 | 0.001374 | 0.001211 |
| has_left_shift_assign_test.test | RUN | 0.188940 | 0.749709 | 1.479756 | 0.001164 | 0.001311 | 0.001401 |
| has_greater_test.test | RUN | 0.194008 | 0.937449 | 1.499115 | 0.001250 | 0.001212 | 0.001320 |
| has_greater_equal_test.test | RUN | 0.192117 | 0.981605 | 1.463521 | 0.001031 | 0.001161 | 0.001246 |
| has_equal_to_test.test | RUN | 0.192285 | 0.980320 | 1.442433 | 0.001296 | 0.001411 | 0.001249 |
| has_divides_test.test | RUN | 0.191363 | 0.736740 | 1.487843 | 0.001206 | 0.001269 | 0.001261 |
| has_divides_assign_test.test | RUN | 0.192850 | 0.753545 | 1.475537 | 0.001259 | 0.001304 | 0.001280 |
| has_dereference_test.test | RUN | 0.188576 | 0.731633 | 1.383841 | 0.001403 | 0.001315 | 0.001207 |
| has_complement_test.test | RUN | 0.188489 | 0.966799 | 1.413670 | 0.001279 | 0.001153 | 0.001254 |
| has_bit_xor_test.test | RUN | 0.193409 | 0.742113 | 1.472789 | 0.001167 | 0.001265 | 0.001341 |
| has_bit_xor_assign_test.test | RUN | 0.193409 | 0.752207 | 1.475210 | 0.001154 | 0.001262 | 0.001386 |
| has_bit_or_test.test | RUN | 0.194346 | 0.747919 | 1.433803 | 0.001444 | 0.001331 | 0.001195 |
| has_bit_or_assign_test.test | RUN | 0.191093 | 0.743857 | 1.416986 | 0.001180 | 0.001143 | 0.001244 |
| has_bit_and_test.test | RUN | 0.187838 | 0.744462 | 1.472225 | 0.001189 | 0.001048 | 0.001408 |
| has_bit_and_assign_test.test | RUN | 0.192699 | 0.755300 | 1.482254 | 0.001200 | 0.001261 | 0.001258 |
| has_binary_classes9_test.test | RUN | 0.208438 | 0.888565 | 1.639476 | 0.001430 | 0.001290 | 0.001208 |
| has_binary_classes8_test.test | RUN | 0.207707 | 0.875419 | 1.632289 | 0.001293 | 0.001177 | 0.001273 |
| has_binary_classes7_test.test | RUN | 0.206295 | 0.872267 | 1.677440 | 0.001288 | 0.001173 | 0.001281 |
| has_binary_classes6_test.test | RUN | 0.204107 | 0.846726 | 1.682116 | 0.001342 | 0.001211 | 0.001108 |
| has_binary_classes5_test.test | RUN | 0.207040 | 0.873739 | 1.666768 | 0.001460 | 0.001314 | 0.001079 |
| has_binary_classes4_test.test | RUN | 0.207337 | 0.888339 | 1.613939 | 0.001226 | 0.001257 | 0.001137 |
| has_binary_classes3_test.test | RUN | 0.209617 | 0.897158 | 1.692833 | 0.001283 | 0.001075 | 0.001345 |
| has_binary_classes2_test.test | RUN | 0.210588 | 0.913595 | 1.680950 | 0.001228 | 0.001359 | 0.001064 |
| has_binary_classes1_test.test | RUN | 0.208514 | 0.886948 | 1.627961 | 0.001283 | 0.001163 | 0.001136 |
| has_binary_classes0_test.test | RUN | 0.210428 | 0.898291 | 1.597629 | 0.001240 | 0.001300 | 0.001047 |
| function_traits_test.test | RUN | 0.093763 | 0.245033 | 0.338251 | 0.001312 | 0.001218 | 0.001225 |
| floating_point_promotion_test.test | RUN | 0.092552 | 0.238300 | 0.308509 | 0.001352 | 0.001262 | 0.001062 |
| extent_test.test | RUN | 0.095624 | 0.238245 | 0.336081 | 0.001214 | 0.001118 | 0.001191 |
| enable_if_test.test | RUN | 0.087757 | 0.200563 | 0.259826 | 0.001296 | 0.001234 | 0.001011 |
| disjunction_test.test | RUN | 0.093540 | 0.206966 | 0.268566 | 0.001224 | 0.001127 | 0.001214 |
| detected_test.test | RUN | 0.087532 | 0.199732 | 0.264474 | 0.001542 | 0.001181 | 0.001239 |
| detected_or_test.test | RUN | 0.091531 | 0.211633 | 0.280794 | 0.001333 | 0.001237 | 0.001037 |
| decay_test.test | RUN | 0.234758 | 0.815578 | 1.580502 | 0.001161 | 0.001255 | 0.001022 |
| cxx14_aliases_test.test | RUN | 0.141940 | 0.305846 | 0.441533 | 0.001326 | 0.001302 | 0.001070 |
| copy_reference_test.test | RUN | 0.088433 | 0.210977 | 0.278126 | 0.001226 | 0.001238 | 0.000915 |
| copy_cv_test.test | RUN | 0.093155 | 0.219150 | 0.303036 | 0.001383 | 0.001288 | 0.001087 |
| copy_cv_ref_test.test | RUN | 0.130499 | 0.363463 | 0.664886 | 0.001428 | 0.001209 | 0.001094 |
| conjunction_test.test | RUN | 0.090136 | 0.207112 | 0.282243 | 0.001210 | 0.001121 | 0.001338 |
| conditional_test.test | RUN | 0.087541 | 0.204153 | 0.270004 | 0.001136 | 0.001169 | 0.001192 |
| common_type_test.test | RUN | 0.121482 | 0.322435 | 0.543822 | 0.001480 | 0.001198 | 0.001222 |
| common_type_sfinae_test.test | RUN | 0.089078 | 0.197204 | 0.265968 | 0.001313 | 0.001128 | 0.001000 |
| common_type_sfinae2_test.test | RUN | 0.091477 | 0.213696 | 0.281235 | 0.001168 | 0.001269 | 0.001272 |
| common_type_6_test.test | RUN | 0.092785 | 0.216081 | 0.296967 | 0.001269 | 0.001109 | 0.001293 |
| common_type_5_test.test | RUN | 0.094785 | 0.211683 | 0.287361 | 0.001379 | 0.001276 | 0.001204 |
| common_type_4_test.test | RUN | 0.099321 | 0.230306 | 0.343423 | 0.001191 | 0.001059 | 0.001451 |
| common_type_3_test.test | RUN | 0.085098 | 0.195142 | 0.260278 | 0.001252 | 0.001218 | 0.001145 |
| common_type_2_test.test | RUN | 0.119482 | 0.310662 | 0.522380 | 0.001428 | 0.001156 | 0.001209 |
| alignment_of_test.test | RUN | 0.097569 | 0.255806 | 0.353899 | 0.001244 | 0.001186 | 0.001246 |
| alignment_of_a2_test.test | RUN | 0.096533 | 0.253166 | 0.352084 | 0.001310 | 0.001122 | 0.001114 |
| aligned_storage_test.test | RUN | 0.098492 | 0.252164 | 0.323315 | 0.001264 | 0.001204 | 0.001138 |
| aligned_storage_empy_test.test | RUN | 0.112090 | 0.276978 | 0.423414 | 0.001319 | 0.001154 | 0.001231 |
| aligned_storage_a2_test.test | RUN | 0.096846 | 0.251030 | 0.320558 | 0.001453 | 0.001344 | 0.001224 |
| add_volatile_test.test | RUN | 0.209434 | 0.703602 | 1.480852 | 0.001185 | 0.001439 | 0.001271 |
| add_rvalue_reference_test.test | RUN | 0.237223 | 0.799376 | 1.736749 | 0.001388 | 0.001296 | 0.001259 |
| add_reference_test.test | RUN | 0.227440 | 0.787859 | 1.682284 | 0.001105 | 0.001237 | 0.001281 |
| add_pointer_test.test | RUN | 0.147360 | 0.450020 | 0.887173 | 0.001271 | 0.001352 | 0.001250 |
| add_lvalue_reference_test.test | RUN | 0.228550 | 0.795950 | 1.690034 | 0.001257 | 0.001217 | 0.001267 |
| add_cv_test.test | RUN | 0.215690 | 0.732879 | 1.587759 | 0.001340 | 0.001198 | 0.001089 |
| add_const_test.test | RUN | 0.213986 | 0.735082 | 1.557958 | 0.001162 | 0.001069 | 0.001129 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.082031 | 0.196541 | 0.255839 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.088566 | 0.197094 | 0.267807 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.084007 | 0.188339 | 0.251563 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.084465 | 0.186721 | 0.252613 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.084099 | 0.192645 | 0.253832 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.082482 | 0.190692 | 0.248576 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.085195 | 0.192483 | 0.250424 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.083471 | 0.188909 | 0.250119 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.083222 | 0.190117 | 0.251625 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.083446 | 0.189608 | 0.251772 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.084148 | 0.189409 | 0.247635 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.084643 | 0.190615 | 0.247410 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.084166 | 0.192285 | 0.251643 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.084016 | 0.189244 | 0.251278 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.083780 | 0.187897 | 0.244017 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.083457 | 0.187160 | 0.246731 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.082513 | 0.190785 | 0.250594 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.083748 | 0.191146 | 0.251598 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.084174 | 0.188251 | 0.243932 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.082654 | 0.189955 | 0.253185 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.083432 | 0.188311 | 0.248384 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.083434 | 0.189819 | 0.248522 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.130411 | 0.407480 | 0.689757 | 0.001102 | 0.001243 | 0.001155 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.123346 | 0.409708 | 0.681340 | 0.001168 | 0.001340 | 0.001249 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.128666 | 0.409651 | 0.680711 | 0.000871 | 0.001226 | 0.000782 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.130700 | 0.405528 | 0.664449 | 0.000937 | 0.000861 | 0.001015 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.082527 | 0.312854 | 0.408549 | 0.000940 | 0.000942 | 0.000833 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.001×, 0.998× | 0.996× |
| clang | 1.028× | 1.030×, 1.026× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000785s | 0.000763s | 0.000779s | byte equality observed |
| add_cv_test.test | 10 | 0.000778s | 0.000767s | 0.000784s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000770s | 0.000788s | 0.000796s | byte equality observed |
| add_pointer_test.test | 10 | 0.000773s | 0.000800s | 0.000791s | byte equality observed |
| add_reference_test.test | 10 | 0.000792s | 0.000791s | 0.000781s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000795s | 0.000770s | 0.000794s | byte equality observed |
| add_volatile_test.test | 10 | 0.000787s | 0.000785s | 0.000768s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000803s | 0.000838s | 0.000813s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000779s | 0.000779s | 0.000755s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000825s | 0.000831s | 0.000811s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000775s | 0.000781s | 0.000774s | byte equality observed |
| alignment_of_test.test | 10 | 0.000778s | 0.000746s | 0.000759s | byte equality observed |
| common_type_2_test.test | 10 | 0.000761s | 0.000744s | 0.000768s | byte equality observed |
| common_type_3_test.test | 10 | 0.000748s | 0.000773s | 0.000766s | byte equality observed |
| common_type_4_test.test | 10 | 0.000767s | 0.000780s | 0.000780s | byte equality observed |
| common_type_5_test.test | 10 | 0.000780s | 0.000778s | 0.000779s | byte equality observed |
| common_type_6_test.test | 10 | 0.000763s | 0.000772s | 0.000780s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000791s | 0.000784s | 0.000760s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000775s | 0.000783s | 0.000770s | byte equality observed |
| common_type_test.test | 10 | 0.000772s | 0.000790s | 0.000783s | byte equality observed |
| conditional_test.test | 10 | 0.000779s | 0.000795s | 0.000769s | byte equality observed |
| conjunction_test.test | 10 | 0.000766s | 0.000768s | 0.000753s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000767s | 0.000789s | 0.000770s | byte equality observed |
| copy_cv_test.test | 10 | 0.000767s | 0.000757s | 0.000759s | byte equality observed |
| copy_reference_test.test | 10 | 0.000783s | 0.000744s | 0.000745s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000776s | 0.000772s | 0.000775s | byte equality observed |
| decay_test.test | 10 | 0.000772s | 0.000763s | 0.000775s | byte equality observed |
| detected_or_test.test | 10 | 0.000763s | 0.000776s | 0.000759s | byte equality observed |
| detected_test.test | 10 | 0.000782s | 0.000748s | 0.000763s | byte equality observed |
| disjunction_test.test | 10 | 0.000747s | 0.000752s | 0.000782s | byte equality observed |
| enable_if_test.test | 10 | 0.000772s | 0.000761s | 0.000806s | byte equality observed |
| extent_test.test | 10 | 0.000772s | 0.000760s | 0.000763s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000786s | 0.000746s | 0.000760s | byte equality observed |
| function_traits_test.test | 10 | 0.000756s | 0.000792s | 0.000800s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000757s | 0.000771s | 0.000768s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000770s | 0.000761s | 0.000791s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000775s | 0.000749s | 0.000793s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000765s | 0.000747s | 0.000776s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000775s | 0.000748s | 0.000766s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000771s | 0.000788s | 0.000799s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000769s | 0.000800s | 0.000773s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000779s | 0.000787s | 0.000752s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000742s | 0.000780s | 0.000788s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000764s | 0.000776s | 0.000744s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000777s | 0.000775s | 0.000779s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000769s | 0.000769s | 0.000787s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000766s | 0.000777s | 0.000803s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000765s | 0.000760s | 0.000765s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000781s | 0.000748s | 0.000765s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000751s | 0.000774s | 0.000747s | byte equality observed |
| has_complement_test.test | 10 | 0.000773s | 0.000752s | 0.000773s | byte equality observed |
| has_dereference_test.test | 10 | 0.000763s | 0.000759s | 0.000745s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000773s | 0.000736s | 0.000761s | byte equality observed |
| has_divides_test.test | 10 | 0.000775s | 0.000775s | 0.000765s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000761s | 0.000781s | 0.000761s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000749s | 0.000781s | 0.000759s | byte equality observed |
| has_greater_test.test | 10 | 0.000760s | 0.000765s | 0.000773s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000772s | 0.000797s | 0.000765s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000780s | 0.000781s | 0.000742s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000779s | 0.000758s | 0.000771s | byte equality observed |
| has_less_test.test | 10 | 0.000767s | 0.000775s | 0.000791s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000761s | 0.000765s | 0.000798s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000776s | 0.000771s | 0.000802s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000770s | 0.000764s | 0.000778s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000772s | 0.000765s | 0.000804s | byte equality observed |
| has_minus_test.test | 10 | 0.000780s | 0.000785s | 0.000807s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000756s | 0.000797s | 0.000764s | byte equality observed |
| has_modulus_test.test | 10 | 0.000781s | 0.000770s | 0.000768s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000779s | 0.000783s | 0.000742s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000785s | 0.000739s | 0.000773s | byte equality observed |
| has_negate_test.test | 10 | 0.000761s | 0.000742s | 0.000766s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000758s | 0.000779s | 0.000783s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000754s | 0.000800s | 0.000759s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000754s | 0.000772s | 0.000771s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000756s | 0.000780s | 0.000771s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000769s | 0.000784s | 0.000780s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000764s | 0.000782s | 0.000765s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000783s | 0.000789s | 0.000748s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000765s | 0.000798s | 0.000761s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000773s | 0.000781s | 0.000733s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000762s | 0.000789s | 0.000786s | byte equality observed |
| has_plus_test.test | 10 | 0.000770s | 0.000770s | 0.000811s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000799s | 0.000791s | 0.000780s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000787s | 0.000765s | 0.000785s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000787s | 0.000793s | 0.000754s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000751s | 0.000740s | 0.000786s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000788s | 0.000773s | 0.000786s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000777s | 0.000760s | 0.000786s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000764s | 0.000766s | 0.000777s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000759s | 0.000781s | 0.000752s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000785s | 0.000754s | 0.000787s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000764s | 0.000809s | 0.000751s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000798s | 0.000798s | 0.000771s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000790s | 0.000774s | 0.000784s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000770s | 0.000763s | 0.000791s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000764s | 0.000802s | 0.000774s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000799s | 0.000802s | 0.000818s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000800s | 0.000767s | 0.000836s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000815s | 0.000789s | 0.000833s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000762s | 0.000749s | 0.000764s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000767s | 0.000755s | 0.000785s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000755s | 0.000754s | 0.000778s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000757s | 0.000760s | 0.000781s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000757s | 0.000765s | 0.000776s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000775s | 0.000768s | 0.000791s | byte equality observed |
| integral_constant_test.test | 10 | 0.000365s | 0.000373s | 0.000784s | byte equality observed |
| is_abstract_test.test | 10 | 0.000767s | 0.000759s | 0.000788s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000770s | 0.000770s | 0.000778s | byte equality observed |
| is_array_test.test | 10 | 0.000773s | 0.000782s | 0.000755s | byte equality observed |
| is_assignable_test.test | 10 | 0.000770s | 0.000778s | 0.000770s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000780s | 0.000787s | 0.000758s | byte equality observed |
| is_base_of_test.test | 10 | 0.000769s | 0.000765s | 0.000776s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000776s | 0.000772s | 0.000776s | byte equality observed |
| is_class_test.test | 10 | 0.000779s | 0.000775s | 0.000780s | byte equality observed |
| is_complete_test.test | 10 | 0.000768s | 0.000755s | 0.000763s | byte equality observed |
| is_complex_test.test | 10 | 0.000771s | 0.000751s | 0.000770s | byte equality observed |
| is_compound_test.test | 10 | 0.000759s | 0.000772s | 0.000777s | byte equality observed |
| is_const_test.test | 10 | 0.000777s | 0.000801s | 0.000784s | byte equality observed |
| is_constructible_test.test | 10 | 0.000782s | 0.000788s | 0.000791s | byte equality observed |
| is_convertible_test.test | 10 | 0.000775s | 0.000785s | 0.000795s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000779s | 0.000790s | 0.000789s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000766s | 0.000768s | 0.000791s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000767s | 0.000767s | 0.000779s | byte equality observed |
| is_destructible_test.test | 10 | 0.000776s | 0.000767s | 0.000775s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000751s | 0.000758s | 0.000773s | byte equality observed |
| is_detected_test.test | 10 | 0.000778s | 0.000776s | 0.000739s | byte equality observed |
| is_empty_test.test | 10 | 0.000771s | 0.000767s | 0.000770s | byte equality observed |
| is_enum_test.test | 10 | 0.000785s | 0.000764s | 0.000777s | byte equality observed |
| is_final_test.test | 10 | 0.000779s | 0.000758s | 0.000773s | byte equality observed |
| is_float_test.test | 10 | 0.000777s | 0.000791s | 0.000793s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000772s | 0.000788s | 0.000784s | byte equality observed |
| is_function_test.test | 10 | 0.000778s | 0.000771s | 0.000777s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000779s | 0.000768s | 0.000768s | byte equality observed |
| is_integral_test.test | 10 | 0.000784s | 0.000768s | 0.000773s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000779s | 0.000773s | 0.000787s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000790s | 0.000741s | 0.000786s | byte equality observed |
| is_member_func_test.test | 10 | 0.000764s | 0.000795s | 0.000806s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000780s | 0.000806s | 0.000768s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000780s | 0.000773s | 0.000780s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000781s | 0.000750s | 0.000779s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000770s | 0.000756s | 0.000799s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000770s | 0.000783s | 0.000768s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000767s | 0.000776s | 0.000776s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000761s | 0.000760s | 0.000782s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000765s | 0.000765s | 0.000789s | byte equality observed |
| is_object_test.test | 10 | 0.000768s | 0.000778s | 0.000799s | byte equality observed |
| is_pod_test.test | 10 | 0.000784s | 0.000756s | 0.000776s | byte equality observed |
| is_pointer_test.test | 10 | 0.000786s | 0.000783s | 0.000799s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000744s | 0.000759s | 0.000782s | byte equality observed |
| is_reference_test.test | 10 | 0.000774s | 0.000750s | 0.000754s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000764s | 0.000772s | 0.000766s | byte equality observed |
| is_same_test.test | 10 | 0.000753s | 0.000769s | 0.000779s | byte equality observed |
| is_scalar_test.test | 10 | 0.000774s | 0.000790s | 0.000749s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000758s | 0.000764s | 0.000747s | byte equality observed |
| is_signed_test.test | 10 | 0.000764s | 0.000773s | 0.000783s | byte equality observed |
| is_stateless_test.test | 10 | 0.000767s | 0.000785s | 0.000792s | byte equality observed |
| is_swappable_test.test | 10 | 0.000757s | 0.000777s | 0.000783s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000776s | 0.000800s | 0.000803s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000786s | 0.000780s | 0.000794s | byte equality observed |
| is_union_test.test | 10 | 0.000771s | 0.000747s | 0.000780s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000775s | 0.000758s | 0.000786s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000771s | 0.000773s | 0.000769s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000780s | 0.000789s | 0.000786s | byte equality observed |
| is_void_test.test | 10 | 0.000740s | 0.000795s | 0.000768s | byte equality observed |
| is_volatile_test.test | 10 | 0.000770s | 0.000787s | 0.000778s | byte equality observed |
| make_signed_test.test | 10 | 0.000770s | 0.000742s | 0.000776s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000772s | 0.000751s | 0.000774s | byte equality observed |
| make_void_test.test | 10 | 0.000758s | 0.000757s | 0.000790s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000366s | 0.000368s | 0.000771s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000361s | 0.000354s | 0.000756s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000356s | 0.000364s | 0.000757s | byte equality observed |
| negation_test.test | 10 | 0.000779s | 0.000772s | 0.000763s | byte equality observed |
| promote_basic_test.test | 10 | 0.000353s | 0.000357s | 0.000757s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000367s | 0.000368s | 0.000781s | byte equality observed |
| promote_enum_test.test | 10 | 0.000355s | 0.000365s | 0.000798s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000357s | 0.000358s | 0.000799s | byte equality observed |
| rank_test.test | 10 | 0.000773s | 0.000757s | 0.000793s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000792s | 0.000775s | 0.000764s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000772s | 0.000763s | 0.000769s | byte equality observed |
| remove_const_test.test | 10 | 0.000791s | 0.000758s | 0.000769s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000770s | 0.000758s | 0.000788s | byte equality observed |
| remove_cv_test.test | 10 | 0.000766s | 0.000771s | 0.000797s | byte equality observed |
| remove_extent_test.test | 10 | 0.000768s | 0.000771s | 0.000783s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000773s | 0.000750s | 0.000778s | byte equality observed |
| remove_reference_test.test | 10 | 0.000765s | 0.000774s | 0.000753s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000775s | 0.000766s | 0.000772s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000784s | 0.000760s | 0.000767s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000789s | 0.000762s | 0.000761s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000772s | 0.000757s | 0.000786s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000760s | 0.000739s | 0.000745s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000769s | 0.000767s | 0.000737s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000769s | 0.000769s | 0.000762s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000802s | 0.000774s | 0.000774s | byte equality observed |
| type_identity_test.test | 10 | 0.000786s | 0.000784s | 0.000770s | byte equality observed |
| type_traits_test.test | 10 | 0.000362s | 0.000374s | 0.000755s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000818s | 0.000825s | 0.000811s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
