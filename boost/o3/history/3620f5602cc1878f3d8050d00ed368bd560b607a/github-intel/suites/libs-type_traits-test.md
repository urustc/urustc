# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.093718 | 0.276001 | 0.377801 | 0.001284 | 0.001350 | 0.001149 |
| type_traits_test.test | RUN | 0.128636 | 0.279045 | 0.363730 | 0.000480 | 0.000394 | 0.001040 |
| type_identity_test.test | RUN | 0.246800 | 0.937958 | 1.976500 | 0.001110 | 0.001252 | 0.001129 |
| tricky_rvalue_test.test | RUN | 0.086031 | 0.215652 | 0.293043 | 0.001193 | 0.001168 | 0.001070 |
| tricky_partial_spec_test.test | RUN | 0.104403 | 0.302862 | 0.469089 | 0.001106 | 0.001089 | 0.001112 |
| tricky_is_enum_test.test | RUN | 0.083446 | 0.203778 | 0.270066 | 0.001375 | 0.001270 | 0.001180 |
| tricky_incomplete_type_test.test | RUN | 0.133130 | 0.313171 | 0.435834 | 0.001031 | 0.001102 | 0.001050 |
| tricky_function_type_test.test | RUN | 0.110846 | 0.327457 | 0.505927 | 0.001099 | 0.001170 | 0.001124 |
| tricky_add_pointer_test.test | RUN | 0.164429 | 0.561934 | 1.110269 | 0.001127 | 0.001176 | 0.001154 |
| tricky_abstract_type_test.test | RUN | 0.084293 | 0.204102 | 0.278873 | 0.001108 | 0.001078 | 0.001246 |
| remove_volatile_test.test | RUN | 0.220944 | 0.815718 | 1.752538 | 0.001136 | 0.001284 | 0.001092 |
| remove_reference_test.test | RUN | 0.227727 | 0.842959 | 1.860853 | 0.001209 | 0.001180 | 0.001133 |
| remove_pointer_test.test | RUN | 0.239687 | 0.898048 | 1.972948 | 0.001180 | 0.001235 | 0.001047 |
| remove_extent_test.test | RUN | 0.229529 | 0.854224 | 1.892744 | 0.001288 | 0.001204 | 0.001222 |
| remove_cv_test.test | RUN | 0.232315 | 0.860068 | 1.840124 | 0.001102 | 0.001178 | 0.001269 |
| remove_cv_ref_test.test | RUN | 0.480309 | 2.076706 | 4.468354 | 0.001143 | 0.001058 | 0.001161 |
| remove_const_test.test | RUN | 0.222324 | 0.802655 | 1.726500 | 0.001230 | 0.001161 | 0.001138 |
| remove_bounds_test.test | RUN | 0.234261 | 0.858320 | 1.833984 | 0.001063 | 0.001136 | 0.001202 |
| remove_all_extents_test.test | RUN | 0.232123 | 0.852910 | 1.854200 | 0.001170 | 0.001238 | 0.000972 |
| rank_test.test | RUN | 0.087035 | 0.209394 | 0.280522 | 0.001122 | 0.001106 | 0.001131 |
| promote_mpl_test.test | RUN | 0.072589 | 0.187852 | 0.205640 | 0.000430 | 0.000456 | 0.001192 |
| promote_enum_test.test | RUN | 0.016546 | 0.043495 | 0.051694 | 0.000485 | 0.000391 | 0.001172 |
| promote_enum_msvc_bug_test.test | RUN | 0.014409 | 0.037151 | 0.043062 | 0.000436 | 0.000451 | 0.001208 |
| promote_basic_test.test | RUN | 0.018661 | 0.051329 | 0.048688 | 0.000460 | 0.000486 | 0.001029 |
| negation_test.test | RUN | 0.085184 | 0.192974 | 0.252508 | 0.001123 | 0.001074 | 0.001025 |
| mpl_interop_test3.test | RUN | 0.068296 | 0.187465 | 0.193453 | 0.000486 | 0.000460 | 0.001156 |
| mpl_interop_test2.test | RUN | 0.023636 | 0.051784 | 0.053235 | 0.000496 | 0.000478 | 0.001053 |
| mpl_interop_test1.test | RUN | 0.012607 | 0.036051 | 0.038533 | 0.000479 | 0.000501 | 0.001073 |
| make_void_test.test | RUN | 0.084035 | 0.210799 | 0.295047 | 0.001320 | 0.001133 | 0.001124 |
| make_unsigned_test.test | RUN | 0.101051 | 0.275329 | 0.409871 | 0.001239 | 0.001060 | 0.001106 |
| make_signed_test.test | RUN | 0.102320 | 0.276502 | 0.410420 | 0.001020 | 0.001065 | 0.001097 |
| is_volatile_test.test | RUN | 0.088947 | 0.236805 | 0.325989 | 0.000986 | 0.001188 | 0.001118 |
| is_void_test.test | RUN | 0.082617 | 0.218566 | 0.313545 | 0.001227 | 0.001303 | 0.001265 |
| is_virtual_base_of_test.test | RUN | 0.096981 | 0.279638 | 0.430338 | 0.001194 | 0.001238 | 0.001135 |
| is_unsigned_test.test | RUN | 0.083677 | 0.228771 | 0.322179 | 0.001092 | 0.001003 | 0.001047 |
| is_unscoped_enum_test.test | RUN | 0.086743 | 0.204523 | 0.278719 | 0.001084 | 0.001056 | 0.001107 |
| is_union_test.test | RUN | 0.093751 | 0.259227 | 0.387671 | 0.001178 | 0.001254 | 0.001090 |
| is_unbounded_array_test.test | RUN | 0.082590 | 0.222393 | 0.310279 | 0.001111 | 0.001106 | 0.001208 |
| is_trivially_copyable_test.test | RUN | 0.141955 | 0.455430 | 0.776111 | 0.001090 | 0.001185 | 0.001110 |
| is_swappable_test.test | RUN | 0.115437 | 0.343181 | 0.587013 | 0.001018 | 0.001273 | 0.001270 |
| is_stateless_test.test | RUN | 0.131063 | 0.399462 | 0.649022 | 0.001256 | 0.000909 | 0.001162 |
| is_signed_test.test | RUN | 0.088991 | 0.229104 | 0.326169 | 0.001248 | 0.000886 | 0.001096 |
| is_scoped_enum_test.test | RUN | 0.082773 | 0.207190 | 0.275739 | 0.001248 | 0.001128 | 0.001175 |
| is_scalar_test.test | RUN | 0.113039 | 0.362897 | 0.576419 | 0.001016 | 0.001254 | 0.001097 |
| is_same_test.test | RUN | 0.085404 | 0.221645 | 0.299124 | 0.001136 | 0.001285 | 0.001204 |
| is_rvalue_reference_test.test | RUN | 0.089572 | 0.244627 | 0.350133 | 0.001158 | 0.001266 | 0.001133 |
| is_reference_test.test | RUN | 0.091487 | 0.250451 | 0.356144 | 0.001157 | 0.001118 | 0.001061 |
| is_polymorphic_test.test | RUN | 0.091620 | 0.260687 | 0.382666 | 0.001099 | 0.001177 | 0.001147 |
| is_pointer_test.test | RUN | 0.091056 | 0.254772 | 0.360420 | 0.001267 | 0.001072 | 0.001265 |
| is_pod_test.test | RUN | 0.119461 | 0.411579 | 0.636266 | 0.001095 | 0.001153 | 0.001114 |
| is_object_test.test | RUN | 0.081563 | 0.214528 | 0.293410 | 0.001100 | 0.001314 | 0.001049 |
| is_nothrow_swappable_test.test | RUN | 0.125497 | 0.387144 | 0.620426 | 0.001046 | 0.001077 | 0.001193 |
| is_nothrow_move_constructible_test.test | RUN | 0.118351 | 0.395627 | 0.641767 | 0.001284 | 0.001136 | 0.000929 |
| is_nothrow_move_assignable_test.test | RUN | 0.118413 | 0.403101 | 0.624942 | 0.001016 | 0.001120 | 0.001023 |
| is_noncopyable_test.test | RUN | 0.082133 | 0.221726 | 0.299282 | 0.001093 | 0.001291 | 0.001079 |
| is_member_pointer_test.test | RUN | 0.087601 | 0.227567 | 0.293872 | 0.001028 | 0.001247 | 0.001089 |
| is_member_obj_test.test | RUN | 0.086210 | 0.226450 | 0.313124 | 0.001217 | 0.001088 | 0.001171 |
| is_member_func_test.test | RUN | 0.088880 | 0.236459 | 0.335396 | 0.001152 | 0.001202 | 0.001111 |
| is_lvalue_reference_test.test | RUN | 0.088110 | 0.252773 | 0.358032 | 0.001148 | 0.001178 | 0.001014 |
| is_list_constructible_test.test | RUN | 0.105308 | 0.295160 | 0.392228 | 0.001074 | 0.001063 | 0.001090 |
| is_integral_test.test | RUN | 0.104659 | 0.349324 | 0.549863 | 0.000893 | 0.001310 | 0.001012 |
| is_fundamental_test.test | RUN | 0.107531 | 0.346219 | 0.560995 | 0.000954 | 0.001164 | 0.001026 |
| is_function_test.test | RUN | 0.088314 | 0.231952 | 0.332847 | 0.001090 | 0.001092 | 0.001053 |
| is_floating_point_test.test | RUN | 0.091911 | 0.254476 | 0.364350 | 0.001156 | 0.001079 | 0.000977 |
| is_float_test.test | RUN | 0.089363 | 0.256969 | 0.369110 | 0.001165 | 0.001046 | 0.001132 |
| is_final_test.test | RUN | 0.093113 | 0.254031 | 0.366674 | 0.001154 | 0.001130 | 0.001011 |
| is_enum_test.test | RUN | 0.085331 | 0.217692 | 0.289917 | 0.001122 | 0.001089 | 0.000985 |
| is_empty_test.test | RUN | 0.089928 | 0.234921 | 0.327949 | 0.001088 | 0.001322 | 0.000985 |
| is_detected_test.test | RUN | 0.082196 | 0.205229 | 0.266200 | 0.001288 | 0.001146 | 0.000987 |
| is_detected_exact_test.test | RUN | 0.084703 | 0.201881 | 0.263866 | 0.001070 | 0.001210 | 0.001020 |
| is_destructible_test.test | RUN | 0.119961 | 0.388279 | 0.647321 | 0.001149 | 0.001301 | 0.001195 |
| is_default_constr_test.test | RUN | 0.122271 | 0.401962 | 0.661435 | 0.001108 | 0.001304 | 0.001131 |
| is_copy_constructible_test.test | RUN | 0.125835 | 0.425578 | 0.704983 | 0.001249 | 0.001224 | 0.001228 |
| is_copy_assignable_test.test | RUN | 0.126206 | 0.412904 | 0.696696 | 0.001121 | 0.001159 | 0.001054 |
| is_convertible_test.test | RUN | 0.119144 | 0.379925 | 0.571299 | 0.001093 | 0.001150 | 0.001136 |
| is_constructible_test.test | RUN | 0.095183 | 0.268414 | 0.409940 | 0.001014 | 0.001192 | 0.001135 |
| is_const_test.test | RUN | 0.087249 | 0.236710 | 0.337640 | 0.001080 | 0.000999 | 0.001214 |
| is_compound_test.test | RUN | 0.081135 | 0.204700 | 0.278372 | 0.001124 | 0.001107 | 0.001126 |
| is_complex_test.test | RUN | 0.112791 | 0.269740 | 0.378840 | 0.001063 | 0.001154 | 0.001290 |
| is_complete_test.test | RUN | 0.096978 | 0.277783 | 0.419414 | 0.001104 | 0.001102 | 0.001196 |
| is_class_test.test | RUN | 0.087366 | 0.246001 | 0.357286 | 0.001126 | 0.001077 | 0.001042 |
| is_bounded_array_test.test | RUN | 0.084917 | 0.222361 | 0.307802 | 0.001025 | 0.001126 | 0.001136 |
| is_base_of_test.test | RUN | 0.089815 | 0.245341 | 0.350484 | 0.001129 | 0.001214 | 0.001141 |
| is_base_and_derived_test.test | RUN | 0.086831 | 0.240653 | 0.340481 | 0.001075 | 0.001261 | 0.001124 |
| is_assignable_test.test | RUN | 0.107046 | 0.337600 | 0.530084 | 0.001274 | 0.001246 | 0.001156 |
| is_array_test.test | RUN | 0.088677 | 0.238754 | 0.328356 | 0.001164 | 0.001109 | 0.001068 |
| is_arithmetic_test.test | RUN | 0.106234 | 0.346823 | 0.539949 | 0.001060 | 0.001273 | 0.001202 |
| is_abstract_test.test | RUN | 0.202336 | 0.922325 | 1.996566 | 0.001274 | 0.001186 | 0.001191 |
| integral_constant_test.test | RUN | 0.012168 | 0.035751 | 0.037767 | 0.000463 | 0.000513 | 0.001076 |
| has_virtual_destructor_test.test | RUN | 0.094082 | 0.266211 | 0.386908 | 0.001090 | 0.001182 | 0.001246 |
| has_unary_plus_test.test | RUN | 0.174988 | 0.973751 | 1.462784 | 0.001103 | 0.001122 | 0.001344 |
| has_unary_minus_test.test | RUN | 0.179053 | 0.936439 | 1.440544 | 0.001172 | 0.001135 | 0.001022 |
| has_trivial_move_constructor_test.test | RUN | 0.118753 | 0.414203 | 0.707089 | 0.001084 | 0.001117 | 0.001138 |
| has_trivial_move_assign_test.test | RUN | 0.117277 | 0.397895 | 0.638776 | 0.001067 | 0.001185 | 0.001121 |
| has_trivial_destructor_test.test | RUN | 0.118370 | 0.406952 | 0.679283 | 0.001164 | 0.001241 | 0.001085 |
| has_trivial_copy_test.test | RUN | 0.125128 | 0.432195 | 0.687919 | 0.001140 | 0.001336 | 0.001336 |
| has_trivial_constr_test.test | RUN | 0.123031 | 0.430894 | 0.694908 | 0.001117 | 0.001202 | 0.001118 |
| has_trivial_assign_test.test | RUN | 0.124455 | 0.420562 | 0.678228 | 0.001103 | 0.001195 | 0.001183 |
| has_right_shift_test.test | RUN | 0.186476 | 0.783631 | 1.556351 | 0.001208 | 0.001136 | 0.001094 |
| has_right_shift_assign_test.test | RUN | 0.180487 | 0.731459 | 1.448698 | 0.001164 | 0.001190 | 0.001136 |
| has_prefix_classes3_test.test | RUN | 0.129619 | 0.437409 | 0.708032 | 0.001256 | 0.001188 | 0.001158 |
| has_prefix_classes2_test.test | RUN | 0.134722 | 0.436745 | 0.700023 | 0.001108 | 0.001201 | 0.001110 |
| has_prefix_classes1_test.test | RUN | 0.133785 | 0.441982 | 0.687305 | 0.001258 | 0.001176 | 0.001122 |
| has_prefix_classes0_test.test | RUN | 0.131823 | 0.436323 | 0.733348 | 0.001112 | 0.001184 | 0.001143 |
| has_pre_increment_test.test | RUN | 0.178572 | 0.958498 | 1.412495 | 0.001172 | 0.000997 | 0.000820 |
| has_pre_decrement_test.test | RUN | 0.181317 | 0.963134 | 1.410460 | 0.001204 | 0.001026 | 0.001039 |
| has_postfix_classes3_test.test | RUN | 0.122171 | 0.448491 | 0.749537 | 0.001143 | 0.001221 | 0.001171 |
| has_postfix_classes2_test.test | RUN | 0.120400 | 0.442899 | 0.713347 | 0.001086 | 0.001101 | 0.001270 |
| has_postfix_classes1_test.test | RUN | 0.129371 | 0.437869 | 0.706320 | 0.001110 | 0.001260 | 0.001188 |
| has_postfix_classes0_test.test | RUN | 0.127690 | 0.429351 | 0.748163 | 0.001124 | 0.001180 | 0.001172 |
| has_post_increment_test.test | RUN | 0.183186 | 1.021869 | 1.439994 | 0.001112 | 0.001312 | 0.001194 |
| has_post_decrement_test.test | RUN | 0.176700 | 1.021653 | 1.444805 | 0.001085 | 0.001173 | 0.001055 |
| has_plus_test.test | RUN | 0.179612 | 0.730866 | 1.427583 | 0.001231 | 0.001148 | 0.001276 |
| has_plus_assign_test.test | RUN | 0.187730 | 0.746496 | 1.440838 | 0.001105 | 0.001258 | 0.001077 |
| has_operator_new_test.test | RUN | 0.120671 | 0.391688 | 0.644334 | 0.001191 | 0.001218 | 0.001181 |
| has_nothrow_destructor_test.test | RUN | 0.124729 | 0.429670 | 0.673393 | 0.001137 | 0.001196 | 0.001038 |
| has_nothrow_copy_test.test | RUN | 0.122612 | 0.416521 | 0.657543 | 0.001150 | 0.001098 | 0.001199 |
| has_nothrow_constr_test.test | RUN | 0.119186 | 0.397729 | 0.666072 | 0.001194 | 0.001248 | 0.001065 |
| has_nothrow_assign_test.test | RUN | 0.121565 | 0.399082 | 0.631423 | 0.001189 | 0.001241 | 0.001073 |
| has_not_equal_to_test.test | RUN | 0.186617 | 0.950644 | 1.459263 | 0.001277 | 0.001096 | 0.001167 |
| has_negate_test.test | RUN | 0.179601 | 0.711249 | 1.380960 | 0.001237 | 0.001177 | 0.001149 |
| has_multiplies_test.test | RUN | 0.182460 | 0.748291 | 1.415713 | 0.001177 | 0.001124 | 0.001155 |
| has_multiplies_assign_test.test | RUN | 0.184717 | 0.734623 | 1.407772 | 0.001170 | 0.001274 | 0.001097 |
| has_modulus_test.test | RUN | 0.184207 | 0.729756 | 1.391882 | 0.001330 | 0.001268 | 0.001106 |
| has_modulus_assign_test.test | RUN | 0.183671 | 0.733234 | 1.438863 | 0.001086 | 0.001285 | 0.001218 |
| has_minus_test.test | RUN | 0.184313 | 0.758759 | 1.434799 | 0.001056 | 0.001137 | 0.001080 |
| has_minus_assign_test.test | RUN | 0.194057 | 0.743846 | 1.439741 | 0.001268 | 0.001164 | 0.001137 |
| has_logical_or_test.test | RUN | 0.188754 | 0.738905 | 1.414022 | 0.001158 | 0.001224 | 0.001168 |
| has_logical_not_test.test | RUN | 0.178514 | 0.719718 | 1.413046 | 0.001198 | 0.001170 | 0.001086 |
| has_logical_and_test.test | RUN | 0.185181 | 0.754669 | 1.415738 | 0.001150 | 0.001200 | 0.001117 |
| has_less_test.test | RUN | 0.186729 | 0.934403 | 1.446884 | 0.001149 | 0.001256 | 0.001153 |
| has_less_equal_test.test | RUN | 0.189764 | 0.939312 | 1.418443 | 0.001334 | 0.001273 | 0.001152 |
| has_left_shift_test.test | RUN | 0.205026 | 0.938563 | 1.808955 | 0.001280 | 0.001116 | 0.001116 |
| has_left_shift_assign_test.test | RUN | 0.183978 | 0.742447 | 1.406142 | 0.001204 | 0.001300 | 0.001097 |
| has_greater_test.test | RUN | 0.183067 | 0.938644 | 1.439400 | 0.001223 | 0.001362 | 0.001016 |
| has_greater_equal_test.test | RUN | 0.187597 | 0.962812 | 1.428252 | 0.001150 | 0.001102 | 0.001176 |
| has_equal_to_test.test | RUN | 0.183244 | 0.965800 | 1.420712 | 0.001140 | 0.001085 | 0.001079 |
| has_divides_test.test | RUN | 0.179906 | 0.717973 | 1.460839 | 0.001237 | 0.001180 | 0.001054 |
| has_divides_assign_test.test | RUN | 0.187836 | 0.743613 | 1.454504 | 0.001122 | 0.001329 | 0.001045 |
| has_dereference_test.test | RUN | 0.177138 | 0.720463 | 1.356922 | 0.001089 | 0.001314 | 0.001111 |
| has_complement_test.test | RUN | 0.180565 | 0.967610 | 1.408973 | 0.001158 | 0.001150 | 0.001113 |
| has_bit_xor_test.test | RUN | 0.179997 | 0.736249 | 1.450209 | 0.001048 | 0.001140 | 0.001026 |
| has_bit_xor_assign_test.test | RUN | 0.182460 | 0.743583 | 1.452082 | 0.001178 | 0.001305 | 0.001087 |
| has_bit_or_test.test | RUN | 0.184252 | 0.725477 | 1.383260 | 0.001073 | 0.001303 | 0.001189 |
| has_bit_or_assign_test.test | RUN | 0.181346 | 0.739235 | 1.455876 | 0.001108 | 0.001068 | 0.000968 |
| has_bit_and_test.test | RUN | 0.179002 | 0.731801 | 1.429355 | 0.001035 | 0.001110 | 0.001073 |
| has_bit_and_assign_test.test | RUN | 0.183382 | 0.730841 | 1.411277 | 0.001280 | 0.001249 | 0.001015 |
| has_binary_classes9_test.test | RUN | 0.199867 | 0.877274 | 1.610324 | 0.001160 | 0.001194 | 0.001112 |
| has_binary_classes8_test.test | RUN | 0.197152 | 0.884887 | 1.633969 | 0.001095 | 0.001141 | 0.000999 |
| has_binary_classes7_test.test | RUN | 0.194982 | 0.880069 | 1.597203 | 0.001168 | 0.001207 | 0.001060 |
| has_binary_classes6_test.test | RUN | 0.187723 | 0.862154 | 1.646996 | 0.001117 | 0.001142 | 0.001097 |
| has_binary_classes5_test.test | RUN | 0.191728 | 0.856006 | 1.598576 | 0.001145 | 0.001230 | 0.001142 |
| has_binary_classes4_test.test | RUN | 0.194943 | 0.895069 | 1.652469 | 0.001240 | 0.001292 | 0.001110 |
| has_binary_classes3_test.test | RUN | 0.198740 | 0.883328 | 1.668393 | 0.001175 | 0.001121 | 0.001105 |
| has_binary_classes2_test.test | RUN | 0.192675 | 0.898674 | 1.612658 | 0.001321 | 0.001312 | 0.000960 |
| has_binary_classes1_test.test | RUN | 0.197367 | 0.868828 | 1.614952 | 0.001045 | 0.001213 | 0.001208 |
| has_binary_classes0_test.test | RUN | 0.200574 | 0.897429 | 1.586723 | 0.001206 | 0.001324 | 0.001174 |
| function_traits_test.test | RUN | 0.087909 | 0.236515 | 0.336145 | 0.001134 | 0.001274 | 0.000856 |
| floating_point_promotion_test.test | RUN | 0.086461 | 0.228003 | 0.316227 | 0.001101 | 0.001074 | 0.001139 |
| extent_test.test | RUN | 0.086876 | 0.236802 | 0.332382 | 0.001079 | 0.001267 | 0.001027 |
| enable_if_test.test | RUN | 0.080696 | 0.201956 | 0.261510 | 0.001084 | 0.001258 | 0.001117 |
| disjunction_test.test | RUN | 0.081904 | 0.206096 | 0.267358 | 0.001144 | 0.001109 | 0.001096 |
| detected_test.test | RUN | 0.083849 | 0.198017 | 0.257721 | 0.001136 | 0.001075 | 0.001137 |
| detected_or_test.test | RUN | 0.083929 | 0.209472 | 0.268888 | 0.001205 | 0.001280 | 0.001063 |
| decay_test.test | RUN | 0.219867 | 0.805590 | 1.537663 | 0.001126 | 0.001095 | 0.001206 |
| cxx14_aliases_test.test | RUN | 0.133861 | 0.295672 | 0.425856 | 0.001057 | 0.001226 | 0.000970 |
| copy_reference_test.test | RUN | 0.086433 | 0.205957 | 0.280412 | 0.001102 | 0.001263 | 0.001157 |
| copy_cv_test.test | RUN | 0.088585 | 0.218281 | 0.298840 | 0.001090 | 0.001157 | 0.001065 |
| copy_cv_ref_test.test | RUN | 0.123967 | 0.368940 | 0.626327 | 0.001002 | 0.001087 | 0.001113 |
| conjunction_test.test | RUN | 0.085485 | 0.210368 | 0.281114 | 0.001189 | 0.001150 | 0.001096 |
| conditional_test.test | RUN | 0.084230 | 0.208885 | 0.274274 | 0.001066 | 0.001226 | 0.001166 |
| common_type_test.test | RUN | 0.114219 | 0.315316 | 0.528136 | 0.001300 | 0.001285 | 0.001114 |
| common_type_sfinae_test.test | RUN | 0.082422 | 0.202962 | 0.252922 | 0.001187 | 0.001279 | 0.001009 |
| common_type_sfinae2_test.test | RUN | 0.085762 | 0.206621 | 0.284282 | 0.001013 | 0.001163 | 0.001085 |
| common_type_6_test.test | RUN | 0.089198 | 0.209636 | 0.277228 | 0.001033 | 0.001150 | 0.001121 |
| common_type_5_test.test | RUN | 0.089452 | 0.209703 | 0.286033 | 0.001168 | 0.001281 | 0.001124 |
| common_type_4_test.test | RUN | 0.091087 | 0.228506 | 0.320367 | 0.001065 | 0.001247 | 0.001030 |
| common_type_3_test.test | RUN | 0.079339 | 0.196318 | 0.252601 | 0.001309 | 0.001174 | 0.001255 |
| common_type_2_test.test | RUN | 0.111294 | 0.312471 | 0.519982 | 0.000991 | 0.001283 | 0.001065 |
| alignment_of_test.test | RUN | 0.092447 | 0.251405 | 0.353408 | 0.001135 | 0.001223 | 0.001107 |
| alignment_of_a2_test.test | RUN | 0.088185 | 0.244607 | 0.344518 | 0.001166 | 0.001123 | 0.001015 |
| aligned_storage_test.test | RUN | 0.093995 | 0.240528 | 0.317984 | 0.001086 | 0.001282 | 0.001043 |
| aligned_storage_empy_test.test | RUN | 0.104175 | 0.276493 | 0.414341 | 0.001126 | 0.001167 | 0.001135 |
| aligned_storage_a2_test.test | RUN | 0.092869 | 0.244471 | 0.318546 | 0.001204 | 0.001364 | 0.001230 |
| add_volatile_test.test | RUN | 0.197383 | 0.698184 | 1.476700 | 0.001329 | 0.001212 | 0.001114 |
| add_rvalue_reference_test.test | RUN | 0.223830 | 0.801625 | 1.689861 | 0.001095 | 0.001331 | 0.001088 |
| add_reference_test.test | RUN | 0.219897 | 0.773020 | 1.643124 | 0.001045 | 0.001215 | 0.001130 |
| add_pointer_test.test | RUN | 0.137942 | 0.447104 | 0.872662 | 0.000811 | 0.001110 | 0.001198 |
| add_lvalue_reference_test.test | RUN | 0.214821 | 0.785946 | 1.646496 | 0.001179 | 0.001264 | 0.001008 |
| add_cv_test.test | RUN | 0.201943 | 0.731727 | 1.511671 | 0.001233 | 0.001292 | 0.001144 |
| add_const_test.test | RUN | 0.209463 | 0.734612 | 1.556531 | 0.001087 | 0.001111 | 0.001056 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.077077 | 0.193970 | 0.254730 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.078575 | 0.197252 | 0.261203 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.076552 | 0.187297 | 0.248226 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.077660 | 0.185991 | 0.243432 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.076251 | 0.189925 | 0.243396 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.078847 | 0.189556 | 0.232214 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.079663 | 0.187435 | 0.242320 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.076002 | 0.188012 | 0.245749 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.078908 | 0.188041 | 0.243868 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.076694 | 0.189718 | 0.242119 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.076566 | 0.185428 | 0.245374 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.077096 | 0.188842 | 0.243859 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.077818 | 0.188740 | 0.244442 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.075325 | 0.190307 | 0.241935 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.076466 | 0.188471 | 0.244537 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.076073 | 0.187581 | 0.243309 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.076842 | 0.187311 | 0.244395 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.077716 | 0.192311 | 0.246059 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.077017 | 0.190553 | 0.245990 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.075913 | 0.187294 | 0.245078 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.078454 | 0.186832 | 0.244422 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.075258 | 0.188290 | 0.238549 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.121272 | 0.401867 | 0.664971 | 0.001187 | 0.001254 | 0.001137 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.114848 | 0.402285 | 0.658680 | 0.001155 | 0.001189 | 0.001047 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.118793 | 0.409472 | 0.674025 | 0.001034 | 0.001120 | 0.000765 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.118506 | 0.397918 | 0.658867 | 0.000778 | 0.000843 | 0.000723 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.079190 | 0.316994 | 0.383791 | 0.000793 | 0.000888 | 0.000874 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.996×, 0.999× | 1.000× |
| clang | 1.025× | 1.031×, 1.020× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000768s | 0.000743s | 0.000767s | byte equality observed |
| add_cv_test.test | 10 | 0.000787s | 0.000756s | 0.000773s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000775s | 0.000729s | 0.000754s | byte equality observed |
| add_pointer_test.test | 10 | 0.000745s | 0.000737s | 0.000737s | byte equality observed |
| add_reference_test.test | 10 | 0.000774s | 0.000759s | 0.000748s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000750s | 0.000779s | 0.000763s | byte equality observed |
| add_volatile_test.test | 10 | 0.000760s | 0.000777s | 0.000774s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000797s | 0.000803s | 0.000779s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000760s | 0.000731s | 0.000797s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000804s | 0.000793s | 0.000821s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000773s | 0.000767s | 0.000767s | byte equality observed |
| alignment_of_test.test | 10 | 0.000762s | 0.000761s | 0.000734s | byte equality observed |
| common_type_2_test.test | 10 | 0.000762s | 0.000774s | 0.000774s | byte equality observed |
| common_type_3_test.test | 10 | 0.000774s | 0.000761s | 0.000761s | byte equality observed |
| common_type_4_test.test | 10 | 0.000786s | 0.000756s | 0.000746s | byte equality observed |
| common_type_5_test.test | 10 | 0.000765s | 0.000801s | 0.000766s | byte equality observed |
| common_type_6_test.test | 10 | 0.000763s | 0.000763s | 0.000774s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000746s | 0.000779s | 0.000772s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000749s | 0.000761s | 0.000755s | byte equality observed |
| common_type_test.test | 10 | 0.000744s | 0.000795s | 0.000797s | byte equality observed |
| conditional_test.test | 10 | 0.000755s | 0.000736s | 0.000776s | byte equality observed |
| conjunction_test.test | 10 | 0.000754s | 0.000779s | 0.000744s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000772s | 0.000755s | 0.000767s | byte equality observed |
| copy_cv_test.test | 10 | 0.000776s | 0.000759s | 0.000739s | byte equality observed |
| copy_reference_test.test | 10 | 0.000758s | 0.000758s | 0.000779s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000751s | 0.000765s | 0.000741s | byte equality observed |
| decay_test.test | 10 | 0.000760s | 0.000756s | 0.000767s | byte equality observed |
| detected_or_test.test | 10 | 0.000758s | 0.000771s | 0.000788s | byte equality observed |
| detected_test.test | 10 | 0.000764s | 0.000793s | 0.000761s | byte equality observed |
| disjunction_test.test | 10 | 0.000757s | 0.000746s | 0.000748s | byte equality observed |
| enable_if_test.test | 10 | 0.000756s | 0.000750s | 0.000745s | byte equality observed |
| extent_test.test | 10 | 0.000765s | 0.000739s | 0.000757s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000763s | 0.000747s | 0.000742s | byte equality observed |
| function_traits_test.test | 10 | 0.000756s | 0.000764s | 0.000765s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000752s | 0.000769s | 0.000785s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000766s | 0.000744s | 0.000746s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000755s | 0.000747s | 0.000740s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000763s | 0.000731s | 0.000743s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000778s | 0.000764s | 0.000764s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000754s | 0.000776s | 0.000752s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000760s | 0.000770s | 0.000759s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000763s | 0.000748s | 0.000760s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000761s | 0.000766s | 0.000753s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000765s | 0.000766s | 0.000759s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000760s | 0.000749s | 0.000750s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000761s | 0.000752s | 0.000766s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000769s | 0.000785s | 0.000756s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000758s | 0.000758s | 0.000754s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000760s | 0.000758s | 0.000771s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000752s | 0.000781s | 0.000779s | byte equality observed |
| has_complement_test.test | 10 | 0.000747s | 0.000781s | 0.000770s | byte equality observed |
| has_dereference_test.test | 10 | 0.000746s | 0.000761s | 0.000752s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000756s | 0.000779s | 0.000756s | byte equality observed |
| has_divides_test.test | 10 | 0.000755s | 0.000750s | 0.000800s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000764s | 0.000736s | 0.000769s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000772s | 0.000759s | 0.000768s | byte equality observed |
| has_greater_test.test | 10 | 0.000756s | 0.000726s | 0.000748s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000764s | 0.000779s | 0.000756s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000760s | 0.000774s | 0.000776s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000788s | 0.000767s | 0.000771s | byte equality observed |
| has_less_test.test | 10 | 0.000793s | 0.000763s | 0.000791s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000759s | 0.000771s | 0.000770s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000756s | 0.000767s | 0.000758s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000760s | 0.000779s | 0.000780s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000768s | 0.000779s | 0.000769s | byte equality observed |
| has_minus_test.test | 10 | 0.000767s | 0.000736s | 0.000761s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000771s | 0.000759s | 0.000729s | byte equality observed |
| has_modulus_test.test | 10 | 0.000773s | 0.000781s | 0.000751s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000770s | 0.000766s | 0.000737s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000771s | 0.000762s | 0.000758s | byte equality observed |
| has_negate_test.test | 10 | 0.000752s | 0.000772s | 0.000776s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000754s | 0.000761s | 0.000749s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000763s | 0.000770s | 0.000766s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000760s | 0.000744s | 0.000766s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000756s | 0.000757s | 0.000787s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000767s | 0.000739s | 0.000759s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000763s | 0.000748s | 0.000766s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000771s | 0.000753s | 0.000755s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000760s | 0.000768s | 0.000767s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000740s | 0.000789s | 0.000793s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000740s | 0.000760s | 0.000800s | byte equality observed |
| has_plus_test.test | 10 | 0.000759s | 0.000774s | 0.000774s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000769s | 0.000800s | 0.000776s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000780s | 0.000757s | 0.000792s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000791s | 0.000768s | 0.000791s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000772s | 0.000750s | 0.000758s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000760s | 0.000767s | 0.000771s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000780s | 0.000755s | 0.000753s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000784s | 0.000770s | 0.000746s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000770s | 0.000744s | 0.000764s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000764s | 0.000755s | 0.000748s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000769s | 0.000755s | 0.000770s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000763s | 0.000759s | 0.000788s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000769s | 0.000751s | 0.000760s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000794s | 0.000751s | 0.000753s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000793s | 0.000756s | 0.000777s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000809s | 0.000785s | 0.000789s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000809s | 0.000781s | 0.000805s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000792s | 0.000791s | 0.000836s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000738s | 0.000741s | 0.000779s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000750s | 0.000766s | 0.000779s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000769s | 0.000786s | 0.000778s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000752s | 0.000777s | 0.000764s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000752s | 0.000764s | 0.000762s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000750s | 0.000752s | 0.000760s | byte equality observed |
| integral_constant_test.test | 10 | 0.000361s | 0.000348s | 0.000765s | byte equality observed |
| is_abstract_test.test | 10 | 0.000753s | 0.000764s | 0.000738s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000743s | 0.000728s | 0.000765s | byte equality observed |
| is_array_test.test | 10 | 0.000745s | 0.000749s | 0.000765s | byte equality observed |
| is_assignable_test.test | 10 | 0.000757s | 0.000766s | 0.000756s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000761s | 0.000725s | 0.000775s | byte equality observed |
| is_base_of_test.test | 10 | 0.000771s | 0.000785s | 0.000775s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000768s | 0.000782s | 0.000797s | byte equality observed |
| is_class_test.test | 10 | 0.000778s | 0.000765s | 0.000758s | byte equality observed |
| is_complete_test.test | 10 | 0.000772s | 0.000726s | 0.000774s | byte equality observed |
| is_complex_test.test | 10 | 0.000771s | 0.000731s | 0.000755s | byte equality observed |
| is_compound_test.test | 10 | 0.000772s | 0.000761s | 0.000777s | byte equality observed |
| is_const_test.test | 10 | 0.000786s | 0.000766s | 0.000764s | byte equality observed |
| is_constructible_test.test | 10 | 0.000777s | 0.000767s | 0.000752s | byte equality observed |
| is_convertible_test.test | 10 | 0.000774s | 0.000762s | 0.000756s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000772s | 0.000779s | 0.000763s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000769s | 0.000766s | 0.000767s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000771s | 0.000763s | 0.000772s | byte equality observed |
| is_destructible_test.test | 10 | 0.000755s | 0.000767s | 0.000772s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000753s | 0.000801s | 0.000794s | byte equality observed |
| is_detected_test.test | 10 | 0.000757s | 0.000776s | 0.000790s | byte equality observed |
| is_empty_test.test | 10 | 0.000751s | 0.000786s | 0.000761s | byte equality observed |
| is_enum_test.test | 10 | 0.000747s | 0.000801s | 0.000767s | byte equality observed |
| is_final_test.test | 10 | 0.000770s | 0.000772s | 0.000783s | byte equality observed |
| is_float_test.test | 10 | 0.000775s | 0.000770s | 0.000753s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000770s | 0.000736s | 0.000775s | byte equality observed |
| is_function_test.test | 10 | 0.000782s | 0.000739s | 0.000740s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000771s | 0.000749s | 0.000750s | byte equality observed |
| is_integral_test.test | 10 | 0.000784s | 0.000774s | 0.000781s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000771s | 0.000744s | 0.000763s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000771s | 0.000742s | 0.000749s | byte equality observed |
| is_member_func_test.test | 10 | 0.000773s | 0.000787s | 0.000754s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000765s | 0.000791s | 0.000753s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000769s | 0.000759s | 0.000742s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000766s | 0.000788s | 0.000756s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000764s | 0.000757s | 0.000771s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000779s | 0.000775s | 0.000774s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000762s | 0.000765s | 0.000763s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000765s | 0.000745s | 0.000789s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000748s | 0.000771s | 0.000751s | byte equality observed |
| is_object_test.test | 10 | 0.000766s | 0.000761s | 0.000765s | byte equality observed |
| is_pod_test.test | 10 | 0.000754s | 0.000780s | 0.000768s | byte equality observed |
| is_pointer_test.test | 10 | 0.000745s | 0.000777s | 0.000771s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000751s | 0.000788s | 0.000763s | byte equality observed |
| is_reference_test.test | 10 | 0.000741s | 0.000762s | 0.000748s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000751s | 0.000762s | 0.000775s | byte equality observed |
| is_same_test.test | 10 | 0.000745s | 0.000770s | 0.000736s | byte equality observed |
| is_scalar_test.test | 10 | 0.000740s | 0.000769s | 0.000745s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000763s | 0.000749s | 0.000728s | byte equality observed |
| is_signed_test.test | 10 | 0.000755s | 0.000764s | 0.000752s | byte equality observed |
| is_stateless_test.test | 10 | 0.000741s | 0.000758s | 0.000756s | byte equality observed |
| is_swappable_test.test | 10 | 0.000781s | 0.000747s | 0.000770s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000778s | 0.000769s | 0.000775s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000782s | 0.000749s | 0.000822s | byte equality observed |
| is_union_test.test | 10 | 0.000779s | 0.000743s | 0.000765s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000767s | 0.000744s | 0.000746s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000765s | 0.000750s | 0.000747s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000788s | 0.000745s | 0.000771s | byte equality observed |
| is_void_test.test | 10 | 0.000756s | 0.000757s | 0.000752s | byte equality observed |
| is_volatile_test.test | 10 | 0.000751s | 0.000762s | 0.000776s | byte equality observed |
| make_signed_test.test | 10 | 0.000742s | 0.000756s | 0.000777s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000751s | 0.000755s | 0.000770s | byte equality observed |
| make_void_test.test | 10 | 0.000753s | 0.000744s | 0.000775s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000358s | 0.000362s | 0.000772s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000356s | 0.000355s | 0.000757s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000354s | 0.000360s | 0.000749s | byte equality observed |
| negation_test.test | 10 | 0.000747s | 0.000770s | 0.000755s | byte equality observed |
| promote_basic_test.test | 10 | 0.000365s | 0.000354s | 0.000766s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000357s | 0.000362s | 0.000737s | byte equality observed |
| promote_enum_test.test | 10 | 0.000358s | 0.000352s | 0.000764s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000350s | 0.000350s | 0.000743s | byte equality observed |
| rank_test.test | 10 | 0.000763s | 0.000746s | 0.000754s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000761s | 0.000745s | 0.000781s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000782s | 0.000781s | 0.000757s | byte equality observed |
| remove_const_test.test | 10 | 0.000770s | 0.000783s | 0.000783s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000757s | 0.000765s | 0.000758s | byte equality observed |
| remove_cv_test.test | 10 | 0.000753s | 0.000738s | 0.000736s | byte equality observed |
| remove_extent_test.test | 10 | 0.000767s | 0.000747s | 0.000780s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000736s | 0.000753s | 0.000734s | byte equality observed |
| remove_reference_test.test | 10 | 0.000762s | 0.000759s | 0.000764s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000747s | 0.000762s | 0.000747s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000751s | 0.000771s | 0.000755s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000755s | 0.000760s | 0.000753s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000769s | 0.000780s | 0.000746s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000782s | 0.000769s | 0.000739s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000767s | 0.000764s | 0.000779s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000755s | 0.000760s | 0.000774s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000769s | 0.000734s | 0.000770s | byte equality observed |
| type_identity_test.test | 10 | 0.000764s | 0.000756s | 0.000760s | byte equality observed |
| type_traits_test.test | 10 | 0.000362s | 0.000356s | 0.000756s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000800s | 0.000805s | 0.000814s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
