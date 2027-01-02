# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.098740 | 0.280124 | 0.384311 | 0.001198 | 0.001289 | 0.001225 |
| type_traits_test.test | RUN | 0.125538 | 0.281333 | 0.372188 | 0.000480 | 0.000476 | 0.001019 |
| type_identity_test.test | RUN | 0.269492 | 0.953993 | 1.962894 | 0.001201 | 0.001336 | 0.001178 |
| tricky_rvalue_test.test | RUN | 0.087302 | 0.219757 | 0.297159 | 0.001123 | 0.001206 | 0.001206 |
| tricky_partial_spec_test.test | RUN | 0.107431 | 0.307843 | 0.464090 | 0.001281 | 0.001303 | 0.001176 |
| tricky_is_enum_test.test | RUN | 0.086666 | 0.209239 | 0.272148 | 0.001124 | 0.001336 | 0.001241 |
| tricky_incomplete_type_test.test | RUN | 0.137356 | 0.317157 | 0.454930 | 0.001067 | 0.001221 | 0.001158 |
| tricky_function_type_test.test | RUN | 0.109160 | 0.334069 | 0.517663 | 0.001165 | 0.001322 | 0.001153 |
| tricky_add_pointer_test.test | RUN | 0.176989 | 0.564259 | 1.125278 | 0.001400 | 0.001361 | 0.001315 |
| tricky_abstract_type_test.test | RUN | 0.087733 | 0.211117 | 0.283539 | 0.001148 | 0.001274 | 0.001185 |
| remove_volatile_test.test | RUN | 0.235945 | 0.833725 | 1.732301 | 0.001162 | 0.001180 | 0.001238 |
| remove_reference_test.test | RUN | 0.249387 | 0.871631 | 1.855507 | 0.001149 | 0.001384 | 0.001168 |
| remove_pointer_test.test | RUN | 0.262477 | 0.901206 | 1.923033 | 0.001137 | 0.001263 | 0.001248 |
| remove_extent_test.test | RUN | 0.250044 | 0.872549 | 1.834839 | 0.001159 | 0.001310 | 0.001194 |
| remove_cv_test.test | RUN | 0.246505 | 0.879329 | 1.845930 | 0.001185 | 0.001400 | 0.001319 |
| remove_cv_ref_test.test | RUN | 0.512602 | 2.175402 | 4.473589 | 0.001111 | 0.001152 | 0.001176 |
| remove_const_test.test | RUN | 0.238872 | 0.813137 | 1.767201 | 0.001256 | 0.001273 | 0.001141 |
| remove_bounds_test.test | RUN | 0.252475 | 0.880068 | 1.833212 | 0.001191 | 0.001330 | 0.001141 |
| remove_all_extents_test.test | RUN | 0.253918 | 0.866828 | 1.748686 | 0.000794 | 0.001214 | 0.001017 |
| rank_test.test | RUN | 0.082985 | 0.212099 | 0.299489 | 0.001193 | 0.001202 | 0.001120 |
| promote_mpl_test.test | RUN | 0.074390 | 0.198374 | 0.214573 | 0.000482 | 0.000442 | 0.001222 |
| promote_enum_test.test | RUN | 0.016008 | 0.047011 | 0.053236 | 0.000466 | 0.000532 | 0.001087 |
| promote_enum_msvc_bug_test.test | RUN | 0.014180 | 0.041265 | 0.045086 | 0.000404 | 0.000493 | 0.001262 |
| promote_basic_test.test | RUN | 0.017826 | 0.054746 | 0.053053 | 0.000474 | 0.000449 | 0.001220 |
| negation_test.test | RUN | 0.084346 | 0.209529 | 0.273122 | 0.001162 | 0.001304 | 0.001098 |
| mpl_interop_test3.test | RUN | 0.068314 | 0.182807 | 0.197470 | 0.000452 | 0.000473 | 0.000923 |
| mpl_interop_test2.test | RUN | 0.024558 | 0.050671 | 0.053209 | 0.000525 | 0.000496 | 0.001074 |
| mpl_interop_test1.test | RUN | 0.012909 | 0.036983 | 0.039482 | 0.000427 | 0.000496 | 0.001153 |
| make_void_test.test | RUN | 0.088617 | 0.216326 | 0.287071 | 0.001325 | 0.001143 | 0.001081 |
| make_unsigned_test.test | RUN | 0.105446 | 0.287681 | 0.410315 | 0.001140 | 0.001220 | 0.001025 |
| make_signed_test.test | RUN | 0.105948 | 0.284578 | 0.399105 | 0.001076 | 0.001113 | 0.001076 |
| is_volatile_test.test | RUN | 0.091547 | 0.240472 | 0.335420 | 0.001048 | 0.001143 | 0.001168 |
| is_void_test.test | RUN | 0.090527 | 0.229063 | 0.313013 | 0.001281 | 0.001360 | 0.001121 |
| is_virtual_base_of_test.test | RUN | 0.104338 | 0.288938 | 0.439453 | 0.001060 | 0.001263 | 0.001182 |
| is_unsigned_test.test | RUN | 0.090661 | 0.234437 | 0.315523 | 0.001226 | 0.001067 | 0.001050 |
| is_unscoped_enum_test.test | RUN | 0.089079 | 0.211321 | 0.275695 | 0.000980 | 0.001120 | 0.001091 |
| is_union_test.test | RUN | 0.097525 | 0.265345 | 0.386306 | 0.001299 | 0.001315 | 0.001082 |
| is_unbounded_array_test.test | RUN | 0.089748 | 0.228074 | 0.306943 | 0.001323 | 0.001074 | 0.001069 |
| is_trivially_copyable_test.test | RUN | 0.144244 | 0.469209 | 0.760916 | 0.001280 | 0.001293 | 0.001242 |
| is_swappable_test.test | RUN | 0.118987 | 0.355529 | 0.563977 | 0.001148 | 0.001295 | 0.001154 |
| is_stateless_test.test | RUN | 0.133287 | 0.406508 | 0.641318 | 0.001202 | 0.001364 | 0.001114 |
| is_signed_test.test | RUN | 0.090451 | 0.235387 | 0.322480 | 0.001222 | 0.001311 | 0.001176 |
| is_scoped_enum_test.test | RUN | 0.088355 | 0.214205 | 0.269445 | 0.001055 | 0.001135 | 0.001103 |
| is_scalar_test.test | RUN | 0.118867 | 0.373581 | 0.564374 | 0.001064 | 0.001078 | 0.001097 |
| is_same_test.test | RUN | 0.090105 | 0.227513 | 0.288927 | 0.001097 | 0.001186 | 0.001109 |
| is_rvalue_reference_test.test | RUN | 0.093255 | 0.248903 | 0.348705 | 0.001105 | 0.001133 | 0.001111 |
| is_reference_test.test | RUN | 0.094063 | 0.253143 | 0.352803 | 0.001077 | 0.001218 | 0.001093 |
| is_polymorphic_test.test | RUN | 0.098646 | 0.264401 | 0.375548 | 0.001136 | 0.001279 | 0.001108 |
| is_pointer_test.test | RUN | 0.095637 | 0.262261 | 0.375249 | 0.001214 | 0.000956 | 0.001067 |
| is_pod_test.test | RUN | 0.124927 | 0.418837 | 0.663303 | 0.001053 | 0.001202 | 0.001176 |
| is_object_test.test | RUN | 0.086383 | 0.218302 | 0.279377 | 0.001077 | 0.001204 | 0.001051 |
| is_nothrow_swappable_test.test | RUN | 0.128170 | 0.390816 | 0.639285 | 0.001139 | 0.001368 | 0.001093 |
| is_nothrow_move_constructible_test.test | RUN | 0.122073 | 0.405089 | 0.639675 | 0.001201 | 0.001158 | 0.000922 |
| is_nothrow_move_assignable_test.test | RUN | 0.121933 | 0.413803 | 0.639063 | 0.001120 | 0.001016 | 0.001036 |
| is_noncopyable_test.test | RUN | 0.086163 | 0.226534 | 0.298461 | 0.001187 | 0.001308 | 0.001117 |
| is_member_pointer_test.test | RUN | 0.089509 | 0.227924 | 0.295429 | 0.001142 | 0.001408 | 0.001198 |
| is_member_obj_test.test | RUN | 0.088513 | 0.230460 | 0.301385 | 0.001243 | 0.001160 | 0.001186 |
| is_member_func_test.test | RUN | 0.090891 | 0.240739 | 0.336400 | 0.001146 | 0.001226 | 0.001099 |
| is_lvalue_reference_test.test | RUN | 0.093803 | 0.255578 | 0.361763 | 0.001086 | 0.001155 | 0.000978 |
| is_list_constructible_test.test | RUN | 0.112254 | 0.299685 | 0.397614 | 0.001179 | 0.001168 | 0.001143 |
| is_integral_test.test | RUN | 0.111842 | 0.351252 | 0.545098 | 0.001247 | 0.001191 | 0.001224 |
| is_fundamental_test.test | RUN | 0.112641 | 0.371316 | 0.558391 | 0.001208 | 0.001242 | 0.001148 |
| is_function_test.test | RUN | 0.088273 | 0.238762 | 0.326604 | 0.001076 | 0.001211 | 0.001088 |
| is_floating_point_test.test | RUN | 0.096093 | 0.261217 | 0.359026 | 0.001237 | 0.001031 | 0.001115 |
| is_float_test.test | RUN | 0.094798 | 0.263532 | 0.365919 | 0.000863 | 0.001306 | 0.001315 |
| is_final_test.test | RUN | 0.095098 | 0.262062 | 0.374916 | 0.001038 | 0.001077 | 0.001109 |
| is_enum_test.test | RUN | 0.085792 | 0.223493 | 0.284964 | 0.000998 | 0.001261 | 0.001149 |
| is_empty_test.test | RUN | 0.095046 | 0.241695 | 0.330669 | 0.001154 | 0.001499 | 0.001075 |
| is_detected_test.test | RUN | 0.085866 | 0.206368 | 0.262635 | 0.001345 | 0.001103 | 0.001140 |
| is_detected_exact_test.test | RUN | 0.082368 | 0.206360 | 0.267506 | 0.001201 | 0.001116 | 0.001107 |
| is_destructible_test.test | RUN | 0.121571 | 0.400504 | 0.654391 | 0.001089 | 0.001338 | 0.001189 |
| is_default_constr_test.test | RUN | 0.127706 | 0.415651 | 0.648930 | 0.001223 | 0.001503 | 0.001061 |
| is_copy_constructible_test.test | RUN | 0.130874 | 0.430092 | 0.689059 | 0.001319 | 0.001033 | 0.001170 |
| is_copy_assignable_test.test | RUN | 0.130526 | 0.428364 | 0.679888 | 0.000897 | 0.001168 | 0.001182 |
| is_convertible_test.test | RUN | 0.122858 | 0.383565 | 0.575221 | 0.001079 | 0.001392 | 0.001162 |
| is_constructible_test.test | RUN | 0.103142 | 0.279336 | 0.416485 | 0.001083 | 0.001183 | 0.001138 |
| is_const_test.test | RUN | 0.091212 | 0.242899 | 0.323858 | 0.001166 | 0.001143 | 0.001117 |
| is_compound_test.test | RUN | 0.084701 | 0.210659 | 0.267208 | 0.001147 | 0.001365 | 0.001045 |
| is_complex_test.test | RUN | 0.112128 | 0.279512 | 0.375581 | 0.001116 | 0.001293 | 0.001142 |
| is_complete_test.test | RUN | 0.102862 | 0.289244 | 0.426817 | 0.001066 | 0.001207 | 0.000976 |
| is_class_test.test | RUN | 0.091211 | 0.251780 | 0.364848 | 0.001215 | 0.001052 | 0.001156 |
| is_bounded_array_test.test | RUN | 0.086446 | 0.229601 | 0.302434 | 0.001244 | 0.001246 | 0.000921 |
| is_base_of_test.test | RUN | 0.091576 | 0.247625 | 0.353692 | 0.001200 | 0.001216 | 0.001137 |
| is_base_and_derived_test.test | RUN | 0.091812 | 0.245991 | 0.346163 | 0.001105 | 0.001173 | 0.001054 |
| is_assignable_test.test | RUN | 0.111357 | 0.337868 | 0.515389 | 0.001241 | 0.001248 | 0.001208 |
| is_array_test.test | RUN | 0.087579 | 0.238786 | 0.335653 | 0.001183 | 0.001142 | 0.001144 |
| is_arithmetic_test.test | RUN | 0.111900 | 0.353421 | 0.551041 | 0.001287 | 0.001261 | 0.001352 |
| is_abstract_test.test | RUN | 0.205113 | 0.943047 | 2.008226 | 0.001205 | 0.001196 | 0.001284 |
| integral_constant_test.test | RUN | 0.013033 | 0.036183 | 0.039102 | 0.000514 | 0.000543 | 0.001173 |
| has_virtual_destructor_test.test | RUN | 0.097230 | 0.275032 | 0.393328 | 0.001161 | 0.001210 | 0.001166 |
| has_unary_plus_test.test | RUN | 0.195177 | 0.967326 | 1.481306 | 0.001208 | 0.001386 | 0.001313 |
| has_unary_minus_test.test | RUN | 0.191134 | 0.976375 | 1.436937 | 0.001336 | 0.001382 | 0.001205 |
| has_trivial_move_constructor_test.test | RUN | 0.128906 | 0.414533 | 0.689416 | 0.001247 | 0.001282 | 0.001195 |
| has_trivial_move_assign_test.test | RUN | 0.125369 | 0.399950 | 0.634837 | 0.001138 | 0.001304 | 0.001130 |
| has_trivial_destructor_test.test | RUN | 0.122996 | 0.415295 | 0.677818 | 0.001326 | 0.001334 | 0.001211 |
| has_trivial_copy_test.test | RUN | 0.128369 | 0.436931 | 0.677867 | 0.001066 | 0.001427 | 0.001206 |
| has_trivial_constr_test.test | RUN | 0.125858 | 0.442609 | 0.717533 | 0.001266 | 0.001333 | 0.001207 |
| has_trivial_assign_test.test | RUN | 0.129671 | 0.431305 | 0.693899 | 0.001237 | 0.001367 | 0.001339 |
| has_right_shift_test.test | RUN | 0.197062 | 0.777493 | 1.531233 | 0.001316 | 0.001361 | 0.001274 |
| has_right_shift_assign_test.test | RUN | 0.190777 | 0.763515 | 1.429976 | 0.001039 | 0.001256 | 0.001124 |
| has_prefix_classes3_test.test | RUN | 0.137922 | 0.449735 | 0.744887 | 0.001097 | 0.001346 | 0.001214 |
| has_prefix_classes2_test.test | RUN | 0.135208 | 0.443318 | 0.723986 | 0.001031 | 0.001218 | 0.001290 |
| has_prefix_classes1_test.test | RUN | 0.136216 | 0.437752 | 0.690782 | 0.001142 | 0.001349 | 0.001132 |
| has_prefix_classes0_test.test | RUN | 0.136796 | 0.444380 | 0.728978 | 0.001183 | 0.001126 | 0.001221 |
| has_pre_increment_test.test | RUN | 0.190465 | 1.007166 | 1.450793 | 0.001139 | 0.001193 | 0.001229 |
| has_pre_decrement_test.test | RUN | 0.190363 | 1.023384 | 1.426422 | 0.001177 | 0.001100 | 0.001123 |
| has_postfix_classes3_test.test | RUN | 0.139202 | 0.445404 | 0.734796 | 0.001219 | 0.001465 | 0.001220 |
| has_postfix_classes2_test.test | RUN | 0.137851 | 0.439256 | 0.720749 | 0.001293 | 0.001174 | 0.001175 |
| has_postfix_classes1_test.test | RUN | 0.136343 | 0.450427 | 0.747240 | 0.001265 | 0.001326 | 0.001119 |
| has_postfix_classes0_test.test | RUN | 0.140592 | 0.454376 | 0.738570 | 0.001165 | 0.001262 | 0.001209 |
| has_post_increment_test.test | RUN | 0.190450 | 0.963219 | 1.464743 | 0.001212 | 0.001197 | 0.001266 |
| has_post_decrement_test.test | RUN | 0.195116 | 0.960004 | 1.463275 | 0.001147 | 0.000906 | 0.001125 |
| has_plus_test.test | RUN | 0.194826 | 0.745139 | 1.498004 | 0.001235 | 0.001325 | 0.001186 |
| has_plus_assign_test.test | RUN | 0.199223 | 0.755041 | 1.509940 | 0.001250 | 0.001174 | 0.001097 |
| has_operator_new_test.test | RUN | 0.129555 | 0.389819 | 0.649950 | 0.001305 | 0.001195 | 0.001041 |
| has_nothrow_destructor_test.test | RUN | 0.131372 | 0.428810 | 0.707992 | 0.001394 | 0.001228 | 0.001255 |
| has_nothrow_copy_test.test | RUN | 0.128547 | 0.411012 | 0.682237 | 0.001200 | 0.001338 | 0.001165 |
| has_nothrow_constr_test.test | RUN | 0.123201 | 0.401893 | 0.657017 | 0.001143 | 0.001208 | 0.001064 |
| has_nothrow_assign_test.test | RUN | 0.126612 | 0.403819 | 0.657306 | 0.001216 | 0.001146 | 0.001110 |
| has_not_equal_to_test.test | RUN | 0.194778 | 0.955646 | 1.460478 | 0.001327 | 0.001285 | 0.001269 |
| has_negate_test.test | RUN | 0.185990 | 0.727847 | 1.409341 | 0.001189 | 0.001370 | 0.001173 |
| has_multiplies_test.test | RUN | 0.190888 | 0.742906 | 1.417957 | 0.001144 | 0.001168 | 0.001043 |
| has_multiplies_assign_test.test | RUN | 0.195975 | 0.725619 | 1.439004 | 0.001202 | 0.001349 | 0.001146 |
| has_modulus_test.test | RUN | 0.189992 | 0.747930 | 1.426541 | 0.001211 | 0.001201 | 0.001196 |
| has_modulus_assign_test.test | RUN | 0.191041 | 0.738566 | 1.421226 | 0.001183 | 0.001254 | 0.001223 |
| has_minus_test.test | RUN | 0.201159 | 0.769300 | 1.433342 | 0.001232 | 0.001190 | 0.001022 |
| has_minus_assign_test.test | RUN | 0.198846 | 0.757111 | 1.492893 | 0.001217 | 0.001250 | 0.001176 |
| has_logical_or_test.test | RUN | 0.193082 | 0.766257 | 1.444706 | 0.001290 | 0.001162 | 0.001081 |
| has_logical_not_test.test | RUN | 0.182938 | 0.728631 | 1.371486 | 0.001188 | 0.001300 | 0.001131 |
| has_logical_and_test.test | RUN | 0.190597 | 0.760427 | 1.463469 | 0.001138 | 0.001171 | 0.001106 |
| has_less_test.test | RUN | 0.191499 | 0.944145 | 1.470166 | 0.001251 | 0.001207 | 0.001109 |
| has_less_equal_test.test | RUN | 0.195539 | 0.967010 | 1.440752 | 0.001311 | 0.001331 | 0.001103 |
| has_left_shift_test.test | RUN | 0.212062 | 0.956505 | 1.834213 | 0.001140 | 0.001172 | 0.001160 |
| has_left_shift_assign_test.test | RUN | 0.187908 | 0.757583 | 1.399147 | 0.001226 | 0.001448 | 0.001124 |
| has_greater_test.test | RUN | 0.195644 | 0.935510 | 1.471763 | 0.001198 | 0.001303 | 0.001121 |
| has_greater_equal_test.test | RUN | 0.193118 | 0.985089 | 1.417682 | 0.001193 | 0.001136 | 0.001201 |
| has_equal_to_test.test | RUN | 0.191764 | 0.979697 | 1.467796 | 0.001153 | 0.001151 | 0.001135 |
| has_divides_test.test | RUN | 0.192317 | 0.737573 | 1.418847 | 0.001200 | 0.001234 | 0.001074 |
| has_divides_assign_test.test | RUN | 0.195231 | 0.748209 | 1.434470 | 0.001118 | 0.001282 | 0.001002 |
| has_dereference_test.test | RUN | 0.187068 | 0.722878 | 1.391303 | 0.001324 | 0.001378 | 0.001116 |
| has_complement_test.test | RUN | 0.188544 | 0.976738 | 1.402967 | 0.001188 | 0.001177 | 0.001098 |
| has_bit_xor_test.test | RUN | 0.190051 | 0.753891 | 1.480186 | 0.001182 | 0.001207 | 0.001188 |
| has_bit_xor_assign_test.test | RUN | 0.192433 | 0.745971 | 1.472589 | 0.001164 | 0.001317 | 0.001174 |
| has_bit_or_test.test | RUN | 0.190700 | 0.737393 | 1.428572 | 0.001121 | 0.001340 | 0.001144 |
| has_bit_or_assign_test.test | RUN | 0.192910 | 0.756225 | 1.439762 | 0.001219 | 0.001158 | 0.001166 |
| has_bit_and_test.test | RUN | 0.188991 | 0.750647 | 1.467420 | 0.001057 | 0.001198 | 0.001083 |
| has_bit_and_assign_test.test | RUN | 0.191872 | 0.750401 | 1.466402 | 0.001186 | 0.001284 | 0.001075 |
| has_binary_classes9_test.test | RUN | 0.207555 | 0.895136 | 1.601708 | 0.001332 | 0.001263 | 0.001134 |
| has_binary_classes8_test.test | RUN | 0.207809 | 0.903685 | 1.641511 | 0.001069 | 0.001144 | 0.001252 |
| has_binary_classes7_test.test | RUN | 0.206063 | 0.888193 | 1.633722 | 0.001130 | 0.001224 | 0.001048 |
| has_binary_classes6_test.test | RUN | 0.204174 | 0.863548 | 1.625694 | 0.001252 | 0.001376 | 0.001107 |
| has_binary_classes5_test.test | RUN | 0.204386 | 0.878557 | 1.617785 | 0.001240 | 0.001347 | 0.001087 |
| has_binary_classes4_test.test | RUN | 0.205455 | 0.897964 | 1.643121 | 0.001089 | 0.001313 | 0.001238 |
| has_binary_classes3_test.test | RUN | 0.207404 | 0.892420 | 1.626843 | 0.001075 | 0.001201 | 0.001084 |
| has_binary_classes2_test.test | RUN | 0.212550 | 0.902181 | 1.612478 | 0.001074 | 0.001386 | 0.001164 |
| has_binary_classes1_test.test | RUN | 0.208541 | 0.888529 | 1.629033 | 0.001131 | 0.001198 | 0.001194 |
| has_binary_classes0_test.test | RUN | 0.208181 | 0.886534 | 1.632060 | 0.001176 | 0.001001 | 0.001009 |
| function_traits_test.test | RUN | 0.091926 | 0.242263 | 0.345122 | 0.001199 | 0.001301 | 0.001101 |
| floating_point_promotion_test.test | RUN | 0.090234 | 0.229430 | 0.313427 | 0.001259 | 0.001226 | 0.001203 |
| extent_test.test | RUN | 0.090304 | 0.237819 | 0.329117 | 0.001127 | 0.001209 | 0.001057 |
| enable_if_test.test | RUN | 0.084573 | 0.202500 | 0.265801 | 0.001123 | 0.001245 | 0.001208 |
| disjunction_test.test | RUN | 0.087615 | 0.206943 | 0.276983 | 0.001172 | 0.001258 | 0.001079 |
| detected_test.test | RUN | 0.084507 | 0.197619 | 0.253959 | 0.001158 | 0.001391 | 0.001139 |
| detected_or_test.test | RUN | 0.085936 | 0.211893 | 0.271978 | 0.001136 | 0.001147 | 0.001051 |
| decay_test.test | RUN | 0.239717 | 0.805991 | 1.575471 | 0.001358 | 0.001295 | 0.001056 |
| cxx14_aliases_test.test | RUN | 0.137291 | 0.315275 | 0.422545 | 0.001260 | 0.001224 | 0.001039 |
| copy_reference_test.test | RUN | 0.087019 | 0.204280 | 0.276288 | 0.001217 | 0.001152 | 0.001029 |
| copy_cv_test.test | RUN | 0.088927 | 0.218264 | 0.313456 | 0.001168 | 0.001222 | 0.001104 |
| copy_cv_ref_test.test | RUN | 0.126608 | 0.363869 | 0.635608 | 0.001217 | 0.001216 | 0.001112 |
| conjunction_test.test | RUN | 0.084459 | 0.216808 | 0.284103 | 0.001124 | 0.001255 | 0.001164 |
| conditional_test.test | RUN | 0.085248 | 0.206527 | 0.275435 | 0.000877 | 0.001151 | 0.001100 |
| common_type_test.test | RUN | 0.118058 | 0.317658 | 0.507172 | 0.001242 | 0.001141 | 0.001066 |
| common_type_sfinae_test.test | RUN | 0.083394 | 0.203858 | 0.260867 | 0.001124 | 0.001134 | 0.001039 |
| common_type_sfinae2_test.test | RUN | 0.087495 | 0.209137 | 0.274596 | 0.001342 | 0.001380 | 0.001207 |
| common_type_6_test.test | RUN | 0.091717 | 0.215423 | 0.284480 | 0.001191 | 0.001122 | 0.001142 |
| common_type_5_test.test | RUN | 0.091857 | 0.215330 | 0.276162 | 0.001059 | 0.001164 | 0.001190 |
| common_type_4_test.test | RUN | 0.096656 | 0.233810 | 0.325875 | 0.001197 | 0.001144 | 0.001045 |
| common_type_3_test.test | RUN | 0.082983 | 0.196781 | 0.247472 | 0.001251 | 0.001196 | 0.001137 |
| common_type_2_test.test | RUN | 0.118160 | 0.314554 | 0.514138 | 0.001256 | 0.001193 | 0.001042 |
| alignment_of_test.test | RUN | 0.096169 | 0.255298 | 0.335421 | 0.001054 | 0.001326 | 0.001145 |
| alignment_of_a2_test.test | RUN | 0.093364 | 0.257202 | 0.334480 | 0.001140 | 0.001195 | 0.001095 |
| aligned_storage_test.test | RUN | 0.096568 | 0.249425 | 0.320024 | 0.001347 | 0.001276 | 0.001012 |
| aligned_storage_empy_test.test | RUN | 0.105540 | 0.276104 | 0.415669 | 0.001051 | 0.001195 | 0.001186 |
| aligned_storage_a2_test.test | RUN | 0.094154 | 0.248734 | 0.311620 | 0.001300 | 0.001358 | 0.000873 |
| add_volatile_test.test | RUN | 0.213718 | 0.712851 | 1.471396 | 0.001087 | 0.001071 | 0.001098 |
| add_rvalue_reference_test.test | RUN | 0.244213 | 0.802364 | 1.662925 | 0.001010 | 0.001160 | 0.001115 |
| add_reference_test.test | RUN | 0.235234 | 0.801739 | 1.648996 | 0.001136 | 0.001226 | 0.001155 |
| add_pointer_test.test | RUN | 0.148896 | 0.451689 | 0.869251 | 0.001131 | 0.001154 | 0.001146 |
| add_lvalue_reference_test.test | RUN | 0.235861 | 0.794001 | 1.609786 | 0.001252 | 0.001160 | 0.001059 |
| add_cv_test.test | RUN | 0.226151 | 0.740874 | 1.571741 | 0.001223 | 0.001253 | 0.001045 |
| add_const_test.test | RUN | 0.226848 | 0.728912 | 1.560171 | 0.001122 | 0.001254 | 0.001047 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.080375 | 0.194222 | 0.253796 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.085766 | 0.195476 | 0.262718 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.078835 | 0.192282 | 0.248250 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.079914 | 0.191568 | 0.244229 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.079917 | 0.193882 | 0.243639 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.078854 | 0.190122 | 0.237260 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.081122 | 0.191998 | 0.242470 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.078228 | 0.189036 | 0.241846 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.079234 | 0.192221 | 0.244792 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.080495 | 0.192118 | 0.244855 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.079508 | 0.189110 | 0.243420 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.078799 | 0.191319 | 0.243534 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.079639 | 0.192683 | 0.242498 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.078543 | 0.191101 | 0.244624 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.079040 | 0.189396 | 0.239790 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.079872 | 0.191198 | 0.242833 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.078495 | 0.191464 | 0.242355 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.079320 | 0.191658 | 0.247458 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.077249 | 0.188302 | 0.238847 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.077428 | 0.191923 | 0.243009 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.079067 | 0.191540 | 0.243989 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.078681 | 0.192986 | 0.241437 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.126007 | 0.403050 | 0.671927 | 0.001320 | 0.001348 | 0.001208 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.122547 | 0.406980 | 0.676652 | 0.001337 | 0.001189 | 0.001120 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.123716 | 0.419155 | 0.676047 | 0.001182 | 0.000867 | 0.001058 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.124177 | 0.404082 | 0.646174 | 0.000785 | 0.000836 | 0.000878 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.080180 | 0.323253 | 0.407671 | 0.000816 | 0.000899 | 0.000766 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.998×, 0.998× | 0.995× |
| clang | 1.020× | 1.013×, 1.026× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000767s | 0.000748s | 0.000763s | byte equality observed |
| add_cv_test.test | 10 | 0.000772s | 0.000757s | 0.000766s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000776s | 0.000789s | 0.000774s | byte equality observed |
| add_pointer_test.test | 10 | 0.000787s | 0.000779s | 0.000777s | byte equality observed |
| add_reference_test.test | 10 | 0.000799s | 0.000773s | 0.000758s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000777s | 0.000762s | 0.000772s | byte equality observed |
| add_volatile_test.test | 10 | 0.000780s | 0.000776s | 0.000779s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000813s | 0.000804s | 0.000808s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000768s | 0.000760s | 0.000751s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000801s | 0.000791s | 0.000818s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000777s | 0.000767s | 0.000776s | byte equality observed |
| alignment_of_test.test | 10 | 0.000751s | 0.000746s | 0.000753s | byte equality observed |
| common_type_2_test.test | 10 | 0.000754s | 0.000768s | 0.000743s | byte equality observed |
| common_type_3_test.test | 10 | 0.000738s | 0.000794s | 0.000780s | byte equality observed |
| common_type_4_test.test | 10 | 0.000779s | 0.000763s | 0.000778s | byte equality observed |
| common_type_5_test.test | 10 | 0.000752s | 0.000744s | 0.000791s | byte equality observed |
| common_type_6_test.test | 10 | 0.000786s | 0.000759s | 0.000775s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000769s | 0.000789s | 0.000754s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000767s | 0.000768s | 0.000776s | byte equality observed |
| common_type_test.test | 10 | 0.000759s | 0.000774s | 0.000759s | byte equality observed |
| conditional_test.test | 10 | 0.000768s | 0.000783s | 0.000778s | byte equality observed |
| conjunction_test.test | 10 | 0.000772s | 0.000767s | 0.000775s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000749s | 0.000767s | 0.000768s | byte equality observed |
| copy_cv_test.test | 10 | 0.000752s | 0.000786s | 0.000779s | byte equality observed |
| copy_reference_test.test | 10 | 0.000757s | 0.000764s | 0.000760s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000760s | 0.000740s | 0.000761s | byte equality observed |
| decay_test.test | 10 | 0.000792s | 0.000757s | 0.000757s | byte equality observed |
| detected_or_test.test | 10 | 0.000787s | 0.000722s | 0.000773s | byte equality observed |
| detected_test.test | 10 | 0.000774s | 0.000745s | 0.000761s | byte equality observed |
| disjunction_test.test | 10 | 0.000768s | 0.000778s | 0.000773s | byte equality observed |
| enable_if_test.test | 10 | 0.000759s | 0.000765s | 0.000751s | byte equality observed |
| extent_test.test | 10 | 0.000761s | 0.000776s | 0.000751s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000777s | 0.000784s | 0.000747s | byte equality observed |
| function_traits_test.test | 10 | 0.000783s | 0.000774s | 0.000759s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000770s | 0.000771s | 0.000766s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000780s | 0.000769s | 0.000746s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000781s | 0.000751s | 0.000753s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000758s | 0.000793s | 0.000766s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000764s | 0.000780s | 0.000768s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000768s | 0.000761s | 0.000762s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000770s | 0.000768s | 0.000774s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000764s | 0.000740s | 0.000781s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000754s | 0.000772s | 0.000783s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000771s | 0.000740s | 0.000779s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000784s | 0.000760s | 0.000769s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000765s | 0.000752s | 0.000764s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000758s | 0.000756s | 0.000770s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000781s | 0.000784s | 0.000750s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000757s | 0.000782s | 0.000750s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000773s | 0.000760s | 0.000786s | byte equality observed |
| has_complement_test.test | 10 | 0.000754s | 0.000769s | 0.000779s | byte equality observed |
| has_dereference_test.test | 10 | 0.000763s | 0.000770s | 0.000771s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000769s | 0.000768s | 0.000757s | byte equality observed |
| has_divides_test.test | 10 | 0.000744s | 0.000787s | 0.000752s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000755s | 0.000772s | 0.000753s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000769s | 0.000764s | 0.000736s | byte equality observed |
| has_greater_test.test | 10 | 0.000770s | 0.000774s | 0.000739s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000772s | 0.000738s | 0.000745s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000767s | 0.000767s | 0.000775s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000774s | 0.000781s | 0.000798s | byte equality observed |
| has_less_test.test | 10 | 0.000749s | 0.000762s | 0.000768s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000773s | 0.000742s | 0.000767s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000770s | 0.000759s | 0.000780s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000757s | 0.000762s | 0.000760s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000763s | 0.000791s | 0.000755s | byte equality observed |
| has_minus_test.test | 10 | 0.000755s | 0.000775s | 0.000756s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000760s | 0.000741s | 0.000757s | byte equality observed |
| has_modulus_test.test | 10 | 0.000761s | 0.000752s | 0.000737s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000759s | 0.000762s | 0.000762s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000762s | 0.000771s | 0.000745s | byte equality observed |
| has_negate_test.test | 10 | 0.000762s | 0.000795s | 0.000778s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000755s | 0.000746s | 0.000780s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000748s | 0.000749s | 0.000756s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000775s | 0.000737s | 0.000768s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000771s | 0.000764s | 0.000771s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000762s | 0.000774s | 0.000771s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000748s | 0.000757s | 0.000757s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000750s | 0.000761s | 0.000774s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000736s | 0.000764s | 0.000785s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000755s | 0.000782s | 0.000784s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000760s | 0.000775s | 0.000782s | byte equality observed |
| has_plus_test.test | 10 | 0.000753s | 0.000751s | 0.000780s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000766s | 0.000799s | 0.000789s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000766s | 0.000745s | 0.000772s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000764s | 0.000749s | 0.000764s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000800s | 0.000765s | 0.000764s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000768s | 0.000763s | 0.000764s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000749s | 0.000771s | 0.000756s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000743s | 0.000784s | 0.000776s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000754s | 0.000788s | 0.000745s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000750s | 0.000798s | 0.000759s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000768s | 0.000764s | 0.000758s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000768s | 0.000791s | 0.000777s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000776s | 0.000735s | 0.000785s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000760s | 0.000760s | 0.000775s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000777s | 0.000754s | 0.000777s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000790s | 0.000794s | 0.000777s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000801s | 0.000782s | 0.000807s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000795s | 0.000804s | 0.000815s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000787s | 0.000765s | 0.000748s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000752s | 0.000736s | 0.000749s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000764s | 0.000763s | 0.000758s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000758s | 0.000767s | 0.000768s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000770s | 0.000764s | 0.000770s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000772s | 0.000748s | 0.000738s | byte equality observed |
| integral_constant_test.test | 10 | 0.000356s | 0.000355s | 0.000766s | byte equality observed |
| is_abstract_test.test | 10 | 0.000754s | 0.000753s | 0.000773s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000769s | 0.000784s | 0.000741s | byte equality observed |
| is_array_test.test | 10 | 0.000757s | 0.000771s | 0.000766s | byte equality observed |
| is_assignable_test.test | 10 | 0.000767s | 0.000777s | 0.000758s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000754s | 0.000749s | 0.000760s | byte equality observed |
| is_base_of_test.test | 10 | 0.000766s | 0.000741s | 0.000769s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000789s | 0.000744s | 0.000759s | byte equality observed |
| is_class_test.test | 10 | 0.000766s | 0.000733s | 0.000756s | byte equality observed |
| is_complete_test.test | 10 | 0.000764s | 0.000723s | 0.000741s | byte equality observed |
| is_complex_test.test | 10 | 0.000766s | 0.000753s | 0.000767s | byte equality observed |
| is_compound_test.test | 10 | 0.000776s | 0.000762s | 0.000754s | byte equality observed |
| is_const_test.test | 10 | 0.000775s | 0.000781s | 0.000766s | byte equality observed |
| is_constructible_test.test | 10 | 0.000769s | 0.000728s | 0.000761s | byte equality observed |
| is_convertible_test.test | 10 | 0.000766s | 0.000756s | 0.000757s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000775s | 0.000763s | 0.000765s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000783s | 0.000747s | 0.000776s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000789s | 0.000744s | 0.000801s | byte equality observed |
| is_destructible_test.test | 10 | 0.000755s | 0.000746s | 0.000757s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000767s | 0.000768s | 0.000755s | byte equality observed |
| is_detected_test.test | 10 | 0.000751s | 0.000757s | 0.000748s | byte equality observed |
| is_empty_test.test | 10 | 0.000754s | 0.000746s | 0.000761s | byte equality observed |
| is_enum_test.test | 10 | 0.000777s | 0.000768s | 0.000762s | byte equality observed |
| is_final_test.test | 10 | 0.000770s | 0.000772s | 0.000765s | byte equality observed |
| is_float_test.test | 10 | 0.000769s | 0.000769s | 0.000767s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000747s | 0.000772s | 0.000772s | byte equality observed |
| is_function_test.test | 10 | 0.000778s | 0.000782s | 0.000776s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000778s | 0.000789s | 0.000778s | byte equality observed |
| is_integral_test.test | 10 | 0.000735s | 0.000750s | 0.000772s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000756s | 0.000782s | 0.000759s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000772s | 0.000751s | 0.000771s | byte equality observed |
| is_member_func_test.test | 10 | 0.000750s | 0.000764s | 0.000762s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000761s | 0.000788s | 0.000745s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000776s | 0.000798s | 0.000757s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000771s | 0.000767s | 0.000773s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000770s | 0.000750s | 0.000771s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000751s | 0.000746s | 0.000750s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000777s | 0.000747s | 0.000728s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000756s | 0.000756s | 0.000746s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000777s | 0.000767s | 0.000744s | byte equality observed |
| is_object_test.test | 10 | 0.000789s | 0.000767s | 0.000757s | byte equality observed |
| is_pod_test.test | 10 | 0.000787s | 0.000770s | 0.000765s | byte equality observed |
| is_pointer_test.test | 10 | 0.000762s | 0.000749s | 0.000741s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000751s | 0.000741s | 0.000752s | byte equality observed |
| is_reference_test.test | 10 | 0.000746s | 0.000772s | 0.000783s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000768s | 0.000758s | 0.000770s | byte equality observed |
| is_same_test.test | 10 | 0.000775s | 0.000782s | 0.000795s | byte equality observed |
| is_scalar_test.test | 10 | 0.000757s | 0.000783s | 0.000740s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000768s | 0.000778s | 0.000747s | byte equality observed |
| is_signed_test.test | 10 | 0.000748s | 0.000790s | 0.000793s | byte equality observed |
| is_stateless_test.test | 10 | 0.000785s | 0.000763s | 0.000791s | byte equality observed |
| is_swappable_test.test | 10 | 0.000753s | 0.000750s | 0.000771s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000778s | 0.000789s | 0.000781s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000760s | 0.000760s | 0.000759s | byte equality observed |
| is_union_test.test | 10 | 0.000781s | 0.000740s | 0.000747s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000752s | 0.000763s | 0.000741s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000774s | 0.000745s | 0.000737s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000789s | 0.000740s | 0.000752s | byte equality observed |
| is_void_test.test | 10 | 0.000761s | 0.000753s | 0.000782s | byte equality observed |
| is_volatile_test.test | 10 | 0.000777s | 0.000733s | 0.000768s | byte equality observed |
| make_signed_test.test | 10 | 0.000783s | 0.000760s | 0.000784s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000784s | 0.000761s | 0.000786s | byte equality observed |
| make_void_test.test | 10 | 0.000794s | 0.000767s | 0.000766s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000359s | 0.000361s | 0.000767s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000362s | 0.000358s | 0.000750s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000357s | 0.000357s | 0.000792s | byte equality observed |
| negation_test.test | 10 | 0.000753s | 0.000751s | 0.000786s | byte equality observed |
| promote_basic_test.test | 10 | 0.000358s | 0.000352s | 0.000759s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000360s | 0.000374s | 0.000793s | byte equality observed |
| promote_enum_test.test | 10 | 0.000358s | 0.000363s | 0.000793s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000352s | 0.000356s | 0.000758s | byte equality observed |
| rank_test.test | 10 | 0.000745s | 0.000757s | 0.000751s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000798s | 0.000784s | 0.000744s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000773s | 0.000789s | 0.000756s | byte equality observed |
| remove_const_test.test | 10 | 0.000762s | 0.000758s | 0.000749s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000773s | 0.000755s | 0.000730s | byte equality observed |
| remove_cv_test.test | 10 | 0.000751s | 0.000753s | 0.000738s | byte equality observed |
| remove_extent_test.test | 10 | 0.000767s | 0.000738s | 0.000765s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000784s | 0.000751s | 0.000757s | byte equality observed |
| remove_reference_test.test | 10 | 0.000764s | 0.000782s | 0.000785s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000766s | 0.000752s | 0.000778s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000737s | 0.000763s | 0.000794s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000762s | 0.000752s | 0.000777s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000757s | 0.000756s | 0.000775s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000750s | 0.000757s | 0.000747s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000764s | 0.000770s | 0.000770s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000758s | 0.000760s | 0.000791s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000767s | 0.000758s | 0.000775s | byte equality observed |
| type_identity_test.test | 10 | 0.000768s | 0.000768s | 0.000780s | byte equality observed |
| type_traits_test.test | 10 | 0.000357s | 0.000368s | 0.000783s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000806s | 0.000802s | 0.000818s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
