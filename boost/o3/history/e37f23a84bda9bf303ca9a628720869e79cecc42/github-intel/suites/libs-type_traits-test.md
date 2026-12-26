# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.143580 | 0.385662 | 0.549701 | 0.001542 | 0.001614 | 0.001792 |
| type_traits_test.test | RUN | 0.188900 | 0.392645 | 0.530753 | 0.000638 | 0.000685 | 0.001385 |
| type_identity_test.test | RUN | 0.415700 | 1.340222 | 2.820781 | 0.001545 | 0.001735 | 0.001720 |
| tricky_rvalue_test.test | RUN | 0.129942 | 0.308451 | 0.420860 | 0.001550 | 0.001688 | 0.001476 |
| tricky_partial_spec_test.test | RUN | 0.153963 | 0.436442 | 0.654375 | 0.001576 | 0.001740 | 0.001581 |
| tricky_is_enum_test.test | RUN | 0.122062 | 0.293888 | 0.376966 | 0.001693 | 0.001323 | 0.001482 |
| tricky_incomplete_type_test.test | RUN | 0.198520 | 0.452136 | 0.640144 | 0.001600 | 0.001750 | 0.001647 |
| tricky_function_type_test.test | RUN | 0.161666 | 0.474302 | 0.735007 | 0.001650 | 0.001521 | 0.001369 |
| tricky_add_pointer_test.test | RUN | 0.262241 | 0.812889 | 1.623199 | 0.001625 | 0.001720 | 0.001661 |
| tricky_abstract_type_test.test | RUN | 0.127145 | 0.289854 | 0.397574 | 0.001620 | 0.001614 | 0.001463 |
| remove_volatile_test.test | RUN | 0.353610 | 1.180469 | 2.562443 | 0.001591 | 0.001775 | 0.001691 |
| remove_reference_test.test | RUN | 0.367080 | 1.246030 | 2.703766 | 0.001580 | 0.001675 | 0.001717 |
| remove_pointer_test.test | RUN | 0.400836 | 1.289176 | 2.846101 | 0.001514 | 0.001519 | 0.001666 |
| remove_extent_test.test | RUN | 0.378886 | 1.257999 | 2.717308 | 0.001629 | 0.001623 | 0.001669 |
| remove_cv_test.test | RUN | 0.375257 | 1.266939 | 2.707454 | 0.001702 | 0.001816 | 0.001671 |
| remove_cv_ref_test.test | RUN | 0.856983 | 3.011367 | 6.486363 | 0.001590 | 0.001436 | 0.001592 |
| remove_const_test.test | RUN | 0.367409 | 1.189928 | 2.600220 | 0.001744 | 0.001735 | 0.001692 |
| remove_bounds_test.test | RUN | 0.381210 | 1.249348 | 2.726924 | 0.001621 | 0.001285 | 0.001701 |
| remove_all_extents_test.test | RUN | 0.385040 | 1.233414 | 2.636336 | 0.001670 | 0.001588 | 0.001365 |
| rank_test.test | RUN | 0.123692 | 0.301193 | 0.430815 | 0.001148 | 0.001628 | 0.001674 |
| promote_mpl_test.test | RUN | 0.104065 | 0.281168 | 0.307029 | 0.000652 | 0.000792 | 0.001526 |
| promote_enum_test.test | RUN | 0.023780 | 0.066695 | 0.073701 | 0.000644 | 0.000807 | 0.001442 |
| promote_enum_msvc_bug_test.test | RUN | 0.018894 | 0.057604 | 0.060619 | 0.000636 | 0.000662 | 0.001638 |
| promote_basic_test.test | RUN | 0.026546 | 0.073742 | 0.074705 | 0.000675 | 0.000623 | 0.001523 |
| negation_test.test | RUN | 0.123265 | 0.286771 | 0.387120 | 0.001585 | 0.001431 | 0.001429 |
| mpl_interop_test3.test | RUN | 0.096841 | 0.263426 | 0.292225 | 0.000623 | 0.000661 | 0.001681 |
| mpl_interop_test2.test | RUN | 0.034780 | 0.071283 | 0.076724 | 0.000584 | 0.000661 | 0.001608 |
| mpl_interop_test1.test | RUN | 0.018379 | 0.052705 | 0.053352 | 0.000583 | 0.000695 | 0.001449 |
| make_void_test.test | RUN | 0.127921 | 0.301892 | 0.417918 | 0.001628 | 0.001650 | 0.001827 |
| make_unsigned_test.test | RUN | 0.150751 | 0.403842 | 0.579123 | 0.001156 | 0.001793 | 0.001623 |
| make_signed_test.test | RUN | 0.151633 | 0.406540 | 0.583749 | 0.001351 | 0.001465 | 0.001516 |
| is_volatile_test.test | RUN | 0.133058 | 0.341253 | 0.479347 | 0.001440 | 0.001257 | 0.001801 |
| is_void_test.test | RUN | 0.128931 | 0.316022 | 0.448305 | 0.001520 | 0.001792 | 0.001699 |
| is_virtual_base_of_test.test | RUN | 0.150257 | 0.408886 | 0.612025 | 0.001500 | 0.001473 | 0.001723 |
| is_unsigned_test.test | RUN | 0.131673 | 0.329430 | 0.455951 | 0.001325 | 0.001414 | 0.001654 |
| is_unscoped_enum_test.test | RUN | 0.124253 | 0.302159 | 0.385497 | 0.001279 | 0.001564 | 0.001649 |
| is_union_test.test | RUN | 0.142275 | 0.375906 | 0.555532 | 0.001720 | 0.001645 | 0.001602 |
| is_unbounded_array_test.test | RUN | 0.129527 | 0.321835 | 0.437631 | 0.001694 | 0.001431 | 0.001419 |
| is_trivially_copyable_test.test | RUN | 0.206628 | 0.514919 | 1.113070 | 0.001508 | 0.001588 | 0.001550 |
| is_swappable_test.test | RUN | 0.174449 | 0.428539 | 0.823097 | 0.001561 | 0.001542 | 0.001727 |
| is_stateless_test.test | RUN | 0.190220 | 0.573431 | 0.916866 | 0.001598 | 0.001651 | 0.001584 |
| is_signed_test.test | RUN | 0.132433 | 0.326056 | 0.473467 | 0.001659 | 0.001783 | 0.001646 |
| is_scoped_enum_test.test | RUN | 0.126504 | 0.304903 | 0.382209 | 0.001551 | 0.001453 | 0.001621 |
| is_scalar_test.test | RUN | 0.169104 | 0.531997 | 0.843719 | 0.001582 | 0.001625 | 0.001522 |
| is_same_test.test | RUN | 0.127379 | 0.313979 | 0.414399 | 0.001613 | 0.001733 | 0.001646 |
| is_rvalue_reference_test.test | RUN | 0.132180 | 0.346463 | 0.492951 | 0.001397 | 0.001545 | 0.001509 |
| is_reference_test.test | RUN | 0.132561 | 0.346472 | 0.503182 | 0.001540 | 0.001675 | 0.001638 |
| is_polymorphic_test.test | RUN | 0.140103 | 0.369641 | 0.540745 | 0.001675 | 0.001705 | 0.001669 |
| is_pointer_test.test | RUN | 0.138246 | 0.363789 | 0.539060 | 0.001717 | 0.001683 | 0.001606 |
| is_pod_test.test | RUN | 0.182701 | 0.586398 | 0.990011 | 0.001398 | 0.001441 | 0.001588 |
| is_object_test.test | RUN | 0.127406 | 0.311666 | 0.412962 | 0.001334 | 0.001767 | 0.001367 |
| is_nothrow_swappable_test.test | RUN | 0.182642 | 0.546560 | 0.915052 | 0.001611 | 0.001618 | 0.001821 |
| is_nothrow_move_constructible_test.test | RUN | 0.178541 | 0.570732 | 0.969101 | 0.001403 | 0.001720 | 0.001537 |
| is_nothrow_move_assignable_test.test | RUN | 0.180596 | 0.571846 | 0.967211 | 0.001186 | 0.001540 | 0.001414 |
| is_noncopyable_test.test | RUN | 0.128280 | 0.314516 | 0.411122 | 0.001492 | 0.001477 | 0.001770 |
| is_member_pointer_test.test | RUN | 0.130823 | 0.311252 | 0.422208 | 0.001697 | 0.001469 | 0.001670 |
| is_member_obj_test.test | RUN | 0.129803 | 0.321041 | 0.446029 | 0.001548 | 0.001512 | 0.001480 |
| is_member_func_test.test | RUN | 0.133476 | 0.338315 | 0.478892 | 0.001482 | 0.001444 | 0.001611 |
| is_lvalue_reference_test.test | RUN | 0.136890 | 0.358081 | 0.506854 | 0.001477 | 0.001639 | 0.001455 |
| is_list_constructible_test.test | RUN | 0.160164 | 0.425219 | 0.564100 | 0.001619 | 0.001700 | 0.001617 |
| is_integral_test.test | RUN | 0.160732 | 0.482259 | 0.806589 | 0.001511 | 0.001669 | 0.001624 |
| is_fundamental_test.test | RUN | 0.164439 | 0.506932 | 0.836847 | 0.001395 | 0.001518 | 0.001540 |
| is_function_test.test | RUN | 0.129789 | 0.336915 | 0.444388 | 0.001622 | 0.001554 | 0.001653 |
| is_floating_point_test.test | RUN | 0.135451 | 0.363089 | 0.507937 | 0.001620 | 0.001761 | 0.001400 |
| is_float_test.test | RUN | 0.135910 | 0.363931 | 0.512355 | 0.001500 | 0.001716 | 0.001639 |
| is_final_test.test | RUN | 0.135972 | 0.369245 | 0.541204 | 0.001592 | 0.001458 | 0.001592 |
| is_enum_test.test | RUN | 0.125209 | 0.299630 | 0.402551 | 0.001389 | 0.001588 | 0.001614 |
| is_empty_test.test | RUN | 0.135392 | 0.339862 | 0.479130 | 0.001648 | 0.001802 | 0.001671 |
| is_detected_test.test | RUN | 0.122792 | 0.290659 | 0.375262 | 0.001679 | 0.001686 | 0.001623 |
| is_detected_exact_test.test | RUN | 0.123920 | 0.290446 | 0.379646 | 0.001644 | 0.001465 | 0.001618 |
| is_destructible_test.test | RUN | 0.181678 | 0.573189 | 0.927184 | 0.001774 | 0.001704 | 0.001738 |
| is_default_constr_test.test | RUN | 0.181230 | 0.576585 | 0.938297 | 0.001688 | 0.001689 | 0.001492 |
| is_copy_constructible_test.test | RUN | 0.186609 | 0.601731 | 1.015969 | 0.001653 | 0.001589 | 0.001709 |
| is_copy_assignable_test.test | RUN | 0.186404 | 0.591511 | 0.997359 | 0.001521 | 0.001516 | 0.001617 |
| is_convertible_test.test | RUN | 0.180694 | 0.532074 | 0.840137 | 0.001517 | 0.001779 | 0.001646 |
| is_constructible_test.test | RUN | 0.147814 | 0.399382 | 0.573869 | 0.001508 | 0.001520 | 0.001633 |
| is_const_test.test | RUN | 0.132019 | 0.334244 | 0.474156 | 0.001432 | 0.001462 | 0.001470 |
| is_compound_test.test | RUN | 0.124216 | 0.294424 | 0.372247 | 0.001604 | 0.001656 | 0.001586 |
| is_complex_test.test | RUN | 0.168311 | 0.383964 | 0.536298 | 0.001575 | 0.001776 | 0.001711 |
| is_complete_test.test | RUN | 0.150341 | 0.394987 | 0.595402 | 0.001540 | 0.001510 | 0.001716 |
| is_class_test.test | RUN | 0.134720 | 0.358527 | 0.517579 | 0.001454 | 0.001668 | 0.001432 |
| is_bounded_array_test.test | RUN | 0.129531 | 0.316967 | 0.441728 | 0.001486 | 0.001612 | 0.001451 |
| is_base_of_test.test | RUN | 0.137054 | 0.343223 | 0.496675 | 0.001553 | 0.001762 | 0.001719 |
| is_base_and_derived_test.test | RUN | 0.135925 | 0.336633 | 0.498245 | 0.001557 | 0.001597 | 0.001697 |
| is_assignable_test.test | RUN | 0.162988 | 0.494704 | 0.753471 | 0.001501 | 0.001684 | 0.001682 |
| is_array_test.test | RUN | 0.133365 | 0.336801 | 0.468897 | 0.001662 | 0.001625 | 0.001442 |
| is_arithmetic_test.test | RUN | 0.163665 | 0.496599 | 0.804127 | 0.001555 | 0.001742 | 0.001791 |
| is_abstract_test.test | RUN | 0.306601 | 1.297692 | 2.832528 | 0.001652 | 0.001672 | 0.001792 |
| integral_constant_test.test | RUN | 0.018200 | 0.054034 | 0.052960 | 0.000778 | 0.000765 | 0.001681 |
| has_virtual_destructor_test.test | RUN | 0.142901 | 0.399175 | 0.582768 | 0.001703 | 0.001737 | 0.001674 |
| has_unary_plus_test.test | RUN | 0.279535 | 1.377124 | 2.084107 | 0.001607 | 0.002022 | 0.001709 |
| has_unary_minus_test.test | RUN | 0.276362 | 1.358996 | 2.061257 | 0.001109 | 0.001698 | 0.001732 |
| has_trivial_move_constructor_test.test | RUN | 0.185744 | 0.574002 | 0.998379 | 0.001537 | 0.001788 | 0.001778 |
| has_trivial_move_assign_test.test | RUN | 0.186755 | 0.580380 | 0.950091 | 0.001636 | 0.001633 | 0.001716 |
| has_trivial_destructor_test.test | RUN | 0.185090 | 0.586496 | 0.955082 | 0.001669 | 0.001763 | 0.001706 |
| has_trivial_copy_test.test | RUN | 0.188669 | 0.623576 | 1.024489 | 0.001526 | 0.001779 | 0.001643 |
| has_trivial_constr_test.test | RUN | 0.189414 | 0.625568 | 1.023876 | 0.001612 | 0.001742 | 0.001568 |
| has_trivial_assign_test.test | RUN | 0.188292 | 0.610728 | 1.004677 | 0.001716 | 0.001819 | 0.001789 |
| has_right_shift_test.test | RUN | 0.291377 | 1.135628 | 2.222315 | 0.001645 | 0.001686 | 0.001658 |
| has_right_shift_assign_test.test | RUN | 0.278704 | 1.072864 | 2.069030 | 0.001441 | 0.001656 | 0.001736 |
| has_prefix_classes3_test.test | RUN | 0.197716 | 0.637478 | 1.076760 | 0.001660 | 0.001664 | 0.001649 |
| has_prefix_classes2_test.test | RUN | 0.196337 | 0.624262 | 1.071710 | 0.001450 | 0.001512 | 0.001598 |
| has_prefix_classes1_test.test | RUN | 0.197748 | 0.638383 | 0.980889 | 0.001652 | 0.001717 | 0.001646 |
| has_prefix_classes0_test.test | RUN | 0.201292 | 0.640183 | 1.056017 | 0.001583 | 0.001492 | 0.001712 |
| has_pre_increment_test.test | RUN | 0.278745 | 1.326920 | 2.070968 | 0.001576 | 0.001568 | 0.001789 |
| has_pre_decrement_test.test | RUN | 0.276328 | 1.336256 | 2.025793 | 0.001423 | 0.001237 | 0.001691 |
| has_postfix_classes3_test.test | RUN | 0.197031 | 0.619456 | 1.083016 | 0.001565 | 0.001108 | 0.001652 |
| has_postfix_classes2_test.test | RUN | 0.195581 | 0.608724 | 1.017830 | 0.001556 | 0.001521 | 0.001570 |
| has_postfix_classes1_test.test | RUN | 0.198000 | 0.641498 | 1.030660 | 0.001603 | 0.001666 | 0.001610 |
| has_postfix_classes0_test.test | RUN | 0.198413 | 0.633466 | 1.037027 | 0.001421 | 0.001922 | 0.001715 |
| has_post_increment_test.test | RUN | 0.281550 | 1.340692 | 2.138665 | 0.001666 | 0.001793 | 0.001682 |
| has_post_decrement_test.test | RUN | 0.276325 | 1.345132 | 2.121068 | 0.001435 | 0.001473 | 0.001602 |
| has_plus_test.test | RUN | 0.281759 | 1.031754 | 2.091259 | 0.001625 | 0.001740 | 0.001709 |
| has_plus_assign_test.test | RUN | 0.289152 | 1.062243 | 2.087341 | 0.001524 | 0.001698 | 0.001556 |
| has_operator_new_test.test | RUN | 0.185038 | 0.548424 | 0.946870 | 0.001673 | 0.001728 | 0.001448 |
| has_nothrow_destructor_test.test | RUN | 0.187936 | 0.605170 | 1.020235 | 0.001648 | 0.001646 | 0.001668 |
| has_nothrow_copy_test.test | RUN | 0.185383 | 0.585635 | 0.965201 | 0.001445 | 0.001589 | 0.001744 |
| has_nothrow_constr_test.test | RUN | 0.177686 | 0.582506 | 0.952501 | 0.001450 | 0.001563 | 0.001670 |
| has_nothrow_assign_test.test | RUN | 0.181478 | 0.581176 | 0.925094 | 0.001574 | 0.001674 | 0.001496 |
| has_not_equal_to_test.test | RUN | 0.283212 | 1.320318 | 2.085226 | 0.001664 | 0.001716 | 0.001686 |
| has_negate_test.test | RUN | 0.269928 | 1.048066 | 2.025004 | 0.001622 | 0.001694 | 0.001701 |
| has_multiplies_test.test | RUN | 0.278246 | 1.067452 | 2.060360 | 0.001542 | 0.001741 | 0.001525 |
| has_multiplies_assign_test.test | RUN | 0.278910 | 1.046119 | 2.019433 | 0.001592 | 0.001744 | 0.001587 |
| has_modulus_test.test | RUN | 0.280580 | 1.079893 | 2.032725 | 0.001537 | 0.001741 | 0.001668 |
| has_modulus_assign_test.test | RUN | 0.278653 | 1.074235 | 2.095497 | 0.001607 | 0.001786 | 0.001754 |
| has_minus_test.test | RUN | 0.281830 | 1.078203 | 2.066615 | 0.001512 | 0.001654 | 0.001680 |
| has_minus_assign_test.test | RUN | 0.283277 | 1.081180 | 2.105709 | 0.001537 | 0.001789 | 0.001570 |
| has_logical_or_test.test | RUN | 0.277864 | 1.082918 | 2.042090 | 0.001494 | 0.001515 | 0.001683 |
| has_logical_not_test.test | RUN | 0.272177 | 1.045221 | 2.045620 | 0.001672 | 0.001572 | 0.001760 |
| has_logical_and_test.test | RUN | 0.276739 | 1.071038 | 2.072958 | 0.001535 | 0.001718 | 0.001640 |
| has_less_test.test | RUN | 0.276752 | 1.331141 | 2.061374 | 0.001632 | 0.001625 | 0.001444 |
| has_less_equal_test.test | RUN | 0.284073 | 1.344206 | 2.041915 | 0.001675 | 0.001534 | 0.001655 |
| has_left_shift_test.test | RUN | 0.310049 | 1.380730 | 2.656239 | 0.001528 | 0.001742 | 0.001694 |
| has_left_shift_assign_test.test | RUN | 0.276664 | 1.056322 | 2.026956 | 0.001507 | 0.001533 | 0.001563 |
| has_greater_test.test | RUN | 0.277693 | 1.327171 | 2.126353 | 0.001558 | 0.001727 | 0.001654 |
| has_greater_equal_test.test | RUN | 0.283542 | 1.357489 | 2.043044 | 0.001527 | 0.001520 | 0.001644 |
| has_equal_to_test.test | RUN | 0.283273 | 1.384335 | 2.065918 | 0.001531 | 0.001441 | 0.001658 |
| has_divides_test.test | RUN | 0.277335 | 1.060669 | 2.119933 | 0.001446 | 0.001726 | 0.001692 |
| has_divides_assign_test.test | RUN | 0.279474 | 1.059983 | 2.108997 | 0.001558 | 0.001681 | 0.001660 |
| has_dereference_test.test | RUN | 0.275139 | 1.047242 | 1.926583 | 0.001528 | 0.001644 | 0.001658 |
| has_complement_test.test | RUN | 0.273382 | 1.323514 | 2.023096 | 0.001593 | 0.001752 | 0.001686 |
| has_bit_xor_test.test | RUN | 0.276484 | 1.070956 | 2.117229 | 0.001589 | 0.001790 | 0.001598 |
| has_bit_xor_assign_test.test | RUN | 0.275364 | 1.055743 | 2.097627 | 0.001544 | 0.001680 | 0.001680 |
| has_bit_or_test.test | RUN | 0.277826 | 1.063951 | 2.004850 | 0.001526 | 0.001660 | 0.001658 |
| has_bit_or_assign_test.test | RUN | 0.277841 | 1.080535 | 2.043599 | 0.001554 | 0.001678 | 0.001688 |
| has_bit_and_test.test | RUN | 0.275335 | 1.068861 | 2.111969 | 0.001457 | 0.001789 | 0.001468 |
| has_bit_and_assign_test.test | RUN | 0.278356 | 1.048296 | 2.125256 | 0.001672 | 0.001772 | 0.001614 |
| has_binary_classes9_test.test | RUN | 0.303581 | 1.268910 | 2.276206 | 0.001562 | 0.001511 | 0.001650 |
| has_binary_classes8_test.test | RUN | 0.301091 | 1.263183 | 2.272979 | 0.001598 | 0.001590 | 0.001658 |
| has_binary_classes7_test.test | RUN | 0.295652 | 1.252932 | 2.353822 | 0.001537 | 0.001536 | 0.001747 |
| has_binary_classes6_test.test | RUN | 0.290986 | 1.227728 | 2.369051 | 0.001596 | 0.001662 | 0.001702 |
| has_binary_classes5_test.test | RUN | 0.296843 | 1.222913 | 2.223430 | 0.001657 | 0.001674 | 0.001760 |
| has_binary_classes4_test.test | RUN | 0.301321 | 1.268508 | 2.320791 | 0.001558 | 0.001674 | 0.001700 |
| has_binary_classes3_test.test | RUN | 0.295242 | 1.277194 | 2.299078 | 0.001706 | 0.001671 | 0.001679 |
| has_binary_classes2_test.test | RUN | 0.300033 | 1.270942 | 2.294351 | 0.001460 | 0.001725 | 0.001658 |
| has_binary_classes1_test.test | RUN | 0.295388 | 1.256199 | 2.275006 | 0.001508 | 0.001541 | 0.001511 |
| has_binary_classes0_test.test | RUN | 0.297495 | 1.286454 | 2.260642 | 0.001661 | 0.001378 | 0.001393 |
| function_traits_test.test | RUN | 0.137215 | 0.348558 | 0.459531 | 0.001472 | 0.001625 | 0.001560 |
| floating_point_promotion_test.test | RUN | 0.131457 | 0.331566 | 0.467614 | 0.001508 | 0.001722 | 0.001649 |
| extent_test.test | RUN | 0.127898 | 0.334063 | 0.484718 | 0.001496 | 0.001560 | 0.001450 |
| enable_if_test.test | RUN | 0.119637 | 0.282127 | 0.383632 | 0.001442 | 0.001535 | 0.001392 |
| disjunction_test.test | RUN | 0.125622 | 0.294633 | 0.398186 | 0.001684 | 0.001726 | 0.001363 |
| detected_test.test | RUN | 0.122951 | 0.278704 | 0.369862 | 0.001578 | 0.001442 | 0.001579 |
| detected_or_test.test | RUN | 0.124017 | 0.303228 | 0.374639 | 0.001644 | 0.001708 | 0.001440 |
| decay_test.test | RUN | 0.351038 | 1.156057 | 2.247250 | 0.001598 | 0.001690 | 0.001554 |
| cxx14_aliases_test.test | RUN | 0.197770 | 0.432204 | 0.607552 | 0.001500 | 0.001729 | 0.001640 |
| copy_reference_test.test | RUN | 0.125463 | 0.295649 | 0.406553 | 0.001459 | 0.001725 | 0.001612 |
| copy_cv_test.test | RUN | 0.128302 | 0.319787 | 0.439363 | 0.001554 | 0.001632 | 0.001237 |
| copy_cv_ref_test.test | RUN | 0.182467 | 0.520752 | 0.936631 | 0.001317 | 0.001474 | 0.001631 |
| conjunction_test.test | RUN | 0.122382 | 0.298938 | 0.406897 | 0.001631 | 0.001742 | 0.001708 |
| conditional_test.test | RUN | 0.121307 | 0.295914 | 0.406310 | 0.001518 | 0.001653 | 0.001777 |
| common_type_test.test | RUN | 0.167927 | 0.453985 | 0.748856 | 0.001676 | 0.001476 | 0.001493 |
| common_type_sfinae_test.test | RUN | 0.121069 | 0.281500 | 0.355851 | 0.001632 | 0.001470 | 0.001656 |
| common_type_sfinae2_test.test | RUN | 0.126132 | 0.298854 | 0.393068 | 0.001480 | 0.001617 | 0.001500 |
| common_type_6_test.test | RUN | 0.128106 | 0.298428 | 0.406376 | 0.001412 | 0.001625 | 0.001542 |
| common_type_5_test.test | RUN | 0.131843 | 0.292615 | 0.402440 | 0.001642 | 0.001687 | 0.001652 |
| common_type_4_test.test | RUN | 0.137498 | 0.332475 | 0.484647 | 0.001535 | 0.001631 | 0.001419 |
| common_type_3_test.test | RUN | 0.119494 | 0.280075 | 0.343706 | 0.001476 | 0.001383 | 0.001601 |
| common_type_2_test.test | RUN | 0.168922 | 0.444876 | 0.729837 | 0.001409 | 0.001629 | 0.001580 |
| alignment_of_test.test | RUN | 0.136097 | 0.359268 | 0.474771 | 0.001647 | 0.001757 | 0.001411 |
| alignment_of_a2_test.test | RUN | 0.136298 | 0.360326 | 0.472456 | 0.001537 | 0.001562 | 0.001457 |
| aligned_storage_test.test | RUN | 0.137976 | 0.352145 | 0.440963 | 0.001650 | 0.001591 | 0.001725 |
| aligned_storage_empy_test.test | RUN | 0.157778 | 0.391257 | 0.575613 | 0.001730 | 0.001728 | 0.001556 |
| aligned_storage_a2_test.test | RUN | 0.137110 | 0.346857 | 0.428282 | 0.001772 | 0.001878 | 0.001620 |
| add_volatile_test.test | RUN | 0.322735 | 1.040492 | 2.177212 | 0.001553 | 0.001596 | 0.001706 |
| add_rvalue_reference_test.test | RUN | 0.367059 | 1.159537 | 2.463440 | 0.001543 | 0.001619 | 0.001670 |
| add_reference_test.test | RUN | 0.358934 | 1.133277 | 2.421202 | 0.001380 | 0.001677 | 0.001636 |
| add_pointer_test.test | RUN | 0.221986 | 0.643782 | 1.270893 | 0.001604 | 0.001510 | 0.001678 |
| add_lvalue_reference_test.test | RUN | 0.349821 | 1.138215 | 2.408693 | 0.001471 | 0.001768 | 0.001693 |
| add_cv_test.test | RUN | 0.334589 | 1.069425 | 2.313374 | 0.001553 | 0.001526 | 0.001735 |
| add_const_test.test | RUN | 0.335136 | 1.079468 | 2.314367 | 0.001516 | 0.001388 | 0.001633 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.115105 | 0.276931 | 0.364884 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.122257 | 0.283611 | 0.374216 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.114285 | 0.257892 | 0.358597 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.112026 | 0.265445 | 0.336249 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.115237 | 0.268082 | 0.353827 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.115252 | 0.269682 | 0.346354 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.117563 | 0.268411 | 0.334789 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.120544 | 0.262935 | 0.345337 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.127199 | 0.271459 | 0.351108 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.126688 | 0.268583 | 0.347792 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.111455 | 0.266910 | 0.354478 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.114713 | 0.265882 | 0.345446 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.116594 | 0.267702 | 0.343075 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.117033 | 0.269746 | 0.343936 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.117058 | 0.268017 | 0.338221 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.112781 | 0.265100 | 0.343455 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.116128 | 0.264805 | 0.346214 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.114256 | 0.269189 | 0.350977 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.114334 | 0.272431 | 0.346479 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.117157 | 0.265512 | 0.345437 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.115451 | 0.267309 | 0.350008 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.115007 | 0.271878 | 0.353529 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.184017 | 0.568229 | 0.988767 | 0.001585 | 0.001739 | 0.001664 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.178996 | 0.571883 | 0.968049 | 0.001309 | 0.001239 | 0.001557 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.181132 | 0.578982 | 0.973504 | 0.001708 | 0.001332 | 0.001110 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.184541 | 0.576223 | 0.928931 | 0.001602 | 0.001130 | 0.001620 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.115707 | 0.353658 | 0.565221 | 0.001140 | 0.001246 | 0.001168 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.000×, 1.001× | 1.001× |
| clang | 1.014× | 1.004×, 1.023× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001201s | 0.001168s | 0.001176s | byte equality observed |
| add_cv_test.test | 10 | 0.001195s | 0.001174s | 0.001181s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001188s | 0.001192s | 0.001167s | byte equality observed |
| add_pointer_test.test | 10 | 0.001168s | 0.001179s | 0.001164s | byte equality observed |
| add_reference_test.test | 10 | 0.001194s | 0.001167s | 0.001169s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001183s | 0.001174s | 0.001158s | byte equality observed |
| add_volatile_test.test | 10 | 0.001188s | 0.001207s | 0.001182s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001278s | 0.001265s | 0.001270s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001182s | 0.001157s | 0.001158s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001248s | 0.001258s | 0.001263s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001161s | 0.001138s | 0.001159s | byte equality observed |
| alignment_of_test.test | 10 | 0.001181s | 0.001167s | 0.001179s | byte equality observed |
| common_type_2_test.test | 10 | 0.001163s | 0.001179s | 0.001154s | byte equality observed |
| common_type_3_test.test | 10 | 0.001165s | 0.001158s | 0.001153s | byte equality observed |
| common_type_4_test.test | 10 | 0.001166s | 0.001170s | 0.001169s | byte equality observed |
| common_type_5_test.test | 10 | 0.001171s | 0.001175s | 0.001161s | byte equality observed |
| common_type_6_test.test | 10 | 0.001161s | 0.001162s | 0.001173s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001164s | 0.001157s | 0.001170s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001158s | 0.001169s | 0.001163s | byte equality observed |
| common_type_test.test | 10 | 0.001182s | 0.001170s | 0.001176s | byte equality observed |
| conditional_test.test | 10 | 0.001154s | 0.001168s | 0.001160s | byte equality observed |
| conjunction_test.test | 10 | 0.001164s | 0.001159s | 0.001164s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001166s | 0.001180s | 0.001137s | byte equality observed |
| copy_cv_test.test | 10 | 0.001165s | 0.001163s | 0.001170s | byte equality observed |
| copy_reference_test.test | 10 | 0.001157s | 0.001155s | 0.001156s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001170s | 0.001160s | 0.001138s | byte equality observed |
| decay_test.test | 10 | 0.001182s | 0.001175s | 0.001174s | byte equality observed |
| detected_or_test.test | 10 | 0.001163s | 0.001150s | 0.001144s | byte equality observed |
| detected_test.test | 10 | 0.001156s | 0.001150s | 0.001153s | byte equality observed |
| disjunction_test.test | 10 | 0.001166s | 0.001156s | 0.001150s | byte equality observed |
| enable_if_test.test | 10 | 0.001172s | 0.001172s | 0.001191s | byte equality observed |
| extent_test.test | 10 | 0.001163s | 0.001179s | 0.001166s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001142s | 0.001169s | 0.001175s | byte equality observed |
| function_traits_test.test | 10 | 0.001165s | 0.001162s | 0.001147s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001157s | 0.001157s | 0.001184s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001172s | 0.001157s | 0.001189s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001165s | 0.001170s | 0.001158s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001159s | 0.001164s | 0.001161s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001182s | 0.001169s | 0.001159s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001174s | 0.001158s | 0.001150s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001172s | 0.001156s | 0.001171s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001168s | 0.001154s | 0.001149s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001155s | 0.001154s | 0.001155s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001172s | 0.001163s | 0.001154s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001165s | 0.001160s | 0.001164s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001180s | 0.001141s | 0.001133s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001165s | 0.001187s | 0.001159s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001184s | 0.001149s | 0.001161s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001161s | 0.001160s | 0.001154s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001171s | 0.001168s | 0.001169s | byte equality observed |
| has_complement_test.test | 10 | 0.001165s | 0.001162s | 0.001170s | byte equality observed |
| has_dereference_test.test | 10 | 0.001164s | 0.001168s | 0.001161s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001182s | 0.001172s | 0.001147s | byte equality observed |
| has_divides_test.test | 10 | 0.001170s | 0.001160s | 0.001142s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001180s | 0.001164s | 0.001158s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001171s | 0.001158s | 0.001154s | byte equality observed |
| has_greater_test.test | 10 | 0.001170s | 0.001155s | 0.001185s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001160s | 0.001155s | 0.001184s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001174s | 0.001173s | 0.001150s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001164s | 0.001160s | 0.001153s | byte equality observed |
| has_less_test.test | 10 | 0.001151s | 0.001132s | 0.001164s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001168s | 0.001164s | 0.001168s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001166s | 0.001165s | 0.001158s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001174s | 0.001168s | 0.001174s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001182s | 0.001178s | 0.001161s | byte equality observed |
| has_minus_test.test | 10 | 0.001171s | 0.001168s | 0.001145s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001169s | 0.001154s | 0.001169s | byte equality observed |
| has_modulus_test.test | 10 | 0.001170s | 0.001177s | 0.001155s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001173s | 0.001159s | 0.001188s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001166s | 0.001143s | 0.001160s | byte equality observed |
| has_negate_test.test | 10 | 0.001193s | 0.001174s | 0.001166s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001163s | 0.001146s | 0.001161s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001161s | 0.001174s | 0.001162s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001162s | 0.001166s | 0.001180s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001170s | 0.001180s | 0.001157s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001176s | 0.001182s | 0.001169s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001177s | 0.001171s | 0.001189s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001159s | 0.001164s | 0.001171s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001175s | 0.001152s | 0.001178s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001194s | 0.001167s | 0.001151s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001181s | 0.001152s | 0.001151s | byte equality observed |
| has_plus_test.test | 10 | 0.001152s | 0.001174s | 0.001171s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001158s | 0.001169s | 0.001162s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001187s | 0.001163s | 0.001175s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001159s | 0.001157s | 0.001168s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001186s | 0.001179s | 0.001156s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001165s | 0.001163s | 0.001149s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001164s | 0.001185s | 0.001148s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001153s | 0.001157s | 0.001172s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001170s | 0.001159s | 0.001151s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001169s | 0.001169s | 0.001141s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001165s | 0.001179s | 0.001155s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001150s | 0.001189s | 0.001169s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001141s | 0.001167s | 0.001169s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001162s | 0.001184s | 0.001172s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001180s | 0.001169s | 0.001167s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001226s | 0.001222s | 0.001223s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001207s | 0.001228s | 0.001233s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001232s | 0.001225s | 0.001249s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001162s | 0.001193s | 0.001138s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001171s | 0.001152s | 0.001157s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001170s | 0.001183s | 0.001170s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001172s | 0.001170s | 0.001151s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001173s | 0.001165s | 0.001153s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001155s | 0.001163s | 0.001158s | byte equality observed |
| integral_constant_test.test | 10 | 0.000529s | 0.000532s | 0.001162s | byte equality observed |
| is_abstract_test.test | 10 | 0.001171s | 0.001164s | 0.001150s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001154s | 0.001168s | 0.001165s | byte equality observed |
| is_array_test.test | 10 | 0.001158s | 0.001163s | 0.001147s | byte equality observed |
| is_assignable_test.test | 10 | 0.001172s | 0.001178s | 0.001129s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001147s | 0.001173s | 0.001175s | byte equality observed |
| is_base_of_test.test | 10 | 0.001179s | 0.001158s | 0.001156s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001169s | 0.001184s | 0.001166s | byte equality observed |
| is_class_test.test | 10 | 0.001165s | 0.001194s | 0.001143s | byte equality observed |
| is_complete_test.test | 10 | 0.001160s | 0.001176s | 0.001165s | byte equality observed |
| is_complex_test.test | 10 | 0.001170s | 0.001189s | 0.001183s | byte equality observed |
| is_compound_test.test | 10 | 0.001170s | 0.001189s | 0.001142s | byte equality observed |
| is_const_test.test | 10 | 0.001159s | 0.001163s | 0.001169s | byte equality observed |
| is_constructible_test.test | 10 | 0.001178s | 0.001163s | 0.001149s | byte equality observed |
| is_convertible_test.test | 9 | 0.001160s | 0.001138s | 0.001156s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001159s | 0.001165s | 0.001147s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001166s | 0.001157s | 0.001144s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001170s | 0.001151s | 0.001150s | byte equality observed |
| is_destructible_test.test | 10 | 0.001173s | 0.001179s | 0.001169s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001162s | 0.001171s | 0.001159s | byte equality observed |
| is_detected_test.test | 10 | 0.001172s | 0.001174s | 0.001145s | byte equality observed |
| is_empty_test.test | 10 | 0.001173s | 0.001144s | 0.001164s | byte equality observed |
| is_enum_test.test | 10 | 0.001156s | 0.001173s | 0.001157s | byte equality observed |
| is_final_test.test | 10 | 0.001157s | 0.001178s | 0.001172s | byte equality observed |
| is_float_test.test | 10 | 0.001163s | 0.001150s | 0.001182s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001161s | 0.001176s | 0.001187s | byte equality observed |
| is_function_test.test | 10 | 0.001151s | 0.001150s | 0.001145s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001166s | 0.001155s | 0.001147s | byte equality observed |
| is_integral_test.test | 10 | 0.001171s | 0.001170s | 0.001177s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001155s | 0.001151s | 0.001188s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001168s | 0.001173s | 0.001169s | byte equality observed |
| is_member_func_test.test | 10 | 0.001186s | 0.001167s | 0.001144s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001175s | 0.001156s | 0.001138s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001165s | 0.001163s | 0.001186s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001151s | 0.001164s | 0.001158s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001166s | 0.001180s | 0.001182s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001155s | 0.001187s | 0.001184s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001176s | 0.001145s | 0.001178s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001170s | 0.001172s | 0.001175s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001167s | 0.001158s | 0.001172s | byte equality observed |
| is_object_test.test | 10 | 0.001164s | 0.001150s | 0.001157s | byte equality observed |
| is_pod_test.test | 10 | 0.001159s | 0.001175s | 0.001154s | byte equality observed |
| is_pointer_test.test | 10 | 0.001169s | 0.001167s | 0.001165s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001161s | 0.001168s | 0.001143s | byte equality observed |
| is_reference_test.test | 10 | 0.001149s | 0.001168s | 0.001162s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001152s | 0.001178s | 0.001146s | byte equality observed |
| is_same_test.test | 10 | 0.001165s | 0.001173s | 0.001136s | byte equality observed |
| is_scalar_test.test | 10 | 0.001156s | 0.001202s | 0.001174s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001167s | 0.001189s | 0.001183s | byte equality observed |
| is_signed_test.test | 10 | 0.001159s | 0.001182s | 0.001187s | byte equality observed |
| is_stateless_test.test | 10 | 0.001173s | 0.001171s | 0.001193s | byte equality observed |
| is_swappable_test.test | 8 | 0.001173s | 0.001191s | 0.001147s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001197s | 0.001215s | 0.001206s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001172s | 0.001145s | 0.001161s | byte equality observed |
| is_union_test.test | 10 | 0.001169s | 0.001160s | 0.001175s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001148s | 0.001169s | 0.001200s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001176s | 0.001133s | 0.001153s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001169s | 0.001197s | 0.001155s | byte equality observed |
| is_void_test.test | 10 | 0.001160s | 0.001162s | 0.001187s | byte equality observed |
| is_volatile_test.test | 10 | 0.001161s | 0.001178s | 0.001153s | byte equality observed |
| make_signed_test.test | 10 | 0.001173s | 0.001177s | 0.001147s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001156s | 0.001150s | 0.001168s | byte equality observed |
| make_void_test.test | 10 | 0.001168s | 0.001160s | 0.001156s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000528s | 0.000528s | 0.001150s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000522s | 0.000510s | 0.001175s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000527s | 0.000516s | 0.001150s | byte equality observed |
| negation_test.test | 10 | 0.001192s | 0.001164s | 0.001161s | byte equality observed |
| promote_basic_test.test | 10 | 0.000527s | 0.000518s | 0.001170s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000524s | 0.000519s | 0.001135s | byte equality observed |
| promote_enum_test.test | 10 | 0.000519s | 0.000521s | 0.001151s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000536s | 0.000524s | 0.001156s | byte equality observed |
| rank_test.test | 10 | 0.001178s | 0.001197s | 0.001163s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001178s | 0.001182s | 0.001154s | byte equality observed |
| remove_bounds_test.test | 9 | 0.001182s | 0.001167s | 0.001154s | byte equality observed |
| remove_const_test.test | 9 | 0.001166s | 0.001155s | 0.001151s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001156s | 0.001164s | 0.001178s | byte equality observed |
| remove_cv_test.test | 10 | 0.001180s | 0.001139s | 0.001165s | byte equality observed |
| remove_extent_test.test | 10 | 0.001179s | 0.001184s | 0.001164s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001199s | 0.001184s | 0.001155s | byte equality observed |
| remove_reference_test.test | 10 | 0.001168s | 0.001165s | 0.001186s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001164s | 0.001172s | 0.001144s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001166s | 0.001178s | 0.001171s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001174s | 0.001147s | 0.001165s | byte equality observed |
| tricky_function_type_test.test | 9 | 0.001176s | 0.001183s | 0.001156s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001173s | 0.001171s | 0.001182s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001174s | 0.001183s | 0.001163s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001156s | 0.001161s | 0.001158s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001152s | 0.001174s | 0.001144s | byte equality observed |
| type_identity_test.test | 10 | 0.001193s | 0.001188s | 0.001184s | byte equality observed |
| type_traits_test.test | 10 | 0.000538s | 0.000535s | 0.001168s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001285s | 0.001303s | 0.001284s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
