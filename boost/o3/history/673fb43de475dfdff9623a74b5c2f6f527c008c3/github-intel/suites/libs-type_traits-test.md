# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.151883 | 0.426714 | 0.588286 | 0.001478 | 0.001536 | 0.001473 |
| type_traits_test.test | RUN | 0.201723 | 0.431465 | 0.591737 | 0.000643 | 0.000620 | 0.001532 |
| type_identity_test.test | RUN | 0.457128 | 1.541824 | 3.375141 | 0.001508 | 0.001644 | 0.001539 |
| tricky_rvalue_test.test | RUN | 0.136820 | 0.339340 | 0.450163 | 0.001458 | 0.001714 | 0.001358 |
| tricky_partial_spec_test.test | RUN | 0.168149 | 0.483335 | 0.743976 | 0.001536 | 0.001624 | 0.001556 |
| tricky_is_enum_test.test | RUN | 0.128753 | 0.310922 | 0.412073 | 0.001486 | 0.001494 | 0.001571 |
| tricky_incomplete_type_test.test | RUN | 0.212114 | 0.491968 | 0.705378 | 0.001429 | 0.001652 | 0.001523 |
| tricky_function_type_test.test | RUN | 0.173600 | 0.526907 | 0.820841 | 0.001623 | 0.001449 | 0.001377 |
| tricky_add_pointer_test.test | RUN | 0.281397 | 0.937021 | 1.870448 | 0.001656 | 0.001736 | 0.001412 |
| tricky_abstract_type_test.test | RUN | 0.134577 | 0.313427 | 0.431121 | 0.001473 | 0.001680 | 0.001572 |
| remove_volatile_test.test | RUN | 0.387951 | 1.343722 | 2.936699 | 0.001600 | 0.001662 | 0.001582 |
| remove_reference_test.test | RUN | 0.416940 | 1.435848 | 3.080544 | 0.001674 | 0.001693 | 0.001646 |
| remove_pointer_test.test | RUN | 0.434661 | 1.483857 | 3.243656 | 0.001502 | 0.001648 | 0.001621 |
| remove_extent_test.test | RUN | 0.421817 | 1.429258 | 3.077168 | 0.001490 | 0.001649 | 0.001665 |
| remove_cv_test.test | RUN | 0.407517 | 1.426810 | 3.079925 | 0.001626 | 0.001636 | 0.001595 |
| remove_cv_ref_test.test | RUN | 0.942721 | 3.436365 | 7.592622 | 0.001533 | 0.001550 | 0.001351 |
| remove_const_test.test | RUN | 0.404955 | 1.326459 | 2.904518 | 0.001532 | 0.001618 | 0.001598 |
| remove_bounds_test.test | RUN | 0.428960 | 1.416158 | 3.092648 | 0.001377 | 0.001635 | 0.001594 |
| remove_all_extents_test.test | RUN | 0.423044 | 1.423808 | 3.082133 | 0.001419 | 0.001628 | 0.001570 |
| rank_test.test | RUN | 0.132012 | 0.322981 | 0.453778 | 0.001592 | 0.001469 | 0.001439 |
| promote_mpl_test.test | RUN | 0.112847 | 0.299391 | 0.325522 | 0.000515 | 0.000771 | 0.001469 |
| promote_enum_test.test | RUN | 0.024375 | 0.071435 | 0.076188 | 0.000697 | 0.000761 | 0.001548 |
| promote_enum_msvc_bug_test.test | RUN | 0.021909 | 0.058438 | 0.061639 | 0.000639 | 0.000715 | 0.001435 |
| promote_basic_test.test | RUN | 0.027104 | 0.083916 | 0.080469 | 0.000627 | 0.000740 | 0.001535 |
| negation_test.test | RUN | 0.127722 | 0.309631 | 0.410868 | 0.001448 | 0.001470 | 0.001208 |
| mpl_interop_test3.test | RUN | 0.105157 | 0.281540 | 0.298242 | 0.000570 | 0.000535 | 0.001323 |
| mpl_interop_test2.test | RUN | 0.036828 | 0.079585 | 0.078615 | 0.000609 | 0.000600 | 0.001523 |
| mpl_interop_test1.test | RUN | 0.019169 | 0.055549 | 0.053564 | 0.000576 | 0.000741 | 0.001506 |
| make_void_test.test | RUN | 0.135815 | 0.322341 | 0.472358 | 0.001587 | 0.001641 | 0.001594 |
| make_unsigned_test.test | RUN | 0.162315 | 0.446834 | 0.642952 | 0.001506 | 0.001643 | 0.001532 |
| make_signed_test.test | RUN | 0.161039 | 0.446619 | 0.655289 | 0.001364 | 0.001652 | 0.001506 |
| is_volatile_test.test | RUN | 0.141683 | 0.370603 | 0.537130 | 0.001372 | 0.001454 | 0.001422 |
| is_void_test.test | RUN | 0.136030 | 0.347583 | 0.476738 | 0.001694 | 0.001610 | 0.001498 |
| is_virtual_base_of_test.test | RUN | 0.160780 | 0.449040 | 0.690157 | 0.001336 | 0.001442 | 0.001396 |
| is_unsigned_test.test | RUN | 0.140113 | 0.363178 | 0.511836 | 0.001407 | 0.001754 | 0.001488 |
| is_unscoped_enum_test.test | RUN | 0.135636 | 0.317887 | 0.416127 | 0.001335 | 0.001531 | 0.001568 |
| is_union_test.test | RUN | 0.150844 | 0.414373 | 0.627881 | 0.001468 | 0.001645 | 0.001433 |
| is_unbounded_array_test.test | RUN | 0.136952 | 0.345052 | 0.481786 | 0.001404 | 0.001596 | 0.001613 |
| is_trivially_copyable_test.test | RUN | 0.229567 | 0.746262 | 1.265975 | 0.001438 | 0.001651 | 0.001587 |
| is_swappable_test.test | RUN | 0.186725 | 0.561700 | 0.927789 | 0.001488 | 0.001657 | 0.001589 |
| is_stateless_test.test | RUN | 0.209305 | 0.639570 | 1.079402 | 0.001577 | 0.001398 | 0.001588 |
| is_signed_test.test | RUN | 0.140340 | 0.368524 | 0.515400 | 0.001630 | 0.001618 | 0.001575 |
| is_scoped_enum_test.test | RUN | 0.135288 | 0.324811 | 0.421790 | 0.001404 | 0.001630 | 0.001572 |
| is_scalar_test.test | RUN | 0.182139 | 0.573354 | 0.957649 | 0.001489 | 0.001629 | 0.001361 |
| is_same_test.test | RUN | 0.136474 | 0.351156 | 0.477473 | 0.001606 | 0.001781 | 0.001522 |
| is_rvalue_reference_test.test | RUN | 0.143968 | 0.390659 | 0.558134 | 0.001498 | 0.001365 | 0.001424 |
| is_reference_test.test | RUN | 0.145069 | 0.381795 | 0.567334 | 0.001402 | 0.001725 | 0.001362 |
| is_polymorphic_test.test | RUN | 0.149272 | 0.418932 | 0.621030 | 0.001540 | 0.001486 | 0.001573 |
| is_pointer_test.test | RUN | 0.141846 | 0.396210 | 0.593288 | 0.001709 | 0.001526 | 0.001404 |
| is_pod_test.test | RUN | 0.192686 | 0.667519 | 1.113369 | 0.001341 | 0.001657 | 0.001661 |
| is_object_test.test | RUN | 0.132788 | 0.332583 | 0.452067 | 0.001528 | 0.001621 | 0.001383 |
| is_nothrow_swappable_test.test | RUN | 0.194391 | 0.616258 | 1.035429 | 0.001645 | 0.001353 | 0.001525 |
| is_nothrow_move_constructible_test.test | RUN | 0.188700 | 0.640508 | 1.067920 | 0.001359 | 0.001476 | 0.001275 |
| is_nothrow_move_assignable_test.test | RUN | 0.193976 | 0.637095 | 1.069983 | 0.001321 | 0.001561 | 0.001419 |
| is_noncopyable_test.test | RUN | 0.136780 | 0.344330 | 0.475063 | 0.001546 | 0.001378 | 0.001492 |
| is_member_pointer_test.test | RUN | 0.137462 | 0.351724 | 0.474724 | 0.001580 | 0.001512 | 0.001538 |
| is_member_obj_test.test | RUN | 0.136208 | 0.355689 | 0.485560 | 0.001129 | 0.001526 | 0.001650 |
| is_member_func_test.test | RUN | 0.142679 | 0.367891 | 0.524928 | 0.001481 | 0.001464 | 0.001477 |
| is_lvalue_reference_test.test | RUN | 0.144916 | 0.386968 | 0.575894 | 0.001414 | 0.001654 | 0.001534 |
| is_list_constructible_test.test | RUN | 0.166287 | 0.463152 | 0.640588 | 0.001539 | 0.001414 | 0.001562 |
| is_integral_test.test | RUN | 0.174865 | 0.553240 | 0.892813 | 0.001721 | 0.001434 | 0.001530 |
| is_fundamental_test.test | RUN | 0.178825 | 0.569216 | 0.938908 | 0.001441 | 0.001313 | 0.001525 |
| is_function_test.test | RUN | 0.141006 | 0.369495 | 0.516860 | 0.001595 | 0.001436 | 0.001570 |
| is_floating_point_test.test | RUN | 0.146893 | 0.395154 | 0.581750 | 0.001579 | 0.001767 | 0.001494 |
| is_float_test.test | RUN | 0.144249 | 0.400545 | 0.575314 | 0.001664 | 0.001490 | 0.001545 |
| is_final_test.test | RUN | 0.147260 | 0.407154 | 0.589869 | 0.001552 | 0.001342 | 0.001259 |
| is_enum_test.test | RUN | 0.131353 | 0.336808 | 0.454014 | 0.001531 | 0.001482 | 0.001402 |
| is_empty_test.test | RUN | 0.142350 | 0.371925 | 0.526499 | 0.001708 | 0.001385 | 0.001552 |
| is_detected_test.test | RUN | 0.128672 | 0.319339 | 0.411651 | 0.001539 | 0.001435 | 0.001551 |
| is_detected_exact_test.test | RUN | 0.129583 | 0.315720 | 0.412338 | 0.001642 | 0.001470 | 0.001555 |
| is_destructible_test.test | RUN | 0.190438 | 0.619252 | 1.042944 | 0.001581 | 0.001714 | 0.001500 |
| is_default_constr_test.test | RUN | 0.188820 | 0.647444 | 1.062334 | 0.001590 | 0.001696 | 0.001535 |
| is_copy_constructible_test.test | RUN | 0.200790 | 0.678931 | 1.141979 | 0.001676 | 0.001538 | 0.001420 |
| is_copy_assignable_test.test | RUN | 0.205048 | 0.660281 | 1.130833 | 0.001435 | 0.001418 | 0.001549 |
| is_convertible_test.test | RUN | 0.192850 | 0.594086 | 0.925152 | 0.001430 | 0.001700 | 0.001371 |
| is_constructible_test.test | RUN | 0.155690 | 0.429494 | 0.649007 | 0.001449 | 0.001452 | 0.001448 |
| is_const_test.test | RUN | 0.140559 | 0.377510 | 0.525540 | 0.001535 | 0.001374 | 0.001563 |
| is_compound_test.test | RUN | 0.133559 | 0.316502 | 0.430663 | 0.001570 | 0.001678 | 0.001534 |
| is_complex_test.test | RUN | 0.175784 | 0.426415 | 0.590113 | 0.001240 | 0.001711 | 0.001571 |
| is_complete_test.test | RUN | 0.154929 | 0.447300 | 0.675667 | 0.001590 | 0.001506 | 0.001439 |
| is_class_test.test | RUN | 0.143652 | 0.386163 | 0.569670 | 0.001456 | 0.001377 | 0.001275 |
| is_bounded_array_test.test | RUN | 0.136540 | 0.346967 | 0.474871 | 0.001655 | 0.001486 | 0.001427 |
| is_base_of_test.test | RUN | 0.141101 | 0.387795 | 0.556340 | 0.001443 | 0.001666 | 0.001471 |
| is_base_and_derived_test.test | RUN | 0.141180 | 0.380762 | 0.539978 | 0.001610 | 0.001582 | 0.001573 |
| is_assignable_test.test | RUN | 0.176418 | 0.545474 | 0.862697 | 0.001363 | 0.001613 | 0.001492 |
| is_array_test.test | RUN | 0.140613 | 0.374794 | 0.528791 | 0.001311 | 0.001464 | 0.001284 |
| is_arithmetic_test.test | RUN | 0.175304 | 0.552371 | 0.911893 | 0.001595 | 0.001691 | 0.001522 |
| is_abstract_test.test | RUN | 0.332118 | 1.484349 | 3.074513 | 0.001531 | 0.001698 | 0.001571 |
| integral_constant_test.test | RUN | 0.019168 | 0.055343 | 0.057343 | 0.000709 | 0.000731 | 0.001541 |
| has_virtual_destructor_test.test | RUN | 0.150161 | 0.428557 | 0.649269 | 0.001560 | 0.001686 | 0.001558 |
| has_unary_plus_test.test | RUN | 0.301387 | 1.554020 | 2.333529 | 0.001669 | 0.001673 | 0.001491 |
| has_unary_minus_test.test | RUN | 0.301032 | 1.599586 | 2.306732 | 0.001384 | 0.001634 | 0.001560 |
| has_trivial_move_constructor_test.test | RUN | 0.201879 | 0.657746 | 1.091653 | 0.001485 | 0.001560 | 0.001608 |
| has_trivial_move_assign_test.test | RUN | 0.197173 | 0.624546 | 1.059358 | 0.001560 | 0.001723 | 0.001594 |
| has_trivial_destructor_test.test | RUN | 0.198264 | 0.651286 | 1.090295 | 0.001556 | 0.001599 | 0.001711 |
| has_trivial_copy_test.test | RUN | 0.205836 | 0.679448 | 1.161140 | 0.001452 | 0.001784 | 0.001709 |
| has_trivial_constr_test.test | RUN | 0.207030 | 0.710053 | 1.168647 | 0.001422 | 0.001672 | 0.001668 |
| has_trivial_assign_test.test | RUN | 0.203949 | 0.693853 | 1.147238 | 0.001547 | 0.001712 | 0.001661 |
| has_right_shift_test.test | RUN | 0.323282 | 1.262316 | 2.500075 | 0.001640 | 0.001572 | 0.001565 |
| has_right_shift_assign_test.test | RUN | 0.302676 | 1.191863 | 2.345801 | 0.001424 | 0.001708 | 0.001553 |
| has_prefix_classes3_test.test | RUN | 0.215269 | 0.726192 | 1.187707 | 0.001640 | 0.001608 | 0.001583 |
| has_prefix_classes2_test.test | RUN | 0.215077 | 0.713023 | 1.169845 | 0.001368 | 0.001662 | 0.001578 |
| has_prefix_classes1_test.test | RUN | 0.216671 | 0.707331 | 1.161656 | 0.001403 | 0.001685 | 0.001542 |
| has_prefix_classes0_test.test | RUN | 0.217289 | 0.718297 | 1.147009 | 0.001506 | 0.001715 | 0.001600 |
| has_pre_increment_test.test | RUN | 0.303550 | 1.616489 | 2.301440 | 0.001547 | 0.001724 | 0.001564 |
| has_pre_decrement_test.test | RUN | 0.304478 | 1.582981 | 2.296301 | 0.001512 | 0.001466 | 0.001532 |
| has_postfix_classes3_test.test | RUN | 0.215060 | 0.702354 | 1.172719 | 0.001433 | 0.001692 | 0.001598 |
| has_postfix_classes2_test.test | RUN | 0.216483 | 0.689377 | 1.175788 | 0.001458 | 0.001647 | 0.001347 |
| has_postfix_classes1_test.test | RUN | 0.218284 | 0.711707 | 1.175375 | 0.001511 | 0.001612 | 0.001545 |
| has_postfix_classes0_test.test | RUN | 0.214635 | 0.713533 | 1.177437 | 0.001611 | 0.001615 | 0.001604 |
| has_post_increment_test.test | RUN | 0.304172 | 1.651051 | 2.350643 | 0.001380 | 0.001618 | 0.001650 |
| has_post_decrement_test.test | RUN | 0.303074 | 1.646300 | 2.328613 | 0.001328 | 0.001383 | 0.001562 |
| has_plus_test.test | RUN | 0.308369 | 1.212442 | 2.317246 | 0.001636 | 0.001580 | 0.001560 |
| has_plus_assign_test.test | RUN | 0.314765 | 1.218745 | 2.337349 | 0.001553 | 0.001642 | 0.001510 |
| has_operator_new_test.test | RUN | 0.203165 | 0.625084 | 1.054196 | 0.001646 | 0.001688 | 0.001584 |
| has_nothrow_destructor_test.test | RUN | 0.207157 | 0.689752 | 1.155934 | 0.001402 | 0.001513 | 0.001627 |
| has_nothrow_copy_test.test | RUN | 0.200070 | 0.655312 | 1.099125 | 0.001582 | 0.001561 | 0.001512 |
| has_nothrow_constr_test.test | RUN | 0.194837 | 0.637615 | 1.064876 | 0.001480 | 0.001676 | 0.001556 |
| has_nothrow_assign_test.test | RUN | 0.195484 | 0.634471 | 1.079751 | 0.001418 | 0.001634 | 0.001553 |
| has_not_equal_to_test.test | RUN | 0.308432 | 1.543958 | 2.382312 | 0.001476 | 0.001491 | 0.001534 |
| has_negate_test.test | RUN | 0.298060 | 1.148706 | 2.234466 | 0.001530 | 0.001593 | 0.001676 |
| has_multiplies_test.test | RUN | 0.307293 | 1.223319 | 2.294920 | 0.001366 | 0.001351 | 0.001524 |
| has_multiplies_assign_test.test | RUN | 0.307874 | 1.204270 | 2.335289 | 0.001426 | 0.001638 | 0.001538 |
| has_modulus_test.test | RUN | 0.306429 | 1.199309 | 2.342661 | 0.001557 | 0.001516 | 0.001568 |
| has_modulus_assign_test.test | RUN | 0.308024 | 1.187421 | 2.314232 | 0.001468 | 0.001523 | 0.001588 |
| has_minus_test.test | RUN | 0.310057 | 1.199062 | 2.326776 | 0.001346 | 0.001412 | 0.001579 |
| has_minus_assign_test.test | RUN | 0.312930 | 1.204501 | 2.368348 | 0.001371 | 0.001620 | 0.001563 |
| has_logical_or_test.test | RUN | 0.306966 | 1.236996 | 2.357942 | 0.001688 | 0.001640 | 0.001622 |
| has_logical_not_test.test | RUN | 0.296824 | 1.166331 | 2.259282 | 0.001456 | 0.001309 | 0.001570 |
| has_logical_and_test.test | RUN | 0.306146 | 1.191074 | 2.341477 | 0.001608 | 0.001429 | 0.001582 |
| has_less_test.test | RUN | 0.304089 | 1.584331 | 2.355368 | 0.001608 | 0.001729 | 0.001553 |
| has_less_equal_test.test | RUN | 0.309200 | 1.556071 | 2.348626 | 0.001726 | 0.001611 | 0.001604 |
| has_left_shift_test.test | RUN | 0.338498 | 1.545912 | 2.948427 | 0.001511 | 0.001375 | 0.001341 |
| has_left_shift_assign_test.test | RUN | 0.302007 | 1.202669 | 2.326472 | 0.001614 | 0.001721 | 0.001611 |
| has_greater_test.test | RUN | 0.306806 | 1.607807 | 2.360051 | 0.001637 | 0.001626 | 0.001316 |
| has_greater_equal_test.test | RUN | 0.302796 | 1.562954 | 2.352239 | 0.001592 | 0.001655 | 0.001574 |
| has_equal_to_test.test | RUN | 0.311383 | 1.535557 | 2.353441 | 0.001600 | 0.001674 | 0.001610 |
| has_divides_test.test | RUN | 0.302667 | 1.187611 | 2.306245 | 0.001449 | 0.001663 | 0.001514 |
| has_divides_assign_test.test | RUN | 0.302556 | 1.198031 | 2.338827 | 0.001472 | 0.001635 | 0.001396 |
| has_dereference_test.test | RUN | 0.298594 | 1.159401 | 2.253326 | 0.001609 | 0.001687 | 0.001662 |
| has_complement_test.test | RUN | 0.301569 | 1.545760 | 2.314367 | 0.001534 | 0.001596 | 0.001445 |
| has_bit_xor_test.test | RUN | 0.309494 | 1.205593 | 2.309241 | 0.001458 | 0.001575 | 0.001606 |
| has_bit_xor_assign_test.test | RUN | 0.299258 | 1.201042 | 2.338175 | 0.001555 | 0.001652 | 0.001602 |
| has_bit_or_test.test | RUN | 0.304807 | 1.190122 | 2.342751 | 0.001619 | 0.001652 | 0.001550 |
| has_bit_or_assign_test.test | RUN | 0.306242 | 1.200799 | 2.313688 | 0.001544 | 0.001639 | 0.001588 |
| has_bit_and_test.test | RUN | 0.297686 | 1.170254 | 2.340976 | 0.001516 | 0.001567 | 0.001566 |
| has_bit_and_assign_test.test | RUN | 0.304922 | 1.195466 | 2.305857 | 0.001622 | 0.001696 | 0.001504 |
| has_binary_classes9_test.test | RUN | 0.329117 | 1.412408 | 2.599411 | 0.001692 | 0.001686 | 0.001577 |
| has_binary_classes8_test.test | RUN | 0.328939 | 1.444838 | 2.594288 | 0.001585 | 0.001545 | 0.001608 |
| has_binary_classes7_test.test | RUN | 0.328688 | 1.386337 | 2.588545 | 0.001441 | 0.001600 | 0.001536 |
| has_binary_classes6_test.test | RUN | 0.324571 | 1.358722 | 2.622080 | 0.001580 | 0.001589 | 0.001420 |
| has_binary_classes5_test.test | RUN | 0.323888 | 1.359281 | 2.616045 | 0.001602 | 0.001674 | 0.001560 |
| has_binary_classes4_test.test | RUN | 0.328680 | 1.398738 | 2.597720 | 0.001550 | 0.001527 | 0.001668 |
| has_binary_classes3_test.test | RUN | 0.329251 | 1.417525 | 2.600213 | 0.001568 | 0.001529 | 0.001509 |
| has_binary_classes2_test.test | RUN | 0.330590 | 1.429329 | 2.587125 | 0.001540 | 0.001672 | 0.001532 |
| has_binary_classes1_test.test | RUN | 0.325783 | 1.411640 | 2.605809 | 0.001638 | 0.001560 | 0.001558 |
| has_binary_classes0_test.test | RUN | 0.330847 | 1.440392 | 2.578827 | 0.001551 | 0.001612 | 0.001451 |
| function_traits_test.test | RUN | 0.143860 | 0.377603 | 0.536766 | 0.001586 | 0.001649 | 0.001622 |
| floating_point_promotion_test.test | RUN | 0.138284 | 0.348764 | 0.502734 | 0.001559 | 0.001385 | 0.001376 |
| extent_test.test | RUN | 0.142083 | 0.379569 | 0.530527 | 0.001656 | 0.001582 | 0.001543 |
| enable_if_test.test | RUN | 0.128884 | 0.307874 | 0.408977 | 0.001480 | 0.001411 | 0.001571 |
| disjunction_test.test | RUN | 0.130930 | 0.315644 | 0.437338 | 0.001502 | 0.001350 | 0.001567 |
| detected_test.test | RUN | 0.129037 | 0.306990 | 0.408030 | 0.001557 | 0.001528 | 0.001332 |
| detected_or_test.test | RUN | 0.131861 | 0.324050 | 0.427299 | 0.001499 | 0.001714 | 0.001572 |
| decay_test.test | RUN | 0.377002 | 1.304577 | 2.691431 | 0.001572 | 0.001140 | 0.001129 |
| cxx14_aliases_test.test | RUN | 0.212675 | 0.480714 | 0.692007 | 0.001594 | 0.001592 | 0.001323 |
| copy_reference_test.test | RUN | 0.132361 | 0.320767 | 0.436142 | 0.001346 | 0.001620 | 0.001414 |
| copy_cv_test.test | RUN | 0.139204 | 0.343522 | 0.473647 | 0.001517 | 0.001682 | 0.001551 |
| copy_cv_ref_test.test | RUN | 0.201450 | 0.596802 | 1.085617 | 0.001246 | 0.001598 | 0.001485 |
| conjunction_test.test | RUN | 0.130727 | 0.331275 | 0.438926 | 0.001430 | 0.001631 | 0.001563 |
| conditional_test.test | RUN | 0.130440 | 0.317694 | 0.422815 | 0.001472 | 0.001639 | 0.001507 |
| common_type_test.test | RUN | 0.179371 | 0.508401 | 0.860373 | 0.001543 | 0.001399 | 0.001603 |
| common_type_sfinae_test.test | RUN | 0.118751 | 0.305646 | 0.392242 | 0.001448 | 0.001422 | 0.001568 |
| common_type_sfinae2_test.test | RUN | 0.137413 | 0.322538 | 0.433487 | 0.001449 | 0.001164 | 0.001539 |
| common_type_6_test.test | RUN | 0.136306 | 0.331615 | 0.456352 | 0.001448 | 0.001598 | 0.001572 |
| common_type_5_test.test | RUN | 0.140189 | 0.322345 | 0.443691 | 0.001574 | 0.001628 | 0.001437 |
| common_type_4_test.test | RUN | 0.148708 | 0.353486 | 0.533230 | 0.001561 | 0.001414 | 0.001171 |
| common_type_3_test.test | RUN | 0.129398 | 0.292927 | 0.390960 | 0.001492 | 0.001602 | 0.001451 |
| common_type_2_test.test | RUN | 0.179483 | 0.493808 | 0.856372 | 0.001082 | 0.001600 | 0.001330 |
| alignment_of_test.test | RUN | 0.145356 | 0.396519 | 0.545791 | 0.001594 | 0.001560 | 0.001357 |
| alignment_of_a2_test.test | RUN | 0.146075 | 0.389307 | 0.539962 | 0.001454 | 0.001571 | 0.001355 |
| aligned_storage_test.test | RUN | 0.140163 | 0.387811 | 0.495116 | 0.001500 | 0.001187 | 0.001559 |
| aligned_storage_empy_test.test | RUN | 0.166071 | 0.433201 | 0.663346 | 0.001614 | 0.001634 | 0.001484 |
| aligned_storage_a2_test.test | RUN | 0.144920 | 0.373996 | 0.480594 | 0.001662 | 0.001755 | 0.001633 |
| add_volatile_test.test | RUN | 0.365224 | 1.148695 | 2.462350 | 0.001522 | 0.001585 | 0.001565 |
| add_rvalue_reference_test.test | RUN | 0.402832 | 1.303571 | 2.814859 | 0.001464 | 0.001610 | 0.001504 |
| add_reference_test.test | RUN | 0.387861 | 1.300242 | 2.810871 | 0.001467 | 0.001722 | 0.001534 |
| add_pointer_test.test | RUN | 0.242537 | 0.732824 | 1.431037 | 0.001588 | 0.001509 | 0.001549 |
| add_lvalue_reference_test.test | RUN | 0.387731 | 1.282293 | 2.845244 | 0.001616 | 0.001589 | 0.001448 |
| add_cv_test.test | RUN | 0.381502 | 1.205547 | 2.604082 | 0.001457 | 0.001556 | 0.001452 |
| add_const_test.test | RUN | 0.382062 | 1.251790 | 2.607479 | 0.001356 | 0.001661 | 0.001573 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.126283 | 0.302104 | 0.394403 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.129893 | 0.307700 | 0.408017 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.120142 | 0.287786 | 0.389892 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.122597 | 0.290817 | 0.378558 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.124880 | 0.295560 | 0.389727 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.124446 | 0.295261 | 0.377938 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.123996 | 0.295650 | 0.371901 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.122736 | 0.288328 | 0.382242 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.123552 | 0.290705 | 0.386831 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.124686 | 0.296752 | 0.389871 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.122690 | 0.286233 | 0.384406 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.124664 | 0.294440 | 0.378851 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.127619 | 0.294151 | 0.387361 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.121471 | 0.291491 | 0.388262 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.118302 | 0.296678 | 0.378625 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.124500 | 0.291999 | 0.379282 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.121638 | 0.294685 | 0.382500 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.123273 | 0.297236 | 0.391170 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.120759 | 0.294323 | 0.380456 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.124811 | 0.281871 | 0.384278 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.125058 | 0.292303 | 0.386374 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.124714 | 0.297118 | 0.385352 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.201387 | 0.643337 | 1.106665 | 0.001451 | 0.001394 | 0.001580 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.195953 | 0.645024 | 1.079868 | 0.001709 | 0.001485 | 0.001512 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.198731 | 0.654799 | 1.092407 | 0.001044 | 0.001545 | 0.001111 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.194724 | 0.639009 | 1.074619 | 0.001168 | 0.001183 | 0.001028 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.139791 | 0.440747 | 0.709750 | 0.001294 | 0.001378 | 0.001078 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 1.002×, 0.974× | 1.014× |
| clang | 1.073× | 1.082×, 1.064× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000962s | 0.000935s | 0.000917s | byte equality observed |
| add_cv_test.test | 10 | 0.000933s | 0.000942s | 0.000922s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000988s | 0.000976s | 0.000983s | byte equality observed |
| add_pointer_test.test | 10 | 0.000954s | 0.000944s | 0.000942s | byte equality observed |
| add_reference_test.test | 10 | 0.000958s | 0.000948s | 0.000954s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000950s | 0.000946s | 0.000942s | byte equality observed |
| add_volatile_test.test | 10 | 0.000958s | 0.000926s | 0.000945s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000993s | 0.001018s | 0.001028s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000969s | 0.000967s | 0.000964s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000995s | 0.001001s | 0.001012s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000981s | 0.000944s | 0.000930s | byte equality observed |
| alignment_of_test.test | 10 | 0.000972s | 0.000950s | 0.001010s | byte equality observed |
| common_type_2_test.test | 10 | 0.000939s | 0.000928s | 0.000967s | byte equality observed |
| common_type_3_test.test | 10 | 0.000963s | 0.000977s | 0.000948s | byte equality observed |
| common_type_4_test.test | 10 | 0.000945s | 0.000945s | 0.000989s | byte equality observed |
| common_type_5_test.test | 10 | 0.000927s | 0.000938s | 0.000967s | byte equality observed |
| common_type_6_test.test | 10 | 0.000974s | 0.000982s | 0.000960s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000939s | 0.000949s | 0.000971s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000948s | 0.000941s | 0.000963s | byte equality observed |
| common_type_test.test | 10 | 0.000958s | 0.000948s | 0.000957s | byte equality observed |
| conditional_test.test | 10 | 0.000940s | 0.000961s | 0.000935s | byte equality observed |
| conjunction_test.test | 10 | 0.000936s | 0.000927s | 0.000945s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000967s | 0.000972s | 0.000943s | byte equality observed |
| copy_cv_test.test | 10 | 0.000940s | 0.000975s | 0.000943s | byte equality observed |
| copy_reference_test.test | 10 | 0.000937s | 0.000935s | 0.000973s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000953s | 0.000947s | 0.000927s | byte equality observed |
| decay_test.test | 10 | 0.000952s | 0.000938s | 0.001005s | byte equality observed |
| detected_or_test.test | 10 | 0.000929s | 0.000924s | 0.000994s | byte equality observed |
| detected_test.test | 10 | 0.000940s | 0.000953s | 0.000972s | byte equality observed |
| disjunction_test.test | 10 | 0.000938s | 0.000942s | 0.000934s | byte equality observed |
| enable_if_test.test | 10 | 0.000939s | 0.000948s | 0.000970s | byte equality observed |
| extent_test.test | 10 | 0.000956s | 0.000926s | 0.000974s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000961s | 0.000945s | 0.000960s | byte equality observed |
| function_traits_test.test | 10 | 0.000949s | 0.000934s | 0.000933s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000953s | 0.000932s | 0.000980s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000945s | 0.000939s | 0.000958s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000942s | 0.000993s | 0.000953s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000933s | 0.000967s | 0.000971s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000963s | 0.000982s | 0.000954s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000944s | 0.000935s | 0.000947s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000961s | 0.000928s | 0.000952s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000941s | 0.000932s | 0.000947s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000942s | 0.000963s | 0.000974s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000964s | 0.000972s | 0.000990s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000953s | 0.000959s | 0.000957s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000932s | 0.000950s | 0.000968s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000985s | 0.000972s | 0.000940s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000938s | 0.000957s | 0.000941s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000956s | 0.000924s | 0.000963s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000939s | 0.000938s | 0.000964s | byte equality observed |
| has_complement_test.test | 10 | 0.000960s | 0.000977s | 0.000965s | byte equality observed |
| has_dereference_test.test | 10 | 0.000924s | 0.000931s | 0.000978s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000960s | 0.000946s | 0.000958s | byte equality observed |
| has_divides_test.test | 10 | 0.000960s | 0.000967s | 0.000945s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000941s | 0.000939s | 0.000981s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000948s | 0.000966s | 0.000937s | byte equality observed |
| has_greater_test.test | 10 | 0.000946s | 0.000920s | 0.000946s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000939s | 0.000955s | 0.000946s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000948s | 0.000950s | 0.000990s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000957s | 0.000955s | 0.000942s | byte equality observed |
| has_less_test.test | 10 | 0.000961s | 0.000920s | 0.000970s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000956s | 0.000940s | 0.000938s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000938s | 0.000922s | 0.000960s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000934s | 0.000919s | 0.000924s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000943s | 0.000974s | 0.000969s | byte equality observed |
| has_minus_test.test | 10 | 0.000950s | 0.000915s | 0.000964s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000963s | 0.000942s | 0.000981s | byte equality observed |
| has_modulus_test.test | 10 | 0.000957s | 0.000940s | 0.000963s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000947s | 0.000961s | 0.000971s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000952s | 0.000944s | 0.000954s | byte equality observed |
| has_negate_test.test | 10 | 0.000977s | 0.000958s | 0.000949s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000941s | 0.000946s | 0.000967s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000960s | 0.000935s | 0.000978s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000940s | 0.000951s | 0.000965s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000925s | 0.000948s | 0.000913s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000927s | 0.000963s | 0.000972s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000950s | 0.000921s | 0.000955s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000947s | 0.000964s | 0.000942s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000954s | 0.000942s | 0.000949s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000976s | 0.000926s | 0.000955s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000927s | 0.000982s | 0.000945s | byte equality observed |
| has_plus_test.test | 10 | 0.000931s | 0.000948s | 0.000946s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000956s | 0.000971s | 0.000933s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000931s | 0.000944s | 0.000939s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000977s | 0.000946s | 0.000972s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000947s | 0.000978s | 0.000943s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000958s | 0.000937s | 0.000961s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000930s | 0.000955s | 0.000914s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000947s | 0.000941s | 0.000943s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000924s | 0.000922s | 0.000952s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000933s | 0.000974s | 0.000942s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000967s | 0.000930s | 0.000951s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000927s | 0.000958s | 0.000942s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000962s | 0.000945s | 0.000951s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000930s | 0.000952s | 0.000954s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000928s | 0.000986s | 0.000933s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001018s | 0.000951s | 0.000976s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001005s | 0.001008s | 0.000966s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000978s | 0.000972s | 0.000973s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000959s | 0.000953s | 0.000932s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000932s | 0.000949s | 0.000942s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000950s | 0.000945s | 0.000944s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000950s | 0.000966s | 0.000922s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000956s | 0.000949s | 0.000917s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000972s | 0.000925s | 0.000952s | byte equality observed |
| integral_constant_test.test | 10 | 0.000434s | 0.000438s | 0.000954s | byte equality observed |
| is_abstract_test.test | 10 | 0.000964s | 0.000988s | 0.000943s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000942s | 0.000953s | 0.000922s | byte equality observed |
| is_array_test.test | 10 | 0.000938s | 0.000930s | 0.000930s | byte equality observed |
| is_assignable_test.test | 10 | 0.000934s | 0.000932s | 0.000946s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000950s | 0.000953s | 0.000942s | byte equality observed |
| is_base_of_test.test | 10 | 0.000920s | 0.000962s | 0.000935s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000955s | 0.000940s | 0.000953s | byte equality observed |
| is_class_test.test | 10 | 0.000929s | 0.000944s | 0.000920s | byte equality observed |
| is_complete_test.test | 10 | 0.000935s | 0.000934s | 0.000930s | byte equality observed |
| is_complex_test.test | 10 | 0.000946s | 0.000965s | 0.000959s | byte equality observed |
| is_compound_test.test | 10 | 0.000949s | 0.000933s | 0.000923s | byte equality observed |
| is_const_test.test | 10 | 0.000975s | 0.000962s | 0.000944s | byte equality observed |
| is_constructible_test.test | 10 | 0.000945s | 0.000933s | 0.000954s | byte equality observed |
| is_convertible_test.test | 10 | 0.000932s | 0.000935s | 0.000953s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000951s | 0.000968s | 0.000941s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000958s | 0.000945s | 0.000927s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000993s | 0.000922s | 0.000942s | byte equality observed |
| is_destructible_test.test | 10 | 0.000941s | 0.000988s | 0.000961s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000975s | 0.000976s | 0.000933s | byte equality observed |
| is_detected_test.test | 10 | 0.000938s | 0.000941s | 0.000986s | byte equality observed |
| is_empty_test.test | 10 | 0.000935s | 0.000955s | 0.000962s | byte equality observed |
| is_enum_test.test | 10 | 0.000949s | 0.000912s | 0.000951s | byte equality observed |
| is_final_test.test | 10 | 0.000934s | 0.000945s | 0.001004s | byte equality observed |
| is_float_test.test | 10 | 0.000966s | 0.000953s | 0.000944s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000939s | 0.000938s | 0.000957s | byte equality observed |
| is_function_test.test | 10 | 0.000945s | 0.000932s | 0.000947s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000960s | 0.000942s | 0.000998s | byte equality observed |
| is_integral_test.test | 10 | 0.000900s | 0.000931s | 0.001004s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000940s | 0.000917s | 0.000984s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000932s | 0.000960s | 0.001041s | byte equality observed |
| is_member_func_test.test | 10 | 0.000942s | 0.000954s | 0.000992s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000943s | 0.000936s | 0.001092s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000913s | 0.000929s | 0.001067s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000940s | 0.000928s | 0.001096s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000937s | 0.000913s | 0.001106s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000927s | 0.000906s | 0.001109s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000925s | 0.000921s | 0.001111s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000953s | 0.000972s | 0.001110s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000968s | 0.000921s | 0.001126s | byte equality observed |
| is_object_test.test | 10 | 0.000925s | 0.000960s | 0.001126s | byte equality observed |
| is_pod_test.test | 10 | 0.000960s | 0.000935s | 0.001119s | byte equality observed |
| is_pointer_test.test | 10 | 0.000924s | 0.000938s | 0.001120s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000960s | 0.000926s | 0.001136s | byte equality observed |
| is_reference_test.test | 10 | 0.000927s | 0.000942s | 0.001125s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000943s | 0.000960s | 0.001123s | byte equality observed |
| is_same_test.test | 10 | 0.000955s | 0.000924s | 0.001105s | byte equality observed |
| is_scalar_test.test | 10 | 0.000944s | 0.000960s | 0.001110s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000928s | 0.000917s | 0.001124s | byte equality observed |
| is_signed_test.test | 10 | 0.000942s | 0.000984s | 0.001104s | byte equality observed |
| is_stateless_test.test | 10 | 0.000948s | 0.000945s | 0.001116s | byte equality observed |
| is_swappable_test.test | 10 | 0.000933s | 0.000954s | 0.001130s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000978s | 0.000934s | 0.001135s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000975s | 0.001036s | 0.001123s | byte equality observed |
| is_union_test.test | 10 | 0.000929s | 0.000931s | 0.001110s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000939s | 0.000930s | 0.001125s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000925s | 0.000940s | 0.001116s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000967s | 0.000936s | 0.001118s | byte equality observed |
| is_void_test.test | 10 | 0.000933s | 0.000918s | 0.001091s | byte equality observed |
| is_volatile_test.test | 10 | 0.000929s | 0.000945s | 0.001096s | byte equality observed |
| make_signed_test.test | 10 | 0.000957s | 0.000971s | 0.001107s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000955s | 0.000934s | 0.001131s | byte equality observed |
| make_void_test.test | 10 | 0.000961s | 0.000963s | 0.001099s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000438s | 0.000440s | 0.001130s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000457s | 0.000456s | 0.001127s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000446s | 0.000463s | 0.001151s | byte equality observed |
| negation_test.test | 10 | 0.001028s | 0.000989s | 0.001115s | byte equality observed |
| promote_basic_test.test | 10 | 0.000483s | 0.000444s | 0.001126s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000461s | 0.000473s | 0.001149s | byte equality observed |
| promote_enum_test.test | 10 | 0.000468s | 0.000480s | 0.001122s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000486s | 0.000473s | 0.001122s | byte equality observed |
| rank_test.test | 10 | 0.001079s | 0.001046s | 0.001116s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001111s | 0.001047s | 0.001123s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001123s | 0.001010s | 0.001134s | byte equality observed |
| remove_const_test.test | 10 | 0.001110s | 0.001034s | 0.001139s | byte equality observed |
| remove_cv_ref_test.test | 9 | 0.001142s | 0.001012s | 0.001124s | byte equality observed |
| remove_cv_test.test | 10 | 0.001110s | 0.001061s | 0.001092s | byte equality observed |
| remove_extent_test.test | 10 | 0.001120s | 0.001029s | 0.001118s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001121s | 0.001019s | 0.001130s | byte equality observed |
| remove_reference_test.test | 9 | 0.001103s | 0.001019s | 0.001126s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001106s | 0.001012s | 0.001114s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001112s | 0.001064s | 0.001140s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001135s | 0.001081s | 0.001122s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001141s | 0.001070s | 0.001121s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001120s | 0.001082s | 0.001138s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001110s | 0.001116s | 0.001123s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001134s | 0.001104s | 0.001109s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001109s | 0.001130s | 0.001127s | byte equality observed |
| type_identity_test.test | 10 | 0.001148s | 0.001095s | 0.001128s | byte equality observed |
| type_traits_test.test | 10 | 0.000501s | 0.000497s | 0.001147s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001199s | 0.001224s | 0.001247s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
