# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.127241 | 0.325591 | 0.502230 | 0.001662 | 0.001588 | 0.001564 |
| type_traits_test.test | RUN | 0.169606 | 0.335140 | 0.484014 | 0.000597 | 0.000677 | 0.001463 |
| type_identity_test.test | RUN | 0.363149 | 1.171104 | 3.004660 | 0.001481 | 0.001608 | 0.001459 |
| tricky_rvalue_test.test | RUN | 0.115142 | 0.254327 | 0.392383 | 0.001657 | 0.001491 | 0.001360 |
| tricky_partial_spec_test.test | RUN | 0.136407 | 0.375178 | 0.607372 | 0.001509 | 0.001645 | 0.001524 |
| tricky_is_enum_test.test | RUN | 0.111724 | 0.240194 | 0.354975 | 0.001634 | 0.001487 | 0.001445 |
| tricky_incomplete_type_test.test | RUN | 0.183244 | 0.374904 | 0.613624 | 0.001658 | 0.001607 | 0.001602 |
| tricky_function_type_test.test | RUN | 0.148276 | 0.383027 | 0.667760 | 0.001774 | 0.001313 | 0.001404 |
| tricky_add_pointer_test.test | RUN | 0.231209 | 0.699488 | 1.685567 | 0.001746 | 0.001750 | 0.001618 |
| tricky_abstract_type_test.test | RUN | 0.115781 | 0.255653 | 0.369664 | 0.001639 | 0.001315 | 0.001555 |
| remove_volatile_test.test | RUN | 0.317449 | 1.004486 | 2.605795 | 0.001785 | 0.001646 | 0.001537 |
| remove_reference_test.test | RUN | 0.330540 | 1.005941 | 2.695805 | 0.001755 | 0.001722 | 0.001516 |
| remove_pointer_test.test | RUN | 0.349311 | 1.060648 | 2.889709 | 0.001765 | 0.001705 | 0.001365 |
| remove_extent_test.test | RUN | 0.340866 | 1.037947 | 2.737678 | 0.001757 | 0.001740 | 0.001547 |
| remove_cv_test.test | RUN | 0.332077 | 1.047426 | 2.698738 | 0.001778 | 0.001727 | 0.001590 |
| remove_cv_ref_test.test | RUN | 0.744428 | 2.458864 | 6.530816 | 0.001521 | 0.001382 | 0.001488 |
| remove_const_test.test | RUN | 0.328127 | 0.975569 | 2.562645 | 0.001574 | 0.001758 | 0.001647 |
| remove_bounds_test.test | RUN | 0.344035 | 1.029800 | 2.721499 | 0.001724 | 0.001504 | 0.001598 |
| remove_all_extents_test.test | RUN | 0.344658 | 1.060930 | 2.645988 | 0.001677 | 0.001480 | 0.001505 |
| rank_test.test | RUN | 0.115899 | 0.264836 | 0.393351 | 0.001453 | 0.001594 | 0.001639 |
| promote_mpl_test.test | RUN | 0.094201 | 0.229479 | 0.273939 | 0.000618 | 0.000744 | 0.001483 |
| promote_enum_test.test | RUN | 0.023312 | 0.060109 | 0.070071 | 0.000710 | 0.000701 | 0.001647 |
| promote_enum_msvc_bug_test.test | RUN | 0.021219 | 0.053043 | 0.056670 | 0.000604 | 0.000725 | 0.001530 |
| promote_basic_test.test | RUN | 0.025671 | 0.066665 | 0.073190 | 0.000582 | 0.000583 | 0.001602 |
| negation_test.test | RUN | 0.110859 | 0.232103 | 0.361906 | 0.001415 | 0.001460 | 0.001430 |
| mpl_interop_test3.test | RUN | 0.085766 | 0.213056 | 0.256723 | 0.000585 | 0.000617 | 0.001205 |
| mpl_interop_test2.test | RUN | 0.033886 | 0.067020 | 0.062630 | 0.000618 | 0.000694 | 0.001317 |
| mpl_interop_test1.test | RUN | 0.017361 | 0.046179 | 0.052596 | 0.000575 | 0.000712 | 0.001688 |
| make_void_test.test | RUN | 0.116733 | 0.256488 | 0.378152 | 0.001638 | 0.001672 | 0.001586 |
| make_unsigned_test.test | RUN | 0.138332 | 0.335139 | 0.583343 | 0.001237 | 0.001568 | 0.001463 |
| make_signed_test.test | RUN | 0.136842 | 0.337955 | 0.543173 | 0.001432 | 0.001340 | 0.001551 |
| is_volatile_test.test | RUN | 0.120379 | 0.294934 | 0.435331 | 0.001510 | 0.001702 | 0.001556 |
| is_void_test.test | RUN | 0.118176 | 0.264848 | 0.410441 | 0.001622 | 0.001556 | 0.001589 |
| is_virtual_base_of_test.test | RUN | 0.132656 | 0.330516 | 0.572240 | 0.001401 | 0.001544 | 0.001516 |
| is_unsigned_test.test | RUN | 0.118290 | 0.269285 | 0.413335 | 0.001232 | 0.001666 | 0.001552 |
| is_unscoped_enum_test.test | RUN | 0.114565 | 0.246600 | 0.368267 | 0.001361 | 0.001384 | 0.001434 |
| is_union_test.test | RUN | 0.127148 | 0.312183 | 0.488950 | 0.001636 | 0.001777 | 0.001501 |
| is_unbounded_array_test.test | RUN | 0.116977 | 0.266524 | 0.398359 | 0.001518 | 0.001626 | 0.001480 |
| is_trivially_copyable_test.test | RUN | 0.187831 | 0.547509 | 1.059706 | 0.001628 | 0.001750 | 0.001606 |
| is_swappable_test.test | RUN | 0.154252 | 0.418158 | 0.784000 | 0.001528 | 0.001725 | 0.001476 |
| is_stateless_test.test | RUN | 0.177464 | 0.475433 | 0.862098 | 0.001574 | 0.001710 | 0.001562 |
| is_signed_test.test | RUN | 0.122203 | 0.268269 | 0.447184 | 0.001432 | 0.001751 | 0.001607 |
| is_scoped_enum_test.test | RUN | 0.117762 | 0.257727 | 0.357638 | 0.001348 | 0.001791 | 0.001610 |
| is_scalar_test.test | RUN | 0.154229 | 0.429856 | 0.805954 | 0.001725 | 0.001501 | 0.001392 |
| is_same_test.test | RUN | 0.115312 | 0.262596 | 0.382300 | 0.001690 | 0.001616 | 0.001629 |
| is_rvalue_reference_test.test | RUN | 0.122678 | 0.294713 | 0.449718 | 0.001213 | 0.001615 | 0.001548 |
| is_reference_test.test | RUN | 0.122591 | 0.294135 | 0.469899 | 0.001493 | 0.001692 | 0.001641 |
| is_polymorphic_test.test | RUN | 0.129310 | 0.310280 | 0.507251 | 0.001515 | 0.001321 | 0.001587 |
| is_pointer_test.test | RUN | 0.124214 | 0.302308 | 0.480834 | 0.001540 | 0.001701 | 0.001612 |
| is_pod_test.test | RUN | 0.160973 | 0.501904 | 0.899267 | 0.001540 | 0.001764 | 0.001620 |
| is_object_test.test | RUN | 0.115109 | 0.270598 | 0.393267 | 0.001481 | 0.001814 | 0.001576 |
| is_nothrow_swappable_test.test | RUN | 0.164665 | 0.459121 | 0.850002 | 0.001668 | 0.001615 | 0.001609 |
| is_nothrow_move_constructible_test.test | RUN | 0.160890 | 0.465532 | 0.872802 | 0.001529 | 0.001321 | 0.001450 |
| is_nothrow_move_assignable_test.test | RUN | 0.162655 | 0.499557 | 0.884136 | 0.001453 | 0.001687 | 0.001569 |
| is_noncopyable_test.test | RUN | 0.117348 | 0.265931 | 0.404202 | 0.001395 | 0.001684 | 0.001568 |
| is_member_pointer_test.test | RUN | 0.118356 | 0.264502 | 0.398433 | 0.001563 | 0.001660 | 0.001566 |
| is_member_obj_test.test | RUN | 0.117673 | 0.265054 | 0.403381 | 0.001542 | 0.001360 | 0.001611 |
| is_member_func_test.test | RUN | 0.120089 | 0.291953 | 0.412926 | 0.001567 | 0.001555 | 0.001492 |
| is_lvalue_reference_test.test | RUN | 0.122898 | 0.303892 | 0.463397 | 0.001472 | 0.001453 | 0.001594 |
| is_list_constructible_test.test | RUN | 0.144592 | 0.351305 | 0.515730 | 0.001739 | 0.001616 | 0.001602 |
| is_integral_test.test | RUN | 0.146049 | 0.411757 | 0.750444 | 0.001340 | 0.001602 | 0.001266 |
| is_fundamental_test.test | RUN | 0.152352 | 0.429274 | 0.782338 | 0.001475 | 0.001596 | 0.001546 |
| is_function_test.test | RUN | 0.117687 | 0.289480 | 0.448304 | 0.001413 | 0.001714 | 0.001491 |
| is_floating_point_test.test | RUN | 0.124641 | 0.305344 | 0.498947 | 0.001598 | 0.001547 | 0.001601 |
| is_float_test.test | RUN | 0.122867 | 0.309916 | 0.469487 | 0.001523 | 0.001535 | 0.001453 |
| is_final_test.test | RUN | 0.125151 | 0.311546 | 0.506537 | 0.001466 | 0.001726 | 0.001487 |
| is_enum_test.test | RUN | 0.116048 | 0.264242 | 0.395452 | 0.001470 | 0.001478 | 0.001163 |
| is_empty_test.test | RUN | 0.121890 | 0.278839 | 0.410242 | 0.001655 | 0.001766 | 0.001568 |
| is_detected_test.test | RUN | 0.110498 | 0.239913 | 0.326370 | 0.001352 | 0.001615 | 0.001520 |
| is_detected_exact_test.test | RUN | 0.110334 | 0.243532 | 0.362058 | 0.001759 | 0.001775 | 0.001572 |
| is_destructible_test.test | RUN | 0.160524 | 0.470827 | 0.859970 | 0.001566 | 0.001715 | 0.001617 |
| is_default_constr_test.test | RUN | 0.166363 | 0.469701 | 0.888109 | 0.001734 | 0.001577 | 0.001581 |
| is_copy_constructible_test.test | RUN | 0.171357 | 0.527357 | 0.948943 | 0.001562 | 0.001790 | 0.001450 |
| is_copy_assignable_test.test | RUN | 0.169583 | 0.505412 | 0.945388 | 0.001502 | 0.001622 | 0.001502 |
| is_convertible_test.test | RUN | 0.164840 | 0.437197 | 0.761553 | 0.001532 | 0.001593 | 0.001609 |
| is_constructible_test.test | RUN | 0.130727 | 0.331831 | 0.519125 | 0.001672 | 0.001559 | 0.001292 |
| is_const_test.test | RUN | 0.119182 | 0.293762 | 0.424422 | 0.001530 | 0.001447 | 0.001628 |
| is_compound_test.test | RUN | 0.112707 | 0.245402 | 0.331833 | 0.001618 | 0.001750 | 0.001630 |
| is_complex_test.test | RUN | 0.151940 | 0.320382 | 0.488841 | 0.001677 | 0.001786 | 0.001447 |
| is_complete_test.test | RUN | 0.131537 | 0.342079 | 0.566992 | 0.001447 | 0.001504 | 0.001530 |
| is_class_test.test | RUN | 0.121952 | 0.307476 | 0.456281 | 0.001430 | 0.001523 | 0.001547 |
| is_bounded_array_test.test | RUN | 0.116835 | 0.261783 | 0.409153 | 0.001506 | 0.001508 | 0.001605 |
| is_base_of_test.test | RUN | 0.121418 | 0.288222 | 0.464638 | 0.001613 | 0.001733 | 0.001519 |
| is_base_and_derived_test.test | RUN | 0.120037 | 0.292671 | 0.459280 | 0.001573 | 0.001620 | 0.001558 |
| is_assignable_test.test | RUN | 0.151370 | 0.411087 | 0.706525 | 0.001620 | 0.001760 | 0.001629 |
| is_array_test.test | RUN | 0.121413 | 0.277636 | 0.424284 | 0.001451 | 0.001723 | 0.001649 |
| is_arithmetic_test.test | RUN | 0.142276 | 0.413312 | 0.717693 | 0.001626 | 0.001596 | 0.001606 |
| is_abstract_test.test | RUN | 0.277102 | 1.140465 | 2.481381 | 0.001651 | 0.001727 | 0.001535 |
| integral_constant_test.test | RUN | 0.017704 | 0.049060 | 0.052193 | 0.000817 | 0.000784 | 0.001566 |
| has_virtual_destructor_test.test | RUN | 0.127759 | 0.334853 | 0.563229 | 0.001758 | 0.001730 | 0.001576 |
| has_unary_plus_test.test | RUN | 0.249925 | 1.249083 | 1.941218 | 0.001677 | 0.001648 | 0.001582 |
| has_unary_minus_test.test | RUN | 0.253872 | 1.249916 | 1.889200 | 0.001701 | 0.001454 | 0.001564 |
| has_trivial_move_constructor_test.test | RUN | 0.174099 | 0.463616 | 0.932312 | 0.001495 | 0.001554 | 0.001561 |
| has_trivial_move_assign_test.test | RUN | 0.167261 | 0.477766 | 0.904778 | 0.001640 | 0.001625 | 0.001587 |
| has_trivial_destructor_test.test | RUN | 0.169252 | 0.482129 | 0.905871 | 0.001581 | 0.001466 | 0.001657 |
| has_trivial_copy_test.test | RUN | 0.171864 | 0.526806 | 0.953240 | 0.001802 | 0.001631 | 0.001766 |
| has_trivial_constr_test.test | RUN | 0.172059 | 0.522861 | 0.958188 | 0.001640 | 0.001714 | 0.001639 |
| has_trivial_assign_test.test | RUN | 0.174602 | 0.522723 | 0.950601 | 0.001781 | 0.001710 | 0.001738 |
| has_right_shift_test.test | RUN | 0.267227 | 0.946015 | 2.088309 | 0.001526 | 0.001822 | 0.001355 |
| has_right_shift_assign_test.test | RUN | 0.253206 | 0.911551 | 1.895008 | 0.001520 | 0.001769 | 0.001352 |
| has_prefix_classes3_test.test | RUN | 0.182733 | 0.536063 | 1.025876 | 0.001534 | 0.001742 | 0.001602 |
| has_prefix_classes2_test.test | RUN | 0.183891 | 0.515955 | 1.012017 | 0.001411 | 0.001605 | 0.001479 |
| has_prefix_classes1_test.test | RUN | 0.180972 | 0.536668 | 0.994587 | 0.001639 | 0.001656 | 0.001602 |
| has_prefix_classes0_test.test | RUN | 0.181599 | 0.536316 | 0.966998 | 0.001515 | 0.001756 | 0.001620 |
| has_pre_increment_test.test | RUN | 0.248766 | 1.272309 | 1.966796 | 0.001616 | 0.001439 | 0.001507 |
| has_pre_decrement_test.test | RUN | 0.247933 | 1.237939 | 1.960404 | 0.001686 | 0.001737 | 0.001486 |
| has_postfix_classes3_test.test | RUN | 0.179777 | 0.540749 | 0.981825 | 0.001731 | 0.001541 | 0.001640 |
| has_postfix_classes2_test.test | RUN | 0.180549 | 0.533770 | 0.965536 | 0.001446 | 0.001770 | 0.001574 |
| has_postfix_classes1_test.test | RUN | 0.182709 | 0.537220 | 1.002347 | 0.001576 | 0.001758 | 0.001556 |
| has_postfix_classes0_test.test | RUN | 0.180150 | 0.546869 | 0.966108 | 0.001622 | 0.001672 | 0.001602 |
| has_post_increment_test.test | RUN | 0.256725 | 1.256416 | 1.978447 | 0.001614 | 0.001744 | 0.001517 |
| has_post_decrement_test.test | RUN | 0.255014 | 1.266740 | 1.963029 | 0.001520 | 0.001452 | 0.001414 |
| has_plus_test.test | RUN | 0.250005 | 0.912338 | 1.954212 | 0.001698 | 0.001452 | 0.001553 |
| has_plus_assign_test.test | RUN | 0.253595 | 0.887129 | 1.952260 | 0.001387 | 0.001770 | 0.001382 |
| has_operator_new_test.test | RUN | 0.172476 | 0.462216 | 0.893835 | 0.001467 | 0.001782 | 0.001506 |
| has_nothrow_destructor_test.test | RUN | 0.175315 | 0.514696 | 0.992481 | 0.001481 | 0.001664 | 0.001600 |
| has_nothrow_copy_test.test | RUN | 0.166155 | 0.489519 | 0.913594 | 0.001275 | 0.001362 | 0.001585 |
| has_nothrow_constr_test.test | RUN | 0.161213 | 0.482841 | 0.921040 | 0.001592 | 0.001739 | 0.001528 |
| has_nothrow_assign_test.test | RUN | 0.167040 | 0.487824 | 0.914534 | 0.001637 | 0.001692 | 0.001370 |
| has_not_equal_to_test.test | RUN | 0.254179 | 1.236819 | 1.932832 | 0.001721 | 0.001808 | 0.001626 |
| has_negate_test.test | RUN | 0.240410 | 0.874455 | 1.880297 | 0.001696 | 0.001820 | 0.001618 |
| has_multiplies_test.test | RUN | 0.246197 | 0.883276 | 1.919865 | 0.001454 | 0.001565 | 0.001599 |
| has_multiplies_assign_test.test | RUN | 0.260324 | 0.910454 | 1.919795 | 0.001974 | 0.001806 | 0.001484 |
| has_modulus_test.test | RUN | 0.254714 | 0.895807 | 1.922149 | 0.001729 | 0.001828 | 0.001601 |
| has_modulus_assign_test.test | RUN | 0.244867 | 0.926307 | 1.946430 | 0.001549 | 0.001626 | 0.001575 |
| has_minus_test.test | RUN | 0.256190 | 0.909805 | 1.936960 | 0.001483 | 0.001812 | 0.001607 |
| has_minus_assign_test.test | RUN | 0.261405 | 0.911723 | 1.955542 | 0.001599 | 0.001759 | 0.001589 |
| has_logical_or_test.test | RUN | 0.252837 | 0.897291 | 1.933603 | 0.001618 | 0.001792 | 0.001600 |
| has_logical_not_test.test | RUN | 0.245190 | 0.905773 | 1.882636 | 0.001434 | 0.001663 | 0.001614 |
| has_logical_and_test.test | RUN | 0.250535 | 0.904258 | 1.925508 | 0.001548 | 0.001744 | 0.001353 |
| has_less_test.test | RUN | 0.256806 | 1.224493 | 1.917292 | 0.001647 | 0.001698 | 0.001524 |
| has_less_equal_test.test | RUN | 0.256791 | 1.186538 | 1.949572 | 0.001231 | 0.001754 | 0.001574 |
| has_left_shift_test.test | RUN | 0.277989 | 1.122996 | 2.408482 | 0.001441 | 0.001577 | 0.001278 |
| has_left_shift_assign_test.test | RUN | 0.252784 | 0.872138 | 1.903552 | 0.001368 | 0.001496 | 0.001373 |
| has_greater_test.test | RUN | 0.176366 | 1.217660 | 1.963689 | 0.001734 | 0.001689 | 0.001438 |
| has_greater_equal_test.test | RUN | 0.255036 | 1.255163 | 1.953157 | 0.001489 | 0.001587 | 0.001620 |
| has_equal_to_test.test | RUN | 0.250838 | 1.224729 | 1.926712 | 0.001193 | 0.001287 | 0.001680 |
| has_divides_test.test | RUN | 0.248251 | 0.889078 | 1.979531 | 0.001555 | 0.001670 | 0.001350 |
| has_divides_assign_test.test | RUN | 0.254860 | 0.908323 | 1.967597 | 0.001694 | 0.001658 | 0.001427 |
| has_dereference_test.test | RUN | 0.245948 | 0.855381 | 1.839292 | 0.001724 | 0.001744 | 0.001590 |
| has_complement_test.test | RUN | 0.246586 | 1.185581 | 1.963560 | 0.001403 | 0.001769 | 0.001580 |
| has_bit_xor_test.test | RUN | 0.250083 | 0.869008 | 1.942995 | 0.001245 | 0.001612 | 0.001506 |
| has_bit_xor_assign_test.test | RUN | 0.253018 | 0.910411 | 1.912646 | 0.001680 | 0.001619 | 0.001453 |
| has_bit_or_test.test | RUN | 0.249703 | 0.883171 | 1.930999 | 0.001626 | 0.001742 | 0.001581 |
| has_bit_or_assign_test.test | RUN | 0.247439 | 0.896919 | 1.968213 | 0.001345 | 0.001732 | 0.001458 |
| has_bit_and_test.test | RUN | 0.252925 | 0.881986 | 1.967534 | 0.001470 | 0.001757 | 0.001425 |
| has_bit_and_assign_test.test | RUN | 0.255087 | 0.913943 | 1.925188 | 0.001674 | 0.001710 | 0.001657 |
| has_binary_classes9_test.test | RUN | 0.272530 | 1.044713 | 2.122866 | 0.001398 | 0.001816 | 0.001572 |
| has_binary_classes8_test.test | RUN | 0.272183 | 1.098279 | 2.164474 | 0.001557 | 0.001781 | 0.001359 |
| has_binary_classes7_test.test | RUN | 0.267381 | 1.084378 | 2.094956 | 0.001414 | 0.001758 | 0.001449 |
| has_binary_classes6_test.test | RUN | 0.268410 | 0.990833 | 2.158538 | 0.001691 | 0.001701 | 0.001376 |
| has_binary_classes5_test.test | RUN | 0.272462 | 1.038872 | 2.101486 | 0.001537 | 0.001756 | 0.001591 |
| has_binary_classes4_test.test | RUN | 0.269486 | 1.080434 | 2.161357 | 0.001554 | 0.001668 | 0.001391 |
| has_binary_classes3_test.test | RUN | 0.270165 | 1.065582 | 2.095483 | 0.001437 | 0.001820 | 0.001712 |
| has_binary_classes2_test.test | RUN | 0.276788 | 1.107120 | 2.144254 | 0.001742 | 0.001683 | 0.001506 |
| has_binary_classes1_test.test | RUN | 0.266519 | 1.034872 | 2.120220 | 0.001512 | 0.001618 | 0.001527 |
| has_binary_classes0_test.test | RUN | 0.274297 | 1.079460 | 2.050384 | 0.001378 | 0.001302 | 0.001610 |
| function_traits_test.test | RUN | 0.121890 | 0.271622 | 0.457434 | 0.001578 | 0.001490 | 0.001536 |
| floating_point_promotion_test.test | RUN | 0.124424 | 0.280467 | 0.428174 | 0.001580 | 0.001727 | 0.001353 |
| extent_test.test | RUN | 0.120945 | 0.270423 | 0.443321 | 0.001475 | 0.001819 | 0.001517 |
| enable_if_test.test | RUN | 0.108681 | 0.234974 | 0.348579 | 0.001663 | 0.001552 | 0.001685 |
| disjunction_test.test | RUN | 0.112462 | 0.255946 | 0.357183 | 0.001479 | 0.001773 | 0.001407 |
| detected_test.test | RUN | 0.109633 | 0.234999 | 0.329498 | 0.001329 | 0.001668 | 0.001608 |
| detected_or_test.test | RUN | 0.114347 | 0.248862 | 0.377854 | 0.001629 | 0.001588 | 0.001653 |
| decay_test.test | RUN | 0.318185 | 0.980051 | 2.262715 | 0.001695 | 0.001592 | 0.001368 |
| cxx14_aliases_test.test | RUN | 0.186977 | 0.380558 | 0.547081 | 0.001468 | 0.001608 | 0.001504 |
| copy_reference_test.test | RUN | 0.110582 | 0.245641 | 0.373135 | 0.001716 | 0.001506 | 0.001558 |
| copy_cv_test.test | RUN | 0.121575 | 0.263450 | 0.412888 | 0.001453 | 0.001570 | 0.001602 |
| copy_cv_ref_test.test | RUN | 0.171972 | 0.448193 | 0.929312 | 0.001508 | 0.001475 | 0.001605 |
| conjunction_test.test | RUN | 0.118242 | 0.241576 | 0.342101 | 0.001468 | 0.001593 | 0.001637 |
| conditional_test.test | RUN | 0.115571 | 0.255583 | 0.371615 | 0.001631 | 0.001546 | 0.001622 |
| common_type_test.test | RUN | 0.155417 | 0.385541 | 0.743091 | 0.001720 | 0.001512 | 0.001494 |
| common_type_sfinae_test.test | RUN | 0.114670 | 0.242144 | 0.353897 | 0.001548 | 0.001316 | 0.001425 |
| common_type_sfinae2_test.test | RUN | 0.117422 | 0.246448 | 0.364329 | 0.001502 | 0.001728 | 0.001591 |
| common_type_6_test.test | RUN | 0.119244 | 0.255812 | 0.381962 | 0.001662 | 0.001486 | 0.001550 |
| common_type_5_test.test | RUN | 0.120462 | 0.249974 | 0.372494 | 0.001690 | 0.001684 | 0.001417 |
| common_type_4_test.test | RUN | 0.125612 | 0.276104 | 0.455627 | 0.001624 | 0.001558 | 0.001638 |
| common_type_3_test.test | RUN | 0.109637 | 0.239348 | 0.343256 | 0.001468 | 0.001379 | 0.001276 |
| common_type_2_test.test | RUN | 0.150166 | 0.375819 | 0.716523 | 0.001646 | 0.001716 | 0.001233 |
| alignment_of_test.test | RUN | 0.122342 | 0.302098 | 0.448776 | 0.001598 | 0.001589 | 0.001452 |
| alignment_of_a2_test.test | RUN | 0.120144 | 0.289720 | 0.476266 | 0.001570 | 0.001440 | 0.001448 |
| aligned_storage_test.test | RUN | 0.125299 | 0.294273 | 0.403423 | 0.001513 | 0.001642 | 0.001608 |
| aligned_storage_empy_test.test | RUN | 0.143102 | 0.334472 | 0.546388 | 0.001469 | 0.001726 | 0.001159 |
| aligned_storage_a2_test.test | RUN | 0.126036 | 0.284294 | 0.420540 | 0.001559 | 0.001698 | 0.001656 |
| add_volatile_test.test | RUN | 0.286695 | 0.851456 | 2.177343 | 0.001638 | 0.001450 | 0.001609 |
| add_rvalue_reference_test.test | RUN | 0.321928 | 0.965088 | 2.513977 | 0.001535 | 0.001650 | 0.001596 |
| add_reference_test.test | RUN | 0.311096 | 0.957957 | 2.399690 | 0.001606 | 0.001705 | 0.001590 |
| add_pointer_test.test | RUN | 0.196899 | 0.537189 | 1.243821 | 0.001521 | 0.001676 | 0.001567 |
| add_lvalue_reference_test.test | RUN | 0.314512 | 0.984337 | 2.452824 | 0.001654 | 0.001439 | 0.001589 |
| add_cv_test.test | RUN | 0.301630 | 0.867030 | 2.307885 | 0.001494 | 0.001361 | 0.001517 |
| add_const_test.test | RUN | 0.298181 | 0.866145 | 2.285772 | 0.001442 | 0.001396 | 0.001491 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.111415 | 0.240444 | 0.338864 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.109278 | 0.242431 | 0.353428 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.104063 | 0.222929 | 0.326504 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.104592 | 0.227773 | 0.341435 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.105649 | 0.228094 | 0.304436 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.104218 | 0.221290 | 0.306313 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.106050 | 0.233875 | 0.321893 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.104376 | 0.224576 | 0.315111 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.105906 | 0.220691 | 0.330854 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.106920 | 0.226934 | 0.326567 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.104720 | 0.230069 | 0.317243 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.105750 | 0.227998 | 0.316669 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.105337 | 0.228899 | 0.329358 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.104560 | 0.221985 | 0.332406 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.104770 | 0.222200 | 0.315581 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.104584 | 0.210591 | 0.317345 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.105044 | 0.222856 | 0.330468 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.105308 | 0.231873 | 0.335751 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.105442 | 0.223910 | 0.319868 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.105122 | 0.226279 | 0.318519 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.107207 | 0.228297 | 0.333215 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.107175 | 0.224468 | 0.329462 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.170491 | 0.478473 | 0.934281 | 0.001662 | 0.001782 | 0.001234 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.163055 | 0.481913 | 0.906709 | 0.001571 | 0.001571 | 0.001599 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.165858 | 0.486620 | 0.933816 | 0.001361 | 0.001743 | 0.001180 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.167143 | 0.477592 | 0.926565 | 0.001327 | 0.001283 | 0.001061 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.103135 | 0.348996 | 0.558147 | 0.001282 | 0.001223 | 0.001144 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.026×† | 1.001×, 1.051× | 0.949× |
| clang | 1.037×† | 0.978×, 1.096× | 1.056× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000944s | 0.000980s | 0.000951s | byte equality observed |
| add_cv_test.test | 10 | 0.000992s | 0.000955s | 0.000983s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000959s | 0.001009s | 0.000967s | byte equality observed |
| add_pointer_test.test | 10 | 0.000968s | 0.000987s | 0.000992s | byte equality observed |
| add_reference_test.test | 10 | 0.000989s | 0.000949s | 0.000962s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000992s | 0.000988s | 0.000969s | byte equality observed |
| add_volatile_test.test | 10 | 0.000956s | 0.000968s | 0.000990s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001039s | 0.001054s | 0.001058s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000967s | 0.000962s | 0.000977s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001044s | 0.001103s | 0.001055s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000992s | 0.001013s | 0.000955s | byte equality observed |
| alignment_of_test.test | 10 | 0.000967s | 0.000996s | 0.000985s | byte equality observed |
| common_type_2_test.test | 10 | 0.000952s | 0.001030s | 0.000969s | byte equality observed |
| common_type_3_test.test | 10 | 0.000949s | 0.000986s | 0.000976s | byte equality observed |
| common_type_4_test.test | 10 | 0.000958s | 0.001032s | 0.000947s | byte equality observed |
| common_type_5_test.test | 10 | 0.000976s | 0.001015s | 0.000995s | byte equality observed |
| common_type_6_test.test | 10 | 0.000958s | 0.001042s | 0.000945s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000959s | 0.001033s | 0.000991s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000977s | 0.001023s | 0.000964s | byte equality observed |
| common_type_test.test | 10 | 0.000970s | 0.001029s | 0.000954s | byte equality observed |
| conditional_test.test | 10 | 0.000979s | 0.001015s | 0.000998s | byte equality observed |
| conjunction_test.test | 10 | 0.000970s | 0.000992s | 0.000986s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000980s | 0.001043s | 0.000944s | byte equality observed |
| copy_cv_test.test | 10 | 0.000981s | 0.001040s | 0.000994s | byte equality observed |
| copy_reference_test.test | 10 | 0.000990s | 0.001006s | 0.000992s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000979s | 0.001036s | 0.000982s | byte equality observed |
| decay_test.test | 10 | 0.000973s | 0.001045s | 0.000970s | byte equality observed |
| detected_or_test.test | 10 | 0.000976s | 0.001022s | 0.000991s | byte equality observed |
| detected_test.test | 10 | 0.000969s | 0.001041s | 0.000976s | byte equality observed |
| disjunction_test.test | 10 | 0.000978s | 0.001049s | 0.000986s | byte equality observed |
| enable_if_test.test | 10 | 0.000951s | 0.001013s | 0.000996s | byte equality observed |
| extent_test.test | 10 | 0.000947s | 0.001015s | 0.000990s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001002s | 0.001037s | 0.000998s | byte equality observed |
| function_traits_test.test | 10 | 0.000958s | 0.001039s | 0.000976s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000958s | 0.000997s | 0.000958s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000959s | 0.001041s | 0.000975s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000990s | 0.001025s | 0.000986s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000979s | 0.001025s | 0.000992s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000976s | 0.001032s | 0.000966s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000971s | 0.001040s | 0.000999s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000977s | 0.001019s | 0.000967s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000978s | 0.001009s | 0.000965s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001015s | 0.001046s | 0.000946s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000984s | 0.001028s | 0.000986s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000996s | 0.001029s | 0.000935s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000966s | 0.001033s | 0.000957s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000977s | 0.001015s | 0.000999s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000970s | 0.000992s | 0.000960s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000999s | 0.001054s | 0.001022s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000957s | 0.000999s | 0.000993s | byte equality observed |
| has_complement_test.test | 10 | 0.001001s | 0.001050s | 0.000960s | byte equality observed |
| has_dereference_test.test | 10 | 0.000960s | 0.001010s | 0.001011s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000991s | 0.001031s | 0.000983s | byte equality observed |
| has_divides_test.test | 10 | 0.000955s | 0.001024s | 0.000989s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000969s | 0.001037s | 0.000969s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000986s | 0.001028s | 0.000991s | byte equality observed |
| has_greater_test.test | 10 | 0.000964s | 0.001050s | 0.000979s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000981s | 0.001039s | 0.000958s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000978s | 0.001042s | 0.000948s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000971s | 0.001030s | 0.000967s | byte equality observed |
| has_less_test.test | 10 | 0.000990s | 0.001020s | 0.001004s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000967s | 0.001060s | 0.000987s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000964s | 0.001032s | 0.000971s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000970s | 0.001017s | 0.000994s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000970s | 0.001056s | 0.000967s | byte equality observed |
| has_minus_test.test | 10 | 0.000974s | 0.001028s | 0.000969s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000977s | 0.001018s | 0.000972s | byte equality observed |
| has_modulus_test.test | 10 | 0.000936s | 0.001050s | 0.000968s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000972s | 0.001028s | 0.000983s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000968s | 0.001017s | 0.000946s | byte equality observed |
| has_negate_test.test | 10 | 0.000979s | 0.001056s | 0.000981s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000968s | 0.001031s | 0.000974s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000984s | 0.001046s | 0.000953s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000955s | 0.001046s | 0.000981s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000979s | 0.001012s | 0.000948s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000976s | 0.000987s | 0.000969s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000957s | 0.001057s | 0.000960s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000972s | 0.001052s | 0.000935s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000979s | 0.001012s | 0.000968s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000940s | 0.001051s | 0.000976s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000988s | 0.001055s | 0.000948s | byte equality observed |
| has_plus_test.test | 10 | 0.000972s | 0.001033s | 0.000982s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000983s | 0.001047s | 0.000966s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000995s | 0.001046s | 0.000981s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000965s | 0.001031s | 0.000981s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000964s | 0.001032s | 0.001002s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000973s | 0.001047s | 0.000973s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000954s | 0.001052s | 0.000974s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000946s | 0.001007s | 0.000999s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000977s | 0.001042s | 0.000971s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000966s | 0.001033s | 0.000995s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000962s | 0.001005s | 0.000965s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000981s | 0.001016s | 0.000951s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000980s | 0.001030s | 0.000982s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000950s | 0.001045s | 0.000976s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000989s | 0.001031s | 0.000967s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001007s | 0.001074s | 0.001027s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001022s | 0.001102s | 0.001034s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001004s | 0.001093s | 0.001070s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000971s | 0.001020s | 0.000989s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000975s | 0.001022s | 0.000936s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000988s | 0.001012s | 0.000955s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000980s | 0.001039s | 0.000987s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000976s | 0.001034s | 0.000947s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000990s | 0.001043s | 0.000993s | byte equality observed |
| integral_constant_test.test | 10 | 0.000463s | 0.000479s | 0.000974s | byte equality observed |
| is_abstract_test.test | 10 | 0.000971s | 0.001046s | 0.000987s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001004s | 0.001037s | 0.000946s | byte equality observed |
| is_array_test.test | 10 | 0.000959s | 0.001033s | 0.000979s | byte equality observed |
| is_assignable_test.test | 10 | 0.000954s | 0.001028s | 0.000944s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000985s | 0.001056s | 0.000978s | byte equality observed |
| is_base_of_test.test | 10 | 0.000981s | 0.001035s | 0.000960s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000964s | 0.001027s | 0.000954s | byte equality observed |
| is_class_test.test | 10 | 0.000998s | 0.001019s | 0.000986s | byte equality observed |
| is_complete_test.test | 10 | 0.000966s | 0.001062s | 0.000953s | byte equality observed |
| is_complex_test.test | 10 | 0.000979s | 0.001038s | 0.001002s | byte equality observed |
| is_compound_test.test | 10 | 0.000942s | 0.001024s | 0.000962s | byte equality observed |
| is_const_test.test | 10 | 0.001011s | 0.001006s | 0.000973s | byte equality observed |
| is_constructible_test.test | 10 | 0.000975s | 0.001036s | 0.000968s | byte equality observed |
| is_convertible_test.test | 10 | 0.000990s | 0.001052s | 0.000997s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001033s | 0.001042s | 0.000965s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000979s | 0.001010s | 0.000995s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000993s | 0.001032s | 0.000972s | byte equality observed |
| is_destructible_test.test | 10 | 0.000974s | 0.001013s | 0.000969s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000993s | 0.001057s | 0.000980s | byte equality observed |
| is_detected_test.test | 10 | 0.000996s | 0.000996s | 0.000984s | byte equality observed |
| is_empty_test.test | 10 | 0.000988s | 0.001020s | 0.000973s | byte equality observed |
| is_enum_test.test | 10 | 0.000977s | 0.001055s | 0.000950s | byte equality observed |
| is_final_test.test | 10 | 0.001014s | 0.001004s | 0.000972s | byte equality observed |
| is_float_test.test | 10 | 0.000974s | 0.001036s | 0.000962s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000977s | 0.001020s | 0.000971s | byte equality observed |
| is_function_test.test | 10 | 0.000989s | 0.001029s | 0.000974s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000979s | 0.001044s | 0.000942s | byte equality observed |
| is_integral_test.test | 10 | 0.000997s | 0.001048s | 0.000975s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000967s | 0.001033s | 0.000954s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000986s | 0.001044s | 0.000934s | byte equality observed |
| is_member_func_test.test | 10 | 0.001023s | 0.001039s | 0.001002s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000992s | 0.001021s | 0.000969s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000968s | 0.001039s | 0.001004s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001008s | 0.001000s | 0.001032s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001011s | 0.001030s | 0.001010s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001049s | 0.001030s | 0.001016s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000998s | 0.001053s | 0.001007s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001065s | 0.001027s | 0.001065s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001062s | 0.001025s | 0.001019s | byte equality observed |
| is_object_test.test | 10 | 0.001022s | 0.001039s | 0.001033s | byte equality observed |
| is_pod_test.test | 10 | 0.001051s | 0.001036s | 0.001013s | byte equality observed |
| is_pointer_test.test | 10 | 0.001030s | 0.001033s | 0.001057s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001003s | 0.001038s | 0.001044s | byte equality observed |
| is_reference_test.test | 10 | 0.001028s | 0.001025s | 0.001039s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001027s | 0.001032s | 0.001080s | byte equality observed |
| is_same_test.test | 10 | 0.001044s | 0.001020s | 0.001030s | byte equality observed |
| is_scalar_test.test | 10 | 0.001039s | 0.000992s | 0.001058s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001024s | 0.001034s | 0.001075s | byte equality observed |
| is_signed_test.test | 10 | 0.001040s | 0.001020s | 0.001082s | byte equality observed |
| is_stateless_test.test | 10 | 0.001031s | 0.001053s | 0.001087s | byte equality observed |
| is_swappable_test.test | 10 | 0.001012s | 0.001040s | 0.001107s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001093s | 0.001085s | 0.001136s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001071s | 0.001068s | 0.001083s | byte equality observed |
| is_union_test.test | 10 | 0.001032s | 0.001081s | 0.001095s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001052s | 0.001094s | 0.001108s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001046s | 0.001079s | 0.001093s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001074s | 0.001094s | 0.001081s | byte equality observed |
| is_void_test.test | 10 | 0.001100s | 0.001115s | 0.001110s | byte equality observed |
| is_volatile_test.test | 10 | 0.001089s | 0.001086s | 0.001118s | byte equality observed |
| make_signed_test.test | 10 | 0.001078s | 0.001080s | 0.001101s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001092s | 0.001104s | 0.001098s | byte equality observed |
| make_void_test.test | 10 | 0.001080s | 0.001107s | 0.001126s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000502s | 0.000513s | 0.001098s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000509s | 0.000510s | 0.001094s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000504s | 0.000507s | 0.001109s | byte equality observed |
| negation_test.test | 10 | 0.001107s | 0.001128s | 0.001099s | byte equality observed |
| promote_basic_test.test | 10 | 0.000506s | 0.000515s | 0.001080s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000503s | 0.000514s | 0.001092s | byte equality observed |
| promote_enum_test.test | 10 | 0.000503s | 0.000522s | 0.001093s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000496s | 0.000505s | 0.001094s | byte equality observed |
| rank_test.test | 10 | 0.001098s | 0.001107s | 0.001104s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001100s | 0.001107s | 0.001090s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001103s | 0.001082s | 0.001088s | byte equality observed |
| remove_const_test.test | 10 | 0.001090s | 0.001095s | 0.001088s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001104s | 0.001088s | 0.001102s | byte equality observed |
| remove_cv_test.test | 10 | 0.001080s | 0.001100s | 0.001115s | byte equality observed |
| remove_extent_test.test | 10 | 0.001087s | 0.001108s | 0.001089s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001110s | 0.001095s | 0.001101s | byte equality observed |
| remove_reference_test.test | 10 | 0.001089s | 0.001094s | 0.001085s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001099s | 0.001086s | 0.001104s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001081s | 0.001117s | 0.001103s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001095s | 0.001100s | 0.001082s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001096s | 0.001091s | 0.001097s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001089s | 0.001095s | 0.001103s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001077s | 0.001113s | 0.001109s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001090s | 0.001107s | 0.001112s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001102s | 0.001131s | 0.001113s | byte equality observed |
| type_identity_test.test | 10 | 0.001109s | 0.001079s | 0.001105s | byte equality observed |
| type_traits_test.test | 10 | 0.000506s | 0.000508s | 0.001108s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001226s | 0.001241s | 0.001241s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
