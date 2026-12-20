# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.120446 | 0.313142 | 0.495451 | 0.001640 | 0.001684 | 0.001637 |
| type_traits_test.test | RUN | 0.168332 | 0.337635 | 0.513903 | 0.000588 | 0.000551 | 0.001544 |
| type_identity_test.test | RUN | 0.327321 | 1.186902 | 2.882199 | 0.001520 | 0.001713 | 0.001564 |
| tricky_rvalue_test.test | RUN | 0.112592 | 0.250902 | 0.391005 | 0.001600 | 0.001798 | 0.001416 |
| tricky_partial_spec_test.test | RUN | 0.159710 | 0.372246 | 0.654732 | 0.001647 | 0.001412 | 0.001470 |
| tricky_is_enum_test.test | RUN | 0.129774 | 0.247810 | 0.361059 | 0.001558 | 0.001660 | 0.001700 |
| tricky_incomplete_type_test.test | RUN | 0.186151 | 0.391135 | 0.607796 | 0.001584 | 0.001655 | 0.001554 |
| tricky_function_type_test.test | RUN | 0.147727 | 0.405602 | 0.713519 | 0.001646 | 0.001684 | 0.001565 |
| tricky_add_pointer_test.test | RUN | 0.217776 | 0.710966 | 1.652922 | 0.001652 | 0.001806 | 0.001752 |
| tricky_abstract_type_test.test | RUN | 0.114704 | 0.242109 | 0.379711 | 0.001617 | 0.001372 | 0.001350 |
| remove_volatile_test.test | RUN | 0.294452 | 0.992200 | 2.574856 | 0.001650 | 0.001626 | 0.001742 |
| remove_reference_test.test | RUN | 0.303308 | 1.055310 | 2.699039 | 0.001679 | 0.001572 | 0.001732 |
| remove_pointer_test.test | RUN | 0.318919 | 1.080134 | 2.880929 | 0.001708 | 0.001468 | 0.001694 |
| remove_extent_test.test | RUN | 0.306694 | 1.065149 | 2.733475 | 0.001717 | 0.001788 | 0.001722 |
| remove_cv_test.test | RUN | 0.306326 | 1.051209 | 2.760418 | 0.001608 | 0.002152 | 0.001710 |
| remove_cv_ref_test.test | RUN | 0.643239 | 2.492813 | 6.729664 | 0.001621 | 0.001490 | 0.001697 |
| remove_const_test.test | RUN | 0.296644 | 0.999861 | 2.637419 | 0.001715 | 0.001768 | 0.001745 |
| remove_bounds_test.test | RUN | 0.307229 | 1.069181 | 2.804983 | 0.001566 | 0.001594 | 0.001662 |
| remove_all_extents_test.test | RUN | 0.307137 | 1.047360 | 2.733198 | 0.001497 | 0.001612 | 0.001593 |
| rank_test.test | RUN | 0.110944 | 0.252718 | 0.355536 | 0.001579 | 0.001390 | 0.001587 |
| promote_mpl_test.test | RUN | 0.091126 | 0.227797 | 0.251518 | 0.000599 | 0.000731 | 0.001520 |
| promote_enum_test.test | RUN | 0.022227 | 0.055311 | 0.060360 | 0.000614 | 0.000776 | 0.001378 |
| promote_enum_msvc_bug_test.test | RUN | 0.019843 | 0.049018 | 0.051857 | 0.000612 | 0.000663 | 0.001444 |
| promote_basic_test.test | RUN | 0.025577 | 0.066919 | 0.062705 | 0.000652 | 0.000626 | 0.001336 |
| negation_test.test | RUN | 0.110717 | 0.228286 | 0.328274 | 0.001512 | 0.001350 | 0.001598 |
| mpl_interop_test3.test | RUN | 0.085315 | 0.220019 | 0.254899 | 0.000577 | 0.000648 | 0.001352 |
| mpl_interop_test2.test | RUN | 0.031882 | 0.064314 | 0.066543 | 0.000590 | 0.000664 | 0.001308 |
| mpl_interop_test1.test | RUN | 0.017324 | 0.040669 | 0.046759 | 0.000599 | 0.000794 | 0.001375 |
| make_void_test.test | RUN | 0.111812 | 0.259911 | 0.406347 | 0.001542 | 0.001760 | 0.001759 |
| make_unsigned_test.test | RUN | 0.131957 | 0.338557 | 0.578490 | 0.001465 | 0.001507 | 0.001541 |
| make_signed_test.test | RUN | 0.132434 | 0.343991 | 0.540161 | 0.001304 | 0.001471 | 0.001596 |
| is_volatile_test.test | RUN | 0.116781 | 0.284984 | 0.454971 | 0.001564 | 0.001617 | 0.001686 |
| is_void_test.test | RUN | 0.113202 | 0.264580 | 0.415708 | 0.001703 | 0.001759 | 0.001676 |
| is_virtual_base_of_test.test | RUN | 0.135816 | 0.341329 | 0.521159 | 0.001618 | 0.001461 | 0.001790 |
| is_unsigned_test.test | RUN | 0.120996 | 0.276556 | 0.413848 | 0.001485 | 0.001719 | 0.001480 |
| is_unscoped_enum_test.test | RUN | 0.110455 | 0.258856 | 0.328196 | 0.001345 | 0.001261 | 0.001464 |
| is_union_test.test | RUN | 0.123427 | 0.317270 | 0.547202 | 0.001519 | 0.001521 | 0.001475 |
| is_unbounded_array_test.test | RUN | 0.115001 | 0.266297 | 0.427243 | 0.001685 | 0.001583 | 0.001387 |
| is_trivially_copyable_test.test | RUN | 0.183333 | 0.554245 | 1.071184 | 0.001630 | 0.001774 | 0.001853 |
| is_swappable_test.test | RUN | 0.152784 | 0.429414 | 0.814908 | 0.001546 | 0.001692 | 0.001490 |
| is_stateless_test.test | RUN | 0.172836 | 0.491904 | 0.902743 | 0.001514 | 0.001718 | 0.001552 |
| is_signed_test.test | RUN | 0.116389 | 0.290535 | 0.446369 | 0.001691 | 0.001768 | 0.001701 |
| is_scoped_enum_test.test | RUN | 0.110432 | 0.245279 | 0.359109 | 0.001523 | 0.001617 | 0.001802 |
| is_scalar_test.test | RUN | 0.151516 | 0.459873 | 0.760426 | 0.001564 | 0.001478 | 0.001338 |
| is_same_test.test | RUN | 0.113398 | 0.279494 | 0.367035 | 0.001565 | 0.001525 | 0.001735 |
| is_rvalue_reference_test.test | RUN | 0.119014 | 0.299982 | 0.461838 | 0.001324 | 0.001542 | 0.001759 |
| is_reference_test.test | RUN | 0.121595 | 0.305424 | 0.511239 | 0.001482 | 0.001634 | 0.001460 |
| is_polymorphic_test.test | RUN | 0.124787 | 0.317018 | 0.515198 | 0.001556 | 0.001661 | 0.001790 |
| is_pointer_test.test | RUN | 0.121359 | 0.307196 | 0.510316 | 0.001670 | 0.001565 | 0.001662 |
| is_pod_test.test | RUN | 0.162596 | 0.506097 | 0.945740 | 0.001438 | 0.001613 | 0.001739 |
| is_object_test.test | RUN | 0.115245 | 0.271005 | 0.374168 | 0.001402 | 0.001612 | 0.001726 |
| is_nothrow_swappable_test.test | RUN | 0.160470 | 0.456675 | 0.876111 | 0.001594 | 0.001582 | 0.001721 |
| is_nothrow_move_constructible_test.test | RUN | 0.157007 | 0.472344 | 0.892082 | 0.001328 | 0.001529 | 0.001385 |
| is_nothrow_move_assignable_test.test | RUN | 0.158101 | 0.489623 | 0.904928 | 0.001493 | 0.001700 | 0.001484 |
| is_noncopyable_test.test | RUN | 0.113780 | 0.272778 | 0.392071 | 0.001642 | 0.001527 | 0.001614 |
| is_member_pointer_test.test | RUN | 0.116578 | 0.269183 | 0.396694 | 0.001545 | 0.001659 | 0.001676 |
| is_member_obj_test.test | RUN | 0.115840 | 0.264477 | 0.419088 | 0.001705 | 0.001277 | 0.001375 |
| is_member_func_test.test | RUN | 0.119409 | 0.289481 | 0.446489 | 0.001415 | 0.001600 | 0.001730 |
| is_lvalue_reference_test.test | RUN | 0.126014 | 0.304424 | 0.499246 | 0.001549 | 0.001594 | 0.001623 |
| is_list_constructible_test.test | RUN | 0.138570 | 0.349301 | 0.538164 | 0.001630 | 0.001775 | 0.001746 |
| is_integral_test.test | RUN | 0.144250 | 0.416866 | 0.775790 | 0.001501 | 0.001458 | 0.001625 |
| is_fundamental_test.test | RUN | 0.144672 | 0.440386 | 0.797784 | 0.001608 | 0.001615 | 0.001788 |
| is_function_test.test | RUN | 0.118178 | 0.293273 | 0.428969 | 0.001451 | 0.001658 | 0.001532 |
| is_floating_point_test.test | RUN | 0.120423 | 0.302030 | 0.478075 | 0.001528 | 0.001540 | 0.001605 |
| is_float_test.test | RUN | 0.120973 | 0.307335 | 0.487444 | 0.001562 | 0.001642 | 0.001790 |
| is_final_test.test | RUN | 0.122463 | 0.305517 | 0.503560 | 0.001455 | 0.001584 | 0.001496 |
| is_enum_test.test | RUN | 0.112574 | 0.264978 | 0.396491 | 0.001352 | 0.001470 | 0.001217 |
| is_empty_test.test | RUN | 0.118995 | 0.283063 | 0.436861 | 0.001564 | 0.001505 | 0.001696 |
| is_detected_test.test | RUN | 0.109504 | 0.241976 | 0.339981 | 0.001478 | 0.001532 | 0.001700 |
| is_detected_exact_test.test | RUN | 0.109473 | 0.245393 | 0.366552 | 0.001188 | 0.001487 | 0.001694 |
| is_destructible_test.test | RUN | 0.155904 | 0.475653 | 0.885478 | 0.001474 | 0.001784 | 0.001737 |
| is_default_constr_test.test | RUN | 0.158958 | 0.505907 | 0.902631 | 0.001583 | 0.001813 | 0.001680 |
| is_copy_constructible_test.test | RUN | 0.165563 | 0.514003 | 0.962993 | 0.001608 | 0.001553 | 0.001688 |
| is_copy_assignable_test.test | RUN | 0.166489 | 0.495047 | 0.937746 | 0.001363 | 0.001541 | 0.001556 |
| is_convertible_test.test | RUN | 0.160567 | 0.444588 | 0.778433 | 0.001486 | 0.001781 | 0.001772 |
| is_constructible_test.test | RUN | 0.133147 | 0.328918 | 0.516365 | 0.001537 | 0.001350 | 0.001552 |
| is_const_test.test | RUN | 0.117775 | 0.287787 | 0.454785 | 0.001667 | 0.001600 | 0.001753 |
| is_compound_test.test | RUN | 0.109681 | 0.247135 | 0.330616 | 0.001561 | 0.001478 | 0.001806 |
| is_complex_test.test | RUN | 0.148232 | 0.333760 | 0.492521 | 0.001634 | 0.001777 | 0.001569 |
| is_complete_test.test | RUN | 0.130395 | 0.343594 | 0.584876 | 0.001579 | 0.001437 | 0.001502 |
| is_class_test.test | RUN | 0.121054 | 0.294425 | 0.492836 | 0.001570 | 0.001732 | 0.001394 |
| is_bounded_array_test.test | RUN | 0.115501 | 0.272744 | 0.391736 | 0.001626 | 0.001525 | 0.001385 |
| is_base_of_test.test | RUN | 0.121594 | 0.293624 | 0.456456 | 0.001704 | 0.001755 | 0.001696 |
| is_base_and_derived_test.test | RUN | 0.118346 | 0.291228 | 0.464472 | 0.001540 | 0.001586 | 0.001404 |
| is_assignable_test.test | RUN | 0.146921 | 0.404384 | 0.733229 | 0.001634 | 0.001686 | 0.001660 |
| is_array_test.test | RUN | 0.118903 | 0.277399 | 0.453532 | 0.001618 | 0.001644 | 0.001519 |
| is_arithmetic_test.test | RUN | 0.146484 | 0.419706 | 0.749535 | 0.001572 | 0.001657 | 0.001768 |
| is_abstract_test.test | RUN | 0.265072 | 1.145659 | 2.557823 | 0.001485 | 0.001668 | 0.001711 |
| integral_constant_test.test | RUN | 0.017009 | 0.046035 | 0.054060 | 0.000681 | 0.000772 | 0.001532 |
| has_virtual_destructor_test.test | RUN | 0.129101 | 0.291990 | 0.517809 | 0.001682 | 0.001765 | 0.001724 |
| has_unary_plus_test.test | RUN | 0.250686 | 1.213180 | 2.001177 | 0.001696 | 0.001598 | 0.001583 |
| has_unary_minus_test.test | RUN | 0.242749 | 1.234489 | 1.913570 | 0.001474 | 0.001568 | 0.001695 |
| has_trivial_move_constructor_test.test | RUN | 0.166832 | 0.501472 | 0.963061 | 0.001672 | 0.001752 | 0.001725 |
| has_trivial_move_assign_test.test | RUN | 0.157939 | 0.467541 | 0.884702 | 0.001664 | 0.001666 | 0.001733 |
| has_trivial_destructor_test.test | RUN | 0.167369 | 0.471862 | 0.936264 | 0.001687 | 0.001319 | 0.001662 |
| has_trivial_copy_test.test | RUN | 0.171252 | 0.529963 | 0.969109 | 0.001733 | 0.001662 | 0.001814 |
| has_trivial_constr_test.test | RUN | 0.170355 | 0.527281 | 0.963635 | 0.001538 | 0.001710 | 0.001880 |
| has_trivial_assign_test.test | RUN | 0.162576 | 0.534053 | 1.008897 | 0.001844 | 0.001895 | 0.001796 |
| has_right_shift_test.test | RUN | 0.253130 | 0.961005 | 2.092624 | 0.001591 | 0.001564 | 0.001462 |
| has_right_shift_assign_test.test | RUN | 0.243949 | 0.940811 | 1.924410 | 0.001490 | 0.001740 | 0.001382 |
| has_prefix_classes3_test.test | RUN | 0.179258 | 0.514846 | 1.036830 | 0.001468 | 0.001705 | 0.001726 |
| has_prefix_classes2_test.test | RUN | 0.175015 | 0.534392 | 1.026126 | 0.001521 | 0.001819 | 0.001655 |
| has_prefix_classes1_test.test | RUN | 0.178881 | 0.528129 | 0.986274 | 0.001601 | 0.001683 | 0.001692 |
| has_prefix_classes0_test.test | RUN | 0.180091 | 0.536639 | 0.992675 | 0.001483 | 0.001798 | 0.001744 |
| has_pre_increment_test.test | RUN | 0.243583 | 1.244867 | 1.990308 | 0.001540 | 0.001722 | 0.001547 |
| has_pre_decrement_test.test | RUN | 0.240732 | 1.245046 | 1.985583 | 0.001568 | 0.001830 | 0.001454 |
| has_postfix_classes3_test.test | RUN | 0.174187 | 0.538467 | 0.993420 | 0.001482 | 0.001540 | 0.001750 |
| has_postfix_classes2_test.test | RUN | 0.176878 | 0.539414 | 0.978742 | 0.001530 | 0.001598 | 0.001608 |
| has_postfix_classes1_test.test | RUN | 0.177293 | 0.515096 | 1.003189 | 0.001634 | 0.001814 | 0.001792 |
| has_postfix_classes0_test.test | RUN | 0.181061 | 0.547631 | 1.041115 | 0.001794 | 0.001731 | 0.001734 |
| has_post_increment_test.test | RUN | 0.247702 | 1.272257 | 1.958872 | 0.001578 | 0.001636 | 0.001744 |
| has_post_decrement_test.test | RUN | 0.242782 | 1.252394 | 1.978618 | 0.001498 | 0.001491 | 0.001568 |
| has_plus_test.test | RUN | 0.237287 | 0.911020 | 1.975007 | 0.001527 | 0.001772 | 0.001726 |
| has_plus_assign_test.test | RUN | 0.252077 | 0.903843 | 1.921673 | 0.001732 | 0.001771 | 0.001603 |
| has_operator_new_test.test | RUN | 0.166686 | 0.478817 | 0.855855 | 0.001643 | 0.001641 | 0.001692 |
| has_nothrow_destructor_test.test | RUN | 0.171490 | 0.520463 | 0.983610 | 0.001563 | 0.001519 | 0.001504 |
| has_nothrow_copy_test.test | RUN | 0.165078 | 0.507203 | 0.921027 | 0.001515 | 0.001573 | 0.001695 |
| has_nothrow_constr_test.test | RUN | 0.164261 | 0.495234 | 0.928095 | 0.001671 | 0.001670 | 0.001626 |
| has_nothrow_assign_test.test | RUN | 0.157931 | 0.494322 | 0.880345 | 0.001659 | 0.001850 | 0.001726 |
| has_not_equal_to_test.test | RUN | 0.243376 | 1.210790 | 2.006544 | 0.001650 | 0.001679 | 0.001971 |
| has_negate_test.test | RUN | 0.243115 | 0.905490 | 1.915552 | 0.001539 | 0.001632 | 0.001695 |
| has_multiplies_test.test | RUN | 0.249622 | 0.916515 | 1.940841 | 0.001621 | 0.001542 | 0.001524 |
| has_multiplies_assign_test.test | RUN | 0.250922 | 0.905317 | 1.994048 | 0.001561 | 0.001759 | 0.001702 |
| has_modulus_test.test | RUN | 0.246688 | 0.892473 | 1.926782 | 0.001492 | 0.001783 | 0.001732 |
| has_modulus_assign_test.test | RUN | 0.240312 | 0.934670 | 1.937650 | 0.001526 | 0.001518 | 0.001719 |
| has_minus_test.test | RUN | 0.244518 | 0.913537 | 1.958234 | 0.001820 | 0.001680 | 0.001692 |
| has_minus_assign_test.test | RUN | 0.246506 | 0.905594 | 1.952612 | 0.001597 | 0.001743 | 0.001733 |
| has_logical_or_test.test | RUN | 0.245218 | 0.916638 | 1.952221 | 0.001581 | 0.001660 | 0.001675 |
| has_logical_not_test.test | RUN | 0.235482 | 0.910921 | 1.908342 | 0.001444 | 0.001470 | 0.001640 |
| has_logical_and_test.test | RUN | 0.249217 | 0.913207 | 1.955667 | 0.001766 | 0.001710 | 0.001690 |
| has_less_test.test | RUN | 0.241214 | 1.225135 | 1.955907 | 0.001618 | 0.001718 | 0.001706 |
| has_less_equal_test.test | RUN | 0.244260 | 1.183571 | 1.962757 | 0.001554 | 0.001771 | 0.001720 |
| has_left_shift_test.test | RUN | 0.268131 | 1.160051 | 2.452117 | 0.001563 | 0.001680 | 0.001732 |
| has_left_shift_assign_test.test | RUN | 0.237060 | 0.893145 | 1.939523 | 0.001719 | 0.001638 | 0.001492 |
| has_greater_test.test | RUN | 0.247765 | 1.225737 | 2.003118 | 0.001754 | 0.001760 | 0.001476 |
| has_greater_equal_test.test | RUN | 0.245580 | 1.278786 | 1.928484 | 0.001602 | 0.001610 | 0.001712 |
| has_equal_to_test.test | RUN | 0.243823 | 1.265600 | 2.007694 | 0.001586 | 0.001477 | 0.001441 |
| has_divides_test.test | RUN | 0.245687 | 0.884404 | 1.937632 | 0.001714 | 0.001748 | 0.001495 |
| has_divides_assign_test.test | RUN | 0.249360 | 0.908920 | 1.990224 | 0.001665 | 0.001818 | 0.001724 |
| has_dereference_test.test | RUN | 0.242313 | 0.884157 | 1.875386 | 0.001694 | 0.001638 | 0.001688 |
| has_complement_test.test | RUN | 0.241875 | 1.251747 | 1.979305 | 0.001467 | 0.001793 | 0.001329 |
| has_bit_xor_test.test | RUN | 0.245455 | 0.891183 | 1.948553 | 0.001766 | 0.001676 | 0.001484 |
| has_bit_xor_assign_test.test | RUN | 0.243828 | 0.910487 | 1.993068 | 0.001974 | 0.001598 | 0.001662 |
| has_bit_or_test.test | RUN | 0.247560 | 0.869681 | 1.930882 | 0.001722 | 0.001744 | 0.001694 |
| has_bit_or_assign_test.test | RUN | 0.249874 | 0.923235 | 1.991511 | 0.001632 | 0.001812 | 0.001547 |
| has_bit_and_test.test | RUN | 0.248503 | 0.890287 | 1.924903 | 0.002274 | 0.001773 | 0.001631 |
| has_bit_and_assign_test.test | RUN | 0.257726 | 0.935859 | 1.974566 | 0.001615 | 0.001752 | 0.001775 |
| has_binary_classes9_test.test | RUN | 0.266512 | 1.055374 | 2.160670 | 0.001617 | 0.001801 | 0.001682 |
| has_binary_classes8_test.test | RUN | 0.266885 | 1.094840 | 2.127937 | 0.001489 | 0.001616 | 0.001752 |
| has_binary_classes7_test.test | RUN | 0.267768 | 1.050223 | 2.216926 | 0.001662 | 0.001470 | 0.001632 |
| has_binary_classes6_test.test | RUN | 0.260501 | 1.075353 | 2.206887 | 0.001675 | 0.001726 | 0.001415 |
| has_binary_classes5_test.test | RUN | 0.258019 | 1.033006 | 2.160085 | 0.001574 | 0.001800 | 0.001752 |
| has_binary_classes4_test.test | RUN | 0.272662 | 1.070078 | 2.138340 | 0.001724 | 0.001841 | 0.001686 |
| has_binary_classes3_test.test | RUN | 0.263533 | 1.071519 | 2.201154 | 0.001787 | 0.001842 | 0.001700 |
| has_binary_classes2_test.test | RUN | 0.265685 | 1.089505 | 2.191419 | 0.001737 | 0.001744 | 0.001476 |
| has_binary_classes1_test.test | RUN | 0.264978 | 1.064436 | 2.080048 | 0.001784 | 0.001861 | 0.001704 |
| has_binary_classes0_test.test | RUN | 0.269002 | 1.088886 | 2.134265 | 0.001740 | 0.001561 | 0.001734 |
| function_traits_test.test | RUN | 0.119148 | 0.279356 | 0.481870 | 0.001541 | 0.001623 | 0.001495 |
| floating_point_promotion_test.test | RUN | 0.116951 | 0.274332 | 0.433639 | 0.001632 | 0.001808 | 0.001555 |
| extent_test.test | RUN | 0.120212 | 0.273145 | 0.413532 | 0.001651 | 0.001590 | 0.001536 |
| enable_if_test.test | RUN | 0.110492 | 0.239616 | 0.356080 | 0.001681 | 0.001627 | 0.001588 |
| disjunction_test.test | RUN | 0.108725 | 0.251221 | 0.343174 | 0.001578 | 0.001669 | 0.001699 |
| detected_test.test | RUN | 0.110880 | 0.239749 | 0.319113 | 0.001724 | 0.001557 | 0.001848 |
| detected_or_test.test | RUN | 0.113727 | 0.255986 | 0.385110 | 0.001591 | 0.001628 | 0.001547 |
| decay_test.test | RUN | 0.296079 | 0.973718 | 2.298893 | 0.001578 | 0.001708 | 0.001676 |
| cxx14_aliases_test.test | RUN | 0.186961 | 0.373972 | 0.562050 | 0.001596 | 0.001533 | 0.001530 |
| copy_reference_test.test | RUN | 0.113739 | 0.244582 | 0.384256 | 0.001739 | 0.001616 | 0.001704 |
| copy_cv_test.test | RUN | 0.114789 | 0.262252 | 0.401665 | 0.001768 | 0.001536 | 0.001712 |
| copy_cv_ref_test.test | RUN | 0.165382 | 0.451447 | 0.971215 | 0.001787 | 0.001532 | 0.001638 |
| conjunction_test.test | RUN | 0.115783 | 0.245352 | 0.367858 | 0.001231 | 0.001668 | 0.001428 |
| conditional_test.test | RUN | 0.111628 | 0.258712 | 0.354250 | 0.001752 | 0.001574 | 0.001524 |
| common_type_test.test | RUN | 0.151088 | 0.389398 | 0.713838 | 0.001783 | 0.001620 | 0.001502 |
| common_type_sfinae_test.test | RUN | 0.110146 | 0.243099 | 0.354922 | 0.001327 | 0.001776 | 0.001715 |
| common_type_sfinae2_test.test | RUN | 0.112612 | 0.246208 | 0.374047 | 0.001398 | 0.001499 | 0.001557 |
| common_type_6_test.test | RUN | 0.120556 | 0.259988 | 0.384682 | 0.001666 | 0.001780 | 0.001687 |
| common_type_5_test.test | RUN | 0.114739 | 0.255607 | 0.399168 | 0.001628 | 0.001634 | 0.001692 |
| common_type_4_test.test | RUN | 0.125015 | 0.274511 | 0.459960 | 0.001581 | 0.001627 | 0.001506 |
| common_type_3_test.test | RUN | 0.111152 | 0.240372 | 0.328887 | 0.001587 | 0.001376 | 0.001712 |
| common_type_2_test.test | RUN | 0.149304 | 0.380574 | 0.719520 | 0.001752 | 0.001319 | 0.001358 |
| alignment_of_test.test | RUN | 0.120821 | 0.303557 | 0.464237 | 0.001558 | 0.001528 | 0.001446 |
| alignment_of_a2_test.test | RUN | 0.118806 | 0.214743 | 0.455397 | 0.001636 | 0.001642 | 0.001412 |
| aligned_storage_test.test | RUN | 0.125613 | 0.301942 | 0.422177 | 0.001758 | 0.001774 | 0.001579 |
| aligned_storage_empy_test.test | RUN | 0.139002 | 0.344593 | 0.561184 | 0.001570 | 0.001589 | 0.001397 |
| aligned_storage_a2_test.test | RUN | 0.120876 | 0.287013 | 0.429235 | 0.001754 | 0.001738 | 0.001928 |
| add_volatile_test.test | RUN | 0.263793 | 0.887211 | 2.206741 | 0.001778 | 0.001522 | 0.001740 |
| add_rvalue_reference_test.test | RUN | 0.300576 | 0.993809 | 2.501441 | 0.001733 | 0.001537 | 0.001778 |
| add_reference_test.test | RUN | 0.289035 | 0.956482 | 2.480997 | 0.001794 | 0.001748 | 0.001760 |
| add_pointer_test.test | RUN | 0.184023 | 0.518716 | 1.285930 | 0.001596 | 0.001656 | 0.001736 |
| add_lvalue_reference_test.test | RUN | 0.295999 | 0.950252 | 2.478106 | 0.001705 | 0.001761 | 0.001505 |
| add_cv_test.test | RUN | 0.277234 | 0.862971 | 2.334360 | 0.001563 | 0.001513 | 0.001542 |
| add_const_test.test | RUN | 0.275292 | 0.890910 | 2.338048 | 0.001598 | 0.001511 | 0.001632 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.107740 | 0.235537 | 0.346443 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.109613 | 0.226102 | 0.361244 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.103991 | 0.240202 | 0.336237 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.104784 | 0.249851 | 0.348794 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.107025 | 0.253202 | 0.328802 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.105680 | 0.246838 | 0.325170 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.108558 | 0.223959 | 0.299686 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.106362 | 0.225069 | 0.331365 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.103571 | 0.228387 | 0.326327 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.105374 | 0.230594 | 0.329688 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.104282 | 0.224283 | 0.324981 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.106729 | 0.224413 | 0.333978 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.106358 | 0.232942 | 0.334876 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.104744 | 0.232950 | 0.331786 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.103903 | 0.223468 | 0.332046 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.103378 | 0.225599 | 0.320179 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.103879 | 0.231282 | 0.330046 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.105529 | 0.233593 | 0.333200 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.103217 | 0.225458 | 0.320660 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.099109 | 0.232266 | 0.335309 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.105775 | 0.228513 | 0.330017 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.105812 | 0.225107 | 0.331706 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.165512 | 0.486610 | 0.956156 | 0.001578 | 0.001643 | 0.001733 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.158055 | 0.486547 | 0.936179 | 0.001539 | 0.001506 | 0.001579 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.159928 | 0.489115 | 0.901590 | 0.001472 | 0.001252 | 0.001760 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.163346 | 0.483595 | 0.927670 | 0.001256 | 0.001219 | 0.001112 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.100614 | 0.301863 | 0.582717 | 0.001280 | 0.001237 | 0.001332 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.017×, 0.995× | 1.002× |
| clang | 1.043× | 1.037×, 1.049× | 0.972× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001102s | 0.001020s | 0.001105s | byte equality observed |
| add_cv_test.test | 10 | 0.001073s | 0.001049s | 0.001111s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001118s | 0.001034s | 0.001099s | byte equality observed |
| add_pointer_test.test | 10 | 0.001111s | 0.001047s | 0.001092s | byte equality observed |
| add_reference_test.test | 10 | 0.001102s | 0.001039s | 0.001114s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001097s | 0.001040s | 0.001125s | byte equality observed |
| add_volatile_test.test | 10 | 0.001111s | 0.001052s | 0.001093s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001220s | 0.001142s | 0.001215s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001085s | 0.001059s | 0.001104s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001195s | 0.001217s | 0.001200s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001069s | 0.001087s | 0.001100s | byte equality observed |
| alignment_of_test.test | 10 | 0.001061s | 0.001096s | 0.001101s | byte equality observed |
| common_type_2_test.test | 10 | 0.001072s | 0.001117s | 0.001105s | byte equality observed |
| common_type_3_test.test | 10 | 0.001083s | 0.001086s | 0.001102s | byte equality observed |
| common_type_4_test.test | 10 | 0.001075s | 0.001108s | 0.001105s | byte equality observed |
| common_type_5_test.test | 10 | 0.001075s | 0.001105s | 0.001095s | byte equality observed |
| common_type_6_test.test | 10 | 0.001106s | 0.001098s | 0.001090s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001098s | 0.001102s | 0.001116s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001094s | 0.001087s | 0.001108s | byte equality observed |
| common_type_test.test | 10 | 0.001104s | 0.001095s | 0.001120s | byte equality observed |
| conditional_test.test | 10 | 0.001096s | 0.001110s | 0.001098s | byte equality observed |
| conjunction_test.test | 10 | 0.001097s | 0.001111s | 0.001108s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001073s | 0.001109s | 0.001107s | byte equality observed |
| copy_cv_test.test | 10 | 0.001098s | 0.001113s | 0.001094s | byte equality observed |
| copy_reference_test.test | 10 | 0.001076s | 0.001095s | 0.001111s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001070s | 0.001102s | 0.001100s | byte equality observed |
| decay_test.test | 10 | 0.001120s | 0.001108s | 0.001112s | byte equality observed |
| detected_or_test.test | 10 | 0.001096s | 0.001112s | 0.001114s | byte equality observed |
| detected_test.test | 10 | 0.001071s | 0.001110s | 0.001099s | byte equality observed |
| disjunction_test.test | 10 | 0.001091s | 0.001098s | 0.001117s | byte equality observed |
| enable_if_test.test | 10 | 0.001091s | 0.001096s | 0.001122s | byte equality observed |
| extent_test.test | 10 | 0.001099s | 0.001093s | 0.001112s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001097s | 0.001102s | 0.001086s | byte equality observed |
| function_traits_test.test | 10 | 0.001090s | 0.001105s | 0.001120s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001101s | 0.001103s | 0.001101s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001098s | 0.001084s | 0.001110s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001085s | 0.001096s | 0.001104s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001090s | 0.001115s | 0.001125s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001117s | 0.001085s | 0.001091s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001082s | 0.001095s | 0.001092s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001114s | 0.001113s | 0.001092s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001081s | 0.001111s | 0.001115s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001094s | 0.001095s | 0.001114s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001104s | 0.001098s | 0.001110s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001079s | 0.001092s | 0.001118s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001096s | 0.001105s | 0.001075s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001096s | 0.001115s | 0.001117s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001093s | 0.001103s | 0.001100s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001094s | 0.001092s | 0.001110s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001088s | 0.001093s | 0.001115s | byte equality observed |
| has_complement_test.test | 10 | 0.001102s | 0.001098s | 0.001087s | byte equality observed |
| has_dereference_test.test | 10 | 0.001084s | 0.001103s | 0.001097s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001121s | 0.001100s | 0.001099s | byte equality observed |
| has_divides_test.test | 10 | 0.001100s | 0.001111s | 0.001100s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001088s | 0.001101s | 0.001089s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001094s | 0.001100s | 0.001110s | byte equality observed |
| has_greater_test.test | 10 | 0.001099s | 0.001083s | 0.001099s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001103s | 0.001086s | 0.001081s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001090s | 0.001102s | 0.001113s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001092s | 0.001095s | 0.001104s | byte equality observed |
| has_less_test.test | 10 | 0.001098s | 0.001111s | 0.001073s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001099s | 0.001103s | 0.001103s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001114s | 0.001124s | 0.001091s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001109s | 0.001091s | 0.001092s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001110s | 0.001104s | 0.001101s | byte equality observed |
| has_minus_test.test | 10 | 0.001115s | 0.001108s | 0.001120s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001110s | 0.001114s | 0.001106s | byte equality observed |
| has_modulus_test.test | 10 | 0.001104s | 0.001096s | 0.001109s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001117s | 0.001109s | 0.001122s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001098s | 0.001103s | 0.001100s | byte equality observed |
| has_negate_test.test | 10 | 0.001100s | 0.001097s | 0.001103s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001122s | 0.001113s | 0.001102s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001085s | 0.001105s | 0.001081s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001104s | 0.001121s | 0.001094s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001103s | 0.001111s | 0.001128s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001112s | 0.001104s | 0.001111s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001098s | 0.001104s | 0.001117s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001095s | 0.001112s | 0.001113s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001120s | 0.001097s | 0.001093s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001094s | 0.001093s | 0.001113s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001111s | 0.001131s | 0.001096s | byte equality observed |
| has_plus_test.test | 10 | 0.001103s | 0.001108s | 0.001088s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001117s | 0.001103s | 0.001130s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001113s | 0.001106s | 0.001098s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001106s | 0.001104s | 0.001088s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001106s | 0.001113s | 0.001114s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001103s | 0.001110s | 0.001118s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001108s | 0.001095s | 0.001100s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001102s | 0.001110s | 0.001107s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001106s | 0.001111s | 0.001102s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001086s | 0.001109s | 0.001119s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001117s | 0.001105s | 0.001115s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001103s | 0.001110s | 0.001117s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001093s | 0.001087s | 0.001111s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001096s | 0.001091s | 0.001107s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001102s | 0.001096s | 0.001093s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001170s | 0.001162s | 0.001169s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001158s | 0.001156s | 0.001153s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001152s | 0.001170s | 0.001183s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001069s | 0.001082s | 0.001093s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001060s | 0.001068s | 0.001086s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001042s | 0.001083s | 0.001090s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001045s | 0.001079s | 0.001103s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001043s | 0.001115s | 0.001102s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001043s | 0.001099s | 0.001104s | byte equality observed |
| integral_constant_test.test | 10 | 0.000502s | 0.000507s | 0.001095s | byte equality observed |
| is_abstract_test.test | 10 | 0.001102s | 0.001088s | 0.001112s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001094s | 0.001094s | 0.001099s | byte equality observed |
| is_array_test.test | 10 | 0.001103s | 0.001105s | 0.001097s | byte equality observed |
| is_assignable_test.test | 10 | 0.001099s | 0.001121s | 0.001109s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001082s | 0.001086s | 0.001102s | byte equality observed |
| is_base_of_test.test | 10 | 0.001092s | 0.001102s | 0.001117s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001102s | 0.001100s | 0.001087s | byte equality observed |
| is_class_test.test | 10 | 0.001065s | 0.001085s | 0.001092s | byte equality observed |
| is_complete_test.test | 10 | 0.001080s | 0.001093s | 0.001098s | byte equality observed |
| is_complex_test.test | 10 | 0.001074s | 0.001111s | 0.001105s | byte equality observed |
| is_compound_test.test | 10 | 0.001091s | 0.001089s | 0.001094s | byte equality observed |
| is_const_test.test | 10 | 0.001103s | 0.001112s | 0.001098s | byte equality observed |
| is_constructible_test.test | 10 | 0.001102s | 0.001103s | 0.001106s | byte equality observed |
| is_convertible_test.test | 10 | 0.001092s | 0.001104s | 0.001103s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001098s | 0.001085s | 0.001110s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001089s | 0.001107s | 0.001106s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001077s | 0.001101s | 0.001105s | byte equality observed |
| is_destructible_test.test | 10 | 0.001086s | 0.001095s | 0.001105s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001097s | 0.001118s | 0.001104s | byte equality observed |
| is_detected_test.test | 10 | 0.001093s | 0.001106s | 0.001108s | byte equality observed |
| is_empty_test.test | 10 | 0.001088s | 0.001109s | 0.001094s | byte equality observed |
| is_enum_test.test | 10 | 0.001089s | 0.001105s | 0.001110s | byte equality observed |
| is_final_test.test | 10 | 0.001101s | 0.001080s | 0.001095s | byte equality observed |
| is_float_test.test | 10 | 0.001105s | 0.001110s | 0.001101s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001083s | 0.001085s | 0.001108s | byte equality observed |
| is_function_test.test | 10 | 0.001105s | 0.001115s | 0.001093s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001095s | 0.001092s | 0.001104s | byte equality observed |
| is_integral_test.test | 10 | 0.001088s | 0.001115s | 0.001093s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001097s | 0.001104s | 0.001099s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001105s | 0.001109s | 0.001096s | byte equality observed |
| is_member_func_test.test | 10 | 0.001092s | 0.001104s | 0.001085s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001096s | 0.001099s | 0.001110s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001106s | 0.001101s | 0.001114s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001113s | 0.001094s | 0.001100s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001110s | 0.001115s | 0.001112s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001107s | 0.001098s | 0.001098s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001109s | 0.001094s | 0.001106s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001095s | 0.001118s | 0.001111s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001095s | 0.001104s | 0.001098s | byte equality observed |
| is_object_test.test | 10 | 0.001095s | 0.001130s | 0.001118s | byte equality observed |
| is_pod_test.test | 10 | 0.001102s | 0.001096s | 0.001093s | byte equality observed |
| is_pointer_test.test | 10 | 0.001105s | 0.001083s | 0.001088s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001107s | 0.001105s | 0.001087s | byte equality observed |
| is_reference_test.test | 10 | 0.001099s | 0.001095s | 0.001098s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001103s | 0.001104s | 0.001101s | byte equality observed |
| is_same_test.test | 10 | 0.001095s | 0.001095s | 0.001080s | byte equality observed |
| is_scalar_test.test | 10 | 0.001096s | 0.001098s | 0.001108s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001099s | 0.001111s | 0.001086s | byte equality observed |
| is_signed_test.test | 10 | 0.001101s | 0.001106s | 0.001102s | byte equality observed |
| is_stateless_test.test | 10 | 0.001108s | 0.001113s | 0.001097s | byte equality observed |
| is_swappable_test.test | 10 | 0.001106s | 0.001104s | 0.001119s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001142s | 0.001139s | 0.001156s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001099s | 0.001089s | 0.001101s | byte equality observed |
| is_union_test.test | 10 | 0.001109s | 0.001099s | 0.001089s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001092s | 0.001100s | 0.001104s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001101s | 0.001092s | 0.001086s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001099s | 0.001100s | 0.001098s | byte equality observed |
| is_void_test.test | 10 | 0.001092s | 0.001069s | 0.001102s | byte equality observed |
| is_volatile_test.test | 10 | 0.001088s | 0.001112s | 0.001105s | byte equality observed |
| make_signed_test.test | 10 | 0.001091s | 0.001093s | 0.001080s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001096s | 0.001106s | 0.001083s | byte equality observed |
| make_void_test.test | 10 | 0.001118s | 0.001105s | 0.001090s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000501s | 0.000514s | 0.001105s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000505s | 0.000513s | 0.001082s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000509s | 0.000504s | 0.001094s | byte equality observed |
| negation_test.test | 10 | 0.001144s | 0.001123s | 0.001094s | byte equality observed |
| promote_basic_test.test | 10 | 0.000513s | 0.000509s | 0.001099s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000513s | 0.000507s | 0.001125s | byte equality observed |
| promote_enum_test.test | 10 | 0.000512s | 0.000512s | 0.001115s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000511s | 0.000510s | 0.001091s | byte equality observed |
| rank_test.test | 10 | 0.001101s | 0.001133s | 0.001103s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001116s | 0.001111s | 0.001093s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001115s | 0.001121s | 0.001088s | byte equality observed |
| remove_const_test.test | 10 | 0.001103s | 0.001124s | 0.001078s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001088s | 0.001129s | 0.001099s | byte equality observed |
| remove_cv_test.test | 10 | 0.001113s | 0.001111s | 0.001099s | byte equality observed |
| remove_extent_test.test | 10 | 0.001100s | 0.001104s | 0.001099s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001108s | 0.001122s | 0.001085s | byte equality observed |
| remove_reference_test.test | 10 | 0.001118s | 0.001105s | 0.001084s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001114s | 0.001113s | 0.001096s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001106s | 0.001093s | 0.001098s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001106s | 0.001113s | 0.001074s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001102s | 0.001111s | 0.001077s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001090s | 0.001105s | 0.001104s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001110s | 0.001113s | 0.001084s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001095s | 0.001119s | 0.001080s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001106s | 0.001127s | 0.001117s | byte equality observed |
| type_identity_test.test | 10 | 0.001121s | 0.001106s | 0.001087s | byte equality observed |
| type_traits_test.test | 10 | 0.000508s | 0.000512s | 0.001082s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001235s | 0.001224s | 0.001206s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
