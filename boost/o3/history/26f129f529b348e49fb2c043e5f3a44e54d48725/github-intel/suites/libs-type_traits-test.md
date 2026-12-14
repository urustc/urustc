# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.095510 | 0.273200 | 0.390884 | 0.001239 | 0.001293 | 0.001126 |
| type_traits_test.test | RUN | 0.130019 | 0.276031 | 0.384973 | 0.000453 | 0.000525 | 0.001289 |
| type_identity_test.test | RUN | 0.251247 | 0.924144 | 1.981857 | 0.001249 | 0.001264 | 0.001269 |
| tricky_rvalue_test.test | RUN | 0.086845 | 0.219138 | 0.306693 | 0.001190 | 0.001214 | 0.001093 |
| tricky_partial_spec_test.test | RUN | 0.091669 | 0.307523 | 0.475248 | 0.001135 | 0.001123 | 0.001311 |
| tricky_is_enum_test.test | RUN | 0.079597 | 0.204749 | 0.277021 | 0.001255 | 0.001149 | 0.001133 |
| tricky_incomplete_type_test.test | RUN | 0.138098 | 0.313795 | 0.468976 | 0.001128 | 0.001105 | 0.001218 |
| tricky_function_type_test.test | RUN | 0.110684 | 0.334242 | 0.528345 | 0.001160 | 0.001286 | 0.001196 |
| tricky_add_pointer_test.test | RUN | 0.165948 | 0.556055 | 1.150940 | 0.001175 | 0.001177 | 0.001236 |
| tricky_abstract_type_test.test | RUN | 0.085763 | 0.199930 | 0.289648 | 0.001221 | 0.001162 | 0.001211 |
| remove_volatile_test.test | RUN | 0.223411 | 0.801147 | 1.760493 | 0.001178 | 0.001121 | 0.001251 |
| remove_reference_test.test | RUN | 0.231781 | 0.844543 | 1.857887 | 0.001237 | 0.001192 | 0.001314 |
| remove_pointer_test.test | RUN | 0.238042 | 0.892326 | 1.957729 | 0.001280 | 0.001189 | 0.001134 |
| remove_extent_test.test | RUN | 0.235151 | 0.849942 | 1.875410 | 0.001143 | 0.001283 | 0.001287 |
| remove_cv_test.test | RUN | 0.234654 | 0.849843 | 1.869601 | 0.001147 | 0.001264 | 0.001295 |
| remove_cv_ref_test.test | RUN | 0.497120 | 2.093827 | 4.587049 | 0.001129 | 0.001199 | 0.001069 |
| remove_const_test.test | RUN | 0.226770 | 0.811499 | 1.784048 | 0.001228 | 0.001272 | 0.001206 |
| remove_bounds_test.test | RUN | 0.234884 | 0.851429 | 1.888995 | 0.001246 | 0.001317 | 0.001128 |
| remove_all_extents_test.test | RUN | 0.234347 | 0.844027 | 1.924220 | 0.001187 | 0.001238 | 0.001113 |
| rank_test.test | RUN | 0.089018 | 0.213088 | 0.287179 | 0.001166 | 0.001193 | 0.001084 |
| promote_mpl_test.test | RUN | 0.074214 | 0.192170 | 0.209054 | 0.000495 | 0.000688 | 0.001130 |
| promote_enum_test.test | RUN | 0.015431 | 0.045709 | 0.049747 | 0.000460 | 0.000477 | 0.001261 |
| promote_enum_msvc_bug_test.test | RUN | 0.015389 | 0.039925 | 0.042703 | 0.000474 | 0.000498 | 0.000894 |
| promote_basic_test.test | RUN | 0.018145 | 0.052477 | 0.052513 | 0.000418 | 0.000516 | 0.001312 |
| negation_test.test | RUN | 0.086608 | 0.200812 | 0.279764 | 0.001181 | 0.001169 | 0.001269 |
| mpl_interop_test3.test | RUN | 0.068696 | 0.192469 | 0.203037 | 0.000469 | 0.000499 | 0.001215 |
| mpl_interop_test2.test | RUN | 0.024062 | 0.052201 | 0.052466 | 0.000468 | 0.000406 | 0.001204 |
| mpl_interop_test1.test | RUN | 0.013209 | 0.037623 | 0.037533 | 0.000450 | 0.000464 | 0.001201 |
| make_void_test.test | RUN | 0.089534 | 0.216600 | 0.307703 | 0.001405 | 0.001172 | 0.001185 |
| make_unsigned_test.test | RUN | 0.103628 | 0.282412 | 0.403304 | 0.001202 | 0.001229 | 0.001105 |
| make_signed_test.test | RUN | 0.103578 | 0.280296 | 0.414601 | 0.000996 | 0.001146 | 0.000944 |
| is_volatile_test.test | RUN | 0.093483 | 0.239739 | 0.350344 | 0.001018 | 0.001071 | 0.001150 |
| is_void_test.test | RUN | 0.088662 | 0.227428 | 0.318855 | 0.001105 | 0.001321 | 0.001170 |
| is_virtual_base_of_test.test | RUN | 0.104235 | 0.285781 | 0.433041 | 0.001228 | 0.000990 | 0.001106 |
| is_unsigned_test.test | RUN | 0.092444 | 0.226976 | 0.325687 | 0.001199 | 0.001076 | 0.001049 |
| is_unscoped_enum_test.test | RUN | 0.089663 | 0.210120 | 0.279874 | 0.001111 | 0.001199 | 0.001144 |
| is_union_test.test | RUN | 0.095409 | 0.263987 | 0.388600 | 0.001261 | 0.001262 | 0.001135 |
| is_unbounded_array_test.test | RUN | 0.087576 | 0.226068 | 0.310262 | 0.001283 | 0.001281 | 0.001190 |
| is_trivially_copyable_test.test | RUN | 0.141482 | 0.466050 | 0.788343 | 0.001205 | 0.001228 | 0.001191 |
| is_swappable_test.test | RUN | 0.116120 | 0.349977 | 0.574604 | 0.000870 | 0.001262 | 0.001005 |
| is_stateless_test.test | RUN | 0.134622 | 0.399607 | 0.654743 | 0.001124 | 0.001255 | 0.001221 |
| is_signed_test.test | RUN | 0.090506 | 0.226246 | 0.335314 | 0.001415 | 0.001080 | 0.001118 |
| is_scoped_enum_test.test | RUN | 0.087525 | 0.210818 | 0.282122 | 0.001223 | 0.001228 | 0.001166 |
| is_scalar_test.test | RUN | 0.116733 | 0.363610 | 0.572494 | 0.001125 | 0.001185 | 0.001207 |
| is_same_test.test | RUN | 0.090342 | 0.226576 | 0.308224 | 0.001422 | 0.001256 | 0.001100 |
| is_rvalue_reference_test.test | RUN | 0.095400 | 0.245881 | 0.351741 | 0.001238 | 0.001201 | 0.001166 |
| is_reference_test.test | RUN | 0.093726 | 0.254094 | 0.378072 | 0.001150 | 0.001160 | 0.001226 |
| is_polymorphic_test.test | RUN | 0.097905 | 0.257907 | 0.388533 | 0.001213 | 0.001210 | 0.001249 |
| is_pointer_test.test | RUN | 0.094799 | 0.259100 | 0.365116 | 0.001309 | 0.001278 | 0.001161 |
| is_pod_test.test | RUN | 0.125522 | 0.417783 | 0.694890 | 0.001380 | 0.001218 | 0.001091 |
| is_object_test.test | RUN | 0.087642 | 0.214199 | 0.283556 | 0.001109 | 0.001359 | 0.001171 |
| is_nothrow_swappable_test.test | RUN | 0.130055 | 0.392180 | 0.653823 | 0.001175 | 0.001266 | 0.001204 |
| is_nothrow_move_constructible_test.test | RUN | 0.120819 | 0.391975 | 0.639232 | 0.001199 | 0.001283 | 0.001246 |
| is_nothrow_move_assignable_test.test | RUN | 0.121788 | 0.395116 | 0.652944 | 0.001088 | 0.001075 | 0.001091 |
| is_noncopyable_test.test | RUN | 0.087222 | 0.222261 | 0.297852 | 0.001224 | 0.001241 | 0.001088 |
| is_member_pointer_test.test | RUN | 0.088300 | 0.219348 | 0.307588 | 0.001082 | 0.001241 | 0.001085 |
| is_member_obj_test.test | RUN | 0.087864 | 0.224344 | 0.317075 | 0.001119 | 0.001026 | 0.001175 |
| is_member_func_test.test | RUN | 0.091470 | 0.241335 | 0.336953 | 0.001178 | 0.001260 | 0.001071 |
| is_lvalue_reference_test.test | RUN | 0.092082 | 0.246455 | 0.371290 | 0.001100 | 0.001061 | 0.001172 |
| is_list_constructible_test.test | RUN | 0.107407 | 0.290528 | 0.403397 | 0.001079 | 0.000977 | 0.001218 |
| is_integral_test.test | RUN | 0.107629 | 0.347880 | 0.562769 | 0.001341 | 0.001204 | 0.001162 |
| is_fundamental_test.test | RUN | 0.110741 | 0.356083 | 0.579857 | 0.000930 | 0.001228 | 0.001080 |
| is_function_test.test | RUN | 0.087314 | 0.237134 | 0.332900 | 0.001181 | 0.001088 | 0.001068 |
| is_floating_point_test.test | RUN | 0.094243 | 0.251285 | 0.365471 | 0.001179 | 0.001238 | 0.001328 |
| is_float_test.test | RUN | 0.091907 | 0.251422 | 0.376186 | 0.001321 | 0.001278 | 0.001313 |
| is_final_test.test | RUN | 0.092807 | 0.250623 | 0.380636 | 0.001151 | 0.001154 | 0.001078 |
| is_enum_test.test | RUN | 0.086320 | 0.213980 | 0.295009 | 0.001025 | 0.001177 | 0.001164 |
| is_empty_test.test | RUN | 0.091732 | 0.243389 | 0.340840 | 0.001013 | 0.001323 | 0.001192 |
| is_detected_test.test | RUN | 0.084424 | 0.204882 | 0.263416 | 0.001342 | 0.001232 | 0.001150 |
| is_detected_exact_test.test | RUN | 0.081885 | 0.199295 | 0.271659 | 0.001103 | 0.001108 | 0.001174 |
| is_destructible_test.test | RUN | 0.120694 | 0.391962 | 0.645310 | 0.001350 | 0.001175 | 0.001144 |
| is_default_constr_test.test | RUN | 0.124652 | 0.408606 | 0.659549 | 0.001069 | 0.001246 | 0.001216 |
| is_copy_constructible_test.test | RUN | 0.129007 | 0.422199 | 0.690907 | 0.001247 | 0.001177 | 0.001149 |
| is_copy_assignable_test.test | RUN | 0.128538 | 0.422013 | 0.693690 | 0.001054 | 0.001073 | 0.001235 |
| is_convertible_test.test | RUN | 0.123938 | 0.373842 | 0.567947 | 0.001180 | 0.001312 | 0.001094 |
| is_constructible_test.test | RUN | 0.100969 | 0.276491 | 0.395503 | 0.001142 | 0.001224 | 0.001143 |
| is_const_test.test | RUN | 0.089034 | 0.233353 | 0.330084 | 0.001372 | 0.001167 | 0.001156 |
| is_compound_test.test | RUN | 0.084783 | 0.208661 | 0.272178 | 0.001043 | 0.001114 | 0.001175 |
| is_complex_test.test | RUN | 0.117954 | 0.268943 | 0.394995 | 0.001106 | 0.001170 | 0.001282 |
| is_complete_test.test | RUN | 0.101984 | 0.281035 | 0.435132 | 0.001145 | 0.001169 | 0.001070 |
| is_class_test.test | RUN | 0.094644 | 0.252113 | 0.364364 | 0.001135 | 0.001224 | 0.000994 |
| is_bounded_array_test.test | RUN | 0.088578 | 0.223013 | 0.314667 | 0.001354 | 0.001252 | 0.001179 |
| is_base_of_test.test | RUN | 0.093608 | 0.240785 | 0.360639 | 0.001152 | 0.001266 | 0.001150 |
| is_base_and_derived_test.test | RUN | 0.094604 | 0.243606 | 0.343835 | 0.001154 | 0.001250 | 0.001128 |
| is_assignable_test.test | RUN | 0.112461 | 0.343126 | 0.521778 | 0.001209 | 0.001080 | 0.001101 |
| is_array_test.test | RUN | 0.089323 | 0.235179 | 0.334224 | 0.001140 | 0.001218 | 0.001081 |
| is_arithmetic_test.test | RUN | 0.111321 | 0.344319 | 0.546346 | 0.001105 | 0.001208 | 0.001159 |
| is_abstract_test.test | RUN | 0.206671 | 0.912165 | 2.032744 | 0.001188 | 0.001298 | 0.001128 |
| integral_constant_test.test | RUN | 0.013796 | 0.036659 | 0.039118 | 0.000511 | 0.000484 | 0.001128 |
| has_virtual_destructor_test.test | RUN | 0.093630 | 0.271182 | 0.416696 | 0.001152 | 0.001169 | 0.001121 |
| has_unary_plus_test.test | RUN | 0.181155 | 0.974299 | 1.455342 | 0.001244 | 0.001155 | 0.001139 |
| has_unary_minus_test.test | RUN | 0.187147 | 0.937635 | 1.430576 | 0.001240 | 0.001185 | 0.001103 |
| has_trivial_move_constructor_test.test | RUN | 0.125386 | 0.414475 | 0.688364 | 0.001379 | 0.001153 | 0.001363 |
| has_trivial_move_assign_test.test | RUN | 0.124905 | 0.389835 | 0.661732 | 0.001123 | 0.001150 | 0.001200 |
| has_trivial_destructor_test.test | RUN | 0.118895 | 0.411894 | 0.661529 | 0.001230 | 0.001320 | 0.001095 |
| has_trivial_copy_test.test | RUN | 0.128161 | 0.434201 | 0.699446 | 0.001284 | 0.001299 | 0.001258 |
| has_trivial_constr_test.test | RUN | 0.127097 | 0.431363 | 0.692502 | 0.001201 | 0.001385 | 0.001176 |
| has_trivial_assign_test.test | RUN | 0.125076 | 0.430084 | 0.685132 | 0.001274 | 0.001213 | 0.001121 |
| has_right_shift_test.test | RUN | 0.196710 | 0.776395 | 1.544402 | 0.001342 | 0.001240 | 0.001217 |
| has_right_shift_assign_test.test | RUN | 0.187086 | 0.742601 | 1.464794 | 0.001051 | 0.000989 | 0.001263 |
| has_prefix_classes3_test.test | RUN | 0.137265 | 0.448570 | 0.752305 | 0.001352 | 0.001205 | 0.001198 |
| has_prefix_classes2_test.test | RUN | 0.136709 | 0.434336 | 0.753701 | 0.001015 | 0.001142 | 0.001287 |
| has_prefix_classes1_test.test | RUN | 0.138017 | 0.436905 | 0.726297 | 0.001130 | 0.001186 | 0.001125 |
| has_prefix_classes0_test.test | RUN | 0.138620 | 0.438527 | 0.740209 | 0.001206 | 0.001185 | 0.001289 |
| has_pre_increment_test.test | RUN | 0.185649 | 0.953668 | 1.445498 | 0.001083 | 0.000980 | 0.001354 |
| has_pre_decrement_test.test | RUN | 0.186214 | 0.937671 | 1.481849 | 0.001095 | 0.001119 | 0.001170 |
| has_postfix_classes3_test.test | RUN | 0.131358 | 0.443529 | 0.740853 | 0.000945 | 0.001127 | 0.001076 |
| has_postfix_classes2_test.test | RUN | 0.137226 | 0.443575 | 0.749266 | 0.001332 | 0.001047 | 0.001128 |
| has_postfix_classes1_test.test | RUN | 0.136457 | 0.445660 | 0.754367 | 0.001158 | 0.001205 | 0.001066 |
| has_postfix_classes0_test.test | RUN | 0.134639 | 0.446562 | 0.744019 | 0.001152 | 0.001198 | 0.001198 |
| has_post_increment_test.test | RUN | 0.187443 | 0.960054 | 1.494246 | 0.001216 | 0.001256 | 0.001263 |
| has_post_decrement_test.test | RUN | 0.185525 | 0.950078 | 1.487817 | 0.001113 | 0.001218 | 0.001174 |
| has_plus_test.test | RUN | 0.188321 | 0.745714 | 1.471748 | 0.001173 | 0.001311 | 0.001395 |
| has_plus_assign_test.test | RUN | 0.194971 | 0.737500 | 1.484919 | 0.001137 | 0.001206 | 0.001225 |
| has_operator_new_test.test | RUN | 0.125987 | 0.395306 | 0.668475 | 0.001164 | 0.001385 | 0.001172 |
| has_nothrow_destructor_test.test | RUN | 0.127686 | 0.426485 | 0.730518 | 0.001080 | 0.001264 | 0.001268 |
| has_nothrow_copy_test.test | RUN | 0.124433 | 0.415688 | 0.694690 | 0.001121 | 0.001263 | 0.001143 |
| has_nothrow_constr_test.test | RUN | 0.120325 | 0.401430 | 0.672451 | 0.001123 | 0.001162 | 0.001143 |
| has_nothrow_assign_test.test | RUN | 0.119227 | 0.405784 | 0.674341 | 0.001215 | 0.001173 | 0.001275 |
| has_not_equal_to_test.test | RUN | 0.183283 | 0.939797 | 1.513367 | 0.001251 | 0.001231 | 0.001301 |
| has_negate_test.test | RUN | 0.176794 | 0.721855 | 1.374035 | 0.001251 | 0.001364 | 0.001160 |
| has_multiplies_test.test | RUN | 0.183471 | 0.736081 | 1.498169 | 0.001149 | 0.001143 | 0.001187 |
| has_multiplies_assign_test.test | RUN | 0.186898 | 0.742768 | 1.480323 | 0.001264 | 0.001239 | 0.001112 |
| has_modulus_test.test | RUN | 0.187008 | 0.736779 | 1.468628 | 0.001270 | 0.001271 | 0.001320 |
| has_modulus_assign_test.test | RUN | 0.185726 | 0.734430 | 1.453482 | 0.001347 | 0.001248 | 0.001137 |
| has_minus_test.test | RUN | 0.194305 | 0.747645 | 1.510378 | 0.001137 | 0.001272 | 0.001193 |
| has_minus_assign_test.test | RUN | 0.197513 | 0.752935 | 1.502910 | 0.001224 | 0.001326 | 0.001121 |
| has_logical_or_test.test | RUN | 0.183443 | 0.746279 | 1.468842 | 0.001232 | 0.001116 | 0.001268 |
| has_logical_not_test.test | RUN | 0.182696 | 0.732072 | 1.406234 | 0.001152 | 0.001284 | 0.001259 |
| has_logical_and_test.test | RUN | 0.188942 | 0.764329 | 1.505442 | 0.001134 | 0.001249 | 0.001278 |
| has_less_test.test | RUN | 0.191576 | 0.939992 | 1.501594 | 0.001151 | 0.001268 | 0.001048 |
| has_less_equal_test.test | RUN | 0.187442 | 0.939470 | 1.472857 | 0.001107 | 0.001091 | 0.001203 |
| has_left_shift_test.test | RUN | 0.206621 | 0.939586 | 1.824885 | 0.001226 | 0.001250 | 0.001126 |
| has_left_shift_assign_test.test | RUN | 0.187896 | 0.736564 | 1.495506 | 0.001087 | 0.001192 | 0.001066 |
| has_greater_test.test | RUN | 0.185990 | 0.940390 | 1.488009 | 0.001262 | 0.001288 | 0.001110 |
| has_greater_equal_test.test | RUN | 0.190197 | 0.940901 | 1.425259 | 0.001330 | 0.001209 | 0.001161 |
| has_equal_to_test.test | RUN | 0.186598 | 0.943555 | 1.497436 | 0.001194 | 0.001133 | 0.001260 |
| has_divides_test.test | RUN | 0.181352 | 0.734446 | 1.417549 | 0.001065 | 0.001285 | 0.001071 |
| has_divides_assign_test.test | RUN | 0.191544 | 0.736077 | 1.470451 | 0.001304 | 0.001213 | 0.001105 |
| has_dereference_test.test | RUN | 0.181912 | 0.713743 | 1.370235 | 0.001274 | 0.001157 | 0.001272 |
| has_complement_test.test | RUN | 0.180827 | 0.955668 | 1.480551 | 0.001190 | 0.001301 | 0.001233 |
| has_bit_xor_test.test | RUN | 0.182188 | 0.741652 | 1.421306 | 0.001148 | 0.001085 | 0.001168 |
| has_bit_xor_assign_test.test | RUN | 0.181832 | 0.723472 | 1.473944 | 0.001294 | 0.001153 | 0.001188 |
| has_bit_or_test.test | RUN | 0.184994 | 0.744407 | 1.416309 | 0.001391 | 0.001269 | 0.001162 |
| has_bit_or_assign_test.test | RUN | 0.192765 | 0.746425 | 1.419002 | 0.001206 | 0.001093 | 0.001228 |
| has_bit_and_test.test | RUN | 0.189470 | 0.735273 | 1.486047 | 0.001214 | 0.001262 | 0.001209 |
| has_bit_and_assign_test.test | RUN | 0.197412 | 0.725160 | 1.476054 | 0.001352 | 0.001237 | 0.001281 |
| has_binary_classes9_test.test | RUN | 0.211735 | 0.893419 | 1.627881 | 0.001200 | 0.001185 | 0.001136 |
| has_binary_classes8_test.test | RUN | 0.212928 | 0.894188 | 1.634416 | 0.001388 | 0.001216 | 0.001132 |
| has_binary_classes7_test.test | RUN | 0.214002 | 0.869011 | 1.701857 | 0.001011 | 0.001207 | 0.001252 |
| has_binary_classes6_test.test | RUN | 0.210190 | 0.837107 | 1.697709 | 0.001266 | 0.001180 | 0.001225 |
| has_binary_classes5_test.test | RUN | 0.202638 | 0.872793 | 1.615241 | 0.001438 | 0.001187 | 0.001254 |
| has_binary_classes4_test.test | RUN | 0.205133 | 0.888674 | 1.689357 | 0.001151 | 0.001106 | 0.001242 |
| has_binary_classes3_test.test | RUN | 0.200213 | 0.891751 | 1.624891 | 0.001172 | 0.001282 | 0.001056 |
| has_binary_classes2_test.test | RUN | 0.205314 | 0.901479 | 1.668325 | 0.001346 | 0.001256 | 0.001186 |
| has_binary_classes1_test.test | RUN | 0.209780 | 0.895527 | 1.623790 | 0.001293 | 0.001276 | 0.001168 |
| has_binary_classes0_test.test | RUN | 0.211077 | 0.900383 | 1.659294 | 0.001095 | 0.001167 | 0.001183 |
| function_traits_test.test | RUN | 0.097240 | 0.238937 | 0.335555 | 0.001306 | 0.001327 | 0.001411 |
| floating_point_promotion_test.test | RUN | 0.086945 | 0.234561 | 0.335537 | 0.001096 | 0.001323 | 0.001122 |
| extent_test.test | RUN | 0.092703 | 0.238007 | 0.339907 | 0.001188 | 0.001327 | 0.001066 |
| enable_if_test.test | RUN | 0.082994 | 0.199025 | 0.261145 | 0.001154 | 0.001249 | 0.001057 |
| disjunction_test.test | RUN | 0.086300 | 0.211943 | 0.289411 | 0.001103 | 0.001301 | 0.001317 |
| detected_test.test | RUN | 0.083866 | 0.198123 | 0.260947 | 0.001140 | 0.001209 | 0.001310 |
| detected_or_test.test | RUN | 0.085942 | 0.212439 | 0.277753 | 0.001236 | 0.001271 | 0.001271 |
| decay_test.test | RUN | 0.228349 | 0.796120 | 1.623000 | 0.001069 | 0.001123 | 0.001166 |
| cxx14_aliases_test.test | RUN | 0.136580 | 0.302530 | 0.432359 | 0.001216 | 0.001173 | 0.000997 |
| copy_reference_test.test | RUN | 0.086780 | 0.206532 | 0.279035 | 0.001142 | 0.001287 | 0.001097 |
| copy_cv_test.test | RUN | 0.088529 | 0.223013 | 0.315630 | 0.001206 | 0.001107 | 0.001179 |
| copy_cv_ref_test.test | RUN | 0.126491 | 0.359295 | 0.639364 | 0.000979 | 0.001118 | 0.001217 |
| conjunction_test.test | RUN | 0.086096 | 0.212376 | 0.287790 | 0.001251 | 0.001259 | 0.001127 |
| conditional_test.test | RUN | 0.086218 | 0.203749 | 0.278574 | 0.001239 | 0.001096 | 0.001131 |
| common_type_test.test | RUN | 0.118506 | 0.317797 | 0.543261 | 0.001226 | 0.001060 | 0.001190 |
| common_type_sfinae_test.test | RUN | 0.085182 | 0.196396 | 0.251379 | 0.001236 | 0.001123 | 0.001078 |
| common_type_sfinae2_test.test | RUN | 0.087630 | 0.210116 | 0.285216 | 0.001063 | 0.000804 | 0.001054 |
| common_type_6_test.test | RUN | 0.089845 | 0.209765 | 0.295022 | 0.001113 | 0.001139 | 0.001114 |
| common_type_5_test.test | RUN | 0.092566 | 0.210263 | 0.286317 | 0.001216 | 0.001394 | 0.001126 |
| common_type_4_test.test | RUN | 0.097452 | 0.232036 | 0.338935 | 0.001219 | 0.001031 | 0.001165 |
| common_type_3_test.test | RUN | 0.083312 | 0.194347 | 0.248795 | 0.001196 | 0.001055 | 0.001144 |
| common_type_2_test.test | RUN | 0.115186 | 0.314741 | 0.531606 | 0.001140 | 0.001195 | 0.001051 |
| alignment_of_test.test | RUN | 0.094003 | 0.250742 | 0.338844 | 0.001183 | 0.001272 | 0.001249 |
| alignment_of_a2_test.test | RUN | 0.094229 | 0.246159 | 0.354672 | 0.001257 | 0.001234 | 0.001051 |
| aligned_storage_test.test | RUN | 0.099897 | 0.246550 | 0.315692 | 0.001315 | 0.001104 | 0.001236 |
| aligned_storage_empy_test.test | RUN | 0.109037 | 0.278343 | 0.426606 | 0.001121 | 0.001200 | 0.001089 |
| aligned_storage_a2_test.test | RUN | 0.097087 | 0.248927 | 0.322739 | 0.001210 | 0.001276 | 0.001219 |
| add_volatile_test.test | RUN | 0.200829 | 0.703962 | 1.489935 | 0.001330 | 0.001256 | 0.001303 |
| add_rvalue_reference_test.test | RUN | 0.221923 | 0.793253 | 1.719530 | 0.001298 | 0.001320 | 0.001263 |
| add_reference_test.test | RUN | 0.224755 | 0.785491 | 1.676154 | 0.001072 | 0.001170 | 0.001305 |
| add_pointer_test.test | RUN | 0.142273 | 0.449465 | 0.891166 | 0.001138 | 0.001165 | 0.001231 |
| add_lvalue_reference_test.test | RUN | 0.223812 | 0.773048 | 1.679991 | 0.001242 | 0.001194 | 0.001198 |
| add_cv_test.test | RUN | 0.211608 | 0.744739 | 1.538516 | 0.001359 | 0.001280 | 0.001194 |
| add_const_test.test | RUN | 0.211835 | 0.739551 | 1.595274 | 0.001137 | 0.001201 | 0.001214 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.080086 | 0.191996 | 0.257588 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.083160 | 0.197179 | 0.266006 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.077959 | 0.183643 | 0.255957 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.081066 | 0.187049 | 0.246873 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.081828 | 0.193452 | 0.250630 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.081564 | 0.185974 | 0.245374 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.080727 | 0.192929 | 0.252028 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.080828 | 0.187867 | 0.248191 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.080469 | 0.189629 | 0.253595 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.081262 | 0.182990 | 0.255031 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.079053 | 0.189821 | 0.247589 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.078894 | 0.189940 | 0.246564 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.080654 | 0.192445 | 0.251120 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.079593 | 0.184852 | 0.253015 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.078393 | 0.189046 | 0.243991 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.079838 | 0.186810 | 0.251941 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.075787 | 0.188936 | 0.253293 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.080968 | 0.191671 | 0.248616 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.077844 | 0.190587 | 0.249600 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.079890 | 0.186537 | 0.253777 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.080551 | 0.189670 | 0.252487 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.080997 | 0.191477 | 0.245310 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.124508 | 0.408358 | 0.694332 | 0.001156 | 0.001330 | 0.001381 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.121057 | 0.401248 | 0.684986 | 0.001222 | 0.001300 | 0.001288 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.124871 | 0.413121 | 0.668498 | 0.001068 | 0.000819 | 0.001167 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.124261 | 0.403809 | 0.681331 | 0.000818 | 0.000892 | 0.000784 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.086809 | 0.288440 | 0.428432 | 0.000875 | 0.000813 | 0.000914 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.998×, 1.002× | 0.993× |
| clang | 1.029× | 1.031×, 1.026× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000795s | 0.000761s | 0.000800s | byte equality observed |
| add_cv_test.test | 10 | 0.000775s | 0.000804s | 0.000807s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000784s | 0.000811s | 0.000803s | byte equality observed |
| add_pointer_test.test | 10 | 0.000793s | 0.000770s | 0.000808s | byte equality observed |
| add_reference_test.test | 10 | 0.000782s | 0.000787s | 0.000784s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000817s | 0.000779s | 0.000795s | byte equality observed |
| add_volatile_test.test | 10 | 0.000813s | 0.000758s | 0.000783s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000830s | 0.000852s | 0.000845s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000804s | 0.000793s | 0.000817s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000821s | 0.000834s | 0.000849s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000796s | 0.000775s | 0.000803s | byte equality observed |
| alignment_of_test.test | 10 | 0.000775s | 0.000774s | 0.000797s | byte equality observed |
| common_type_2_test.test | 10 | 0.000810s | 0.000767s | 0.000792s | byte equality observed |
| common_type_3_test.test | 10 | 0.000783s | 0.000778s | 0.000817s | byte equality observed |
| common_type_4_test.test | 10 | 0.000771s | 0.000761s | 0.000825s | byte equality observed |
| common_type_5_test.test | 10 | 0.000798s | 0.000781s | 0.000816s | byte equality observed |
| common_type_6_test.test | 10 | 0.000798s | 0.000768s | 0.000810s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000804s | 0.000778s | 0.000802s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000791s | 0.000772s | 0.000800s | byte equality observed |
| common_type_test.test | 10 | 0.000783s | 0.000784s | 0.000803s | byte equality observed |
| conditional_test.test | 10 | 0.000779s | 0.000755s | 0.000796s | byte equality observed |
| conjunction_test.test | 10 | 0.000779s | 0.000786s | 0.000800s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000792s | 0.000795s | 0.000793s | byte equality observed |
| copy_cv_test.test | 10 | 0.000776s | 0.000782s | 0.000792s | byte equality observed |
| copy_reference_test.test | 10 | 0.000780s | 0.000785s | 0.000774s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000788s | 0.000786s | 0.000780s | byte equality observed |
| decay_test.test | 10 | 0.000813s | 0.000776s | 0.000798s | byte equality observed |
| detected_or_test.test | 10 | 0.000792s | 0.000778s | 0.000801s | byte equality observed |
| detected_test.test | 10 | 0.000762s | 0.000762s | 0.000789s | byte equality observed |
| disjunction_test.test | 10 | 0.000780s | 0.000786s | 0.000823s | byte equality observed |
| enable_if_test.test | 10 | 0.000780s | 0.000779s | 0.000827s | byte equality observed |
| extent_test.test | 10 | 0.000779s | 0.000768s | 0.000806s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000779s | 0.000767s | 0.000834s | byte equality observed |
| function_traits_test.test | 10 | 0.000809s | 0.000789s | 0.000833s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000810s | 0.000804s | 0.000802s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000808s | 0.000771s | 0.000788s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000800s | 0.000775s | 0.000780s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000778s | 0.000775s | 0.000789s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000805s | 0.000773s | 0.000765s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000788s | 0.000769s | 0.000790s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000794s | 0.000772s | 0.000815s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000795s | 0.000754s | 0.000784s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000778s | 0.000750s | 0.000787s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000805s | 0.000803s | 0.000784s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000814s | 0.000789s | 0.000783s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000792s | 0.000791s | 0.000796s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000800s | 0.000809s | 0.000798s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000791s | 0.000786s | 0.000816s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000786s | 0.000810s | 0.000815s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000782s | 0.000807s | 0.000803s | byte equality observed |
| has_complement_test.test | 10 | 0.000798s | 0.000790s | 0.000805s | byte equality observed |
| has_dereference_test.test | 10 | 0.000805s | 0.000785s | 0.000790s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000786s | 0.000770s | 0.000774s | byte equality observed |
| has_divides_test.test | 10 | 0.000770s | 0.000782s | 0.000783s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000771s | 0.000772s | 0.000768s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000791s | 0.000779s | 0.000806s | byte equality observed |
| has_greater_test.test | 10 | 0.000788s | 0.000769s | 0.000828s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000780s | 0.000795s | 0.000782s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000790s | 0.000801s | 0.000775s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000779s | 0.000797s | 0.000805s | byte equality observed |
| has_less_test.test | 10 | 0.000756s | 0.000803s | 0.000799s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000792s | 0.000796s | 0.000800s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000782s | 0.000814s | 0.000815s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000783s | 0.000774s | 0.000780s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000792s | 0.000801s | 0.000792s | byte equality observed |
| has_minus_test.test | 10 | 0.000792s | 0.000768s | 0.000794s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000772s | 0.000767s | 0.000778s | byte equality observed |
| has_modulus_test.test | 10 | 0.000791s | 0.000760s | 0.000796s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000798s | 0.000781s | 0.000815s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000792s | 0.000759s | 0.000798s | byte equality observed |
| has_negate_test.test | 10 | 0.000807s | 0.000777s | 0.000797s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000781s | 0.000786s | 0.000793s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000780s | 0.000791s | 0.000778s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000771s | 0.000775s | 0.000773s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000780s | 0.000779s | 0.000771s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000764s | 0.000784s | 0.000805s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000763s | 0.000772s | 0.000813s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000798s | 0.000787s | 0.000814s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000799s | 0.000796s | 0.000816s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000794s | 0.000802s | 0.000804s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000782s | 0.000791s | 0.000818s | byte equality observed |
| has_plus_test.test | 10 | 0.000789s | 0.000771s | 0.000794s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000773s | 0.000793s | 0.000805s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000772s | 0.000767s | 0.000770s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000793s | 0.000784s | 0.000772s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000791s | 0.000780s | 0.000802s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000806s | 0.000811s | 0.000791s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000808s | 0.000816s | 0.000795s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000798s | 0.000816s | 0.000774s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000795s | 0.000821s | 0.000793s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000799s | 0.000819s | 0.000768s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000778s | 0.000777s | 0.000812s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000791s | 0.000822s | 0.000819s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000790s | 0.000793s | 0.000817s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000816s | 0.000803s | 0.000802s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000790s | 0.000779s | 0.000809s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000806s | 0.000823s | 0.000819s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000826s | 0.000824s | 0.000857s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000828s | 0.000824s | 0.000845s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000788s | 0.000762s | 0.000813s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000782s | 0.000771s | 0.000791s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000797s | 0.000773s | 0.000786s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000772s | 0.000765s | 0.000787s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000786s | 0.000792s | 0.000800s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000786s | 0.000795s | 0.000816s | byte equality observed |
| integral_constant_test.test | 10 | 0.000381s | 0.000364s | 0.000780s | byte equality observed |
| is_abstract_test.test | 10 | 0.000779s | 0.000783s | 0.000803s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000786s | 0.000763s | 0.000811s | byte equality observed |
| is_array_test.test | 10 | 0.000800s | 0.000781s | 0.000812s | byte equality observed |
| is_assignable_test.test | 10 | 0.000789s | 0.000785s | 0.000815s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000789s | 0.000791s | 0.000792s | byte equality observed |
| is_base_of_test.test | 10 | 0.000789s | 0.000778s | 0.000784s | byte equality observed |
| is_bounded_array_test.test | 8 | 0.000795s | 0.000779s | 0.000778s | byte equality observed |
| is_class_test.test | 10 | 0.000785s | 0.000791s | 0.000792s | byte equality observed |
| is_complete_test.test | 10 | 0.000806s | 0.000785s | 0.000790s | byte equality observed |
| is_complex_test.test | 10 | 0.000774s | 0.000763s | 0.000796s | byte equality observed |
| is_compound_test.test | 10 | 0.000775s | 0.000770s | 0.000824s | byte equality observed |
| is_const_test.test | 10 | 0.000768s | 0.000768s | 0.000802s | byte equality observed |
| is_constructible_test.test | 10 | 0.000791s | 0.000766s | 0.000786s | byte equality observed |
| is_convertible_test.test | 10 | 0.000794s | 0.000755s | 0.000819s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000789s | 0.000784s | 0.000822s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000786s | 0.000777s | 0.000806s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000787s | 0.000792s | 0.000794s | byte equality observed |
| is_destructible_test.test | 10 | 0.000785s | 0.000797s | 0.000796s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000780s | 0.000807s | 0.000804s | byte equality observed |
| is_detected_test.test | 10 | 0.000767s | 0.000784s | 0.000822s | byte equality observed |
| is_empty_test.test | 10 | 0.000779s | 0.000820s | 0.000802s | byte equality observed |
| is_enum_test.test | 10 | 0.000765s | 0.000793s | 0.000805s | byte equality observed |
| is_final_test.test | 10 | 0.000789s | 0.000811s | 0.000798s | byte equality observed |
| is_float_test.test | 10 | 0.000807s | 0.000787s | 0.000810s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000796s | 0.000767s | 0.000798s | byte equality observed |
| is_function_test.test | 10 | 0.000771s | 0.000762s | 0.000803s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000781s | 0.000786s | 0.000778s | byte equality observed |
| is_integral_test.test | 10 | 0.000786s | 0.000781s | 0.000799s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000790s | 0.000804s | 0.000812s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000778s | 0.000784s | 0.000785s | byte equality observed |
| is_member_func_test.test | 10 | 0.000775s | 0.000790s | 0.000792s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000785s | 0.000768s | 0.000792s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000798s | 0.000764s | 0.000797s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000786s | 0.000781s | 0.000763s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000780s | 0.000796s | 0.000778s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000784s | 0.000803s | 0.000810s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000774s | 0.000787s | 0.000817s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000787s | 0.000777s | 0.000813s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000798s | 0.000784s | 0.000808s | byte equality observed |
| is_object_test.test | 10 | 0.000779s | 0.000788s | 0.000793s | byte equality observed |
| is_pod_test.test | 10 | 0.000791s | 0.000795s | 0.000809s | byte equality observed |
| is_pointer_test.test | 10 | 0.000779s | 0.000771s | 0.000784s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000807s | 0.000787s | 0.000763s | byte equality observed |
| is_reference_test.test | 10 | 0.000796s | 0.000788s | 0.000786s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000803s | 0.000787s | 0.000796s | byte equality observed |
| is_same_test.test | 10 | 0.000783s | 0.000766s | 0.000830s | byte equality observed |
| is_scalar_test.test | 10 | 0.000796s | 0.000799s | 0.000839s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000792s | 0.000761s | 0.000807s | byte equality observed |
| is_signed_test.test | 10 | 0.000796s | 0.000762s | 0.000810s | byte equality observed |
| is_stateless_test.test | 10 | 0.000789s | 0.000795s | 0.000787s | byte equality observed |
| is_swappable_test.test | 10 | 0.000786s | 0.000795s | 0.000777s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000815s | 0.000791s | 0.000788s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000803s | 0.000791s | 0.000775s | byte equality observed |
| is_union_test.test | 10 | 0.000798s | 0.000772s | 0.000808s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000785s | 0.000796s | 0.000798s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000819s | 0.000788s | 0.000768s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000790s | 0.000786s | 0.000791s | byte equality observed |
| is_void_test.test | 10 | 0.000792s | 0.000764s | 0.000804s | byte equality observed |
| is_volatile_test.test | 10 | 0.000810s | 0.000779s | 0.000783s | byte equality observed |
| make_signed_test.test | 10 | 0.000768s | 0.000811s | 0.000804s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000810s | 0.000803s | 0.000778s | byte equality observed |
| make_void_test.test | 10 | 0.000791s | 0.000799s | 0.000790s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000372s | 0.000379s | 0.000803s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000375s | 0.000371s | 0.000807s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000372s | 0.000363s | 0.000783s | byte equality observed |
| negation_test.test | 10 | 0.000779s | 0.000775s | 0.000797s | byte equality observed |
| promote_basic_test.test | 10 | 0.000374s | 0.000367s | 0.000803s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000382s | 0.000371s | 0.000774s | byte equality observed |
| promote_enum_test.test | 10 | 0.000372s | 0.000387s | 0.000779s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000363s | 0.000366s | 0.000744s | byte equality observed |
| rank_test.test | 10 | 0.000779s | 0.000768s | 0.000769s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000782s | 0.000786s | 0.000777s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000789s | 0.000780s | 0.000787s | byte equality observed |
| remove_const_test.test | 10 | 0.000782s | 0.000798s | 0.000818s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000785s | 0.000776s | 0.000801s | byte equality observed |
| remove_cv_test.test | 10 | 0.000786s | 0.000802s | 0.000810s | byte equality observed |
| remove_extent_test.test | 10 | 0.000791s | 0.000796s | 0.000779s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000778s | 0.000789s | 0.000786s | byte equality observed |
| remove_reference_test.test | 10 | 0.000787s | 0.000772s | 0.000795s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000776s | 0.000759s | 0.000782s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000771s | 0.000769s | 0.000806s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000775s | 0.000789s | 0.000788s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000786s | 0.000777s | 0.000803s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000781s | 0.000776s | 0.000786s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000797s | 0.000795s | 0.000806s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000786s | 0.000791s | 0.000824s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000790s | 0.000783s | 0.000805s | byte equality observed |
| type_identity_test.test | 10 | 0.000780s | 0.000785s | 0.000792s | byte equality observed |
| type_traits_test.test | 10 | 0.000374s | 0.000371s | 0.000807s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000824s | 0.000834s | 0.000845s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
