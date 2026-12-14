# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.093205 | 0.275599 | 0.389116 | 0.001179 | 0.001315 | 0.001070 |
| type_traits_test.test | RUN | 0.130544 | 0.284642 | 0.364693 | 0.000452 | 0.000492 | 0.001072 |
| type_identity_test.test | RUN | 0.247466 | 0.961512 | 1.977789 | 0.001258 | 0.001353 | 0.001138 |
| tricky_rvalue_test.test | RUN | 0.086162 | 0.219411 | 0.288028 | 0.001171 | 0.001356 | 0.001005 |
| tricky_partial_spec_test.test | RUN | 0.104562 | 0.319253 | 0.481522 | 0.001204 | 0.001506 | 0.001163 |
| tricky_is_enum_test.test | RUN | 0.082754 | 0.205125 | 0.261768 | 0.001098 | 0.001286 | 0.001111 |
| tricky_incomplete_type_test.test | RUN | 0.128774 | 0.319161 | 0.423388 | 0.001200 | 0.001216 | 0.001062 |
| tricky_function_type_test.test | RUN | 0.110857 | 0.339998 | 0.498928 | 0.001218 | 0.001255 | 0.001107 |
| tricky_add_pointer_test.test | RUN | 0.165811 | 0.580854 | 1.119129 | 0.001114 | 0.001402 | 0.001141 |
| tricky_abstract_type_test.test | RUN | 0.090307 | 0.210704 | 0.275638 | 0.001212 | 0.001171 | 0.001206 |
| remove_volatile_test.test | RUN | 0.220217 | 0.842887 | 1.721343 | 0.001178 | 0.001452 | 0.001082 |
| remove_reference_test.test | RUN | 0.233880 | 0.882235 | 1.813113 | 0.001087 | 0.001396 | 0.001192 |
| remove_pointer_test.test | RUN | 0.240307 | 0.918960 | 1.913856 | 0.001117 | 0.001168 | 0.001108 |
| remove_extent_test.test | RUN | 0.232091 | 0.889931 | 1.831984 | 0.001116 | 0.001248 | 0.001041 |
| remove_cv_test.test | RUN | 0.229962 | 0.890764 | 1.830368 | 0.001114 | 0.001396 | 0.001290 |
| remove_cv_ref_test.test | RUN | 0.482544 | 2.199199 | 4.519888 | 0.001098 | 0.001142 | 0.001146 |
| remove_const_test.test | RUN | 0.216908 | 0.820075 | 1.724326 | 0.001275 | 0.001220 | 0.001281 |
| remove_bounds_test.test | RUN | 0.228982 | 0.893152 | 1.820125 | 0.001064 | 0.001474 | 0.001135 |
| remove_all_extents_test.test | RUN | 0.229188 | 0.892408 | 1.850461 | 0.001084 | 0.001490 | 0.001062 |
| rank_test.test | RUN | 0.086606 | 0.221310 | 0.284650 | 0.001091 | 0.001172 | 0.001142 |
| promote_mpl_test.test | RUN | 0.072286 | 0.195728 | 0.206071 | 0.000452 | 0.000608 | 0.001140 |
| promote_enum_test.test | RUN | 0.015294 | 0.046348 | 0.051373 | 0.000494 | 0.000605 | 0.001179 |
| promote_enum_msvc_bug_test.test | RUN | 0.012867 | 0.041049 | 0.041567 | 0.000481 | 0.000559 | 0.001104 |
| promote_basic_test.test | RUN | 0.016473 | 0.054446 | 0.050396 | 0.000533 | 0.000599 | 0.001157 |
| negation_test.test | RUN | 0.081096 | 0.203999 | 0.257862 | 0.001121 | 0.001047 | 0.001192 |
| mpl_interop_test3.test | RUN | 0.067211 | 0.194251 | 0.198201 | 0.000410 | 0.000474 | 0.001219 |
| mpl_interop_test2.test | RUN | 0.022391 | 0.053600 | 0.054149 | 0.000442 | 0.000578 | 0.001390 |
| mpl_interop_test1.test | RUN | 0.012485 | 0.038032 | 0.039138 | 0.000465 | 0.000580 | 0.001182 |
| make_void_test.test | RUN | 0.084337 | 0.217161 | 0.298721 | 0.001294 | 0.001342 | 0.001116 |
| make_unsigned_test.test | RUN | 0.098501 | 0.285475 | 0.429293 | 0.001140 | 0.001238 | 0.001128 |
| make_signed_test.test | RUN | 0.099596 | 0.291432 | 0.423815 | 0.001098 | 0.001239 | 0.001021 |
| is_volatile_test.test | RUN | 0.087257 | 0.248066 | 0.332460 | 0.001029 | 0.001200 | 0.001193 |
| is_void_test.test | RUN | 0.084359 | 0.227455 | 0.303289 | 0.001310 | 0.001478 | 0.001209 |
| is_virtual_base_of_test.test | RUN | 0.096922 | 0.294279 | 0.444051 | 0.001054 | 0.001163 | 0.000997 |
| is_unsigned_test.test | RUN | 0.086550 | 0.238175 | 0.336378 | 0.001039 | 0.001156 | 0.001045 |
| is_unscoped_enum_test.test | RUN | 0.084774 | 0.219874 | 0.269195 | 0.000986 | 0.001171 | 0.001174 |
| is_union_test.test | RUN | 0.089968 | 0.272529 | 0.383025 | 0.001220 | 0.001413 | 0.001200 |
| is_unbounded_array_test.test | RUN | 0.082629 | 0.228769 | 0.307296 | 0.001169 | 0.001191 | 0.001126 |
| is_trivially_copyable_test.test | RUN | 0.136005 | 0.485465 | 0.772486 | 0.001089 | 0.001296 | 0.001215 |
| is_swappable_test.test | RUN | 0.113963 | 0.362073 | 0.564939 | 0.001046 | 0.001368 | 0.001225 |
| is_stateless_test.test | RUN | 0.128888 | 0.406326 | 0.644113 | 0.001251 | 0.001168 | 0.001170 |
| is_signed_test.test | RUN | 0.088052 | 0.236629 | 0.326860 | 0.001066 | 0.001498 | 0.001221 |
| is_scoped_enum_test.test | RUN | 0.083452 | 0.214485 | 0.268272 | 0.001038 | 0.001477 | 0.001041 |
| is_scalar_test.test | RUN | 0.108882 | 0.376331 | 0.577830 | 0.001053 | 0.001217 | 0.001109 |
| is_same_test.test | RUN | 0.082665 | 0.228374 | 0.311251 | 0.001121 | 0.001288 | 0.001139 |
| is_rvalue_reference_test.test | RUN | 0.087270 | 0.256946 | 0.355889 | 0.001034 | 0.001140 | 0.001106 |
| is_reference_test.test | RUN | 0.085671 | 0.256467 | 0.357301 | 0.001116 | 0.001539 | 0.001056 |
| is_polymorphic_test.test | RUN | 0.092036 | 0.268207 | 0.369921 | 0.000940 | 0.001398 | 0.001139 |
| is_pointer_test.test | RUN | 0.091305 | 0.259779 | 0.379831 | 0.001258 | 0.001257 | 0.001200 |
| is_pod_test.test | RUN | 0.118494 | 0.425993 | 0.660931 | 0.001026 | 0.001362 | 0.001272 |
| is_object_test.test | RUN | 0.080210 | 0.220331 | 0.283760 | 0.001095 | 0.001309 | 0.001034 |
| is_nothrow_swappable_test.test | RUN | 0.124104 | 0.395940 | 0.643737 | 0.001011 | 0.001365 | 0.001218 |
| is_nothrow_move_constructible_test.test | RUN | 0.115534 | 0.409693 | 0.638718 | 0.001197 | 0.001292 | 0.001088 |
| is_nothrow_move_assignable_test.test | RUN | 0.115497 | 0.420857 | 0.642661 | 0.000970 | 0.001374 | 0.000965 |
| is_noncopyable_test.test | RUN | 0.085229 | 0.227271 | 0.300677 | 0.001077 | 0.001242 | 0.001265 |
| is_member_pointer_test.test | RUN | 0.086287 | 0.228053 | 0.300076 | 0.001016 | 0.001387 | 0.001136 |
| is_member_obj_test.test | RUN | 0.082795 | 0.225901 | 0.315889 | 0.001221 | 0.001188 | 0.001282 |
| is_member_func_test.test | RUN | 0.087316 | 0.250425 | 0.326520 | 0.001184 | 0.001274 | 0.001164 |
| is_lvalue_reference_test.test | RUN | 0.087021 | 0.261244 | 0.357488 | 0.001026 | 0.001543 | 0.001112 |
| is_list_constructible_test.test | RUN | 0.104123 | 0.299071 | 0.395681 | 0.001091 | 0.001529 | 0.001266 |
| is_integral_test.test | RUN | 0.103866 | 0.360554 | 0.547586 | 0.001158 | 0.001325 | 0.001235 |
| is_fundamental_test.test | RUN | 0.108542 | 0.365555 | 0.566618 | 0.001129 | 0.000925 | 0.001085 |
| is_function_test.test | RUN | 0.086041 | 0.242989 | 0.330448 | 0.001144 | 0.001248 | 0.001306 |
| is_floating_point_test.test | RUN | 0.094386 | 0.246655 | 0.363174 | 0.001005 | 0.001443 | 0.001205 |
| is_float_test.test | RUN | 0.088476 | 0.246164 | 0.358112 | 0.001151 | 0.001153 | 0.001199 |
| is_final_test.test | RUN | 0.090683 | 0.259002 | 0.382474 | 0.001212 | 0.001156 | 0.001131 |
| is_enum_test.test | RUN | 0.081815 | 0.225359 | 0.285635 | 0.001037 | 0.001261 | 0.001183 |
| is_empty_test.test | RUN | 0.088927 | 0.243406 | 0.335429 | 0.001028 | 0.001192 | 0.001076 |
| is_detected_test.test | RUN | 0.080552 | 0.210871 | 0.262801 | 0.001236 | 0.001255 | 0.001141 |
| is_detected_exact_test.test | RUN | 0.083392 | 0.210270 | 0.268525 | 0.001032 | 0.001215 | 0.001069 |
| is_destructible_test.test | RUN | 0.115592 | 0.404519 | 0.631239 | 0.001088 | 0.001430 | 0.001105 |
| is_default_constr_test.test | RUN | 0.115177 | 0.418442 | 0.664080 | 0.001006 | 0.001530 | 0.001222 |
| is_copy_constructible_test.test | RUN | 0.120449 | 0.443306 | 0.696658 | 0.001282 | 0.001112 | 0.001156 |
| is_copy_assignable_test.test | RUN | 0.124228 | 0.442292 | 0.685514 | 0.001129 | 0.001408 | 0.001182 |
| is_convertible_test.test | RUN | 0.119305 | 0.387833 | 0.544056 | 0.000988 | 0.001328 | 0.001192 |
| is_constructible_test.test | RUN | 0.096069 | 0.279411 | 0.397190 | 0.001019 | 0.000945 | 0.001050 |
| is_const_test.test | RUN | 0.086634 | 0.243417 | 0.335600 | 0.001236 | 0.001236 | 0.001165 |
| is_compound_test.test | RUN | 0.079579 | 0.213805 | 0.270880 | 0.001184 | 0.001121 | 0.001172 |
| is_complex_test.test | RUN | 0.109816 | 0.282517 | 0.375806 | 0.001013 | 0.001292 | 0.001087 |
| is_complete_test.test | RUN | 0.099723 | 0.288076 | 0.429516 | 0.001027 | 0.001235 | 0.001089 |
| is_class_test.test | RUN | 0.088533 | 0.253943 | 0.362249 | 0.001163 | 0.001272 | 0.001043 |
| is_bounded_array_test.test | RUN | 0.083971 | 0.233529 | 0.298671 | 0.001136 | 0.001312 | 0.001070 |
| is_base_of_test.test | RUN | 0.091048 | 0.257539 | 0.349949 | 0.000844 | 0.001356 | 0.001061 |
| is_base_and_derived_test.test | RUN | 0.088739 | 0.252472 | 0.349816 | 0.001095 | 0.001071 | 0.001073 |
| is_assignable_test.test | RUN | 0.102870 | 0.349801 | 0.514823 | 0.001116 | 0.001217 | 0.001050 |
| is_array_test.test | RUN | 0.084277 | 0.248936 | 0.336795 | 0.001133 | 0.001261 | 0.001057 |
| is_arithmetic_test.test | RUN | 0.109395 | 0.367113 | 0.542334 | 0.001060 | 0.001313 | 0.001319 |
| is_abstract_test.test | RUN | 0.201208 | 0.972843 | 2.022401 | 0.001064 | 0.001256 | 0.001219 |
| integral_constant_test.test | RUN | 0.012124 | 0.036492 | 0.038461 | 0.000473 | 0.000647 | 0.001053 |
| has_virtual_destructor_test.test | RUN | 0.091742 | 0.273884 | 0.390607 | 0.001139 | 0.001429 | 0.001124 |
| has_unary_plus_test.test | RUN | 0.180905 | 1.036699 | 1.486367 | 0.001221 | 0.001421 | 0.001284 |
| has_unary_minus_test.test | RUN | 0.178512 | 1.026437 | 1.430420 | 0.001062 | 0.001374 | 0.001100 |
| has_trivial_move_constructor_test.test | RUN | 0.122215 | 0.410742 | 0.685226 | 0.001053 | 0.001229 | 0.001154 |
| has_trivial_move_assign_test.test | RUN | 0.121211 | 0.426014 | 0.627291 | 0.001073 | 0.001308 | 0.001196 |
| has_trivial_destructor_test.test | RUN | 0.118596 | 0.426081 | 0.684634 | 0.001162 | 0.001163 | 0.001299 |
| has_trivial_copy_test.test | RUN | 0.123120 | 0.450753 | 0.693353 | 0.001152 | 0.001400 | 0.001246 |
| has_trivial_constr_test.test | RUN | 0.121880 | 0.451554 | 0.713723 | 0.001312 | 0.001427 | 0.001082 |
| has_trivial_assign_test.test | RUN | 0.124375 | 0.440096 | 0.694097 | 0.001143 | 0.001494 | 0.001176 |
| has_right_shift_test.test | RUN | 0.190999 | 0.809501 | 1.575831 | 0.001262 | 0.001367 | 0.001144 |
| has_right_shift_assign_test.test | RUN | 0.179242 | 0.782186 | 1.450075 | 0.001088 | 0.001297 | 0.001110 |
| has_prefix_classes3_test.test | RUN | 0.129033 | 0.458366 | 0.724746 | 0.001332 | 0.001092 | 0.001163 |
| has_prefix_classes2_test.test | RUN | 0.132547 | 0.444510 | 0.710137 | 0.001056 | 0.001304 | 0.001138 |
| has_prefix_classes1_test.test | RUN | 0.132104 | 0.456073 | 0.727697 | 0.001244 | 0.001388 | 0.001249 |
| has_prefix_classes0_test.test | RUN | 0.129406 | 0.456587 | 0.716863 | 0.001261 | 0.001341 | 0.001149 |
| has_pre_increment_test.test | RUN | 0.178656 | 0.988522 | 1.455487 | 0.001239 | 0.001517 | 0.001153 |
| has_pre_decrement_test.test | RUN | 0.182437 | 1.004514 | 1.451204 | 0.001151 | 0.001214 | 0.001167 |
| has_postfix_classes3_test.test | RUN | 0.137744 | 0.464448 | 0.732320 | 0.001214 | 0.001236 | 0.001125 |
| has_postfix_classes2_test.test | RUN | 0.134608 | 0.454469 | 0.712188 | 0.001173 | 0.001268 | 0.001216 |
| has_postfix_classes1_test.test | RUN | 0.132563 | 0.458472 | 0.717837 | 0.001056 | 0.001253 | 0.001176 |
| has_postfix_classes0_test.test | RUN | 0.135603 | 0.464339 | 0.732323 | 0.001099 | 0.001407 | 0.001211 |
| has_post_increment_test.test | RUN | 0.182431 | 1.038519 | 1.433826 | 0.001115 | 0.001441 | 0.001197 |
| has_post_decrement_test.test | RUN | 0.183499 | 1.036950 | 1.507953 | 0.001125 | 0.001146 | 0.001210 |
| has_plus_test.test | RUN | 0.184763 | 0.784702 | 1.454783 | 0.001181 | 0.001394 | 0.001105 |
| has_plus_assign_test.test | RUN | 0.192075 | 0.783413 | 1.432386 | 0.001136 | 0.001366 | 0.001129 |
| has_operator_new_test.test | RUN | 0.124997 | 0.404314 | 0.624554 | 0.000863 | 0.001332 | 0.001091 |
| has_nothrow_destructor_test.test | RUN | 0.123600 | 0.458707 | 0.705497 | 0.001176 | 0.001474 | 0.001202 |
| has_nothrow_copy_test.test | RUN | 0.124880 | 0.422081 | 0.653297 | 0.001161 | 0.001397 | 0.001212 |
| has_nothrow_constr_test.test | RUN | 0.118479 | 0.421897 | 0.663797 | 0.001030 | 0.001297 | 0.001169 |
| has_nothrow_assign_test.test | RUN | 0.119605 | 0.413966 | 0.661679 | 0.001116 | 0.001426 | 0.001083 |
| has_not_equal_to_test.test | RUN | 0.186727 | 0.973918 | 1.448637 | 0.001179 | 0.001180 | 0.001271 |
| has_negate_test.test | RUN | 0.175907 | 0.753739 | 1.404066 | 0.001166 | 0.001294 | 0.001352 |
| has_multiplies_test.test | RUN | 0.181511 | 0.771260 | 1.459783 | 0.001170 | 0.001442 | 0.001218 |
| has_multiplies_assign_test.test | RUN | 0.186521 | 0.774777 | 1.433268 | 0.001322 | 0.001359 | 0.001113 |
| has_modulus_test.test | RUN | 0.180315 | 0.764484 | 1.450950 | 0.001105 | 0.001228 | 0.001264 |
| has_modulus_assign_test.test | RUN | 0.182288 | 0.756951 | 1.424629 | 0.001140 | 0.001229 | 0.001266 |
| has_minus_test.test | RUN | 0.189948 | 0.799639 | 1.494665 | 0.001126 | 0.001321 | 0.001323 |
| has_minus_assign_test.test | RUN | 0.185454 | 0.789751 | 1.505377 | 0.001135 | 0.001340 | 0.001054 |
| has_logical_or_test.test | RUN | 0.180881 | 0.783669 | 1.460691 | 0.001227 | 0.001261 | 0.001340 |
| has_logical_not_test.test | RUN | 0.176906 | 0.748529 | 1.406618 | 0.001089 | 0.001459 | 0.001205 |
| has_logical_and_test.test | RUN | 0.182836 | 0.811529 | 1.494318 | 0.001081 | 0.001435 | 0.001224 |
| has_less_test.test | RUN | 0.185193 | 0.991330 | 1.488484 | 0.001296 | 0.001490 | 0.001020 |
| has_less_equal_test.test | RUN | 0.180313 | 0.970385 | 1.495275 | 0.001004 | 0.001379 | 0.001144 |
| has_left_shift_test.test | RUN | 0.203016 | 0.979604 | 1.829919 | 0.001061 | 0.001147 | 0.001325 |
| has_left_shift_assign_test.test | RUN | 0.184524 | 0.770162 | 1.478435 | 0.001123 | 0.001410 | 0.001169 |
| has_greater_test.test | RUN | 0.184200 | 0.972920 | 1.487434 | 0.001197 | 0.001508 | 0.001170 |
| has_greater_equal_test.test | RUN | 0.183853 | 0.982725 | 1.456730 | 0.001174 | 0.001305 | 0.001265 |
| has_equal_to_test.test | RUN | 0.179215 | 0.994648 | 1.501336 | 0.001129 | 0.001350 | 0.001221 |
| has_divides_test.test | RUN | 0.181374 | 0.794444 | 1.477818 | 0.001149 | 0.001550 | 0.001179 |
| has_divides_assign_test.test | RUN | 0.185543 | 0.765358 | 1.441224 | 0.001286 | 0.001456 | 0.001119 |
| has_dereference_test.test | RUN | 0.180102 | 0.766683 | 1.399266 | 0.001321 | 0.001565 | 0.001267 |
| has_complement_test.test | RUN | 0.186680 | 0.997526 | 1.473775 | 0.001097 | 0.001414 | 0.001042 |
| has_bit_xor_test.test | RUN | 0.185424 | 0.782830 | 1.429698 | 0.001120 | 0.001402 | 0.001141 |
| has_bit_xor_assign_test.test | RUN | 0.180156 | 0.782013 | 1.471480 | 0.001208 | 0.001527 | 0.001078 |
| has_bit_or_test.test | RUN | 0.185021 | 0.790233 | 1.450672 | 0.001272 | 0.001441 | 0.001248 |
| has_bit_or_assign_test.test | RUN | 0.184487 | 0.787705 | 1.417640 | 0.001108 | 0.001403 | 0.001260 |
| has_bit_and_test.test | RUN | 0.178827 | 0.786154 | 1.458462 | 0.001147 | 0.001534 | 0.001229 |
| has_bit_and_assign_test.test | RUN | 0.182151 | 0.784925 | 1.470951 | 0.001162 | 0.001505 | 0.001058 |
| has_binary_classes9_test.test | RUN | 0.197638 | 0.926638 | 1.603896 | 0.001307 | 0.001462 | 0.001044 |
| has_binary_classes8_test.test | RUN | 0.200543 | 0.938467 | 1.679670 | 0.001078 | 0.001540 | 0.001192 |
| has_binary_classes7_test.test | RUN | 0.202671 | 0.916621 | 1.683754 | 0.001070 | 0.001487 | 0.001092 |
| has_binary_classes6_test.test | RUN | 0.197913 | 0.905441 | 1.604869 | 0.001153 | 0.001371 | 0.001214 |
| has_binary_classes5_test.test | RUN | 0.199271 | 0.910131 | 1.624347 | 0.001165 | 0.001490 | 0.001275 |
| has_binary_classes4_test.test | RUN | 0.197091 | 0.950049 | 1.689361 | 0.001201 | 0.001478 | 0.001014 |
| has_binary_classes3_test.test | RUN | 0.199912 | 0.948078 | 1.609419 | 0.001063 | 0.001372 | 0.001117 |
| has_binary_classes2_test.test | RUN | 0.200280 | 0.922155 | 1.689658 | 0.001333 | 0.001498 | 0.001050 |
| has_binary_classes1_test.test | RUN | 0.194265 | 0.931218 | 1.590974 | 0.001180 | 0.001574 | 0.001221 |
| has_binary_classes0_test.test | RUN | 0.203403 | 0.947847 | 1.654163 | 0.001026 | 0.001291 | 0.001234 |
| function_traits_test.test | RUN | 0.090338 | 0.245594 | 0.348901 | 0.001129 | 0.001510 | 0.001148 |
| floating_point_promotion_test.test | RUN | 0.084639 | 0.243401 | 0.320357 | 0.001165 | 0.001416 | 0.001228 |
| extent_test.test | RUN | 0.089060 | 0.243227 | 0.348752 | 0.001129 | 0.001322 | 0.001095 |
| enable_if_test.test | RUN | 0.080658 | 0.205414 | 0.257463 | 0.000979 | 0.001299 | 0.001073 |
| disjunction_test.test | RUN | 0.082785 | 0.215596 | 0.280397 | 0.001044 | 0.001420 | 0.001145 |
| detected_test.test | RUN | 0.082319 | 0.206498 | 0.258417 | 0.001337 | 0.001206 | 0.001288 |
| detected_or_test.test | RUN | 0.082567 | 0.218897 | 0.278562 | 0.001155 | 0.001556 | 0.000992 |
| decay_test.test | RUN | 0.219208 | 0.840367 | 1.568691 | 0.001105 | 0.001376 | 0.001122 |
| cxx14_aliases_test.test | RUN | 0.136531 | 0.317453 | 0.420594 | 0.001209 | 0.001636 | 0.001131 |
| copy_reference_test.test | RUN | 0.084850 | 0.214736 | 0.276520 | 0.001072 | 0.001264 | 0.001098 |
| copy_cv_test.test | RUN | 0.085853 | 0.228013 | 0.309427 | 0.001080 | 0.001454 | 0.001205 |
| copy_cv_ref_test.test | RUN | 0.123815 | 0.374174 | 0.636272 | 0.001128 | 0.001178 | 0.001214 |
| conjunction_test.test | RUN | 0.083647 | 0.222660 | 0.286853 | 0.001138 | 0.001331 | 0.001174 |
| conditional_test.test | RUN | 0.083293 | 0.207016 | 0.280821 | 0.001000 | 0.001310 | 0.001174 |
| common_type_test.test | RUN | 0.107392 | 0.328090 | 0.532035 | 0.001061 | 0.001187 | 0.001157 |
| common_type_sfinae_test.test | RUN | 0.080799 | 0.201276 | 0.262914 | 0.001025 | 0.001372 | 0.001301 |
| common_type_sfinae2_test.test | RUN | 0.085694 | 0.215345 | 0.290703 | 0.001118 | 0.001110 | 0.001085 |
| common_type_6_test.test | RUN | 0.087882 | 0.218136 | 0.295359 | 0.001034 | 0.001079 | 0.001222 |
| common_type_5_test.test | RUN | 0.087841 | 0.218089 | 0.290931 | 0.001142 | 0.001286 | 0.000984 |
| common_type_4_test.test | RUN | 0.088794 | 0.235542 | 0.331672 | 0.001086 | 0.001261 | 0.001175 |
| common_type_3_test.test | RUN | 0.078944 | 0.206765 | 0.253556 | 0.001147 | 0.001184 | 0.001159 |
| common_type_2_test.test | RUN | 0.107331 | 0.316838 | 0.520078 | 0.001107 | 0.001534 | 0.001153 |
| alignment_of_test.test | RUN | 0.091218 | 0.259208 | 0.348824 | 0.001177 | 0.001422 | 0.001112 |
| alignment_of_a2_test.test | RUN | 0.091661 | 0.258437 | 0.357552 | 0.001263 | 0.001254 | 0.001404 |
| aligned_storage_test.test | RUN | 0.097228 | 0.255031 | 0.317457 | 0.001148 | 0.001019 | 0.001134 |
| aligned_storage_empy_test.test | RUN | 0.108643 | 0.294284 | 0.429234 | 0.001088 | 0.001440 | 0.001120 |
| aligned_storage_a2_test.test | RUN | 0.094122 | 0.254643 | 0.313883 | 0.001154 | 0.001434 | 0.001226 |
| add_volatile_test.test | RUN | 0.201720 | 0.726188 | 1.449864 | 0.001330 | 0.001173 | 0.001095 |
| add_rvalue_reference_test.test | RUN | 0.226984 | 0.814066 | 1.700413 | 0.001109 | 0.001337 | 0.001114 |
| add_reference_test.test | RUN | 0.217018 | 0.813940 | 1.665920 | 0.001060 | 0.001461 | 0.001254 |
| add_pointer_test.test | RUN | 0.139884 | 0.461523 | 0.873630 | 0.001149 | 0.001175 | 0.001165 |
| add_lvalue_reference_test.test | RUN | 0.218719 | 0.796854 | 1.680631 | 0.001045 | 0.001340 | 0.001081 |
| add_cv_test.test | RUN | 0.206393 | 0.768373 | 1.595069 | 0.000977 | 0.001385 | 0.001142 |
| add_const_test.test | RUN | 0.206775 | 0.757821 | 1.545852 | 0.001142 | 0.001256 | 0.001072 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.077040 | 0.200866 | 0.258419 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.078724 | 0.203675 | 0.268648 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.075951 | 0.181110 | 0.256128 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.079607 | 0.192789 | 0.249103 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.078681 | 0.195303 | 0.249043 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.076577 | 0.190315 | 0.242864 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.077747 | 0.191950 | 0.248291 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.075840 | 0.191308 | 0.248776 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.076695 | 0.195312 | 0.249726 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.077741 | 0.191518 | 0.247587 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.077015 | 0.192103 | 0.248211 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.077768 | 0.193172 | 0.246270 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.079297 | 0.198343 | 0.246017 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.078187 | 0.191987 | 0.244788 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.077916 | 0.194921 | 0.245624 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.077661 | 0.188505 | 0.249946 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.077732 | 0.196301 | 0.249308 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.078169 | 0.194536 | 0.246224 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.078205 | 0.192010 | 0.247326 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.077099 | 0.195425 | 0.250841 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.076988 | 0.193614 | 0.246219 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.078053 | 0.195955 | 0.246746 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.122561 | 0.415089 | 0.680044 | 0.001106 | 0.001284 | 0.001405 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.116307 | 0.416544 | 0.678151 | 0.001115 | 0.001119 | 0.001190 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.120064 | 0.421826 | 0.673257 | 0.000962 | 0.000921 | 0.001121 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.124854 | 0.405500 | 0.668710 | 0.000804 | 0.000915 | 0.001203 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.077426 | 0.320292 | 0.377020 | 0.000800 | 0.000947 | 0.000899 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.999×, 0.997× | 1.005× |
| clang | 1.025× | 1.023×, 1.026× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000781s | 0.000762s | 0.000765s | byte equality observed |
| add_cv_test.test | 10 | 0.000796s | 0.000755s | 0.000771s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000788s | 0.000758s | 0.000772s | byte equality observed |
| add_pointer_test.test | 10 | 0.000766s | 0.000781s | 0.000774s | byte equality observed |
| add_reference_test.test | 10 | 0.000767s | 0.000767s | 0.000785s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000758s | 0.000778s | 0.000764s | byte equality observed |
| add_volatile_test.test | 10 | 0.000797s | 0.000768s | 0.000788s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000809s | 0.000819s | 0.000844s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000772s | 0.000762s | 0.000782s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000815s | 0.000804s | 0.000821s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000796s | 0.000752s | 0.000750s | byte equality observed |
| alignment_of_test.test | 10 | 0.000755s | 0.000758s | 0.000781s | byte equality observed |
| common_type_2_test.test | 10 | 0.000766s | 0.000748s | 0.000757s | byte equality observed |
| common_type_3_test.test | 10 | 0.000767s | 0.000772s | 0.000767s | byte equality observed |
| common_type_4_test.test | 10 | 0.000745s | 0.000762s | 0.000778s | byte equality observed |
| common_type_5_test.test | 10 | 0.000748s | 0.000778s | 0.000793s | byte equality observed |
| common_type_6_test.test | 10 | 0.000780s | 0.000764s | 0.000785s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000778s | 0.000762s | 0.000768s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000766s | 0.000747s | 0.000782s | byte equality observed |
| common_type_test.test | 10 | 0.000764s | 0.000754s | 0.000761s | byte equality observed |
| conditional_test.test | 10 | 0.000785s | 0.000761s | 0.000756s | byte equality observed |
| conjunction_test.test | 10 | 0.000779s | 0.000763s | 0.000764s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000776s | 0.000780s | 0.000778s | byte equality observed |
| copy_cv_test.test | 10 | 0.000764s | 0.000749s | 0.000751s | byte equality observed |
| copy_reference_test.test | 10 | 0.000792s | 0.000748s | 0.000758s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000759s | 0.000743s | 0.000752s | byte equality observed |
| decay_test.test | 10 | 0.000781s | 0.000762s | 0.000760s | byte equality observed |
| detected_or_test.test | 10 | 0.000769s | 0.000774s | 0.000780s | byte equality observed |
| detected_test.test | 10 | 0.000798s | 0.000762s | 0.000798s | byte equality observed |
| disjunction_test.test | 10 | 0.000794s | 0.000744s | 0.000814s | byte equality observed |
| enable_if_test.test | 10 | 0.000772s | 0.000756s | 0.000754s | byte equality observed |
| extent_test.test | 10 | 0.000774s | 0.000762s | 0.000771s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000767s | 0.000762s | 0.000758s | byte equality observed |
| function_traits_test.test | 10 | 0.000782s | 0.000795s | 0.000772s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000772s | 0.000761s | 0.000745s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000777s | 0.000769s | 0.000762s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000751s | 0.000752s | 0.000757s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000765s | 0.000758s | 0.000766s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000745s | 0.000777s | 0.000754s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000767s | 0.000748s | 0.000777s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000760s | 0.000757s | 0.000769s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000760s | 0.000783s | 0.000770s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000793s | 0.000770s | 0.000764s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000763s | 0.000754s | 0.000769s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000766s | 0.000763s | 0.000772s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000768s | 0.000740s | 0.000784s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000799s | 0.000768s | 0.000768s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000770s | 0.000770s | 0.000790s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000755s | 0.000751s | 0.000794s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000752s | 0.000763s | 0.000786s | byte equality observed |
| has_complement_test.test | 10 | 0.000768s | 0.000763s | 0.000775s | byte equality observed |
| has_dereference_test.test | 10 | 0.000763s | 0.000779s | 0.000793s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000762s | 0.000765s | 0.000777s | byte equality observed |
| has_divides_test.test | 10 | 0.000771s | 0.000783s | 0.000756s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000777s | 0.000785s | 0.000796s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000782s | 0.000796s | 0.000800s | byte equality observed |
| has_greater_test.test | 10 | 0.000758s | 0.000785s | 0.000773s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000772s | 0.000761s | 0.000772s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000777s | 0.000756s | 0.000754s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000773s | 0.000752s | 0.000765s | byte equality observed |
| has_less_test.test | 10 | 0.000777s | 0.000766s | 0.000757s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000771s | 0.000748s | 0.000739s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000772s | 0.000740s | 0.000762s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000790s | 0.000763s | 0.000763s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000778s | 0.000764s | 0.000769s | byte equality observed |
| has_minus_test.test | 10 | 0.000785s | 0.000766s | 0.000809s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000755s | 0.000749s | 0.000779s | byte equality observed |
| has_modulus_test.test | 10 | 0.000771s | 0.000789s | 0.000769s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000763s | 0.000769s | 0.000769s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000780s | 0.000762s | 0.000767s | byte equality observed |
| has_negate_test.test | 10 | 0.000743s | 0.000764s | 0.000781s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000765s | 0.000755s | 0.000761s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000775s | 0.000774s | 0.000770s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000761s | 0.000789s | 0.000764s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000793s | 0.000788s | 0.000777s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000787s | 0.000746s | 0.000761s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000774s | 0.000756s | 0.000782s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000771s | 0.000738s | 0.000777s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000764s | 0.000760s | 0.000771s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000761s | 0.000800s | 0.000779s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000774s | 0.000764s | 0.000785s | byte equality observed |
| has_plus_test.test | 10 | 0.000750s | 0.000759s | 0.000804s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000780s | 0.000757s | 0.000806s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000786s | 0.000763s | 0.000796s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000783s | 0.000778s | 0.000789s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000766s | 0.000773s | 0.000767s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000765s | 0.000782s | 0.000773s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000760s | 0.000787s | 0.000766s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000770s | 0.000792s | 0.000782s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000767s | 0.000758s | 0.000775s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000760s | 0.000769s | 0.000786s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000760s | 0.000755s | 0.000808s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000758s | 0.000757s | 0.000776s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000771s | 0.000743s | 0.000790s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000779s | 0.000758s | 0.000784s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000767s | 0.000792s | 0.000769s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000797s | 0.000815s | 0.000793s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000808s | 0.000837s | 0.000805s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000797s | 0.000833s | 0.000804s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000784s | 0.000780s | 0.000768s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000785s | 0.000776s | 0.000733s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000773s | 0.000797s | 0.000789s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000787s | 0.000764s | 0.000777s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000748s | 0.000761s | 0.000774s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000768s | 0.000745s | 0.000742s | byte equality observed |
| integral_constant_test.test | 10 | 0.000360s | 0.000353s | 0.000765s | byte equality observed |
| is_abstract_test.test | 10 | 0.000777s | 0.000760s | 0.000779s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000772s | 0.000748s | 0.000743s | byte equality observed |
| is_array_test.test | 10 | 0.000767s | 0.000754s | 0.000767s | byte equality observed |
| is_assignable_test.test | 10 | 0.000760s | 0.000757s | 0.000774s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000767s | 0.000765s | 0.000772s | byte equality observed |
| is_base_of_test.test | 10 | 0.000766s | 0.000779s | 0.000763s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000780s | 0.000783s | 0.000787s | byte equality observed |
| is_class_test.test | 10 | 0.000766s | 0.000766s | 0.000774s | byte equality observed |
| is_complete_test.test | 10 | 0.000751s | 0.000794s | 0.000781s | byte equality observed |
| is_complex_test.test | 10 | 0.000764s | 0.000749s | 0.000761s | byte equality observed |
| is_compound_test.test | 10 | 0.000750s | 0.000746s | 0.000729s | byte equality observed |
| is_const_test.test | 10 | 0.000756s | 0.000738s | 0.000790s | byte equality observed |
| is_constructible_test.test | 10 | 0.000758s | 0.000760s | 0.000735s | byte equality observed |
| is_convertible_test.test | 10 | 0.000755s | 0.000751s | 0.000767s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000760s | 0.000757s | 0.000755s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000759s | 0.000770s | 0.000762s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000747s | 0.000748s | 0.000763s | byte equality observed |
| is_destructible_test.test | 10 | 0.000747s | 0.000747s | 0.000753s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000753s | 0.000766s | 0.000764s | byte equality observed |
| is_detected_test.test | 10 | 0.000751s | 0.000785s | 0.000767s | byte equality observed |
| is_empty_test.test | 10 | 0.000765s | 0.000774s | 0.000756s | byte equality observed |
| is_enum_test.test | 10 | 0.000762s | 0.000768s | 0.000772s | byte equality observed |
| is_final_test.test | 10 | 0.000776s | 0.000773s | 0.000752s | byte equality observed |
| is_float_test.test | 10 | 0.000754s | 0.000779s | 0.000770s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000784s | 0.000787s | 0.000762s | byte equality observed |
| is_function_test.test | 10 | 0.000761s | 0.000758s | 0.000795s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000771s | 0.000756s | 0.000771s | byte equality observed |
| is_integral_test.test | 10 | 0.000769s | 0.000756s | 0.000811s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000762s | 0.000763s | 0.000775s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000794s | 0.000776s | 0.000804s | byte equality observed |
| is_member_func_test.test | 10 | 0.000787s | 0.000780s | 0.000778s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000768s | 0.000742s | 0.000777s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000755s | 0.000741s | 0.000765s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000769s | 0.000786s | 0.000768s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000777s | 0.000772s | 0.000780s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000761s | 0.000791s | 0.000797s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000777s | 0.000791s | 0.000783s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000750s | 0.000790s | 0.000789s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000767s | 0.000780s | 0.000791s | byte equality observed |
| is_object_test.test | 10 | 0.000781s | 0.000756s | 0.000765s | byte equality observed |
| is_pod_test.test | 10 | 0.000769s | 0.000767s | 0.000792s | byte equality observed |
| is_pointer_test.test | 10 | 0.000796s | 0.000782s | 0.000792s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000781s | 0.000760s | 0.000797s | byte equality observed |
| is_reference_test.test | 10 | 0.000782s | 0.000771s | 0.000789s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000786s | 0.000774s | 0.000780s | byte equality observed |
| is_same_test.test | 10 | 0.000748s | 0.000786s | 0.000766s | byte equality observed |
| is_scalar_test.test | 10 | 0.000771s | 0.000789s | 0.000759s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000763s | 0.000801s | 0.000768s | byte equality observed |
| is_signed_test.test | 10 | 0.000757s | 0.000785s | 0.000749s | byte equality observed |
| is_stateless_test.test | 10 | 0.000773s | 0.000763s | 0.000765s | byte equality observed |
| is_swappable_test.test | 10 | 0.000777s | 0.000780s | 0.000775s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000792s | 0.000768s | 0.000800s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000815s | 0.000738s | 0.000771s | byte equality observed |
| is_union_test.test | 10 | 0.000763s | 0.000736s | 0.000742s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000793s | 0.000746s | 0.000747s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000798s | 0.000763s | 0.000766s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000767s | 0.000746s | 0.000766s | byte equality observed |
| is_void_test.test | 10 | 0.000780s | 0.000747s | 0.000773s | byte equality observed |
| is_volatile_test.test | 10 | 0.000785s | 0.000767s | 0.000764s | byte equality observed |
| make_signed_test.test | 10 | 0.000797s | 0.000781s | 0.000782s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000771s | 0.000771s | 0.000794s | byte equality observed |
| make_void_test.test | 10 | 0.000789s | 0.000760s | 0.000769s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000365s | 0.000365s | 0.000763s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000366s | 0.000348s | 0.000764s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000360s | 0.000358s | 0.000776s | byte equality observed |
| negation_test.test | 10 | 0.000754s | 0.000784s | 0.000744s | byte equality observed |
| promote_basic_test.test | 10 | 0.000360s | 0.000344s | 0.000758s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000364s | 0.000367s | 0.000762s | byte equality observed |
| promote_enum_test.test | 10 | 0.000356s | 0.000359s | 0.000756s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000352s | 0.000356s | 0.000758s | byte equality observed |
| rank_test.test | 10 | 0.000757s | 0.000756s | 0.000767s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000777s | 0.000780s | 0.000772s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000783s | 0.000778s | 0.000768s | byte equality observed |
| remove_const_test.test | 10 | 0.000769s | 0.000778s | 0.000765s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000777s | 0.000780s | 0.000753s | byte equality observed |
| remove_cv_test.test | 10 | 0.000759s | 0.000759s | 0.000749s | byte equality observed |
| remove_extent_test.test | 10 | 0.000766s | 0.000742s | 0.000772s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000774s | 0.000765s | 0.000740s | byte equality observed |
| remove_reference_test.test | 10 | 0.000785s | 0.000756s | 0.000753s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000775s | 0.000771s | 0.000763s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000765s | 0.000747s | 0.000777s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000764s | 0.000752s | 0.000779s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000756s | 0.000764s | 0.000756s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000759s | 0.000768s | 0.000771s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000761s | 0.000752s | 0.000772s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000763s | 0.000768s | 0.000775s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000753s | 0.000775s | 0.000786s | byte equality observed |
| type_identity_test.test | 10 | 0.000768s | 0.000767s | 0.000767s | byte equality observed |
| type_traits_test.test | 10 | 0.000362s | 0.000359s | 0.000757s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000822s | 0.000819s | 0.000818s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
