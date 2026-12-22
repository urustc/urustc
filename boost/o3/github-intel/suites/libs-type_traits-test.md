# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.103518 | 0.276522 | 0.384934 | 0.001464 | 0.001244 | 0.001153 |
| type_traits_test.test | RUN | 0.132855 | 0.284911 | 0.369696 | 0.000435 | 0.000407 | 0.001143 |
| type_identity_test.test | RUN | 0.288983 | 0.950763 | 1.967052 | 0.001288 | 0.001359 | 0.001298 |
| tricky_rvalue_test.test | RUN | 0.090651 | 0.222806 | 0.298578 | 0.001174 | 0.001307 | 0.000878 |
| tricky_partial_spec_test.test | RUN | 0.113019 | 0.312584 | 0.477529 | 0.001155 | 0.001312 | 0.001288 |
| tricky_is_enum_test.test | RUN | 0.087289 | 0.207458 | 0.277701 | 0.001388 | 0.001309 | 0.001149 |
| tricky_incomplete_type_test.test | RUN | 0.141497 | 0.317010 | 0.442114 | 0.001142 | 0.001142 | 0.000846 |
| tricky_function_type_test.test | RUN | 0.111424 | 0.329757 | 0.532768 | 0.001317 | 0.001339 | 0.001095 |
| tricky_add_pointer_test.test | RUN | 0.185777 | 0.568737 | 1.119576 | 0.001025 | 0.001308 | 0.001195 |
| tricky_abstract_type_test.test | RUN | 0.089368 | 0.216293 | 0.279800 | 0.001362 | 0.001180 | 0.001143 |
| remove_volatile_test.test | RUN | 0.255756 | 0.831996 | 1.752201 | 0.001275 | 0.001348 | 0.001284 |
| remove_reference_test.test | RUN | 0.265174 | 0.865677 | 1.882303 | 0.000903 | 0.001302 | 0.001264 |
| remove_pointer_test.test | RUN | 0.280271 | 0.918751 | 1.942440 | 0.001337 | 0.001390 | 0.001218 |
| remove_extent_test.test | RUN | 0.270323 | 0.870697 | 1.841035 | 0.001360 | 0.001248 | 0.001158 |
| remove_cv_test.test | RUN | 0.267711 | 0.880772 | 1.854863 | 0.001241 | 0.001207 | 0.001243 |
| remove_cv_ref_test.test | RUN | 0.610934 | 2.168039 | 4.480752 | 0.001243 | 0.001318 | 0.001098 |
| remove_const_test.test | RUN | 0.256844 | 0.822432 | 1.840992 | 0.001361 | 0.001384 | 0.001125 |
| remove_bounds_test.test | RUN | 0.275499 | 0.889470 | 1.844066 | 0.001168 | 0.001371 | 0.001109 |
| remove_all_extents_test.test | RUN | 0.274561 | 0.878684 | 1.785630 | 0.001430 | 0.001234 | 0.001210 |
| rank_test.test | RUN | 0.092621 | 0.224266 | 0.301390 | 0.001233 | 0.001306 | 0.001252 |
| promote_mpl_test.test | RUN | 0.078450 | 0.199770 | 0.216374 | 0.000494 | 0.000481 | 0.001135 |
| promote_enum_test.test | RUN | 0.016374 | 0.047807 | 0.053388 | 0.000549 | 0.000499 | 0.001102 |
| promote_enum_msvc_bug_test.test | RUN | 0.015209 | 0.039692 | 0.045110 | 0.000498 | 0.000490 | 0.001156 |
| promote_basic_test.test | RUN | 0.018780 | 0.053082 | 0.055495 | 0.000523 | 0.000520 | 0.001206 |
| negation_test.test | RUN | 0.090110 | 0.206191 | 0.264365 | 0.001145 | 0.001286 | 0.001094 |
| mpl_interop_test3.test | RUN | 0.071195 | 0.183967 | 0.200887 | 0.000448 | 0.000489 | 0.000959 |
| mpl_interop_test2.test | RUN | 0.024577 | 0.050969 | 0.055271 | 0.000503 | 0.000506 | 0.001216 |
| mpl_interop_test1.test | RUN | 0.012845 | 0.038373 | 0.038840 | 0.000471 | 0.000475 | 0.001097 |
| make_void_test.test | RUN | 0.091232 | 0.218432 | 0.303014 | 0.001118 | 0.001408 | 0.001179 |
| make_unsigned_test.test | RUN | 0.106705 | 0.285380 | 0.414902 | 0.001128 | 0.001198 | 0.001064 |
| make_signed_test.test | RUN | 0.106397 | 0.290342 | 0.412064 | 0.000854 | 0.001277 | 0.000999 |
| is_volatile_test.test | RUN | 0.093044 | 0.249709 | 0.333895 | 0.001100 | 0.001152 | 0.001174 |
| is_void_test.test | RUN | 0.091780 | 0.227225 | 0.309446 | 0.001169 | 0.001462 | 0.000912 |
| is_virtual_base_of_test.test | RUN | 0.106213 | 0.289719 | 0.441753 | 0.001073 | 0.001307 | 0.001185 |
| is_unsigned_test.test | RUN | 0.094084 | 0.238147 | 0.339212 | 0.001185 | 0.001068 | 0.001011 |
| is_unscoped_enum_test.test | RUN | 0.089394 | 0.215239 | 0.268536 | 0.001109 | 0.001250 | 0.001155 |
| is_union_test.test | RUN | 0.099246 | 0.271379 | 0.394912 | 0.001326 | 0.001316 | 0.001114 |
| is_unbounded_array_test.test | RUN | 0.090216 | 0.231549 | 0.317430 | 0.001435 | 0.001351 | 0.001222 |
| is_trivially_copyable_test.test | RUN | 0.147369 | 0.487200 | 0.787946 | 0.001119 | 0.001433 | 0.001103 |
| is_swappable_test.test | RUN | 0.124049 | 0.354801 | 0.592081 | 0.001131 | 0.000942 | 0.001301 |
| is_stateless_test.test | RUN | 0.133877 | 0.413551 | 0.655387 | 0.001204 | 0.001151 | 0.001137 |
| is_signed_test.test | RUN | 0.093545 | 0.244228 | 0.328664 | 0.001372 | 0.001332 | 0.001112 |
| is_scoped_enum_test.test | RUN | 0.089076 | 0.218244 | 0.282194 | 0.001240 | 0.001353 | 0.001102 |
| is_scalar_test.test | RUN | 0.119069 | 0.375137 | 0.602499 | 0.001167 | 0.001224 | 0.001291 |
| is_same_test.test | RUN | 0.090904 | 0.223201 | 0.290187 | 0.001260 | 0.001231 | 0.001135 |
| is_rvalue_reference_test.test | RUN | 0.096463 | 0.254213 | 0.355281 | 0.001126 | 0.001431 | 0.001085 |
| is_reference_test.test | RUN | 0.096364 | 0.254659 | 0.365229 | 0.001136 | 0.001147 | 0.001008 |
| is_polymorphic_test.test | RUN | 0.098210 | 0.258541 | 0.388026 | 0.001096 | 0.001099 | 0.000997 |
| is_pointer_test.test | RUN | 0.096946 | 0.254439 | 0.381057 | 0.001377 | 0.001093 | 0.001120 |
| is_pod_test.test | RUN | 0.126934 | 0.417150 | 0.666857 | 0.001276 | 0.001254 | 0.001212 |
| is_object_test.test | RUN | 0.088193 | 0.221779 | 0.284987 | 0.001162 | 0.001332 | 0.001123 |
| is_nothrow_swappable_test.test | RUN | 0.132302 | 0.386415 | 0.629608 | 0.001275 | 0.001235 | 0.001204 |
| is_nothrow_move_constructible_test.test | RUN | 0.127033 | 0.409882 | 0.643176 | 0.001298 | 0.001095 | 0.001141 |
| is_nothrow_move_assignable_test.test | RUN | 0.126614 | 0.410873 | 0.636584 | 0.001169 | 0.001141 | 0.001163 |
| is_noncopyable_test.test | RUN | 0.090228 | 0.221628 | 0.301988 | 0.001297 | 0.001274 | 0.001063 |
| is_member_pointer_test.test | RUN | 0.091005 | 0.232841 | 0.293261 | 0.001081 | 0.001274 | 0.001237 |
| is_member_obj_test.test | RUN | 0.091000 | 0.230480 | 0.304327 | 0.001026 | 0.001268 | 0.001135 |
| is_member_func_test.test | RUN | 0.090728 | 0.247064 | 0.333256 | 0.000985 | 0.001440 | 0.001126 |
| is_lvalue_reference_test.test | RUN | 0.094445 | 0.258143 | 0.357706 | 0.001127 | 0.001381 | 0.001138 |
| is_list_constructible_test.test | RUN | 0.109184 | 0.300234 | 0.397897 | 0.001154 | 0.001315 | 0.001131 |
| is_integral_test.test | RUN | 0.112278 | 0.360575 | 0.563433 | 0.001180 | 0.001282 | 0.000851 |
| is_fundamental_test.test | RUN | 0.113791 | 0.373874 | 0.565933 | 0.001342 | 0.001347 | 0.001220 |
| is_function_test.test | RUN | 0.093668 | 0.244321 | 0.334579 | 0.001142 | 0.001298 | 0.001193 |
| is_floating_point_test.test | RUN | 0.096653 | 0.263778 | 0.366908 | 0.001051 | 0.001487 | 0.001082 |
| is_float_test.test | RUN | 0.096901 | 0.257171 | 0.372227 | 0.001446 | 0.001160 | 0.001066 |
| is_final_test.test | RUN | 0.098233 | 0.263119 | 0.381045 | 0.001063 | 0.001116 | 0.001142 |
| is_enum_test.test | RUN | 0.089787 | 0.221342 | 0.285962 | 0.000985 | 0.001096 | 0.000992 |
| is_empty_test.test | RUN | 0.094051 | 0.243473 | 0.336179 | 0.001063 | 0.001404 | 0.001111 |
| is_detected_test.test | RUN | 0.085849 | 0.212420 | 0.271672 | 0.001279 | 0.001386 | 0.001356 |
| is_detected_exact_test.test | RUN | 0.085566 | 0.208785 | 0.275588 | 0.001275 | 0.001121 | 0.001183 |
| is_destructible_test.test | RUN | 0.127129 | 0.407908 | 0.634640 | 0.001232 | 0.001316 | 0.001199 |
| is_default_constr_test.test | RUN | 0.128590 | 0.417811 | 0.658435 | 0.001108 | 0.001605 | 0.001153 |
| is_copy_constructible_test.test | RUN | 0.133122 | 0.433535 | 0.693669 | 0.001270 | 0.001120 | 0.001182 |
| is_copy_assignable_test.test | RUN | 0.133609 | 0.423015 | 0.697564 | 0.001443 | 0.001276 | 0.001167 |
| is_convertible_test.test | RUN | 0.130553 | 0.390104 | 0.559784 | 0.001120 | 0.001312 | 0.001201 |
| is_constructible_test.test | RUN | 0.105782 | 0.280633 | 0.397093 | 0.001158 | 0.001189 | 0.001097 |
| is_const_test.test | RUN | 0.093983 | 0.240550 | 0.324390 | 0.001272 | 0.001081 | 0.001084 |
| is_compound_test.test | RUN | 0.088012 | 0.214761 | 0.273439 | 0.001339 | 0.001195 | 0.001094 |
| is_complex_test.test | RUN | 0.121047 | 0.280266 | 0.376881 | 0.001054 | 0.001353 | 0.001125 |
| is_complete_test.test | RUN | 0.106735 | 0.286461 | 0.424080 | 0.001072 | 0.001205 | 0.001067 |
| is_class_test.test | RUN | 0.098170 | 0.255487 | 0.365355 | 0.001273 | 0.001256 | 0.001276 |
| is_bounded_array_test.test | RUN | 0.091732 | 0.230489 | 0.302342 | 0.001311 | 0.001331 | 0.001080 |
| is_base_of_test.test | RUN | 0.098856 | 0.252208 | 0.347458 | 0.001200 | 0.001416 | 0.001210 |
| is_base_and_derived_test.test | RUN | 0.097035 | 0.248534 | 0.347605 | 0.001123 | 0.001410 | 0.001140 |
| is_assignable_test.test | RUN | 0.117320 | 0.348804 | 0.530678 | 0.001276 | 0.001222 | 0.001087 |
| is_array_test.test | RUN | 0.095420 | 0.247674 | 0.333829 | 0.001091 | 0.001378 | 0.001175 |
| is_arithmetic_test.test | RUN | 0.115213 | 0.368303 | 0.542934 | 0.001165 | 0.001294 | 0.001154 |
| is_abstract_test.test | RUN | 0.219809 | 0.972023 | 2.046563 | 0.001085 | 0.001348 | 0.000983 |
| integral_constant_test.test | RUN | 0.013476 | 0.037553 | 0.040023 | 0.000485 | 0.000630 | 0.001095 |
| has_virtual_destructor_test.test | RUN | 0.099023 | 0.274595 | 0.389282 | 0.001221 | 0.001345 | 0.001078 |
| has_unary_plus_test.test | RUN | 0.198186 | 0.991145 | 1.477032 | 0.001284 | 0.001376 | 0.001175 |
| has_unary_minus_test.test | RUN | 0.193998 | 0.979518 | 1.420803 | 0.001240 | 0.001475 | 0.001132 |
| has_trivial_move_constructor_test.test | RUN | 0.129992 | 0.430048 | 0.687235 | 0.001492 | 0.001177 | 0.001040 |
| has_trivial_move_assign_test.test | RUN | 0.128609 | 0.414653 | 0.660340 | 0.001223 | 0.001317 | 0.001166 |
| has_trivial_destructor_test.test | RUN | 0.130595 | 0.413479 | 0.660509 | 0.001188 | 0.001228 | 0.001158 |
| has_trivial_copy_test.test | RUN | 0.134638 | 0.432265 | 0.719460 | 0.001408 | 0.001311 | 0.001161 |
| has_trivial_constr_test.test | RUN | 0.135835 | 0.453031 | 0.718130 | 0.001486 | 0.001470 | 0.001115 |
| has_trivial_assign_test.test | RUN | 0.134018 | 0.434689 | 0.698489 | 0.001396 | 0.001399 | 0.001223 |
| has_right_shift_test.test | RUN | 0.205855 | 0.815993 | 1.553954 | 0.001395 | 0.001359 | 0.001087 |
| has_right_shift_assign_test.test | RUN | 0.197940 | 0.776668 | 1.460379 | 0.001099 | 0.001328 | 0.001085 |
| has_prefix_classes3_test.test | RUN | 0.141543 | 0.455627 | 0.746186 | 0.001498 | 0.001164 | 0.001302 |
| has_prefix_classes2_test.test | RUN | 0.142142 | 0.449160 | 0.726226 | 0.001240 | 0.001250 | 0.001302 |
| has_prefix_classes1_test.test | RUN | 0.142355 | 0.463646 | 0.702354 | 0.001404 | 0.001144 | 0.001207 |
| has_prefix_classes0_test.test | RUN | 0.141387 | 0.452723 | 0.734859 | 0.001153 | 0.001214 | 0.001169 |
| has_pre_increment_test.test | RUN | 0.197041 | 1.031057 | 1.431551 | 0.001225 | 0.001248 | 0.001157 |
| has_pre_decrement_test.test | RUN | 0.195763 | 1.048916 | 1.448098 | 0.001162 | 0.001260 | 0.001152 |
| has_postfix_classes3_test.test | RUN | 0.142293 | 0.460526 | 0.748022 | 0.001168 | 0.001180 | 0.001164 |
| has_postfix_classes2_test.test | RUN | 0.139550 | 0.453204 | 0.706340 | 0.001348 | 0.001233 | 0.001026 |
| has_postfix_classes1_test.test | RUN | 0.144354 | 0.458239 | 0.707599 | 0.001153 | 0.001267 | 0.001172 |
| has_postfix_classes0_test.test | RUN | 0.142879 | 0.451946 | 0.751966 | 0.001208 | 0.001230 | 0.001175 |
| has_post_increment_test.test | RUN | 0.196321 | 1.007640 | 1.437337 | 0.001139 | 0.001558 | 0.001220 |
| has_post_decrement_test.test | RUN | 0.192534 | 0.994211 | 1.501522 | 0.001272 | 0.001368 | 0.001221 |
| has_plus_test.test | RUN | 0.201289 | 0.761662 | 1.471166 | 0.001279 | 0.001368 | 0.001117 |
| has_plus_assign_test.test | RUN | 0.208827 | 0.781202 | 1.443451 | 0.001274 | 0.001188 | 0.001099 |
| has_operator_new_test.test | RUN | 0.132729 | 0.399344 | 0.649169 | 0.001293 | 0.001246 | 0.001094 |
| has_nothrow_destructor_test.test | RUN | 0.137950 | 0.444948 | 0.709515 | 0.001255 | 0.001385 | 0.001124 |
| has_nothrow_copy_test.test | RUN | 0.131653 | 0.429379 | 0.663686 | 0.001156 | 0.001355 | 0.001123 |
| has_nothrow_constr_test.test | RUN | 0.129188 | 0.403842 | 0.671379 | 0.001311 | 0.001197 | 0.001175 |
| has_nothrow_assign_test.test | RUN | 0.128553 | 0.412061 | 0.662371 | 0.001332 | 0.001504 | 0.001018 |
| has_not_equal_to_test.test | RUN | 0.200923 | 0.990908 | 1.472777 | 0.001385 | 0.001301 | 0.001214 |
| has_negate_test.test | RUN | 0.192000 | 0.741131 | 1.380760 | 0.001256 | 0.001180 | 0.001147 |
| has_multiplies_test.test | RUN | 0.198031 | 0.779450 | 1.460624 | 0.001162 | 0.001154 | 0.001033 |
| has_multiplies_assign_test.test | RUN | 0.200909 | 0.770917 | 1.455847 | 0.001194 | 0.001488 | 0.001048 |
| has_modulus_test.test | RUN | 0.183462 | 0.773957 | 1.491236 | 0.001154 | 0.001436 | 0.001198 |
| has_modulus_assign_test.test | RUN | 0.198388 | 0.780243 | 1.495085 | 0.001212 | 0.001225 | 0.001210 |
| has_minus_test.test | RUN | 0.202596 | 0.789509 | 1.467218 | 0.001263 | 0.001258 | 0.001174 |
| has_minus_assign_test.test | RUN | 0.202138 | 0.784800 | 1.478089 | 0.001119 | 0.001355 | 0.001024 |
| has_logical_or_test.test | RUN | 0.203454 | 0.786363 | 1.474033 | 0.001299 | 0.001281 | 0.001207 |
| has_logical_not_test.test | RUN | 0.194645 | 0.761689 | 1.406983 | 0.001322 | 0.001344 | 0.001051 |
| has_logical_and_test.test | RUN | 0.197734 | 0.786980 | 1.466030 | 0.001247 | 0.001298 | 0.001102 |
| has_less_test.test | RUN | 0.202364 | 0.976308 | 1.481648 | 0.001173 | 0.001406 | 0.001075 |
| has_less_equal_test.test | RUN | 0.204825 | 0.978191 | 1.513050 | 0.001206 | 0.001166 | 0.001125 |
| has_left_shift_test.test | RUN | 0.220050 | 0.976842 | 1.842355 | 0.001309 | 0.001511 | 0.001106 |
| has_left_shift_assign_test.test | RUN | 0.199648 | 0.774018 | 1.461904 | 0.001196 | 0.001629 | 0.001058 |
| has_greater_test.test | RUN | 0.198346 | 0.973641 | 1.472625 | 0.001186 | 0.001430 | 0.001057 |
| has_greater_equal_test.test | RUN | 0.202894 | 0.987682 | 1.485570 | 0.001154 | 0.001208 | 0.001161 |
| has_equal_to_test.test | RUN | 0.197228 | 0.980114 | 1.515277 | 0.001214 | 0.001399 | 0.001018 |
| has_divides_test.test | RUN | 0.197308 | 0.778150 | 1.451172 | 0.001159 | 0.001362 | 0.001139 |
| has_divides_assign_test.test | RUN | 0.200181 | 0.767798 | 1.465959 | 0.001258 | 0.001445 | 0.001048 |
| has_dereference_test.test | RUN | 0.194293 | 0.763643 | 1.402762 | 0.001337 | 0.001290 | 0.001176 |
| has_complement_test.test | RUN | 0.194667 | 0.986940 | 1.440206 | 0.001139 | 0.001271 | 0.001224 |
| has_bit_xor_test.test | RUN | 0.197486 | 0.777767 | 1.476957 | 0.001157 | 0.001474 | 0.001204 |
| has_bit_xor_assign_test.test | RUN | 0.202270 | 0.762869 | 1.474130 | 0.001175 | 0.001420 | 0.001148 |
| has_bit_or_test.test | RUN | 0.197713 | 0.768059 | 1.453301 | 0.001133 | 0.001322 | 0.001216 |
| has_bit_or_assign_test.test | RUN | 0.195816 | 0.776552 | 1.505934 | 0.001296 | 0.001474 | 0.001105 |
| has_bit_and_test.test | RUN | 0.199300 | 0.757031 | 1.489457 | 0.001163 | 0.001311 | 0.001165 |
| has_bit_and_assign_test.test | RUN | 0.199331 | 0.768061 | 1.422567 | 0.001255 | 0.001440 | 0.001105 |
| has_binary_classes9_test.test | RUN | 0.214375 | 0.926260 | 1.666166 | 0.001306 | 0.001385 | 0.001147 |
| has_binary_classes8_test.test | RUN | 0.210731 | 0.923182 | 1.690888 | 0.001184 | 0.001278 | 0.000991 |
| has_binary_classes7_test.test | RUN | 0.211115 | 0.940126 | 1.698862 | 0.001210 | 0.001202 | 0.001023 |
| has_binary_classes6_test.test | RUN | 0.214534 | 0.893250 | 1.659856 | 0.001220 | 0.001505 | 0.001108 |
| has_binary_classes5_test.test | RUN | 0.210517 | 0.878705 | 1.648535 | 0.001141 | 0.001483 | 0.001253 |
| has_binary_classes4_test.test | RUN | 0.210930 | 0.927576 | 1.694948 | 0.001338 | 0.001273 | 0.001165 |
| has_binary_classes3_test.test | RUN | 0.218816 | 0.939479 | 1.627749 | 0.001151 | 0.001220 | 0.001134 |
| has_binary_classes2_test.test | RUN | 0.214412 | 0.942757 | 1.691795 | 0.001182 | 0.001367 | 0.001149 |
| has_binary_classes1_test.test | RUN | 0.214543 | 0.909320 | 1.621447 | 0.001158 | 0.001368 | 0.001097 |
| has_binary_classes0_test.test | RUN | 0.212363 | 0.966651 | 1.660700 | 0.001256 | 0.001176 | 0.001144 |
| function_traits_test.test | RUN | 0.096914 | 0.250022 | 0.346577 | 0.001404 | 0.001352 | 0.001102 |
| floating_point_promotion_test.test | RUN | 0.092050 | 0.235866 | 0.330602 | 0.001102 | 0.001595 | 0.001196 |
| extent_test.test | RUN | 0.098312 | 0.245571 | 0.347236 | 0.001410 | 0.001317 | 0.001052 |
| enable_if_test.test | RUN | 0.086697 | 0.206528 | 0.255780 | 0.001158 | 0.001436 | 0.001253 |
| disjunction_test.test | RUN | 0.089928 | 0.220998 | 0.279797 | 0.001230 | 0.001356 | 0.001195 |
| detected_test.test | RUN | 0.087231 | 0.203347 | 0.258003 | 0.001213 | 0.001270 | 0.001224 |
| detected_or_test.test | RUN | 0.090172 | 0.218197 | 0.280235 | 0.001354 | 0.001300 | 0.001138 |
| decay_test.test | RUN | 0.251641 | 0.852087 | 1.579027 | 0.001270 | 0.001068 | 0.001193 |
| cxx14_aliases_test.test | RUN | 0.138426 | 0.314018 | 0.432697 | 0.001161 | 0.001441 | 0.001292 |
| copy_reference_test.test | RUN | 0.092717 | 0.213973 | 0.283593 | 0.001256 | 0.001312 | 0.001140 |
| copy_cv_test.test | RUN | 0.093420 | 0.230387 | 0.303251 | 0.001218 | 0.001328 | 0.001164 |
| copy_cv_ref_test.test | RUN | 0.133806 | 0.369732 | 0.673225 | 0.001161 | 0.001186 | 0.001126 |
| conjunction_test.test | RUN | 0.089012 | 0.216420 | 0.282061 | 0.001261 | 0.001322 | 0.001151 |
| conditional_test.test | RUN | 0.085377 | 0.213551 | 0.268418 | 0.001200 | 0.001507 | 0.001234 |
| common_type_test.test | RUN | 0.122595 | 0.329680 | 0.520971 | 0.001147 | 0.001282 | 0.001188 |
| common_type_sfinae_test.test | RUN | 0.086071 | 0.203045 | 0.265142 | 0.001448 | 0.001259 | 0.001052 |
| common_type_sfinae2_test.test | RUN | 0.089992 | 0.219799 | 0.267269 | 0.001179 | 0.001151 | 0.001127 |
| common_type_6_test.test | RUN | 0.096158 | 0.216720 | 0.309948 | 0.001256 | 0.001370 | 0.001193 |
| common_type_5_test.test | RUN | 0.093450 | 0.216234 | 0.308329 | 0.001250 | 0.001303 | 0.001193 |
| common_type_4_test.test | RUN | 0.095257 | 0.241455 | 0.332555 | 0.001219 | 0.001259 | 0.001172 |
| common_type_3_test.test | RUN | 0.086123 | 0.204126 | 0.262449 | 0.001118 | 0.001223 | 0.001307 |
| common_type_2_test.test | RUN | 0.120333 | 0.327262 | 0.529971 | 0.001134 | 0.001263 | 0.001027 |
| alignment_of_test.test | RUN | 0.096375 | 0.263306 | 0.347094 | 0.001332 | 0.001164 | 0.001184 |
| alignment_of_a2_test.test | RUN | 0.097437 | 0.265898 | 0.340810 | 0.001158 | 0.001323 | 0.000980 |
| aligned_storage_test.test | RUN | 0.100329 | 0.255661 | 0.330954 | 0.001314 | 0.001285 | 0.001197 |
| aligned_storage_empy_test.test | RUN | 0.114365 | 0.295452 | 0.425668 | 0.001260 | 0.001400 | 0.001306 |
| aligned_storage_a2_test.test | RUN | 0.099970 | 0.257553 | 0.319119 | 0.001254 | 0.001421 | 0.001186 |
| add_volatile_test.test | RUN | 0.230714 | 0.723631 | 1.499792 | 0.001178 | 0.001364 | 0.001046 |
| add_rvalue_reference_test.test | RUN | 0.258538 | 0.829035 | 1.694649 | 0.001133 | 0.001271 | 0.001064 |
| add_reference_test.test | RUN | 0.251978 | 0.816646 | 1.645941 | 0.001101 | 0.001400 | 0.001129 |
| add_pointer_test.test | RUN | 0.158686 | 0.464819 | 0.871213 | 0.001313 | 0.001322 | 0.001082 |
| add_lvalue_reference_test.test | RUN | 0.252193 | 0.799772 | 1.624774 | 0.001254 | 0.001324 | 0.001014 |
| add_cv_test.test | RUN | 0.236306 | 0.762663 | 1.564704 | 0.001224 | 0.001230 | 0.001053 |
| add_const_test.test | RUN | 0.239377 | 0.768583 | 1.558973 | 0.001334 | 0.001156 | 0.001037 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.082109 | 0.200579 | 0.251547 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.087299 | 0.201139 | 0.259931 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.082843 | 0.189679 | 0.244406 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.083583 | 0.193958 | 0.241374 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.082273 | 0.190080 | 0.243575 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.082939 | 0.192608 | 0.234380 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.083073 | 0.197565 | 0.242377 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.082190 | 0.193517 | 0.243460 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.079922 | 0.189552 | 0.240070 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.082119 | 0.187858 | 0.246561 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.082030 | 0.180341 | 0.244251 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.083027 | 0.192679 | 0.246267 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.082785 | 0.191415 | 0.242068 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.083158 | 0.191663 | 0.247603 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.079524 | 0.193473 | 0.243560 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.081044 | 0.197162 | 0.243933 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.080676 | 0.191708 | 0.249754 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.082675 | 0.193469 | 0.251841 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.081935 | 0.193614 | 0.243914 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.082943 | 0.197305 | 0.244836 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.081530 | 0.193401 | 0.246980 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.085023 | 0.194204 | 0.248411 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.133814 | 0.416531 | 0.677153 | 0.001400 | 0.001340 | 0.001228 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.129295 | 0.425711 | 0.677122 | 0.001163 | 0.001256 | 0.001271 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.132406 | 0.422807 | 0.663865 | 0.001074 | 0.000839 | 0.001046 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.132518 | 0.410726 | 0.669216 | 0.000873 | 0.001251 | 0.000830 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.086524 | 0.274006 | 0.402123 | 0.000829 | 0.000970 | 0.000841 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.002×, 1.003× | 0.996× |
| clang | 1.028× | 1.025×, 1.031× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000776s | 0.000757s | 0.000774s | byte equality observed |
| add_cv_test.test | 10 | 0.000771s | 0.000772s | 0.000790s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000783s | 0.000781s | 0.000789s | byte equality observed |
| add_pointer_test.test | 10 | 0.000767s | 0.000779s | 0.000808s | byte equality observed |
| add_reference_test.test | 10 | 0.000790s | 0.000792s | 0.000792s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000784s | 0.000791s | 0.000807s | byte equality observed |
| add_volatile_test.test | 10 | 0.000794s | 0.000802s | 0.000796s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000824s | 0.000818s | 0.000809s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000769s | 0.000808s | 0.000781s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000837s | 0.000834s | 0.000846s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000809s | 0.000792s | 0.000808s | byte equality observed |
| alignment_of_test.test | 10 | 0.000795s | 0.000766s | 0.000776s | byte equality observed |
| common_type_2_test.test | 10 | 0.000760s | 0.000746s | 0.000784s | byte equality observed |
| common_type_3_test.test | 10 | 0.000764s | 0.000748s | 0.000752s | byte equality observed |
| common_type_4_test.test | 10 | 0.000802s | 0.000737s | 0.000775s | byte equality observed |
| common_type_5_test.test | 10 | 0.000778s | 0.000787s | 0.000771s | byte equality observed |
| common_type_6_test.test | 10 | 0.000761s | 0.000776s | 0.000772s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000783s | 0.000802s | 0.000778s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000797s | 0.000805s | 0.000778s | byte equality observed |
| common_type_test.test | 10 | 0.000786s | 0.000821s | 0.000797s | byte equality observed |
| conditional_test.test | 10 | 0.000766s | 0.000788s | 0.000775s | byte equality observed |
| conjunction_test.test | 10 | 0.000801s | 0.000826s | 0.000802s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000806s | 0.000801s | 0.000812s | byte equality observed |
| copy_cv_test.test | 10 | 0.000770s | 0.000757s | 0.000809s | byte equality observed |
| copy_reference_test.test | 10 | 0.000773s | 0.000788s | 0.000803s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000793s | 0.000757s | 0.000785s | byte equality observed |
| decay_test.test | 10 | 0.000814s | 0.000783s | 0.000780s | byte equality observed |
| detected_or_test.test | 10 | 0.000778s | 0.000790s | 0.000765s | byte equality observed |
| detected_test.test | 10 | 0.000789s | 0.000760s | 0.000771s | byte equality observed |
| disjunction_test.test | 10 | 0.000760s | 0.000760s | 0.000778s | byte equality observed |
| enable_if_test.test | 10 | 0.000785s | 0.000784s | 0.000774s | byte equality observed |
| extent_test.test | 10 | 0.000764s | 0.000786s | 0.000780s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000791s | 0.000793s | 0.000781s | byte equality observed |
| function_traits_test.test | 10 | 0.000771s | 0.000769s | 0.000791s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000766s | 0.000755s | 0.000791s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000784s | 0.000789s | 0.000793s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000782s | 0.000785s | 0.000772s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000777s | 0.000784s | 0.000798s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000787s | 0.000782s | 0.000805s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000774s | 0.000779s | 0.000794s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000778s | 0.000781s | 0.000806s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000760s | 0.000771s | 0.000800s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000786s | 0.000768s | 0.000786s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000768s | 0.000753s | 0.000773s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000769s | 0.000747s | 0.000781s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000773s | 0.000775s | 0.000789s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000771s | 0.000761s | 0.000775s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000775s | 0.000774s | 0.000770s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000797s | 0.000782s | 0.000769s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000783s | 0.000769s | 0.000794s | byte equality observed |
| has_complement_test.test | 10 | 0.000781s | 0.000759s | 0.000794s | byte equality observed |
| has_dereference_test.test | 10 | 0.000801s | 0.000766s | 0.000813s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000793s | 0.000768s | 0.000786s | byte equality observed |
| has_divides_test.test | 10 | 0.000782s | 0.000794s | 0.000767s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000780s | 0.000783s | 0.000770s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000779s | 0.000767s | 0.000784s | byte equality observed |
| has_greater_test.test | 10 | 0.000785s | 0.000758s | 0.000791s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000796s | 0.000781s | 0.000803s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000792s | 0.000784s | 0.000781s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000775s | 0.000763s | 0.000802s | byte equality observed |
| has_less_test.test | 10 | 0.000791s | 0.000795s | 0.000812s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000779s | 0.000785s | 0.000790s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000769s | 0.000783s | 0.000788s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000785s | 0.000770s | 0.000794s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000784s | 0.000780s | 0.000744s | byte equality observed |
| has_minus_test.test | 10 | 0.000787s | 0.000798s | 0.000778s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000806s | 0.000792s | 0.000748s | byte equality observed |
| has_modulus_test.test | 10 | 0.000770s | 0.000760s | 0.000787s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000782s | 0.000765s | 0.000776s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000765s | 0.000780s | 0.000767s | byte equality observed |
| has_negate_test.test | 10 | 0.000757s | 0.000766s | 0.000787s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000768s | 0.000788s | 0.000797s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000783s | 0.000784s | 0.000786s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000783s | 0.000774s | 0.000798s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000764s | 0.000781s | 0.000805s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000776s | 0.000782s | 0.000765s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000767s | 0.000787s | 0.000783s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000760s | 0.000762s | 0.000802s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000767s | 0.000785s | 0.000769s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000796s | 0.000801s | 0.000799s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000786s | 0.000798s | 0.000768s | byte equality observed |
| has_plus_test.test | 10 | 0.000770s | 0.000774s | 0.000781s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000774s | 0.000768s | 0.000789s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000770s | 0.000786s | 0.000798s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000770s | 0.000772s | 0.000785s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000792s | 0.000796s | 0.000794s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000791s | 0.000792s | 0.000778s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000798s | 0.000755s | 0.000799s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000780s | 0.000758s | 0.000790s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000780s | 0.000786s | 0.000789s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000769s | 0.000776s | 0.000792s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000790s | 0.000797s | 0.000790s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000780s | 0.000804s | 0.000795s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000796s | 0.000807s | 0.000776s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000787s | 0.000783s | 0.000777s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000759s | 0.000785s | 0.000765s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000806s | 0.000806s | 0.000820s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000796s | 0.000814s | 0.000810s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000830s | 0.000818s | 0.000819s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000752s | 0.000759s | 0.000756s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000764s | 0.000781s | 0.000782s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000779s | 0.000797s | 0.000815s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000773s | 0.000793s | 0.000802s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000779s | 0.000781s | 0.000777s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000775s | 0.000767s | 0.000793s | byte equality observed |
| integral_constant_test.test | 10 | 0.000365s | 0.000366s | 0.000789s | byte equality observed |
| is_abstract_test.test | 10 | 0.000756s | 0.000779s | 0.000799s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000787s | 0.000783s | 0.000778s | byte equality observed |
| is_array_test.test | 10 | 0.000792s | 0.000767s | 0.000781s | byte equality observed |
| is_assignable_test.test | 10 | 0.000780s | 0.000776s | 0.000779s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000794s | 0.000765s | 0.000804s | byte equality observed |
| is_base_of_test.test | 10 | 0.000789s | 0.000788s | 0.000791s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000792s | 0.000768s | 0.000789s | byte equality observed |
| is_class_test.test | 10 | 0.000779s | 0.000800s | 0.000802s | byte equality observed |
| is_complete_test.test | 10 | 0.000774s | 0.000784s | 0.000787s | byte equality observed |
| is_complex_test.test | 10 | 0.000776s | 0.000771s | 0.000771s | byte equality observed |
| is_compound_test.test | 10 | 0.000786s | 0.000777s | 0.000781s | byte equality observed |
| is_const_test.test | 10 | 0.000780s | 0.000785s | 0.000763s | byte equality observed |
| is_constructible_test.test | 10 | 0.000764s | 0.000769s | 0.000782s | byte equality observed |
| is_convertible_test.test | 10 | 0.000788s | 0.000762s | 0.000793s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000788s | 0.000761s | 0.000785s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000783s | 0.000790s | 0.000791s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000742s | 0.000793s | 0.000773s | byte equality observed |
| is_destructible_test.test | 10 | 0.000783s | 0.000793s | 0.000760s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000783s | 0.000779s | 0.000788s | byte equality observed |
| is_detected_test.test | 10 | 0.000781s | 0.000780s | 0.000791s | byte equality observed |
| is_empty_test.test | 10 | 0.000756s | 0.000786s | 0.000785s | byte equality observed |
| is_enum_test.test | 10 | 0.000773s | 0.000801s | 0.000775s | byte equality observed |
| is_final_test.test | 10 | 0.000772s | 0.000757s | 0.000791s | byte equality observed |
| is_float_test.test | 10 | 0.000760s | 0.000769s | 0.000778s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000783s | 0.000774s | 0.000791s | byte equality observed |
| is_function_test.test | 10 | 0.000802s | 0.000767s | 0.000772s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000792s | 0.000785s | 0.000799s | byte equality observed |
| is_integral_test.test | 10 | 0.000773s | 0.000788s | 0.000808s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000755s | 0.000779s | 0.000782s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000781s | 0.000767s | 0.000786s | byte equality observed |
| is_member_func_test.test | 10 | 0.000758s | 0.000787s | 0.000764s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000769s | 0.000766s | 0.000763s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000799s | 0.000776s | 0.000754s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000779s | 0.000786s | 0.000785s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000793s | 0.000780s | 0.000757s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000768s | 0.000789s | 0.000753s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000765s | 0.000769s | 0.000774s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000768s | 0.000765s | 0.000771s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000774s | 0.000775s | 0.000778s | byte equality observed |
| is_object_test.test | 10 | 0.000782s | 0.000774s | 0.000798s | byte equality observed |
| is_pod_test.test | 10 | 0.000764s | 0.000787s | 0.000773s | byte equality observed |
| is_pointer_test.test | 10 | 0.000774s | 0.000789s | 0.000818s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000765s | 0.000773s | 0.000771s | byte equality observed |
| is_reference_test.test | 10 | 0.000770s | 0.000766s | 0.000796s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000787s | 0.000764s | 0.000813s | byte equality observed |
| is_same_test.test | 10 | 0.000769s | 0.000771s | 0.000762s | byte equality observed |
| is_scalar_test.test | 10 | 0.000763s | 0.000788s | 0.000779s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000781s | 0.000759s | 0.000767s | byte equality observed |
| is_signed_test.test | 10 | 0.000784s | 0.000766s | 0.000785s | byte equality observed |
| is_stateless_test.test | 10 | 0.000777s | 0.000763s | 0.000760s | byte equality observed |
| is_swappable_test.test | 10 | 0.000802s | 0.000791s | 0.000772s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000799s | 0.000783s | 0.000789s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000774s | 0.000772s | 0.000780s | byte equality observed |
| is_union_test.test | 10 | 0.000764s | 0.000773s | 0.000777s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000780s | 0.000755s | 0.000758s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000767s | 0.000784s | 0.000773s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000781s | 0.000747s | 0.000775s | byte equality observed |
| is_void_test.test | 10 | 0.000793s | 0.000759s | 0.000786s | byte equality observed |
| is_volatile_test.test | 10 | 0.000766s | 0.000747s | 0.000775s | byte equality observed |
| make_signed_test.test | 10 | 0.000782s | 0.000766s | 0.000779s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000784s | 0.000784s | 0.000806s | byte equality observed |
| make_void_test.test | 10 | 0.000773s | 0.000769s | 0.000785s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000370s | 0.000364s | 0.000791s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000381s | 0.000363s | 0.000771s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000372s | 0.000361s | 0.000751s | byte equality observed |
| negation_test.test | 10 | 0.000770s | 0.000769s | 0.000747s | byte equality observed |
| promote_basic_test.test | 10 | 0.000366s | 0.000359s | 0.000758s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000363s | 0.000366s | 0.000789s | byte equality observed |
| promote_enum_test.test | 10 | 0.000364s | 0.000368s | 0.000788s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000361s | 0.000362s | 0.000816s | byte equality observed |
| rank_test.test | 10 | 0.000761s | 0.000777s | 0.000806s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000792s | 0.000765s | 0.000817s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000766s | 0.000771s | 0.000802s | byte equality observed |
| remove_const_test.test | 10 | 0.000754s | 0.000782s | 0.000787s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000763s | 0.000792s | 0.000789s | byte equality observed |
| remove_cv_test.test | 10 | 0.000764s | 0.000798s | 0.000807s | byte equality observed |
| remove_extent_test.test | 10 | 0.000779s | 0.000797s | 0.000791s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000796s | 0.000788s | 0.000800s | byte equality observed |
| remove_reference_test.test | 10 | 0.000766s | 0.000771s | 0.000792s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000782s | 0.000748s | 0.000794s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000773s | 0.000762s | 0.000783s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000790s | 0.000775s | 0.000785s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000775s | 0.000781s | 0.000775s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000772s | 0.000779s | 0.000765s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000780s | 0.000771s | 0.000779s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000777s | 0.000759s | 0.000776s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000764s | 0.000740s | 0.000785s | byte equality observed |
| type_identity_test.test | 10 | 0.000770s | 0.000753s | 0.000806s | byte equality observed |
| type_traits_test.test | 10 | 0.000370s | 0.000365s | 0.000792s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000828s | 0.000815s | 0.000825s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
