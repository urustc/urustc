# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.094572 | 0.241189 | 0.339196 | 0.001528 | 0.001575 | 0.001260 |
| type_traits_test.test | RUN | 0.128751 | 0.257299 | 0.330998 | 0.000534 | 0.000538 | 0.001217 |
| type_identity_test.test | RUN | 0.246125 | 0.824165 | 1.693994 | 0.001630 | 0.001625 | 0.001609 |
| tricky_rvalue_test.test | RUN | 0.086212 | 0.194405 | 0.261052 | 0.001418 | 0.001562 | 0.001545 |
| tricky_partial_spec_test.test | RUN | 0.105365 | 0.278891 | 0.424219 | 0.001360 | 0.001617 | 0.001338 |
| tricky_is_enum_test.test | RUN | 0.082101 | 0.185867 | 0.234288 | 0.001474 | 0.001509 | 0.001470 |
| tricky_incomplete_type_test.test | RUN | 0.139199 | 0.288512 | 0.364343 | 0.001366 | 0.001394 | 0.001446 |
| tricky_function_type_test.test | RUN | 0.112621 | 0.291921 | 0.456327 | 0.001360 | 0.001459 | 0.001424 |
| tricky_add_pointer_test.test | RUN | 0.166868 | 0.492476 | 0.979614 | 0.001434 | 0.001632 | 0.001597 |
| tricky_abstract_type_test.test | RUN | 0.088104 | 0.193007 | 0.260528 | 0.001477 | 0.001384 | 0.001704 |
| remove_volatile_test.test | RUN | 0.230996 | 0.725415 | 1.535698 | 0.001495 | 0.001616 | 0.001129 |
| remove_reference_test.test | RUN | 0.234989 | 0.765718 | 1.583629 | 0.001536 | 0.001517 | 0.001542 |
| remove_pointer_test.test | RUN | 0.230302 | 0.796054 | 1.675493 | 0.001700 | 0.001332 | 0.001608 |
| remove_extent_test.test | RUN | 0.231173 | 0.764188 | 1.599245 | 0.001618 | 0.001650 | 0.001741 |
| remove_cv_test.test | RUN | 0.229560 | 0.768631 | 1.608494 | 0.001505 | 0.001556 | 0.001608 |
| remove_cv_ref_test.test | RUN | 0.504514 | 1.834828 | 3.973997 | 0.001671 | 0.001328 | 0.001429 |
| remove_const_test.test | RUN | 0.221914 | 0.720346 | 1.516439 | 0.003426 | 0.001695 | 0.001694 |
| remove_bounds_test.test | RUN | 0.234633 | 0.767248 | 1.621012 | 0.001538 | 0.001541 | 0.001772 |
| remove_all_extents_test.test | RUN | 0.277525 | 0.767254 | 1.613184 | 0.001435 | 0.001448 | 0.001441 |
| rank_test.test | RUN | 0.089567 | 0.198915 | 0.278252 | 0.001410 | 0.001714 | 0.001653 |
| promote_mpl_test.test | RUN | 0.068321 | 0.175484 | 0.194992 | 0.000557 | 0.000561 | 0.001647 |
| promote_enum_test.test | RUN | 0.017877 | 0.046896 | 0.052975 | 0.000527 | 0.000699 | 0.001768 |
| promote_enum_msvc_bug_test.test | RUN | 0.016485 | 0.040912 | 0.047434 | 0.000631 | 0.000629 | 0.001582 |
| promote_basic_test.test | RUN | 0.020515 | 0.054105 | 0.056470 | 0.000541 | 0.000514 | 0.001729 |
| negation_test.test | RUN | 0.083330 | 0.183564 | 0.290319 | 0.001286 | 0.001604 | 0.001247 |
| mpl_interop_test3.test | RUN | 0.063853 | 0.172015 | 0.211100 | 0.000531 | 0.000578 | 0.001305 |
| mpl_interop_test2.test | RUN | 0.025760 | 0.051314 | 0.055116 | 0.000534 | 0.000609 | 0.001576 |
| mpl_interop_test1.test | RUN | 0.014622 | 0.038378 | 0.041648 | 0.000589 | 0.000692 | 0.001632 |
| make_void_test.test | RUN | 0.088015 | 0.197194 | 0.296676 | 0.001448 | 0.001455 | 0.001568 |
| make_unsigned_test.test | RUN | 0.102691 | 0.254228 | 0.391639 | 0.001400 | 0.001567 | 0.001508 |
| make_signed_test.test | RUN | 0.103292 | 0.253998 | 0.393223 | 0.001263 | 0.001639 | 0.001588 |
| is_volatile_test.test | RUN | 0.091370 | 0.231841 | 0.326662 | 0.001321 | 0.001492 | 0.001718 |
| is_void_test.test | RUN | 0.086920 | 0.208844 | 0.303411 | 0.001480 | 0.001496 | 0.001426 |
| is_virtual_base_of_test.test | RUN | 0.099556 | 0.260344 | 0.390714 | 0.001345 | 0.001491 | 0.001436 |
| is_unsigned_test.test | RUN | 0.089196 | 0.216156 | 0.289036 | 0.001282 | 0.001408 | 0.001560 |
| is_unscoped_enum_test.test | RUN | 0.090114 | 0.192829 | 0.251756 | 0.001292 | 0.001338 | 0.001176 |
| is_union_test.test | RUN | 0.094930 | 0.242128 | 0.348586 | 0.001366 | 0.001620 | 0.001498 |
| is_unbounded_array_test.test | RUN | 0.086686 | 0.207190 | 0.277784 | 0.001396 | 0.001438 | 0.001655 |
| is_trivially_copyable_test.test | RUN | 0.140318 | 0.410703 | 0.706028 | 0.001536 | 0.001490 | 0.001392 |
| is_swappable_test.test | RUN | 0.114085 | 0.315579 | 0.515171 | 0.001422 | 0.001664 | 0.001431 |
| is_stateless_test.test | RUN | 0.127363 | 0.358362 | 0.614781 | 0.001269 | 0.001471 | 0.001514 |
| is_signed_test.test | RUN | 0.089306 | 0.211421 | 0.301535 | 0.001486 | 0.001602 | 0.001253 |
| is_scoped_enum_test.test | RUN | 0.106143 | 0.194636 | 0.266516 | 0.001422 | 0.001546 | 0.001563 |
| is_scalar_test.test | RUN | 0.142845 | 0.326565 | 0.545439 | 0.001394 | 0.001543 | 0.001728 |
| is_same_test.test | RUN | 0.089179 | 0.205310 | 0.293243 | 0.001339 | 0.001459 | 0.001656 |
| is_rvalue_reference_test.test | RUN | 0.091997 | 0.225329 | 0.337253 | 0.001430 | 0.001403 | 0.001830 |
| is_reference_test.test | RUN | 0.091888 | 0.228706 | 0.370495 | 0.001293 | 0.001467 | 0.001661 |
| is_polymorphic_test.test | RUN | 0.096926 | 0.242325 | 0.377972 | 0.001353 | 0.001543 | 0.001509 |
| is_pointer_test.test | RUN | 0.092589 | 0.236479 | 0.360550 | 0.001598 | 0.001535 | 0.001764 |
| is_pod_test.test | RUN | 0.120634 | 0.374889 | 0.608617 | 0.001332 | 0.001551 | 0.001632 |
| is_object_test.test | RUN | 0.086560 | 0.204443 | 0.293340 | 0.001391 | 0.001556 | 0.001425 |
| is_nothrow_swappable_test.test | RUN | 0.126577 | 0.346583 | 0.596201 | 0.001484 | 0.001445 | 0.001628 |
| is_nothrow_move_constructible_test.test | RUN | 0.118359 | 0.360863 | 0.607986 | 0.001482 | 0.001351 | 0.001549 |
| is_nothrow_move_assignable_test.test | RUN | 0.119899 | 0.366158 | 0.626647 | 0.001324 | 0.001472 | 0.001424 |
| is_noncopyable_test.test | RUN | 0.086349 | 0.207509 | 0.290654 | 0.001327 | 0.001649 | 0.001677 |
| is_member_pointer_test.test | RUN | 0.090033 | 0.207124 | 0.316818 | 0.001436 | 0.001607 | 0.001479 |
| is_member_obj_test.test | RUN | 0.088873 | 0.206205 | 0.321565 | 0.001476 | 0.001439 | 0.001849 |
| is_member_func_test.test | RUN | 0.088755 | 0.217377 | 0.333259 | 0.001344 | 0.001632 | 0.001324 |
| is_lvalue_reference_test.test | RUN | 0.093016 | 0.230005 | 0.352540 | 0.001338 | 0.001557 | 0.001464 |
| is_list_constructible_test.test | RUN | 0.107027 | 0.267075 | 0.375835 | 0.001472 | 0.001630 | 0.001738 |
| is_integral_test.test | RUN | 0.108694 | 0.359340 | 0.518169 | 0.002236 | 0.001452 | 0.001550 |
| is_fundamental_test.test | RUN | 0.109127 | 0.378396 | 0.532048 | 0.001765 | 0.001389 | 0.001048 |
| is_function_test.test | RUN | 0.088861 | 0.268080 | 0.313076 | 0.001234 | 0.001449 | 0.001663 |
| is_floating_point_test.test | RUN | 0.093830 | 0.234083 | 0.360245 | 0.001556 | 0.001324 | 0.001726 |
| is_float_test.test | RUN | 0.090356 | 0.229391 | 0.356907 | 0.002165 | 0.001407 | 0.001683 |
| is_final_test.test | RUN | 0.091828 | 0.238646 | 0.358516 | 0.001673 | 0.001429 | 0.001428 |
| is_enum_test.test | RUN | 0.086765 | 0.204047 | 0.268885 | 0.002099 | 0.001396 | 0.001238 |
| is_empty_test.test | RUN | 0.095894 | 0.218297 | 0.311773 | 0.001318 | 0.001578 | 0.001680 |
| is_detected_test.test | RUN | 0.083379 | 0.187252 | 0.270514 | 0.001520 | 0.001522 | 0.001549 |
| is_detected_exact_test.test | RUN | 0.083649 | 0.187337 | 0.265485 | 0.001328 | 0.001468 | 0.001434 |
| is_destructible_test.test | RUN | 0.116307 | 0.355902 | 0.611974 | 0.001364 | 0.001541 | 0.001725 |
| is_default_constr_test.test | RUN | 0.124644 | 0.357703 | 0.604307 | 0.001504 | 0.001612 | 0.001676 |
| is_copy_constructible_test.test | RUN | 0.125978 | 0.389529 | 0.683628 | 0.001425 | 0.001407 | 0.001592 |
| is_copy_assignable_test.test | RUN | 0.121661 | 0.372377 | 0.678508 | 0.001046 | 0.001479 | 0.001585 |
| is_convertible_test.test | RUN | 0.121878 | 0.338407 | 0.554446 | 0.001275 | 0.001460 | 0.001631 |
| is_constructible_test.test | RUN | 0.104440 | 0.249472 | 0.405197 | 0.001465 | 0.001440 | 0.001845 |
| is_const_test.test | RUN | 0.089375 | 0.214472 | 0.337985 | 0.001211 | 0.001387 | 0.001679 |
| is_compound_test.test | RUN | 0.084234 | 0.195752 | 0.283915 | 0.001462 | 0.001328 | 0.002336 |
| is_complex_test.test | RUN | 0.111222 | 0.251889 | 0.366275 | 0.001370 | 0.001510 | 0.001699 |
| is_complete_test.test | RUN | 0.100148 | 0.253377 | 0.414404 | 0.001398 | 0.001450 | 0.001590 |
| is_class_test.test | RUN | 0.088230 | 0.226750 | 0.326989 | 0.001233 | 0.001518 | 0.001649 |
| is_bounded_array_test.test | RUN | 0.084719 | 0.213247 | 0.300146 | 0.001370 | 0.001350 | 0.001480 |
| is_base_of_test.test | RUN | 0.093857 | 0.219783 | 0.334990 | 0.001460 | 0.001531 | 0.001688 |
| is_base_and_derived_test.test | RUN | 0.096088 | 0.214292 | 0.341914 | 0.001409 | 0.001602 | 0.001672 |
| is_assignable_test.test | RUN | 0.109272 | 0.299502 | 0.480447 | 0.001416 | 0.001367 | 0.001778 |
| is_array_test.test | RUN | 0.088965 | 0.216278 | 0.331625 | 0.001486 | 0.001475 | 0.001762 |
| is_arithmetic_test.test | RUN | 0.112530 | 0.315001 | 0.487436 | 0.001411 | 0.001641 | 0.001711 |
| is_abstract_test.test | RUN | 0.195577 | 0.868990 | 1.697835 | 0.001393 | 0.001557 | 0.001488 |
| integral_constant_test.test | RUN | 0.014580 | 0.038257 | 0.045147 | 0.000624 | 0.000726 | 0.001528 |
| has_virtual_destructor_test.test | RUN | 0.096602 | 0.234558 | 0.388440 | 0.001534 | 0.001638 | 0.001842 |
| has_unary_plus_test.test | RUN | 0.180840 | 0.915751 | 1.367415 | 0.001459 | 0.001466 | 0.001712 |
| has_unary_minus_test.test | RUN | 0.179518 | 0.894567 | 1.336989 | 0.001384 | 0.001377 | 0.001826 |
| has_trivial_move_constructor_test.test | RUN | 0.126371 | 0.370682 | 0.711177 | 0.001589 | 0.001386 | 0.001754 |
| has_trivial_move_assign_test.test | RUN | 0.124308 | 0.348912 | 0.661791 | 0.001424 | 0.001601 | 0.001801 |
| has_trivial_destructor_test.test | RUN | 0.123531 | 0.355163 | 0.657574 | 0.001559 | 0.001628 | 0.001616 |
| has_trivial_copy_test.test | RUN | 0.127951 | 0.386183 | 0.659538 | 0.001560 | 0.001580 | 0.001775 |
| has_trivial_constr_test.test | RUN | 0.129573 | 0.406397 | 0.647975 | 0.001470 | 0.001443 | 0.001433 |
| has_trivial_assign_test.test | RUN | 0.128833 | 0.386390 | 0.673791 | 0.001532 | 0.001988 | 0.001976 |
| has_right_shift_test.test | RUN | 0.190633 | 0.768038 | 1.392062 | 0.001508 | 0.001582 | 0.001524 |
| has_right_shift_assign_test.test | RUN | 0.182740 | 0.721536 | 1.321671 | 0.001376 | 0.001502 | 0.002118 |
| has_prefix_classes3_test.test | RUN | 0.133460 | 0.440981 | 0.710627 | 0.001392 | 0.001417 | 0.001880 |
| has_prefix_classes2_test.test | RUN | 0.137942 | 0.404339 | 0.662879 | 0.001362 | 0.001425 | 0.002500 |
| has_prefix_classes1_test.test | RUN | 0.132329 | 0.408581 | 0.726903 | 0.001544 | 0.001350 | 0.001920 |
| has_prefix_classes0_test.test | RUN | 0.133194 | 0.398058 | 0.771149 | 0.001418 | 0.001422 | 0.001824 |
| has_pre_increment_test.test | RUN | 0.177818 | 0.988341 | 1.337156 | 0.001590 | 0.001626 | 0.001516 |
| has_pre_decrement_test.test | RUN | 0.179744 | 0.943620 | 1.305313 | 0.001439 | 0.001550 | 0.001461 |
| has_postfix_classes3_test.test | RUN | 0.141686 | 0.396331 | 0.746158 | 0.001632 | 0.001427 | 0.001748 |
| has_postfix_classes2_test.test | RUN | 0.134168 | 0.387460 | 0.643152 | 0.001269 | 0.001528 | 0.001734 |
| has_postfix_classes1_test.test | RUN | 0.136007 | 0.396654 | 0.707671 | 0.001558 | 0.001584 | 0.001783 |
| has_postfix_classes0_test.test | RUN | 0.135086 | 0.399200 | 0.720490 | 0.001429 | 0.001571 | 0.001744 |
| has_post_increment_test.test | RUN | 0.226349 | 0.942355 | 1.247834 | 0.001584 | 0.001613 | 0.001766 |
| has_post_decrement_test.test | RUN | 0.228879 | 0.948744 | 1.346867 | 0.001323 | 0.001347 | 0.001674 |
| has_plus_test.test | RUN | 0.203475 | 0.676213 | 1.228505 | 0.001552 | 0.001442 | 0.001444 |
| has_plus_assign_test.test | RUN | 0.193018 | 0.684240 | 1.331708 | 0.001378 | 0.001540 | 0.001632 |
| has_operator_new_test.test | RUN | 0.123164 | 0.354377 | 0.621503 | 0.001604 | 0.001529 | 0.001301 |
| has_nothrow_destructor_test.test | RUN | 0.126784 | 0.386627 | 0.603385 | 0.001421 | 0.001458 | 0.001630 |
| has_nothrow_copy_test.test | RUN | 0.123395 | 0.365311 | 0.637342 | 0.001589 | 0.001462 | 0.001581 |
| has_nothrow_constr_test.test | RUN | 0.122778 | 0.364650 | 0.626926 | 0.001429 | 0.001638 | 0.001554 |
| has_nothrow_assign_test.test | RUN | 0.121522 | 0.361737 | 0.622838 | 0.001583 | 0.001687 | 0.001692 |
| has_not_equal_to_test.test | RUN | 0.183791 | 0.934224 | 1.275284 | 0.001505 | 0.001466 | 0.001671 |
| has_negate_test.test | RUN | 0.173310 | 0.692787 | 1.233075 | 0.001464 | 0.001349 | 0.001343 |
| has_multiplies_test.test | RUN | 0.180149 | 0.715248 | 1.246991 | 0.001377 | 0.001684 | 0.001438 |
| has_multiplies_assign_test.test | RUN | 0.181413 | 0.670041 | 1.236611 | 0.001591 | 0.001647 | 0.001746 |
| has_modulus_test.test | RUN | 0.180301 | 0.695782 | 1.222473 | 0.001407 | 0.001404 | 0.001520 |
| has_modulus_assign_test.test | RUN | 0.182648 | 0.684283 | 1.255236 | 0.001544 | 0.001706 | 0.001287 |
| has_minus_test.test | RUN | 0.186563 | 0.682280 | 1.259141 | 0.001464 | 0.001707 | 0.001569 |
| has_minus_assign_test.test | RUN | 0.186454 | 0.683225 | 1.242452 | 0.001714 | 0.001612 | 0.001674 |
| has_logical_or_test.test | RUN | 0.184069 | 0.694372 | 1.283680 | 0.001593 | 0.001680 | 0.001585 |
| has_logical_not_test.test | RUN | 0.178560 | 0.670104 | 1.215682 | 0.001469 | 0.001695 | 0.001735 |
| has_logical_and_test.test | RUN | 0.183952 | 0.672055 | 1.289612 | 0.001290 | 0.001513 | 0.001623 |
| has_less_test.test | RUN | 0.186785 | 0.899141 | 1.262687 | 0.001864 | 0.001670 | 0.001677 |
| has_less_equal_test.test | RUN | 0.183876 | 0.929339 | 1.247272 | 0.001579 | 0.001558 | 0.001737 |
| has_left_shift_test.test | RUN | 0.205324 | 0.859338 | 1.611250 | 0.001450 | 0.001344 | 0.001585 |
| has_left_shift_assign_test.test | RUN | 0.183316 | 0.662907 | 1.237568 | 0.001436 | 0.001456 | 0.001744 |
| has_greater_test.test | RUN | 0.177469 | 0.907682 | 1.318298 | 0.001637 | 0.001685 | 0.001706 |
| has_greater_equal_test.test | RUN | 0.180137 | 0.886879 | 1.222196 | 0.001424 | 0.001658 | 0.002290 |
| has_equal_to_test.test | RUN | 0.182891 | 0.885279 | 1.292467 | 0.001465 | 0.001361 | 0.001431 |
| has_divides_test.test | RUN | 0.179441 | 0.682379 | 1.257346 | 0.001383 | 0.001443 | 0.001516 |
| has_divides_assign_test.test | RUN | 0.184317 | 0.671044 | 1.228599 | 0.001624 | 0.001633 | 0.001460 |
| has_dereference_test.test | RUN | 0.179677 | 0.646880 | 1.129471 | 0.001477 | 0.001744 | 0.001455 |
| has_complement_test.test | RUN | 0.178552 | 0.920611 | 1.217900 | 0.001471 | 0.001646 | 0.001666 |
| has_bit_xor_test.test | RUN | 0.179578 | 0.694287 | 1.247359 | 0.001409 | 0.001566 | 0.001264 |
| has_bit_xor_assign_test.test | RUN | 0.182676 | 0.681156 | 1.159758 | 0.001660 | 0.001596 | 0.001532 |
| has_bit_or_test.test | RUN | 0.181949 | 0.655446 | 1.220779 | 0.001474 | 0.001642 | 0.001627 |
| has_bit_or_assign_test.test | RUN | 0.181106 | 0.692474 | 1.300417 | 0.001429 | 0.001612 | 0.001570 |
| has_bit_and_test.test | RUN | 0.180169 | 0.669337 | 1.264158 | 0.001288 | 0.001660 | 0.001389 |
| has_bit_and_assign_test.test | RUN | 0.193308 | 0.686014 | 1.245839 | 0.001629 | 0.001636 | 0.001652 |
| has_binary_classes9_test.test | RUN | 0.203148 | 0.771634 | 1.408935 | 0.001552 | 0.001706 | 0.001547 |
| has_binary_classes8_test.test | RUN | 0.198712 | 0.813991 | 1.374801 | 0.001454 | 0.001710 | 0.001534 |
| has_binary_classes7_test.test | RUN | 0.196070 | 0.798511 | 1.443528 | 0.001138 | 0.001525 | 0.001451 |
| has_binary_classes6_test.test | RUN | 0.195402 | 0.772741 | 1.446228 | 0.001428 | 0.001642 | 0.001378 |
| has_binary_classes5_test.test | RUN | 0.194908 | 0.782737 | 1.413596 | 0.001665 | 0.001676 | 0.001778 |
| has_binary_classes4_test.test | RUN | 0.195596 | 0.780175 | 1.380631 | 0.001325 | 0.001560 | 0.001481 |
| has_binary_classes3_test.test | RUN | 0.193539 | 0.804179 | 1.410481 | 0.001343 | 0.001639 | 0.001728 |
| has_binary_classes2_test.test | RUN | 0.202813 | 0.832928 | 1.427743 | 0.001524 | 0.001669 | 0.001490 |
| has_binary_classes1_test.test | RUN | 0.196202 | 0.799428 | 1.309709 | 0.001490 | 0.001610 | 0.001438 |
| has_binary_classes0_test.test | RUN | 0.194654 | 0.811046 | 1.380678 | 0.001438 | 0.001653 | 0.001629 |
| function_traits_test.test | RUN | 0.090920 | 0.216760 | 0.301768 | 0.001491 | 0.001666 | 0.001561 |
| floating_point_promotion_test.test | RUN | 0.089148 | 0.213239 | 0.306516 | 0.001423 | 0.001488 | 0.001365 |
| extent_test.test | RUN | 0.092324 | 0.220478 | 0.320834 | 0.001494 | 0.001451 | 0.001433 |
| enable_if_test.test | RUN | 0.082917 | 0.187243 | 0.254923 | 0.001442 | 0.001648 | 0.001541 |
| disjunction_test.test | RUN | 0.086540 | 0.191262 | 0.272816 | 0.001344 | 0.001499 | 0.001443 |
| detected_test.test | RUN | 0.084750 | 0.187294 | 0.258551 | 0.001546 | 0.001574 | 0.001789 |
| detected_or_test.test | RUN | 0.087043 | 0.194276 | 0.255063 | 0.001954 | 0.001352 | 0.001372 |
| decay_test.test | RUN | 0.224433 | 0.706361 | 1.458476 | 0.001450 | 0.001630 | 0.001761 |
| cxx14_aliases_test.test | RUN | 0.136322 | 0.289669 | 0.452679 | 0.001643 | 0.001562 | 0.001475 |
| copy_reference_test.test | RUN | 0.090715 | 0.193601 | 0.275308 | 0.001365 | 0.001461 | 0.001495 |
| copy_cv_test.test | RUN | 0.090727 | 0.202884 | 0.300601 | 0.001471 | 0.001349 | 0.001268 |
| copy_cv_ref_test.test | RUN | 0.124542 | 0.329615 | 0.574238 | 0.001352 | 0.001337 | 0.001564 |
| conjunction_test.test | RUN | 0.085586 | 0.195716 | 0.260626 | 0.001378 | 0.001509 | 0.001694 |
| conditional_test.test | RUN | 0.085303 | 0.196494 | 0.258096 | 0.001222 | 0.001415 | 0.001622 |
| common_type_test.test | RUN | 0.117995 | 0.287241 | 0.481445 | 0.001624 | 0.001379 | 0.001594 |
| common_type_sfinae_test.test | RUN | 0.084563 | 0.187537 | 0.237812 | 0.001442 | 0.001546 | 0.001581 |
| common_type_sfinae2_test.test | RUN | 0.086371 | 0.194698 | 0.268897 | 0.001416 | 0.001342 | 0.001285 |
| common_type_6_test.test | RUN | 0.089375 | 0.200214 | 0.253141 | 0.001293 | 0.001294 | 0.001253 |
| common_type_5_test.test | RUN | 0.091425 | 0.193210 | 0.275082 | 0.001699 | 0.001367 | 0.001744 |
| common_type_4_test.test | RUN | 0.093636 | 0.209334 | 0.305013 | 0.001600 | 0.001327 | 0.001322 |
| common_type_3_test.test | RUN | 0.084796 | 0.181652 | 0.242467 | 0.001603 | 0.001386 | 0.001612 |
| common_type_2_test.test | RUN | 0.110670 | 0.278210 | 0.479961 | 0.001308 | 0.001552 | 0.001429 |
| alignment_of_test.test | RUN | 0.095282 | 0.229923 | 0.306797 | 0.001626 | 0.001454 | 0.001707 |
| alignment_of_a2_test.test | RUN | 0.093462 | 0.228521 | 0.335810 | 0.001605 | 0.001343 | 0.001429 |
| aligned_storage_test.test | RUN | 0.093475 | 0.230656 | 0.317071 | 0.001454 | 0.001376 | 0.001988 |
| aligned_storage_empy_test.test | RUN | 0.104230 | 0.254950 | 0.406658 | 0.001325 | 0.001526 | 0.001668 |
| aligned_storage_a2_test.test | RUN | 0.093631 | 0.225943 | 0.322005 | 0.001735 | 0.001806 | 0.001462 |
| add_volatile_test.test | RUN | 0.204150 | 0.626730 | 1.352222 | 0.001478 | 0.001478 | 0.001569 |
| add_rvalue_reference_test.test | RUN | 0.228781 | 0.714511 | 1.532440 | 0.001378 | 0.001424 | 0.001658 |
| add_reference_test.test | RUN | 0.219057 | 0.699531 | 1.523210 | 0.001443 | 0.001396 | 0.001612 |
| add_pointer_test.test | RUN | 0.145158 | 0.395560 | 0.800939 | 0.001411 | 0.001430 | 0.001586 |
| add_lvalue_reference_test.test | RUN | 0.220674 | 0.700649 | 1.467990 | 0.001404 | 0.001558 | 0.001379 |
| add_cv_test.test | RUN | 0.209849 | 0.654710 | 1.397809 | 0.001405 | 0.001650 | 0.001673 |
| add_const_test.test | RUN | 0.210443 | 0.640863 | 1.389892 | 0.001322 | 0.001430 | 0.001370 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.080188 | 0.175507 | 0.237056 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.084692 | 0.177859 | 0.250217 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.078884 | 0.174776 | 0.216838 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.078843 | 0.174243 | 0.236824 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.080537 | 0.174954 | 0.231225 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.080392 | 0.176485 | 0.229321 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.081191 | 0.179801 | 0.241393 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.079393 | 0.174931 | 0.240165 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.080086 | 0.174950 | 0.239946 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.080938 | 0.178152 | 0.238228 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.076707 | 0.175219 | 0.235910 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.081423 | 0.169633 | 0.237152 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.081447 | 0.174623 | 0.227144 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.080550 | 0.176584 | 0.234076 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.078159 | 0.177379 | 0.230068 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.079802 | 0.173011 | 0.232046 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.079377 | 0.173702 | 0.233023 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.081259 | 0.176987 | 0.237704 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.080498 | 0.179188 | 0.235080 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.079491 | 0.174450 | 0.240152 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.080060 | 0.178778 | 0.230705 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.079479 | 0.173735 | 0.245575 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.123337 | 0.362095 | 0.632006 | 0.001434 | 0.001554 | 0.001348 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.119836 | 0.367165 | 0.621338 | 0.001352 | 0.001321 | 0.001281 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.123538 | 0.372692 | 0.621596 | 0.001145 | 0.001065 | 0.001256 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.122764 | 0.357283 | 0.598119 | 0.001151 | 0.001190 | 0.001324 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.079148 | 0.257831 | 0.362872 | 0.001162 | 0.001106 | 0.001270 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989×† | 0.960×, 1.018× | 0.990× |
| clang | 1.023× | 1.041×, 1.004× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000881s | 0.000904s | 0.000851s | byte equality observed |
| add_cv_test.test | 10 | 0.000886s | 0.000911s | 0.000868s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000881s | 0.000904s | 0.000877s | byte equality observed |
| add_pointer_test.test | 10 | 0.000895s | 0.000927s | 0.000861s | byte equality observed |
| add_reference_test.test | 10 | 0.000889s | 0.000920s | 0.000847s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000896s | 0.000926s | 0.000876s | byte equality observed |
| add_volatile_test.test | 10 | 0.000877s | 0.000895s | 0.000844s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000971s | 0.001006s | 0.000961s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000873s | 0.000916s | 0.000846s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000986s | 0.000987s | 0.000941s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000884s | 0.000917s | 0.000869s | byte equality observed |
| alignment_of_test.test | 10 | 0.000874s | 0.000934s | 0.000867s | byte equality observed |
| common_type_2_test.test | 10 | 0.000875s | 0.000894s | 0.000852s | byte equality observed |
| common_type_3_test.test | 10 | 0.000864s | 0.000926s | 0.000841s | byte equality observed |
| common_type_4_test.test | 10 | 0.000891s | 0.000918s | 0.000850s | byte equality observed |
| common_type_5_test.test | 10 | 0.000870s | 0.000926s | 0.000832s | byte equality observed |
| common_type_6_test.test | 10 | 0.000895s | 0.000918s | 0.000856s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000869s | 0.000926s | 0.000854s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000884s | 0.000892s | 0.000849s | byte equality observed |
| common_type_test.test | 10 | 0.000868s | 0.000916s | 0.000843s | byte equality observed |
| conditional_test.test | 10 | 0.000890s | 0.000915s | 0.000849s | byte equality observed |
| conjunction_test.test | 10 | 0.000863s | 0.000912s | 0.000845s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000891s | 0.000940s | 0.000859s | byte equality observed |
| copy_cv_test.test | 10 | 0.000861s | 0.000922s | 0.000855s | byte equality observed |
| copy_reference_test.test | 10 | 0.000875s | 0.000917s | 0.000854s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000873s | 0.000889s | 0.000839s | byte equality observed |
| decay_test.test | 10 | 0.000882s | 0.000927s | 0.000875s | byte equality observed |
| detected_or_test.test | 10 | 0.000880s | 0.000931s | 0.000856s | byte equality observed |
| detected_test.test | 10 | 0.000884s | 0.000952s | 0.000850s | byte equality observed |
| disjunction_test.test | 10 | 0.000879s | 0.000924s | 0.000860s | byte equality observed |
| enable_if_test.test | 10 | 0.000883s | 0.000953s | 0.000858s | byte equality observed |
| extent_test.test | 10 | 0.000871s | 0.000937s | 0.000858s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000880s | 0.000937s | 0.000853s | byte equality observed |
| function_traits_test.test | 10 | 0.000879s | 0.000934s | 0.000842s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000887s | 0.000936s | 0.000866s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000862s | 0.000953s | 0.000862s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000871s | 0.000958s | 0.000854s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000869s | 0.000979s | 0.000864s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000888s | 0.000912s | 0.000847s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000879s | 0.000935s | 0.000856s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000883s | 0.000944s | 0.000877s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000890s | 0.000933s | 0.000845s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000888s | 0.000922s | 0.000868s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000878s | 0.000904s | 0.000851s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000905s | 0.000888s | 0.000849s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000884s | 0.000908s | 0.000850s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000904s | 0.000933s | 0.000862s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000892s | 0.000915s | 0.000875s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000896s | 0.000907s | 0.000859s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000914s | 0.000908s | 0.000856s | byte equality observed |
| has_complement_test.test | 10 | 0.000897s | 0.000915s | 0.000870s | byte equality observed |
| has_dereference_test.test | 10 | 0.000877s | 0.000907s | 0.000832s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000890s | 0.000931s | 0.000870s | byte equality observed |
| has_divides_test.test | 10 | 0.000881s | 0.000897s | 0.000846s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000886s | 0.000910s | 0.000861s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000859s | 0.000888s | 0.000848s | byte equality observed |
| has_greater_test.test | 10 | 0.000897s | 0.000911s | 0.000842s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000882s | 0.000875s | 0.000863s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000882s | 0.000894s | 0.000840s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000867s | 0.000907s | 0.000860s | byte equality observed |
| has_less_test.test | 10 | 0.000879s | 0.000889s | 0.000842s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000880s | 0.000916s | 0.000847s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000861s | 0.000907s | 0.000859s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000879s | 0.000897s | 0.000849s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000878s | 0.000922s | 0.000839s | byte equality observed |
| has_minus_test.test | 10 | 0.000866s | 0.000924s | 0.000830s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000879s | 0.000903s | 0.000837s | byte equality observed |
| has_modulus_test.test | 10 | 0.000862s | 0.000899s | 0.000835s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000873s | 0.000919s | 0.000850s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000867s | 0.000917s | 0.000853s | byte equality observed |
| has_negate_test.test | 10 | 0.000882s | 0.000916s | 0.000851s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000883s | 0.000916s | 0.000838s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000860s | 0.000914s | 0.000857s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000876s | 0.000942s | 0.000843s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000873s | 0.000907s | 0.000847s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000868s | 0.000943s | 0.000843s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000894s | 0.000916s | 0.000848s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000883s | 0.000922s | 0.000845s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000888s | 0.000943s | 0.000847s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000882s | 0.000896s | 0.000862s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000885s | 0.000925s | 0.000865s | byte equality observed |
| has_plus_test.test | 10 | 0.000869s | 0.000943s | 0.000881s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000895s | 0.000931s | 0.000843s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000890s | 0.000944s | 0.000879s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000898s | 0.000925s | 0.000845s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000887s | 0.000914s | 0.000872s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000874s | 0.000914s | 0.000844s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000883s | 0.000926s | 0.000836s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000893s | 0.000934s | 0.000894s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000884s | 0.000914s | 0.000869s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000878s | 0.000914s | 0.000869s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000877s | 0.000889s | 0.000874s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000872s | 0.000892s | 0.000846s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000897s | 0.000908s | 0.000847s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000908s | 0.000915s | 0.000864s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000881s | 0.000911s | 0.000859s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000940s | 0.000954s | 0.000910s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000921s | 0.000951s | 0.000892s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000926s | 0.000984s | 0.000929s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000863s | 0.000891s | 0.000867s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000882s | 0.000925s | 0.000845s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000872s | 0.000894s | 0.000841s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000876s | 0.000909s | 0.000837s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000863s | 0.000916s | 0.000838s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000880s | 0.000945s | 0.000837s | byte equality observed |
| integral_constant_test.test | 10 | 0.000424s | 0.000453s | 0.000836s | byte equality observed |
| is_abstract_test.test | 10 | 0.000878s | 0.000897s | 0.000833s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000859s | 0.000956s | 0.000879s | byte equality observed |
| is_array_test.test | 10 | 0.000869s | 0.000917s | 0.000849s | byte equality observed |
| is_assignable_test.test | 10 | 0.000853s | 0.000919s | 0.000880s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000850s | 0.000912s | 0.000851s | byte equality observed |
| is_base_of_test.test | 10 | 0.000879s | 0.000920s | 0.000868s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000872s | 0.000904s | 0.000869s | byte equality observed |
| is_class_test.test | 10 | 0.000847s | 0.000922s | 0.000859s | byte equality observed |
| is_complete_test.test | 10 | 0.000868s | 0.000914s | 0.000857s | byte equality observed |
| is_complex_test.test | 10 | 0.000855s | 0.000942s | 0.000858s | byte equality observed |
| is_compound_test.test | 10 | 0.000866s | 0.000918s | 0.000861s | byte equality observed |
| is_const_test.test | 10 | 0.000878s | 0.000899s | 0.000840s | byte equality observed |
| is_constructible_test.test | 10 | 0.000862s | 0.000929s | 0.000862s | byte equality observed |
| is_convertible_test.test | 10 | 0.000888s | 0.000955s | 0.000863s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000891s | 0.000938s | 0.000832s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000870s | 0.000916s | 0.000845s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000866s | 0.000947s | 0.000851s | byte equality observed |
| is_destructible_test.test | 10 | 0.000879s | 0.000930s | 0.000844s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000872s | 0.000941s | 0.000864s | byte equality observed |
| is_detected_test.test | 10 | 0.000885s | 0.000917s | 0.000866s | byte equality observed |
| is_empty_test.test | 10 | 0.000866s | 0.000909s | 0.000859s | byte equality observed |
| is_enum_test.test | 10 | 0.000869s | 0.000929s | 0.000839s | byte equality observed |
| is_final_test.test | 10 | 0.000867s | 0.000913s | 0.000865s | byte equality observed |
| is_float_test.test | 10 | 0.000877s | 0.000907s | 0.000833s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000885s | 0.000918s | 0.000842s | byte equality observed |
| is_function_test.test | 10 | 0.000875s | 0.000902s | 0.000856s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000884s | 0.000903s | 0.000851s | byte equality observed |
| is_integral_test.test | 10 | 0.000891s | 0.000920s | 0.000858s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000896s | 0.000905s | 0.000852s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000877s | 0.000929s | 0.000864s | byte equality observed |
| is_member_func_test.test | 10 | 0.000860s | 0.000904s | 0.000860s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000896s | 0.000915s | 0.000863s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000872s | 0.000953s | 0.000878s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000886s | 0.000917s | 0.000862s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000876s | 0.000915s | 0.000858s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000886s | 0.000930s | 0.000866s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000883s | 0.000909s | 0.000865s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000873s | 0.000956s | 0.000865s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000873s | 0.000927s | 0.000841s | byte equality observed |
| is_object_test.test | 10 | 0.000880s | 0.000924s | 0.000851s | byte equality observed |
| is_pod_test.test | 10 | 0.000885s | 0.000925s | 0.000854s | byte equality observed |
| is_pointer_test.test | 10 | 0.000871s | 0.000942s | 0.000835s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000887s | 0.000902s | 0.000874s | byte equality observed |
| is_reference_test.test | 10 | 0.000902s | 0.000932s | 0.000840s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000874s | 0.000938s | 0.000863s | byte equality observed |
| is_same_test.test | 10 | 0.000891s | 0.000903s | 0.000854s | byte equality observed |
| is_scalar_test.test | 10 | 0.000908s | 0.000919s | 0.000863s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000894s | 0.000903s | 0.000852s | byte equality observed |
| is_signed_test.test | 10 | 0.000882s | 0.000922s | 0.000869s | byte equality observed |
| is_stateless_test.test | 10 | 0.000911s | 0.000890s | 0.000907s | byte equality observed |
| is_swappable_test.test | 10 | 0.000879s | 0.000928s | 0.000861s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000927s | 0.000940s | 0.000890s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000883s | 0.000930s | 0.000867s | byte equality observed |
| is_union_test.test | 10 | 0.000913s | 0.000931s | 0.000861s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000885s | 0.000944s | 0.000892s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000911s | 0.000910s | 0.000869s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000883s | 0.000958s | 0.000881s | byte equality observed |
| is_void_test.test | 10 | 0.000907s | 0.000935s | 0.000884s | byte equality observed |
| is_volatile_test.test | 10 | 0.000873s | 0.000935s | 0.000872s | byte equality observed |
| make_signed_test.test | 10 | 0.000919s | 0.000970s | 0.000881s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000884s | 0.000942s | 0.000884s | byte equality observed |
| make_void_test.test | 10 | 0.000905s | 0.000967s | 0.000880s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000434s | 0.000461s | 0.000875s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000440s | 0.000471s | 0.000878s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000448s | 0.000464s | 0.000873s | byte equality observed |
| negation_test.test | 10 | 0.000968s | 0.001093s | 0.000864s | byte equality observed |
| promote_basic_test.test | 10 | 0.000439s | 0.000454s | 0.000885s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000449s | 0.000469s | 0.000891s | byte equality observed |
| promote_enum_test.test | 10 | 0.000441s | 0.000454s | 0.000870s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000434s | 0.000451s | 0.000875s | byte equality observed |
| rank_test.test | 10 | 0.000931s | 0.001028s | 0.000872s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000906s | 0.000946s | 0.000877s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000902s | 0.000957s | 0.000854s | byte equality observed |
| remove_const_test.test | 10 | 0.000909s | 0.000928s | 0.000881s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000916s | 0.000954s | 0.000883s | byte equality observed |
| remove_cv_test.test | 10 | 0.000902s | 0.000926s | 0.000865s | byte equality observed |
| remove_extent_test.test | 10 | 0.000927s | 0.000929s | 0.000862s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000920s | 0.000965s | 0.000874s | byte equality observed |
| remove_reference_test.test | 10 | 0.000901s | 0.000945s | 0.000867s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000890s | 0.000950s | 0.000871s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000892s | 0.000981s | 0.000885s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000889s | 0.000977s | 0.000863s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000909s | 0.000968s | 0.000886s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000898s | 0.000987s | 0.000866s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000893s | 0.000999s | 0.000884s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000889s | 0.000965s | 0.000879s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000878s | 0.000976s | 0.000868s | byte equality observed |
| type_identity_test.test | 10 | 0.000911s | 0.000984s | 0.000881s | byte equality observed |
| type_traits_test.test | 10 | 0.000430s | 0.000463s | 0.000868s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001001s | 0.001082s | 0.000953s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
