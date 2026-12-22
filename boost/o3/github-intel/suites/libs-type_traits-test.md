# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.116343 | 0.301127 | 0.421956 | 0.001498 | 0.001597 | 0.001121 |
| type_traits_test.test | RUN | 0.152985 | 0.319646 | 0.418520 | 0.000474 | 0.000552 | 0.001233 |
| type_identity_test.test | RUN | 0.327165 | 1.094077 | 2.213557 | 0.001239 | 0.001592 | 0.001556 |
| tricky_rvalue_test.test | RUN | 0.104641 | 0.241131 | 0.325618 | 0.001501 | 0.001606 | 0.001294 |
| tricky_partial_spec_test.test | RUN | 0.126661 | 0.350594 | 0.540688 | 0.001022 | 0.001599 | 0.001384 |
| tricky_is_enum_test.test | RUN | 0.104321 | 0.237269 | 0.298861 | 0.001401 | 0.001499 | 0.001456 |
| tricky_incomplete_type_test.test | RUN | 0.162256 | 0.359779 | 0.478020 | 0.001393 | 0.001471 | 0.001309 |
| tricky_function_type_test.test | RUN | 0.135409 | 0.375767 | 0.566097 | 0.001535 | 0.001346 | 0.001307 |
| tricky_add_pointer_test.test | RUN | 0.210733 | 0.647580 | 1.288014 | 0.001468 | 0.001566 | 0.001506 |
| tricky_abstract_type_test.test | RUN | 0.103442 | 0.241292 | 0.313571 | 0.001394 | 0.001270 | 0.001683 |
| remove_volatile_test.test | RUN | 0.287277 | 0.945256 | 1.967516 | 0.001546 | 0.001676 | 0.001408 |
| remove_reference_test.test | RUN | 0.299174 | 0.970545 | 2.059489 | 0.001660 | 0.001661 | 0.001454 |
| remove_pointer_test.test | RUN | 0.321024 | 1.023711 | 2.150142 | 0.001548 | 0.001148 | 0.001419 |
| remove_extent_test.test | RUN | 0.309874 | 1.002752 | 2.030640 | 0.001519 | 0.001552 | 0.001409 |
| remove_cv_test.test | RUN | 0.301762 | 1.007809 | 2.046469 | 0.001674 | 0.001650 | 0.001522 |
| remove_cv_ref_test.test | RUN | 0.687110 | 2.450635 | 5.125447 | 0.001455 | 0.001318 | 0.001372 |
| remove_const_test.test | RUN | 0.301971 | 0.945808 | 1.922826 | 0.001510 | 0.001653 | 0.001507 |
| remove_bounds_test.test | RUN | 0.315883 | 1.022629 | 2.073660 | 0.001523 | 0.001418 | 0.001158 |
| remove_all_extents_test.test | RUN | 0.304108 | 0.994737 | 2.123960 | 0.001779 | 0.001503 | 0.001241 |
| rank_test.test | RUN | 0.103594 | 0.252509 | 0.315732 | 0.001260 | 0.001495 | 0.001464 |
| promote_mpl_test.test | RUN | 0.088568 | 0.223126 | 0.234879 | 0.000555 | 0.000560 | 0.001252 |
| promote_enum_test.test | RUN | 0.019532 | 0.055505 | 0.057439 | 0.000523 | 0.000623 | 0.001356 |
| promote_enum_msvc_bug_test.test | RUN | 0.016950 | 0.045851 | 0.050858 | 0.001343 | 0.000540 | 0.001240 |
| promote_basic_test.test | RUN | 0.021657 | 0.060027 | 0.063647 | 0.000561 | 0.000582 | 0.001731 |
| negation_test.test | RUN | 0.096344 | 0.235759 | 0.281405 | 0.001349 | 0.001375 | 0.001312 |
| mpl_interop_test3.test | RUN | 0.079367 | 0.206172 | 0.222378 | 0.000444 | 0.000745 | 0.001425 |
| mpl_interop_test2.test | RUN | 0.028969 | 0.058545 | 0.059797 | 0.000543 | 0.000540 | 0.001196 |
| mpl_interop_test1.test | RUN | 0.015621 | 0.041914 | 0.044663 | 0.000479 | 0.000628 | 0.001311 |
| make_void_test.test | RUN | 0.101978 | 0.245025 | 0.332332 | 0.001422 | 0.001455 | 0.001359 |
| make_unsigned_test.test | RUN | 0.120992 | 0.327292 | 0.440963 | 0.001384 | 0.001446 | 0.001260 |
| make_signed_test.test | RUN | 0.122004 | 0.323847 | 0.468266 | 0.001206 | 0.001235 | 0.001258 |
| is_volatile_test.test | RUN | 0.106150 | 0.275236 | 0.364226 | 0.001220 | 0.001336 | 0.001388 |
| is_void_test.test | RUN | 0.104751 | 0.259017 | 0.351481 | 0.001467 | 0.001529 | 0.001343 |
| is_virtual_base_of_test.test | RUN | 0.120421 | 0.326119 | 0.475918 | 0.001216 | 0.001359 | 0.001461 |
| is_unsigned_test.test | RUN | 0.107611 | 0.265256 | 0.361352 | 0.001348 | 0.001405 | 0.001452 |
| is_unscoped_enum_test.test | RUN | 0.102091 | 0.239062 | 0.307307 | 0.001325 | 0.001188 | 0.001529 |
| is_union_test.test | RUN | 0.114071 | 0.301989 | 0.424430 | 0.001533 | 0.001508 | 0.001361 |
| is_unbounded_array_test.test | RUN | 0.103175 | 0.255692 | 0.346977 | 0.001323 | 0.001505 | 0.001280 |
| is_trivially_copyable_test.test | RUN | 0.167928 | 0.527323 | 0.885951 | 0.001350 | 0.001355 | 0.001371 |
| is_swappable_test.test | RUN | 0.138650 | 0.403307 | 0.636562 | 0.001329 | 0.001476 | 0.001312 |
| is_stateless_test.test | RUN | 0.154965 | 0.469170 | 0.733756 | 0.001427 | 0.001394 | 0.001323 |
| is_signed_test.test | RUN | 0.106558 | 0.273826 | 0.359530 | 0.001693 | 0.001379 | 0.001419 |
| is_scoped_enum_test.test | RUN | 0.100218 | 0.250647 | 0.306676 | 0.001223 | 0.001538 | 0.001326 |
| is_scalar_test.test | RUN | 0.139401 | 0.419382 | 0.647885 | 0.001456 | 0.001616 | 0.001352 |
| is_same_test.test | RUN | 0.103477 | 0.253258 | 0.331824 | 0.001651 | 0.001324 | 0.001429 |
| is_rvalue_reference_test.test | RUN | 0.108955 | 0.285223 | 0.389450 | 0.001390 | 0.001791 | 0.001277 |
| is_reference_test.test | RUN | 0.109928 | 0.284156 | 0.400836 | 0.001441 | 0.001441 | 0.001148 |
| is_polymorphic_test.test | RUN | 0.115921 | 0.307299 | 0.427634 | 0.001498 | 0.001624 | 0.001664 |
| is_pointer_test.test | RUN | 0.113807 | 0.299619 | 0.427277 | 0.001536 | 0.001340 | 0.001550 |
| is_pod_test.test | RUN | 0.146654 | 0.490647 | 0.743847 | 0.001480 | 0.001555 | 0.001405 |
| is_object_test.test | RUN | 0.101988 | 0.263356 | 0.325204 | 0.001398 | 0.001397 | 0.001561 |
| is_nothrow_swappable_test.test | RUN | 0.151372 | 0.438248 | 0.708831 | 0.001482 | 0.001749 | 0.001540 |
| is_nothrow_move_constructible_test.test | RUN | 0.145353 | 0.459202 | 0.718581 | 0.001415 | 0.001372 | 0.001649 |
| is_nothrow_move_assignable_test.test | RUN | 0.144422 | 0.476324 | 0.716068 | 0.001328 | 0.001337 | 0.001346 |
| is_noncopyable_test.test | RUN | 0.104312 | 0.262176 | 0.339217 | 0.001326 | 0.001752 | 0.001252 |
| is_member_pointer_test.test | RUN | 0.109333 | 0.255924 | 0.342202 | 0.001475 | 0.001580 | 0.001358 |
| is_member_obj_test.test | RUN | 0.105756 | 0.254967 | 0.357584 | 0.001199 | 0.001408 | 0.001437 |
| is_member_func_test.test | RUN | 0.108234 | 0.267854 | 0.377224 | 0.001221 | 0.001311 | 0.001385 |
| is_lvalue_reference_test.test | RUN | 0.109269 | 0.289778 | 0.395507 | 0.001405 | 0.001548 | 0.001412 |
| is_list_constructible_test.test | RUN | 0.135103 | 0.331799 | 0.443430 | 0.001520 | 0.001542 | 0.001459 |
| is_integral_test.test | RUN | 0.134921 | 0.402763 | 0.629935 | 0.001419 | 0.001271 | 0.001340 |
| is_fundamental_test.test | RUN | 0.135475 | 0.414090 | 0.650568 | 0.001299 | 0.001308 | 0.001241 |
| is_function_test.test | RUN | 0.107779 | 0.271471 | 0.388123 | 0.001388 | 0.001484 | 0.001304 |
| is_floating_point_test.test | RUN | 0.116233 | 0.290449 | 0.412947 | 0.001512 | 0.001417 | 0.001368 |
| is_float_test.test | RUN | 0.111784 | 0.288877 | 0.414084 | 0.001242 | 0.001607 | 0.001524 |
| is_final_test.test | RUN | 0.111535 | 0.286535 | 0.421929 | 0.001442 | 0.001259 | 0.001526 |
| is_enum_test.test | RUN | 0.101014 | 0.247425 | 0.329444 | 0.001227 | 0.001332 | 0.001321 |
| is_empty_test.test | RUN | 0.115267 | 0.267276 | 0.359671 | 0.001421 | 0.001465 | 0.001300 |
| is_detected_test.test | RUN | 0.100056 | 0.227651 | 0.302397 | 0.001517 | 0.001655 | 0.001660 |
| is_detected_exact_test.test | RUN | 0.100804 | 0.233088 | 0.299599 | 0.001474 | 0.001236 | 0.001365 |
| is_destructible_test.test | RUN | 0.139648 | 0.447676 | 0.761004 | 0.001410 | 0.001576 | 0.001503 |
| is_default_constr_test.test | RUN | 0.151729 | 0.458412 | 0.761919 | 0.001634 | 0.001498 | 0.001295 |
| is_copy_constructible_test.test | RUN | 0.149908 | 0.487069 | 0.804912 | 0.001224 | 0.001662 | 0.001502 |
| is_copy_assignable_test.test | RUN | 0.149139 | 0.476193 | 0.797850 | 0.001200 | 0.001483 | 0.001339 |
| is_convertible_test.test | RUN | 0.147750 | 0.429532 | 0.639320 | 0.001374 | 0.001889 | 0.001472 |
| is_constructible_test.test | RUN | 0.122269 | 0.324959 | 0.460801 | 0.001514 | 0.001659 | 0.001250 |
| is_const_test.test | RUN | 0.106634 | 0.282806 | 0.380451 | 0.001437 | 0.001286 | 0.001489 |
| is_compound_test.test | RUN | 0.101268 | 0.245959 | 0.315586 | 0.001425 | 0.001367 | 0.001320 |
| is_complex_test.test | RUN | 0.140261 | 0.316349 | 0.424730 | 0.001365 | 0.001665 | 0.001544 |
| is_complete_test.test | RUN | 0.121676 | 0.319961 | 0.459349 | 0.001522 | 0.001387 | 0.001288 |
| is_class_test.test | RUN | 0.111187 | 0.282089 | 0.409679 | 0.001400 | 0.001500 | 0.001438 |
| is_bounded_array_test.test | RUN | 0.106016 | 0.257987 | 0.350987 | 0.001512 | 0.001340 | 0.001287 |
| is_base_of_test.test | RUN | 0.112930 | 0.282964 | 0.389735 | 0.001498 | 0.001596 | 0.001556 |
| is_base_and_derived_test.test | RUN | 0.113562 | 0.275984 | 0.390463 | 0.001708 | 0.001309 | 0.001271 |
| is_assignable_test.test | RUN | 0.142131 | 0.397933 | 0.576276 | 0.001594 | 0.001268 | 0.001402 |
| is_array_test.test | RUN | 0.114364 | 0.272559 | 0.379520 | 0.001398 | 0.001364 | 0.001293 |
| is_arithmetic_test.test | RUN | 0.136618 | 0.398567 | 0.592729 | 0.001340 | 0.001571 | 0.001521 |
| is_abstract_test.test | RUN | 0.248270 | 1.070266 | 2.205671 | 0.001848 | 0.001480 | 0.001484 |
| integral_constant_test.test | RUN | 0.015394 | 0.043499 | 0.046127 | 0.000584 | 0.000679 | 0.001769 |
| has_virtual_destructor_test.test | RUN | 0.115195 | 0.314203 | 0.441058 | 0.001364 | 0.001556 | 0.001413 |
| has_unary_plus_test.test | RUN | 0.224203 | 1.093710 | 1.656847 | 0.001308 | 0.001643 | 0.001366 |
| has_unary_minus_test.test | RUN | 0.227916 | 1.087549 | 1.598060 | 0.001575 | 0.001554 | 0.001359 |
| has_trivial_move_constructor_test.test | RUN | 0.148364 | 0.473910 | 0.779318 | 0.001650 | 0.001546 | 0.001434 |
| has_trivial_move_assign_test.test | RUN | 0.152998 | 0.465958 | 0.721005 | 0.001422 | 0.001480 | 0.001342 |
| has_trivial_destructor_test.test | RUN | 0.148366 | 0.467513 | 0.771716 | 0.001317 | 0.001673 | 0.001513 |
| has_trivial_copy_test.test | RUN | 0.156380 | 0.505840 | 0.772704 | 0.001610 | 0.001760 | 0.001440 |
| has_trivial_constr_test.test | RUN | 0.154737 | 0.514371 | 0.799662 | 0.001247 | 0.001618 | 0.001387 |
| has_trivial_assign_test.test | RUN | 0.152821 | 0.503107 | 0.764645 | 0.001642 | 0.001734 | 0.001639 |
| has_right_shift_test.test | RUN | 0.234065 | 0.923533 | 1.762663 | 0.001398 | 0.001387 | 0.001480 |
| has_right_shift_assign_test.test | RUN | 0.221276 | 0.894207 | 1.650412 | 0.001466 | 0.001477 | 0.001291 |
| has_prefix_classes3_test.test | RUN | 0.159145 | 0.524123 | 0.802133 | 0.001548 | 0.001455 | 0.001485 |
| has_prefix_classes2_test.test | RUN | 0.164722 | 0.500360 | 0.788389 | 0.001082 | 0.001496 | 0.001590 |
| has_prefix_classes1_test.test | RUN | 0.162586 | 0.514058 | 0.807524 | 0.001764 | 0.001570 | 0.001542 |
| has_prefix_classes0_test.test | RUN | 0.160000 | 0.516621 | 0.797626 | 0.001424 | 0.001461 | 0.001529 |
| has_pre_increment_test.test | RUN | 0.225256 | 1.083304 | 1.619999 | 0.001369 | 0.001165 | 0.001596 |
| has_pre_decrement_test.test | RUN | 0.220599 | 1.104189 | 1.619967 | 0.001312 | 0.001418 | 0.001347 |
| has_postfix_classes3_test.test | RUN | 0.163763 | 0.506056 | 0.812054 | 0.001597 | 0.001438 | 0.001574 |
| has_postfix_classes2_test.test | RUN | 0.162983 | 0.501289 | 0.785468 | 0.001421 | 0.001348 | 0.001560 |
| has_postfix_classes1_test.test | RUN | 0.163968 | 0.508179 | 0.810515 | 0.001513 | 0.001318 | 0.001511 |
| has_postfix_classes0_test.test | RUN | 0.162665 | 0.499988 | 0.793850 | 0.001563 | 0.001039 | 0.001527 |
| has_post_increment_test.test | RUN | 0.205161 | 1.143518 | 1.641469 | 0.001578 | 0.001743 | 0.001308 |
| has_post_decrement_test.test | RUN | 0.205640 | 1.142655 | 1.638120 | 0.001247 | 0.001546 | 0.001372 |
| has_plus_test.test | RUN | 0.228596 | 0.856449 | 1.625766 | 0.001636 | 0.001208 | 0.001647 |
| has_plus_assign_test.test | RUN | 0.235958 | 0.872583 | 1.641765 | 0.001334 | 0.001405 | 0.001446 |
| has_operator_new_test.test | RUN | 0.152220 | 0.458630 | 0.727672 | 0.001918 | 0.001509 | 0.001397 |
| has_nothrow_destructor_test.test | RUN | 0.154802 | 0.513474 | 0.790028 | 0.001358 | 0.001417 | 0.001431 |
| has_nothrow_copy_test.test | RUN | 0.147082 | 0.471703 | 0.738814 | 0.001603 | 0.001460 | 0.001624 |
| has_nothrow_constr_test.test | RUN | 0.145057 | 0.467721 | 0.741577 | 0.001314 | 0.001431 | 0.001193 |
| has_nothrow_assign_test.test | RUN | 0.148873 | 0.472910 | 0.724563 | 0.001617 | 0.001639 | 0.001472 |
| has_not_equal_to_test.test | RUN | 0.225316 | 1.130525 | 1.613317 | 0.001515 | 0.001557 | 0.001559 |
| has_negate_test.test | RUN | 0.219177 | 0.853274 | 1.568291 | 0.001569 | 0.001450 | 0.001669 |
| has_multiplies_test.test | RUN | 0.223561 | 0.892800 | 1.562348 | 0.001504 | 0.001644 | 0.001306 |
| has_multiplies_assign_test.test | RUN | 0.228902 | 0.866453 | 1.603425 | 0.001576 | 0.001550 | 0.001656 |
| has_modulus_test.test | RUN | 0.223172 | 0.887680 | 1.572843 | 0.001534 | 0.001403 | 0.001673 |
| has_modulus_assign_test.test | RUN | 0.222916 | 0.878046 | 1.619925 | 0.001493 | 0.001422 | 0.001449 |
| has_minus_test.test | RUN | 0.227826 | 0.898828 | 1.593199 | 0.001410 | 0.001593 | 0.001580 |
| has_minus_assign_test.test | RUN | 0.229464 | 0.883033 | 1.656505 | 0.001581 | 0.001702 | 0.001576 |
| has_logical_or_test.test | RUN | 0.225372 | 0.886294 | 1.591916 | 0.001878 | 0.001516 | 0.001453 |
| has_logical_not_test.test | RUN | 0.219121 | 0.850244 | 1.596903 | 0.001640 | 0.001381 | 0.001377 |
| has_logical_and_test.test | RUN | 0.226571 | 0.884844 | 1.646427 | 0.001496 | 0.001519 | 0.001463 |
| has_less_test.test | RUN | 0.226722 | 1.085627 | 1.620898 | 0.001618 | 0.001608 | 0.001504 |
| has_less_equal_test.test | RUN | 0.227835 | 1.090859 | 1.624975 | 0.001650 | 0.001287 | 0.001431 |
| has_left_shift_test.test | RUN | 0.252742 | 1.090280 | 2.055997 | 0.001369 | 0.001578 | 0.001415 |
| has_left_shift_assign_test.test | RUN | 0.223694 | 0.866308 | 1.641400 | 0.001427 | 0.001576 | 0.001258 |
| has_greater_test.test | RUN | 0.225897 | 1.096171 | 1.589452 | 0.001628 | 0.001648 | 0.001251 |
| has_greater_equal_test.test | RUN | 0.225708 | 1.093406 | 1.633630 | 0.001696 | 0.001478 | 0.001650 |
| has_equal_to_test.test | RUN | 0.227054 | 1.081859 | 1.629387 | 0.001400 | 0.001486 | 0.001288 |
| has_divides_test.test | RUN | 0.226801 | 0.863073 | 1.624097 | 0.001459 | 0.001460 | 0.001359 |
| has_divides_assign_test.test | RUN | 0.227744 | 0.852118 | 1.643557 | 0.001504 | 0.001585 | 0.001234 |
| has_dereference_test.test | RUN | 0.217617 | 0.845524 | 1.511558 | 0.001539 | 0.001528 | 0.001598 |
| has_complement_test.test | RUN | 0.220634 | 1.090676 | 1.642093 | 0.001544 | 0.001618 | 0.001405 |
| has_bit_xor_test.test | RUN | 0.222037 | 0.860383 | 1.575694 | 0.001436 | 0.001524 | 0.001536 |
| has_bit_xor_assign_test.test | RUN | 0.225066 | 0.866146 | 1.633151 | 0.001509 | 0.001541 | 0.001498 |
| has_bit_or_test.test | RUN | 0.223018 | 0.861760 | 1.556742 | 0.001559 | 0.001474 | 0.001822 |
| has_bit_or_assign_test.test | RUN | 0.227306 | 0.874857 | 1.665546 | 0.001402 | 0.001600 | 0.001321 |
| has_bit_and_test.test | RUN | 0.222006 | 0.873515 | 1.591270 | 0.001478 | 0.001518 | 0.001343 |
| has_bit_and_assign_test.test | RUN | 0.224687 | 0.872197 | 1.648589 | 0.001517 | 0.001692 | 0.001473 |
| has_binary_classes9_test.test | RUN | 0.242983 | 1.055772 | 1.795329 | 0.001561 | 0.001592 | 0.001934 |
| has_binary_classes8_test.test | RUN | 0.243616 | 1.066650 | 1.887181 | 0.001259 | 0.001626 | 0.001415 |
| has_binary_classes7_test.test | RUN | 0.237799 | 1.052337 | 1.837048 | 0.001411 | 0.001521 | 0.001434 |
| has_binary_classes6_test.test | RUN | 0.238504 | 1.001602 | 1.885699 | 0.001293 | 0.001608 | 0.001490 |
| has_binary_classes5_test.test | RUN | 0.241357 | 1.024450 | 1.793757 | 0.001444 | 0.001776 | 0.001530 |
| has_binary_classes4_test.test | RUN | 0.237119 | 1.047459 | 1.879979 | 0.001178 | 0.001592 | 0.001430 |
| has_binary_classes3_test.test | RUN | 0.239589 | 1.036637 | 1.766626 | 0.001375 | 0.001497 | 0.001386 |
| has_binary_classes2_test.test | RUN | 0.244706 | 1.054794 | 1.887907 | 0.001418 | 0.001516 | 0.001567 |
| has_binary_classes1_test.test | RUN | 0.247616 | 1.025072 | 1.778033 | 0.001813 | 0.001560 | 0.001397 |
| has_binary_classes0_test.test | RUN | 0.243780 | 1.053288 | 1.782289 | 0.001334 | 0.001409 | 0.001318 |
| function_traits_test.test | RUN | 0.107719 | 0.270819 | 0.379677 | 0.001364 | 0.001458 | 0.001393 |
| floating_point_promotion_test.test | RUN | 0.105066 | 0.265937 | 0.352604 | 0.001471 | 0.001478 | 0.001452 |
| extent_test.test | RUN | 0.109572 | 0.272185 | 0.380943 | 0.001400 | 0.001691 | 0.001663 |
| enable_if_test.test | RUN | 0.099675 | 0.231080 | 0.293539 | 0.001338 | 0.001611 | 0.001258 |
| disjunction_test.test | RUN | 0.101615 | 0.237673 | 0.323003 | 0.001511 | 0.001657 | 0.001478 |
| detected_test.test | RUN | 0.098185 | 0.231808 | 0.299293 | 0.001197 | 0.001602 | 0.001754 |
| detected_or_test.test | RUN | 0.103935 | 0.237638 | 0.321144 | 0.001561 | 0.001594 | 0.001387 |
| decay_test.test | RUN | 0.283077 | 0.917425 | 1.788848 | 0.001238 | 0.001779 | 0.001462 |
| cxx14_aliases_test.test | RUN | 0.162787 | 0.342967 | 0.479205 | 0.001440 | 0.001738 | 0.001366 |
| copy_reference_test.test | RUN | 0.104364 | 0.242246 | 0.320912 | 0.001310 | 0.001357 | 0.001334 |
| copy_cv_test.test | RUN | 0.110023 | 0.244595 | 0.359764 | 0.001540 | 0.001585 | 0.001422 |
| copy_cv_ref_test.test | RUN | 0.152294 | 0.418904 | 0.756735 | 0.001360 | 0.001732 | 0.001407 |
| conjunction_test.test | RUN | 0.101637 | 0.242322 | 0.316680 | 0.001618 | 0.001451 | 0.001637 |
| conditional_test.test | RUN | 0.101333 | 0.243330 | 0.308848 | 0.001312 | 0.001305 | 0.001371 |
| common_type_test.test | RUN | 0.141609 | 0.358865 | 0.581122 | 0.001636 | 0.001439 | 0.001436 |
| common_type_sfinae_test.test | RUN | 0.098948 | 0.231150 | 0.296021 | 0.001517 | 0.001413 | 0.001296 |
| common_type_sfinae2_test.test | RUN | 0.104171 | 0.236764 | 0.309923 | 0.001367 | 0.001626 | 0.001312 |
| common_type_6_test.test | RUN | 0.103873 | 0.243994 | 0.318391 | 0.001476 | 0.001446 | 0.001329 |
| common_type_5_test.test | RUN | 0.108774 | 0.241985 | 0.318873 | 0.001842 | 0.001712 | 0.001394 |
| common_type_4_test.test | RUN | 0.114378 | 0.264090 | 0.371672 | 0.001409 | 0.001140 | 0.001092 |
| common_type_3_test.test | RUN | 0.098324 | 0.221320 | 0.280467 | 0.001606 | 0.001518 | 0.001336 |
| common_type_2_test.test | RUN | 0.133662 | 0.358123 | 0.579363 | 0.001370 | 0.001723 | 0.001231 |
| alignment_of_test.test | RUN | 0.112706 | 0.290112 | 0.377077 | 0.001565 | 0.001659 | 0.001389 |
| alignment_of_a2_test.test | RUN | 0.109857 | 0.292026 | 0.375539 | 0.001630 | 0.001381 | 0.001273 |
| aligned_storage_test.test | RUN | 0.110595 | 0.282963 | 0.351980 | 0.001629 | 0.001366 | 0.001440 |
| aligned_storage_empy_test.test | RUN | 0.131362 | 0.322072 | 0.465557 | 0.001221 | 0.001556 | 0.001355 |
| aligned_storage_a2_test.test | RUN | 0.107141 | 0.278628 | 0.352334 | 0.001569 | 0.001806 | 0.001401 |
| add_volatile_test.test | RUN | 0.253386 | 0.808830 | 1.646126 | 0.001563 | 0.001409 | 0.001598 |
| add_rvalue_reference_test.test | RUN | 0.288669 | 0.924466 | 1.910410 | 0.001381 | 0.001133 | 0.001611 |
| add_reference_test.test | RUN | 0.286152 | 0.902558 | 1.931118 | 0.001355 | 0.001526 | 0.001455 |
| add_pointer_test.test | RUN | 0.176731 | 0.507398 | 1.008302 | 0.001276 | 0.001398 | 0.001603 |
| add_lvalue_reference_test.test | RUN | 0.280045 | 0.921954 | 1.879509 | 0.001402 | 0.001616 | 0.001525 |
| add_cv_test.test | RUN | 0.266603 | 0.847872 | 1.765113 | 0.001396 | 0.001313 | 0.001498 |
| add_const_test.test | RUN | 0.270081 | 0.852723 | 1.712075 | 0.001398 | 0.001302 | 0.001274 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.094297 | 0.231715 | 0.288679 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.098167 | 0.231096 | 0.299703 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.094214 | 0.217250 | 0.289911 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.096438 | 0.215865 | 0.277366 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.094844 | 0.214785 | 0.277847 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.093122 | 0.211962 | 0.278417 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.093089 | 0.217828 | 0.281941 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.094039 | 0.214379 | 0.282713 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.092716 | 0.216800 | 0.273947 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.095065 | 0.214575 | 0.280143 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.094622 | 0.215282 | 0.278261 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.093625 | 0.215164 | 0.279599 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.093504 | 0.207515 | 0.273491 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.094398 | 0.205540 | 0.277432 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.093199 | 0.216665 | 0.282594 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.093427 | 0.217012 | 0.273977 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.093765 | 0.213769 | 0.281780 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.093000 | 0.214215 | 0.281382 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.091973 | 0.217534 | 0.279397 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.093335 | 0.217140 | 0.272249 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.093339 | 0.214171 | 0.278440 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.094561 | 0.213591 | 0.272919 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.155639 | 0.460401 | 0.765839 | 0.001409 | 0.001625 | 0.001169 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.144698 | 0.462370 | 0.758946 | 0.001217 | 0.001398 | 0.001073 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.145734 | 0.459564 | 0.758901 | 0.001314 | 0.001476 | 0.001280 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.150614 | 0.454708 | 0.751192 | 0.000979 | 0.001264 | 0.001109 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.101204 | 0.334109 | 0.427927 | 0.001189 | 0.001133 | 0.001086 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.983×, 1.000× | 1.009× |
| clang | 1.039× | 1.031×, 1.046× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000854s | 0.000868s | 0.000845s | byte equality observed |
| add_cv_test.test | 10 | 0.000866s | 0.000882s | 0.000854s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000912s | 0.000869s | 0.000879s | byte equality observed |
| add_pointer_test.test | 10 | 0.000851s | 0.000840s | 0.000889s | byte equality observed |
| add_reference_test.test | 10 | 0.000875s | 0.000868s | 0.000840s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000859s | 0.000833s | 0.000879s | byte equality observed |
| add_volatile_test.test | 10 | 0.000852s | 0.000885s | 0.000867s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000923s | 0.000911s | 0.000915s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000875s | 0.000888s | 0.000874s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000925s | 0.000942s | 0.000923s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000862s | 0.000871s | 0.000866s | byte equality observed |
| alignment_of_test.test | 10 | 0.000861s | 0.000840s | 0.000853s | byte equality observed |
| common_type_2_test.test | 10 | 0.000874s | 0.000875s | 0.000881s | byte equality observed |
| common_type_3_test.test | 10 | 0.000852s | 0.000848s | 0.000875s | byte equality observed |
| common_type_4_test.test | 10 | 0.000867s | 0.000855s | 0.000880s | byte equality observed |
| common_type_5_test.test | 10 | 0.000859s | 0.000855s | 0.000869s | byte equality observed |
| common_type_6_test.test | 10 | 0.000887s | 0.000846s | 0.000890s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000858s | 0.000839s | 0.000866s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000864s | 0.000850s | 0.000869s | byte equality observed |
| common_type_test.test | 10 | 0.000891s | 0.000859s | 0.000855s | byte equality observed |
| conditional_test.test | 10 | 0.000870s | 0.000870s | 0.000865s | byte equality observed |
| conjunction_test.test | 10 | 0.000856s | 0.000829s | 0.000861s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000860s | 0.000858s | 0.000848s | byte equality observed |
| copy_cv_test.test | 10 | 0.000849s | 0.000874s | 0.000875s | byte equality observed |
| copy_reference_test.test | 10 | 0.000857s | 0.000855s | 0.000879s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000868s | 0.000881s | 0.000853s | byte equality observed |
| decay_test.test | 10 | 0.000889s | 0.000853s | 0.000884s | byte equality observed |
| detected_or_test.test | 10 | 0.000859s | 0.000876s | 0.000863s | byte equality observed |
| detected_test.test | 10 | 0.000863s | 0.000832s | 0.000866s | byte equality observed |
| disjunction_test.test | 10 | 0.000861s | 0.000867s | 0.000866s | byte equality observed |
| enable_if_test.test | 10 | 0.000850s | 0.000845s | 0.000851s | byte equality observed |
| extent_test.test | 10 | 0.000867s | 0.000869s | 0.000872s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000846s | 0.000849s | 0.000839s | byte equality observed |
| function_traits_test.test | 10 | 0.000851s | 0.000862s | 0.000868s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000839s | 0.000834s | 0.000854s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000846s | 0.000873s | 0.000854s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000876s | 0.000844s | 0.000887s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000860s | 0.000860s | 0.000864s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000853s | 0.000875s | 0.000847s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000861s | 0.000847s | 0.000851s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000862s | 0.000874s | 0.000875s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000846s | 0.000859s | 0.000870s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000875s | 0.000841s | 0.000859s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000862s | 0.000849s | 0.000867s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000865s | 0.000852s | 0.000866s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000857s | 0.000887s | 0.000863s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000864s | 0.000837s | 0.000852s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000847s | 0.000854s | 0.000866s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000860s | 0.000839s | 0.000870s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000862s | 0.000863s | 0.000877s | byte equality observed |
| has_complement_test.test | 10 | 0.000853s | 0.000856s | 0.000840s | byte equality observed |
| has_dereference_test.test | 10 | 0.000861s | 0.000842s | 0.000872s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000859s | 0.000850s | 0.000859s | byte equality observed |
| has_divides_test.test | 10 | 0.000865s | 0.000840s | 0.000877s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000841s | 0.000843s | 0.000852s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000876s | 0.000865s | 0.000870s | byte equality observed |
| has_greater_test.test | 10 | 0.000845s | 0.000848s | 0.000842s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000856s | 0.000830s | 0.000835s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000844s | 0.000873s | 0.000873s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000863s | 0.000871s | 0.000863s | byte equality observed |
| has_less_test.test | 10 | 0.000847s | 0.000841s | 0.000858s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000849s | 0.000857s | 0.000858s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000852s | 0.000834s | 0.000860s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000858s | 0.000842s | 0.000862s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000869s | 0.000866s | 0.000842s | byte equality observed |
| has_minus_test.test | 10 | 0.000883s | 0.000860s | 0.000875s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000831s | 0.000877s | 0.000849s | byte equality observed |
| has_modulus_test.test | 10 | 0.000857s | 0.000864s | 0.000858s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000869s | 0.000852s | 0.000877s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000854s | 0.000854s | 0.000866s | byte equality observed |
| has_negate_test.test | 10 | 0.000847s | 0.000851s | 0.000874s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000859s | 0.000868s | 0.000894s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000865s | 0.000847s | 0.000849s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000864s | 0.000827s | 0.000833s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000856s | 0.000843s | 0.000860s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000864s | 0.000862s | 0.000850s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000870s | 0.000853s | 0.000868s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000852s | 0.000845s | 0.000860s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000859s | 0.000870s | 0.000865s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000846s | 0.000849s | 0.000843s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000866s | 0.000873s | 0.000864s | byte equality observed |
| has_plus_test.test | 10 | 0.000855s | 0.000851s | 0.000842s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000871s | 0.000841s | 0.000870s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000848s | 0.000850s | 0.000861s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000871s | 0.000865s | 0.000865s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000870s | 0.000850s | 0.000848s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000880s | 0.000873s | 0.000865s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000850s | 0.000830s | 0.000855s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000852s | 0.000858s | 0.000859s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000854s | 0.000838s | 0.000855s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000859s | 0.000845s | 0.000848s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000844s | 0.000872s | 0.000840s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000858s | 0.000828s | 0.000885s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000865s | 0.000849s | 0.000874s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000849s | 0.000834s | 0.000866s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000840s | 0.000852s | 0.000869s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000884s | 0.000889s | 0.000894s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000896s | 0.000861s | 0.000876s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000904s | 0.000907s | 0.000896s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000855s | 0.000832s | 0.000860s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000850s | 0.000857s | 0.000867s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000879s | 0.000841s | 0.000859s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000854s | 0.000852s | 0.000847s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000869s | 0.000850s | 0.000853s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000864s | 0.000848s | 0.000844s | byte equality observed |
| integral_constant_test.test | 10 | 0.000405s | 0.000403s | 0.000882s | byte equality observed |
| is_abstract_test.test | 10 | 0.000855s | 0.000866s | 0.000850s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000867s | 0.000882s | 0.000884s | byte equality observed |
| is_array_test.test | 10 | 0.000840s | 0.000871s | 0.000870s | byte equality observed |
| is_assignable_test.test | 10 | 0.000882s | 0.000869s | 0.000871s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000841s | 0.000860s | 0.000863s | byte equality observed |
| is_base_of_test.test | 10 | 0.000864s | 0.000887s | 0.000863s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000850s | 0.000882s | 0.000861s | byte equality observed |
| is_class_test.test | 10 | 0.000859s | 0.000854s | 0.000890s | byte equality observed |
| is_complete_test.test | 10 | 0.000882s | 0.000857s | 0.000867s | byte equality observed |
| is_complex_test.test | 10 | 0.000848s | 0.000883s | 0.000863s | byte equality observed |
| is_compound_test.test | 10 | 0.000882s | 0.000850s | 0.000849s | byte equality observed |
| is_const_test.test | 10 | 0.000860s | 0.000859s | 0.000857s | byte equality observed |
| is_constructible_test.test | 10 | 0.000857s | 0.000857s | 0.000910s | byte equality observed |
| is_convertible_test.test | 10 | 0.000850s | 0.000858s | 0.000881s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000874s | 0.000889s | 0.000884s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000868s | 0.000861s | 0.000843s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000851s | 0.000866s | 0.000865s | byte equality observed |
| is_destructible_test.test | 10 | 0.000874s | 0.000883s | 0.000857s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000864s | 0.000842s | 0.000872s | byte equality observed |
| is_detected_test.test | 10 | 0.000860s | 0.000873s | 0.000879s | byte equality observed |
| is_empty_test.test | 10 | 0.000877s | 0.000841s | 0.000928s | byte equality observed |
| is_enum_test.test | 10 | 0.000857s | 0.000854s | 0.000932s | byte equality observed |
| is_final_test.test | 10 | 0.000857s | 0.000890s | 0.000933s | byte equality observed |
| is_float_test.test | 10 | 0.000895s | 0.000862s | 0.000957s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000853s | 0.000856s | 0.000941s | byte equality observed |
| is_function_test.test | 10 | 0.000876s | 0.000854s | 0.000960s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000878s | 0.000871s | 0.000965s | byte equality observed |
| is_integral_test.test | 10 | 0.000902s | 0.000881s | 0.000962s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000885s | 0.000864s | 0.000977s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000895s | 0.000869s | 0.000981s | byte equality observed |
| is_member_func_test.test | 10 | 0.000874s | 0.000867s | 0.000966s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000872s | 0.000859s | 0.000955s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000915s | 0.000857s | 0.000962s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000906s | 0.000866s | 0.000964s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000900s | 0.000869s | 0.000953s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000900s | 0.000860s | 0.000976s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000922s | 0.000866s | 0.000963s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000929s | 0.000893s | 0.000953s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000922s | 0.000853s | 0.000967s | byte equality observed |
| is_object_test.test | 10 | 0.000915s | 0.000861s | 0.000967s | byte equality observed |
| is_pod_test.test | 10 | 0.000898s | 0.000848s | 0.000960s | byte equality observed |
| is_pointer_test.test | 10 | 0.000915s | 0.000874s | 0.000974s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000908s | 0.000852s | 0.000962s | byte equality observed |
| is_reference_test.test | 10 | 0.000930s | 0.000876s | 0.000946s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000913s | 0.000870s | 0.000953s | byte equality observed |
| is_same_test.test | 10 | 0.000912s | 0.000866s | 0.000958s | byte equality observed |
| is_scalar_test.test | 10 | 0.000910s | 0.000876s | 0.000972s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000919s | 0.000887s | 0.000970s | byte equality observed |
| is_signed_test.test | 10 | 0.000944s | 0.000847s | 0.000938s | byte equality observed |
| is_stateless_test.test | 10 | 0.000939s | 0.000881s | 0.000950s | byte equality observed |
| is_swappable_test.test | 10 | 0.000955s | 0.000895s | 0.000977s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000968s | 0.000884s | 0.000991s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000917s | 0.000843s | 0.000957s | byte equality observed |
| is_union_test.test | 10 | 0.000942s | 0.000880s | 0.000970s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000964s | 0.000853s | 0.000955s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000960s | 0.000890s | 0.000980s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000958s | 0.000931s | 0.000961s | byte equality observed |
| is_void_test.test | 10 | 0.000940s | 0.000897s | 0.000973s | byte equality observed |
| is_volatile_test.test | 10 | 0.000951s | 0.000926s | 0.000941s | byte equality observed |
| make_signed_test.test | 10 | 0.000948s | 0.000925s | 0.000959s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000952s | 0.000927s | 0.000956s | byte equality observed |
| make_void_test.test | 10 | 0.000961s | 0.000895s | 0.000966s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000434s | 0.000421s | 0.000960s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000437s | 0.000414s | 0.000947s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000433s | 0.000414s | 0.000976s | byte equality observed |
| negation_test.test | 10 | 0.000985s | 0.000950s | 0.000972s | byte equality observed |
| promote_basic_test.test | 10 | 0.000435s | 0.000422s | 0.000962s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000429s | 0.000412s | 0.000960s | byte equality observed |
| promote_enum_test.test | 10 | 0.000435s | 0.000422s | 0.000958s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000438s | 0.000422s | 0.000954s | byte equality observed |
| rank_test.test | 10 | 0.000984s | 0.000930s | 0.000958s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000971s | 0.000954s | 0.000967s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000978s | 0.000940s | 0.000971s | byte equality observed |
| remove_const_test.test | 10 | 0.000952s | 0.000941s | 0.000969s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000970s | 0.000955s | 0.000978s | byte equality observed |
| remove_cv_test.test | 10 | 0.000969s | 0.000953s | 0.000959s | byte equality observed |
| remove_extent_test.test | 10 | 0.000988s | 0.000959s | 0.000952s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000989s | 0.000970s | 0.000969s | byte equality observed |
| remove_reference_test.test | 10 | 0.000948s | 0.000953s | 0.000977s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000971s | 0.000968s | 0.000959s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000960s | 0.000923s | 0.000948s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000970s | 0.000952s | 0.000953s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000957s | 0.000957s | 0.000972s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000966s | 0.000937s | 0.000963s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000950s | 0.000967s | 0.000979s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000967s | 0.000952s | 0.000985s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000960s | 0.000956s | 0.000959s | byte equality observed |
| type_identity_test.test | 10 | 0.000972s | 0.000933s | 0.000958s | byte equality observed |
| type_traits_test.test | 10 | 0.000444s | 0.000423s | 0.000959s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001039s | 0.001019s | 0.001034s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
