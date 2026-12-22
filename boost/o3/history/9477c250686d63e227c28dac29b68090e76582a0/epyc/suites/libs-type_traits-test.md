# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.124870 | 0.303715 | 0.494065 | 0.001495 | 0.001780 | 0.001620 |
| type_traits_test.test | RUN | 0.164894 | 0.340928 | 0.510861 | 0.000568 | 0.000598 | 0.001424 |
| type_identity_test.test | RUN | 0.364499 | 1.166565 | 2.957466 | 0.001553 | 0.001742 | 0.001630 |
| tricky_rvalue_test.test | RUN | 0.113476 | 0.248610 | 0.391495 | 0.001634 | 0.001728 | 0.001524 |
| tricky_partial_spec_test.test | RUN | 0.141134 | 0.374453 | 0.614660 | 0.001516 | 0.001608 | 0.001504 |
| tricky_is_enum_test.test | RUN | 0.104954 | 0.238473 | 0.359902 | 0.001613 | 0.001433 | 0.001562 |
| tricky_incomplete_type_test.test | RUN | 0.179056 | 0.378093 | 0.606302 | 0.001515 | 0.001588 | 0.001598 |
| tricky_function_type_test.test | RUN | 0.145703 | 0.403951 | 0.678916 | 0.001706 | 0.001685 | 0.001334 |
| tricky_add_pointer_test.test | RUN | 0.229287 | 0.701024 | 1.656337 | 0.001544 | 0.001765 | 0.001630 |
| tricky_abstract_type_test.test | RUN | 0.119449 | 0.249361 | 0.373395 | 0.001730 | 0.001445 | 0.001524 |
| remove_volatile_test.test | RUN | 0.308500 | 1.005725 | 2.616816 | 0.001725 | 0.001658 | 0.001602 |
| remove_reference_test.test | RUN | 0.335280 | 1.040162 | 2.731144 | 0.001698 | 0.001732 | 0.001617 |
| remove_pointer_test.test | RUN | 0.332412 | 1.089724 | 2.839661 | 0.001589 | 0.001784 | 0.001558 |
| remove_extent_test.test | RUN | 0.334619 | 1.070485 | 2.754891 | 0.001519 | 0.001726 | 0.001512 |
| remove_cv_test.test | RUN | 0.327989 | 1.068318 | 2.754303 | 0.001657 | 0.001732 | 0.001732 |
| remove_cv_ref_test.test | RUN | 0.729218 | 2.466786 | 6.617487 | 0.001577 | 0.001427 | 0.001462 |
| remove_const_test.test | RUN | 0.323081 | 0.994140 | 2.608790 | 0.001604 | 0.001680 | 0.001622 |
| remove_bounds_test.test | RUN | 0.337634 | 1.054329 | 2.746316 | 0.001602 | 0.001568 | 0.001717 |
| remove_all_extents_test.test | RUN | 0.330586 | 1.041010 | 2.630986 | 0.001575 | 0.001620 | 0.001428 |
| rank_test.test | RUN | 0.114808 | 0.263314 | 0.371872 | 0.001472 | 0.001455 | 0.001648 |
| promote_mpl_test.test | RUN | 0.093687 | 0.226650 | 0.276646 | 0.000600 | 0.000633 | 0.001613 |
| promote_enum_test.test | RUN | 0.022467 | 0.055835 | 0.071940 | 0.000570 | 0.000676 | 0.001546 |
| promote_enum_msvc_bug_test.test | RUN | 0.020484 | 0.049660 | 0.059158 | 0.000619 | 0.000626 | 0.001608 |
| promote_basic_test.test | RUN | 0.025433 | 0.066428 | 0.068613 | 0.000588 | 0.000587 | 0.001616 |
| negation_test.test | RUN | 0.107667 | 0.240380 | 0.363940 | 0.001484 | 0.001536 | 0.001441 |
| mpl_interop_test3.test | RUN | 0.087531 | 0.211821 | 0.260891 | 0.000651 | 0.000618 | 0.001688 |
| mpl_interop_test2.test | RUN | 0.032486 | 0.068156 | 0.064494 | 0.000584 | 0.000647 | 0.001620 |
| mpl_interop_test1.test | RUN | 0.017273 | 0.046187 | 0.051205 | 0.000628 | 0.000778 | 0.001658 |
| make_void_test.test | RUN | 0.113232 | 0.246091 | 0.391898 | 0.001728 | 0.001577 | 0.001616 |
| make_unsigned_test.test | RUN | 0.136526 | 0.333894 | 0.531201 | 0.001522 | 0.001552 | 0.001634 |
| make_signed_test.test | RUN | 0.139895 | 0.331066 | 0.587904 | 0.001423 | 0.001414 | 0.001381 |
| is_volatile_test.test | RUN | 0.117467 | 0.283815 | 0.431550 | 0.001241 | 0.001738 | 0.001710 |
| is_void_test.test | RUN | 0.116715 | 0.267550 | 0.400756 | 0.001677 | 0.001677 | 0.001575 |
| is_virtual_base_of_test.test | RUN | 0.135921 | 0.336151 | 0.579662 | 0.001537 | 0.001499 | 0.001171 |
| is_unsigned_test.test | RUN | 0.115107 | 0.286485 | 0.453578 | 0.001226 | 0.001507 | 0.001587 |
| is_unscoped_enum_test.test | RUN | 0.110481 | 0.255300 | 0.329528 | 0.001411 | 0.001645 | 0.001339 |
| is_union_test.test | RUN | 0.124079 | 0.310117 | 0.521022 | 0.001488 | 0.001815 | 0.001771 |
| is_unbounded_array_test.test | RUN | 0.114418 | 0.272285 | 0.420275 | 0.001507 | 0.001735 | 0.001714 |
| is_trivially_copyable_test.test | RUN | 0.185677 | 0.557865 | 1.074673 | 0.001535 | 0.001684 | 0.001524 |
| is_swappable_test.test | RUN | 0.153494 | 0.418221 | 0.760657 | 0.001458 | 0.001442 | 0.001620 |
| is_stateless_test.test | RUN | 0.172455 | 0.476212 | 0.893845 | 0.001493 | 0.001622 | 0.001300 |
| is_signed_test.test | RUN | 0.119636 | 0.268779 | 0.403155 | 0.001495 | 0.001500 | 0.001563 |
| is_scoped_enum_test.test | RUN | 0.116054 | 0.253401 | 0.334449 | 0.001498 | 0.001724 | 0.001653 |
| is_scalar_test.test | RUN | 0.149197 | 0.445129 | 0.811484 | 0.001602 | 0.001824 | 0.001149 |
| is_same_test.test | RUN | 0.112794 | 0.262578 | 0.374525 | 0.001505 | 0.001581 | 0.001626 |
| is_rvalue_reference_test.test | RUN | 0.119775 | 0.293478 | 0.493856 | 0.001573 | 0.001646 | 0.001172 |
| is_reference_test.test | RUN | 0.123555 | 0.298442 | 0.456129 | 0.001495 | 0.001774 | 0.001431 |
| is_polymorphic_test.test | RUN | 0.123528 | 0.309091 | 0.508407 | 0.001671 | 0.001700 | 0.001728 |
| is_pointer_test.test | RUN | 0.124684 | 0.303970 | 0.483861 | 0.001680 | 0.001219 | 0.001608 |
| is_pod_test.test | RUN | 0.163556 | 0.494935 | 0.926074 | 0.001355 | 0.001768 | 0.001607 |
| is_object_test.test | RUN | 0.115471 | 0.252942 | 0.391959 | 0.001508 | 0.001760 | 0.001721 |
| is_nothrow_swappable_test.test | RUN | 0.163566 | 0.450734 | 0.863869 | 0.001678 | 0.001538 | 0.001726 |
| is_nothrow_move_constructible_test.test | RUN | 0.158433 | 0.479505 | 0.882291 | 0.001234 | 0.001445 | 0.001590 |
| is_nothrow_move_assignable_test.test | RUN | 0.164245 | 0.478085 | 0.885590 | 0.001556 | 0.001740 | 0.001083 |
| is_noncopyable_test.test | RUN | 0.111971 | 0.256206 | 0.397409 | 0.001460 | 0.001526 | 0.001366 |
| is_member_pointer_test.test | RUN | 0.115934 | 0.258556 | 0.379370 | 0.001670 | 0.001633 | 0.001761 |
| is_member_obj_test.test | RUN | 0.114202 | 0.265843 | 0.407103 | 0.001596 | 0.001422 | 0.001466 |
| is_member_func_test.test | RUN | 0.116595 | 0.284897 | 0.465581 | 0.001546 | 0.001627 | 0.001378 |
| is_lvalue_reference_test.test | RUN | 0.121236 | 0.300097 | 0.458434 | 0.001518 | 0.001686 | 0.001499 |
| is_list_constructible_test.test | RUN | 0.140515 | 0.349388 | 0.506007 | 0.001602 | 0.001698 | 0.001621 |
| is_integral_test.test | RUN | 0.142342 | 0.428437 | 0.737244 | 0.001468 | 0.001584 | 0.001396 |
| is_fundamental_test.test | RUN | 0.147037 | 0.434063 | 0.781902 | 0.001304 | 0.001415 | 0.001740 |
| is_function_test.test | RUN | 0.117958 | 0.275114 | 0.447329 | 0.001447 | 0.001584 | 0.001444 |
| is_floating_point_test.test | RUN | 0.122387 | 0.307361 | 0.503267 | 0.001620 | 0.001530 | 0.001602 |
| is_float_test.test | RUN | 0.118755 | 0.312666 | 0.481466 | 0.001555 | 0.001601 | 0.001568 |
| is_final_test.test | RUN | 0.119005 | 0.298008 | 0.464851 | 0.001322 | 0.001613 | 0.001594 |
| is_enum_test.test | RUN | 0.112785 | 0.246665 | 0.400536 | 0.001199 | 0.001415 | 0.001330 |
| is_empty_test.test | RUN | 0.120407 | 0.280756 | 0.448700 | 0.001670 | 0.001782 | 0.001634 |
| is_detected_test.test | RUN | 0.110572 | 0.244617 | 0.326962 | 0.001588 | 0.001699 | 0.001668 |
| is_detected_exact_test.test | RUN | 0.109724 | 0.249499 | 0.350181 | 0.001311 | 0.001490 | 0.001616 |
| is_destructible_test.test | RUN | 0.160308 | 0.470273 | 0.882166 | 0.001476 | 0.001746 | 0.001700 |
| is_default_constr_test.test | RUN | 0.157449 | 0.493159 | 0.914918 | 0.001908 | 0.001524 | 0.001726 |
| is_copy_constructible_test.test | RUN | 0.172779 | 0.518655 | 0.959621 | 0.001576 | 0.001585 | 0.001568 |
| is_copy_assignable_test.test | RUN | 0.168564 | 0.511571 | 0.946546 | 0.001449 | 0.001498 | 0.001363 |
| is_convertible_test.test | RUN | 0.164105 | 0.449831 | 0.773491 | 0.001618 | 0.001716 | 0.001337 |
| is_constructible_test.test | RUN | 0.134208 | 0.334758 | 0.520008 | 0.001609 | 0.001675 | 0.001532 |
| is_const_test.test | RUN | 0.116024 | 0.293177 | 0.431714 | 0.001362 | 0.001483 | 0.001441 |
| is_compound_test.test | RUN | 0.109305 | 0.242187 | 0.351214 | 0.001704 | 0.001515 | 0.001554 |
| is_complex_test.test | RUN | 0.150146 | 0.324659 | 0.492838 | 0.001608 | 0.001756 | 0.001466 |
| is_complete_test.test | RUN | 0.133445 | 0.342849 | 0.583442 | 0.001484 | 0.001295 | 0.001334 |
| is_class_test.test | RUN | 0.122854 | 0.294927 | 0.497174 | 0.001583 | 0.001439 | 0.001364 |
| is_bounded_array_test.test | RUN | 0.116081 | 0.276967 | 0.398921 | 0.001575 | 0.001607 | 0.001601 |
| is_base_of_test.test | RUN | 0.123515 | 0.292990 | 0.469371 | 0.001659 | 0.001724 | 0.001554 |
| is_base_and_derived_test.test | RUN | 0.123826 | 0.290357 | 0.465223 | 0.001536 | 0.001665 | 0.001422 |
| is_assignable_test.test | RUN | 0.150301 | 0.413664 | 0.717147 | 0.001511 | 0.001778 | 0.001642 |
| is_array_test.test | RUN | 0.118893 | 0.277992 | 0.459772 | 0.001584 | 0.001444 | 0.001370 |
| is_arithmetic_test.test | RUN | 0.139835 | 0.412860 | 0.752209 | 0.001599 | 0.001716 | 0.001609 |
| is_abstract_test.test | RUN | 0.275733 | 1.148999 | 2.497651 | 0.001678 | 0.001592 | 0.001807 |
| integral_constant_test.test | RUN | 0.017452 | 0.044436 | 0.053339 | 0.000737 | 0.000781 | 0.001482 |
| has_virtual_destructor_test.test | RUN | 0.125746 | 0.334832 | 0.572925 | 0.001637 | 0.001760 | 0.001645 |
| has_unary_plus_test.test | RUN | 0.253479 | 1.282620 | 1.964885 | 0.001707 | 0.001648 | 0.001714 |
| has_unary_minus_test.test | RUN | 0.250171 | 1.241306 | 1.916260 | 0.001422 | 0.001621 | 0.001630 |
| has_trivial_move_constructor_test.test | RUN | 0.163818 | 0.464166 | 0.946526 | 0.001434 | 0.001438 | 0.001520 |
| has_trivial_move_assign_test.test | RUN | 0.166776 | 0.488824 | 0.893501 | 0.001600 | 0.001610 | 0.001645 |
| has_trivial_destructor_test.test | RUN | 0.163794 | 0.491137 | 0.900824 | 0.001721 | 0.001280 | 0.001720 |
| has_trivial_copy_test.test | RUN | 0.171094 | 0.543179 | 0.958475 | 0.001601 | 0.001744 | 0.001800 |
| has_trivial_constr_test.test | RUN | 0.175096 | 0.524818 | 0.956202 | 0.001535 | 0.001751 | 0.001703 |
| has_trivial_assign_test.test | RUN | 0.167419 | 0.528281 | 0.947071 | 0.001746 | 0.001892 | 0.001838 |
| has_right_shift_test.test | RUN | 0.259474 | 0.956883 | 2.062057 | 0.001615 | 0.001642 | 0.001720 |
| has_right_shift_assign_test.test | RUN | 0.251226 | 0.916550 | 1.940332 | 0.001480 | 0.001553 | 0.001656 |
| has_prefix_classes3_test.test | RUN | 0.182698 | 0.504079 | 1.034792 | 0.001380 | 0.001740 | 0.001507 |
| has_prefix_classes2_test.test | RUN | 0.177589 | 0.540972 | 1.025281 | 0.001496 | 0.001652 | 0.001458 |
| has_prefix_classes1_test.test | RUN | 0.176736 | 0.554375 | 0.955771 | 0.001474 | 0.001794 | 0.001627 |
| has_prefix_classes0_test.test | RUN | 0.174904 | 0.558679 | 1.000864 | 0.001605 | 0.001766 | 0.001649 |
| has_pre_increment_test.test | RUN | 0.248417 | 1.221194 | 1.949763 | 0.001721 | 0.001428 | 0.001531 |
| has_pre_decrement_test.test | RUN | 0.249110 | 1.260546 | 1.907211 | 0.001530 | 0.001697 | 0.001569 |
| has_postfix_classes3_test.test | RUN | 0.177342 | 0.530856 | 1.038100 | 0.001640 | 0.001738 | 0.001572 |
| has_postfix_classes2_test.test | RUN | 0.177441 | 0.526732 | 0.973727 | 0.001279 | 0.001753 | 0.001391 |
| has_postfix_classes1_test.test | RUN | 0.176519 | 0.533949 | 1.004377 | 0.001565 | 0.001768 | 0.001653 |
| has_postfix_classes0_test.test | RUN | 0.177919 | 0.545540 | 1.017133 | 0.001560 | 0.001821 | 0.001645 |
| has_post_increment_test.test | RUN | 0.247455 | 1.270095 | 1.978433 | 0.001351 | 0.001530 | 0.001782 |
| has_post_decrement_test.test | RUN | 0.245053 | 1.277205 | 1.970860 | 0.001653 | 0.001609 | 0.001495 |
| has_plus_test.test | RUN | 0.247295 | 0.898862 | 1.935279 | 0.001668 | 0.001597 | 0.001507 |
| has_plus_assign_test.test | RUN | 0.253240 | 0.884715 | 1.972188 | 0.001526 | 0.001749 | 0.001732 |
| has_operator_new_test.test | RUN | 0.166129 | 0.487292 | 0.844022 | 0.001224 | 0.001530 | 0.001694 |
| has_nothrow_destructor_test.test | RUN | 0.167222 | 0.524587 | 0.979594 | 0.001440 | 0.001603 | 0.001558 |
| has_nothrow_copy_test.test | RUN | 0.164526 | 0.503153 | 0.906884 | 0.001579 | 0.001417 | 0.001658 |
| has_nothrow_constr_test.test | RUN | 0.155934 | 0.483138 | 0.917830 | 0.001495 | 0.001828 | 0.001467 |
| has_nothrow_assign_test.test | RUN | 0.159923 | 0.474525 | 0.902560 | 0.001604 | 0.001703 | 0.001604 |
| has_not_equal_to_test.test | RUN | 0.251567 | 1.183105 | 1.984428 | 0.001480 | 0.001563 | 0.001612 |
| has_negate_test.test | RUN | 0.237302 | 0.851918 | 1.843397 | 0.001862 | 0.001754 | 0.001614 |
| has_multiplies_test.test | RUN | 0.247990 | 0.935530 | 1.964289 | 0.001568 | 0.001778 | 0.001564 |
| has_multiplies_assign_test.test | RUN | 0.253656 | 0.955559 | 1.971856 | 0.001353 | 0.001735 | 0.001636 |
| has_modulus_test.test | RUN | 0.254226 | 0.890635 | 1.955952 | 0.001698 | 0.001802 | 0.001776 |
| has_modulus_assign_test.test | RUN | 0.248636 | 0.902483 | 1.939078 | 0.001630 | 0.001656 | 0.001573 |
| has_minus_test.test | RUN | 0.252067 | 0.902540 | 1.998296 | 0.001476 | 0.001456 | 0.001632 |
| has_minus_assign_test.test | RUN | 0.258249 | 0.951463 | 1.949385 | 0.001733 | 0.001634 | 0.001774 |
| has_logical_or_test.test | RUN | 0.255329 | 0.892998 | 1.948031 | 0.001712 | 0.001843 | 0.001584 |
| has_logical_not_test.test | RUN | 0.238003 | 0.904001 | 1.875440 | 0.001508 | 0.001888 | 0.001691 |
| has_logical_and_test.test | RUN | 0.252384 | 0.910290 | 1.939032 | 0.001496 | 0.001492 | 0.001444 |
| has_less_test.test | RUN | 0.253145 | 1.248447 | 1.930152 | 0.001352 | 0.001640 | 0.001614 |
| has_less_equal_test.test | RUN | 0.254203 | 1.198748 | 1.910500 | 0.001588 | 0.001736 | 0.001616 |
| has_left_shift_test.test | RUN | 0.276195 | 1.149034 | 2.420242 | 0.001627 | 0.001702 | 0.001320 |
| has_left_shift_assign_test.test | RUN | 0.249767 | 0.917910 | 1.966782 | 0.001436 | 0.001598 | 0.001372 |
| has_greater_test.test | RUN | 0.254317 | 1.248639 | 1.928011 | 0.001332 | 0.001637 | 0.001400 |
| has_greater_equal_test.test | RUN | 0.251169 | 1.223391 | 1.955135 | 0.001680 | 0.001580 | 0.001758 |
| has_equal_to_test.test | RUN | 0.247701 | 1.212891 | 1.994554 | 0.001574 | 0.001677 | 0.001333 |
| has_divides_test.test | RUN | 0.247487 | 0.928647 | 1.980467 | 0.001567 | 0.001611 | 0.001359 |
| has_divides_assign_test.test | RUN | 0.250825 | 0.916339 | 1.915108 | 0.001632 | 0.001757 | 0.001294 |
| has_dereference_test.test | RUN | 0.239410 | 0.886256 | 1.848601 | 0.001455 | 0.001562 | 0.001603 |
| has_complement_test.test | RUN | 0.246744 | 1.251178 | 1.974847 | 0.001497 | 0.001619 | 0.001556 |
| has_bit_xor_test.test | RUN | 0.254872 | 0.883312 | 1.997712 | 0.001543 | 0.001616 | 0.001274 |
| has_bit_xor_assign_test.test | RUN | 0.245820 | 0.881995 | 1.896391 | 0.001533 | 0.001806 | 0.001252 |
| has_bit_or_test.test | RUN | 0.251749 | 0.906904 | 1.930674 | 0.001587 | 0.001577 | 0.001645 |
| has_bit_or_assign_test.test | RUN | 0.246300 | 0.899741 | 1.996419 | 0.001658 | 0.001778 | 0.001300 |
| has_bit_and_test.test | RUN | 0.249268 | 0.899519 | 1.958760 | 0.001530 | 0.001810 | 0.001532 |
| has_bit_and_assign_test.test | RUN | 0.249442 | 0.890747 | 1.946991 | 0.001544 | 0.001802 | 0.001159 |
| has_binary_classes9_test.test | RUN | 0.267860 | 1.065873 | 2.134518 | 0.001697 | 0.001585 | 0.001600 |
| has_binary_classes8_test.test | RUN | 0.262893 | 1.058768 | 2.173101 | 0.001534 | 0.001713 | 0.001485 |
| has_binary_classes7_test.test | RUN | 0.253294 | 1.060658 | 2.109754 | 0.001317 | 0.001771 | 0.001669 |
| has_binary_classes6_test.test | RUN | 0.264144 | 1.112122 | 2.186372 | 0.001780 | 0.001826 | 0.001498 |
| has_binary_classes5_test.test | RUN | 0.266721 | 1.024142 | 2.123111 | 0.001638 | 0.001624 | 0.001598 |
| has_binary_classes4_test.test | RUN | 0.269190 | 1.071871 | 2.120848 | 0.001358 | 0.001786 | 0.001514 |
| has_binary_classes3_test.test | RUN | 0.262959 | 1.133145 | 2.170660 | 0.001439 | 0.001784 | 0.001241 |
| has_binary_classes2_test.test | RUN | 0.272920 | 1.105022 | 2.159824 | 0.001317 | 0.001720 | 0.001600 |
| has_binary_classes1_test.test | RUN | 0.265154 | 1.032532 | 2.078111 | 0.001646 | 0.001612 | 0.001366 |
| has_binary_classes0_test.test | RUN | 0.266848 | 1.068145 | 2.112915 | 0.001477 | 0.001757 | 0.001623 |
| function_traits_test.test | RUN | 0.122889 | 0.297374 | 0.468334 | 0.001726 | 0.001448 | 0.001488 |
| floating_point_promotion_test.test | RUN | 0.116429 | 0.277434 | 0.432807 | 0.001425 | 0.001470 | 0.001632 |
| extent_test.test | RUN | 0.116689 | 0.287197 | 0.468369 | 0.001203 | 0.001630 | 0.001794 |
| enable_if_test.test | RUN | 0.110088 | 0.237989 | 0.301941 | 0.001676 | 0.001665 | 0.001280 |
| disjunction_test.test | RUN | 0.111920 | 0.253247 | 0.359695 | 0.001484 | 0.001547 | 0.001655 |
| detected_test.test | RUN | 0.106615 | 0.245127 | 0.332952 | 0.001653 | 0.001642 | 0.001688 |
| detected_or_test.test | RUN | 0.111485 | 0.251240 | 0.361629 | 0.001327 | 0.001476 | 0.001721 |
| decay_test.test | RUN | 0.313866 | 0.990827 | 2.227203 | 0.001606 | 0.001568 | 0.001372 |
| cxx14_aliases_test.test | RUN | 0.175052 | 0.359793 | 0.573721 | 0.001435 | 0.001354 | 0.001305 |
| copy_reference_test.test | RUN | 0.108680 | 0.254060 | 0.381743 | 0.001262 | 0.001693 | 0.001238 |
| copy_cv_test.test | RUN | 0.112606 | 0.262296 | 0.428783 | 0.001536 | 0.001562 | 0.001608 |
| copy_cv_ref_test.test | RUN | 0.166680 | 0.447140 | 0.911611 | 0.001681 | 0.001628 | 0.001671 |
| conjunction_test.test | RUN | 0.112327 | 0.247121 | 0.377272 | 0.001561 | 0.001582 | 0.001616 |
| conditional_test.test | RUN | 0.109423 | 0.247360 | 0.374929 | 0.001568 | 0.001335 | 0.001675 |
| common_type_test.test | RUN | 0.151305 | 0.386131 | 0.724159 | 0.001493 | 0.001544 | 0.001332 |
| common_type_sfinae_test.test | RUN | 0.109739 | 0.244463 | 0.355426 | 0.001774 | 0.001565 | 0.001534 |
| common_type_sfinae2_test.test | RUN | 0.112620 | 0.242026 | 0.361917 | 0.001502 | 0.001345 | 0.001590 |
| common_type_6_test.test | RUN | 0.116483 | 0.257186 | 0.396400 | 0.001523 | 0.001814 | 0.001116 |
| common_type_5_test.test | RUN | 0.116713 | 0.250061 | 0.393547 | 0.001503 | 0.001482 | 0.001359 |
| common_type_4_test.test | RUN | 0.124343 | 0.275787 | 0.455122 | 0.001488 | 0.001536 | 0.001396 |
| common_type_3_test.test | RUN | 0.110022 | 0.234736 | 0.343991 | 0.001552 | 0.001506 | 0.001242 |
| common_type_2_test.test | RUN | 0.150488 | 0.383393 | 0.701411 | 0.001431 | 0.001769 | 0.001600 |
| alignment_of_test.test | RUN | 0.118945 | 0.304058 | 0.477279 | 0.001665 | 0.001596 | 0.001586 |
| alignment_of_a2_test.test | RUN | 0.128131 | 0.293410 | 0.463028 | 0.001550 | 0.001330 | 0.001410 |
| aligned_storage_test.test | RUN | 0.127103 | 0.296120 | 0.425384 | 0.001586 | 0.001472 | 0.001506 |
| aligned_storage_empy_test.test | RUN | 0.140345 | 0.334005 | 0.549849 | 0.001494 | 0.001788 | 0.001540 |
| aligned_storage_a2_test.test | RUN | 0.121955 | 0.292786 | 0.428366 | 0.001734 | 0.001967 | 0.001788 |
| add_volatile_test.test | RUN | 0.286680 | 0.872941 | 2.160001 | 0.001354 | 0.001686 | 0.001620 |
| add_rvalue_reference_test.test | RUN | 0.322830 | 0.995771 | 2.506706 | 0.001520 | 0.001733 | 0.001682 |
| add_reference_test.test | RUN | 0.313086 | 0.970937 | 2.523173 | 0.001631 | 0.001784 | 0.001590 |
| add_pointer_test.test | RUN | 0.195114 | 0.538096 | 1.274817 | 0.001371 | 0.001508 | 0.001425 |
| add_lvalue_reference_test.test | RUN | 0.310099 | 0.956994 | 2.470133 | 0.001378 | 0.001532 | 0.001320 |
| add_cv_test.test | RUN | 0.297018 | 0.895645 | 2.314598 | 0.001550 | 0.001328 | 0.001619 |
| add_const_test.test | RUN | 0.298128 | 0.924423 | 2.270825 | 0.001504 | 0.001674 | 0.001390 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.107212 | 0.235059 | 0.340995 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.107073 | 0.240873 | 0.356675 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.103802 | 0.222164 | 0.337802 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.103827 | 0.227385 | 0.296478 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.103644 | 0.230078 | 0.321110 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.102989 | 0.221777 | 0.308445 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.105262 | 0.229134 | 0.329552 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.103515 | 0.225687 | 0.334553 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.102481 | 0.229080 | 0.317866 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.104111 | 0.225315 | 0.339859 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.104797 | 0.231476 | 0.320641 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.104444 | 0.229737 | 0.329120 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.103618 | 0.232909 | 0.318478 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.105483 | 0.226353 | 0.333829 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.101252 | 0.231621 | 0.318536 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.101851 | 0.225093 | 0.335424 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.101880 | 0.229607 | 0.316365 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.105711 | 0.229712 | 0.338339 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.104066 | 0.233245 | 0.321599 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.103048 | 0.227037 | 0.318754 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.102731 | 0.231215 | 0.332995 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.104307 | 0.225058 | 0.333708 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.167078 | 0.492475 | 0.944235 | 0.001685 | 0.001620 | 0.001504 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.161084 | 0.488389 | 0.895769 | 0.001336 | 0.001726 | 0.001765 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.161876 | 0.495664 | 0.939083 | 0.001516 | 0.001588 | 0.001571 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.167150 | 0.489659 | 0.938847 | 0.001278 | 0.001267 | 0.001140 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.101794 | 0.317594 | 0.561317 | 0.001227 | 0.001261 | 0.001291 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974×† | 1.005×, 0.944× | 1.041× |
| clang | 1.040×† | 1.057×, 1.023× | 0.926× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000983s | 0.000965s | 0.000952s | byte equality observed |
| add_cv_test.test | 10 | 0.000970s | 0.000941s | 0.000997s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000990s | 0.000989s | 0.000970s | byte equality observed |
| add_pointer_test.test | 10 | 0.000970s | 0.000963s | 0.000960s | byte equality observed |
| add_reference_test.test | 10 | 0.000972s | 0.000970s | 0.000957s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000982s | 0.000963s | 0.000971s | byte equality observed |
| add_volatile_test.test | 10 | 0.000977s | 0.000976s | 0.000945s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001057s | 0.001093s | 0.001056s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000977s | 0.000982s | 0.000949s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001074s | 0.001071s | 0.001065s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000960s | 0.000946s | 0.000944s | byte equality observed |
| alignment_of_test.test | 10 | 0.000953s | 0.000969s | 0.000952s | byte equality observed |
| common_type_2_test.test | 10 | 0.000977s | 0.000967s | 0.000946s | byte equality observed |
| common_type_3_test.test | 10 | 0.000971s | 0.001002s | 0.000968s | byte equality observed |
| common_type_4_test.test | 10 | 0.000952s | 0.000963s | 0.000969s | byte equality observed |
| common_type_5_test.test | 10 | 0.000976s | 0.000950s | 0.000955s | byte equality observed |
| common_type_6_test.test | 10 | 0.000989s | 0.000993s | 0.000961s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000996s | 0.000964s | 0.000980s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000995s | 0.000959s | 0.000961s | byte equality observed |
| common_type_test.test | 10 | 0.000990s | 0.000974s | 0.000992s | byte equality observed |
| conditional_test.test | 10 | 0.000946s | 0.000963s | 0.000953s | byte equality observed |
| conjunction_test.test | 10 | 0.000986s | 0.000962s | 0.000937s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000985s | 0.000960s | 0.000942s | byte equality observed |
| copy_cv_test.test | 10 | 0.000979s | 0.000987s | 0.000975s | byte equality observed |
| copy_reference_test.test | 10 | 0.000971s | 0.000961s | 0.000962s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000978s | 0.000989s | 0.000989s | byte equality observed |
| decay_test.test | 10 | 0.000963s | 0.000973s | 0.000962s | byte equality observed |
| detected_or_test.test | 10 | 0.000970s | 0.001017s | 0.000970s | byte equality observed |
| detected_test.test | 10 | 0.000994s | 0.000973s | 0.000963s | byte equality observed |
| disjunction_test.test | 10 | 0.000941s | 0.000972s | 0.000951s | byte equality observed |
| enable_if_test.test | 10 | 0.000980s | 0.000949s | 0.000974s | byte equality observed |
| extent_test.test | 10 | 0.000964s | 0.000997s | 0.000975s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000977s | 0.000977s | 0.000946s | byte equality observed |
| function_traits_test.test | 10 | 0.000992s | 0.000988s | 0.000985s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000962s | 0.000955s | 0.000965s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000951s | 0.000977s | 0.000960s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000996s | 0.000980s | 0.000965s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001004s | 0.001005s | 0.000972s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000969s | 0.000982s | 0.000953s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000990s | 0.000987s | 0.000953s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000934s | 0.000972s | 0.000968s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000964s | 0.000977s | 0.000950s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000951s | 0.000997s | 0.000989s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000968s | 0.000985s | 0.000981s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000971s | 0.000992s | 0.000993s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000950s | 0.001003s | 0.000960s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001016s | 0.001031s | 0.000965s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000971s | 0.000963s | 0.000982s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000989s | 0.001022s | 0.000987s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000961s | 0.001014s | 0.000959s | byte equality observed |
| has_complement_test.test | 10 | 0.000984s | 0.000987s | 0.000955s | byte equality observed |
| has_dereference_test.test | 10 | 0.000988s | 0.000993s | 0.000973s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000963s | 0.001029s | 0.000960s | byte equality observed |
| has_divides_test.test | 10 | 0.001017s | 0.001010s | 0.000975s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001010s | 0.001003s | 0.000975s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000956s | 0.001027s | 0.000974s | byte equality observed |
| has_greater_test.test | 10 | 0.000984s | 0.001040s | 0.000963s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000966s | 0.001029s | 0.000969s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000963s | 0.001033s | 0.000957s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000963s | 0.001058s | 0.000972s | byte equality observed |
| has_less_test.test | 10 | 0.000999s | 0.001048s | 0.000962s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000972s | 0.001040s | 0.000966s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000988s | 0.001030s | 0.000968s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000944s | 0.001054s | 0.000991s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000967s | 0.001037s | 0.000958s | byte equality observed |
| has_minus_test.test | 10 | 0.000989s | 0.001045s | 0.000951s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000992s | 0.001044s | 0.000994s | byte equality observed |
| has_modulus_test.test | 9 | 0.001025s | 0.001055s | 0.000975s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001032s | 0.001025s | 0.000981s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000997s | 0.001040s | 0.000958s | byte equality observed |
| has_negate_test.test | 10 | 0.001031s | 0.001060s | 0.000979s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001041s | 0.001032s | 0.000962s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001011s | 0.001042s | 0.000944s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001053s | 0.001049s | 0.000981s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001050s | 0.001045s | 0.000978s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001055s | 0.001022s | 0.000982s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001037s | 0.001065s | 0.000948s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001051s | 0.001035s | 0.000955s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001052s | 0.001055s | 0.000986s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001071s | 0.001035s | 0.000977s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001080s | 0.001041s | 0.000970s | byte equality observed |
| has_plus_test.test | 10 | 0.001076s | 0.001046s | 0.000954s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001095s | 0.001045s | 0.000965s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001084s | 0.001046s | 0.000982s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001086s | 0.001055s | 0.000968s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001097s | 0.001002s | 0.000990s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001093s | 0.001046s | 0.000998s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001097s | 0.001068s | 0.000959s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001100s | 0.001074s | 0.000965s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001065s | 0.001045s | 0.000996s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001089s | 0.001032s | 0.000985s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001091s | 0.001059s | 0.000972s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001100s | 0.001049s | 0.000992s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001083s | 0.001051s | 0.000962s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001099s | 0.001078s | 0.000977s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001079s | 0.001045s | 0.000971s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001172s | 0.001117s | 0.001028s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001140s | 0.001111s | 0.001026s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001132s | 0.001100s | 0.001083s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001090s | 0.001017s | 0.001029s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001061s | 0.001032s | 0.001026s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001082s | 0.001043s | 0.001011s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001091s | 0.001085s | 0.001044s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001098s | 0.001101s | 0.001022s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001111s | 0.001087s | 0.001049s | byte equality observed |
| integral_constant_test.test | 10 | 0.000513s | 0.000518s | 0.001038s | byte equality observed |
| is_abstract_test.test | 10 | 0.001102s | 0.001138s | 0.001026s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001108s | 0.001095s | 0.001048s | byte equality observed |
| is_array_test.test | 10 | 0.001095s | 0.001105s | 0.001047s | byte equality observed |
| is_assignable_test.test | 10 | 0.001075s | 0.001113s | 0.001025s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001076s | 0.001073s | 0.001059s | byte equality observed |
| is_base_of_test.test | 10 | 0.001087s | 0.001101s | 0.001083s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001084s | 0.001100s | 0.001074s | byte equality observed |
| is_class_test.test | 10 | 0.001110s | 0.001085s | 0.001086s | byte equality observed |
| is_complete_test.test | 10 | 0.001086s | 0.001118s | 0.001092s | byte equality observed |
| is_complex_test.test | 10 | 0.001089s | 0.001105s | 0.001113s | byte equality observed |
| is_compound_test.test | 10 | 0.001095s | 0.001101s | 0.001125s | byte equality observed |
| is_const_test.test | 10 | 0.001109s | 0.001096s | 0.001109s | byte equality observed |
| is_constructible_test.test | 10 | 0.001078s | 0.001095s | 0.001108s | byte equality observed |
| is_convertible_test.test | 10 | 0.001086s | 0.001111s | 0.001102s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001084s | 0.001139s | 0.001114s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001091s | 0.001093s | 0.001126s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001094s | 0.001114s | 0.001101s | byte equality observed |
| is_destructible_test.test | 10 | 0.001104s | 0.001117s | 0.001113s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001093s | 0.001112s | 0.001104s | byte equality observed |
| is_detected_test.test | 10 | 0.001091s | 0.001083s | 0.001110s | byte equality observed |
| is_empty_test.test | 10 | 0.001098s | 0.001109s | 0.001099s | byte equality observed |
| is_enum_test.test | 10 | 0.001087s | 0.001094s | 0.001096s | byte equality observed |
| is_final_test.test | 10 | 0.001098s | 0.001119s | 0.001104s | byte equality observed |
| is_float_test.test | 10 | 0.001104s | 0.001101s | 0.001102s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001096s | 0.001084s | 0.001092s | byte equality observed |
| is_function_test.test | 10 | 0.001093s | 0.001119s | 0.001097s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001093s | 0.001089s | 0.001090s | byte equality observed |
| is_integral_test.test | 10 | 0.001078s | 0.001091s | 0.001110s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001084s | 0.001108s | 0.001104s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001088s | 0.001115s | 0.001080s | byte equality observed |
| is_member_func_test.test | 10 | 0.001091s | 0.001110s | 0.001114s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001094s | 0.001097s | 0.001093s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001105s | 0.001099s | 0.001090s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001113s | 0.001115s | 0.001086s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001090s | 0.001089s | 0.001085s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001080s | 0.001100s | 0.001103s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001095s | 0.001093s | 0.001101s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001116s | 0.001103s | 0.001111s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001108s | 0.001096s | 0.001113s | byte equality observed |
| is_object_test.test | 10 | 0.001087s | 0.001117s | 0.001110s | byte equality observed |
| is_pod_test.test | 10 | 0.001108s | 0.001117s | 0.001092s | byte equality observed |
| is_pointer_test.test | 10 | 0.001106s | 0.001115s | 0.001118s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001099s | 0.001084s | 0.001121s | byte equality observed |
| is_reference_test.test | 10 | 0.001116s | 0.001099s | 0.001115s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001101s | 0.001096s | 0.001105s | byte equality observed |
| is_same_test.test | 10 | 0.001108s | 0.001104s | 0.001105s | byte equality observed |
| is_scalar_test.test | 10 | 0.001086s | 0.001091s | 0.001098s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001097s | 0.001092s | 0.001101s | byte equality observed |
| is_signed_test.test | 10 | 0.001107s | 0.001085s | 0.001105s | byte equality observed |
| is_stateless_test.test | 10 | 0.001099s | 0.001093s | 0.001109s | byte equality observed |
| is_swappable_test.test | 10 | 0.001121s | 0.001112s | 0.001115s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001134s | 0.001151s | 0.001126s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001111s | 0.001094s | 0.001094s | byte equality observed |
| is_union_test.test | 10 | 0.001102s | 0.001106s | 0.001125s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001106s | 0.001086s | 0.001110s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001111s | 0.001087s | 0.001100s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001114s | 0.001079s | 0.001097s | byte equality observed |
| is_void_test.test | 10 | 0.001107s | 0.001099s | 0.001115s | byte equality observed |
| is_volatile_test.test | 10 | 0.001112s | 0.001106s | 0.001123s | byte equality observed |
| make_signed_test.test | 10 | 0.001111s | 0.001077s | 0.001118s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001122s | 0.001110s | 0.001099s | byte equality observed |
| make_void_test.test | 10 | 0.001123s | 0.001110s | 0.001097s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000512s | 0.000514s | 0.001119s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000521s | 0.000507s | 0.001117s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000519s | 0.000516s | 0.001120s | byte equality observed |
| negation_test.test | 10 | 0.001133s | 0.001130s | 0.001104s | byte equality observed |
| promote_basic_test.test | 10 | 0.000516s | 0.000516s | 0.001098s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000518s | 0.000512s | 0.001116s | byte equality observed |
| promote_enum_test.test | 10 | 0.000515s | 0.000509s | 0.001100s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000511s | 0.000518s | 0.001108s | byte equality observed |
| rank_test.test | 10 | 0.001106s | 0.001105s | 0.001112s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001113s | 0.001125s | 0.001133s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001145s | 0.001107s | 0.001110s | byte equality observed |
| remove_const_test.test | 10 | 0.001104s | 0.001091s | 0.001094s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001109s | 0.001105s | 0.001093s | byte equality observed |
| remove_cv_test.test | 10 | 0.001123s | 0.001131s | 0.001105s | byte equality observed |
| remove_extent_test.test | 10 | 0.001114s | 0.001097s | 0.001120s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001121s | 0.001089s | 0.001094s | byte equality observed |
| remove_reference_test.test | 10 | 0.001119s | 0.001111s | 0.001108s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001108s | 0.001114s | 0.001108s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001117s | 0.001104s | 0.001116s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001137s | 0.001110s | 0.001117s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001118s | 0.001110s | 0.001105s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001106s | 0.001127s | 0.001108s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001098s | 0.001097s | 0.001105s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001108s | 0.001104s | 0.001096s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001090s | 0.001110s | 0.001110s | byte equality observed |
| type_identity_test.test | 10 | 0.001111s | 0.001104s | 0.001096s | byte equality observed |
| type_traits_test.test | 10 | 0.000514s | 0.000507s | 0.001094s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001236s | 0.001236s | 0.001229s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
