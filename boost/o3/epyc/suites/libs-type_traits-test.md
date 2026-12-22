# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.126845 | 0.330585 | 0.517571 | 0.001613 | 0.001868 | 0.001642 |
| type_traits_test.test | RUN | 0.169509 | 0.346704 | 0.517958 | 0.000632 | 0.000660 | 0.001134 |
| type_identity_test.test | RUN | 0.365567 | 1.215440 | 2.948285 | 0.001555 | 0.001932 | 0.001530 |
| tricky_rvalue_test.test | RUN | 0.114191 | 0.266990 | 0.401543 | 0.001685 | 0.004070 | 0.001554 |
| tricky_partial_spec_test.test | RUN | 0.140107 | 0.384512 | 0.689616 | 0.001468 | 0.001929 | 0.001582 |
| tricky_is_enum_test.test | RUN | 0.109533 | 0.255125 | 0.368960 | 0.001582 | 0.001659 | 0.001767 |
| tricky_incomplete_type_test.test | RUN | 0.181778 | 0.390792 | 0.596169 | 0.001568 | 0.001568 | 0.001748 |
| tricky_function_type_test.test | RUN | 0.145581 | 0.423649 | 0.709328 | 0.001777 | 0.001495 | 0.001770 |
| tricky_add_pointer_test.test | RUN | 0.227621 | 0.710167 | 1.674819 | 0.001681 | 0.001857 | 0.001823 |
| tricky_abstract_type_test.test | RUN | 0.115030 | 0.269734 | 0.391033 | 0.001632 | 0.001601 | 0.001944 |
| remove_volatile_test.test | RUN | 0.318288 | 1.007530 | 2.606072 | 0.001749 | 0.001699 | 0.001868 |
| remove_reference_test.test | RUN | 0.334043 | 1.055483 | 2.779394 | 0.001642 | 0.001822 | 0.001774 |
| remove_pointer_test.test | RUN | 0.352307 | 1.119533 | 2.887000 | 0.001628 | 0.001756 | 0.001764 |
| remove_extent_test.test | RUN | 0.341498 | 1.065025 | 2.780363 | 0.001724 | 0.001877 | 0.001848 |
| remove_cv_test.test | RUN | 0.332931 | 1.088693 | 2.772253 | 0.001744 | 0.001902 | 0.001848 |
| remove_cv_ref_test.test | RUN | 0.736736 | 2.534754 | 6.617765 | 0.001588 | 0.001491 | 0.001300 |
| remove_const_test.test | RUN | 0.326528 | 1.004402 | 2.664329 | 0.001693 | 0.001854 | 0.001923 |
| remove_bounds_test.test | RUN | 0.338369 | 1.063731 | 2.773064 | 0.001521 | 0.001634 | 0.001744 |
| remove_all_extents_test.test | RUN | 0.338598 | 1.068330 | 2.659075 | 0.001733 | 0.001281 | 0.001714 |
| rank_test.test | RUN | 0.120178 | 0.270023 | 0.411600 | 0.001365 | 0.001863 | 0.001787 |
| promote_mpl_test.test | RUN | 0.094450 | 0.232528 | 0.284796 | 0.000667 | 0.000696 | 0.001743 |
| promote_enum_test.test | RUN | 0.021799 | 0.062286 | 0.072438 | 0.000733 | 0.000696 | 0.001292 |
| promote_enum_msvc_bug_test.test | RUN | 0.018810 | 0.053697 | 0.058359 | 0.000680 | 0.000575 | 0.001370 |
| promote_basic_test.test | RUN | 0.024288 | 0.066966 | 0.067853 | 0.000596 | 0.000751 | 0.001578 |
| negation_test.test | RUN | 0.107715 | 0.231421 | 0.375003 | 0.001554 | 0.001456 | 0.001528 |
| mpl_interop_test3.test | RUN | 0.087469 | 0.222712 | 0.260964 | 0.000597 | 0.000597 | 0.001241 |
| mpl_interop_test2.test | RUN | 0.033201 | 0.064848 | 0.065819 | 0.000607 | 0.000745 | 0.001763 |
| mpl_interop_test1.test | RUN | 0.017077 | 0.048457 | 0.053715 | 0.000571 | 0.000813 | 0.001535 |
| make_void_test.test | RUN | 0.115308 | 0.263663 | 0.396115 | 0.001374 | 0.001747 | 0.001850 |
| make_unsigned_test.test | RUN | 0.135475 | 0.344636 | 0.545904 | 0.001549 | 0.001791 | 0.001717 |
| make_signed_test.test | RUN | 0.135502 | 0.337602 | 0.586816 | 0.001218 | 0.001460 | 0.001376 |
| is_volatile_test.test | RUN | 0.118778 | 0.315235 | 0.440494 | 0.001287 | 0.001812 | 0.001792 |
| is_void_test.test | RUN | 0.117081 | 0.273118 | 0.394990 | 0.001766 | 0.001705 | 0.001609 |
| is_virtual_base_of_test.test | RUN | 0.133284 | 0.352532 | 0.612353 | 0.001398 | 0.001562 | 0.001460 |
| is_unsigned_test.test | RUN | 0.118397 | 0.287207 | 0.474362 | 0.001544 | 0.001691 | 0.001624 |
| is_unscoped_enum_test.test | RUN | 0.114805 | 0.249123 | 0.344205 | 0.001329 | 0.001703 | 0.001438 |
| is_union_test.test | RUN | 0.127282 | 0.319211 | 0.543544 | 0.001532 | 0.001921 | 0.001783 |
| is_unbounded_array_test.test | RUN | 0.115196 | 0.268222 | 0.430035 | 0.001511 | 0.001827 | 0.001625 |
| is_trivially_copyable_test.test | RUN | 0.186425 | 0.552169 | 1.082440 | 0.001648 | 0.001646 | 0.001637 |
| is_swappable_test.test | RUN | 0.155823 | 0.437862 | 0.793564 | 0.001561 | 0.001906 | 0.001774 |
| is_stateless_test.test | RUN | 0.177285 | 0.487747 | 0.875999 | 0.001495 | 0.001735 | 0.001786 |
| is_signed_test.test | RUN | 0.119108 | 0.276363 | 0.454282 | 0.001552 | 0.001644 | 0.001673 |
| is_scoped_enum_test.test | RUN | 0.117551 | 0.249650 | 0.347922 | 0.001469 | 0.001666 | 0.001568 |
| is_scalar_test.test | RUN | 0.153785 | 0.442623 | 0.825203 | 0.001648 | 0.001627 | 0.001371 |
| is_same_test.test | RUN | 0.115636 | 0.264306 | 0.382261 | 0.001688 | 0.001504 | 0.001767 |
| is_rvalue_reference_test.test | RUN | 0.121528 | 0.299441 | 0.497831 | 0.001380 | 0.001697 | 0.001384 |
| is_reference_test.test | RUN | 0.119813 | 0.304259 | 0.471491 | 0.001466 | 0.001716 | 0.001595 |
| is_polymorphic_test.test | RUN | 0.125111 | 0.326749 | 0.516620 | 0.001798 | 0.001597 | 0.001728 |
| is_pointer_test.test | RUN | 0.125651 | 0.318611 | 0.514760 | 0.001835 | 0.001462 | 0.001386 |
| is_pod_test.test | RUN | 0.165767 | 0.508969 | 0.954605 | 0.001411 | 0.001630 | 0.001729 |
| is_object_test.test | RUN | 0.115474 | 0.274431 | 0.402881 | 0.001480 | 0.001542 | 0.001627 |
| is_nothrow_swappable_test.test | RUN | 0.170326 | 0.472370 | 0.883676 | 0.001723 | 0.001701 | 0.001745 |
| is_nothrow_move_constructible_test.test | RUN | 0.164102 | 0.493025 | 0.953029 | 0.001499 | 0.001266 | 0.001352 |
| is_nothrow_move_assignable_test.test | RUN | 0.163685 | 0.495305 | 0.955514 | 0.001584 | 0.002890 | 0.001432 |
| is_noncopyable_test.test | RUN | 0.117977 | 0.278457 | 0.385045 | 0.001468 | 0.001713 | 0.001780 |
| is_member_pointer_test.test | RUN | 0.118962 | 0.298905 | 0.406376 | 0.001601 | 0.001785 | 0.001791 |
| is_member_obj_test.test | RUN | 0.117375 | 0.304854 | 0.439893 | 0.001487 | 0.001426 | 0.001532 |
| is_member_func_test.test | RUN | 0.119046 | 0.285586 | 0.463515 | 0.001434 | 0.001548 | 0.001512 |
| is_lvalue_reference_test.test | RUN | 0.123495 | 0.310043 | 0.498366 | 0.001569 | 0.001808 | 0.001602 |
| is_list_constructible_test.test | RUN | 0.141583 | 0.351448 | 0.543152 | 0.001663 | 0.001741 | 0.001848 |
| is_integral_test.test | RUN | 0.149955 | 0.438501 | 0.756703 | 0.001412 | 0.001664 | 0.001835 |
| is_fundamental_test.test | RUN | 0.147896 | 0.439504 | 0.790658 | 0.001522 | 0.001495 | 0.001462 |
| is_function_test.test | RUN | 0.119679 | 0.280758 | 0.462296 | 0.001520 | 0.001810 | 0.001743 |
| is_floating_point_test.test | RUN | 0.127050 | 0.307532 | 0.523918 | 0.001605 | 0.001664 | 0.001537 |
| is_float_test.test | RUN | 0.120151 | 0.315445 | 0.490562 | 0.001402 | 0.001773 | 0.001720 |
| is_final_test.test | RUN | 0.121217 | 0.308238 | 0.514383 | 0.001428 | 0.001664 | 0.001491 |
| is_enum_test.test | RUN | 0.114080 | 0.270279 | 0.407224 | 0.001250 | 0.001456 | 0.001653 |
| is_empty_test.test | RUN | 0.125093 | 0.278434 | 0.428620 | 0.001757 | 0.001830 | 0.001375 |
| is_detected_test.test | RUN | 0.108822 | 0.245643 | 0.349852 | 0.001622 | 0.001845 | 0.001710 |
| is_detected_exact_test.test | RUN | 0.109916 | 0.244612 | 0.346637 | 0.001897 | 0.001697 | 0.001728 |
| is_destructible_test.test | RUN | 0.161564 | 0.489439 | 0.927922 | 0.001644 | 0.001815 | 0.001662 |
| is_default_constr_test.test | RUN | 0.165780 | 0.518687 | 0.944895 | 0.001657 | 0.001504 | 0.001482 |
| is_copy_constructible_test.test | RUN | 0.190238 | 0.524494 | 0.995262 | 0.001747 | 0.001712 | 0.001550 |
| is_copy_assignable_test.test | RUN | 0.187504 | 0.517402 | 0.979837 | 0.001464 | 0.001693 | 0.001837 |
| is_convertible_test.test | RUN | 0.173910 | 0.461441 | 0.797526 | 0.001511 | 0.001881 | 0.001386 |
| is_constructible_test.test | RUN | 0.136448 | 0.332869 | 0.587825 | 0.001519 | 0.001680 | 0.001525 |
| is_const_test.test | RUN | 0.122262 | 0.286724 | 0.458692 | 0.001535 | 0.001756 | 0.001690 |
| is_compound_test.test | RUN | 0.112280 | 0.253582 | 0.381187 | 0.001666 | 0.001759 | 0.001653 |
| is_complex_test.test | RUN | 0.149726 | 0.335487 | 0.480875 | 0.001575 | 0.001795 | 0.001644 |
| is_complete_test.test | RUN | 0.134447 | 0.348978 | 0.589524 | 0.001494 | 0.001218 | 0.001572 |
| is_class_test.test | RUN | 0.124160 | 0.288653 | 0.504924 | 0.001469 | 0.001742 | 0.001574 |
| is_bounded_array_test.test | RUN | 0.116502 | 0.283129 | 0.388943 | 0.001479 | 0.001716 | 0.001566 |
| is_base_of_test.test | RUN | 0.124150 | 0.296223 | 0.466662 | 0.001629 | 0.001806 | 0.001794 |
| is_base_and_derived_test.test | RUN | 0.122448 | 0.286593 | 0.486368 | 0.001376 | 0.001640 | 0.001550 |
| is_assignable_test.test | RUN | 0.149978 | 0.415302 | 0.695836 | 0.001579 | 0.001788 | 0.001835 |
| is_array_test.test | RUN | 0.115897 | 0.293696 | 0.477968 | 0.001588 | 0.001742 | 0.001488 |
| is_arithmetic_test.test | RUN | 0.147803 | 0.419007 | 0.727192 | 0.001588 | 0.001728 | 0.001776 |
| is_abstract_test.test | RUN | 0.273101 | 1.195607 | 2.552341 | 0.001584 | 0.001488 | 0.001858 |
| integral_constant_test.test | RUN | 0.017484 | 0.046604 | 0.053873 | 0.000815 | 0.000821 | 0.001782 |
| has_virtual_destructor_test.test | RUN | 0.125555 | 0.321256 | 0.528926 | 0.001730 | 0.001850 | 0.001836 |
| has_unary_plus_test.test | RUN | 0.253754 | 1.298303 | 2.043839 | 0.001614 | 0.001734 | 0.001417 |
| has_unary_minus_test.test | RUN | 0.248924 | 1.211977 | 1.922007 | 0.001430 | 0.001715 | 0.001898 |
| has_trivial_move_constructor_test.test | RUN | 0.167470 | 0.504533 | 0.987081 | 0.001568 | 0.001676 | 0.001770 |
| has_trivial_move_assign_test.test | RUN | 0.168636 | 0.462948 | 0.901921 | 0.001588 | 0.001693 | 0.001856 |
| has_trivial_destructor_test.test | RUN | 0.167545 | 0.486832 | 0.964010 | 0.001693 | 0.001501 | 0.001739 |
| has_trivial_copy_test.test | RUN | 0.171141 | 0.531631 | 1.015756 | 0.001645 | 0.001836 | 0.001703 |
| has_trivial_constr_test.test | RUN | 0.173316 | 0.533075 | 0.941517 | 0.001654 | 0.001864 | 0.001843 |
| has_trivial_assign_test.test | RUN | 0.171375 | 0.535430 | 0.985890 | 0.001713 | 0.001921 | 0.001972 |
| has_right_shift_test.test | RUN | 0.267908 | 1.015840 | 2.091716 | 0.001758 | 0.001720 | 0.001407 |
| has_right_shift_assign_test.test | RUN | 0.250571 | 0.892370 | 1.985207 | 0.001660 | 0.001638 | 0.001737 |
| has_prefix_classes3_test.test | RUN | 0.181096 | 0.555506 | 1.049869 | 0.002770 | 0.001743 | 0.001863 |
| has_prefix_classes2_test.test | RUN | 0.182191 | 0.548145 | 1.007417 | 0.001636 | 0.001700 | 0.001772 |
| has_prefix_classes1_test.test | RUN | 0.181423 | 0.547840 | 1.054369 | 0.001485 | 0.001853 | 0.001723 |
| has_prefix_classes0_test.test | RUN | 0.180000 | 0.534274 | 1.002907 | 0.001456 | 0.001625 | 0.001772 |
| has_pre_increment_test.test | RUN | 0.252742 | 1.262142 | 1.986397 | 0.001508 | 0.001712 | 0.001721 |
| has_pre_decrement_test.test | RUN | 0.252002 | 1.279712 | 1.976580 | 0.001547 | 0.001875 | 0.001582 |
| has_postfix_classes3_test.test | RUN | 0.179046 | 0.535718 | 1.011964 | 0.001729 | 0.001724 | 0.001815 |
| has_postfix_classes2_test.test | RUN | 0.182168 | 0.550439 | 0.990775 | 0.001604 | 0.001650 | 0.001802 |
| has_postfix_classes1_test.test | RUN | 0.184275 | 0.576021 | 0.920258 | 0.001655 | 0.001934 | 0.001786 |
| has_postfix_classes0_test.test | RUN | 0.177814 | 0.573025 | 1.006480 | 0.001509 | 0.001710 | 0.001535 |
| has_post_increment_test.test | RUN | 0.252013 | 1.299959 | 2.049451 | 0.001779 | 0.001810 | 0.001823 |
| has_post_decrement_test.test | RUN | 0.251189 | 1.324528 | 2.009306 | 0.001520 | 0.001644 | 0.001460 |
| has_plus_test.test | RUN | 0.253587 | 0.931553 | 1.948280 | 0.001691 | 0.001644 | 0.001724 |
| has_plus_assign_test.test | RUN | 0.258743 | 0.909241 | 2.009920 | 0.001538 | 0.001566 | 0.001556 |
| has_operator_new_test.test | RUN | 0.165874 | 0.478903 | 0.933197 | 0.001796 | 0.001712 | 0.001660 |
| has_nothrow_destructor_test.test | RUN | 0.171268 | 0.562109 | 0.984042 | 0.001483 | 0.001743 | 0.001425 |
| has_nothrow_copy_test.test | RUN | 0.168878 | 0.500654 | 0.888673 | 0.001496 | 0.001849 | 0.001817 |
| has_nothrow_constr_test.test | RUN | 0.160671 | 0.513983 | 0.947896 | 0.001518 | 0.001625 | 0.001852 |
| has_nothrow_assign_test.test | RUN | 0.163605 | 0.497651 | 0.958615 | 0.001634 | 0.001775 | 0.001532 |
| has_not_equal_to_test.test | RUN | 0.255239 | 1.256136 | 1.977246 | 0.001686 | 0.001644 | 0.001896 |
| has_negate_test.test | RUN | 0.240110 | 0.920822 | 1.922886 | 0.001556 | 0.001640 | 0.001807 |
| has_multiplies_test.test | RUN | 0.252553 | 0.940601 | 1.962563 | 0.001446 | 0.001470 | 0.001644 |
| has_multiplies_assign_test.test | RUN | 0.253543 | 0.919187 | 1.961121 | 0.001682 | 0.001908 | 0.001408 |
| has_modulus_test.test | RUN | 0.253681 | 1.002977 | 2.001857 | 0.001479 | 0.001730 | 0.001884 |
| has_modulus_assign_test.test | RUN | 0.253266 | 1.004218 | 1.919733 | 0.001523 | 0.001538 | 0.001852 |
| has_minus_test.test | RUN | 0.253351 | 1.012781 | 2.043816 | 0.001459 | 0.001644 | 0.001599 |
| has_minus_assign_test.test | RUN | 0.254511 | 0.941096 | 2.009469 | 0.001775 | 0.001592 | 0.001672 |
| has_logical_or_test.test | RUN | 0.254148 | 0.925050 | 2.019208 | 0.001698 | 0.001460 | 0.001718 |
| has_logical_not_test.test | RUN | 0.248377 | 0.901254 | 1.888216 | 0.001513 | 0.001743 | 0.001592 |
| has_logical_and_test.test | RUN | 0.255603 | 1.010659 | 2.030257 | 0.001480 | 0.001790 | 0.001668 |
| has_less_test.test | RUN | 0.245700 | 1.258582 | 2.034450 | 0.001824 | 0.001860 | 0.001214 |
| has_less_equal_test.test | RUN | 0.255182 | 1.238180 | 2.039367 | 0.001634 | 0.001667 | 0.001515 |
| has_left_shift_test.test | RUN | 0.278812 | 1.167572 | 2.461892 | 0.001584 | 0.001803 | 0.001758 |
| has_left_shift_assign_test.test | RUN | 0.250766 | 0.989198 | 2.018310 | 0.001545 | 0.001688 | 0.001482 |
| has_greater_test.test | RUN | 0.253989 | 1.272530 | 2.028652 | 0.001769 | 0.001758 | 0.001606 |
| has_greater_equal_test.test | RUN | 0.257581 | 1.239971 | 1.981943 | 0.001569 | 0.001636 | 0.001786 |
| has_equal_to_test.test | RUN | 0.256188 | 1.284896 | 2.068795 | 0.001587 | 0.001776 | 0.001661 |
| has_divides_test.test | RUN | 0.250692 | 0.976837 | 1.973405 | 0.001290 | 0.001645 | 0.001399 |
| has_divides_assign_test.test | RUN | 0.254274 | 0.953461 | 1.952202 | 0.001732 | 0.001945 | 0.001660 |
| has_dereference_test.test | RUN | 0.246087 | 0.981733 | 1.944014 | 0.001726 | 0.001856 | 0.001797 |
| has_complement_test.test | RUN | 0.244505 | 1.265451 | 1.944237 | 0.001319 | 0.001918 | 0.001778 |
| has_bit_xor_test.test | RUN | 0.246337 | 0.940997 | 2.013242 | 0.001378 | 0.002128 | 0.001687 |
| has_bit_xor_assign_test.test | RUN | 0.251489 | 0.945063 | 2.031065 | 0.001701 | 0.001949 | 0.001427 |
| has_bit_or_test.test | RUN | 0.246308 | 0.962121 | 1.966366 | 0.001410 | 0.001941 | 0.001730 |
| has_bit_or_assign_test.test | RUN | 0.247821 | 0.925935 | 1.942527 | 0.001384 | 0.001664 | 0.001549 |
| has_bit_and_test.test | RUN | 0.246098 | 0.993768 | 2.025920 | 0.001749 | 0.001918 | 0.001459 |
| has_bit_and_assign_test.test | RUN | 0.250706 | 0.999745 | 2.018521 | 0.001720 | 0.001820 | 0.001365 |
| has_binary_classes9_test.test | RUN | 0.268634 | 1.068206 | 2.196720 | 0.001467 | 0.001696 | 0.001866 |
| has_binary_classes8_test.test | RUN | 0.269652 | 1.091787 | 2.180323 | 0.001628 | 0.001546 | 0.001864 |
| has_binary_classes7_test.test | RUN | 0.267386 | 1.143258 | 2.153817 | 0.001354 | 0.001970 | 0.001659 |
| has_binary_classes6_test.test | RUN | 0.267016 | 1.071701 | 2.273988 | 0.001724 | 0.001840 | 0.001702 |
| has_binary_classes5_test.test | RUN | 0.264098 | 1.075263 | 2.261545 | 0.001622 | 0.001681 | 0.001789 |
| has_binary_classes4_test.test | RUN | 0.266440 | 1.094516 | 2.177847 | 0.001646 | 0.001573 | 0.001827 |
| has_binary_classes3_test.test | RUN | 0.266915 | 1.154143 | 2.199230 | 0.001605 | 0.001891 | 0.001786 |
| has_binary_classes2_test.test | RUN | 0.274435 | 1.137327 | 2.141708 | 0.001854 | 0.001872 | 0.001606 |
| has_binary_classes1_test.test | RUN | 0.270156 | 1.123836 | 2.202553 | 0.001419 | 0.001900 | 0.001371 |
| has_binary_classes0_test.test | RUN | 0.264093 | 1.190413 | 2.120019 | 0.001663 | 0.001912 | 0.001532 |
| function_traits_test.test | RUN | 0.123387 | 0.303787 | 0.476888 | 0.001522 | 0.001690 | 0.001608 |
| floating_point_promotion_test.test | RUN | 0.118763 | 0.281844 | 0.445678 | 0.001734 | 0.001927 | 0.001386 |
| extent_test.test | RUN | 0.118765 | 0.281698 | 0.456496 | 0.001473 | 0.001830 | 0.001504 |
| enable_if_test.test | RUN | 0.111038 | 0.244616 | 0.362692 | 0.001938 | 0.001858 | 0.001636 |
| disjunction_test.test | RUN | 0.110747 | 0.263956 | 0.404674 | 0.001516 | 0.001759 | 0.001431 |
| detected_test.test | RUN | 0.114975 | 0.244288 | 0.323474 | 0.001704 | 0.001900 | 0.001733 |
| detected_or_test.test | RUN | 0.114397 | 0.259713 | 0.411683 | 0.001599 | 0.001693 | 0.001355 |
| decay_test.test | RUN | 0.314637 | 1.001196 | 2.376034 | 0.001549 | 0.001624 | 0.001325 |
| cxx14_aliases_test.test | RUN | 0.178482 | 0.377492 | 0.631967 | 0.001512 | 0.001536 | 0.001784 |
| copy_reference_test.test | RUN | 0.111618 | 0.263417 | 0.381954 | 0.001676 | 0.001762 | 0.001631 |
| copy_cv_test.test | RUN | 0.120181 | 0.274085 | 0.418027 | 0.001467 | 0.001829 | 0.001519 |
| copy_cv_ref_test.test | RUN | 0.168789 | 0.442598 | 0.879857 | 0.001516 | 0.001665 | 0.001741 |
| conjunction_test.test | RUN | 0.114918 | 0.259998 | 0.391480 | 0.001488 | 0.001580 | 0.001666 |
| conditional_test.test | RUN | 0.112318 | 0.247775 | 0.380465 | 0.001618 | 0.001696 | 0.001839 |
| common_type_test.test | RUN | 0.153300 | 0.391900 | 0.795084 | 0.001687 | 0.001660 | 0.001628 |
| common_type_sfinae_test.test | RUN | 0.112281 | 0.241382 | 0.312058 | 0.001656 | 0.001708 | 0.001764 |
| common_type_sfinae2_test.test | RUN | 0.116113 | 0.262603 | 0.344201 | 0.001453 | 0.001610 | 0.001824 |
| common_type_6_test.test | RUN | 0.118178 | 0.262653 | 0.376564 | 0.001617 | 0.001549 | 0.003534 |
| common_type_5_test.test | RUN | 0.122156 | 0.253983 | 0.426412 | 0.001692 | 0.001723 | 0.001299 |
| common_type_4_test.test | RUN | 0.126585 | 0.290782 | 0.487407 | 0.001523 | 0.001838 | 0.001786 |
| common_type_3_test.test | RUN | 0.110465 | 0.251860 | 0.320426 | 0.001550 | 0.001621 | 0.001802 |
| common_type_2_test.test | RUN | 0.151802 | 0.374537 | 0.696787 | 0.001672 | 0.001787 | 0.001541 |
| alignment_of_test.test | RUN | 0.121796 | 0.305250 | 0.469271 | 0.001564 | 0.001696 | 0.001305 |
| alignment_of_a2_test.test | RUN | 0.122572 | 0.299799 | 0.472305 | 0.001506 | 0.001838 | 0.001728 |
| aligned_storage_test.test | RUN | 0.125142 | 0.306004 | 0.412999 | 0.001632 | 0.001964 | 0.001680 |
| aligned_storage_empy_test.test | RUN | 0.140752 | 0.343305 | 0.564854 | 0.001544 | 0.001835 | 0.001541 |
| aligned_storage_a2_test.test | RUN | 0.124257 | 0.289500 | 0.424715 | 0.001638 | 0.002040 | 0.001883 |
| add_volatile_test.test | RUN | 0.288449 | 0.876880 | 2.196399 | 0.001560 | 0.001724 | 0.001808 |
| add_rvalue_reference_test.test | RUN | 0.320298 | 0.979543 | 2.493229 | 0.001472 | 0.001582 | 0.001818 |
| add_reference_test.test | RUN | 0.313946 | 0.961371 | 2.505830 | 0.001674 | 0.001748 | 0.001816 |
| add_pointer_test.test | RUN | 0.198481 | 0.552737 | 1.281852 | 0.001504 | 0.001543 | 0.001754 |
| add_lvalue_reference_test.test | RUN | 0.314633 | 0.970584 | 2.480731 | 0.001590 | 0.001651 | 0.001671 |
| add_cv_test.test | RUN | 0.299247 | 0.905096 | 2.346926 | 0.001381 | 0.001511 | 0.001638 |
| add_const_test.test | RUN | 0.298690 | 0.953143 | 2.384369 | 0.001504 | 0.001536 | 0.001392 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.108382 | 0.244526 | 0.353241 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.112034 | 0.244511 | 0.360061 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.104689 | 0.228964 | 0.344847 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.107489 | 0.233403 | 0.312916 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.106847 | 0.232438 | 0.337009 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.105520 | 0.231437 | 0.333852 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.107175 | 0.235340 | 0.341019 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.106131 | 0.232007 | 0.328388 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.107122 | 0.233152 | 0.333021 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.105256 | 0.230506 | 0.335864 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.106338 | 0.233752 | 0.339510 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.106880 | 0.232266 | 0.328559 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.105602 | 0.224882 | 0.332122 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.105497 | 0.230900 | 0.332276 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.105153 | 0.236721 | 0.331751 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.105818 | 0.219069 | 0.334279 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.106606 | 0.228014 | 0.328818 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.106285 | 0.233001 | 0.342234 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.107266 | 0.228935 | 0.339454 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.106581 | 0.221313 | 0.332207 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.107245 | 0.223814 | 0.330574 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.105695 | 0.231191 | 0.336954 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.169757 | 0.504163 | 0.953426 | 0.001918 | 0.001682 | 0.001736 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.162643 | 0.513957 | 0.937814 | 0.001544 | 0.001610 | 0.002654 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.165544 | 0.512287 | 0.959469 | 0.001258 | 0.001409 | 0.001209 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.166385 | 0.502458 | 0.885461 | 0.001275 | 0.001438 | 0.001662 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.103701 | 0.345525 | 0.623887 | 0.001328 | 0.001319 | 0.001215 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.997×, 0.994× | 0.993× |
| clang | 1.027× | 1.036×, 1.018× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001115s | 0.001073s | 0.001117s | byte equality observed |
| add_cv_test.test | 10 | 0.001117s | 0.001058s | 0.001108s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001142s | 0.001067s | 0.001129s | byte equality observed |
| add_pointer_test.test | 10 | 0.001117s | 0.001079s | 0.001122s | byte equality observed |
| add_reference_test.test | 10 | 0.001112s | 0.001078s | 0.001119s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001117s | 0.001101s | 0.001119s | byte equality observed |
| add_volatile_test.test | 10 | 0.001118s | 0.001106s | 0.001125s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001215s | 0.001243s | 0.001236s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001090s | 0.001092s | 0.001132s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001229s | 0.001259s | 0.001229s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001053s | 0.001054s | 0.001117s | byte equality observed |
| alignment_of_test.test | 10 | 0.001054s | 0.001066s | 0.001121s | byte equality observed |
| common_type_2_test.test | 10 | 0.001095s | 0.001042s | 0.001121s | byte equality observed |
| common_type_3_test.test | 10 | 0.001100s | 0.001063s | 0.001128s | byte equality observed |
| common_type_4_test.test | 10 | 0.001089s | 0.001085s | 0.001134s | byte equality observed |
| common_type_5_test.test | 10 | 0.001114s | 0.001075s | 0.001130s | byte equality observed |
| common_type_6_test.test | 10 | 0.001100s | 0.001044s | 0.001117s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001102s | 0.001061s | 0.001114s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001126s | 0.001072s | 0.001104s | byte equality observed |
| common_type_test.test | 10 | 0.001132s | 0.001069s | 0.001125s | byte equality observed |
| conditional_test.test | 10 | 0.001115s | 0.001029s | 0.001103s | byte equality observed |
| conjunction_test.test | 10 | 0.001122s | 0.001062s | 0.001122s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001111s | 0.001060s | 0.001110s | byte equality observed |
| copy_cv_test.test | 10 | 0.001120s | 0.001062s | 0.001112s | byte equality observed |
| copy_reference_test.test | 10 | 0.001106s | 0.001052s | 0.001103s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001092s | 0.001049s | 0.001123s | byte equality observed |
| decay_test.test | 10 | 0.001127s | 0.001049s | 0.001127s | byte equality observed |
| detected_or_test.test | 10 | 0.001117s | 0.001066s | 0.001120s | byte equality observed |
| detected_test.test | 10 | 0.001105s | 0.001089s | 0.001123s | byte equality observed |
| disjunction_test.test | 10 | 0.001115s | 0.001110s | 0.001131s | byte equality observed |
| enable_if_test.test | 10 | 0.001119s | 0.001080s | 0.001105s | byte equality observed |
| extent_test.test | 10 | 0.001105s | 0.001089s | 0.001118s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001111s | 0.001112s | 0.001114s | byte equality observed |
| function_traits_test.test | 10 | 0.001118s | 0.001099s | 0.001125s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001115s | 0.001102s | 0.001129s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001097s | 0.001099s | 0.001124s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001103s | 0.001098s | 0.001128s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001099s | 0.001118s | 0.001118s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001121s | 0.001131s | 0.001123s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001125s | 0.001127s | 0.001117s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001115s | 0.001137s | 0.001128s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001106s | 0.001121s | 0.001126s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001116s | 0.001101s | 0.001122s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001120s | 0.001108s | 0.001126s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001120s | 0.001108s | 0.001118s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001119s | 0.001109s | 0.001127s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001131s | 0.001122s | 0.001116s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001120s | 0.001106s | 0.001122s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001121s | 0.001117s | 0.001126s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001122s | 0.001106s | 0.001114s | byte equality observed |
| has_complement_test.test | 10 | 0.001113s | 0.001129s | 0.001105s | byte equality observed |
| has_dereference_test.test | 10 | 0.001119s | 0.001096s | 0.001120s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001124s | 0.001099s | 0.001132s | byte equality observed |
| has_divides_test.test | 10 | 0.001127s | 0.001127s | 0.001127s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001129s | 0.001115s | 0.001114s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001120s | 0.001114s | 0.001117s | byte equality observed |
| has_greater_test.test | 10 | 0.001122s | 0.001103s | 0.001126s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001124s | 0.001109s | 0.001118s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001116s | 0.001110s | 0.001114s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001122s | 0.001124s | 0.001113s | byte equality observed |
| has_less_test.test | 10 | 0.001122s | 0.001103s | 0.001110s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001113s | 0.001114s | 0.001121s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001111s | 0.001106s | 0.001124s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001116s | 0.001093s | 0.001138s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001118s | 0.001104s | 0.001134s | byte equality observed |
| has_minus_test.test | 10 | 0.001109s | 0.001129s | 0.001100s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001114s | 0.001112s | 0.001105s | byte equality observed |
| has_modulus_test.test | 10 | 0.001112s | 0.001125s | 0.001101s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001111s | 0.001121s | 0.001122s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001123s | 0.001105s | 0.001131s | byte equality observed |
| has_negate_test.test | 10 | 0.001130s | 0.001142s | 0.001097s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001105s | 0.001116s | 0.001112s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001115s | 0.001118s | 0.001122s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001107s | 0.001111s | 0.001115s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001128s | 0.001109s | 0.001133s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001105s | 0.001114s | 0.001118s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001106s | 0.001088s | 0.001098s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001119s | 0.001103s | 0.001094s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001124s | 0.001122s | 0.001121s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001123s | 0.001120s | 0.001100s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001108s | 0.001121s | 0.001116s | byte equality observed |
| has_plus_test.test | 10 | 0.001104s | 0.001112s | 0.001108s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001113s | 0.001129s | 0.001122s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001114s | 0.001131s | 0.001133s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001098s | 0.001106s | 0.001105s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001127s | 0.001130s | 0.001104s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001116s | 0.001089s | 0.001107s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001119s | 0.001109s | 0.001133s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001122s | 0.001109s | 0.001117s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001116s | 0.001132s | 0.001123s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001117s | 0.001106s | 0.001121s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001112s | 0.001119s | 0.001134s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001118s | 0.001116s | 0.001110s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001119s | 0.001102s | 0.001133s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001095s | 0.001112s | 0.001123s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001108s | 0.001115s | 0.001100s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001175s | 0.001189s | 0.001166s | byte equality observed |
| has_trivial_constr_test.test | 6 | 0.001181s | 0.001171s | 0.001182s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001184s | 0.001188s | 0.001175s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001101s | 0.001117s | 0.000964s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001112s | 0.001093s | 0.000970s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001112s | 0.001121s | 0.001054s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001113s | 0.001118s | 0.001053s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001120s | 0.001125s | 0.001074s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001123s | 0.001120s | 0.001108s | byte equality observed |
| integral_constant_test.test | 8 | 0.000519s | 0.000519s | 0.001093s | byte equality observed |
| is_abstract_test.test | 10 | 0.001125s | 0.001131s | 0.001093s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001118s | 0.001120s | 0.001123s | byte equality observed |
| is_array_test.test | 10 | 0.001109s | 0.001123s | 0.001101s | byte equality observed |
| is_assignable_test.test | 10 | 0.001119s | 0.001121s | 0.001123s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001126s | 0.001121s | 0.001103s | byte equality observed |
| is_base_of_test.test | 10 | 0.001104s | 0.001102s | 0.001115s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001098s | 0.001113s | 0.001124s | byte equality observed |
| is_class_test.test | 10 | 0.001108s | 0.001116s | 0.001112s | byte equality observed |
| is_complete_test.test | 10 | 0.001089s | 0.001127s | 0.001121s | byte equality observed |
| is_complex_test.test | 10 | 0.001097s | 0.001129s | 0.001120s | byte equality observed |
| is_compound_test.test | 10 | 0.001109s | 0.001121s | 0.001120s | byte equality observed |
| is_const_test.test | 10 | 0.001117s | 0.001096s | 0.001120s | byte equality observed |
| is_constructible_test.test | 10 | 0.001103s | 0.001114s | 0.001102s | byte equality observed |
| is_convertible_test.test | 10 | 0.001107s | 0.001124s | 0.001098s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001108s | 0.001121s | 0.001103s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001117s | 0.001135s | 0.001131s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001109s | 0.001119s | 0.001122s | byte equality observed |
| is_destructible_test.test | 10 | 0.001096s | 0.001146s | 0.001113s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001126s | 0.001117s | 0.001143s | byte equality observed |
| is_detected_test.test | 10 | 0.001118s | 0.001117s | 0.001129s | byte equality observed |
| is_empty_test.test | 10 | 0.001106s | 0.001148s | 0.001139s | byte equality observed |
| is_enum_test.test | 10 | 0.001112s | 0.001102s | 0.001133s | byte equality observed |
| is_final_test.test | 10 | 0.001112s | 0.001094s | 0.001118s | byte equality observed |
| is_float_test.test | 10 | 0.001097s | 0.001115s | 0.001113s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001109s | 0.001111s | 0.001106s | byte equality observed |
| is_function_test.test | 10 | 0.001127s | 0.001104s | 0.001106s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001106s | 0.001126s | 0.001137s | byte equality observed |
| is_integral_test.test | 10 | 0.001126s | 0.001109s | 0.001119s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001122s | 0.001130s | 0.001121s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001115s | 0.001104s | 0.001124s | byte equality observed |
| is_member_func_test.test | 10 | 0.001118s | 0.001107s | 0.001115s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001108s | 0.001094s | 0.001120s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001121s | 0.001133s | 0.001094s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001111s | 0.001106s | 0.001115s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001120s | 0.001123s | 0.001109s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001112s | 0.001113s | 0.001116s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001129s | 0.001121s | 0.001113s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001105s | 0.001133s | 0.001111s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001113s | 0.001117s | 0.001099s | byte equality observed |
| is_object_test.test | 10 | 0.001110s | 0.001112s | 0.001123s | byte equality observed |
| is_pod_test.test | 10 | 0.001128s | 0.001121s | 0.001112s | byte equality observed |
| is_pointer_test.test | 10 | 0.001114s | 0.001137s | 0.001105s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001121s | 0.001118s | 0.001133s | byte equality observed |
| is_reference_test.test | 10 | 0.001110s | 0.001135s | 0.001132s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001137s | 0.001120s | 0.001118s | byte equality observed |
| is_same_test.test | 10 | 0.001115s | 0.001097s | 0.001120s | byte equality observed |
| is_scalar_test.test | 10 | 0.001114s | 0.001111s | 0.001116s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001112s | 0.001096s | 0.001128s | byte equality observed |
| is_signed_test.test | 10 | 0.001124s | 0.001120s | 0.001130s | byte equality observed |
| is_stateless_test.test | 10 | 0.001115s | 0.001110s | 0.001121s | byte equality observed |
| is_swappable_test.test | 10 | 0.001119s | 0.001112s | 0.001119s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001151s | 0.001155s | 0.001156s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001112s | 0.001111s | 0.001092s | byte equality observed |
| is_union_test.test | 10 | 0.001107s | 0.001117s | 0.001073s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001083s | 0.001115s | 0.001079s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001098s | 0.001121s | 0.001120s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001108s | 0.001116s | 0.001074s | byte equality observed |
| is_void_test.test | 10 | 0.001117s | 0.001133s | 0.001091s | byte equality observed |
| is_volatile_test.test | 10 | 0.001103s | 0.001137s | 0.001122s | byte equality observed |
| make_signed_test.test | 10 | 0.001120s | 0.001123s | 0.001059s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001109s | 0.001118s | 0.001093s | byte equality observed |
| make_void_test.test | 10 | 0.001138s | 0.001131s | 0.001090s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000524s | 0.000521s | 0.001116s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000521s | 0.000515s | 0.001087s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000525s | 0.000530s | 0.001072s | byte equality observed |
| negation_test.test | 10 | 0.001152s | 0.001162s | 0.001096s | byte equality observed |
| promote_basic_test.test | 10 | 0.000519s | 0.000526s | 0.001123s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000517s | 0.000517s | 0.001097s | byte equality observed |
| promote_enum_test.test | 10 | 0.000524s | 0.000530s | 0.001106s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000527s | 0.000529s | 0.001093s | byte equality observed |
| rank_test.test | 10 | 0.001138s | 0.001125s | 0.001067s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001124s | 0.001138s | 0.001102s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001135s | 0.001125s | 0.001073s | byte equality observed |
| remove_const_test.test | 10 | 0.001110s | 0.001114s | 0.001085s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001129s | 0.001113s | 0.001091s | byte equality observed |
| remove_cv_test.test | 10 | 0.001127s | 0.001080s | 0.001091s | byte equality observed |
| remove_extent_test.test | 10 | 0.001114s | 0.001122s | 0.001106s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001112s | 0.001131s | 0.001084s | byte equality observed |
| remove_reference_test.test | 10 | 0.001142s | 0.001143s | 0.001090s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001105s | 0.001123s | 0.001113s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001126s | 0.001125s | 0.001124s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001112s | 0.001109s | 0.001104s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001094s | 0.001108s | 0.001119s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001117s | 0.001120s | 0.001091s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001124s | 0.001121s | 0.001110s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001116s | 0.001131s | 0.001132s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001108s | 0.001125s | 0.001132s | byte equality observed |
| type_identity_test.test | 10 | 0.001134s | 0.001120s | 0.001137s | byte equality observed |
| type_traits_test.test | 10 | 0.000517s | 0.000512s | 0.001105s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001262s | 0.001235s | 0.001236s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
