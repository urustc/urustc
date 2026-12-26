# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.101857 | 0.268921 | 0.380755 | 0.001105 | 0.001212 | 0.001249 |
| type_traits_test.test | RUN | 0.129608 | 0.281755 | 0.377753 | 0.000455 | 0.000456 | 0.001017 |
| type_identity_test.test | RUN | 0.289163 | 0.957903 | 1.996484 | 0.001333 | 0.001260 | 0.001236 |
| tricky_rvalue_test.test | RUN | 0.089836 | 0.216225 | 0.299960 | 0.001240 | 0.001271 | 0.001193 |
| tricky_partial_spec_test.test | RUN | 0.110693 | 0.312597 | 0.479155 | 0.001260 | 0.000896 | 0.001107 |
| tricky_is_enum_test.test | RUN | 0.089837 | 0.206497 | 0.275528 | 0.001176 | 0.001197 | 0.001162 |
| tricky_incomplete_type_test.test | RUN | 0.138884 | 0.322932 | 0.444009 | 0.001177 | 0.001152 | 0.001029 |
| tricky_function_type_test.test | RUN | 0.112047 | 0.339811 | 0.516547 | 0.001180 | 0.001258 | 0.001057 |
| tricky_add_pointer_test.test | RUN | 0.182666 | 0.567919 | 1.155712 | 0.001196 | 0.001258 | 0.001200 |
| tricky_abstract_type_test.test | RUN | 0.089759 | 0.211910 | 0.282935 | 0.001230 | 0.001073 | 0.001309 |
| remove_volatile_test.test | RUN | 0.248913 | 0.839195 | 1.769935 | 0.001209 | 0.001355 | 0.001169 |
| remove_reference_test.test | RUN | 0.258980 | 0.864935 | 1.856887 | 0.001268 | 0.001342 | 0.001154 |
| remove_pointer_test.test | RUN | 0.271492 | 0.908912 | 1.934458 | 0.001354 | 0.001209 | 0.001197 |
| remove_extent_test.test | RUN | 0.267541 | 0.885642 | 1.855694 | 0.001328 | 0.001317 | 0.001205 |
| remove_cv_test.test | RUN | 0.263624 | 0.882305 | 1.871349 | 0.001144 | 0.001410 | 0.001125 |
| remove_cv_ref_test.test | RUN | 0.603635 | 2.173049 | 4.549491 | 0.001239 | 0.001192 | 0.001324 |
| remove_const_test.test | RUN | 0.258369 | 0.823682 | 1.761491 | 0.001240 | 0.001300 | 0.001228 |
| remove_bounds_test.test | RUN | 0.265704 | 0.878608 | 1.875753 | 0.001202 | 0.001262 | 0.000931 |
| remove_all_extents_test.test | RUN | 0.265537 | 0.876730 | 1.882714 | 0.001242 | 0.001167 | 0.001076 |
| rank_test.test | RUN | 0.082404 | 0.222049 | 0.288219 | 0.001050 | 0.001202 | 0.001087 |
| promote_mpl_test.test | RUN | 0.076458 | 0.200780 | 0.209079 | 0.000486 | 0.000555 | 0.001011 |
| promote_enum_test.test | RUN | 0.015901 | 0.047642 | 0.049628 | 0.000482 | 0.000514 | 0.001112 |
| promote_enum_msvc_bug_test.test | RUN | 0.015064 | 0.037501 | 0.043206 | 0.000499 | 0.000480 | 0.001119 |
| promote_basic_test.test | RUN | 0.018244 | 0.054535 | 0.050263 | 0.000447 | 0.000494 | 0.001146 |
| negation_test.test | RUN | 0.085188 | 0.204136 | 0.256063 | 0.001249 | 0.001206 | 0.001077 |
| mpl_interop_test3.test | RUN | 0.069468 | 0.197970 | 0.196555 | 0.000461 | 0.000494 | 0.001047 |
| mpl_interop_test2.test | RUN | 0.024916 | 0.052590 | 0.052547 | 0.000475 | 0.000493 | 0.001046 |
| mpl_interop_test1.test | RUN | 0.012145 | 0.038447 | 0.035878 | 0.000439 | 0.000535 | 0.001098 |
| make_void_test.test | RUN | 0.091453 | 0.216015 | 0.295982 | 0.001096 | 0.001301 | 0.001165 |
| make_unsigned_test.test | RUN | 0.106108 | 0.285620 | 0.422242 | 0.001015 | 0.001410 | 0.001072 |
| make_signed_test.test | RUN | 0.105381 | 0.293333 | 0.403327 | 0.001094 | 0.001254 | 0.001048 |
| is_volatile_test.test | RUN | 0.092891 | 0.242953 | 0.341625 | 0.001181 | 0.001232 | 0.001314 |
| is_void_test.test | RUN | 0.090169 | 0.230763 | 0.309295 | 0.001335 | 0.001243 | 0.001139 |
| is_virtual_base_of_test.test | RUN | 0.104748 | 0.291077 | 0.437350 | 0.000886 | 0.001157 | 0.001152 |
| is_unsigned_test.test | RUN | 0.092167 | 0.239606 | 0.329214 | 0.001025 | 0.000965 | 0.001133 |
| is_unscoped_enum_test.test | RUN | 0.087136 | 0.214772 | 0.270785 | 0.001134 | 0.001228 | 0.001170 |
| is_union_test.test | RUN | 0.097499 | 0.269473 | 0.392558 | 0.001144 | 0.001223 | 0.001138 |
| is_unbounded_array_test.test | RUN | 0.090150 | 0.228856 | 0.314522 | 0.001072 | 0.001330 | 0.001269 |
| is_trivially_copyable_test.test | RUN | 0.146544 | 0.478970 | 0.779771 | 0.001123 | 0.000939 | 0.001115 |
| is_swappable_test.test | RUN | 0.119760 | 0.358990 | 0.579798 | 0.001129 | 0.001156 | 0.001167 |
| is_stateless_test.test | RUN | 0.134747 | 0.413634 | 0.656595 | 0.001239 | 0.001361 | 0.001265 |
| is_signed_test.test | RUN | 0.092746 | 0.241153 | 0.329590 | 0.001344 | 0.001454 | 0.001233 |
| is_scoped_enum_test.test | RUN | 0.087534 | 0.212400 | 0.282311 | 0.001257 | 0.001290 | 0.001146 |
| is_scalar_test.test | RUN | 0.118910 | 0.370140 | 0.570571 | 0.001116 | 0.001368 | 0.001244 |
| is_same_test.test | RUN | 0.087830 | 0.219879 | 0.304195 | 0.001190 | 0.001296 | 0.001093 |
| is_rvalue_reference_test.test | RUN | 0.093590 | 0.252295 | 0.354659 | 0.001119 | 0.001316 | 0.001105 |
| is_reference_test.test | RUN | 0.094211 | 0.254340 | 0.360324 | 0.001193 | 0.001221 | 0.001069 |
| is_polymorphic_test.test | RUN | 0.101513 | 0.268635 | 0.381998 | 0.001139 | 0.001371 | 0.001265 |
| is_pointer_test.test | RUN | 0.095529 | 0.260933 | 0.376847 | 0.001353 | 0.001184 | 0.001052 |
| is_pod_test.test | RUN | 0.127730 | 0.419360 | 0.673005 | 0.001352 | 0.001224 | 0.001206 |
| is_object_test.test | RUN | 0.088536 | 0.222773 | 0.288068 | 0.001114 | 0.000917 | 0.001060 |
| is_nothrow_swappable_test.test | RUN | 0.128160 | 0.393412 | 0.659234 | 0.001238 | 0.001184 | 0.001241 |
| is_nothrow_move_constructible_test.test | RUN | 0.126272 | 0.405354 | 0.657944 | 0.001366 | 0.001049 | 0.001430 |
| is_nothrow_move_assignable_test.test | RUN | 0.127471 | 0.410212 | 0.641529 | 0.001140 | 0.001259 | 0.001110 |
| is_noncopyable_test.test | RUN | 0.090317 | 0.223172 | 0.300201 | 0.001298 | 0.001078 | 0.001200 |
| is_member_pointer_test.test | RUN | 0.091195 | 0.225807 | 0.307830 | 0.001105 | 0.001444 | 0.001246 |
| is_member_obj_test.test | RUN | 0.091986 | 0.228832 | 0.317730 | 0.001328 | 0.001302 | 0.001153 |
| is_member_func_test.test | RUN | 0.094126 | 0.243782 | 0.340446 | 0.001284 | 0.001198 | 0.001158 |
| is_lvalue_reference_test.test | RUN | 0.094325 | 0.255598 | 0.372527 | 0.001246 | 0.001134 | 0.001224 |
| is_list_constructible_test.test | RUN | 0.111239 | 0.299562 | 0.408846 | 0.001056 | 0.001404 | 0.001144 |
| is_integral_test.test | RUN | 0.114037 | 0.345715 | 0.556188 | 0.001290 | 0.001077 | 0.001063 |
| is_fundamental_test.test | RUN | 0.115324 | 0.360581 | 0.571457 | 0.001185 | 0.001133 | 0.001128 |
| is_function_test.test | RUN | 0.089215 | 0.238129 | 0.332816 | 0.001083 | 0.001180 | 0.001174 |
| is_floating_point_test.test | RUN | 0.096651 | 0.256698 | 0.366417 | 0.001210 | 0.001066 | 0.001094 |
| is_float_test.test | RUN | 0.095485 | 0.255521 | 0.384113 | 0.001122 | 0.001130 | 0.001053 |
| is_final_test.test | RUN | 0.095724 | 0.265150 | 0.388259 | 0.001130 | 0.001123 | 0.001026 |
| is_enum_test.test | RUN | 0.087487 | 0.219628 | 0.290922 | 0.001240 | 0.001136 | 0.001071 |
| is_empty_test.test | RUN | 0.095398 | 0.238181 | 0.332972 | 0.001094 | 0.001257 | 0.001054 |
| is_detected_test.test | RUN | 0.085849 | 0.203729 | 0.270654 | 0.001282 | 0.001409 | 0.001243 |
| is_detected_exact_test.test | RUN | 0.085375 | 0.211779 | 0.269882 | 0.001166 | 0.001098 | 0.001135 |
| is_destructible_test.test | RUN | 0.125334 | 0.392173 | 0.638705 | 0.001076 | 0.001223 | 0.001262 |
| is_default_constr_test.test | RUN | 0.129250 | 0.407212 | 0.663490 | 0.001183 | 0.001204 | 0.001259 |
| is_copy_constructible_test.test | RUN | 0.132370 | 0.429522 | 0.690953 | 0.000975 | 0.001186 | 0.001205 |
| is_copy_assignable_test.test | RUN | 0.132112 | 0.424944 | 0.712519 | 0.001024 | 0.001153 | 0.001107 |
| is_convertible_test.test | RUN | 0.121970 | 0.378761 | 0.574856 | 0.001263 | 0.001342 | 0.001144 |
| is_constructible_test.test | RUN | 0.103612 | 0.278493 | 0.401059 | 0.001087 | 0.001272 | 0.001113 |
| is_const_test.test | RUN | 0.090435 | 0.237719 | 0.333829 | 0.001242 | 0.001117 | 0.001066 |
| is_compound_test.test | RUN | 0.085547 | 0.212631 | 0.272256 | 0.001196 | 0.001011 | 0.001059 |
| is_complex_test.test | RUN | 0.114061 | 0.276943 | 0.378208 | 0.001167 | 0.001252 | 0.001158 |
| is_complete_test.test | RUN | 0.103021 | 0.282642 | 0.426336 | 0.001132 | 0.001043 | 0.001106 |
| is_class_test.test | RUN | 0.094798 | 0.253138 | 0.350992 | 0.001069 | 0.001096 | 0.001065 |
| is_bounded_array_test.test | RUN | 0.089274 | 0.229173 | 0.305539 | 0.001264 | 0.001196 | 0.001076 |
| is_base_of_test.test | RUN | 0.095377 | 0.250080 | 0.352797 | 0.001267 | 0.001276 | 0.001178 |
| is_base_and_derived_test.test | RUN | 0.093164 | 0.247154 | 0.343976 | 0.001070 | 0.001164 | 0.001097 |
| is_assignable_test.test | RUN | 0.114704 | 0.351963 | 0.537195 | 0.001064 | 0.001095 | 0.001147 |
| is_array_test.test | RUN | 0.092431 | 0.242685 | 0.333398 | 0.001277 | 0.001105 | 0.001163 |
| is_arithmetic_test.test | RUN | 0.114246 | 0.347827 | 0.533052 | 0.001299 | 0.001343 | 0.001228 |
| is_abstract_test.test | RUN | 0.213783 | 0.931418 | 2.004433 | 0.001190 | 0.001263 | 0.001222 |
| integral_constant_test.test | RUN | 0.013616 | 0.037930 | 0.040694 | 0.000556 | 0.000512 | 0.001105 |
| has_virtual_destructor_test.test | RUN | 0.100131 | 0.274533 | 0.422274 | 0.001257 | 0.001323 | 0.001107 |
| has_unary_plus_test.test | RUN | 0.198533 | 0.980539 | 1.469603 | 0.001336 | 0.001333 | 0.001302 |
| has_unary_minus_test.test | RUN | 0.196422 | 0.956478 | 1.450638 | 0.001218 | 0.001301 | 0.001135 |
| has_trivial_move_constructor_test.test | RUN | 0.130447 | 0.423637 | 0.664953 | 0.000983 | 0.001119 | 0.001233 |
| has_trivial_move_assign_test.test | RUN | 0.128496 | 0.406280 | 0.658728 | 0.001197 | 0.001241 | 0.001301 |
| has_trivial_destructor_test.test | RUN | 0.127806 | 0.404509 | 0.693316 | 0.001283 | 0.001206 | 0.001344 |
| has_trivial_copy_test.test | RUN | 0.133267 | 0.443438 | 0.707511 | 0.001176 | 0.001381 | 0.001164 |
| has_trivial_constr_test.test | RUN | 0.133805 | 0.430921 | 0.706104 | 0.001135 | 0.001287 | 0.001217 |
| has_trivial_assign_test.test | RUN | 0.135686 | 0.431659 | 0.683566 | 0.001256 | 0.001169 | 0.001179 |
| has_right_shift_test.test | RUN | 0.201875 | 0.794675 | 1.596889 | 0.001051 | 0.001276 | 0.001267 |
| has_right_shift_assign_test.test | RUN | 0.197564 | 0.758611 | 1.471511 | 0.001144 | 0.001181 | 0.001047 |
| has_prefix_classes3_test.test | RUN | 0.140399 | 0.456400 | 0.717854 | 0.000977 | 0.001246 | 0.001162 |
| has_prefix_classes2_test.test | RUN | 0.141350 | 0.446868 | 0.707302 | 0.001145 | 0.001128 | 0.001277 |
| has_prefix_classes1_test.test | RUN | 0.138215 | 0.447754 | 0.725188 | 0.001021 | 0.001190 | 0.001153 |
| has_prefix_classes0_test.test | RUN | 0.138397 | 0.444151 | 0.716306 | 0.001029 | 0.001154 | 0.001275 |
| has_pre_increment_test.test | RUN | 0.196453 | 0.967295 | 1.480721 | 0.001255 | 0.001150 | 0.001090 |
| has_pre_decrement_test.test | RUN | 0.195373 | 0.970465 | 1.479683 | 0.001181 | 0.001087 | 0.001023 |
| has_postfix_classes3_test.test | RUN | 0.132874 | 0.454341 | 0.737687 | 0.001233 | 0.001193 | 0.001249 |
| has_postfix_classes2_test.test | RUN | 0.135893 | 0.451422 | 0.711504 | 0.001188 | 0.001129 | 0.001163 |
| has_postfix_classes1_test.test | RUN | 0.144313 | 0.457522 | 0.730165 | 0.001178 | 0.001266 | 0.001227 |
| has_postfix_classes0_test.test | RUN | 0.142785 | 0.451275 | 0.717125 | 0.001222 | 0.001146 | 0.001117 |
| has_post_increment_test.test | RUN | 0.196897 | 0.947166 | 1.487672 | 0.001174 | 0.001302 | 0.001231 |
| has_post_decrement_test.test | RUN | 0.197208 | 0.959911 | 1.484787 | 0.001197 | 0.001104 | 0.001024 |
| has_plus_test.test | RUN | 0.197940 | 0.736922 | 1.480686 | 0.001241 | 0.001331 | 0.001210 |
| has_plus_assign_test.test | RUN | 0.201860 | 0.744417 | 1.470747 | 0.001266 | 0.001088 | 0.001178 |
| has_operator_new_test.test | RUN | 0.130448 | 0.391314 | 0.662753 | 0.001231 | 0.001309 | 0.001095 |
| has_nothrow_destructor_test.test | RUN | 0.133924 | 0.418844 | 0.726360 | 0.001263 | 0.001168 | 0.001094 |
| has_nothrow_copy_test.test | RUN | 0.130615 | 0.413308 | 0.691363 | 0.001170 | 0.001182 | 0.001094 |
| has_nothrow_constr_test.test | RUN | 0.125380 | 0.405771 | 0.658082 | 0.001160 | 0.001230 | 0.001045 |
| has_nothrow_assign_test.test | RUN | 0.127710 | 0.405622 | 0.666548 | 0.001171 | 0.001298 | 0.001084 |
| has_not_equal_to_test.test | RUN | 0.198579 | 0.960720 | 1.468377 | 0.001390 | 0.001345 | 0.001162 |
| has_negate_test.test | RUN | 0.192275 | 0.729035 | 1.409142 | 0.001153 | 0.001207 | 0.001214 |
| has_multiplies_test.test | RUN | 0.197159 | 0.757016 | 1.444510 | 0.001111 | 0.001219 | 0.001155 |
| has_multiplies_assign_test.test | RUN | 0.198983 | 0.746323 | 1.416296 | 0.001202 | 0.001330 | 0.001077 |
| has_modulus_test.test | RUN | 0.196395 | 0.748332 | 1.425601 | 0.001258 | 0.000932 | 0.001153 |
| has_modulus_assign_test.test | RUN | 0.199271 | 0.750209 | 1.480061 | 0.001141 | 0.001262 | 0.001173 |
| has_minus_test.test | RUN | 0.199342 | 0.773647 | 1.471055 | 0.001203 | 0.001191 | 0.001080 |
| has_minus_assign_test.test | RUN | 0.201298 | 0.755031 | 1.454416 | 0.001226 | 0.001188 | 0.001066 |
| has_logical_or_test.test | RUN | 0.197106 | 0.762281 | 1.443134 | 0.001426 | 0.001338 | 0.001223 |
| has_logical_not_test.test | RUN | 0.193328 | 0.737251 | 1.451472 | 0.001282 | 0.001065 | 0.001237 |
| has_logical_and_test.test | RUN | 0.197590 | 0.765486 | 1.425797 | 0.001212 | 0.001183 | 0.001057 |
| has_less_test.test | RUN | 0.199407 | 0.957939 | 1.486787 | 0.001308 | 0.001285 | 0.001116 |
| has_less_equal_test.test | RUN | 0.199298 | 0.954110 | 1.447877 | 0.000929 | 0.001184 | 0.001101 |
| has_left_shift_test.test | RUN | 0.216770 | 0.954381 | 1.857353 | 0.001042 | 0.001084 | 0.001078 |
| has_left_shift_assign_test.test | RUN | 0.193647 | 0.739792 | 1.414178 | 0.001168 | 0.001273 | 0.001199 |
| has_greater_test.test | RUN | 0.198356 | 0.948090 | 1.466453 | 0.001369 | 0.001230 | 0.000765 |
| has_greater_equal_test.test | RUN | 0.199096 | 0.946089 | 1.445724 | 0.001138 | 0.001189 | 0.001154 |
| has_equal_to_test.test | RUN | 0.196981 | 0.955531 | 1.434555 | 0.001231 | 0.001239 | 0.001102 |
| has_divides_test.test | RUN | 0.196805 | 0.744520 | 1.483642 | 0.001092 | 0.001369 | 0.001072 |
| has_divides_assign_test.test | RUN | 0.196318 | 0.734544 | 1.476927 | 0.001223 | 0.001232 | 0.001035 |
| has_dereference_test.test | RUN | 0.195214 | 0.729817 | 1.355369 | 0.001167 | 0.001316 | 0.001097 |
| has_complement_test.test | RUN | 0.193321 | 0.981975 | 1.488318 | 0.001292 | 0.001192 | 0.001150 |
| has_bit_xor_test.test | RUN | 0.193882 | 0.752876 | 1.423815 | 0.001090 | 0.001229 | 0.001145 |
| has_bit_xor_assign_test.test | RUN | 0.201189 | 0.731574 | 1.490110 | 0.001160 | 0.001276 | 0.001230 |
| has_bit_or_test.test | RUN | 0.193499 | 0.752379 | 1.420099 | 0.001206 | 0.001256 | 0.001161 |
| has_bit_or_assign_test.test | RUN | 0.197323 | 0.751847 | 1.489219 | 0.001256 | 0.001390 | 0.001239 |
| has_bit_and_test.test | RUN | 0.198156 | 0.744272 | 1.469293 | 0.001020 | 0.001313 | 0.001165 |
| has_bit_and_assign_test.test | RUN | 0.193169 | 0.739274 | 1.447612 | 0.001278 | 0.001222 | 0.001031 |
| has_binary_classes9_test.test | RUN | 0.214629 | 0.906349 | 1.669735 | 0.001251 | 0.001261 | 0.001238 |
| has_binary_classes8_test.test | RUN | 0.210687 | 0.911102 | 1.699792 | 0.000984 | 0.001221 | 0.001089 |
| has_binary_classes7_test.test | RUN | 0.206831 | 0.898383 | 1.690151 | 0.000976 | 0.001221 | 0.000982 |
| has_binary_classes6_test.test | RUN | 0.210617 | 0.860733 | 1.662620 | 0.001267 | 0.001208 | 0.001047 |
| has_binary_classes5_test.test | RUN | 0.210327 | 0.893373 | 1.647154 | 0.001232 | 0.001237 | 0.001202 |
| has_binary_classes4_test.test | RUN | 0.210491 | 0.904008 | 1.677478 | 0.001122 | 0.001205 | 0.001236 |
| has_binary_classes3_test.test | RUN | 0.207989 | 0.907345 | 1.640539 | 0.001166 | 0.001255 | 0.001164 |
| has_binary_classes2_test.test | RUN | 0.215320 | 0.912889 | 1.657662 | 0.001202 | 0.001321 | 0.001083 |
| has_binary_classes1_test.test | RUN | 0.209172 | 0.892766 | 1.643820 | 0.001059 | 0.001239 | 0.001118 |
| has_binary_classes0_test.test | RUN | 0.215317 | 0.906649 | 1.636370 | 0.001214 | 0.001294 | 0.001218 |
| function_traits_test.test | RUN | 0.094788 | 0.245480 | 0.342489 | 0.001313 | 0.001311 | 0.001246 |
| floating_point_promotion_test.test | RUN | 0.095138 | 0.235918 | 0.321541 | 0.001249 | 0.001055 | 0.001043 |
| extent_test.test | RUN | 0.092575 | 0.235574 | 0.336377 | 0.001255 | 0.001384 | 0.001200 |
| enable_if_test.test | RUN | 0.085546 | 0.206180 | 0.265271 | 0.001090 | 0.001228 | 0.001131 |
| disjunction_test.test | RUN | 0.088422 | 0.215095 | 0.286791 | 0.001267 | 0.001396 | 0.001072 |
| detected_test.test | RUN | 0.086626 | 0.198142 | 0.259607 | 0.001168 | 0.000890 | 0.001182 |
| detected_or_test.test | RUN | 0.091176 | 0.214492 | 0.280434 | 0.001196 | 0.001199 | 0.000974 |
| decay_test.test | RUN | 0.250555 | 0.814224 | 1.587753 | 0.001135 | 0.001141 | 0.001080 |
| cxx14_aliases_test.test | RUN | 0.141087 | 0.304696 | 0.431466 | 0.001258 | 0.001111 | 0.001059 |
| copy_reference_test.test | RUN | 0.088234 | 0.209070 | 0.278144 | 0.001173 | 0.001164 | 0.001186 |
| copy_cv_test.test | RUN | 0.095612 | 0.224556 | 0.311539 | 0.001188 | 0.001233 | 0.001121 |
| copy_cv_ref_test.test | RUN | 0.131935 | 0.370779 | 0.642026 | 0.001040 | 0.001318 | 0.001025 |
| conjunction_test.test | RUN | 0.087925 | 0.212850 | 0.289418 | 0.001234 | 0.001268 | 0.001136 |
| conditional_test.test | RUN | 0.087290 | 0.206408 | 0.281202 | 0.001125 | 0.001274 | 0.001194 |
| common_type_test.test | RUN | 0.122008 | 0.323425 | 0.527238 | 0.001125 | 0.001365 | 0.001085 |
| common_type_sfinae_test.test | RUN | 0.085641 | 0.199189 | 0.263274 | 0.001294 | 0.001509 | 0.001145 |
| common_type_sfinae2_test.test | RUN | 0.089117 | 0.212114 | 0.280884 | 0.001434 | 0.001141 | 0.001142 |
| common_type_6_test.test | RUN | 0.091838 | 0.212141 | 0.295039 | 0.001143 | 0.001297 | 0.001178 |
| common_type_5_test.test | RUN | 0.092278 | 0.216712 | 0.289928 | 0.001264 | 0.001354 | 0.000963 |
| common_type_4_test.test | RUN | 0.097864 | 0.234570 | 0.329571 | 0.001205 | 0.001185 | 0.001026 |
| common_type_3_test.test | RUN | 0.085870 | 0.195910 | 0.256194 | 0.001323 | 0.001103 | 0.001198 |
| common_type_2_test.test | RUN | 0.121030 | 0.315529 | 0.523533 | 0.001158 | 0.001153 | 0.000993 |
| alignment_of_test.test | RUN | 0.097071 | 0.258959 | 0.355312 | 0.001255 | 0.001226 | 0.001049 |
| alignment_of_a2_test.test | RUN | 0.094188 | 0.253567 | 0.344781 | 0.001332 | 0.001202 | 0.001211 |
| aligned_storage_test.test | RUN | 0.096884 | 0.252301 | 0.325013 | 0.001305 | 0.001120 | 0.001139 |
| aligned_storage_empy_test.test | RUN | 0.109438 | 0.277491 | 0.437749 | 0.001143 | 0.001231 | 0.001151 |
| aligned_storage_a2_test.test | RUN | 0.099149 | 0.251697 | 0.321898 | 0.001215 | 0.001342 | 0.001199 |
| add_volatile_test.test | RUN | 0.229881 | 0.719725 | 1.467050 | 0.001340 | 0.001228 | 0.001134 |
| add_rvalue_reference_test.test | RUN | 0.259130 | 0.810183 | 1.688945 | 0.001231 | 0.001345 | 0.001167 |
| add_reference_test.test | RUN | 0.249872 | 0.789167 | 1.686791 | 0.001124 | 0.001399 | 0.001248 |
| add_pointer_test.test | RUN | 0.155857 | 0.452513 | 0.884899 | 0.001104 | 0.001155 | 0.001229 |
| add_lvalue_reference_test.test | RUN | 0.251254 | 0.791353 | 1.668069 | 0.001282 | 0.001279 | 0.001125 |
| add_cv_test.test | RUN | 0.237096 | 0.750508 | 1.577996 | 0.001180 | 0.001223 | 0.001068 |
| add_const_test.test | RUN | 0.239745 | 0.761021 | 1.583606 | 0.001056 | 0.001243 | 0.001097 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.081458 | 0.197407 | 0.259299 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.086754 | 0.201738 | 0.265864 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.081241 | 0.192841 | 0.252377 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.082444 | 0.192409 | 0.252690 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.081732 | 0.191576 | 0.250942 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.081786 | 0.192428 | 0.237842 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.080407 | 0.194889 | 0.251090 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.080487 | 0.192809 | 0.246432 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.083394 | 0.192042 | 0.247680 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.082191 | 0.194159 | 0.245317 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.081199 | 0.188631 | 0.251594 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.082344 | 0.195389 | 0.248354 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.082607 | 0.192755 | 0.249715 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.082794 | 0.193095 | 0.243280 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.080938 | 0.194216 | 0.246905 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.081543 | 0.193019 | 0.248714 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.082265 | 0.190963 | 0.247543 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.083333 | 0.197463 | 0.245680 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.081778 | 0.190687 | 0.248488 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.081267 | 0.193738 | 0.249887 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.081932 | 0.191374 | 0.249070 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.082726 | 0.191780 | 0.244822 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.130615 | 0.415988 | 0.681363 | 0.001389 | 0.001375 | 0.001111 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.126577 | 0.415613 | 0.671785 | 0.001381 | 0.001395 | 0.000977 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.128546 | 0.420535 | 0.686766 | 0.000885 | 0.001430 | 0.001079 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.130031 | 0.414508 | 0.669656 | 0.000807 | 0.000867 | 0.000813 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.093021 | 0.301603 | 0.379361 | 0.000905 | 0.000927 | 0.000867 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 1.003×, 0.991× | 1.002× |
| clang | 1.023× | 1.024×, 1.023× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000783s | 0.000760s | 0.000775s | byte equality observed |
| add_cv_test.test | 10 | 0.000807s | 0.000806s | 0.000784s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000794s | 0.000811s | 0.000786s | byte equality observed |
| add_pointer_test.test | 10 | 0.000814s | 0.000790s | 0.000771s | byte equality observed |
| add_reference_test.test | 10 | 0.000818s | 0.000776s | 0.000806s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000784s | 0.000815s | 0.000771s | byte equality observed |
| add_volatile_test.test | 10 | 0.000794s | 0.000825s | 0.000788s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000837s | 0.000830s | 0.000827s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000805s | 0.000790s | 0.000779s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000823s | 0.000832s | 0.000824s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000803s | 0.000793s | 0.000764s | byte equality observed |
| alignment_of_test.test | 10 | 0.000791s | 0.000786s | 0.000803s | byte equality observed |
| common_type_2_test.test | 10 | 0.000774s | 0.000790s | 0.000817s | byte equality observed |
| common_type_3_test.test | 10 | 0.000818s | 0.000798s | 0.000785s | byte equality observed |
| common_type_4_test.test | 10 | 0.000807s | 0.000807s | 0.000786s | byte equality observed |
| common_type_5_test.test | 10 | 0.000794s | 0.000804s | 0.000774s | byte equality observed |
| common_type_6_test.test | 10 | 0.000789s | 0.000777s | 0.000788s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000770s | 0.000778s | 0.000774s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000770s | 0.000752s | 0.000764s | byte equality observed |
| common_type_test.test | 10 | 0.000799s | 0.000803s | 0.000768s | byte equality observed |
| conditional_test.test | 10 | 0.000781s | 0.000807s | 0.000754s | byte equality observed |
| conjunction_test.test | 10 | 0.000776s | 0.000825s | 0.000773s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000782s | 0.000815s | 0.000751s | byte equality observed |
| copy_cv_test.test | 10 | 0.000797s | 0.000833s | 0.000755s | byte equality observed |
| copy_reference_test.test | 10 | 0.000804s | 0.000816s | 0.000758s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000797s | 0.000786s | 0.000797s | byte equality observed |
| decay_test.test | 10 | 0.000802s | 0.000819s | 0.000794s | byte equality observed |
| detected_or_test.test | 10 | 0.000797s | 0.000752s | 0.000812s | byte equality observed |
| detected_test.test | 10 | 0.000791s | 0.000782s | 0.000801s | byte equality observed |
| disjunction_test.test | 10 | 0.000768s | 0.000780s | 0.000814s | byte equality observed |
| enable_if_test.test | 10 | 0.000792s | 0.000775s | 0.000829s | byte equality observed |
| extent_test.test | 10 | 0.000794s | 0.000773s | 0.000775s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000772s | 0.000799s | 0.000783s | byte equality observed |
| function_traits_test.test | 10 | 0.000782s | 0.000778s | 0.000797s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000797s | 0.000804s | 0.000811s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000779s | 0.000803s | 0.000795s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000774s | 0.000782s | 0.000777s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000800s | 0.000804s | 0.000793s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000792s | 0.000795s | 0.000791s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000800s | 0.000819s | 0.000779s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000804s | 0.000826s | 0.000806s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000812s | 0.000812s | 0.000785s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000809s | 0.000785s | 0.000813s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000796s | 0.000780s | 0.000785s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000798s | 0.000810s | 0.000763s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000804s | 0.000780s | 0.000773s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000801s | 0.000782s | 0.000786s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000766s | 0.000807s | 0.000769s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000767s | 0.000800s | 0.000794s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000786s | 0.000784s | 0.000781s | byte equality observed |
| has_complement_test.test | 10 | 0.000780s | 0.000800s | 0.000806s | byte equality observed |
| has_dereference_test.test | 10 | 0.000784s | 0.000801s | 0.000810s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000831s | 0.000789s | 0.000787s | byte equality observed |
| has_divides_test.test | 10 | 0.000801s | 0.000775s | 0.000811s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000821s | 0.000767s | 0.000784s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000802s | 0.000767s | 0.000802s | byte equality observed |
| has_greater_test.test | 10 | 0.000799s | 0.000763s | 0.000767s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000791s | 0.000801s | 0.000789s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000784s | 0.000825s | 0.000811s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000776s | 0.000785s | 0.000777s | byte equality observed |
| has_less_test.test | 10 | 0.000776s | 0.000801s | 0.000782s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000779s | 0.000805s | 0.000764s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000781s | 0.000814s | 0.000777s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000786s | 0.000789s | 0.000790s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000784s | 0.000762s | 0.000766s | byte equality observed |
| has_minus_test.test | 10 | 0.000791s | 0.000779s | 0.000779s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000791s | 0.000786s | 0.000777s | byte equality observed |
| has_modulus_test.test | 10 | 0.000807s | 0.000786s | 0.000781s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000778s | 0.000800s | 0.000764s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000789s | 0.000795s | 0.000794s | byte equality observed |
| has_negate_test.test | 10 | 0.000787s | 0.000788s | 0.000780s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000788s | 0.000802s | 0.000796s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000790s | 0.000812s | 0.000768s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000815s | 0.000821s | 0.000771s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000796s | 0.000789s | 0.000783s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000798s | 0.000796s | 0.000783s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000790s | 0.000806s | 0.000798s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000788s | 0.000809s | 0.000801s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000785s | 0.000809s | 0.000771s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000800s | 0.000771s | 0.000755s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000796s | 0.000796s | 0.000774s | byte equality observed |
| has_plus_test.test | 10 | 0.000801s | 0.000798s | 0.000796s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000800s | 0.000797s | 0.000769s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000779s | 0.000807s | 0.000795s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000768s | 0.000781s | 0.000789s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000791s | 0.000794s | 0.000795s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000810s | 0.000823s | 0.000787s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000800s | 0.000814s | 0.000766s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000797s | 0.000773s | 0.000748s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000798s | 0.000768s | 0.000747s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000770s | 0.000782s | 0.000785s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000791s | 0.000808s | 0.000793s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000801s | 0.000774s | 0.000761s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000791s | 0.000779s | 0.000775s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000796s | 0.000787s | 0.000745s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000811s | 0.000793s | 0.000826s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000806s | 0.000806s | 0.000813s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000812s | 0.000844s | 0.000805s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000842s | 0.000821s | 0.000837s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000773s | 0.000787s | 0.000792s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000781s | 0.000797s | 0.000799s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000815s | 0.000778s | 0.000795s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000812s | 0.000777s | 0.000799s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000799s | 0.000776s | 0.000773s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000797s | 0.000781s | 0.000780s | byte equality observed |
| integral_constant_test.test | 10 | 0.000369s | 0.000378s | 0.000762s | byte equality observed |
| is_abstract_test.test | 10 | 0.000771s | 0.000787s | 0.000797s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000775s | 0.000806s | 0.000776s | byte equality observed |
| is_array_test.test | 10 | 0.000795s | 0.000796s | 0.000780s | byte equality observed |
| is_assignable_test.test | 10 | 0.000787s | 0.000782s | 0.000790s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000790s | 0.000793s | 0.000788s | byte equality observed |
| is_base_of_test.test | 10 | 0.000799s | 0.000813s | 0.000775s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000793s | 0.000774s | 0.000778s | byte equality observed |
| is_class_test.test | 10 | 0.000809s | 0.000794s | 0.000772s | byte equality observed |
| is_complete_test.test | 10 | 0.000813s | 0.000808s | 0.000773s | byte equality observed |
| is_complex_test.test | 10 | 0.000807s | 0.000813s | 0.000805s | byte equality observed |
| is_compound_test.test | 10 | 0.000800s | 0.000799s | 0.000812s | byte equality observed |
| is_const_test.test | 10 | 0.000815s | 0.000814s | 0.000793s | byte equality observed |
| is_constructible_test.test | 10 | 0.000791s | 0.000837s | 0.000805s | byte equality observed |
| is_convertible_test.test | 10 | 0.000790s | 0.000787s | 0.000772s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000805s | 0.000810s | 0.000771s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000803s | 0.000807s | 0.000791s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000790s | 0.000799s | 0.000780s | byte equality observed |
| is_destructible_test.test | 10 | 0.000777s | 0.000768s | 0.000788s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000781s | 0.000788s | 0.000791s | byte equality observed |
| is_detected_test.test | 10 | 0.000779s | 0.000801s | 0.000783s | byte equality observed |
| is_empty_test.test | 10 | 0.000780s | 0.000803s | 0.000805s | byte equality observed |
| is_enum_test.test | 10 | 0.000763s | 0.000811s | 0.000806s | byte equality observed |
| is_final_test.test | 10 | 0.000766s | 0.000796s | 0.000801s | byte equality observed |
| is_float_test.test | 10 | 0.000791s | 0.000804s | 0.000822s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000793s | 0.000801s | 0.000813s | byte equality observed |
| is_function_test.test | 10 | 0.000794s | 0.000790s | 0.000790s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000795s | 0.000789s | 0.000782s | byte equality observed |
| is_integral_test.test | 10 | 0.000810s | 0.000811s | 0.000760s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000779s | 0.000786s | 0.000792s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000763s | 0.000790s | 0.000772s | byte equality observed |
| is_member_func_test.test | 10 | 0.000800s | 0.000798s | 0.000771s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000801s | 0.000805s | 0.000784s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000808s | 0.000778s | 0.000770s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000789s | 0.000772s | 0.000775s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000789s | 0.000804s | 0.000800s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000792s | 0.000797s | 0.000773s | byte equality observed |
| is_nothrow_move_constructible_test.test | 7 | 0.000791s | 0.000769s | 0.000761s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 8 | 0.000772s | 0.000765s | 0.000762s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000797s | 0.000769s | 0.000765s | byte equality observed |
| is_object_test.test | 10 | 0.000779s | 0.000790s | 0.000761s | byte equality observed |
| is_pod_test.test | 10 | 0.000773s | 0.000793s | 0.000762s | byte equality observed |
| is_pointer_test.test | 10 | 0.000781s | 0.000779s | 0.000761s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000776s | 0.000784s | 0.000780s | byte equality observed |
| is_reference_test.test | 10 | 0.000803s | 0.000810s | 0.000778s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000810s | 0.000760s | 0.000775s | byte equality observed |
| is_same_test.test | 10 | 0.000807s | 0.000756s | 0.000776s | byte equality observed |
| is_scalar_test.test | 10 | 0.000775s | 0.000779s | 0.000774s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000770s | 0.000777s | 0.000776s | byte equality observed |
| is_signed_test.test | 10 | 0.000785s | 0.000791s | 0.000778s | byte equality observed |
| is_stateless_test.test | 10 | 0.000766s | 0.000810s | 0.000780s | byte equality observed |
| is_swappable_test.test | 10 | 0.000794s | 0.000803s | 0.000769s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000796s | 0.000804s | 0.000799s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000785s | 0.000800s | 0.000778s | byte equality observed |
| is_union_test.test | 10 | 0.000769s | 0.000781s | 0.000755s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000762s | 0.000788s | 0.000782s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000786s | 0.000801s | 0.000778s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000788s | 0.000803s | 0.000777s | byte equality observed |
| is_void_test.test | 10 | 0.000773s | 0.000785s | 0.000793s | byte equality observed |
| is_volatile_test.test | 10 | 0.000800s | 0.000763s | 0.000765s | byte equality observed |
| make_signed_test.test | 10 | 0.000793s | 0.000772s | 0.000783s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000810s | 0.000788s | 0.000782s | byte equality observed |
| make_void_test.test | 10 | 0.000786s | 0.000807s | 0.000799s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000367s | 0.000373s | 0.000800s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000367s | 0.000382s | 0.000793s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000370s | 0.000360s | 0.000778s | byte equality observed |
| negation_test.test | 10 | 0.000782s | 0.000774s | 0.000795s | byte equality observed |
| promote_basic_test.test | 10 | 0.000378s | 0.000374s | 0.000804s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000368s | 0.000372s | 0.000793s | byte equality observed |
| promote_enum_test.test | 10 | 0.000374s | 0.000365s | 0.000809s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000368s | 0.000367s | 0.000802s | byte equality observed |
| rank_test.test | 10 | 0.000796s | 0.000768s | 0.000787s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000784s | 0.000778s | 0.000778s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000771s | 0.000789s | 0.000786s | byte equality observed |
| remove_const_test.test | 10 | 0.000771s | 0.000784s | 0.000777s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000789s | 0.000790s | 0.000798s | byte equality observed |
| remove_cv_test.test | 10 | 0.000788s | 0.000810s | 0.000792s | byte equality observed |
| remove_extent_test.test | 10 | 0.000773s | 0.000787s | 0.000786s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000777s | 0.000793s | 0.000769s | byte equality observed |
| remove_reference_test.test | 10 | 0.000780s | 0.000768s | 0.000776s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000776s | 0.000781s | 0.000789s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000778s | 0.000806s | 0.000773s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000802s | 0.000811s | 0.000786s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000810s | 0.000797s | 0.000809s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000814s | 0.000806s | 0.000794s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000779s | 0.000805s | 0.000785s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000810s | 0.000791s | 0.000789s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000786s | 0.000785s | 0.000773s | byte equality observed |
| type_identity_test.test | 10 | 0.000802s | 0.000803s | 0.000780s | byte equality observed |
| type_traits_test.test | 10 | 0.000371s | 0.000371s | 0.000789s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000836s | 0.000849s | 0.000834s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
