# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.099379 | 0.273912 | 0.386770 | 0.001348 | 0.001364 | 0.001193 |
| type_traits_test.test | RUN | 0.127090 | 0.275205 | 0.367213 | 0.000486 | 0.000430 | 0.001131 |
| type_identity_test.test | RUN | 0.283990 | 0.933544 | 1.958449 | 0.001192 | 0.001274 | 0.001215 |
| tricky_rvalue_test.test | RUN | 0.087709 | 0.218272 | 0.289963 | 0.001232 | 0.001160 | 0.001026 |
| tricky_partial_spec_test.test | RUN | 0.105103 | 0.309299 | 0.471529 | 0.001223 | 0.001213 | 0.001122 |
| tricky_is_enum_test.test | RUN | 0.081438 | 0.204654 | 0.275173 | 0.001068 | 0.001177 | 0.001158 |
| tricky_incomplete_type_test.test | RUN | 0.133845 | 0.310971 | 0.435831 | 0.001114 | 0.001176 | 0.001118 |
| tricky_function_type_test.test | RUN | 0.103957 | 0.326112 | 0.513149 | 0.001194 | 0.001188 | 0.001136 |
| tricky_add_pointer_test.test | RUN | 0.179919 | 0.564939 | 1.144026 | 0.001332 | 0.001284 | 0.001113 |
| tricky_abstract_type_test.test | RUN | 0.086607 | 0.210306 | 0.284109 | 0.001121 | 0.001138 | 0.001103 |
| remove_volatile_test.test | RUN | 0.238027 | 0.807305 | 1.738888 | 0.001083 | 0.001321 | 0.001186 |
| remove_reference_test.test | RUN | 0.261231 | 0.850692 | 1.906116 | 0.001100 | 0.001158 | 0.001311 |
| remove_pointer_test.test | RUN | 0.270100 | 0.912073 | 2.009812 | 0.001190 | 0.001200 | 0.001252 |
| remove_extent_test.test | RUN | 0.254687 | 0.876925 | 1.852855 | 0.001086 | 0.001228 | 0.001222 |
| remove_cv_test.test | RUN | 0.258987 | 0.842167 | 1.846357 | 0.001093 | 0.001341 | 0.001271 |
| remove_cv_ref_test.test | RUN | 0.592698 | 2.112689 | 4.517929 | 0.001124 | 0.001148 | 0.000872 |
| remove_const_test.test | RUN | 0.249435 | 0.818518 | 1.777334 | 0.001331 | 0.001193 | 0.001179 |
| remove_bounds_test.test | RUN | 0.262028 | 0.867995 | 1.836953 | 0.001108 | 0.001174 | 0.001202 |
| remove_all_extents_test.test | RUN | 0.259032 | 0.846013 | 1.780143 | 0.001011 | 0.001148 | 0.001209 |
| rank_test.test | RUN | 0.082970 | 0.213371 | 0.307085 | 0.001079 | 0.001110 | 0.001269 |
| promote_mpl_test.test | RUN | 0.069638 | 0.190998 | 0.217066 | 0.000497 | 0.000490 | 0.001226 |
| promote_enum_test.test | RUN | 0.015270 | 0.045189 | 0.053955 | 0.000440 | 0.000476 | 0.001192 |
| promote_enum_msvc_bug_test.test | RUN | 0.014802 | 0.036414 | 0.045562 | 0.000482 | 0.000484 | 0.001105 |
| promote_basic_test.test | RUN | 0.017877 | 0.050898 | 0.054808 | 0.000464 | 0.000462 | 0.000996 |
| negation_test.test | RUN | 0.079880 | 0.191422 | 0.262213 | 0.001320 | 0.001001 | 0.001170 |
| mpl_interop_test3.test | RUN | 0.068460 | 0.184326 | 0.202818 | 0.000455 | 0.000492 | 0.001086 |
| mpl_interop_test2.test | RUN | 0.024462 | 0.053154 | 0.055621 | 0.000441 | 0.000483 | 0.001111 |
| mpl_interop_test1.test | RUN | 0.012292 | 0.037831 | 0.039938 | 0.000483 | 0.000460 | 0.001108 |
| make_void_test.test | RUN | 0.088040 | 0.208276 | 0.299049 | 0.001312 | 0.001220 | 0.001163 |
| make_unsigned_test.test | RUN | 0.101762 | 0.287662 | 0.400357 | 0.001272 | 0.001347 | 0.001142 |
| make_signed_test.test | RUN | 0.104004 | 0.283982 | 0.414778 | 0.001121 | 0.001167 | 0.000995 |
| is_volatile_test.test | RUN | 0.091167 | 0.243134 | 0.330741 | 0.001188 | 0.001140 | 0.001124 |
| is_void_test.test | RUN | 0.086802 | 0.222552 | 0.323705 | 0.000811 | 0.001164 | 0.001066 |
| is_virtual_base_of_test.test | RUN | 0.101113 | 0.286324 | 0.435334 | 0.001111 | 0.001079 | 0.001110 |
| is_unsigned_test.test | RUN | 0.089054 | 0.229218 | 0.329831 | 0.001032 | 0.001276 | 0.001187 |
| is_unscoped_enum_test.test | RUN | 0.084968 | 0.215182 | 0.278267 | 0.001142 | 0.001120 | 0.001135 |
| is_union_test.test | RUN | 0.092736 | 0.260644 | 0.396888 | 0.001154 | 0.001344 | 0.001098 |
| is_unbounded_array_test.test | RUN | 0.084720 | 0.227544 | 0.314462 | 0.001112 | 0.001232 | 0.001121 |
| is_trivially_copyable_test.test | RUN | 0.145250 | 0.462640 | 0.782201 | 0.000888 | 0.001374 | 0.001230 |
| is_swappable_test.test | RUN | 0.117913 | 0.350962 | 0.581895 | 0.001089 | 0.001215 | 0.000860 |
| is_stateless_test.test | RUN | 0.127938 | 0.404726 | 0.658405 | 0.001116 | 0.001183 | 0.001180 |
| is_signed_test.test | RUN | 0.090842 | 0.225950 | 0.324477 | 0.001185 | 0.001121 | 0.001174 |
| is_scoped_enum_test.test | RUN | 0.087766 | 0.211969 | 0.280654 | 0.001160 | 0.001252 | 0.001202 |
| is_scalar_test.test | RUN | 0.117531 | 0.365828 | 0.568266 | 0.001061 | 0.001150 | 0.001280 |
| is_same_test.test | RUN | 0.086592 | 0.223555 | 0.308159 | 0.001290 | 0.000847 | 0.001231 |
| is_rvalue_reference_test.test | RUN | 0.092443 | 0.250528 | 0.370842 | 0.001028 | 0.001013 | 0.001264 |
| is_reference_test.test | RUN | 0.090654 | 0.252109 | 0.357229 | 0.001068 | 0.001202 | 0.001114 |
| is_polymorphic_test.test | RUN | 0.093967 | 0.263361 | 0.390091 | 0.001027 | 0.001222 | 0.001277 |
| is_pointer_test.test | RUN | 0.089176 | 0.252821 | 0.370480 | 0.001186 | 0.001095 | 0.001172 |
| is_pod_test.test | RUN | 0.120886 | 0.415989 | 0.671910 | 0.001026 | 0.001258 | 0.001216 |
| is_object_test.test | RUN | 0.085821 | 0.220327 | 0.290891 | 0.000831 | 0.001302 | 0.001051 |
| is_nothrow_swappable_test.test | RUN | 0.125762 | 0.382691 | 0.651203 | 0.001048 | 0.001128 | 0.001127 |
| is_nothrow_move_constructible_test.test | RUN | 0.119257 | 0.394811 | 0.655515 | 0.001260 | 0.000929 | 0.001090 |
| is_nothrow_move_assignable_test.test | RUN | 0.122802 | 0.406862 | 0.637134 | 0.001231 | 0.001193 | 0.001179 |
| is_noncopyable_test.test | RUN | 0.080521 | 0.222437 | 0.297141 | 0.001159 | 0.001215 | 0.001210 |
| is_member_pointer_test.test | RUN | 0.091617 | 0.225770 | 0.304040 | 0.001048 | 0.001066 | 0.001169 |
| is_member_obj_test.test | RUN | 0.086143 | 0.225030 | 0.317512 | 0.001228 | 0.001120 | 0.001205 |
| is_member_func_test.test | RUN | 0.090743 | 0.238603 | 0.326848 | 0.001053 | 0.001067 | 0.001114 |
| is_lvalue_reference_test.test | RUN | 0.094060 | 0.252535 | 0.355227 | 0.001110 | 0.001261 | 0.001126 |
| is_list_constructible_test.test | RUN | 0.106401 | 0.292320 | 0.400046 | 0.001077 | 0.001324 | 0.001114 |
| is_integral_test.test | RUN | 0.111062 | 0.336630 | 0.561104 | 0.001144 | 0.001209 | 0.001061 |
| is_fundamental_test.test | RUN | 0.112429 | 0.357799 | 0.571484 | 0.001065 | 0.001171 | 0.001057 |
| is_function_test.test | RUN | 0.088750 | 0.239657 | 0.316649 | 0.001042 | 0.001163 | 0.001142 |
| is_floating_point_test.test | RUN | 0.096625 | 0.255117 | 0.354738 | 0.001068 | 0.001346 | 0.001195 |
| is_float_test.test | RUN | 0.089515 | 0.250077 | 0.350188 | 0.001110 | 0.001251 | 0.001250 |
| is_final_test.test | RUN | 0.092128 | 0.256531 | 0.374778 | 0.001231 | 0.001096 | 0.001046 |
| is_enum_test.test | RUN | 0.086071 | 0.215773 | 0.298722 | 0.001045 | 0.001215 | 0.001112 |
| is_empty_test.test | RUN | 0.094315 | 0.239680 | 0.325207 | 0.001032 | 0.001299 | 0.001199 |
| is_detected_test.test | RUN | 0.080773 | 0.202118 | 0.268139 | 0.001128 | 0.001110 | 0.001158 |
| is_detected_exact_test.test | RUN | 0.084636 | 0.202667 | 0.268836 | 0.001073 | 0.001049 | 0.001146 |
| is_destructible_test.test | RUN | 0.120968 | 0.390433 | 0.674087 | 0.001131 | 0.001198 | 0.001289 |
| is_default_constr_test.test | RUN | 0.127653 | 0.402103 | 0.682201 | 0.001247 | 0.001316 | 0.001168 |
| is_copy_constructible_test.test | RUN | 0.131128 | 0.418660 | 0.720135 | 0.001143 | 0.001204 | 0.001293 |
| is_copy_assignable_test.test | RUN | 0.128582 | 0.413485 | 0.710182 | 0.001200 | 0.001089 | 0.001250 |
| is_convertible_test.test | RUN | 0.127432 | 0.372561 | 0.592946 | 0.001224 | 0.001309 | 0.001253 |
| is_constructible_test.test | RUN | 0.103181 | 0.269886 | 0.422171 | 0.001125 | 0.001094 | 0.001232 |
| is_const_test.test | RUN | 0.093254 | 0.235590 | 0.339181 | 0.001256 | 0.001261 | 0.001284 |
| is_compound_test.test | RUN | 0.080882 | 0.209144 | 0.280778 | 0.001207 | 0.001023 | 0.001296 |
| is_complex_test.test | RUN | 0.118795 | 0.269396 | 0.380418 | 0.001087 | 0.001263 | 0.001287 |
| is_complete_test.test | RUN | 0.104577 | 0.280924 | 0.441721 | 0.001130 | 0.001077 | 0.001194 |
| is_class_test.test | RUN | 0.094523 | 0.251200 | 0.370683 | 0.001096 | 0.001112 | 0.001241 |
| is_bounded_array_test.test | RUN | 0.089461 | 0.223632 | 0.305657 | 0.001189 | 0.001453 | 0.001220 |
| is_base_of_test.test | RUN | 0.095549 | 0.250884 | 0.356073 | 0.001257 | 0.001322 | 0.001145 |
| is_base_and_derived_test.test | RUN | 0.093610 | 0.242119 | 0.344500 | 0.001065 | 0.001295 | 0.001192 |
| is_assignable_test.test | RUN | 0.113435 | 0.347431 | 0.546509 | 0.001150 | 0.001121 | 0.001383 |
| is_array_test.test | RUN | 0.091645 | 0.239459 | 0.349676 | 0.001233 | 0.001014 | 0.001133 |
| is_arithmetic_test.test | RUN | 0.112815 | 0.356408 | 0.534901 | 0.001087 | 0.001157 | 0.001102 |
| is_abstract_test.test | RUN | 0.215490 | 0.909940 | 2.035865 | 0.001255 | 0.001290 | 0.001184 |
| integral_constant_test.test | RUN | 0.012754 | 0.038964 | 0.041066 | 0.000482 | 0.000535 | 0.001207 |
| has_virtual_destructor_test.test | RUN | 0.097991 | 0.278534 | 0.431727 | 0.001232 | 0.001236 | 0.001251 |
| has_unary_plus_test.test | RUN | 0.195464 | 0.968937 | 1.467420 | 0.001302 | 0.001318 | 0.001320 |
| has_unary_minus_test.test | RUN | 0.190350 | 0.952321 | 1.426441 | 0.001217 | 0.001331 | 0.001214 |
| has_trivial_move_constructor_test.test | RUN | 0.131391 | 0.404845 | 0.685384 | 0.001077 | 0.001172 | 0.001288 |
| has_trivial_move_assign_test.test | RUN | 0.127629 | 0.397055 | 0.659044 | 0.001122 | 0.001200 | 0.001233 |
| has_trivial_destructor_test.test | RUN | 0.124622 | 0.408582 | 0.684347 | 0.001187 | 0.001133 | 0.001244 |
| has_trivial_copy_test.test | RUN | 0.130218 | 0.428272 | 0.693140 | 0.000955 | 0.001276 | 0.001354 |
| has_trivial_constr_test.test | RUN | 0.129056 | 0.440806 | 0.719279 | 0.001045 | 0.001383 | 0.001276 |
| has_trivial_assign_test.test | RUN | 0.129993 | 0.426485 | 0.696942 | 0.001174 | 0.001265 | 0.001220 |
| has_right_shift_test.test | RUN | 0.200204 | 0.778225 | 1.577984 | 0.001141 | 0.001323 | 0.001124 |
| has_right_shift_assign_test.test | RUN | 0.191596 | 0.733259 | 1.447444 | 0.000950 | 0.001201 | 0.001102 |
| has_prefix_classes3_test.test | RUN | 0.133153 | 0.440570 | 0.728985 | 0.001020 | 0.001368 | 0.001131 |
| has_prefix_classes2_test.test | RUN | 0.137425 | 0.436499 | 0.708319 | 0.000953 | 0.001042 | 0.001185 |
| has_prefix_classes1_test.test | RUN | 0.133662 | 0.445175 | 0.734723 | 0.001203 | 0.001269 | 0.001295 |
| has_prefix_classes0_test.test | RUN | 0.132629 | 0.451623 | 0.723313 | 0.001044 | 0.001274 | 0.001259 |
| has_pre_increment_test.test | RUN | 0.191846 | 0.938055 | 1.453701 | 0.001090 | 0.001089 | 0.001162 |
| has_pre_decrement_test.test | RUN | 0.190038 | 0.961271 | 1.464400 | 0.001039 | 0.001178 | 0.001328 |
| has_postfix_classes3_test.test | RUN | 0.137075 | 0.443758 | 0.746574 | 0.001061 | 0.001348 | 0.001236 |
| has_postfix_classes2_test.test | RUN | 0.132132 | 0.442637 | 0.728885 | 0.001166 | 0.000967 | 0.000851 |
| has_postfix_classes1_test.test | RUN | 0.135488 | 0.444211 | 0.756648 | 0.001121 | 0.001237 | 0.001175 |
| has_postfix_classes0_test.test | RUN | 0.137794 | 0.447293 | 0.733319 | 0.001022 | 0.001148 | 0.001128 |
| has_post_increment_test.test | RUN | 0.188191 | 0.964789 | 1.483641 | 0.001290 | 0.001149 | 0.001146 |
| has_post_decrement_test.test | RUN | 0.190055 | 0.944735 | 1.471991 | 0.001085 | 0.001130 | 0.001139 |
| has_plus_test.test | RUN | 0.193890 | 0.719020 | 1.502505 | 0.001095 | 0.001176 | 0.001259 |
| has_plus_assign_test.test | RUN | 0.198498 | 0.748036 | 1.501968 | 0.001043 | 0.001216 | 0.001110 |
| has_operator_new_test.test | RUN | 0.126855 | 0.392425 | 0.660426 | 0.001202 | 0.001171 | 0.001055 |
| has_nothrow_destructor_test.test | RUN | 0.128378 | 0.435218 | 0.712210 | 0.001115 | 0.001152 | 0.001179 |
| has_nothrow_copy_test.test | RUN | 0.124148 | 0.410822 | 0.670280 | 0.001167 | 0.001325 | 0.001160 |
| has_nothrow_constr_test.test | RUN | 0.120003 | 0.402084 | 0.667836 | 0.001026 | 0.001293 | 0.001083 |
| has_nothrow_assign_test.test | RUN | 0.119712 | 0.401899 | 0.665153 | 0.001107 | 0.001128 | 0.001103 |
| has_not_equal_to_test.test | RUN | 0.191749 | 0.976367 | 1.456297 | 0.001198 | 0.001278 | 0.001167 |
| has_negate_test.test | RUN | 0.187340 | 0.720194 | 1.416891 | 0.001206 | 0.001343 | 0.001235 |
| has_multiplies_test.test | RUN | 0.189950 | 0.752625 | 1.458670 | 0.001058 | 0.001183 | 0.001182 |
| has_multiplies_assign_test.test | RUN | 0.195103 | 0.737599 | 1.448602 | 0.001132 | 0.001194 | 0.001141 |
| has_modulus_test.test | RUN | 0.191010 | 0.748602 | 1.447435 | 0.001086 | 0.001137 | 0.001144 |
| has_modulus_assign_test.test | RUN | 0.191209 | 0.752006 | 1.473995 | 0.001121 | 0.001300 | 0.001385 |
| has_minus_test.test | RUN | 0.192450 | 0.760946 | 1.481632 | 0.001126 | 0.001161 | 0.001193 |
| has_minus_assign_test.test | RUN | 0.193946 | 0.753736 | 1.477534 | 0.001136 | 0.001343 | 0.001104 |
| has_logical_or_test.test | RUN | 0.187597 | 0.749601 | 1.469442 | 0.001137 | 0.001214 | 0.001152 |
| has_logical_not_test.test | RUN | 0.187523 | 0.724772 | 1.415973 | 0.001203 | 0.001446 | 0.001337 |
| has_logical_and_test.test | RUN | 0.193537 | 0.756214 | 1.447808 | 0.001133 | 0.001202 | 0.001166 |
| has_less_test.test | RUN | 0.191536 | 0.933724 | 1.461509 | 0.001127 | 0.001255 | 0.001056 |
| has_less_equal_test.test | RUN | 0.194216 | 0.924324 | 1.472626 | 0.001276 | 0.001360 | 0.001224 |
| has_left_shift_test.test | RUN | 0.209288 | 0.954160 | 1.857191 | 0.001147 | 0.001110 | 0.001089 |
| has_left_shift_assign_test.test | RUN | 0.193652 | 0.743024 | 1.440517 | 0.000997 | 0.001355 | 0.001271 |
| has_greater_test.test | RUN | 0.193939 | 0.929599 | 1.492780 | 0.001350 | 0.001303 | 0.001098 |
| has_greater_equal_test.test | RUN | 0.189782 | 0.973182 | 1.474055 | 0.001081 | 0.001257 | 0.001134 |
| has_equal_to_test.test | RUN | 0.186781 | 0.929966 | 1.471161 | 0.001106 | 0.001268 | 0.001291 |
| has_divides_test.test | RUN | 0.188285 | 0.750469 | 1.452849 | 0.000997 | 0.001093 | 0.001124 |
| has_divides_assign_test.test | RUN | 0.192285 | 0.736321 | 1.442628 | 0.001227 | 0.001365 | 0.001131 |
| has_dereference_test.test | RUN | 0.187980 | 0.735905 | 1.396088 | 0.001140 | 0.001279 | 0.001264 |
| has_complement_test.test | RUN | 0.184943 | 0.970962 | 1.456306 | 0.001126 | 0.001210 | 0.001306 |
| has_bit_xor_test.test | RUN | 0.186047 | 0.735725 | 1.458410 | 0.001126 | 0.001244 | 0.001261 |
| has_bit_xor_assign_test.test | RUN | 0.190202 | 0.737142 | 1.461362 | 0.001220 | 0.001120 | 0.001162 |
| has_bit_or_test.test | RUN | 0.188733 | 0.729127 | 1.459391 | 0.001141 | 0.001297 | 0.001281 |
| has_bit_or_assign_test.test | RUN | 0.187520 | 0.737841 | 1.468215 | 0.001132 | 0.001399 | 0.001338 |
| has_bit_and_test.test | RUN | 0.185197 | 0.726377 | 1.456524 | 0.001137 | 0.001217 | 0.001184 |
| has_bit_and_assign_test.test | RUN | 0.189039 | 0.736949 | 1.464478 | 0.001164 | 0.001215 | 0.001248 |
| has_binary_classes9_test.test | RUN | 0.207177 | 0.890733 | 1.663982 | 0.001240 | 0.001168 | 0.001175 |
| has_binary_classes8_test.test | RUN | 0.210737 | 0.904997 | 1.653669 | 0.001098 | 0.001252 | 0.001396 |
| has_binary_classes7_test.test | RUN | 0.205303 | 0.874897 | 1.660963 | 0.001229 | 0.001284 | 0.001192 |
| has_binary_classes6_test.test | RUN | 0.198179 | 0.863235 | 1.652933 | 0.001188 | 0.001239 | 0.001091 |
| has_binary_classes5_test.test | RUN | 0.207789 | 0.863172 | 1.676258 | 0.001235 | 0.001208 | 0.001266 |
| has_binary_classes4_test.test | RUN | 0.209625 | 0.892698 | 1.660893 | 0.001231 | 0.001310 | 0.001226 |
| has_binary_classes3_test.test | RUN | 0.211861 | 0.884631 | 1.668386 | 0.001137 | 0.001265 | 0.000921 |
| has_binary_classes2_test.test | RUN | 0.200281 | 0.910530 | 1.666297 | 0.001094 | 0.001321 | 0.001035 |
| has_binary_classes1_test.test | RUN | 0.209929 | 0.878814 | 1.620281 | 0.001072 | 0.001211 | 0.001166 |
| has_binary_classes0_test.test | RUN | 0.210403 | 0.897691 | 1.612580 | 0.001101 | 0.001154 | 0.001092 |
| function_traits_test.test | RUN | 0.090109 | 0.244744 | 0.346886 | 0.001211 | 0.001191 | 0.001152 |
| floating_point_promotion_test.test | RUN | 0.083682 | 0.231733 | 0.322264 | 0.001055 | 0.001270 | 0.001087 |
| extent_test.test | RUN | 0.088735 | 0.240032 | 0.345282 | 0.001068 | 0.001201 | 0.001154 |
| enable_if_test.test | RUN | 0.081640 | 0.199152 | 0.252696 | 0.000988 | 0.001024 | 0.001261 |
| disjunction_test.test | RUN | 0.085324 | 0.209619 | 0.287102 | 0.001075 | 0.001321 | 0.001295 |
| detected_test.test | RUN | 0.083481 | 0.197729 | 0.263878 | 0.001093 | 0.001290 | 0.001035 |
| detected_or_test.test | RUN | 0.087907 | 0.211301 | 0.270762 | 0.001067 | 0.001186 | 0.001113 |
| decay_test.test | RUN | 0.249116 | 0.790661 | 1.578502 | 0.001207 | 0.001222 | 0.001278 |
| cxx14_aliases_test.test | RUN | 0.140060 | 0.301210 | 0.444323 | 0.001196 | 0.001208 | 0.001039 |
| copy_reference_test.test | RUN | 0.088346 | 0.209739 | 0.277600 | 0.001005 | 0.001152 | 0.001239 |
| copy_cv_test.test | RUN | 0.089058 | 0.219640 | 0.301133 | 0.001049 | 0.001118 | 0.001099 |
| copy_cv_ref_test.test | RUN | 0.128779 | 0.367102 | 0.641056 | 0.001053 | 0.001184 | 0.001131 |
| conjunction_test.test | RUN | 0.085656 | 0.208848 | 0.290743 | 0.001124 | 0.001231 | 0.001180 |
| conditional_test.test | RUN | 0.086059 | 0.209923 | 0.277713 | 0.001041 | 0.001335 | 0.001151 |
| common_type_test.test | RUN | 0.118367 | 0.320031 | 0.538529 | 0.001179 | 0.001280 | 0.001019 |
| common_type_sfinae_test.test | RUN | 0.085355 | 0.201884 | 0.265894 | 0.001240 | 0.001302 | 0.001131 |
| common_type_sfinae2_test.test | RUN | 0.087924 | 0.209213 | 0.294584 | 0.001160 | 0.001308 | 0.001036 |
| common_type_6_test.test | RUN | 0.090810 | 0.213233 | 0.291044 | 0.001057 | 0.001154 | 0.001092 |
| common_type_5_test.test | RUN | 0.092899 | 0.212134 | 0.284028 | 0.001194 | 0.001195 | 0.001117 |
| common_type_4_test.test | RUN | 0.098301 | 0.239577 | 0.340362 | 0.001302 | 0.001215 | 0.001157 |
| common_type_3_test.test | RUN | 0.082761 | 0.193085 | 0.261686 | 0.001188 | 0.001166 | 0.001150 |
| common_type_2_test.test | RUN | 0.116105 | 0.318241 | 0.522393 | 0.001045 | 0.001338 | 0.001016 |
| alignment_of_test.test | RUN | 0.092683 | 0.255854 | 0.353477 | 0.001162 | 0.001286 | 0.001212 |
| alignment_of_a2_test.test | RUN | 0.093540 | 0.255304 | 0.348521 | 0.001179 | 0.001160 | 0.001012 |
| aligned_storage_test.test | RUN | 0.093981 | 0.248367 | 0.327128 | 0.001224 | 0.001197 | 0.001138 |
| aligned_storage_empy_test.test | RUN | 0.105779 | 0.273611 | 0.431215 | 0.001075 | 0.001198 | 0.001102 |
| aligned_storage_a2_test.test | RUN | 0.095437 | 0.248110 | 0.319773 | 0.001178 | 0.001392 | 0.001217 |
| add_volatile_test.test | RUN | 0.230459 | 0.712411 | 1.479396 | 0.001311 | 0.001181 | 0.001085 |
| add_rvalue_reference_test.test | RUN | 0.257733 | 0.790081 | 1.667595 | 0.001264 | 0.001240 | 0.001122 |
| add_reference_test.test | RUN | 0.249031 | 0.781175 | 1.666465 | 0.001145 | 0.001234 | 0.001163 |
| add_pointer_test.test | RUN | 0.152100 | 0.451329 | 0.873142 | 0.001147 | 0.001228 | 0.001183 |
| add_lvalue_reference_test.test | RUN | 0.244377 | 0.789595 | 1.675383 | 0.001151 | 0.001239 | 0.001207 |
| add_cv_test.test | RUN | 0.235498 | 0.723321 | 1.542851 | 0.001164 | 0.001258 | 0.001170 |
| add_const_test.test | RUN | 0.236171 | 0.717940 | 1.582342 | 0.001060 | 0.001175 | 0.001135 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.079874 | 0.194546 | 0.259985 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.082285 | 0.197463 | 0.267468 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.079989 | 0.190263 | 0.250438 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.079660 | 0.188199 | 0.247869 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.080250 | 0.183775 | 0.240880 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.080410 | 0.180931 | 0.230331 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.080840 | 0.193532 | 0.251017 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.081234 | 0.181658 | 0.244110 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.079783 | 0.183372 | 0.248631 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.080743 | 0.188422 | 0.249389 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.078390 | 0.191778 | 0.243743 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.080849 | 0.187504 | 0.246852 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.080447 | 0.187085 | 0.242846 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.080712 | 0.189649 | 0.246565 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.080454 | 0.191501 | 0.239104 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.079528 | 0.188713 | 0.244144 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.080019 | 0.188188 | 0.246027 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.081078 | 0.192121 | 0.243199 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.081405 | 0.190849 | 0.245084 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.079033 | 0.189833 | 0.245511 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.081992 | 0.188887 | 0.248692 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.080780 | 0.190280 | 0.241698 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.129458 | 0.415985 | 0.680826 | 0.001229 | 0.001220 | 0.001181 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.124452 | 0.405515 | 0.686465 | 0.001203 | 0.001254 | 0.001080 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.126021 | 0.416184 | 0.665782 | 0.000791 | 0.001050 | 0.001152 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.130811 | 0.399503 | 0.680264 | 0.000824 | 0.001179 | 0.000837 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.095497 | 0.269205 | 0.400822 | 0.000794 | 0.000877 | 0.000808 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.988×, 0.992× | 0.999× |
| clang | 1.021× | 1.022×, 1.020× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000763s | 0.000764s | 0.000770s | byte equality observed |
| add_cv_test.test | 10 | 0.000776s | 0.000786s | 0.000805s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000759s | 0.000759s | 0.000815s | byte equality observed |
| add_pointer_test.test | 10 | 0.000765s | 0.000771s | 0.000801s | byte equality observed |
| add_reference_test.test | 10 | 0.000755s | 0.000756s | 0.000790s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000757s | 0.000756s | 0.000785s | byte equality observed |
| add_volatile_test.test | 10 | 0.000762s | 0.000756s | 0.000787s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000807s | 0.000841s | 0.000815s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000772s | 0.000765s | 0.000793s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000818s | 0.000806s | 0.000823s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000769s | 0.000786s | 0.000781s | byte equality observed |
| alignment_of_test.test | 10 | 0.000752s | 0.000752s | 0.000760s | byte equality observed |
| common_type_2_test.test | 10 | 0.000772s | 0.000750s | 0.000769s | byte equality observed |
| common_type_3_test.test | 10 | 0.000757s | 0.000770s | 0.000775s | byte equality observed |
| common_type_4_test.test | 10 | 0.000769s | 0.000772s | 0.000737s | byte equality observed |
| common_type_5_test.test | 10 | 0.000784s | 0.000773s | 0.000767s | byte equality observed |
| common_type_6_test.test | 10 | 0.000791s | 0.000780s | 0.000767s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000780s | 0.000761s | 0.000780s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000775s | 0.000785s | 0.000772s | byte equality observed |
| common_type_test.test | 10 | 0.000771s | 0.000766s | 0.000766s | byte equality observed |
| conditional_test.test | 10 | 0.000770s | 0.000771s | 0.000795s | byte equality observed |
| conjunction_test.test | 10 | 0.000794s | 0.000765s | 0.000788s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000777s | 0.000770s | 0.000782s | byte equality observed |
| copy_cv_test.test | 10 | 0.000771s | 0.000749s | 0.000789s | byte equality observed |
| copy_reference_test.test | 10 | 0.000758s | 0.000744s | 0.000791s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000767s | 0.000750s | 0.000793s | byte equality observed |
| decay_test.test | 10 | 0.000780s | 0.000778s | 0.000802s | byte equality observed |
| detected_or_test.test | 10 | 0.000798s | 0.000775s | 0.000770s | byte equality observed |
| detected_test.test | 10 | 0.000802s | 0.000771s | 0.000801s | byte equality observed |
| disjunction_test.test | 10 | 0.000798s | 0.000758s | 0.000784s | byte equality observed |
| enable_if_test.test | 10 | 0.000796s | 0.000771s | 0.000794s | byte equality observed |
| extent_test.test | 10 | 0.000792s | 0.000774s | 0.000770s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000792s | 0.000763s | 0.000778s | byte equality observed |
| function_traits_test.test | 10 | 0.000776s | 0.000763s | 0.000784s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000765s | 0.000767s | 0.000789s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000785s | 0.000752s | 0.000756s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000781s | 0.000774s | 0.000753s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000772s | 0.000727s | 0.000750s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000779s | 0.000774s | 0.000772s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000781s | 0.000791s | 0.000763s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000780s | 0.000783s | 0.000775s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000799s | 0.000759s | 0.000780s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000801s | 0.000750s | 0.000773s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000787s | 0.000769s | 0.000771s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000797s | 0.000752s | 0.000762s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000784s | 0.000757s | 0.000771s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000796s | 0.000744s | 0.000775s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000761s | 0.000760s | 0.000757s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000781s | 0.000776s | 0.000754s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000792s | 0.000757s | 0.000765s | byte equality observed |
| has_complement_test.test | 10 | 0.000785s | 0.000757s | 0.000756s | byte equality observed |
| has_dereference_test.test | 10 | 0.000774s | 0.000763s | 0.000785s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000764s | 0.000776s | 0.000759s | byte equality observed |
| has_divides_test.test | 10 | 0.000771s | 0.000778s | 0.000774s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000777s | 0.000782s | 0.000735s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000774s | 0.000764s | 0.000777s | byte equality observed |
| has_greater_test.test | 10 | 0.000763s | 0.000780s | 0.000743s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000767s | 0.000784s | 0.000771s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000772s | 0.000725s | 0.000750s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000801s | 0.000764s | 0.000783s | byte equality observed |
| has_less_test.test | 10 | 0.000788s | 0.000769s | 0.000778s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000777s | 0.000789s | 0.000777s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000774s | 0.000781s | 0.000799s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000759s | 0.000757s | 0.000788s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000761s | 0.000754s | 0.000797s | byte equality observed |
| has_minus_test.test | 10 | 0.000764s | 0.000789s | 0.000768s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000775s | 0.000752s | 0.000794s | byte equality observed |
| has_modulus_test.test | 10 | 0.000757s | 0.000769s | 0.000760s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000763s | 0.000754s | 0.000737s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000754s | 0.000770s | 0.000765s | byte equality observed |
| has_negate_test.test | 10 | 0.000760s | 0.000757s | 0.000768s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000759s | 0.000770s | 0.000775s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000769s | 0.000756s | 0.000773s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000777s | 0.000796s | 0.000791s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000762s | 0.000754s | 0.000775s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000775s | 0.000765s | 0.000786s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000796s | 0.000753s | 0.000782s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000781s | 0.000759s | 0.000772s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000774s | 0.000763s | 0.000771s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000791s | 0.000779s | 0.000770s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000794s | 0.000766s | 0.000734s | byte equality observed |
| has_plus_test.test | 10 | 0.000779s | 0.000791s | 0.000761s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000763s | 0.000790s | 0.000765s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000766s | 0.000787s | 0.000778s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000775s | 0.000798s | 0.000790s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000777s | 0.000772s | 0.000771s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000774s | 0.000794s | 0.000749s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000763s | 0.000769s | 0.000763s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000770s | 0.000767s | 0.000761s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000771s | 0.000783s | 0.000766s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000772s | 0.000776s | 0.000770s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000767s | 0.000800s | 0.000762s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000769s | 0.000802s | 0.000753s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000769s | 0.000783s | 0.000779s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000775s | 0.000783s | 0.000800s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000770s | 0.000794s | 0.000777s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000827s | 0.000798s | 0.000806s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000812s | 0.000817s | 0.000809s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000812s | 0.000814s | 0.000816s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000766s | 0.000779s | 0.000787s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000760s | 0.000791s | 0.000797s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000773s | 0.000768s | 0.000775s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000767s | 0.000758s | 0.000755s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000782s | 0.000784s | 0.000769s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000772s | 0.000791s | 0.000765s | byte equality observed |
| integral_constant_test.test | 10 | 0.000364s | 0.000361s | 0.000754s | byte equality observed |
| is_abstract_test.test | 10 | 0.000764s | 0.000753s | 0.000779s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000778s | 0.000784s | 0.000768s | byte equality observed |
| is_array_test.test | 10 | 0.000787s | 0.000777s | 0.000755s | byte equality observed |
| is_assignable_test.test | 10 | 0.000772s | 0.000777s | 0.000763s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000765s | 0.000768s | 0.000762s | byte equality observed |
| is_base_of_test.test | 10 | 0.000776s | 0.000780s | 0.000777s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000791s | 0.000747s | 0.000771s | byte equality observed |
| is_class_test.test | 10 | 0.000792s | 0.000760s | 0.000792s | byte equality observed |
| is_complete_test.test | 10 | 0.000784s | 0.000788s | 0.000795s | byte equality observed |
| is_complex_test.test | 10 | 0.000765s | 0.000773s | 0.000754s | byte equality observed |
| is_compound_test.test | 10 | 0.000778s | 0.000788s | 0.000769s | byte equality observed |
| is_const_test.test | 10 | 0.000769s | 0.000777s | 0.000750s | byte equality observed |
| is_constructible_test.test | 10 | 0.000780s | 0.000774s | 0.000769s | byte equality observed |
| is_convertible_test.test | 10 | 0.000785s | 0.000786s | 0.000762s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000755s | 0.000764s | 0.000748s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000775s | 0.000754s | 0.000775s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000780s | 0.000764s | 0.000768s | byte equality observed |
| is_destructible_test.test | 10 | 0.000774s | 0.000759s | 0.000761s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000771s | 0.000770s | 0.000780s | byte equality observed |
| is_detected_test.test | 10 | 0.000786s | 0.000766s | 0.000777s | byte equality observed |
| is_empty_test.test | 10 | 0.000775s | 0.000754s | 0.000778s | byte equality observed |
| is_enum_test.test | 10 | 0.000780s | 0.000758s | 0.000779s | byte equality observed |
| is_final_test.test | 10 | 0.000776s | 0.000780s | 0.000777s | byte equality observed |
| is_float_test.test | 10 | 0.000795s | 0.000757s | 0.000783s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000781s | 0.000803s | 0.000748s | byte equality observed |
| is_function_test.test | 10 | 0.000771s | 0.000773s | 0.000765s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000775s | 0.000764s | 0.000796s | byte equality observed |
| is_integral_test.test | 10 | 0.000767s | 0.000775s | 0.000780s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000776s | 0.000774s | 0.000758s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000764s | 0.000776s | 0.000768s | byte equality observed |
| is_member_func_test.test | 10 | 0.000767s | 0.000761s | 0.000757s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000770s | 0.000756s | 0.000780s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000764s | 0.000767s | 0.000768s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000762s | 0.000764s | 0.000777s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000762s | 0.000787s | 0.000758s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000771s | 0.000758s | 0.000771s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000786s | 0.000757s | 0.000775s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000794s | 0.000785s | 0.000797s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000780s | 0.000810s | 0.000780s | byte equality observed |
| is_object_test.test | 10 | 0.000775s | 0.000799s | 0.000752s | byte equality observed |
| is_pod_test.test | 10 | 0.000791s | 0.000781s | 0.000775s | byte equality observed |
| is_pointer_test.test | 10 | 0.000762s | 0.000780s | 0.000777s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000766s | 0.000762s | 0.000771s | byte equality observed |
| is_reference_test.test | 10 | 0.000767s | 0.000765s | 0.000769s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000785s | 0.000760s | 0.000767s | byte equality observed |
| is_same_test.test | 10 | 0.000790s | 0.000767s | 0.000740s | byte equality observed |
| is_scalar_test.test | 10 | 0.000775s | 0.000763s | 0.000762s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000790s | 0.000775s | 0.000750s | byte equality observed |
| is_signed_test.test | 10 | 0.000791s | 0.000783s | 0.000775s | byte equality observed |
| is_stateless_test.test | 10 | 0.000781s | 0.000791s | 0.000792s | byte equality observed |
| is_swappable_test.test | 10 | 0.000781s | 0.000793s | 0.000752s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000794s | 0.000774s | 0.000763s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000783s | 0.000761s | 0.000796s | byte equality observed |
| is_union_test.test | 10 | 0.000771s | 0.000744s | 0.000796s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000771s | 0.000767s | 0.000794s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000766s | 0.000774s | 0.000774s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000773s | 0.000784s | 0.000771s | byte equality observed |
| is_void_test.test | 10 | 0.000776s | 0.000762s | 0.000774s | byte equality observed |
| is_volatile_test.test | 10 | 0.000789s | 0.000770s | 0.000772s | byte equality observed |
| make_signed_test.test | 10 | 0.000773s | 0.000761s | 0.000779s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000777s | 0.000763s | 0.000809s | byte equality observed |
| make_void_test.test | 10 | 0.000768s | 0.000761s | 0.000787s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000366s | 0.000364s | 0.000759s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000358s | 0.000373s | 0.000780s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000354s | 0.000358s | 0.000795s | byte equality observed |
| negation_test.test | 10 | 0.000771s | 0.000771s | 0.000749s | byte equality observed |
| promote_basic_test.test | 10 | 0.000359s | 0.000358s | 0.000790s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000369s | 0.000359s | 0.000774s | byte equality observed |
| promote_enum_test.test | 10 | 0.000362s | 0.000356s | 0.000769s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000363s | 0.000362s | 0.000775s | byte equality observed |
| rank_test.test | 10 | 0.000777s | 0.000758s | 0.000766s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000786s | 0.000781s | 0.000760s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000779s | 0.000728s | 0.000753s | byte equality observed |
| remove_const_test.test | 10 | 0.000764s | 0.000760s | 0.000762s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000774s | 0.000737s | 0.000770s | byte equality observed |
| remove_cv_test.test | 10 | 0.000771s | 0.000783s | 0.000776s | byte equality observed |
| remove_extent_test.test | 10 | 0.000782s | 0.000775s | 0.000793s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000792s | 0.000794s | 0.000742s | byte equality observed |
| remove_reference_test.test | 10 | 0.000797s | 0.000754s | 0.000754s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000778s | 0.000761s | 0.000757s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000772s | 0.000778s | 0.000763s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000773s | 0.000783s | 0.000763s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000775s | 0.000750s | 0.000762s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000794s | 0.000757s | 0.000785s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000810s | 0.000765s | 0.000767s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000793s | 0.000775s | 0.000751s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000784s | 0.000768s | 0.000749s | byte equality observed |
| type_identity_test.test | 10 | 0.000781s | 0.000769s | 0.000761s | byte equality observed |
| type_traits_test.test | 10 | 0.000366s | 0.000357s | 0.000749s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000833s | 0.000823s | 0.000827s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
