# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.128557 | 0.326196 | 0.517912 | 0.001944 | 0.001792 | 0.001716 |
| type_traits_test.test | RUN | 0.175119 | 0.340526 | 0.521049 | 0.000587 | 0.000556 | 0.001633 |
| type_identity_test.test | RUN | 0.356148 | 1.193617 | 2.946524 | 0.001696 | 0.001761 | 0.001836 |
| tricky_rvalue_test.test | RUN | 0.115192 | 0.258582 | 0.407792 | 0.001560 | 0.001623 | 0.001470 |
| tricky_partial_spec_test.test | RUN | 0.139844 | 0.379123 | 0.627875 | 0.001541 | 0.001466 | 0.001828 |
| tricky_is_enum_test.test | RUN | 0.105997 | 0.251322 | 0.375124 | 0.001699 | 0.001649 | 0.001634 |
| tricky_incomplete_type_test.test | RUN | 0.182326 | 0.399069 | 0.644407 | 0.001486 | 0.001662 | 0.001768 |
| tricky_function_type_test.test | RUN | 0.150704 | 0.406223 | 0.724220 | 0.001578 | 0.001724 | 0.001522 |
| tricky_add_pointer_test.test | RUN | 0.230146 | 0.700568 | 1.687837 | 0.001680 | 0.001663 | 0.001762 |
| tricky_abstract_type_test.test | RUN | 0.116295 | 0.243570 | 0.395803 | 0.001514 | 0.001583 | 0.001714 |
| remove_volatile_test.test | RUN | 0.319135 | 0.985896 | 2.636848 | 0.001824 | 0.001675 | 0.001679 |
| remove_reference_test.test | RUN | 0.331748 | 1.027822 | 2.679219 | 0.001566 | 0.001708 | 0.001704 |
| remove_pointer_test.test | RUN | 0.354639 | 1.101020 | 2.903666 | 0.001814 | 0.001810 | 0.001776 |
| remove_extent_test.test | RUN | 0.339590 | 1.052239 | 2.741805 | 0.001722 | 0.001776 | 0.001730 |
| remove_cv_test.test | RUN | 0.331539 | 1.086100 | 2.776829 | 0.001659 | 0.001787 | 0.001740 |
| remove_cv_ref_test.test | RUN | 0.745210 | 2.538462 | 6.623424 | 0.001500 | 0.001462 | 0.001586 |
| remove_const_test.test | RUN | 0.322020 | 0.966634 | 2.664427 | 0.001557 | 0.001772 | 0.001713 |
| remove_bounds_test.test | RUN | 0.337857 | 1.073642 | 2.781328 | 0.001682 | 0.001596 | 0.001715 |
| remove_all_extents_test.test | RUN | 0.339436 | 1.062019 | 2.629033 | 0.001676 | 0.001523 | 0.001353 |
| rank_test.test | RUN | 0.118160 | 0.264167 | 0.415123 | 0.001565 | 0.001826 | 0.001676 |
| promote_mpl_test.test | RUN | 0.094834 | 0.237637 | 0.286896 | 0.000626 | 0.000674 | 0.001726 |
| promote_enum_test.test | RUN | 0.022579 | 0.054325 | 0.072060 | 0.000608 | 0.000786 | 0.001346 |
| promote_enum_msvc_bug_test.test | RUN | 0.020325 | 0.047202 | 0.056643 | 0.000628 | 0.000609 | 0.001688 |
| promote_basic_test.test | RUN | 0.024543 | 0.067888 | 0.075859 | 0.000607 | 0.000622 | 0.001739 |
| negation_test.test | RUN | 0.110664 | 0.229577 | 0.377599 | 0.001594 | 0.001292 | 0.001582 |
| mpl_interop_test3.test | RUN | 0.088614 | 0.219218 | 0.259558 | 0.000563 | 0.000708 | 0.001392 |
| mpl_interop_test2.test | RUN | 0.033082 | 0.063985 | 0.075241 | 0.000604 | 0.000611 | 0.001772 |
| mpl_interop_test1.test | RUN | 0.018396 | 0.046947 | 0.049039 | 0.000612 | 0.000692 | 0.001608 |
| make_void_test.test | RUN | 0.117420 | 0.258487 | 0.378442 | 0.001848 | 0.001517 | 0.001741 |
| make_unsigned_test.test | RUN | 0.141781 | 0.342514 | 0.586771 | 0.001312 | 0.001369 | 0.001384 |
| make_signed_test.test | RUN | 0.141607 | 0.335425 | 0.536009 | 0.001582 | 0.001614 | 0.001777 |
| is_volatile_test.test | RUN | 0.120393 | 0.294833 | 0.453741 | 0.001296 | 0.001556 | 0.001794 |
| is_void_test.test | RUN | 0.122274 | 0.270296 | 0.442936 | 0.001714 | 0.001466 | 0.001404 |
| is_virtual_base_of_test.test | RUN | 0.134476 | 0.343066 | 0.579507 | 0.001453 | 0.001515 | 0.001213 |
| is_unsigned_test.test | RUN | 0.119903 | 0.282427 | 0.447403 | 0.001665 | 0.001574 | 0.001354 |
| is_unscoped_enum_test.test | RUN | 0.115719 | 0.261160 | 0.358642 | 0.001398 | 0.001476 | 0.001541 |
| is_union_test.test | RUN | 0.129387 | 0.322831 | 0.526216 | 0.001631 | 0.001620 | 0.001604 |
| is_unbounded_array_test.test | RUN | 0.116355 | 0.273220 | 0.412461 | 0.001590 | 0.001433 | 0.001751 |
| is_trivially_copyable_test.test | RUN | 0.189989 | 0.547330 | 1.091009 | 0.001510 | 0.001660 | 0.001791 |
| is_swappable_test.test | RUN | 0.155184 | 0.418899 | 0.776285 | 0.001462 | 0.001666 | 0.001761 |
| is_stateless_test.test | RUN | 0.179902 | 0.478087 | 0.904093 | 0.001528 | 0.001565 | 0.001804 |
| is_signed_test.test | RUN | 0.124849 | 0.286632 | 0.419261 | 0.001532 | 0.001588 | 0.001702 |
| is_scoped_enum_test.test | RUN | 0.117100 | 0.248074 | 0.348881 | 0.001498 | 0.001396 | 0.001764 |
| is_scalar_test.test | RUN | 0.153454 | 0.459717 | 0.785235 | 0.001693 | 0.001750 | 0.001565 |
| is_same_test.test | RUN | 0.120551 | 0.271189 | 0.385390 | 0.001554 | 0.001511 | 0.001718 |
| is_rvalue_reference_test.test | RUN | 0.124365 | 0.311765 | 0.482239 | 0.001450 | 0.001788 | 0.001562 |
| is_reference_test.test | RUN | 0.125392 | 0.318730 | 0.502887 | 0.001494 | 0.001640 | 0.001621 |
| is_polymorphic_test.test | RUN | 0.130111 | 0.320613 | 0.510104 | 0.001612 | 0.001464 | 0.001756 |
| is_pointer_test.test | RUN | 0.125672 | 0.312294 | 0.490739 | 0.001721 | 0.001719 | 0.001444 |
| is_pod_test.test | RUN | 0.164862 | 0.524048 | 0.919365 | 0.001536 | 0.001920 | 0.001762 |
| is_object_test.test | RUN | 0.116041 | 0.257010 | 0.407718 | 0.001438 | 0.001735 | 0.001704 |
| is_nothrow_swappable_test.test | RUN | 0.165523 | 0.501910 | 0.877481 | 0.001758 | 0.001656 | 0.001741 |
| is_nothrow_move_constructible_test.test | RUN | 0.163679 | 0.505679 | 0.896922 | 0.001532 | 0.001554 | 0.001670 |
| is_nothrow_move_assignable_test.test | RUN | 0.164052 | 0.512748 | 0.899055 | 0.001600 | 0.001694 | 0.001491 |
| is_noncopyable_test.test | RUN | 0.120423 | 0.266586 | 0.428450 | 0.001402 | 0.001640 | 0.001703 |
| is_member_pointer_test.test | RUN | 0.118002 | 0.272590 | 0.376900 | 0.001674 | 0.001756 | 0.001849 |
| is_member_obj_test.test | RUN | 0.118237 | 0.279169 | 0.426231 | 0.001722 | 0.001664 | 0.001720 |
| is_member_func_test.test | RUN | 0.119266 | 0.291728 | 0.456530 | 0.001133 | 0.001754 | 0.001538 |
| is_lvalue_reference_test.test | RUN | 0.121969 | 0.308084 | 0.473170 | 0.001570 | 0.001578 | 0.001758 |
| is_list_constructible_test.test | RUN | 0.144265 | 0.352235 | 0.531637 | 0.001691 | 0.001651 | 0.001389 |
| is_integral_test.test | RUN | 0.146722 | 0.444227 | 0.792982 | 0.001546 | 0.001527 | 0.001652 |
| is_fundamental_test.test | RUN | 0.150040 | 0.443626 | 0.813942 | 0.001512 | 0.001646 | 0.001362 |
| is_function_test.test | RUN | 0.121286 | 0.285261 | 0.409739 | 0.001641 | 0.001554 | 0.001724 |
| is_floating_point_test.test | RUN | 0.127453 | 0.314423 | 0.473319 | 0.001557 | 0.001673 | 0.001624 |
| is_float_test.test | RUN | 0.125624 | 0.310363 | 0.500125 | 0.001653 | 0.001261 | 0.001732 |
| is_final_test.test | RUN | 0.125754 | 0.312946 | 0.502918 | 0.001529 | 0.001488 | 0.001754 |
| is_enum_test.test | RUN | 0.114918 | 0.266805 | 0.407086 | 0.001350 | 0.001465 | 0.001519 |
| is_empty_test.test | RUN | 0.123590 | 0.291413 | 0.463079 | 0.001445 | 0.001675 | 0.001669 |
| is_detected_test.test | RUN | 0.112463 | 0.246201 | 0.330789 | 0.001724 | 0.001549 | 0.001810 |
| is_detected_exact_test.test | RUN | 0.111844 | 0.250541 | 0.373249 | 0.001480 | 0.001509 | 0.001747 |
| is_destructible_test.test | RUN | 0.160792 | 0.486970 | 0.878890 | 0.001489 | 0.001841 | 0.001626 |
| is_default_constr_test.test | RUN | 0.162421 | 0.501991 | 0.909114 | 0.001519 | 0.001670 | 0.001616 |
| is_copy_constructible_test.test | RUN | 0.173474 | 0.530889 | 0.973641 | 0.001584 | 0.001458 | 0.001738 |
| is_copy_assignable_test.test | RUN | 0.170931 | 0.535744 | 0.970976 | 0.001518 | 0.001481 | 0.001699 |
| is_convertible_test.test | RUN | 0.166183 | 0.463451 | 0.775050 | 0.001524 | 0.001843 | 0.001510 |
| is_constructible_test.test | RUN | 0.137446 | 0.334889 | 0.520960 | 0.001472 | 0.001672 | 0.001555 |
| is_const_test.test | RUN | 0.121275 | 0.291559 | 0.432705 | 0.001490 | 0.001531 | 0.001683 |
| is_compound_test.test | RUN | 0.113126 | 0.266637 | 0.366070 | 0.001640 | 0.001454 | 0.001758 |
| is_complex_test.test | RUN | 0.154154 | 0.339991 | 0.497325 | 0.001534 | 0.001664 | 0.001785 |
| is_complete_test.test | RUN | 0.132958 | 0.340814 | 0.590366 | 0.001698 | 0.001257 | 0.001725 |
| is_class_test.test | RUN | 0.124576 | 0.307127 | 0.515752 | 0.001668 | 0.001420 | 0.001381 |
| is_bounded_array_test.test | RUN | 0.116873 | 0.279964 | 0.386869 | 0.001506 | 0.001678 | 0.001688 |
| is_base_of_test.test | RUN | 0.125225 | 0.296887 | 0.490093 | 0.001648 | 0.001668 | 0.001766 |
| is_base_and_derived_test.test | RUN | 0.123008 | 0.295619 | 0.471615 | 0.001691 | 0.001486 | 0.001310 |
| is_assignable_test.test | RUN | 0.148713 | 0.414756 | 0.734301 | 0.001571 | 0.001662 | 0.001780 |
| is_array_test.test | RUN | 0.120481 | 0.286218 | 0.455355 | 0.001657 | 0.001439 | 0.001608 |
| is_arithmetic_test.test | RUN | 0.148184 | 0.418105 | 0.736057 | 0.001478 | 0.001773 | 0.001784 |
| is_abstract_test.test | RUN | 0.278814 | 1.197291 | 2.521947 | 0.001526 | 0.001641 | 0.001548 |
| integral_constant_test.test | RUN | 0.015195 | 0.045768 | 0.058396 | 0.000735 | 0.000757 | 0.001847 |
| has_virtual_destructor_test.test | RUN | 0.124996 | 0.354244 | 0.589299 | 0.001664 | 0.001870 | 0.001754 |
| has_unary_plus_test.test | RUN | 0.254226 | 1.313406 | 1.997997 | 0.001658 | 0.001612 | 0.001732 |
| has_unary_minus_test.test | RUN | 0.248954 | 1.227977 | 1.969004 | 0.001664 | 0.001775 | 0.001860 |
| has_trivial_move_constructor_test.test | RUN | 0.165556 | 0.525345 | 0.972135 | 0.001412 | 0.001498 | 0.001644 |
| has_trivial_move_assign_test.test | RUN | 0.166594 | 0.517569 | 0.918091 | 0.001681 | 0.001729 | 0.001752 |
| has_trivial_destructor_test.test | RUN | 0.167017 | 0.515579 | 0.940263 | 0.001604 | 0.001738 | 0.001495 |
| has_trivial_copy_test.test | RUN | 0.168450 | 0.554244 | 0.957393 | 0.001618 | 0.001857 | 0.001745 |
| has_trivial_constr_test.test | RUN | 0.172750 | 0.540044 | 0.965326 | 0.001798 | 0.001785 | 0.001893 |
| has_trivial_assign_test.test | RUN | 0.167707 | 0.553400 | 0.977772 | 0.001664 | 0.001898 | 0.001976 |
| has_right_shift_test.test | RUN | 0.263200 | 0.999660 | 2.081011 | 0.001611 | 0.001750 | 0.001713 |
| has_right_shift_assign_test.test | RUN | 0.252898 | 0.958165 | 1.985736 | 0.001529 | 0.001604 | 0.001656 |
| has_prefix_classes3_test.test | RUN | 0.183667 | 0.561338 | 1.070601 | 0.001566 | 0.001661 | 0.001796 |
| has_prefix_classes2_test.test | RUN | 0.179754 | 0.532618 | 1.042044 | 0.001558 | 0.001734 | 0.001535 |
| has_prefix_classes1_test.test | RUN | 0.180716 | 0.540382 | 0.994421 | 0.001646 | 0.001715 | 0.001848 |
| has_prefix_classes0_test.test | RUN | 0.179482 | 0.534236 | 0.999911 | 0.001522 | 0.001648 | 0.001794 |
| has_pre_increment_test.test | RUN | 0.248954 | 1.308081 | 2.009336 | 0.001533 | 0.001616 | 0.001692 |
| has_pre_decrement_test.test | RUN | 0.249590 | 1.282120 | 1.994911 | 0.001548 | 0.001478 | 0.001677 |
| has_postfix_classes3_test.test | RUN | 0.181699 | 0.534765 | 1.004511 | 0.001700 | 0.001731 | 0.001753 |
| has_postfix_classes2_test.test | RUN | 0.184985 | 0.536719 | 0.991229 | 0.001507 | 0.001666 | 0.001662 |
| has_postfix_classes1_test.test | RUN | 0.185988 | 0.550226 | 1.044402 | 0.001562 | 0.001890 | 0.001742 |
| has_postfix_classes0_test.test | RUN | 0.176344 | 0.543619 | 1.044574 | 0.001507 | 0.001599 | 0.001751 |
| has_post_increment_test.test | RUN | 0.252144 | 1.319609 | 1.996057 | 0.001693 | 0.001762 | 0.001808 |
| has_post_decrement_test.test | RUN | 0.254658 | 1.316694 | 1.990142 | 0.001498 | 0.001533 | 0.001591 |
| has_plus_test.test | RUN | 0.252045 | 0.972708 | 1.944246 | 0.001771 | 0.001763 | 0.001824 |
| has_plus_assign_test.test | RUN | 0.257495 | 0.953090 | 2.005511 | 0.001521 | 0.001575 | 0.001532 |
| has_operator_new_test.test | RUN | 0.165034 | 0.488550 | 0.893072 | 0.001764 | 0.001782 | 0.001590 |
| has_nothrow_destructor_test.test | RUN | 0.174051 | 0.540598 | 0.948427 | 0.001357 | 0.001418 | 0.001568 |
| has_nothrow_copy_test.test | RUN | 0.169967 | 0.508912 | 0.915505 | 0.001534 | 0.001657 | 0.001882 |
| has_nothrow_constr_test.test | RUN | 0.159916 | 0.486374 | 0.952855 | 0.001560 | 0.001608 | 0.001725 |
| has_nothrow_assign_test.test | RUN | 0.159892 | 0.493250 | 0.897571 | 0.001720 | 0.001840 | 0.001588 |
| has_not_equal_to_test.test | RUN | 0.257332 | 1.236741 | 2.031695 | 0.001585 | 0.001699 | 0.001875 |
| has_negate_test.test | RUN | 0.246661 | 0.916147 | 1.909269 | 0.001516 | 0.001630 | 0.001718 |
| has_multiplies_test.test | RUN | 0.248838 | 0.952136 | 1.965524 | 0.001609 | 0.001844 | 0.001613 |
| has_multiplies_assign_test.test | RUN | 0.253730 | 0.906959 | 1.970818 | 0.001766 | 0.002090 | 0.001594 |
| has_modulus_test.test | RUN | 0.251699 | 0.947360 | 1.969260 | 0.001652 | 0.001486 | 0.001883 |
| has_modulus_assign_test.test | RUN | 0.252505 | 0.953261 | 1.969138 | 0.001474 | 0.001674 | 0.001568 |
| has_minus_test.test | RUN | 0.252940 | 0.932521 | 1.987310 | 0.001614 | 0.001685 | 0.001758 |
| has_minus_assign_test.test | RUN | 0.257126 | 0.929453 | 2.001887 | 0.001727 | 0.001880 | 0.001555 |
| has_logical_or_test.test | RUN | 0.253468 | 0.977348 | 1.980409 | 0.001602 | 0.001651 | 0.001766 |
| has_logical_not_test.test | RUN | 0.248514 | 0.952592 | 1.913478 | 0.001469 | 0.001627 | 0.001790 |
| has_logical_and_test.test | RUN | 0.247889 | 0.947726 | 1.961042 | 0.001573 | 0.001747 | 0.001756 |
| has_less_test.test | RUN | 0.253958 | 1.273938 | 1.978178 | 0.001730 | 0.001742 | 0.001674 |
| has_less_equal_test.test | RUN | 0.250814 | 1.251924 | 1.998769 | 0.001679 | 0.001710 | 0.001828 |
| has_left_shift_test.test | RUN | 0.278809 | 1.176642 | 2.473883 | 0.001630 | 0.001493 | 0.001625 |
| has_left_shift_assign_test.test | RUN | 0.253091 | 0.958542 | 2.003766 | 0.001621 | 0.001749 | 0.001383 |
| has_greater_test.test | RUN | 0.254696 | 1.266881 | 1.979705 | 0.001745 | 0.001724 | 0.001540 |
| has_greater_equal_test.test | RUN | 0.255893 | 1.221540 | 2.020270 | 0.001692 | 0.001594 | 0.001781 |
| has_equal_to_test.test | RUN | 0.255860 | 1.230275 | 2.007305 | 0.001680 | 0.001826 | 0.001460 |
| has_divides_test.test | RUN | 0.244815 | 0.912390 | 2.010844 | 0.001348 | 0.001654 | 0.001388 |
| has_divides_assign_test.test | RUN | 0.257416 | 0.954986 | 2.021326 | 0.001722 | 0.001736 | 0.001809 |
| has_dereference_test.test | RUN | 0.249044 | 0.954854 | 1.861233 | 0.001622 | 0.001762 | 0.001748 |
| has_complement_test.test | RUN | 0.249456 | 1.280030 | 2.022623 | 0.001584 | 0.001839 | 0.001599 |
| has_bit_xor_test.test | RUN | 0.247739 | 0.890704 | 2.031570 | 0.001468 | 0.001824 | 0.001503 |
| has_bit_xor_assign_test.test | RUN | 0.255665 | 0.888296 | 1.960685 | 0.001763 | 0.001690 | 0.001725 |
| has_bit_or_test.test | RUN | 0.251626 | 0.911617 | 1.959210 | 0.001769 | 0.001837 | 0.001542 |
| has_bit_or_assign_test.test | RUN | 0.248099 | 1.009581 | 2.024978 | 0.001554 | 0.001893 | 0.001631 |
| has_bit_and_test.test | RUN | 0.252291 | 0.959581 | 2.030597 | 0.001452 | 0.001834 | 0.001467 |
| has_bit_and_assign_test.test | RUN | 0.257563 | 0.891935 | 1.961605 | 0.001603 | 0.001754 | 0.001457 |
| has_binary_classes9_test.test | RUN | 0.271490 | 1.094303 | 2.195157 | 0.001487 | 0.001819 | 0.001777 |
| has_binary_classes8_test.test | RUN | 0.270412 | 1.079466 | 2.222345 | 0.001548 | 0.001759 | 0.001646 |
| has_binary_classes7_test.test | RUN | 0.268302 | 1.067135 | 2.154278 | 0.001319 | 0.001845 | 0.001273 |
| has_binary_classes6_test.test | RUN | 0.267066 | 1.081389 | 2.248132 | 0.001734 | 0.001796 | 0.001697 |
| has_binary_classes5_test.test | RUN | 0.266532 | 1.072928 | 2.158095 | 0.001450 | 0.001581 | 0.001822 |
| has_binary_classes4_test.test | RUN | 0.269152 | 1.109332 | 2.206890 | 0.001575 | 0.001708 | 0.001621 |
| has_binary_classes3_test.test | RUN | 0.267416 | 1.021658 | 2.219900 | 0.001203 | 0.001574 | 0.001596 |
| has_binary_classes2_test.test | RUN | 0.265020 | 1.091408 | 2.167138 | 0.001759 | 0.001838 | 0.001664 |
| has_binary_classes1_test.test | RUN | 0.267123 | 1.117240 | 2.185819 | 0.001644 | 0.001608 | 0.001718 |
| has_binary_classes0_test.test | RUN | 0.268146 | 1.135218 | 2.124189 | 0.001520 | 0.001619 | 0.001861 |
| function_traits_test.test | RUN | 0.121576 | 0.296424 | 0.470896 | 0.001662 | 0.001709 | 0.001494 |
| floating_point_promotion_test.test | RUN | 0.120612 | 0.298622 | 0.446493 | 0.001708 | 0.001693 | 0.001355 |
| extent_test.test | RUN | 0.120655 | 0.272905 | 0.446044 | 0.001476 | 0.002623 | 0.001596 |
| enable_if_test.test | RUN | 0.109951 | 0.256383 | 0.369525 | 0.001674 | 0.001526 | 0.001702 |
| disjunction_test.test | RUN | 0.112528 | 0.266479 | 0.375156 | 0.001514 | 0.001617 | 0.001918 |
| detected_test.test | RUN | 0.108834 | 0.252157 | 0.357258 | 0.001698 | 0.001516 | 0.001600 |
| detected_or_test.test | RUN | 0.118684 | 0.257435 | 0.386660 | 0.001582 | 0.001790 | 0.001364 |
| decay_test.test | RUN | 0.320500 | 1.013049 | 2.253119 | 0.001534 | 0.001708 | 0.001682 |
| cxx14_aliases_test.test | RUN | 0.183598 | 0.370032 | 0.590080 | 0.001652 | 0.001660 | 0.001475 |
| copy_reference_test.test | RUN | 0.116808 | 0.252036 | 0.395517 | 0.001480 | 0.001702 | 0.001477 |
| copy_cv_test.test | RUN | 0.122217 | 0.276994 | 0.450878 | 0.001461 | 0.001760 | 0.001863 |
| copy_cv_ref_test.test | RUN | 0.169616 | 0.450834 | 0.914004 | 0.001528 | 0.001819 | 0.001584 |
| conjunction_test.test | RUN | 0.113216 | 0.258397 | 0.401395 | 0.001578 | 0.001427 | 0.001761 |
| conditional_test.test | RUN | 0.112806 | 0.258515 | 0.387255 | 0.001438 | 0.001558 | 0.001878 |
| common_type_test.test | RUN | 0.155018 | 0.384569 | 0.740244 | 0.001697 | 0.001491 | 0.001491 |
| common_type_sfinae_test.test | RUN | 0.110720 | 0.237079 | 0.356341 | 0.001451 | 0.001630 | 0.001453 |
| common_type_sfinae2_test.test | RUN | 0.117313 | 0.259948 | 0.387653 | 0.001454 | 0.001470 | 0.001171 |
| common_type_6_test.test | RUN | 0.119451 | 0.252340 | 0.404681 | 0.001520 | 0.001440 | 0.001617 |
| common_type_5_test.test | RUN | 0.119739 | 0.255714 | 0.393392 | 0.001734 | 0.001528 | 0.001325 |
| common_type_4_test.test | RUN | 0.125240 | 0.279820 | 0.470518 | 0.001766 | 0.001535 | 0.001459 |
| common_type_3_test.test | RUN | 0.113352 | 0.240422 | 0.363924 | 0.001442 | 0.001530 | 0.001508 |
| common_type_2_test.test | RUN | 0.154232 | 0.379206 | 0.724509 | 0.001668 | 0.001738 | 0.001800 |
| alignment_of_test.test | RUN | 0.125014 | 0.297658 | 0.488753 | 0.001486 | 0.001685 | 0.001843 |
| alignment_of_a2_test.test | RUN | 0.123574 | 0.299666 | 0.475991 | 0.001566 | 0.001350 | 0.001393 |
| aligned_storage_test.test | RUN | 0.124720 | 0.293206 | 0.437737 | 0.001541 | 0.001846 | 0.001622 |
| aligned_storage_empy_test.test | RUN | 0.143340 | 0.347069 | 0.565900 | 0.001696 | 0.001743 | 0.001600 |
| aligned_storage_a2_test.test | RUN | 0.123658 | 0.292967 | 0.436896 | 0.001669 | 0.001900 | 0.001687 |
| add_volatile_test.test | RUN | 0.300616 | 0.871946 | 2.238519 | 0.001669 | 0.001565 | 0.001755 |
| add_rvalue_reference_test.test | RUN | 0.346392 | 0.986123 | 2.542108 | 0.001638 | 0.001505 | 0.001766 |
| add_reference_test.test | RUN | 0.327238 | 0.950815 | 2.436364 | 0.001532 | 0.001794 | 0.001670 |
| add_pointer_test.test | RUN | 0.201332 | 0.535545 | 1.308313 | 0.001539 | 0.001593 | 0.001724 |
| add_lvalue_reference_test.test | RUN | 0.319689 | 0.989785 | 2.571541 | 0.001612 | 0.001744 | 0.001441 |
| add_cv_test.test | RUN | 0.298456 | 0.891691 | 2.366531 | 0.001274 | 0.001512 | 0.001666 |
| add_const_test.test | RUN | 0.302326 | 0.893889 | 2.327450 | 0.001482 | 0.001460 | 0.001502 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.105495 | 0.239498 | 0.349153 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.109110 | 0.251618 | 0.367125 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.104687 | 0.225057 | 0.339553 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.104869 | 0.233015 | 0.362912 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.105296 | 0.232402 | 0.340004 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.103613 | 0.230303 | 0.307968 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.107475 | 0.236926 | 0.346884 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.104474 | 0.226585 | 0.336124 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.104653 | 0.223585 | 0.343947 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.105181 | 0.227893 | 0.348173 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.104272 | 0.232201 | 0.335939 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.106873 | 0.232172 | 0.339895 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.106420 | 0.229681 | 0.335923 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.105161 | 0.230322 | 0.342819 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.105423 | 0.231006 | 0.338075 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.106856 | 0.227457 | 0.335113 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.104177 | 0.230056 | 0.345360 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.106563 | 0.234915 | 0.360727 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.106088 | 0.236322 | 0.345049 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.105341 | 0.226820 | 0.334499 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.106310 | 0.223219 | 0.340717 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.105927 | 0.230927 | 0.339844 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.170359 | 0.504298 | 0.968170 | 0.001739 | 0.001779 | 0.001749 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.163426 | 0.491462 | 0.929012 | 0.001519 | 0.001640 | 0.001654 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.166633 | 0.501577 | 0.979430 | 0.001307 | 0.001556 | 0.001819 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.162203 | 0.495439 | 0.939199 | 0.001182 | 0.001361 | 0.001812 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.118028 | 0.356610 | 0.606208 | 0.001320 | 0.001275 | 0.001291 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.979×† | 1.015×, 0.943× | 1.036× |
| clang | 1.078×† | 1.116×, 1.041× | 0.954× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000965s | 0.000949s | 0.001010s | byte equality observed |
| add_cv_test.test | 10 | 0.001004s | 0.000970s | 0.001051s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001040s | 0.000987s | 0.001018s | byte equality observed |
| add_pointer_test.test | 10 | 0.000975s | 0.000963s | 0.001041s | byte equality observed |
| add_reference_test.test | 10 | 0.001010s | 0.000983s | 0.001040s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001030s | 0.000987s | 0.001058s | byte equality observed |
| add_volatile_test.test | 10 | 0.000989s | 0.000986s | 0.001020s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001102s | 0.001056s | 0.001154s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001001s | 0.000984s | 0.001032s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001139s | 0.001054s | 0.001117s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001037s | 0.000960s | 0.001052s | byte equality observed |
| alignment_of_test.test | 10 | 0.001038s | 0.001004s | 0.001058s | byte equality observed |
| common_type_2_test.test | 10 | 0.001024s | 0.000986s | 0.001048s | byte equality observed |
| common_type_3_test.test | 10 | 0.001033s | 0.001000s | 0.001041s | byte equality observed |
| common_type_4_test.test | 10 | 0.001049s | 0.000978s | 0.001056s | byte equality observed |
| common_type_5_test.test | 10 | 0.001058s | 0.000977s | 0.001069s | byte equality observed |
| common_type_6_test.test | 10 | 0.001051s | 0.001003s | 0.001083s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001038s | 0.001001s | 0.001108s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001041s | 0.001031s | 0.001116s | byte equality observed |
| common_type_test.test | 10 | 0.001065s | 0.001040s | 0.001127s | byte equality observed |
| conditional_test.test | 10 | 0.001043s | 0.001026s | 0.001100s | byte equality observed |
| conjunction_test.test | 10 | 0.001038s | 0.001045s | 0.001125s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001082s | 0.001072s | 0.001118s | byte equality observed |
| copy_cv_test.test | 10 | 0.001052s | 0.001046s | 0.001114s | byte equality observed |
| copy_reference_test.test | 10 | 0.001040s | 0.001054s | 0.001104s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001030s | 0.001058s | 0.001105s | byte equality observed |
| decay_test.test | 10 | 0.001048s | 0.001035s | 0.001125s | byte equality observed |
| detected_or_test.test | 10 | 0.001045s | 0.001032s | 0.001099s | byte equality observed |
| detected_test.test | 10 | 0.001029s | 0.001024s | 0.001115s | byte equality observed |
| disjunction_test.test | 10 | 0.001060s | 0.001049s | 0.001128s | byte equality observed |
| enable_if_test.test | 10 | 0.001061s | 0.001025s | 0.001106s | byte equality observed |
| extent_test.test | 10 | 0.001059s | 0.001035s | 0.001114s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001053s | 0.001039s | 0.001101s | byte equality observed |
| function_traits_test.test | 10 | 0.001050s | 0.001038s | 0.001101s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001055s | 0.001024s | 0.001096s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001057s | 0.001069s | 0.001120s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001040s | 0.001028s | 0.001116s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001032s | 0.001066s | 0.001104s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001057s | 0.001035s | 0.001082s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001062s | 0.001055s | 0.001110s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001038s | 0.001017s | 0.001111s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001040s | 0.001024s | 0.001112s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001046s | 0.001061s | 0.001110s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001056s | 0.001045s | 0.001084s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001023s | 0.001028s | 0.001115s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001019s | 0.001022s | 0.001089s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001066s | 0.001076s | 0.001116s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001044s | 0.001034s | 0.001122s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001039s | 0.001038s | 0.001112s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001034s | 0.001015s | 0.001112s | byte equality observed |
| has_complement_test.test | 10 | 0.001043s | 0.001032s | 0.001118s | byte equality observed |
| has_dereference_test.test | 10 | 0.001035s | 0.001057s | 0.001120s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001047s | 0.001044s | 0.001104s | byte equality observed |
| has_divides_test.test | 10 | 0.001021s | 0.001073s | 0.001117s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001027s | 0.001074s | 0.001112s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001053s | 0.001069s | 0.001128s | byte equality observed |
| has_greater_test.test | 10 | 0.001041s | 0.001102s | 0.001134s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001032s | 0.001060s | 0.001118s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001051s | 0.001086s | 0.001111s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001025s | 0.001089s | 0.001134s | byte equality observed |
| has_less_test.test | 10 | 0.001053s | 0.001099s | 0.001100s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001073s | 0.001075s | 0.001079s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001053s | 0.001101s | 0.001097s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001029s | 0.001112s | 0.001113s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001044s | 0.001089s | 0.001111s | byte equality observed |
| has_minus_test.test | 10 | 0.001031s | 0.001103s | 0.001121s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001050s | 0.001095s | 0.001123s | byte equality observed |
| has_modulus_test.test | 10 | 0.001050s | 0.001095s | 0.001124s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001042s | 0.001116s | 0.001128s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001039s | 0.001110s | 0.001114s | byte equality observed |
| has_negate_test.test | 10 | 0.001065s | 0.001094s | 0.001080s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001075s | 0.001113s | 0.001112s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001048s | 0.001090s | 0.001108s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001054s | 0.001103s | 0.001111s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001074s | 0.001114s | 0.001116s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001082s | 0.001108s | 0.001107s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001074s | 0.001103s | 0.001087s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001071s | 0.001088s | 0.001096s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001086s | 0.001090s | 0.001118s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001083s | 0.001092s | 0.001127s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001106s | 0.001110s | 0.001085s | byte equality observed |
| has_plus_test.test | 10 | 0.001099s | 0.001119s | 0.001090s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001113s | 0.001107s | 0.001098s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001096s | 0.001106s | 0.001108s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001086s | 0.001122s | 0.001117s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001096s | 0.001084s | 0.001076s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001096s | 0.001098s | 0.001108s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001091s | 0.001089s | 0.001090s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001087s | 0.001122s | 0.001106s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001098s | 0.001078s | 0.001119s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001095s | 0.001104s | 0.001096s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001098s | 0.001108s | 0.001121s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001080s | 0.001087s | 0.001112s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001095s | 0.001130s | 0.001092s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001103s | 0.001098s | 0.001111s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001105s | 0.001115s | 0.001114s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001165s | 0.001167s | 0.001169s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001130s | 0.001169s | 0.001191s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001166s | 0.001156s | 0.001224s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001093s | 0.001072s | 0.001101s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001110s | 0.001093s | 0.001122s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001110s | 0.001096s | 0.001128s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001098s | 0.001090s | 0.001115s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001110s | 0.001089s | 0.001099s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001109s | 0.001090s | 0.001123s | byte equality observed |
| integral_constant_test.test | 10 | 0.000513s | 0.000502s | 0.001111s | byte equality observed |
| is_abstract_test.test | 10 | 0.001103s | 0.001110s | 0.001110s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001108s | 0.001109s | 0.001121s | byte equality observed |
| is_array_test.test | 10 | 0.001099s | 0.001114s | 0.001111s | byte equality observed |
| is_assignable_test.test | 10 | 0.001104s | 0.001098s | 0.001119s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001113s | 0.001101s | 0.001102s | byte equality observed |
| is_base_of_test.test | 10 | 0.001101s | 0.001106s | 0.001130s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001092s | 0.001106s | 0.001099s | byte equality observed |
| is_class_test.test | 7 | 0.001110s | 0.001091s | 0.001117s | byte equality observed |
| is_complete_test.test | 10 | 0.001102s | 0.001092s | 0.001132s | byte equality observed |
| is_complex_test.test | 10 | 0.001087s | 0.001084s | 0.001115s | byte equality observed |
| is_compound_test.test | 10 | 0.001101s | 0.001108s | 0.001127s | byte equality observed |
| is_const_test.test | 10 | 0.001082s | 0.001099s | 0.001112s | byte equality observed |
| is_constructible_test.test | 10 | 0.001102s | 0.001108s | 0.001130s | byte equality observed |
| is_convertible_test.test | 10 | 0.001098s | 0.001097s | 0.001122s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001107s | 0.001097s | 0.001119s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001119s | 0.001094s | 0.001099s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001105s | 0.001107s | 0.001122s | byte equality observed |
| is_destructible_test.test | 10 | 0.001094s | 0.001112s | 0.001117s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001101s | 0.001093s | 0.001126s | byte equality observed |
| is_detected_test.test | 10 | 0.001100s | 0.001065s | 0.001122s | byte equality observed |
| is_empty_test.test | 10 | 0.001083s | 0.001100s | 0.001119s | byte equality observed |
| is_enum_test.test | 10 | 0.001090s | 0.001134s | 0.001112s | byte equality observed |
| is_final_test.test | 10 | 0.001120s | 0.001106s | 0.001116s | byte equality observed |
| is_float_test.test | 10 | 0.001115s | 0.001108s | 0.001119s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001088s | 0.001104s | 0.001109s | byte equality observed |
| is_function_test.test | 10 | 0.001107s | 0.001104s | 0.001103s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001098s | 0.001098s | 0.001117s | byte equality observed |
| is_integral_test.test | 10 | 0.001102s | 0.001108s | 0.001118s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001102s | 0.001116s | 0.001112s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001090s | 0.001101s | 0.001121s | byte equality observed |
| is_member_func_test.test | 10 | 0.001092s | 0.001118s | 0.001130s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001107s | 0.001115s | 0.001108s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001102s | 0.001082s | 0.001117s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001111s | 0.001128s | 0.001107s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001101s | 0.001099s | 0.001096s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001086s | 0.001116s | 0.001106s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001093s | 0.001129s | 0.001116s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001098s | 0.001118s | 0.001114s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001113s | 0.001105s | 0.001123s | byte equality observed |
| is_object_test.test | 10 | 0.001110s | 0.001112s | 0.001107s | byte equality observed |
| is_pod_test.test | 10 | 0.001092s | 0.001122s | 0.001103s | byte equality observed |
| is_pointer_test.test | 10 | 0.001105s | 0.001123s | 0.001119s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001111s | 0.001127s | 0.001104s | byte equality observed |
| is_reference_test.test | 10 | 0.001101s | 0.001106s | 0.001081s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001092s | 0.001120s | 0.001119s | byte equality observed |
| is_same_test.test | 10 | 0.001110s | 0.001110s | 0.001137s | byte equality observed |
| is_scalar_test.test | 10 | 0.001101s | 0.001091s | 0.001106s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001105s | 0.001131s | 0.001108s | byte equality observed |
| is_signed_test.test | 10 | 0.001106s | 0.001101s | 0.001102s | byte equality observed |
| is_stateless_test.test | 10 | 0.001103s | 0.001110s | 0.001110s | byte equality observed |
| is_swappable_test.test | 10 | 0.001105s | 0.001112s | 0.001135s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001139s | 0.001148s | 0.001138s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001089s | 0.001100s | 0.001107s | byte equality observed |
| is_union_test.test | 10 | 0.001079s | 0.001117s | 0.001111s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001076s | 0.001123s | 0.001128s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001094s | 0.001094s | 0.001139s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001092s | 0.001118s | 0.001143s | byte equality observed |
| is_void_test.test | 10 | 0.001121s | 0.001103s | 0.001124s | byte equality observed |
| is_volatile_test.test | 10 | 0.001107s | 0.001116s | 0.001116s | byte equality observed |
| make_signed_test.test | 10 | 0.001118s | 0.001106s | 0.001122s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001119s | 0.001125s | 0.001134s | byte equality observed |
| make_void_test.test | 10 | 0.001134s | 0.001139s | 0.001121s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000517s | 0.000518s | 0.001124s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000524s | 0.000530s | 0.001127s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000520s | 0.000524s | 0.001122s | byte equality observed |
| negation_test.test | 10 | 0.001170s | 0.001152s | 0.001101s | byte equality observed |
| promote_basic_test.test | 10 | 0.000522s | 0.000513s | 0.001110s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000525s | 0.000524s | 0.001086s | byte equality observed |
| promote_enum_test.test | 10 | 0.000523s | 0.000518s | 0.001101s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000517s | 0.000513s | 0.001121s | byte equality observed |
| rank_test.test | 10 | 0.001121s | 0.001137s | 0.001124s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001132s | 0.001131s | 0.001102s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001116s | 0.001123s | 0.001113s | byte equality observed |
| remove_const_test.test | 10 | 0.001105s | 0.001116s | 0.001124s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001107s | 0.001107s | 0.001106s | byte equality observed |
| remove_cv_test.test | 10 | 0.001107s | 0.001086s | 0.001116s | byte equality observed |
| remove_extent_test.test | 10 | 0.001099s | 0.001119s | 0.001106s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001110s | 0.001115s | 0.001135s | byte equality observed |
| remove_reference_test.test | 10 | 0.001124s | 0.001109s | 0.001108s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001120s | 0.001080s | 0.001112s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001098s | 0.001126s | 0.001099s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001114s | 0.001098s | 0.001116s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001090s | 0.001103s | 0.001100s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001107s | 0.001094s | 0.001120s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001103s | 0.001116s | 0.001127s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001118s | 0.001094s | 0.001103s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001116s | 0.001116s | 0.001109s | byte equality observed |
| type_identity_test.test | 10 | 0.001116s | 0.001095s | 0.001120s | byte equality observed |
| type_traits_test.test | 10 | 0.000516s | 0.000519s | 0.001076s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001244s | 0.001252s | 0.001253s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
