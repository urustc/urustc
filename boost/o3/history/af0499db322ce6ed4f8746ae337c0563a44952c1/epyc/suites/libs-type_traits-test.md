# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.090623 | 0.235663 | 0.322286 | 0.001373 | 0.001430 | 0.001311 |
| type_traits_test.test | RUN | 0.125670 | 0.263200 | 0.305261 | 0.000454 | 0.000583 | 0.001320 |
| type_identity_test.test | RUN | 0.228810 | 0.848764 | 1.671689 | 0.001517 | 0.001606 | 0.001494 |
| tricky_rvalue_test.test | RUN | 0.084944 | 0.191160 | 0.248025 | 0.001329 | 0.001655 | 0.001120 |
| tricky_partial_spec_test.test | RUN | 0.100419 | 0.285138 | 0.422371 | 0.001331 | 0.001548 | 0.001510 |
| tricky_is_enum_test.test | RUN | 0.081868 | 0.187346 | 0.241447 | 0.001400 | 0.001539 | 0.001446 |
| tricky_incomplete_type_test.test | RUN | 0.134979 | 0.298074 | 0.379217 | 0.001363 | 0.001385 | 0.001253 |
| tricky_function_type_test.test | RUN | 0.103658 | 0.292726 | 0.434687 | 0.001520 | 0.001413 | 0.001354 |
| tricky_add_pointer_test.test | RUN | 0.152288 | 0.497916 | 0.994047 | 0.001376 | 0.001439 | 0.001496 |
| tricky_abstract_type_test.test | RUN | 0.085285 | 0.193413 | 0.241320 | 0.001456 | 0.001182 | 0.001469 |
| remove_volatile_test.test | RUN | 0.204805 | 0.687318 | 1.463013 | 0.001551 | 0.001493 | 0.001429 |
| remove_reference_test.test | RUN | 0.216758 | 0.747564 | 1.567849 | 0.001527 | 0.001570 | 0.001387 |
| remove_pointer_test.test | RUN | 0.228758 | 0.771010 | 1.619473 | 0.001426 | 0.001253 | 0.001361 |
| remove_extent_test.test | RUN | 0.216038 | 0.761743 | 1.546789 | 0.001395 | 0.001566 | 0.001385 |
| remove_cv_test.test | RUN | 0.212059 | 0.768842 | 1.521088 | 0.001553 | 0.001663 | 0.001399 |
| remove_cv_ref_test.test | RUN | 0.455640 | 1.883928 | 3.676969 | 0.001436 | 0.001434 | 0.001278 |
| remove_const_test.test | RUN | 0.214515 | 0.729357 | 1.403899 | 0.001360 | 0.001612 | 0.001313 |
| remove_bounds_test.test | RUN | 0.225486 | 0.771260 | 1.565845 | 0.001375 | 0.001456 | 0.001250 |
| remove_all_extents_test.test | RUN | 0.223290 | 0.775570 | 1.468025 | 0.001398 | 0.001364 | 0.001259 |
| rank_test.test | RUN | 0.084137 | 0.197978 | 0.255042 | 0.001331 | 0.001590 | 0.001467 |
| promote_mpl_test.test | RUN | 0.068803 | 0.192394 | 0.181757 | 0.000616 | 0.000559 | 0.001348 |
| promote_enum_test.test | RUN | 0.018979 | 0.058800 | 0.048399 | 0.000543 | 0.000663 | 0.001317 |
| promote_enum_msvc_bug_test.test | RUN | 0.016878 | 0.041483 | 0.043149 | 0.000506 | 0.000527 | 0.001344 |
| promote_basic_test.test | RUN | 0.019812 | 0.050766 | 0.051066 | 0.000658 | 0.000535 | 0.001356 |
| negation_test.test | RUN | 0.086971 | 0.177604 | 0.216735 | 0.001386 | 0.001435 | 0.001562 |
| mpl_interop_test3.test | RUN | 0.066709 | 0.167685 | 0.166135 | 0.000587 | 0.000568 | 0.001343 |
| mpl_interop_test2.test | RUN | 0.028365 | 0.050396 | 0.049313 | 0.000599 | 0.000553 | 0.001360 |
| mpl_interop_test1.test | RUN | 0.015468 | 0.037396 | 0.037633 | 0.000675 | 0.000656 | 0.001306 |
| make_void_test.test | RUN | 0.091244 | 0.191892 | 0.258610 | 0.001478 | 0.001387 | 0.001450 |
| make_unsigned_test.test | RUN | 0.104024 | 0.246267 | 0.323098 | 0.001328 | 0.001365 | 0.001326 |
| make_signed_test.test | RUN | 0.105550 | 0.205778 | 0.337725 | 0.001357 | 0.001371 | 0.001357 |
| is_volatile_test.test | RUN | 0.096413 | 0.179243 | 0.278411 | 0.001513 | 0.001398 | 0.001367 |
| is_void_test.test | RUN | 0.090631 | 0.202882 | 0.263887 | 0.001508 | 0.001340 | 0.001280 |
| is_virtual_base_of_test.test | RUN | 0.103549 | 0.249890 | 0.359516 | 0.001411 | 0.001388 | 0.001308 |
| is_unsigned_test.test | RUN | 0.092849 | 0.204358 | 0.272634 | 0.001294 | 0.001127 | 0.001142 |
| is_unscoped_enum_test.test | RUN | 0.089337 | 0.183836 | 0.227147 | 0.001508 | 0.001454 | 0.001412 |
| is_union_test.test | RUN | 0.096222 | 0.233119 | 0.325612 | 0.001458 | 0.001310 | 0.001408 |
| is_unbounded_array_test.test | RUN | 0.087232 | 0.203547 | 0.260571 | 0.001354 | 0.001481 | 0.001451 |
| is_trivially_copyable_test.test | RUN | 0.141654 | 0.415046 | 0.629360 | 0.001542 | 0.001440 | 0.001344 |
| is_swappable_test.test | RUN | 0.121504 | 0.327115 | 0.481095 | 0.001327 | 0.001644 | 0.001106 |
| is_stateless_test.test | RUN | 0.132239 | 0.350929 | 0.558722 | 0.001470 | 0.001443 | 0.001399 |
| is_signed_test.test | RUN | 0.094657 | 0.208838 | 0.293466 | 0.001427 | 0.001669 | 0.001305 |
| is_scoped_enum_test.test | RUN | 0.093057 | 0.189898 | 0.240661 | 0.001490 | 0.001295 | 0.001408 |
| is_scalar_test.test | RUN | 0.119005 | 0.327148 | 0.467628 | 0.001493 | 0.001483 | 0.001313 |
| is_same_test.test | RUN | 0.091477 | 0.206359 | 0.260684 | 0.001403 | 0.001543 | 0.001351 |
| is_rvalue_reference_test.test | RUN | 0.095065 | 0.223261 | 0.306088 | 0.001384 | 0.001513 | 0.001237 |
| is_reference_test.test | RUN | 0.094185 | 0.225179 | 0.313347 | 0.001329 | 0.001390 | 0.001354 |
| is_polymorphic_test.test | RUN | 0.095050 | 0.238632 | 0.314851 | 0.001548 | 0.001554 | 0.001432 |
| is_pointer_test.test | RUN | 0.093433 | 0.225574 | 0.323041 | 0.001558 | 0.001541 | 0.002636 |
| is_pod_test.test | RUN | 0.121450 | 0.354566 | 0.618291 | 0.001486 | 0.001570 | 0.001221 |
| is_object_test.test | RUN | 0.090109 | 0.186411 | 0.311062 | 0.001332 | 0.001604 | 0.001610 |
| is_nothrow_swappable_test.test | RUN | 0.124527 | 0.340431 | 0.572012 | 0.001546 | 0.001398 | 0.001298 |
| is_nothrow_move_constructible_test.test | RUN | 0.119106 | 0.348174 | 0.539548 | 0.001476 | 0.001484 | 0.001338 |
| is_nothrow_move_assignable_test.test | RUN | 0.120579 | 0.353464 | 0.526908 | 0.001362 | 0.001477 | 0.001453 |
| is_noncopyable_test.test | RUN | 0.087333 | 0.200151 | 0.258890 | 0.001342 | 0.001334 | 0.001470 |
| is_member_pointer_test.test | RUN | 0.089853 | 0.201000 | 0.264138 | 0.001433 | 0.001537 | 0.001292 |
| is_member_obj_test.test | RUN | 0.086414 | 0.205238 | 0.261655 | 0.001499 | 0.001476 | 0.001252 |
| is_member_func_test.test | RUN | 0.094090 | 0.211795 | 0.273506 | 0.001385 | 0.001627 | 0.001130 |
| is_lvalue_reference_test.test | RUN | 0.099773 | 0.219508 | 0.316550 | 0.001392 | 0.001427 | 0.001337 |
| is_list_constructible_test.test | RUN | 0.109734 | 0.257613 | 0.328641 | 0.001521 | 0.001624 | 0.001365 |
| is_integral_test.test | RUN | 0.107950 | 0.303624 | 0.475502 | 0.001644 | 0.001450 | 0.001285 |
| is_fundamental_test.test | RUN | 0.110168 | 0.328137 | 0.491410 | 0.001298 | 0.001494 | 0.001267 |
| is_function_test.test | RUN | 0.091634 | 0.209304 | 0.271833 | 0.001316 | 0.001502 | 0.001303 |
| is_floating_point_test.test | RUN | 0.095472 | 0.234464 | 0.301524 | 0.001578 | 0.001604 | 0.001410 |
| is_float_test.test | RUN | 0.090954 | 0.233358 | 0.321542 | 0.001533 | 0.001446 | 0.001399 |
| is_final_test.test | RUN | 0.091605 | 0.231016 | 0.325227 | 0.001325 | 0.001518 | 0.001443 |
| is_enum_test.test | RUN | 0.084165 | 0.201415 | 0.236976 | 0.001184 | 0.001392 | 0.001187 |
| is_empty_test.test | RUN | 0.092866 | 0.219764 | 0.278146 | 0.001575 | 0.001466 | 0.001364 |
| is_detected_test.test | RUN | 0.084333 | 0.188073 | 0.228927 | 0.001456 | 0.001344 | 0.001299 |
| is_detected_exact_test.test | RUN | 0.084851 | 0.190550 | 0.231461 | 0.001344 | 0.001405 | 0.001086 |
| is_destructible_test.test | RUN | 0.117790 | 0.350205 | 0.541918 | 0.001398 | 0.001157 | 0.001368 |
| is_default_constr_test.test | RUN | 0.121664 | 0.345061 | 0.544575 | 0.001527 | 0.001070 | 0.001322 |
| is_copy_constructible_test.test | RUN | 0.125672 | 0.363103 | 0.598487 | 0.001370 | 0.001109 | 0.001118 |
| is_copy_assignable_test.test | RUN | 0.122796 | 0.326259 | 0.591402 | 0.001439 | 0.001188 | 0.001252 |
| is_convertible_test.test | RUN | 0.120009 | 0.212134 | 0.485201 | 0.001330 | 0.001002 | 0.001260 |
| is_constructible_test.test | RUN | 0.099608 | 0.223643 | 0.354319 | 0.001402 | 0.001276 | 0.001106 |
| is_const_test.test | RUN | 0.089566 | 0.206064 | 0.296194 | 0.001338 | 0.001348 | 0.001293 |
| is_compound_test.test | RUN | 0.086132 | 0.174237 | 0.245300 | 0.001344 | 0.001487 | 0.001473 |
| is_complex_test.test | RUN | 0.113178 | 0.237744 | 0.314223 | 0.001434 | 0.001168 | 0.001412 |
| is_complete_test.test | RUN | 0.098825 | 0.240133 | 0.359122 | 0.001460 | 0.001240 | 0.001197 |
| is_class_test.test | RUN | 0.092536 | 0.213449 | 0.297896 | 0.001392 | 0.001157 | 0.001356 |
| is_bounded_array_test.test | RUN | 0.085184 | 0.194630 | 0.265904 | 0.001326 | 0.001273 | 0.001011 |
| is_base_of_test.test | RUN | 0.092765 | 0.211535 | 0.302233 | 0.001373 | 0.001121 | 0.001241 |
| is_base_and_derived_test.test | RUN | 0.092886 | 0.211461 | 0.296163 | 0.001428 | 0.000936 | 0.001484 |
| is_assignable_test.test | RUN | 0.104811 | 0.294896 | 0.453228 | 0.001340 | 0.001347 | 0.001237 |
| is_array_test.test | RUN | 0.088591 | 0.204983 | 0.288472 | 0.001446 | 0.001296 | 0.001381 |
| is_arithmetic_test.test | RUN | 0.099337 | 0.303279 | 0.483499 | 0.001407 | 0.001267 | 0.001450 |
| is_abstract_test.test | RUN | 0.187446 | 0.837984 | 1.512030 | 0.001159 | 0.001492 | 0.001388 |
| integral_constant_test.test | RUN | 0.014280 | 0.034987 | 0.034326 | 0.000509 | 0.000644 | 0.001175 |
| has_virtual_destructor_test.test | RUN | 0.091898 | 0.231539 | 0.343286 | 0.001502 | 0.001445 | 0.001423 |
| has_unary_plus_test.test | RUN | 0.175486 | 0.885974 | 1.152592 | 0.001623 | 0.001541 | 0.001464 |
| has_unary_minus_test.test | RUN | 0.178469 | 0.852815 | 1.112196 | 0.001597 | 0.001352 | 0.001448 |
| has_trivial_move_constructor_test.test | RUN | 0.122436 | 0.359001 | 0.563301 | 0.001324 | 0.001274 | 0.001206 |
| has_trivial_move_assign_test.test | RUN | 0.120326 | 0.340898 | 0.550435 | 0.001157 | 0.001417 | 0.001394 |
| has_trivial_destructor_test.test | RUN | 0.117292 | 0.346484 | 0.560160 | 0.001496 | 0.001293 | 0.001351 |
| has_trivial_copy_test.test | RUN | 0.119920 | 0.364601 | 0.570994 | 0.001559 | 0.001676 | 0.001515 |
| has_trivial_constr_test.test | RUN | 0.124888 | 0.375091 | 0.588127 | 0.001397 | 0.001669 | 0.001492 |
| has_trivial_assign_test.test | RUN | 0.118814 | 0.373755 | 0.565607 | 0.001477 | 0.001680 | 0.001460 |
| has_right_shift_test.test | RUN | 0.180408 | 0.699031 | 1.265630 | 0.001651 | 0.001556 | 0.001270 |
| has_right_shift_assign_test.test | RUN | 0.172793 | 0.692684 | 1.190383 | 0.001424 | 0.001613 | 0.001155 |
| has_prefix_classes3_test.test | RUN | 0.126398 | 0.387799 | 0.593267 | 0.001334 | 0.001431 | 0.001296 |
| has_prefix_classes2_test.test | RUN | 0.123659 | 0.384074 | 0.591191 | 0.001203 | 0.001532 | 0.001390 |
| has_prefix_classes1_test.test | RUN | 0.129749 | 0.396479 | 0.628178 | 0.001395 | 0.001574 | 0.001360 |
| has_prefix_classes0_test.test | RUN | 0.125278 | 0.397043 | 0.616393 | 0.001520 | 0.001512 | 0.001391 |
| has_pre_increment_test.test | RUN | 0.165811 | 0.931413 | 1.153367 | 0.001358 | 0.001508 | 0.001429 |
| has_pre_decrement_test.test | RUN | 0.166447 | 0.917765 | 1.180746 | 0.001081 | 0.001674 | 0.001233 |
| has_postfix_classes3_test.test | RUN | 0.126213 | 0.401285 | 0.609063 | 0.001500 | 0.001435 | 0.001261 |
| has_postfix_classes2_test.test | RUN | 0.129178 | 0.392141 | 0.577096 | 0.001555 | 0.001430 | 0.001456 |
| has_postfix_classes1_test.test | RUN | 0.126926 | 0.401929 | 0.617504 | 0.001372 | 0.001353 | 0.001339 |
| has_postfix_classes0_test.test | RUN | 0.127004 | 0.395833 | 0.617727 | 0.001207 | 0.001430 | 0.001282 |
| has_post_increment_test.test | RUN | 0.173920 | 0.989284 | 1.163556 | 0.001514 | 0.001444 | 0.001485 |
| has_post_decrement_test.test | RUN | 0.169573 | 0.956635 | 1.152178 | 0.001498 | 0.001596 | 0.002581 |
| has_plus_test.test | RUN | 0.172415 | 0.698604 | 1.157637 | 0.001207 | 0.001364 | 0.001276 |
| has_plus_assign_test.test | RUN | 0.173196 | 0.704569 | 1.200415 | 0.001389 | 0.001514 | 0.001325 |
| has_operator_new_test.test | RUN | 0.119969 | 0.351247 | 0.559435 | 0.001563 | 0.001489 | 0.001316 |
| has_nothrow_destructor_test.test | RUN | 0.122773 | 0.391585 | 0.552465 | 0.001506 | 0.001529 | 0.001358 |
| has_nothrow_copy_test.test | RUN | 0.118190 | 0.378940 | 0.554535 | 0.001064 | 0.001475 | 0.001217 |
| has_nothrow_constr_test.test | RUN | 0.113661 | 0.369517 | 0.548317 | 0.001393 | 0.001613 | 0.001452 |
| has_nothrow_assign_test.test | RUN | 0.117846 | 0.359756 | 0.542247 | 0.001554 | 0.001642 | 0.001260 |
| has_not_equal_to_test.test | RUN | 0.176416 | 0.898913 | 1.147869 | 0.001276 | 0.001509 | 0.001334 |
| has_negate_test.test | RUN | 0.166312 | 0.663679 | 1.082362 | 0.001026 | 0.001448 | 0.001447 |
| has_multiplies_test.test | RUN | 0.171843 | 0.675208 | 1.158234 | 0.001263 | 0.001413 | 0.001361 |
| has_multiplies_assign_test.test | RUN | 0.178920 | 0.670500 | 1.152938 | 0.001539 | 0.001606 | 0.001175 |
| has_modulus_test.test | RUN | 0.172635 | 0.681457 | 1.137638 | 0.001406 | 0.001384 | 0.001350 |
| has_modulus_assign_test.test | RUN | 0.173072 | 0.673632 | 1.162485 | 0.001185 | 0.001381 | 0.001482 |
| has_minus_test.test | RUN | 0.174545 | 0.707849 | 1.206786 | 0.001238 | 0.001622 | 0.001272 |
| has_minus_assign_test.test | RUN | 0.180494 | 0.675589 | 1.223088 | 0.001562 | 0.001626 | 0.001277 |
| has_logical_or_test.test | RUN | 0.173500 | 0.691804 | 1.217539 | 0.001315 | 0.001530 | 0.001367 |
| has_logical_not_test.test | RUN | 0.167435 | 0.683033 | 1.127854 | 0.001315 | 0.001583 | 0.001470 |
| has_logical_and_test.test | RUN | 0.173358 | 0.690052 | 1.219055 | 0.001374 | 0.001539 | 0.001467 |
| has_less_test.test | RUN | 0.177541 | 0.727927 | 1.223193 | 0.001470 | 0.001140 | 0.001313 |
| has_less_equal_test.test | RUN | 0.168526 | 0.860622 | 1.131969 | 0.001301 | 0.001308 | 0.001398 |
| has_left_shift_test.test | RUN | 0.182404 | 0.785203 | 1.518245 | 0.001398 | 0.001606 | 0.001155 |
| has_left_shift_assign_test.test | RUN | 0.168736 | 0.668224 | 1.126484 | 0.001162 | 0.001572 | 0.001250 |
| has_greater_test.test | RUN | 0.175733 | 0.947554 | 1.187283 | 0.001500 | 0.001690 | 0.001386 |
| has_greater_equal_test.test | RUN | 0.175793 | 0.937960 | 1.116820 | 0.001398 | 0.001410 | 0.001335 |
| has_equal_to_test.test | RUN | 0.172916 | 0.949411 | 1.191232 | 0.001281 | 0.001294 | 0.001350 |
| has_divides_test.test | RUN | 0.173021 | 0.691367 | 1.135705 | 0.001175 | 0.001627 | 0.001460 |
| has_divides_assign_test.test | RUN | 0.175931 | 0.647695 | 1.175161 | 0.001423 | 0.001648 | 0.001306 |
| has_dereference_test.test | RUN | 0.169226 | 0.663244 | 1.073227 | 0.001436 | 0.001662 | 0.001404 |
| has_complement_test.test | RUN | 0.169962 | 0.902462 | 1.161839 | 0.001037 | 0.001455 | 0.001220 |
| has_bit_xor_test.test | RUN | 0.169546 | 0.682211 | 1.155552 | 0.001357 | 0.001517 | 0.001294 |
| has_bit_xor_assign_test.test | RUN | 0.173920 | 0.675300 | 1.137605 | 0.001413 | 0.001608 | 0.001172 |
| has_bit_or_test.test | RUN | 0.170753 | 0.680674 | 1.122842 | 0.001433 | 0.001636 | 0.001453 |
| has_bit_or_assign_test.test | RUN | 0.169352 | 0.692584 | 1.163529 | 0.001168 | 0.001648 | 0.001425 |
| has_bit_and_test.test | RUN | 0.169024 | 0.666198 | 1.157976 | 0.001171 | 0.001686 | 0.001274 |
| has_bit_and_assign_test.test | RUN | 0.168157 | 0.678971 | 1.171552 | 0.001534 | 0.001666 | 0.001221 |
| has_binary_classes9_test.test | RUN | 0.183012 | 0.803200 | 1.271769 | 0.001254 | 0.001585 | 0.001361 |
| has_binary_classes8_test.test | RUN | 0.182236 | 0.833311 | 1.305728 | 0.001176 | 0.001476 | 0.001456 |
| has_binary_classes7_test.test | RUN | 0.182876 | 0.796975 | 1.266251 | 0.001252 | 0.001441 | 0.001210 |
| has_binary_classes6_test.test | RUN | 0.185644 | 0.789459 | 1.331453 | 0.001560 | 0.001631 | 0.001513 |
| has_binary_classes5_test.test | RUN | 0.190327 | 0.787367 | 1.295616 | 0.001472 | 0.001646 | 0.001407 |
| has_binary_classes4_test.test | RUN | 0.189864 | 0.814442 | 1.327514 | 0.001220 | 0.001437 | 0.001317 |
| has_binary_classes3_test.test | RUN | 0.189981 | 0.850207 | 1.352195 | 0.001189 | 0.001473 | 0.001310 |
| has_binary_classes2_test.test | RUN | 0.190803 | 0.870391 | 1.316200 | 0.001458 | 0.001688 | 0.001212 |
| has_binary_classes1_test.test | RUN | 0.186627 | 0.839489 | 1.320251 | 0.001202 | 0.001540 | 0.001200 |
| has_binary_classes0_test.test | RUN | 0.185761 | 0.850970 | 1.306033 | 0.001459 | 0.001391 | 0.001269 |
| function_traits_test.test | RUN | 0.088232 | 0.228241 | 0.294686 | 0.001447 | 0.001689 | 0.001287 |
| floating_point_promotion_test.test | RUN | 0.090114 | 0.224130 | 0.275763 | 0.001355 | 0.001754 | 0.001394 |
| extent_test.test | RUN | 0.090713 | 0.231223 | 0.302666 | 0.001333 | 0.001427 | 0.001379 |
| enable_if_test.test | RUN | 0.083719 | 0.196026 | 0.227883 | 0.001424 | 0.001322 | 0.001422 |
| disjunction_test.test | RUN | 0.082157 | 0.194048 | 0.247282 | 0.001190 | 0.001512 | 0.001227 |
| detected_test.test | RUN | 0.084906 | 0.181150 | 0.232486 | 0.001456 | 0.001477 | 0.001379 |
| detected_or_test.test | RUN | 0.085439 | 0.195781 | 0.230240 | 0.001457 | 0.001643 | 0.001327 |
| decay_test.test | RUN | 0.208257 | 0.706649 | 1.415209 | 0.001276 | 0.001602 | 0.001393 |
| cxx14_aliases_test.test | RUN | 0.133878 | 0.280154 | 0.382841 | 0.001367 | 0.001412 | 0.001388 |
| copy_reference_test.test | RUN | 0.083313 | 0.191543 | 0.243080 | 0.001332 | 0.001344 | 0.001388 |
| copy_cv_test.test | RUN | 0.085589 | 0.202316 | 0.263306 | 0.001482 | 0.001473 | 0.001510 |
| copy_cv_ref_test.test | RUN | 0.118505 | 0.326784 | 0.565259 | 0.001272 | 0.001397 | 0.001187 |
| conjunction_test.test | RUN | 0.080869 | 0.195521 | 0.249663 | 0.001428 | 0.001400 | 0.001861 |
| conditional_test.test | RUN | 0.081390 | 0.189961 | 0.251030 | 0.001285 | 0.001496 | 0.001512 |
| common_type_test.test | RUN | 0.106970 | 0.287738 | 0.482858 | 0.001385 | 0.001663 | 0.001464 |
| common_type_sfinae_test.test | RUN | 0.083062 | 0.182493 | 0.220627 | 0.001417 | 0.001312 | 0.001447 |
| common_type_sfinae2_test.test | RUN | 0.085263 | 0.195559 | 0.242480 | 0.001352 | 0.001512 | 0.001151 |
| common_type_6_test.test | RUN | 0.089403 | 0.197348 | 0.268370 | 0.001306 | 0.001218 | 0.001192 |
| common_type_5_test.test | RUN | 0.085547 | 0.197149 | 0.261697 | 0.001348 | 0.001462 | 0.001463 |
| common_type_4_test.test | RUN | 0.089250 | 0.215662 | 0.290698 | 0.001245 | 0.001632 | 0.001356 |
| common_type_3_test.test | RUN | 0.079598 | 0.182673 | 0.233802 | 0.001301 | 0.001331 | 0.001515 |
| common_type_2_test.test | RUN | 0.107305 | 0.284435 | 0.445896 | 0.001355 | 0.001574 | 0.001355 |
| alignment_of_test.test | RUN | 0.090385 | 0.230269 | 0.306013 | 0.001369 | 0.001117 | 0.001325 |
| alignment_of_a2_test.test | RUN | 0.090727 | 0.228068 | 0.283066 | 0.001369 | 0.001060 | 0.001634 |
| aligned_storage_test.test | RUN | 0.091144 | 0.197846 | 0.280677 | 0.001237 | 0.001297 | 0.001513 |
| aligned_storage_empy_test.test | RUN | 0.101598 | 0.189446 | 0.359515 | 0.001308 | 0.001359 | 0.001394 |
| aligned_storage_a2_test.test | RUN | 0.088955 | 0.220378 | 0.283870 | 0.001535 | 0.001649 | 0.001464 |
| add_volatile_test.test | RUN | 0.182255 | 0.608609 | 1.250714 | 0.001389 | 0.001319 | 0.001428 |
| add_rvalue_reference_test.test | RUN | 0.201797 | 0.675014 | 1.441230 | 0.001287 | 0.001424 | 0.001422 |
| add_reference_test.test | RUN | 0.201725 | 0.674157 | 1.438234 | 0.001294 | 0.001404 | 0.001395 |
| add_pointer_test.test | RUN | 0.136134 | 0.387785 | 0.749370 | 0.001242 | 0.001533 | 0.001458 |
| add_lvalue_reference_test.test | RUN | 0.201352 | 0.710131 | 1.445232 | 0.001250 | 0.001487 | 0.001285 |
| add_cv_test.test | RUN | 0.189451 | 0.671159 | 1.348331 | 0.001307 | 0.001301 | 0.001081 |
| add_const_test.test | RUN | 0.189504 | 0.664716 | 1.388829 | 0.001375 | 0.001272 | 0.001340 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.076742 | 0.183520 | 0.222025 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.079308 | 0.184850 | 0.229300 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.076800 | 0.174249 | 0.256384 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.073301 | 0.174738 | 0.224721 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.078741 | 0.172012 | 0.229538 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.079009 | 0.177003 | 0.221954 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.080393 | 0.180578 | 0.222014 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.078362 | 0.207932 | 0.222103 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.079286 | 0.207545 | 0.224739 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.080036 | 0.207128 | 0.222935 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.079563 | 0.192729 | 0.232080 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.079217 | 0.176303 | 0.229510 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.079781 | 0.176001 | 0.225478 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.079047 | 0.171680 | 0.227396 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.077037 | 0.176659 | 0.227040 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.079117 | 0.167346 | 0.221857 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.078178 | 0.163196 | 0.221297 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.079316 | 0.160605 | 0.223002 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.077310 | 0.171915 | 0.220168 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.078293 | 0.174651 | 0.215596 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.075766 | 0.174410 | 0.218835 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.080718 | 0.171406 | 0.223740 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.121502 | 0.354271 | 0.592440 | 0.001408 | 0.001559 | 0.001537 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.114955 | 0.354890 | 0.577359 | 0.001253 | 0.001111 | 0.001089 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.118088 | 0.352518 | 0.578016 | 0.001148 | 0.001516 | 0.001063 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.122596 | 0.344492 | 0.580069 | 0.001152 | 0.001283 | 0.000917 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.077505 | 0.265574 | 0.327943 | 0.001135 | 0.001106 | 0.001083 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003×† | 0.977×, 1.029× | 0.986× |
| clang | 1.024× | 1.031×, 1.017× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000871s | 0.000832s | 0.000852s | byte equality observed |
| add_cv_test.test | 10 | 0.000846s | 0.000842s | 0.000852s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000854s | 0.000861s | 0.000873s | byte equality observed |
| add_pointer_test.test | 10 | 0.000879s | 0.000869s | 0.000891s | byte equality observed |
| add_reference_test.test | 10 | 0.000844s | 0.000840s | 0.000850s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000866s | 0.000858s | 0.000873s | byte equality observed |
| add_volatile_test.test | 10 | 0.000864s | 0.000854s | 0.000854s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000941s | 0.000930s | 0.000939s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000878s | 0.000836s | 0.000849s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000935s | 0.000944s | 0.000947s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000868s | 0.000837s | 0.000852s | byte equality observed |
| alignment_of_test.test | 10 | 0.000843s | 0.000834s | 0.000837s | byte equality observed |
| common_type_2_test.test | 10 | 0.000853s | 0.000831s | 0.000858s | byte equality observed |
| common_type_3_test.test | 10 | 0.000855s | 0.000839s | 0.000832s | byte equality observed |
| common_type_4_test.test | 10 | 0.000847s | 0.000854s | 0.000854s | byte equality observed |
| common_type_5_test.test | 10 | 0.000841s | 0.000831s | 0.000841s | byte equality observed |
| common_type_6_test.test | 10 | 0.000862s | 0.000854s | 0.000867s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000836s | 0.000852s | 0.000839s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000841s | 0.000857s | 0.000862s | byte equality observed |
| common_type_test.test | 10 | 0.000858s | 0.000855s | 0.000843s | byte equality observed |
| conditional_test.test | 10 | 0.000849s | 0.000862s | 0.000839s | byte equality observed |
| conjunction_test.test | 10 | 0.000872s | 0.000836s | 0.000840s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000851s | 0.000845s | 0.000846s | byte equality observed |
| copy_cv_test.test | 10 | 0.000846s | 0.000844s | 0.000836s | byte equality observed |
| copy_reference_test.test | 10 | 0.000854s | 0.000855s | 0.000833s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000853s | 0.000855s | 0.000860s | byte equality observed |
| decay_test.test | 10 | 0.000862s | 0.000856s | 0.000847s | byte equality observed |
| detected_or_test.test | 10 | 0.000847s | 0.000848s | 0.000847s | byte equality observed |
| detected_test.test | 10 | 0.000870s | 0.000859s | 0.000821s | byte equality observed |
| disjunction_test.test | 10 | 0.000855s | 0.000843s | 0.000847s | byte equality observed |
| enable_if_test.test | 10 | 0.000838s | 0.000869s | 0.000841s | byte equality observed |
| extent_test.test | 10 | 0.000848s | 0.000840s | 0.000842s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000845s | 0.000865s | 0.000847s | byte equality observed |
| function_traits_test.test | 10 | 0.000848s | 0.000858s | 0.000853s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000828s | 0.000844s | 0.000845s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000845s | 0.000856s | 0.000834s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000835s | 0.000853s | 0.000837s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000835s | 0.000852s | 0.000836s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000853s | 0.000859s | 0.000820s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000828s | 0.000841s | 0.000862s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000834s | 0.000859s | 0.000840s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000836s | 0.000841s | 0.000837s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000847s | 0.000867s | 0.000845s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000849s | 0.000846s | 0.000854s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000834s | 0.000855s | 0.000841s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000829s | 0.000835s | 0.000839s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000857s | 0.000850s | 0.000857s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000841s | 0.000864s | 0.000865s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000849s | 0.000844s | 0.000872s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000835s | 0.000832s | 0.000865s | byte equality observed |
| has_complement_test.test | 10 | 0.000846s | 0.000844s | 0.000850s | byte equality observed |
| has_dereference_test.test | 10 | 0.000848s | 0.000834s | 0.000838s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000849s | 0.000860s | 0.000864s | byte equality observed |
| has_divides_test.test | 10 | 0.000842s | 0.000849s | 0.000837s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000844s | 0.000849s | 0.000852s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000859s | 0.000857s | 0.000841s | byte equality observed |
| has_greater_test.test | 10 | 0.000835s | 0.000840s | 0.000838s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000840s | 0.000845s | 0.000854s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000840s | 0.000848s | 0.000865s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000857s | 0.000849s | 0.000859s | byte equality observed |
| has_less_test.test | 10 | 0.000854s | 0.000836s | 0.000851s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000835s | 0.000864s | 0.000850s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000855s | 0.000848s | 0.000860s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000837s | 0.000857s | 0.000839s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000850s | 0.000842s | 0.000859s | byte equality observed |
| has_minus_test.test | 10 | 0.000858s | 0.000840s | 0.000840s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000862s | 0.000862s | 0.000858s | byte equality observed |
| has_modulus_test.test | 10 | 0.000843s | 0.000848s | 0.000832s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000862s | 0.000849s | 0.000847s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000848s | 0.000852s | 0.000850s | byte equality observed |
| has_negate_test.test | 10 | 0.000853s | 0.000854s | 0.000858s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000865s | 0.000845s | 0.000851s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000849s | 0.000865s | 0.000844s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000845s | 0.000876s | 0.000846s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000847s | 0.000838s | 0.000845s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000865s | 0.000843s | 0.000838s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000850s | 0.000864s | 0.000833s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000847s | 0.000863s | 0.000841s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000859s | 0.000852s | 0.000846s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000843s | 0.000836s | 0.000857s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000848s | 0.000868s | 0.000866s | byte equality observed |
| has_plus_test.test | 10 | 0.000837s | 0.000861s | 0.000852s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000843s | 0.000866s | 0.000853s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000850s | 0.000858s | 0.000852s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000834s | 0.000859s | 0.000872s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000852s | 0.000867s | 0.000839s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000838s | 0.000854s | 0.000851s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000856s | 0.000849s | 0.000840s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000858s | 0.000852s | 0.000860s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000863s | 0.000845s | 0.000848s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000873s | 0.000866s | 0.000857s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000883s | 0.000843s | 0.000841s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000855s | 0.000841s | 0.000854s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000845s | 0.000852s | 0.000853s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000852s | 0.000850s | 0.000846s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000852s | 0.000840s | 0.000829s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000893s | 0.000909s | 0.000903s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000897s | 0.000877s | 0.000910s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000898s | 0.000906s | 0.000937s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000835s | 0.000832s | 0.000843s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000867s | 0.000850s | 0.000861s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000848s | 0.000841s | 0.000839s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000854s | 0.000859s | 0.000840s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000874s | 0.000844s | 0.000857s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000866s | 0.000853s | 0.000864s | byte equality observed |
| integral_constant_test.test | 10 | 0.000421s | 0.000420s | 0.000863s | byte equality observed |
| is_abstract_test.test | 10 | 0.000861s | 0.000852s | 0.000855s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000864s | 0.000840s | 0.000858s | byte equality observed |
| is_array_test.test | 10 | 0.000866s | 0.000844s | 0.000857s | byte equality observed |
| is_assignable_test.test | 10 | 0.000846s | 0.000847s | 0.000857s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000855s | 0.000863s | 0.000833s | byte equality observed |
| is_base_of_test.test | 10 | 0.000851s | 0.000849s | 0.000848s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000843s | 0.000843s | 0.000853s | byte equality observed |
| is_class_test.test | 10 | 0.000848s | 0.000842s | 0.000843s | byte equality observed |
| is_complete_test.test | 10 | 0.000840s | 0.000852s | 0.000842s | byte equality observed |
| is_complex_test.test | 10 | 0.000860s | 0.000844s | 0.000838s | byte equality observed |
| is_compound_test.test | 10 | 0.000854s | 0.000835s | 0.000836s | byte equality observed |
| is_const_test.test | 10 | 0.000867s | 0.000854s | 0.000854s | byte equality observed |
| is_constructible_test.test | 10 | 0.000848s | 0.000837s | 0.000851s | byte equality observed |
| is_convertible_test.test | 10 | 0.000851s | 0.000857s | 0.000838s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000832s | 0.000865s | 0.000843s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000867s | 0.000844s | 0.000859s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000846s | 0.000850s | 0.000851s | byte equality observed |
| is_destructible_test.test | 10 | 0.000872s | 0.000836s | 0.000862s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000865s | 0.000845s | 0.000854s | byte equality observed |
| is_detected_test.test | 10 | 0.000861s | 0.000888s | 0.000852s | byte equality observed |
| is_empty_test.test | 10 | 0.000850s | 0.000870s | 0.000826s | byte equality observed |
| is_enum_test.test | 10 | 0.000846s | 0.000866s | 0.000877s | byte equality observed |
| is_final_test.test | 10 | 0.000860s | 0.000883s | 0.000841s | byte equality observed |
| is_float_test.test | 10 | 0.000838s | 0.000871s | 0.000840s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000848s | 0.000857s | 0.000867s | byte equality observed |
| is_function_test.test | 10 | 0.000844s | 0.000850s | 0.000841s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000860s | 0.000847s | 0.000836s | byte equality observed |
| is_integral_test.test | 10 | 0.000845s | 0.000843s | 0.000844s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000861s | 0.000857s | 0.000857s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000843s | 0.000863s | 0.000849s | byte equality observed |
| is_member_func_test.test | 10 | 0.000852s | 0.000854s | 0.000844s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000831s | 0.000868s | 0.000832s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000847s | 0.000864s | 0.000866s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000860s | 0.000856s | 0.000865s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000851s | 0.000836s | 0.000896s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000857s | 0.000846s | 0.000863s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000833s | 0.000847s | 0.000867s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000841s | 0.000845s | 0.000871s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000859s | 0.000828s | 0.000881s | byte equality observed |
| is_object_test.test | 10 | 0.000852s | 0.000859s | 0.000882s | byte equality observed |
| is_pod_test.test | 10 | 0.000853s | 0.000858s | 0.000838s | byte equality observed |
| is_pointer_test.test | 10 | 0.000837s | 0.000836s | 0.000863s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000842s | 0.000857s | 0.000853s | byte equality observed |
| is_reference_test.test | 10 | 0.000859s | 0.000854s | 0.000867s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000843s | 0.000865s | 0.000840s | byte equality observed |
| is_same_test.test | 10 | 0.000874s | 0.000889s | 0.000850s | byte equality observed |
| is_scalar_test.test | 10 | 0.000837s | 0.000863s | 0.000839s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000856s | 0.000854s | 0.000848s | byte equality observed |
| is_signed_test.test | 10 | 0.000845s | 0.000853s | 0.000845s | byte equality observed |
| is_stateless_test.test | 10 | 0.000861s | 0.000835s | 0.000855s | byte equality observed |
| is_swappable_test.test | 10 | 0.000845s | 0.000855s | 0.000843s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000885s | 0.000885s | 0.000888s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000839s | 0.000840s | 0.000843s | byte equality observed |
| is_union_test.test | 10 | 0.000859s | 0.000854s | 0.000833s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000838s | 0.000827s | 0.000841s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000857s | 0.000881s | 0.000843s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000840s | 0.000837s | 0.000871s | byte equality observed |
| is_void_test.test | 10 | 0.000864s | 0.000866s | 0.000844s | byte equality observed |
| is_volatile_test.test | 10 | 0.000855s | 0.000860s | 0.000873s | byte equality observed |
| make_signed_test.test | 10 | 0.000857s | 0.000850s | 0.000832s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000851s | 0.000836s | 0.000856s | byte equality observed |
| make_void_test.test | 10 | 0.000858s | 0.000863s | 0.000867s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000409s | 0.000413s | 0.000870s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000414s | 0.000416s | 0.000839s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000424s | 0.000419s | 0.000848s | byte equality observed |
| negation_test.test | 10 | 0.000870s | 0.000855s | 0.000859s | byte equality observed |
| promote_basic_test.test | 10 | 0.000418s | 0.000420s | 0.000865s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000417s | 0.000427s | 0.000847s | byte equality observed |
| promote_enum_test.test | 10 | 0.000419s | 0.000421s | 0.000841s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000414s | 0.000411s | 0.000851s | byte equality observed |
| rank_test.test | 10 | 0.000854s | 0.000860s | 0.000858s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000850s | 0.000855s | 0.000852s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000876s | 0.000869s | 0.000842s | byte equality observed |
| remove_const_test.test | 10 | 0.000846s | 0.000826s | 0.000862s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000855s | 0.000858s | 0.000830s | byte equality observed |
| remove_cv_test.test | 10 | 0.000867s | 0.000829s | 0.000846s | byte equality observed |
| remove_extent_test.test | 10 | 0.000832s | 0.000850s | 0.000830s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000867s | 0.000850s | 0.000847s | byte equality observed |
| remove_reference_test.test | 10 | 0.000836s | 0.000845s | 0.000842s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000837s | 0.000837s | 0.000853s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000858s | 0.000835s | 0.000834s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000828s | 0.000852s | 0.000847s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000843s | 0.000854s | 0.000844s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000850s | 0.000845s | 0.000840s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000845s | 0.000854s | 0.000849s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000846s | 0.000841s | 0.000881s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000842s | 0.000837s | 0.000843s | byte equality observed |
| type_identity_test.test | 10 | 0.000863s | 0.000864s | 0.000856s | byte equality observed |
| type_traits_test.test | 10 | 0.000410s | 0.000412s | 0.000877s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000947s | 0.000951s | 0.000961s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
