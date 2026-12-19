# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.120819 | 0.325306 | 0.508075 | 0.001360 | 0.001614 | 0.001468 |
| type_traits_test.test | RUN | 0.170170 | 0.336986 | 0.501147 | 0.000599 | 0.000628 | 0.001443 |
| type_identity_test.test | RUN | 0.325376 | 1.167726 | 2.880784 | 0.001546 | 0.001856 | 0.001601 |
| tricky_rvalue_test.test | RUN | 0.112665 | 0.259052 | 0.393651 | 0.001492 | 0.001822 | 0.001512 |
| tricky_partial_spec_test.test | RUN | 0.136410 | 0.372157 | 0.664373 | 0.001507 | 0.001644 | 0.001672 |
| tricky_is_enum_test.test | RUN | 0.108813 | 0.245584 | 0.355751 | 0.001479 | 0.001339 | 0.001748 |
| tricky_incomplete_type_test.test | RUN | 0.175717 | 0.386833 | 0.579244 | 0.001652 | 0.001680 | 0.001230 |
| tricky_function_type_test.test | RUN | 0.143637 | 0.399702 | 0.691443 | 0.001631 | 0.001596 | 0.001659 |
| tricky_add_pointer_test.test | RUN | 0.212795 | 0.718280 | 1.638194 | 0.001492 | 0.001804 | 0.001592 |
| tricky_abstract_type_test.test | RUN | 0.116773 | 0.246717 | 0.376358 | 0.001733 | 0.001523 | 0.001617 |
| remove_volatile_test.test | RUN | 0.284103 | 1.015204 | 2.580795 | 0.001854 | 0.001838 | 0.001708 |
| remove_reference_test.test | RUN | 0.302184 | 1.033493 | 2.708851 | 0.001658 | 0.001680 | 0.001688 |
| remove_pointer_test.test | RUN | 0.313916 | 1.079765 | 2.849043 | 0.001544 | 0.001699 | 0.001622 |
| remove_extent_test.test | RUN | 0.303098 | 1.079134 | 2.740247 | 0.001418 | 0.001898 | 0.001675 |
| remove_cv_test.test | RUN | 0.302984 | 1.087661 | 2.754838 | 0.001755 | 0.001885 | 0.001614 |
| remove_cv_ref_test.test | RUN | 0.636005 | 2.509267 | 6.809148 | 0.001586 | 0.001506 | 0.001307 |
| remove_const_test.test | RUN | 0.288787 | 0.989339 | 2.575992 | 0.001703 | 0.001838 | 0.001630 |
| remove_bounds_test.test | RUN | 0.297405 | 1.080828 | 2.746735 | 0.001494 | 0.001407 | 0.001682 |
| remove_all_extents_test.test | RUN | 0.306082 | 1.041330 | 2.768793 | 0.001563 | 0.001646 | 0.001672 |
| rank_test.test | RUN | 0.112490 | 0.258766 | 0.362395 | 0.001500 | 0.001703 | 0.001583 |
| promote_mpl_test.test | RUN | 0.093722 | 0.227048 | 0.249716 | 0.000684 | 0.000730 | 0.001339 |
| promote_enum_test.test | RUN | 0.022905 | 0.056092 | 0.065947 | 0.000629 | 0.000818 | 0.001466 |
| promote_enum_msvc_bug_test.test | RUN | 0.019268 | 0.048856 | 0.051511 | 0.000604 | 0.000656 | 0.001355 |
| promote_basic_test.test | RUN | 0.024229 | 0.063923 | 0.064221 | 0.000635 | 0.000795 | 0.001299 |
| negation_test.test | RUN | 0.107072 | 0.233739 | 0.321165 | 0.001450 | 0.001552 | 0.001392 |
| mpl_interop_test3.test | RUN | 0.086537 | 0.218667 | 0.258269 | 0.000623 | 0.000578 | 0.001498 |
| mpl_interop_test2.test | RUN | 0.032761 | 0.063451 | 0.065462 | 0.000569 | 0.000717 | 0.001486 |
| mpl_interop_test1.test | RUN | 0.017360 | 0.046578 | 0.045515 | 0.000588 | 0.000837 | 0.001020 |
| make_void_test.test | RUN | 0.112786 | 0.261624 | 0.401752 | 0.001706 | 0.001786 | 0.001605 |
| make_unsigned_test.test | RUN | 0.134694 | 0.341147 | 0.562315 | 0.001522 | 0.001572 | 0.001522 |
| make_signed_test.test | RUN | 0.133645 | 0.341114 | 0.562531 | 0.001528 | 0.001479 | 0.001507 |
| is_volatile_test.test | RUN | 0.117682 | 0.296741 | 0.468885 | 0.001354 | 0.001675 | 0.001672 |
| is_void_test.test | RUN | 0.114540 | 0.270649 | 0.407313 | 0.001728 | 0.001770 | 0.001550 |
| is_virtual_base_of_test.test | RUN | 0.132012 | 0.347085 | 0.565785 | 0.001256 | 0.001515 | 0.001822 |
| is_unsigned_test.test | RUN | 0.115764 | 0.278262 | 0.408535 | 0.001242 | 0.001535 | 0.001622 |
| is_unscoped_enum_test.test | RUN | 0.111781 | 0.258262 | 0.382279 | 0.001652 | 0.001508 | 0.001475 |
| is_union_test.test | RUN | 0.123772 | 0.320371 | 0.517175 | 0.001585 | 0.001859 | 0.001358 |
| is_unbounded_array_test.test | RUN | 0.113837 | 0.272066 | 0.385958 | 0.001593 | 0.001734 | 0.001636 |
| is_trivially_copyable_test.test | RUN | 0.182243 | 0.559198 | 1.102534 | 0.001525 | 0.001690 | 0.001639 |
| is_swappable_test.test | RUN | 0.147058 | 0.436496 | 0.752979 | 0.001532 | 0.001814 | 0.001509 |
| is_stateless_test.test | RUN | 0.173924 | 0.487866 | 0.940614 | 0.001273 | 0.001701 | 0.001196 |
| is_signed_test.test | RUN | 0.116593 | 0.271233 | 0.444603 | 0.001608 | 0.001806 | 0.001439 |
| is_scoped_enum_test.test | RUN | 0.118512 | 0.256702 | 0.370124 | 0.001478 | 0.001750 | 0.001683 |
| is_scalar_test.test | RUN | 0.150276 | 0.451691 | 0.810338 | 0.001594 | 0.001489 | 0.001388 |
| is_same_test.test | RUN | 0.113202 | 0.265908 | 0.406726 | 0.001638 | 0.001623 | 0.001726 |
| is_rvalue_reference_test.test | RUN | 0.116209 | 0.294847 | 0.468064 | 0.001300 | 0.001542 | 0.001300 |
| is_reference_test.test | RUN | 0.121399 | 0.300314 | 0.467048 | 0.001490 | 0.001728 | 0.001652 |
| is_polymorphic_test.test | RUN | 0.123280 | 0.318924 | 0.504106 | 0.001656 | 0.001692 | 0.001675 |
| is_pointer_test.test | RUN | 0.120537 | 0.316252 | 0.518164 | 0.001635 | 0.001616 | 0.001612 |
| is_pod_test.test | RUN | 0.158165 | 0.505703 | 0.922496 | 0.001296 | 0.001858 | 0.001704 |
| is_object_test.test | RUN | 0.113975 | 0.254437 | 0.367280 | 0.001463 | 0.001820 | 0.001566 |
| is_nothrow_swappable_test.test | RUN | 0.158214 | 0.460703 | 0.880031 | 0.001676 | 0.001604 | 0.001742 |
| is_nothrow_move_constructible_test.test | RUN | 0.158605 | 0.479489 | 0.881912 | 0.001470 | 0.001491 | 0.001419 |
| is_nothrow_move_assignable_test.test | RUN | 0.158147 | 0.504791 | 0.904961 | 0.001451 | 0.001766 | 0.001835 |
| is_noncopyable_test.test | RUN | 0.114511 | 0.271675 | 0.410622 | 0.001288 | 0.001791 | 0.001384 |
| is_member_pointer_test.test | RUN | 0.116277 | 0.262248 | 0.420625 | 0.001646 | 0.001821 | 0.001745 |
| is_member_obj_test.test | RUN | 0.115278 | 0.273757 | 0.427292 | 0.001697 | 0.001612 | 0.001424 |
| is_member_func_test.test | RUN | 0.114635 | 0.288736 | 0.446398 | 0.001345 | 0.001823 | 0.001577 |
| is_lvalue_reference_test.test | RUN | 0.122461 | 0.303400 | 0.481645 | 0.001433 | 0.001802 | 0.001721 |
| is_list_constructible_test.test | RUN | 0.138034 | 0.349388 | 0.524961 | 0.001640 | 0.001787 | 0.001332 |
| is_integral_test.test | RUN | 0.142031 | 0.441138 | 0.780301 | 0.001516 | 0.001577 | 0.001744 |
| is_fundamental_test.test | RUN | 0.142929 | 0.443965 | 0.799067 | 0.001582 | 0.001585 | 0.001751 |
| is_function_test.test | RUN | 0.120575 | 0.278364 | 0.422489 | 0.001376 | 0.001761 | 0.001687 |
| is_floating_point_test.test | RUN | 0.120178 | 0.309024 | 0.475080 | 0.001698 | 0.001846 | 0.001732 |
| is_float_test.test | RUN | 0.119485 | 0.318023 | 0.486225 | 0.001640 | 0.001842 | 0.001352 |
| is_final_test.test | RUN | 0.121332 | 0.315779 | 0.478527 | 0.001258 | 0.001730 | 0.001493 |
| is_enum_test.test | RUN | 0.111142 | 0.258666 | 0.391951 | 0.001319 | 0.001595 | 0.001366 |
| is_empty_test.test | RUN | 0.118262 | 0.288699 | 0.439447 | 0.001663 | 0.001634 | 0.001556 |
| is_detected_test.test | RUN | 0.109193 | 0.244482 | 0.338900 | 0.001451 | 0.001815 | 0.001432 |
| is_detected_exact_test.test | RUN | 0.107363 | 0.240126 | 0.367254 | 0.001704 | 0.001742 | 0.001623 |
| is_destructible_test.test | RUN | 0.156217 | 0.483520 | 0.915642 | 0.001550 | 0.001832 | 0.001592 |
| is_default_constr_test.test | RUN | 0.159341 | 0.514446 | 0.921307 | 0.001720 | 0.001706 | 0.001696 |
| is_copy_constructible_test.test | RUN | 0.164739 | 0.531562 | 0.933566 | 0.001320 | 0.001694 | 0.001442 |
| is_copy_assignable_test.test | RUN | 0.166481 | 0.497860 | 0.950609 | 0.001614 | 0.001597 | 0.001628 |
| is_convertible_test.test | RUN | 0.157388 | 0.452051 | 0.741541 | 0.001482 | 0.001769 | 0.001622 |
| is_constructible_test.test | RUN | 0.132233 | 0.337422 | 0.553805 | 0.001630 | 0.001796 | 0.001462 |
| is_const_test.test | RUN | 0.117422 | 0.295790 | 0.467326 | 0.001550 | 0.001574 | 0.001565 |
| is_compound_test.test | RUN | 0.108811 | 0.247885 | 0.340410 | 0.001771 | 0.001752 | 0.001242 |
| is_complex_test.test | RUN | 0.147197 | 0.332012 | 0.492062 | 0.001597 | 0.001859 | 0.001730 |
| is_complete_test.test | RUN | 0.129476 | 0.347667 | 0.553186 | 0.001570 | 0.001249 | 0.001288 |
| is_class_test.test | RUN | 0.118947 | 0.293415 | 0.494754 | 0.001547 | 0.001389 | 0.001457 |
| is_bounded_array_test.test | RUN | 0.112966 | 0.278951 | 0.426468 | 0.001102 | 0.001675 | 0.001460 |
| is_base_of_test.test | RUN | 0.121814 | 0.293580 | 0.463128 | 0.001596 | 0.001865 | 0.001392 |
| is_base_and_derived_test.test | RUN | 0.109830 | 0.288368 | 0.468556 | 0.001393 | 0.001465 | 0.001565 |
| is_assignable_test.test | RUN | 0.147139 | 0.413555 | 0.733730 | 0.001476 | 0.001674 | 0.001670 |
| is_array_test.test | RUN | 0.116816 | 0.286903 | 0.431223 | 0.001536 | 0.001603 | 0.001388 |
| is_arithmetic_test.test | RUN | 0.147742 | 0.426667 | 0.738932 | 0.001645 | 0.001810 | 0.001691 |
| is_abstract_test.test | RUN | 0.259521 | 1.171186 | 2.437896 | 0.001689 | 0.001755 | 0.001632 |
| integral_constant_test.test | RUN | 0.017732 | 0.046955 | 0.052712 | 0.000799 | 0.000750 | 0.001441 |
| has_virtual_destructor_test.test | RUN | 0.124165 | 0.335897 | 0.574297 | 0.001703 | 0.001766 | 0.001747 |
| has_unary_plus_test.test | RUN | 0.236747 | 1.232118 | 1.995947 | 0.001655 | 0.001774 | 0.001722 |
| has_unary_minus_test.test | RUN | 0.239051 | 1.286231 | 1.918587 | 0.001320 | 0.001672 | 0.001595 |
| has_trivial_move_constructor_test.test | RUN | 0.166848 | 0.504171 | 0.945600 | 0.001587 | 0.001394 | 0.001664 |
| has_trivial_move_assign_test.test | RUN | 0.156855 | 0.471891 | 0.906805 | 0.001525 | 0.001676 | 0.001551 |
| has_trivial_destructor_test.test | RUN | 0.165001 | 0.503854 | 0.909968 | 0.001784 | 0.001472 | 0.001535 |
| has_trivial_copy_test.test | RUN | 0.168533 | 0.527657 | 0.947059 | 0.001828 | 0.001868 | 0.001649 |
| has_trivial_constr_test.test | RUN | 0.169709 | 0.516775 | 0.955817 | 0.001590 | 0.001958 | 0.001832 |
| has_trivial_assign_test.test | RUN | 0.167263 | 0.560564 | 0.950992 | 0.001847 | 0.001818 | 0.001764 |
| has_right_shift_test.test | RUN | 0.255634 | 0.963529 | 2.089674 | 0.001776 | 0.001797 | 0.001514 |
| has_right_shift_assign_test.test | RUN | 0.242404 | 0.927393 | 1.902406 | 0.001549 | 0.001596 | 0.001736 |
| has_prefix_classes3_test.test | RUN | 0.177934 | 0.542825 | 1.029363 | 0.001592 | 0.001752 | 0.001514 |
| has_prefix_classes2_test.test | RUN | 0.178484 | 0.514598 | 1.016908 | 0.001390 | 0.001534 | 0.001628 |
| has_prefix_classes1_test.test | RUN | 0.175397 | 0.562983 | 0.965387 | 0.001584 | 0.002066 | 0.001624 |
| has_prefix_classes0_test.test | RUN | 0.174524 | 0.592764 | 1.003102 | 0.001406 | 0.001743 | 0.001804 |
| has_pre_increment_test.test | RUN | 0.236679 | 1.298506 | 1.931052 | 0.001602 | 0.001625 | 0.001588 |
| has_pre_decrement_test.test | RUN | 0.235322 | 1.299884 | 1.951129 | 0.001467 | 0.001513 | 0.001559 |
| has_postfix_classes3_test.test | RUN | 0.176115 | 0.541873 | 1.026548 | 0.001492 | 0.001606 | 0.001555 |
| has_postfix_classes2_test.test | RUN | 0.173702 | 0.519096 | 0.998348 | 0.001300 | 0.001687 | 0.001539 |
| has_postfix_classes1_test.test | RUN | 0.177040 | 0.558940 | 1.023609 | 0.001718 | 0.001596 | 0.001452 |
| has_postfix_classes0_test.test | RUN | 0.175547 | 0.540382 | 1.001819 | 0.001416 | 0.001729 | 0.001416 |
| has_post_increment_test.test | RUN | 0.232508 | 1.310953 | 2.005887 | 0.001316 | 0.001727 | 0.001649 |
| has_post_decrement_test.test | RUN | 0.233188 | 1.305794 | 1.985893 | 0.001300 | 0.001626 | 0.001591 |
| has_plus_test.test | RUN | 0.239065 | 0.961311 | 1.894652 | 0.001652 | 0.001566 | 0.001681 |
| has_plus_assign_test.test | RUN | 0.243620 | 0.936607 | 2.000736 | 0.001320 | 0.001739 | 0.001129 |
| has_operator_new_test.test | RUN | 0.160701 | 0.479830 | 0.882126 | 0.001551 | 0.001796 | 0.001600 |
| has_nothrow_destructor_test.test | RUN | 0.161578 | 0.526292 | 0.923116 | 0.001271 | 0.001624 | 0.001739 |
| has_nothrow_copy_test.test | RUN | 0.166439 | 0.526592 | 0.913134 | 0.001702 | 0.001600 | 0.001712 |
| has_nothrow_constr_test.test | RUN | 0.157512 | 0.501432 | 0.931184 | 0.001352 | 0.001697 | 0.001326 |
| has_nothrow_assign_test.test | RUN | 0.154711 | 0.483412 | 0.932227 | 0.001629 | 0.001802 | 0.001310 |
| has_not_equal_to_test.test | RUN | 0.241491 | 1.292331 | 1.988910 | 0.001482 | 0.001520 | 0.001739 |
| has_negate_test.test | RUN | 0.225373 | 0.913512 | 1.914164 | 0.001604 | 0.001520 | 0.001776 |
| has_multiplies_test.test | RUN | 0.233779 | 0.927174 | 1.926700 | 0.001539 | 0.001682 | 0.001805 |
| has_multiplies_assign_test.test | RUN | 0.242668 | 0.907173 | 1.979445 | 0.001518 | 0.001826 | 0.001596 |
| has_modulus_test.test | RUN | 0.236327 | 0.928183 | 1.888035 | 0.001603 | 0.001721 | 0.001681 |
| has_modulus_assign_test.test | RUN | 0.243716 | 0.914622 | 1.980218 | 0.001702 | 0.001552 | 0.001586 |
| has_minus_test.test | RUN | 0.237555 | 0.921445 | 1.928600 | 0.001717 | 0.001510 | 0.001577 |
| has_minus_assign_test.test | RUN | 0.250468 | 0.924419 | 2.017068 | 0.001609 | 0.001874 | 0.001676 |
| has_logical_or_test.test | RUN | 0.244108 | 0.951096 | 1.945235 | 0.001614 | 0.001497 | 0.001655 |
| has_logical_not_test.test | RUN | 0.233864 | 0.903466 | 1.904061 | 0.001372 | 0.001500 | 0.001582 |
| has_logical_and_test.test | RUN | 0.237336 | 0.917951 | 1.956445 | 0.001688 | 0.001659 | 0.001605 |
| has_less_test.test | RUN | 0.240730 | 1.246865 | 1.948059 | 0.001660 | 0.001845 | 0.001663 |
| has_less_equal_test.test | RUN | 0.241835 | 1.247882 | 1.948898 | 0.001468 | 0.001620 | 0.001609 |
| has_left_shift_test.test | RUN | 0.265218 | 1.164945 | 2.420537 | 0.001516 | 0.001716 | 0.001430 |
| has_left_shift_assign_test.test | RUN | 0.234446 | 0.905534 | 1.986761 | 0.001599 | 0.001807 | 0.001386 |
| has_greater_test.test | RUN | 0.238034 | 1.249539 | 1.939003 | 0.001633 | 0.001817 | 0.001539 |
| has_greater_equal_test.test | RUN | 0.242484 | 1.301952 | 1.941217 | 0.001567 | 0.001742 | 0.001611 |
| has_equal_to_test.test | RUN | 0.241965 | 1.236358 | 1.983176 | 0.001680 | 0.001830 | 0.001606 |
| has_divides_test.test | RUN | 0.232863 | 0.924231 | 1.952080 | 0.001422 | 0.001684 | 0.001636 |
| has_divides_assign_test.test | RUN | 0.237651 | 0.921888 | 1.967418 | 0.001661 | 0.001815 | 0.001373 |
| has_dereference_test.test | RUN | 0.235941 | 0.943452 | 1.857627 | 0.001601 | 0.001791 | 0.001358 |
| has_complement_test.test | RUN | 0.238696 | 1.270373 | 1.982538 | 0.001492 | 0.001679 | 0.001506 |
| has_bit_xor_test.test | RUN | 0.227144 | 0.911459 | 1.983341 | 0.001599 | 0.001790 | 0.001291 |
| has_bit_xor_assign_test.test | RUN | 0.236257 | 0.909588 | 1.930327 | 0.001258 | 0.001837 | 0.001643 |
| has_bit_or_test.test | RUN | 0.242234 | 0.931053 | 1.938094 | 0.001604 | 0.001708 | 0.001669 |
| has_bit_or_assign_test.test | RUN | 0.232811 | 0.914199 | 1.984604 | 0.001644 | 0.001799 | 0.001542 |
| has_bit_and_test.test | RUN | 0.232834 | 0.953194 | 1.918724 | 0.001473 | 0.001798 | 0.001626 |
| has_bit_and_assign_test.test | RUN | 0.236251 | 0.931215 | 1.974843 | 0.001610 | 0.001864 | 0.001246 |
| has_binary_classes9_test.test | RUN | 0.264105 | 1.057670 | 2.138302 | 0.001590 | 0.001852 | 0.001774 |
| has_binary_classes8_test.test | RUN | 0.253800 | 1.100512 | 2.171547 | 0.001536 | 0.001672 | 0.001498 |
| has_binary_classes7_test.test | RUN | 0.262512 | 1.072823 | 2.128867 | 0.001566 | 0.001805 | 0.001430 |
| has_binary_classes6_test.test | RUN | 0.256725 | 1.055500 | 2.189735 | 0.001656 | 0.001764 | 0.001441 |
| has_binary_classes5_test.test | RUN | 0.259789 | 1.052548 | 2.135748 | 0.001651 | 0.001922 | 0.001551 |
| has_binary_classes4_test.test | RUN | 0.257574 | 1.091268 | 2.115044 | 0.001688 | 0.001627 | 0.001536 |
| has_binary_classes3_test.test | RUN | 0.267302 | 1.096525 | 2.162076 | 0.001532 | 0.001859 | 0.001468 |
| has_binary_classes2_test.test | RUN | 0.263230 | 1.095777 | 2.155010 | 0.001567 | 0.001820 | 0.001267 |
| has_binary_classes1_test.test | RUN | 0.262959 | 1.056980 | 2.139678 | 0.001533 | 0.001696 | 0.001624 |
| has_binary_classes0_test.test | RUN | 0.267018 | 1.126839 | 2.048674 | 0.001741 | 0.001228 | 0.001722 |
| function_traits_test.test | RUN | 0.118729 | 0.301479 | 0.458448 | 0.001672 | 0.001763 | 0.001436 |
| floating_point_promotion_test.test | RUN | 0.116516 | 0.265465 | 0.429056 | 0.001794 | 0.001722 | 0.001275 |
| extent_test.test | RUN | 0.117761 | 0.269259 | 0.448006 | 0.001690 | 0.001473 | 0.001622 |
| enable_if_test.test | RUN | 0.109255 | 0.242983 | 0.347575 | 0.001437 | 0.001713 | 0.001600 |
| disjunction_test.test | RUN | 0.112483 | 0.256903 | 0.335553 | 0.001746 | 0.001818 | 0.001552 |
| detected_test.test | RUN | 0.108073 | 0.227941 | 0.358297 | 0.001694 | 0.001482 | 0.001816 |
| detected_or_test.test | RUN | 0.114723 | 0.251002 | 0.341253 | 0.001509 | 0.001590 | 0.001493 |
| decay_test.test | RUN | 0.295847 | 0.996785 | 2.292338 | 0.001497 | 0.001733 | 0.001777 |
| cxx14_aliases_test.test | RUN | 0.192326 | 0.364197 | 0.557971 | 0.001603 | 0.001730 | 0.001707 |
| copy_reference_test.test | RUN | 0.114169 | 0.246164 | 0.387858 | 0.001530 | 0.001763 | 0.001590 |
| copy_cv_test.test | RUN | 0.116002 | 0.274868 | 0.395269 | 0.001683 | 0.001674 | 0.001784 |
| copy_cv_ref_test.test | RUN | 0.166298 | 0.454458 | 0.925616 | 0.001330 | 0.001579 | 0.001675 |
| conjunction_test.test | RUN | 0.110303 | 0.266515 | 0.357984 | 0.001595 | 0.001624 | 0.001732 |
| conditional_test.test | RUN | 0.112071 | 0.240044 | 0.348499 | 0.001563 | 0.001454 | 0.001746 |
| common_type_test.test | RUN | 0.146582 | 0.388171 | 0.742340 | 0.001719 | 0.001537 | 0.001485 |
| common_type_sfinae_test.test | RUN | 0.113253 | 0.238662 | 0.349146 | 0.001677 | 0.001564 | 0.001555 |
| common_type_sfinae2_test.test | RUN | 0.114390 | 0.254587 | 0.360280 | 0.001382 | 0.001462 | 0.001339 |
| common_type_6_test.test | RUN | 0.116320 | 0.259641 | 0.382778 | 0.001502 | 0.001466 | 0.001492 |
| common_type_5_test.test | RUN | 0.114017 | 0.256092 | 0.375982 | 0.001687 | 0.001728 | 0.001535 |
| common_type_4_test.test | RUN | 0.123948 | 0.282433 | 0.464244 | 0.001750 | 0.001466 | 0.001422 |
| common_type_3_test.test | RUN | 0.110607 | 0.233710 | 0.352676 | 0.001455 | 0.001472 | 0.001685 |
| common_type_2_test.test | RUN | 0.146547 | 0.375887 | 0.719644 | 0.001467 | 0.001661 | 0.001393 |
| alignment_of_test.test | RUN | 0.120975 | 0.306676 | 0.455944 | 0.001602 | 0.001618 | 0.001494 |
| alignment_of_a2_test.test | RUN | 0.117700 | 0.301915 | 0.471480 | 0.001675 | 0.001518 | 0.001454 |
| aligned_storage_test.test | RUN | 0.122859 | 0.294107 | 0.409635 | 0.001639 | 0.001767 | 0.001879 |
| aligned_storage_empy_test.test | RUN | 0.139740 | 0.345594 | 0.553276 | 0.001510 | 0.001831 | 0.001365 |
| aligned_storage_a2_test.test | RUN | 0.121089 | 0.293373 | 0.420616 | 0.001843 | 0.001979 | 0.001638 |
| add_volatile_test.test | RUN | 0.261775 | 0.900859 | 2.199808 | 0.001775 | 0.001591 | 0.001626 |
| add_rvalue_reference_test.test | RUN | 0.291397 | 0.976597 | 2.498832 | 0.001476 | 0.001541 | 0.001587 |
| add_reference_test.test | RUN | 0.279130 | 0.950666 | 2.468404 | 0.001466 | 0.001707 | 0.001547 |
| add_pointer_test.test | RUN | 0.187209 | 0.555094 | 1.275382 | 0.001514 | 0.001503 | 0.001664 |
| add_lvalue_reference_test.test | RUN | 0.285448 | 0.963121 | 2.508974 | 0.001517 | 0.001557 | 0.001675 |
| add_cv_test.test | RUN | 0.269825 | 0.940071 | 2.329077 | 0.001533 | 0.001566 | 0.001550 |
| add_const_test.test | RUN | 0.271076 | 0.901503 | 2.232282 | 0.001434 | 0.001512 | 0.001731 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.106262 | 0.241856 | 0.339369 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.106529 | 0.243824 | 0.354583 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.102194 | 0.227754 | 0.328568 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.104974 | 0.225018 | 0.309670 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.105636 | 0.225595 | 0.336496 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.104243 | 0.232436 | 0.328270 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.105038 | 0.232182 | 0.297780 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.104423 | 0.227649 | 0.322073 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.103362 | 0.226774 | 0.329763 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.104812 | 0.233909 | 0.323626 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.105008 | 0.232460 | 0.326108 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.105592 | 0.227947 | 0.320876 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.105201 | 0.225699 | 0.330191 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.104249 | 0.234870 | 0.324293 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.102383 | 0.232178 | 0.324595 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.104609 | 0.225440 | 0.320371 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.104342 | 0.226473 | 0.332495 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.105147 | 0.236592 | 0.324227 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.105533 | 0.232758 | 0.332272 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.104301 | 0.227176 | 0.321037 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.105201 | 0.224617 | 0.317749 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.107080 | 0.234476 | 0.334923 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.167459 | 0.501342 | 0.941903 | 0.001700 | 0.001869 | 0.001759 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.159076 | 0.518446 | 0.924351 | 0.001504 | 0.001513 | 0.001490 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.162735 | 0.493120 | 0.943532 | 0.001245 | 0.001542 | 0.001098 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.162897 | 0.510597 | 0.882177 | 0.001270 | 0.001432 | 0.001598 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.100439 | 0.363978 | 0.598296 | 0.001268 | 0.001295 | 0.001184 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.990×, 1.001× | 0.995× |
| clang | 1.013×† | 0.951×, 1.075× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000942s | 0.000938s | 0.000954s | byte equality observed |
| add_cv_test.test | 10 | 0.000966s | 0.000947s | 0.000952s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001010s | 0.000963s | 0.000954s | byte equality observed |
| add_pointer_test.test | 10 | 0.000954s | 0.000967s | 0.000957s | byte equality observed |
| add_reference_test.test | 10 | 0.000953s | 0.000965s | 0.000966s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000985s | 0.000975s | 0.000963s | byte equality observed |
| add_volatile_test.test | 10 | 0.000975s | 0.000927s | 0.000960s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001063s | 0.001068s | 0.001051s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000960s | 0.000961s | 0.000960s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001058s | 0.001062s | 0.001065s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000965s | 0.000953s | 0.000969s | byte equality observed |
| alignment_of_test.test | 10 | 0.000995s | 0.000938s | 0.000954s | byte equality observed |
| common_type_2_test.test | 10 | 0.000951s | 0.000956s | 0.000976s | byte equality observed |
| common_type_3_test.test | 10 | 0.000972s | 0.000960s | 0.000959s | byte equality observed |
| common_type_4_test.test | 10 | 0.000968s | 0.000970s | 0.000945s | byte equality observed |
| common_type_5_test.test | 10 | 0.000931s | 0.000975s | 0.000971s | byte equality observed |
| common_type_6_test.test | 10 | 0.000983s | 0.000931s | 0.000962s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000966s | 0.000969s | 0.000962s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000966s | 0.000947s | 0.000939s | byte equality observed |
| common_type_test.test | 10 | 0.000971s | 0.000956s | 0.000955s | byte equality observed |
| conditional_test.test | 10 | 0.000951s | 0.000973s | 0.000952s | byte equality observed |
| conjunction_test.test | 10 | 0.000966s | 0.000970s | 0.000950s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000952s | 0.000944s | 0.000947s | byte equality observed |
| copy_cv_test.test | 10 | 0.000980s | 0.000947s | 0.000967s | byte equality observed |
| copy_reference_test.test | 10 | 0.000946s | 0.000968s | 0.000951s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000991s | 0.000970s | 0.000979s | byte equality observed |
| decay_test.test | 10 | 0.001015s | 0.000959s | 0.000964s | byte equality observed |
| detected_or_test.test | 10 | 0.000951s | 0.000986s | 0.000954s | byte equality observed |
| detected_test.test | 10 | 0.000985s | 0.000965s | 0.000987s | byte equality observed |
| disjunction_test.test | 10 | 0.000955s | 0.000948s | 0.000957s | byte equality observed |
| enable_if_test.test | 10 | 0.000993s | 0.000949s | 0.000966s | byte equality observed |
| extent_test.test | 10 | 0.000948s | 0.000941s | 0.000953s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000971s | 0.000964s | 0.000958s | byte equality observed |
| function_traits_test.test | 10 | 0.000969s | 0.000929s | 0.000947s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000958s | 0.000976s | 0.000998s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000953s | 0.000949s | 0.000941s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000990s | 0.000982s | 0.000994s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000961s | 0.000996s | 0.000984s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000959s | 0.000957s | 0.000934s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000988s | 0.000949s | 0.000959s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000967s | 0.000980s | 0.000968s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000946s | 0.000945s | 0.000959s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000987s | 0.000994s | 0.000958s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000993s | 0.000952s | 0.000973s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000985s | 0.000968s | 0.000946s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000959s | 0.000969s | 0.000943s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000959s | 0.000975s | 0.000946s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000965s | 0.000958s | 0.000967s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000961s | 0.000946s | 0.000980s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000951s | 0.000955s | 0.000952s | byte equality observed |
| has_complement_test.test | 10 | 0.000962s | 0.000962s | 0.000982s | byte equality observed |
| has_dereference_test.test | 10 | 0.000972s | 0.000940s | 0.000962s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000975s | 0.000960s | 0.000940s | byte equality observed |
| has_divides_test.test | 10 | 0.000984s | 0.000968s | 0.000987s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000992s | 0.000933s | 0.000946s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000935s | 0.000964s | 0.000957s | byte equality observed |
| has_greater_test.test | 10 | 0.000987s | 0.000948s | 0.000979s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000966s | 0.001000s | 0.000953s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000985s | 0.000937s | 0.000982s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000980s | 0.000971s | 0.000963s | byte equality observed |
| has_less_test.test | 10 | 0.000967s | 0.000941s | 0.000974s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000971s | 0.000989s | 0.000947s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000965s | 0.000945s | 0.000992s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000940s | 0.000945s | 0.000942s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000998s | 0.000942s | 0.000950s | byte equality observed |
| has_minus_test.test | 10 | 0.000977s | 0.000946s | 0.000972s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000972s | 0.000959s | 0.000953s | byte equality observed |
| has_modulus_test.test | 10 | 0.000952s | 0.000978s | 0.000961s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000979s | 0.000941s | 0.000951s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000953s | 0.000967s | 0.000976s | byte equality observed |
| has_negate_test.test | 10 | 0.000968s | 0.000959s | 0.001001s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000969s | 0.000966s | 0.000952s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001001s | 0.000968s | 0.000956s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000940s | 0.000950s | 0.000969s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000994s | 0.000952s | 0.000969s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000945s | 0.000938s | 0.000956s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000958s | 0.000979s | 0.000977s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000968s | 0.000962s | 0.000998s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000956s | 0.000990s | 0.000958s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000968s | 0.000945s | 0.001008s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000997s | 0.000962s | 0.000991s | byte equality observed |
| has_plus_test.test | 10 | 0.000966s | 0.000952s | 0.000981s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000975s | 0.000961s | 0.000970s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000993s | 0.001005s | 0.000978s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000961s | 0.000941s | 0.000947s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000978s | 0.000955s | 0.000981s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000972s | 0.000965s | 0.000953s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000979s | 0.000971s | 0.000965s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000968s | 0.000950s | 0.000962s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000964s | 0.000970s | 0.000945s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000955s | 0.000963s | 0.000975s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001000s | 0.000944s | 0.000993s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000974s | 0.000979s | 0.000984s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000962s | 0.000953s | 0.000984s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000970s | 0.000960s | 0.000962s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000976s | 0.000977s | 0.000974s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001017s | 0.000993s | 0.001036s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001018s | 0.000988s | 0.001070s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001023s | 0.001008s | 0.001079s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000951s | 0.000946s | 0.000995s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000955s | 0.000950s | 0.001012s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000981s | 0.000957s | 0.001009s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000971s | 0.000957s | 0.001020s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000995s | 0.000933s | 0.001038s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000976s | 0.000950s | 0.001067s | byte equality observed |
| integral_constant_test.test | 10 | 0.000471s | 0.000455s | 0.001040s | byte equality observed |
| is_abstract_test.test | 10 | 0.000966s | 0.000972s | 0.001067s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000950s | 0.000977s | 0.001055s | byte equality observed |
| is_array_test.test | 10 | 0.000997s | 0.000965s | 0.001078s | byte equality observed |
| is_assignable_test.test | 10 | 0.000947s | 0.000945s | 0.001091s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000954s | 0.000976s | 0.001098s | byte equality observed |
| is_base_of_test.test | 10 | 0.000955s | 0.000937s | 0.001081s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000979s | 0.000970s | 0.001097s | byte equality observed |
| is_class_test.test | 10 | 0.000993s | 0.000943s | 0.001117s | byte equality observed |
| is_complete_test.test | 10 | 0.001004s | 0.000961s | 0.001099s | byte equality observed |
| is_complex_test.test | 10 | 0.000968s | 0.000948s | 0.001097s | byte equality observed |
| is_compound_test.test | 10 | 0.000974s | 0.000972s | 0.001092s | byte equality observed |
| is_const_test.test | 10 | 0.000982s | 0.000931s | 0.001110s | byte equality observed |
| is_constructible_test.test | 10 | 0.000976s | 0.000949s | 0.001100s | byte equality observed |
| is_convertible_test.test | 10 | 0.000956s | 0.000943s | 0.001109s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000972s | 0.000954s | 0.001109s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000970s | 0.000974s | 0.001090s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000966s | 0.000941s | 0.001091s | byte equality observed |
| is_destructible_test.test | 10 | 0.000952s | 0.000975s | 0.001087s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000983s | 0.000941s | 0.001095s | byte equality observed |
| is_detected_test.test | 10 | 0.000976s | 0.000951s | 0.001091s | byte equality observed |
| is_empty_test.test | 10 | 0.000962s | 0.000942s | 0.001108s | byte equality observed |
| is_enum_test.test | 10 | 0.000993s | 0.000960s | 0.001103s | byte equality observed |
| is_final_test.test | 10 | 0.000936s | 0.000964s | 0.001112s | byte equality observed |
| is_float_test.test | 10 | 0.000973s | 0.000930s | 0.001099s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000945s | 0.000970s | 0.001112s | byte equality observed |
| is_function_test.test | 10 | 0.000967s | 0.000922s | 0.001099s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000973s | 0.000945s | 0.001102s | byte equality observed |
| is_integral_test.test | 10 | 0.000965s | 0.000935s | 0.001072s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000941s | 0.000941s | 0.001107s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001009s | 0.000958s | 0.001087s | byte equality observed |
| is_member_func_test.test | 10 | 0.000987s | 0.000994s | 0.001103s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000943s | 0.000967s | 0.001107s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001013s | 0.000959s | 0.001092s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000956s | 0.000939s | 0.001096s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000975s | 0.000957s | 0.001092s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000968s | 0.000960s | 0.001089s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000986s | 0.000951s | 0.001089s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000996s | 0.000963s | 0.001101s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000968s | 0.000951s | 0.001082s | byte equality observed |
| is_object_test.test | 10 | 0.001002s | 0.000979s | 0.001114s | byte equality observed |
| is_pod_test.test | 10 | 0.000979s | 0.000975s | 0.001105s | byte equality observed |
| is_pointer_test.test | 10 | 0.000965s | 0.000943s | 0.001098s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000999s | 0.000966s | 0.001090s | byte equality observed |
| is_reference_test.test | 10 | 0.000966s | 0.000969s | 0.001101s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001012s | 0.000963s | 0.001104s | byte equality observed |
| is_same_test.test | 10 | 0.001023s | 0.000972s | 0.001094s | byte equality observed |
| is_scalar_test.test | 10 | 0.001033s | 0.000985s | 0.001115s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001063s | 0.001023s | 0.001103s | byte equality observed |
| is_signed_test.test | 10 | 0.001042s | 0.000966s | 0.001093s | byte equality observed |
| is_stateless_test.test | 10 | 0.001033s | 0.000962s | 0.001103s | byte equality observed |
| is_swappable_test.test | 10 | 0.001071s | 0.000955s | 0.001088s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001097s | 0.000988s | 0.001134s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001081s | 0.000950s | 0.001095s | byte equality observed |
| is_union_test.test | 10 | 0.001072s | 0.000984s | 0.001093s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001076s | 0.000995s | 0.001086s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001084s | 0.000962s | 0.001101s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001086s | 0.000975s | 0.001090s | byte equality observed |
| is_void_test.test | 10 | 0.001084s | 0.000972s | 0.001085s | byte equality observed |
| is_volatile_test.test | 10 | 0.001076s | 0.000969s | 0.001107s | byte equality observed |
| make_signed_test.test | 10 | 0.001097s | 0.001005s | 0.001081s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001090s | 0.000947s | 0.001081s | byte equality observed |
| make_void_test.test | 10 | 0.001111s | 0.000968s | 0.001098s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000506s | 0.000473s | 0.001090s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000508s | 0.000479s | 0.001090s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000506s | 0.000472s | 0.001109s | byte equality observed |
| negation_test.test | 10 | 0.001125s | 0.001001s | 0.001096s | byte equality observed |
| promote_basic_test.test | 10 | 0.000507s | 0.000463s | 0.001090s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000510s | 0.000473s | 0.001107s | byte equality observed |
| promote_enum_test.test | 10 | 0.000512s | 0.000468s | 0.001106s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000514s | 0.000472s | 0.001107s | byte equality observed |
| rank_test.test | 10 | 0.001098s | 0.000978s | 0.001087s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001106s | 0.000987s | 0.001100s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001093s | 0.000952s | 0.001081s | byte equality observed |
| remove_const_test.test | 10 | 0.001093s | 0.000984s | 0.001105s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001102s | 0.001027s | 0.001117s | byte equality observed |
| remove_cv_test.test | 10 | 0.001084s | 0.001020s | 0.001095s | byte equality observed |
| remove_extent_test.test | 10 | 0.001091s | 0.001023s | 0.001101s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001099s | 0.001026s | 0.001094s | byte equality observed |
| remove_reference_test.test | 10 | 0.001099s | 0.001042s | 0.001083s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001092s | 0.001071s | 0.001105s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001086s | 0.001078s | 0.001095s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001092s | 0.001093s | 0.001093s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001080s | 0.001095s | 0.001099s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001098s | 0.001082s | 0.001110s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001097s | 0.001081s | 0.001110s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001093s | 0.001092s | 0.001102s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001115s | 0.001110s | 0.001102s | byte equality observed |
| type_identity_test.test | 10 | 0.001097s | 0.001106s | 0.001101s | byte equality observed |
| type_traits_test.test | 10 | 0.000506s | 0.000509s | 0.001098s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001231s | 0.001240s | 0.001246s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
