# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.121563 | 0.319745 | 0.504725 | 0.001549 | 0.001625 | 0.001710 |
| type_traits_test.test | RUN | 0.168124 | 0.336229 | 0.491893 | 0.000615 | 0.000633 | 0.001647 |
| type_identity_test.test | RUN | 0.313019 | 1.163299 | 2.938743 | 0.001528 | 0.001724 | 0.001416 |
| tricky_rvalue_test.test | RUN | 0.115116 | 0.256157 | 0.387405 | 0.001586 | 0.001670 | 0.001418 |
| tricky_partial_spec_test.test | RUN | 0.132546 | 0.370215 | 0.645538 | 0.001524 | 0.001757 | 0.001657 |
| tricky_is_enum_test.test | RUN | 0.111219 | 0.240272 | 0.361139 | 0.001531 | 0.001674 | 0.001617 |
| tricky_incomplete_type_test.test | RUN | 0.178474 | 0.373617 | 0.602300 | 0.001623 | 0.001486 | 0.001513 |
| tricky_function_type_test.test | RUN | 0.142589 | 0.403500 | 0.685457 | 0.001545 | 0.001544 | 0.001341 |
| tricky_add_pointer_test.test | RUN | 0.208634 | 0.702925 | 1.692925 | 0.001504 | 0.001753 | 0.001614 |
| tricky_abstract_type_test.test | RUN | 0.117140 | 0.244889 | 0.375434 | 0.001645 | 0.001650 | 0.001816 |
| remove_volatile_test.test | RUN | 0.290934 | 1.005512 | 2.602773 | 0.001646 | 0.001751 | 0.001527 |
| remove_reference_test.test | RUN | 0.298969 | 1.031980 | 2.704621 | 0.001700 | 0.001340 | 0.001623 |
| remove_pointer_test.test | RUN | 0.314009 | 1.071534 | 2.883911 | 0.001790 | 0.001720 | 0.001557 |
| remove_extent_test.test | RUN | 0.302730 | 1.073467 | 2.729846 | 0.001635 | 0.001721 | 0.001624 |
| remove_cv_test.test | RUN | 0.293656 | 1.059311 | 2.752056 | 0.001661 | 0.001762 | 0.001660 |
| remove_cv_ref_test.test | RUN | 0.611596 | 2.541729 | 6.668483 | 0.001588 | 0.001318 | 0.001726 |
| remove_const_test.test | RUN | 0.285727 | 0.982241 | 2.556482 | 0.001793 | 0.001751 | 0.001608 |
| remove_bounds_test.test | RUN | 0.300681 | 1.070941 | 2.712928 | 0.001626 | 0.001655 | 0.001539 |
| remove_all_extents_test.test | RUN | 0.297274 | 1.040435 | 2.755958 | 0.001570 | 0.001615 | 0.001536 |
| rank_test.test | RUN | 0.113233 | 0.260557 | 0.338702 | 0.001572 | 0.001664 | 0.001536 |
| promote_mpl_test.test | RUN | 0.092400 | 0.234820 | 0.247924 | 0.000621 | 0.000592 | 0.001541 |
| promote_enum_test.test | RUN | 0.022177 | 0.060151 | 0.063189 | 0.000610 | 0.000748 | 0.001497 |
| promote_enum_msvc_bug_test.test | RUN | 0.019165 | 0.053328 | 0.053616 | 0.000595 | 0.000694 | 0.001538 |
| promote_basic_test.test | RUN | 0.025517 | 0.067143 | 0.063943 | 0.000681 | 0.000787 | 0.001521 |
| negation_test.test | RUN | 0.109623 | 0.238801 | 0.323702 | 0.001506 | 0.001540 | 0.001606 |
| mpl_interop_test3.test | RUN | 0.089833 | 0.208657 | 0.256091 | 0.000556 | 0.000614 | 0.001194 |
| mpl_interop_test2.test | RUN | 0.033497 | 0.066828 | 0.065871 | 0.000641 | 0.000675 | 0.001406 |
| mpl_interop_test1.test | RUN | 0.017107 | 0.047838 | 0.047856 | 0.000657 | 0.000730 | 0.001542 |
| make_void_test.test | RUN | 0.116154 | 0.260108 | 0.408258 | 0.001562 | 0.001595 | 0.001624 |
| make_unsigned_test.test | RUN | 0.134816 | 0.339287 | 0.565644 | 0.001503 | 0.001508 | 0.001792 |
| make_signed_test.test | RUN | 0.134149 | 0.337188 | 0.567299 | 0.001364 | 0.001417 | 0.001592 |
| is_volatile_test.test | RUN | 0.120006 | 0.287426 | 0.451554 | 0.001460 | 0.001619 | 0.001505 |
| is_void_test.test | RUN | 0.115925 | 0.267836 | 0.402567 | 0.001722 | 0.001526 | 0.001634 |
| is_virtual_base_of_test.test | RUN | 0.131582 | 0.342444 | 0.573449 | 0.001234 | 0.001445 | 0.001503 |
| is_unsigned_test.test | RUN | 0.118751 | 0.274889 | 0.427855 | 0.001509 | 0.001462 | 0.001586 |
| is_unscoped_enum_test.test | RUN | 0.114685 | 0.254657 | 0.358217 | 0.001502 | 0.001734 | 0.001712 |
| is_union_test.test | RUN | 0.126169 | 0.315695 | 0.508810 | 0.001502 | 0.001724 | 0.001637 |
| is_unbounded_array_test.test | RUN | 0.115906 | 0.268246 | 0.408210 | 0.001576 | 0.001733 | 0.001638 |
| is_trivially_copyable_test.test | RUN | 0.183784 | 0.546608 | 1.072659 | 0.001375 | 0.001389 | 0.001617 |
| is_swappable_test.test | RUN | 0.151884 | 0.421885 | 0.753852 | 0.001633 | 0.001574 | 0.001730 |
| is_stateless_test.test | RUN | 0.172887 | 0.487278 | 0.908690 | 0.001493 | 0.001573 | 0.001612 |
| is_signed_test.test | RUN | 0.118303 | 0.285044 | 0.445916 | 0.001533 | 0.001636 | 0.001628 |
| is_scoped_enum_test.test | RUN | 0.115311 | 0.249117 | 0.371294 | 0.001334 | 0.001656 | 0.001573 |
| is_scalar_test.test | RUN | 0.150143 | 0.445798 | 0.809756 | 0.001512 | 0.001566 | 0.001465 |
| is_same_test.test | RUN | 0.115657 | 0.269657 | 0.376477 | 0.001549 | 0.001496 | 0.001682 |
| is_rvalue_reference_test.test | RUN | 0.122480 | 0.301218 | 0.488827 | 0.001541 | 0.001598 | 0.001431 |
| is_reference_test.test | RUN | 0.121821 | 0.302688 | 0.474930 | 0.001504 | 0.001623 | 0.001694 |
| is_polymorphic_test.test | RUN | 0.118361 | 0.320055 | 0.542859 | 0.001512 | 0.001442 | 0.001604 |
| is_pointer_test.test | RUN | 0.123317 | 0.313151 | 0.461412 | 0.001679 | 0.001484 | 0.001723 |
| is_pod_test.test | RUN | 0.161452 | 0.498753 | 0.963154 | 0.001494 | 0.001616 | 0.001794 |
| is_object_test.test | RUN | 0.114633 | 0.267059 | 0.404580 | 0.001697 | 0.001672 | 0.001710 |
| is_nothrow_swappable_test.test | RUN | 0.164189 | 0.461746 | 0.852168 | 0.001608 | 0.001683 | 0.001608 |
| is_nothrow_move_constructible_test.test | RUN | 0.158026 | 0.477001 | 0.896537 | 0.001655 | 0.001376 | 0.001586 |
| is_nothrow_move_assignable_test.test | RUN | 0.161783 | 0.493842 | 0.894277 | 0.001353 | 0.001604 | 0.001690 |
| is_noncopyable_test.test | RUN | 0.114723 | 0.276950 | 0.403849 | 0.001507 | 0.001696 | 0.001481 |
| is_member_pointer_test.test | RUN | 0.117861 | 0.271531 | 0.399232 | 0.001506 | 0.001766 | 0.001614 |
| is_member_obj_test.test | RUN | 0.116034 | 0.276005 | 0.401424 | 0.001633 | 0.001526 | 0.001560 |
| is_member_func_test.test | RUN | 0.118481 | 0.279516 | 0.425237 | 0.001529 | 0.001660 | 0.001544 |
| is_lvalue_reference_test.test | RUN | 0.121647 | 0.298601 | 0.471652 | 0.001519 | 0.001646 | 0.001620 |
| is_list_constructible_test.test | RUN | 0.140062 | 0.351842 | 0.526623 | 0.001460 | 0.001682 | 0.001640 |
| is_integral_test.test | RUN | 0.144627 | 0.422402 | 0.745539 | 0.001642 | 0.001526 | 0.001358 |
| is_fundamental_test.test | RUN | 0.147504 | 0.416934 | 0.782554 | 0.001588 | 0.001574 | 0.001635 |
| is_function_test.test | RUN | 0.119579 | 0.281531 | 0.451805 | 0.001411 | 0.001554 | 0.001556 |
| is_floating_point_test.test | RUN | 0.123207 | 0.300607 | 0.498363 | 0.001491 | 0.001759 | 0.001685 |
| is_float_test.test | RUN | 0.123523 | 0.304968 | 0.494748 | 0.001670 | 0.001610 | 0.001407 |
| is_final_test.test | RUN | 0.123266 | 0.303811 | 0.473775 | 0.001436 | 0.001527 | 0.001392 |
| is_enum_test.test | RUN | 0.114253 | 0.256844 | 0.395422 | 0.001224 | 0.001662 | 0.001520 |
| is_empty_test.test | RUN | 0.122209 | 0.284049 | 0.437551 | 0.001509 | 0.001797 | 0.001576 |
| is_detected_test.test | RUN | 0.110979 | 0.246735 | 0.365798 | 0.001540 | 0.001490 | 0.001296 |
| is_detected_exact_test.test | RUN | 0.109571 | 0.250351 | 0.362331 | 0.001519 | 0.001774 | 0.001560 |
| is_destructible_test.test | RUN | 0.157155 | 0.459983 | 0.884181 | 0.001547 | 0.001728 | 0.001606 |
| is_default_constr_test.test | RUN | 0.153575 | 0.492162 | 0.894747 | 0.001497 | 0.001748 | 0.001571 |
| is_copy_constructible_test.test | RUN | 0.167817 | 0.509532 | 0.981788 | 0.001550 | 0.001584 | 0.001236 |
| is_copy_assignable_test.test | RUN | 0.168530 | 0.515833 | 0.975149 | 0.001540 | 0.001622 | 0.001620 |
| is_convertible_test.test | RUN | 0.158644 | 0.440169 | 0.789315 | 0.001505 | 0.001727 | 0.001401 |
| is_constructible_test.test | RUN | 0.133887 | 0.333797 | 0.567984 | 0.001273 | 0.001554 | 0.001380 |
| is_const_test.test | RUN | 0.119666 | 0.294937 | 0.455591 | 0.001351 | 0.001472 | 0.001572 |
| is_compound_test.test | RUN | 0.110267 | 0.243238 | 0.371086 | 0.001575 | 0.001605 | 0.001544 |
| is_complex_test.test | RUN | 0.147278 | 0.329914 | 0.526730 | 0.001496 | 0.001706 | 0.001385 |
| is_complete_test.test | RUN | 0.130656 | 0.348489 | 0.592096 | 0.001592 | 0.001492 | 0.001552 |
| is_class_test.test | RUN | 0.119443 | 0.290813 | 0.492478 | 0.001586 | 0.001848 | 0.001182 |
| is_bounded_array_test.test | RUN | 0.115546 | 0.273856 | 0.428173 | 0.001491 | 0.001579 | 0.001313 |
| is_base_of_test.test | RUN | 0.122099 | 0.301600 | 0.479013 | 0.001559 | 0.001772 | 0.001542 |
| is_base_and_derived_test.test | RUN | 0.116726 | 0.293938 | 0.462724 | 0.001445 | 0.001611 | 0.001628 |
| is_assignable_test.test | RUN | 0.144591 | 0.413639 | 0.724877 | 0.001400 | 0.001724 | 0.001698 |
| is_array_test.test | RUN | 0.118459 | 0.280184 | 0.460324 | 0.001505 | 0.001605 | 0.001499 |
| is_arithmetic_test.test | RUN | 0.143431 | 0.412405 | 0.772172 | 0.001631 | 0.001679 | 0.001714 |
| is_abstract_test.test | RUN | 0.262672 | 1.127252 | 2.566185 | 0.001556 | 0.001721 | 0.001684 |
| integral_constant_test.test | RUN | 0.018146 | 0.049933 | 0.047837 | 0.000625 | 0.000801 | 0.001500 |
| has_virtual_destructor_test.test | RUN | 0.126060 | 0.323649 | 0.533338 | 0.001630 | 0.001852 | 0.001641 |
| has_unary_plus_test.test | RUN | 0.241704 | 1.309620 | 1.953462 | 0.001712 | 0.001502 | 0.001590 |
| has_unary_minus_test.test | RUN | 0.238100 | 1.255769 | 1.930582 | 0.001520 | 0.001568 | 0.001647 |
| has_trivial_move_constructor_test.test | RUN | 0.160350 | 0.462758 | 0.944448 | 0.001506 | 0.001484 | 0.001552 |
| has_trivial_move_assign_test.test | RUN | 0.159513 | 0.499574 | 0.829148 | 0.001738 | 0.001592 | 0.001710 |
| has_trivial_destructor_test.test | RUN | 0.157882 | 0.496125 | 0.926929 | 0.001581 | 0.001501 | 0.001622 |
| has_trivial_copy_test.test | RUN | 0.161305 | 0.523042 | 0.946530 | 0.001778 | 0.001811 | 0.001716 |
| has_trivial_constr_test.test | RUN | 0.164623 | 0.531293 | 0.971674 | 0.001699 | 0.001761 | 0.001684 |
| has_trivial_assign_test.test | RUN | 0.164234 | 0.516409 | 0.984580 | 0.001708 | 0.001870 | 0.001776 |
| has_right_shift_test.test | RUN | 0.254407 | 0.956998 | 2.052258 | 0.001542 | 0.001814 | 0.001609 |
| has_right_shift_assign_test.test | RUN | 0.240185 | 0.898950 | 1.865840 | 0.001533 | 0.001698 | 0.001697 |
| has_prefix_classes3_test.test | RUN | 0.179495 | 0.505631 | 1.031557 | 0.001409 | 0.001782 | 0.001662 |
| has_prefix_classes2_test.test | RUN | 0.179824 | 0.534790 | 1.006625 | 0.001662 | 0.001850 | 0.001614 |
| has_prefix_classes1_test.test | RUN | 0.179404 | 0.532889 | 0.971152 | 0.001728 | 0.001845 | 0.001628 |
| has_prefix_classes0_test.test | RUN | 0.177924 | 0.546701 | 1.009083 | 0.001568 | 0.001793 | 0.001624 |
| has_pre_increment_test.test | RUN | 0.236224 | 1.240974 | 1.934592 | 0.001635 | 0.001768 | 0.001490 |
| has_pre_decrement_test.test | RUN | 0.240008 | 1.223956 | 1.936045 | 0.001710 | 0.001770 | 0.001560 |
| has_postfix_classes3_test.test | RUN | 0.179355 | 0.533051 | 1.016932 | 0.001617 | 0.001615 | 0.001701 |
| has_postfix_classes2_test.test | RUN | 0.176651 | 0.516803 | 0.991627 | 0.001493 | 0.001644 | 0.001624 |
| has_postfix_classes1_test.test | RUN | 0.181004 | 0.515612 | 1.004945 | 0.001619 | 0.001784 | 0.001506 |
| has_postfix_classes0_test.test | RUN | 0.176596 | 0.544940 | 1.005775 | 0.001626 | 0.001758 | 0.001552 |
| has_post_increment_test.test | RUN | 0.237071 | 1.244192 | 1.959961 | 0.001677 | 0.001804 | 0.001560 |
| has_post_decrement_test.test | RUN | 0.238144 | 1.259262 | 1.946400 | 0.001452 | 0.001696 | 0.001453 |
| has_plus_test.test | RUN | 0.249539 | 0.937110 | 1.944111 | 0.001681 | 0.001398 | 0.001608 |
| has_plus_assign_test.test | RUN | 0.241665 | 0.897925 | 1.954641 | 0.001539 | 0.001752 | 0.001609 |
| has_operator_new_test.test | RUN | 0.160263 | 0.464258 | 0.865551 | 0.001600 | 0.001648 | 0.001368 |
| has_nothrow_destructor_test.test | RUN | 0.162720 | 0.512450 | 0.960598 | 0.001474 | 0.001401 | 0.001651 |
| has_nothrow_copy_test.test | RUN | 0.159216 | 0.504713 | 0.939872 | 0.001640 | 0.001599 | 0.001473 |
| has_nothrow_constr_test.test | RUN | 0.154714 | 0.492612 | 0.923291 | 0.001597 | 0.001714 | 0.001376 |
| has_nothrow_assign_test.test | RUN | 0.154436 | 0.465388 | 0.924763 | 0.001462 | 0.001792 | 0.001470 |
| has_not_equal_to_test.test | RUN | 0.246321 | 1.183292 | 1.966162 | 0.001705 | 0.001623 | 0.001628 |
| has_negate_test.test | RUN | 0.232218 | 0.866718 | 1.905263 | 0.001684 | 0.001624 | 0.001345 |
| has_multiplies_test.test | RUN | 0.232430 | 0.939797 | 1.976075 | 0.001622 | 0.001656 | 0.001430 |
| has_multiplies_assign_test.test | RUN | 0.240039 | 0.900733 | 1.932049 | 0.001656 | 0.001716 | 0.001628 |
| has_modulus_test.test | RUN | 0.235848 | 0.884153 | 1.924040 | 0.001682 | 0.001672 | 0.001629 |
| has_modulus_assign_test.test | RUN | 0.237566 | 0.911019 | 1.971112 | 0.001626 | 0.001646 | 0.001522 |
| has_minus_test.test | RUN | 0.249185 | 0.918663 | 1.973056 | 0.001667 | 0.001810 | 0.001431 |
| has_minus_assign_test.test | RUN | 0.252893 | 0.912097 | 1.958009 | 0.001492 | 0.001776 | 0.001574 |
| has_logical_or_test.test | RUN | 0.236807 | 0.921300 | 1.935021 | 0.001576 | 0.001815 | 0.001688 |
| has_logical_not_test.test | RUN | 0.237606 | 0.919274 | 1.919204 | 0.001472 | 0.001742 | 0.001521 |
| has_logical_and_test.test | RUN | 0.246795 | 0.894900 | 1.970473 | 0.001636 | 0.001621 | 0.001563 |
| has_less_test.test | RUN | 0.233321 | 1.227656 | 1.925977 | 0.001760 | 0.001788 | 0.001744 |
| has_less_equal_test.test | RUN | 0.242286 | 1.223535 | 1.945188 | 0.001554 | 0.001486 | 0.001676 |
| has_left_shift_test.test | RUN | 0.269042 | 1.145544 | 2.416106 | 0.001690 | 0.001705 | 0.001656 |
| has_left_shift_assign_test.test | RUN | 0.239367 | 0.911148 | 1.963268 | 0.001469 | 0.001440 | 0.001563 |
| has_greater_test.test | RUN | 0.242133 | 1.253389 | 1.944657 | 0.001685 | 0.001706 | 0.001505 |
| has_greater_equal_test.test | RUN | 0.239660 | 1.220237 | 1.955119 | 0.001643 | 0.001467 | 0.001654 |
| has_equal_to_test.test | RUN | 0.244312 | 1.201654 | 1.974697 | 0.001706 | 0.001745 | 0.001389 |
| has_divides_test.test | RUN | 0.239728 | 0.887286 | 1.927378 | 0.001613 | 0.001697 | 0.001498 |
| has_divides_assign_test.test | RUN | 0.239235 | 0.875769 | 1.998650 | 0.001758 | 0.001784 | 0.001674 |
| has_dereference_test.test | RUN | 0.237255 | 0.876073 | 1.840027 | 0.001548 | 0.001639 | 0.001584 |
| has_complement_test.test | RUN | 0.240649 | 1.245372 | 1.970060 | 0.001691 | 0.001592 | 0.001584 |
| has_bit_xor_test.test | RUN | 0.233857 | 0.888907 | 1.984888 | 0.001538 | 0.001722 | 0.001386 |
| has_bit_xor_assign_test.test | RUN | 0.239748 | 0.883566 | 1.928911 | 0.001648 | 0.001682 | 0.001708 |
| has_bit_or_test.test | RUN | 0.234631 | 0.923236 | 1.927229 | 0.001324 | 0.001646 | 0.001593 |
| has_bit_or_assign_test.test | RUN | 0.244112 | 0.901417 | 1.972563 | 0.001554 | 0.001802 | 0.001554 |
| has_bit_and_test.test | RUN | 0.241900 | 0.928378 | 1.975571 | 0.001476 | 0.001792 | 0.001528 |
| has_bit_and_assign_test.test | RUN | 0.243710 | 0.920049 | 1.924165 | 0.001692 | 0.001748 | 0.001704 |
| has_binary_classes9_test.test | RUN | 0.262847 | 1.030475 | 2.131957 | 0.001675 | 0.001790 | 0.001613 |
| has_binary_classes8_test.test | RUN | 0.266141 | 1.062903 | 2.156528 | 0.001642 | 0.001737 | 0.001357 |
| has_binary_classes7_test.test | RUN | 0.263105 | 1.057064 | 2.161743 | 0.001570 | 0.001772 | 0.001490 |
| has_binary_classes6_test.test | RUN | 0.257434 | 1.062683 | 2.135311 | 0.001691 | 0.001772 | 0.001656 |
| has_binary_classes5_test.test | RUN | 0.267685 | 1.028709 | 2.134659 | 0.001796 | 0.001814 | 0.001599 |
| has_binary_classes4_test.test | RUN | 0.259139 | 1.030060 | 2.172877 | 0.001658 | 0.001766 | 0.001517 |
| has_binary_classes3_test.test | RUN | 0.263788 | 1.091351 | 2.166724 | 0.001516 | 0.001688 | 0.001712 |
| has_binary_classes2_test.test | RUN | 0.260029 | 1.084518 | 2.089664 | 0.001638 | 0.001812 | 0.001674 |
| has_binary_classes1_test.test | RUN | 0.264310 | 1.045149 | 2.129506 | 0.001444 | 0.001724 | 0.001647 |
| has_binary_classes0_test.test | RUN | 0.253341 | 1.072383 | 2.099140 | 0.001574 | 0.001628 | 0.001736 |
| function_traits_test.test | RUN | 0.123718 | 0.272832 | 0.473239 | 0.001612 | 0.001610 | 0.001680 |
| floating_point_promotion_test.test | RUN | 0.114173 | 0.277175 | 0.432482 | 0.001562 | 0.001688 | 0.001650 |
| extent_test.test | RUN | 0.118661 | 0.282938 | 0.420911 | 0.001549 | 0.001679 | 0.001555 |
| enable_if_test.test | RUN | 0.111554 | 0.228534 | 0.357625 | 0.001562 | 0.001452 | 0.001296 |
| disjunction_test.test | RUN | 0.114023 | 0.249626 | 0.390351 | 0.001568 | 0.001702 | 0.001608 |
| detected_test.test | RUN | 0.107640 | 0.240476 | 0.356838 | 0.001664 | 0.001755 | 0.001391 |
| detected_or_test.test | RUN | 0.112465 | 0.247633 | 0.381657 | 0.001591 | 0.001691 | 0.001361 |
| decay_test.test | RUN | 0.287764 | 0.982841 | 2.244402 | 0.001722 | 0.001612 | 0.001655 |
| cxx14_aliases_test.test | RUN | 0.186351 | 0.380614 | 0.578408 | 0.001429 | 0.001436 | 0.001796 |
| copy_reference_test.test | RUN | 0.106972 | 0.243360 | 0.383644 | 0.001626 | 0.001580 | 0.001852 |
| copy_cv_test.test | RUN | 0.116422 | 0.262534 | 0.435914 | 0.001599 | 0.001738 | 0.001776 |
| copy_cv_ref_test.test | RUN | 0.161544 | 0.449531 | 0.936729 | 0.001537 | 0.001452 | 0.001828 |
| conjunction_test.test | RUN | 0.111183 | 0.250405 | 0.372883 | 0.001709 | 0.001490 | 0.001434 |
| conditional_test.test | RUN | 0.109615 | 0.257261 | 0.353286 | 0.001402 | 0.001575 | 0.001293 |
| common_type_test.test | RUN | 0.145797 | 0.381851 | 0.712043 | 0.001516 | 0.001708 | 0.001676 |
| common_type_sfinae_test.test | RUN | 0.112413 | 0.243828 | 0.357987 | 0.001645 | 0.001696 | 0.001696 |
| common_type_sfinae2_test.test | RUN | 0.112290 | 0.255026 | 0.361578 | 0.001510 | 0.001451 | 0.001636 |
| common_type_6_test.test | RUN | 0.114614 | 0.260343 | 0.367848 | 0.001318 | 0.001502 | 0.001693 |
| common_type_5_test.test | RUN | 0.116800 | 0.250958 | 0.379569 | 0.001555 | 0.001654 | 0.001600 |
| common_type_4_test.test | RUN | 0.120855 | 0.284832 | 0.436340 | 0.001509 | 0.001650 | 0.001730 |
| common_type_3_test.test | RUN | 0.110375 | 0.244720 | 0.308255 | 0.001484 | 0.001436 | 0.001608 |
| common_type_2_test.test | RUN | 0.148514 | 0.378723 | 0.716079 | 0.001542 | 0.001788 | 0.001458 |
| alignment_of_test.test | RUN | 0.118927 | 0.299488 | 0.475040 | 0.001506 | 0.001640 | 0.001408 |
| alignment_of_a2_test.test | RUN | 0.121157 | 0.304135 | 0.460556 | 0.001693 | 0.001558 | 0.001506 |
| aligned_storage_test.test | RUN | 0.121354 | 0.297166 | 0.421524 | 0.001456 | 0.001710 | 0.001374 |
| aligned_storage_empy_test.test | RUN | 0.134855 | 0.332429 | 0.557542 | 0.001552 | 0.001752 | 0.001434 |
| aligned_storage_a2_test.test | RUN | 0.119378 | 0.291243 | 0.417239 | 0.001751 | 0.001948 | 0.001733 |
| add_volatile_test.test | RUN | 0.255219 | 0.872408 | 2.181838 | 0.001669 | 0.001666 | 0.001618 |
| add_rvalue_reference_test.test | RUN | 0.288651 | 0.980811 | 2.475899 | 0.001529 | 0.001489 | 0.001633 |
| add_reference_test.test | RUN | 0.281691 | 0.955364 | 2.437861 | 0.001708 | 0.001778 | 0.001707 |
| add_pointer_test.test | RUN | 0.187399 | 0.532316 | 1.261599 | 0.001590 | 0.001650 | 0.001608 |
| add_lvalue_reference_test.test | RUN | 0.280758 | 0.950681 | 2.448962 | 0.001483 | 0.001662 | 0.001656 |
| add_cv_test.test | RUN | 0.270620 | 0.936077 | 2.284945 | 0.001564 | 0.001448 | 0.001604 |
| add_const_test.test | RUN | 0.273406 | 0.885409 | 2.320837 | 0.001608 | 0.001452 | 0.001357 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.106095 | 0.237440 | 0.340636 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.108869 | 0.242352 | 0.349000 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.104644 | 0.218057 | 0.338678 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.103618 | 0.222627 | 0.305199 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.104709 | 0.228001 | 0.332395 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.104275 | 0.228436 | 0.324073 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.108274 | 0.230093 | 0.333476 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.103702 | 0.227888 | 0.323220 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.103720 | 0.222679 | 0.325222 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.105769 | 0.221743 | 0.321832 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.104739 | 0.231070 | 0.326173 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.104362 | 0.227105 | 0.323948 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.103625 | 0.228126 | 0.324864 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.104466 | 0.226537 | 0.327336 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.104042 | 0.228364 | 0.327598 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.103231 | 0.225569 | 0.312536 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.103432 | 0.227718 | 0.329823 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.105583 | 0.225469 | 0.334682 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.106279 | 0.229144 | 0.322767 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.103220 | 0.226496 | 0.323195 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.106618 | 0.224505 | 0.330009 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.105488 | 0.222197 | 0.321747 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.165028 | 0.492230 | 0.934436 | 0.001656 | 0.001786 | 0.001697 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.155805 | 0.487156 | 0.925299 | 0.001231 | 0.001446 | 0.001605 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.160810 | 0.487308 | 0.902565 | 0.001162 | 0.001077 | 0.001697 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.161673 | 0.483136 | 0.913509 | 0.001258 | 0.001312 | 0.001173 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.101566 | 0.364282 | 0.576605 | 0.001274 | 0.001219 | 0.001179 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.055×† | 1.043×, 1.066× | 1.055× |
| clang | 1.019×† | 1.005×, 1.033× | 0.948× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000953s | 0.001025s | 0.000965s | byte equality observed |
| add_cv_test.test | 10 | 0.000973s | 0.000996s | 0.000970s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000983s | 0.001043s | 0.000960s | byte equality observed |
| add_pointer_test.test | 10 | 0.000972s | 0.001028s | 0.000972s | byte equality observed |
| add_reference_test.test | 10 | 0.000958s | 0.001079s | 0.001022s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000964s | 0.001033s | 0.000998s | byte equality observed |
| add_volatile_test.test | 10 | 0.000973s | 0.001052s | 0.000978s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001045s | 0.001134s | 0.001086s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000973s | 0.001056s | 0.000978s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001057s | 0.001139s | 0.001073s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000966s | 0.001030s | 0.000970s | byte equality observed |
| alignment_of_test.test | 10 | 0.000958s | 0.001051s | 0.001010s | byte equality observed |
| common_type_2_test.test | 10 | 0.000970s | 0.001035s | 0.000973s | byte equality observed |
| common_type_3_test.test | 10 | 0.000970s | 0.001037s | 0.001004s | byte equality observed |
| common_type_4_test.test | 10 | 0.000961s | 0.001049s | 0.001005s | byte equality observed |
| common_type_5_test.test | 10 | 0.000964s | 0.001017s | 0.001001s | byte equality observed |
| common_type_6_test.test | 10 | 0.000991s | 0.001044s | 0.000961s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000959s | 0.001037s | 0.000966s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000952s | 0.001050s | 0.000994s | byte equality observed |
| common_type_test.test | 10 | 0.000973s | 0.001039s | 0.000978s | byte equality observed |
| conditional_test.test | 10 | 0.000979s | 0.001037s | 0.000986s | byte equality observed |
| conjunction_test.test | 10 | 0.000966s | 0.001050s | 0.000982s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000960s | 0.001057s | 0.000991s | byte equality observed |
| copy_cv_test.test | 10 | 0.000967s | 0.001034s | 0.000981s | byte equality observed |
| copy_reference_test.test | 10 | 0.000973s | 0.001039s | 0.000992s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000961s | 0.001057s | 0.001024s | byte equality observed |
| decay_test.test | 10 | 0.000980s | 0.001021s | 0.000956s | byte equality observed |
| detected_or_test.test | 10 | 0.000957s | 0.001045s | 0.000985s | byte equality observed |
| detected_test.test | 10 | 0.000968s | 0.001074s | 0.000944s | byte equality observed |
| disjunction_test.test | 10 | 0.000961s | 0.001032s | 0.000988s | byte equality observed |
| enable_if_test.test | 10 | 0.000987s | 0.001038s | 0.000974s | byte equality observed |
| extent_test.test | 10 | 0.000960s | 0.001051s | 0.000987s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000968s | 0.001027s | 0.000989s | byte equality observed |
| function_traits_test.test | 10 | 0.000957s | 0.001060s | 0.000947s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000978s | 0.001029s | 0.000985s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000981s | 0.001038s | 0.000968s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000945s | 0.001053s | 0.000991s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000962s | 0.001048s | 0.000970s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000968s | 0.001030s | 0.001018s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000972s | 0.001031s | 0.000999s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000956s | 0.001045s | 0.000963s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000955s | 0.001054s | 0.001013s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001003s | 0.001033s | 0.000962s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000954s | 0.001037s | 0.000972s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000968s | 0.001044s | 0.000977s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000980s | 0.001049s | 0.000975s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000950s | 0.001038s | 0.000992s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000975s | 0.001070s | 0.000960s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000957s | 0.001116s | 0.001033s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000959s | 0.001080s | 0.000992s | byte equality observed |
| has_complement_test.test | 10 | 0.000972s | 0.001114s | 0.001000s | byte equality observed |
| has_dereference_test.test | 10 | 0.000951s | 0.001089s | 0.001023s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000988s | 0.001085s | 0.001017s | byte equality observed |
| has_divides_test.test | 10 | 0.000955s | 0.001098s | 0.001048s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000975s | 0.001120s | 0.001023s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000959s | 0.001104s | 0.001071s | byte equality observed |
| has_greater_test.test | 10 | 0.000954s | 0.001100s | 0.001059s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000953s | 0.001080s | 0.001034s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000985s | 0.001095s | 0.001038s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000984s | 0.001106s | 0.001062s | byte equality observed |
| has_less_test.test | 10 | 0.000991s | 0.001113s | 0.001000s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000988s | 0.001078s | 0.001011s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000942s | 0.001096s | 0.001051s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000965s | 0.001087s | 0.001047s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000973s | 0.001093s | 0.001033s | byte equality observed |
| has_minus_test.test | 10 | 0.000963s | 0.001106s | 0.001054s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000980s | 0.001105s | 0.001030s | byte equality observed |
| has_modulus_test.test | 10 | 0.000961s | 0.001092s | 0.001047s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000974s | 0.001109s | 0.001052s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000975s | 0.001113s | 0.001041s | byte equality observed |
| has_negate_test.test | 10 | 0.000993s | 0.001081s | 0.001022s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000972s | 0.001100s | 0.001041s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000982s | 0.001107s | 0.001054s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000994s | 0.001094s | 0.001045s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001014s | 0.001096s | 0.001054s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001063s | 0.001074s | 0.001044s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001075s | 0.001088s | 0.001047s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001056s | 0.001097s | 0.001070s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001069s | 0.001086s | 0.001038s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001072s | 0.001095s | 0.001033s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001069s | 0.001114s | 0.001065s | byte equality observed |
| has_plus_test.test | 10 | 0.001084s | 0.001092s | 0.001053s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001086s | 0.001085s | 0.001047s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001086s | 0.001080s | 0.001033s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001087s | 0.001094s | 0.001042s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001052s | 0.001098s | 0.001042s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001090s | 0.001099s | 0.001040s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001097s | 0.001101s | 0.001063s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001099s | 0.001121s | 0.001046s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001070s | 0.001083s | 0.001046s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001084s | 0.001118s | 0.001007s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001081s | 0.001090s | 0.001042s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001079s | 0.001065s | 0.001037s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001076s | 0.001099s | 0.001043s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001077s | 0.001098s | 0.001042s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001075s | 0.001095s | 0.001017s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001157s | 0.001162s | 0.001101s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001144s | 0.001131s | 0.001096s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001117s | 0.001177s | 0.001139s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001068s | 0.001092s | 0.001049s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001088s | 0.001109s | 0.001032s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001074s | 0.001105s | 0.001059s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001082s | 0.001092s | 0.001045s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001095s | 0.001102s | 0.001043s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001101s | 0.001110s | 0.001083s | byte equality observed |
| integral_constant_test.test | 10 | 0.000503s | 0.000508s | 0.001059s | byte equality observed |
| is_abstract_test.test | 10 | 0.001087s | 0.001105s | 0.001070s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001078s | 0.001094s | 0.001090s | byte equality observed |
| is_array_test.test | 10 | 0.001076s | 0.001102s | 0.001108s | byte equality observed |
| is_assignable_test.test | 10 | 0.001102s | 0.001087s | 0.001105s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001085s | 0.001097s | 0.001088s | byte equality observed |
| is_base_of_test.test | 10 | 0.001092s | 0.001081s | 0.001101s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001071s | 0.001096s | 0.001082s | byte equality observed |
| is_class_test.test | 10 | 0.001066s | 0.001102s | 0.001098s | byte equality observed |
| is_complete_test.test | 10 | 0.001097s | 0.001104s | 0.001101s | byte equality observed |
| is_complex_test.test | 10 | 0.001080s | 0.001069s | 0.001101s | byte equality observed |
| is_compound_test.test | 10 | 0.001080s | 0.001110s | 0.001083s | byte equality observed |
| is_const_test.test | 10 | 0.001079s | 0.001082s | 0.001099s | byte equality observed |
| is_constructible_test.test | 10 | 0.001081s | 0.001089s | 0.001106s | byte equality observed |
| is_convertible_test.test | 10 | 0.001080s | 0.001101s | 0.001072s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001074s | 0.001084s | 0.001108s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001094s | 0.001073s | 0.001091s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001089s | 0.001102s | 0.001122s | byte equality observed |
| is_destructible_test.test | 10 | 0.001083s | 0.001079s | 0.001108s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001089s | 0.001070s | 0.001097s | byte equality observed |
| is_detected_test.test | 10 | 0.001100s | 0.001089s | 0.001106s | byte equality observed |
| is_empty_test.test | 10 | 0.001097s | 0.001098s | 0.001115s | byte equality observed |
| is_enum_test.test | 10 | 0.001089s | 0.001080s | 0.001123s | byte equality observed |
| is_final_test.test | 10 | 0.001103s | 0.001091s | 0.001078s | byte equality observed |
| is_float_test.test | 10 | 0.001088s | 0.001095s | 0.001101s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001081s | 0.001095s | 0.001110s | byte equality observed |
| is_function_test.test | 10 | 0.001089s | 0.001121s | 0.001107s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001083s | 0.001086s | 0.001099s | byte equality observed |
| is_integral_test.test | 10 | 0.001092s | 0.001099s | 0.001114s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001088s | 0.001099s | 0.001096s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001101s | 0.001075s | 0.001138s | byte equality observed |
| is_member_func_test.test | 10 | 0.001084s | 0.001105s | 0.001122s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001095s | 0.001081s | 0.001094s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001088s | 0.001080s | 0.001109s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001107s | 0.001107s | 0.001105s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001107s | 0.001085s | 0.001107s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001105s | 0.001103s | 0.001091s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001099s | 0.001076s | 0.001104s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001088s | 0.001099s | 0.001118s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001107s | 0.001095s | 0.001111s | byte equality observed |
| is_object_test.test | 10 | 0.001071s | 0.001090s | 0.001112s | byte equality observed |
| is_pod_test.test | 10 | 0.001087s | 0.001090s | 0.001112s | byte equality observed |
| is_pointer_test.test | 10 | 0.001090s | 0.001066s | 0.001111s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001111s | 0.001093s | 0.001108s | byte equality observed |
| is_reference_test.test | 10 | 0.001080s | 0.001085s | 0.001101s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001073s | 0.001074s | 0.001132s | byte equality observed |
| is_same_test.test | 10 | 0.001093s | 0.001099s | 0.001107s | byte equality observed |
| is_scalar_test.test | 10 | 0.001098s | 0.001091s | 0.001117s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001089s | 0.001109s | 0.001110s | byte equality observed |
| is_signed_test.test | 10 | 0.001083s | 0.001082s | 0.001102s | byte equality observed |
| is_stateless_test.test | 10 | 0.001086s | 0.001075s | 0.001111s | byte equality observed |
| is_swappable_test.test | 10 | 0.001107s | 0.001092s | 0.001108s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001134s | 0.001141s | 0.001151s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001104s | 0.001107s | 0.001132s | byte equality observed |
| is_union_test.test | 10 | 0.001107s | 0.001085s | 0.001112s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001097s | 0.001078s | 0.001131s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001086s | 0.001088s | 0.001114s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001115s | 0.001105s | 0.001126s | byte equality observed |
| is_void_test.test | 10 | 0.001105s | 0.001070s | 0.001107s | byte equality observed |
| is_volatile_test.test | 10 | 0.001096s | 0.001076s | 0.001114s | byte equality observed |
| make_signed_test.test | 10 | 0.001110s | 0.001099s | 0.001097s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001097s | 0.001145s | 0.001126s | byte equality observed |
| make_void_test.test | 10 | 0.001111s | 0.001115s | 0.001109s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000520s | 0.000519s | 0.001120s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000513s | 0.000512s | 0.001125s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000525s | 0.000521s | 0.001108s | byte equality observed |
| negation_test.test | 10 | 0.001131s | 0.001128s | 0.001099s | byte equality observed |
| promote_basic_test.test | 10 | 0.000523s | 0.000512s | 0.001104s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000521s | 0.000526s | 0.001113s | byte equality observed |
| promote_enum_test.test | 10 | 0.000514s | 0.000513s | 0.001111s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000513s | 0.000510s | 0.001131s | byte equality observed |
| rank_test.test | 10 | 0.001116s | 0.001103s | 0.001120s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001119s | 0.001079s | 0.001099s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001105s | 0.001079s | 0.001117s | byte equality observed |
| remove_const_test.test | 10 | 0.001123s | 0.001115s | 0.001115s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001097s | 0.001110s | 0.001114s | byte equality observed |
| remove_cv_test.test | 10 | 0.001111s | 0.001100s | 0.001112s | byte equality observed |
| remove_extent_test.test | 10 | 0.001107s | 0.001105s | 0.001108s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001096s | 0.001096s | 0.001122s | byte equality observed |
| remove_reference_test.test | 10 | 0.001118s | 0.001077s | 0.001113s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001115s | 0.001108s | 0.001116s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001078s | 0.001118s | 0.001106s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001115s | 0.001127s | 0.001114s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001101s | 0.001105s | 0.001111s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001085s | 0.001115s | 0.001100s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001107s | 0.001104s | 0.001112s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001110s | 0.001104s | 0.001118s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001107s | 0.001090s | 0.001124s | byte equality observed |
| type_identity_test.test | 10 | 0.001130s | 0.001116s | 0.001099s | byte equality observed |
| type_traits_test.test | 10 | 0.000513s | 0.000522s | 0.001113s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001239s | 0.001234s | 0.001238s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
