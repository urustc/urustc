# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.164389 | 0.453679 | 0.763471 | 0.001890 | 0.001805 | 0.001924 |
| type_traits_test.test | RUN | 0.228817 | 0.468892 | 0.786274 | 0.000663 | 0.000722 | 0.002160 |
| type_identity_test.test | RUN | 0.472102 | 1.732890 | 4.364156 | 0.001614 | 0.001806 | 0.001814 |
| tricky_rvalue_test.test | RUN | 0.153169 | 0.361643 | 0.605116 | 0.001875 | 0.002000 | 0.001658 |
| tricky_partial_spec_test.test | RUN | 0.180089 | 0.522203 | 0.993045 | 0.001797 | 0.001860 | 0.001764 |
| tricky_is_enum_test.test | RUN | 0.147461 | 0.333576 | 0.546368 | 0.001677 | 0.002005 | 0.002068 |
| tricky_incomplete_type_test.test | RUN | 0.242180 | 0.535063 | 0.971408 | 0.001920 | 0.002042 | 0.002137 |
| tricky_function_type_test.test | RUN | 0.203429 | 0.571828 | 1.057798 | 0.001917 | 0.002012 | 0.001894 |
| tricky_add_pointer_test.test | RUN | 0.315924 | 1.041691 | 2.462194 | 0.002040 | 0.002058 | 0.002052 |
| tricky_abstract_type_test.test | RUN | 0.156674 | 0.334600 | 0.574062 | 0.002073 | 0.001959 | 0.001862 |
| remove_volatile_test.test | RUN | 0.435035 | 1.444609 | 3.916919 | 0.001970 | 0.001962 | 0.002028 |
| remove_reference_test.test | RUN | 0.435367 | 1.575651 | 4.113174 | 0.002024 | 0.001976 | 0.002103 |
| remove_pointer_test.test | RUN | 0.467176 | 1.572244 | 4.156181 | 0.001754 | 0.001863 | 0.001949 |
| remove_extent_test.test | RUN | 0.444206 | 1.545965 | 4.110817 | 0.001852 | 0.002142 | 0.002106 |
| remove_cv_test.test | RUN | 0.432191 | 1.536718 | 4.126377 | 0.001937 | 0.002095 | 0.002092 |
| remove_cv_ref_test.test | RUN | 0.913630 | 3.652044 | 10.056909 | 0.001744 | 0.001785 | 0.001852 |
| remove_const_test.test | RUN | 0.413473 | 1.475238 | 3.938335 | 0.002078 | 0.002031 | 0.002114 |
| remove_bounds_test.test | RUN | 0.440387 | 1.563863 | 4.068927 | 0.001893 | 0.001722 | 0.001936 |
| remove_all_extents_test.test | RUN | 0.417292 | 1.497709 | 4.010060 | 0.001659 | 0.001965 | 0.001802 |
| rank_test.test | RUN | 0.152983 | 0.352086 | 0.571883 | 0.001638 | 0.001842 | 0.002008 |
| promote_mpl_test.test | RUN | 0.128403 | 0.310094 | 0.407886 | 0.000664 | 0.000732 | 0.002010 |
| promote_enum_test.test | RUN | 0.031494 | 0.073655 | 0.102748 | 0.000748 | 0.000947 | 0.001807 |
| promote_enum_msvc_bug_test.test | RUN | 0.026561 | 0.065582 | 0.080476 | 0.000765 | 0.000873 | 0.002002 |
| promote_basic_test.test | RUN | 0.031478 | 0.094882 | 0.106801 | 0.000711 | 0.000671 | 0.001825 |
| negation_test.test | RUN | 0.150379 | 0.327418 | 0.553612 | 0.001750 | 0.002078 | 0.001562 |
| mpl_interop_test3.test | RUN | 0.117277 | 0.293878 | 0.366224 | 0.000651 | 0.000724 | 0.001913 |
| mpl_interop_test2.test | RUN | 0.042936 | 0.080961 | 0.099283 | 0.000705 | 0.000977 | 0.001858 |
| mpl_interop_test1.test | RUN | 0.023748 | 0.057582 | 0.062389 | 0.000780 | 0.000898 | 0.001848 |
| make_void_test.test | RUN | 0.156794 | 0.355745 | 0.614664 | 0.001930 | 0.002036 | 0.001996 |
| make_unsigned_test.test | RUN | 0.181565 | 0.489440 | 0.865295 | 0.001850 | 0.001838 | 0.002068 |
| make_signed_test.test | RUN | 0.180720 | 0.482316 | 0.843245 | 0.001528 | 0.001706 | 0.001901 |
| is_volatile_test.test | RUN | 0.163744 | 0.417924 | 0.678200 | 0.001644 | 0.001783 | 0.002032 |
| is_void_test.test | RUN | 0.157938 | 0.374635 | 0.629906 | 0.001856 | 0.002352 | 0.002090 |
| is_virtual_base_of_test.test | RUN | 0.183822 | 0.491195 | 0.857863 | 0.001748 | 0.001763 | 0.002072 |
| is_unsigned_test.test | RUN | 0.160602 | 0.386391 | 0.672830 | 0.001491 | 0.001952 | 0.001613 |
| is_unscoped_enum_test.test | RUN | 0.157009 | 0.361738 | 0.567674 | 0.001742 | 0.001898 | 0.001910 |
| is_union_test.test | RUN | 0.174663 | 0.456039 | 0.805885 | 0.001941 | 0.001903 | 0.001794 |
| is_unbounded_array_test.test | RUN | 0.159664 | 0.390048 | 0.649373 | 0.001824 | 0.002024 | 0.001644 |
| is_trivially_copyable_test.test | RUN | 0.260042 | 0.794744 | 1.663039 | 0.001903 | 0.002113 | 0.002111 |
| is_swappable_test.test | RUN | 0.211754 | 0.633860 | 1.238090 | 0.001868 | 0.002057 | 0.001583 |
| is_stateless_test.test | RUN | 0.237304 | 0.700883 | 1.393926 | 0.001632 | 0.001706 | 0.002034 |
| is_signed_test.test | RUN | 0.162201 | 0.391812 | 0.687799 | 0.001611 | 0.001891 | 0.001790 |
| is_scoped_enum_test.test | RUN | 0.160321 | 0.344718 | 0.532746 | 0.001748 | 0.002070 | 0.002222 |
| is_scalar_test.test | RUN | 0.207589 | 0.639405 | 1.198725 | 0.001814 | 0.001760 | 0.001649 |
| is_same_test.test | RUN | 0.156675 | 0.365915 | 0.602276 | 0.001758 | 0.001758 | 0.001804 |
| is_rvalue_reference_test.test | RUN | 0.163244 | 0.434251 | 0.757798 | 0.001902 | 0.001783 | 0.002062 |
| is_reference_test.test | RUN | 0.165981 | 0.428553 | 0.786716 | 0.001796 | 0.002098 | 0.001978 |
| is_polymorphic_test.test | RUN | 0.168367 | 0.436161 | 0.765280 | 0.001812 | 0.001909 | 0.001624 |
| is_pointer_test.test | RUN | 0.167108 | 0.440733 | 0.757111 | 0.001506 | 0.001787 | 0.002132 |
| is_pod_test.test | RUN | 0.220771 | 0.719877 | 1.471814 | 0.001703 | 0.002160 | 0.002002 |
| is_object_test.test | RUN | 0.150538 | 0.352540 | 0.606655 | 0.001775 | 0.001933 | 0.002162 |
| is_nothrow_swappable_test.test | RUN | 0.222932 | 0.668456 | 1.290999 | 0.001879 | 0.001831 | 0.002051 |
| is_nothrow_move_constructible_test.test | RUN | 0.224144 | 0.689596 | 1.391457 | 0.001718 | 0.001691 | 0.002220 |
| is_nothrow_move_assignable_test.test | RUN | 0.218140 | 0.694729 | 1.378618 | 0.001494 | 0.002136 | 0.001884 |
| is_noncopyable_test.test | RUN | 0.156270 | 0.365265 | 0.562585 | 0.001826 | 0.001784 | 0.001926 |
| is_member_pointer_test.test | RUN | 0.159944 | 0.372858 | 0.587446 | 0.001985 | 0.002094 | 0.002081 |
| is_member_obj_test.test | RUN | 0.158280 | 0.378967 | 0.640230 | 0.001725 | 0.001732 | 0.001858 |
| is_member_func_test.test | RUN | 0.161441 | 0.411214 | 0.689749 | 0.001808 | 0.001842 | 0.002127 |
| is_lvalue_reference_test.test | RUN | 0.163584 | 0.436552 | 0.725458 | 0.001590 | 0.002186 | 0.002218 |
| is_list_constructible_test.test | RUN | 0.187225 | 0.493080 | 0.818660 | 0.002050 | 0.001811 | 0.002068 |
| is_integral_test.test | RUN | 0.194933 | 0.615158 | 1.157460 | 0.001534 | 0.001911 | 0.001947 |
| is_fundamental_test.test | RUN | 0.202923 | 0.640939 | 1.203542 | 0.001678 | 0.002103 | 0.001969 |
| is_function_test.test | RUN | 0.160891 | 0.389339 | 0.636200 | 0.001829 | 0.001768 | 0.001730 |
| is_floating_point_test.test | RUN | 0.167422 | 0.429072 | 0.749146 | 0.001885 | 0.002004 | 0.001948 |
| is_float_test.test | RUN | 0.166311 | 0.432928 | 0.750118 | 0.001800 | 0.001873 | 0.002067 |
| is_final_test.test | RUN | 0.167148 | 0.437581 | 0.753470 | 0.001786 | 0.001743 | 0.001916 |
| is_enum_test.test | RUN | 0.153527 | 0.354335 | 0.594047 | 0.001674 | 0.001865 | 0.001720 |
| is_empty_test.test | RUN | 0.164821 | 0.399890 | 0.644027 | 0.001892 | 0.001846 | 0.002096 |
| is_detected_test.test | RUN | 0.149420 | 0.346129 | 0.550113 | 0.001720 | 0.002014 | 0.001965 |
| is_detected_exact_test.test | RUN | 0.150137 | 0.345891 | 0.534669 | 0.002031 | 0.001929 | 0.001934 |
| is_destructible_test.test | RUN | 0.218151 | 0.684590 | 1.354219 | 0.001840 | 0.002086 | 0.002077 |
| is_default_constr_test.test | RUN | 0.222496 | 0.737806 | 1.431269 | 0.001788 | 0.001828 | 0.002101 |
| is_copy_constructible_test.test | RUN | 0.240744 | 0.738879 | 1.461733 | 0.001724 | 0.001772 | 0.001975 |
| is_copy_assignable_test.test | RUN | 0.228902 | 0.734071 | 1.422400 | 0.001944 | 0.001896 | 0.001736 |
| is_convertible_test.test | RUN | 0.223066 | 0.645196 | 1.220758 | 0.001708 | 0.002070 | 0.002067 |
| is_constructible_test.test | RUN | 0.174868 | 0.472993 | 0.870009 | 0.001742 | 0.002218 | 0.001634 |
| is_const_test.test | RUN | 0.160247 | 0.397513 | 0.699811 | 0.001783 | 0.001813 | 0.002007 |
| is_compound_test.test | RUN | 0.152382 | 0.354630 | 0.558433 | 0.001710 | 0.001976 | 0.001914 |
| is_complex_test.test | RUN | 0.205402 | 0.476574 | 0.788327 | 0.001762 | 0.002094 | 0.001674 |
| is_complete_test.test | RUN | 0.175084 | 0.500343 | 0.862716 | 0.001928 | 0.001855 | 0.001578 |
| is_class_test.test | RUN | 0.165069 | 0.431939 | 0.730784 | 0.001786 | 0.001704 | 0.001651 |
| is_bounded_array_test.test | RUN | 0.159911 | 0.378468 | 0.635297 | 0.001629 | 0.001867 | 0.001756 |
| is_base_of_test.test | RUN | 0.167185 | 0.415015 | 0.729510 | 0.001745 | 0.002087 | 0.001665 |
| is_base_and_derived_test.test | RUN | 0.161541 | 0.411250 | 0.716753 | 0.001830 | 0.001864 | 0.001743 |
| is_assignable_test.test | RUN | 0.202281 | 0.591330 | 1.104508 | 0.002024 | 0.001956 | 0.001854 |
| is_array_test.test | RUN | 0.160194 | 0.399625 | 0.700712 | 0.001815 | 0.001739 | 0.001746 |
| is_arithmetic_test.test | RUN | 0.194078 | 0.614780 | 1.202265 | 0.001827 | 0.002110 | 0.002001 |
| is_abstract_test.test | RUN | 0.371088 | 1.659184 | 3.759718 | 0.001834 | 0.001991 | 0.002043 |
| integral_constant_test.test | RUN | 0.022969 | 0.058494 | 0.063297 | 0.000733 | 0.000737 | 0.001485 |
| has_virtual_destructor_test.test | RUN | 0.175909 | 0.471099 | 0.861520 | 0.002153 | 0.002152 | 0.001932 |
| has_unary_plus_test.test | RUN | 0.335895 | 1.910690 | 2.988434 | 0.001855 | 0.001828 | 0.002278 |
| has_unary_minus_test.test | RUN | 0.341861 | 1.809970 | 2.904048 | 0.001666 | 0.002029 | 0.002062 |
| has_trivial_move_constructor_test.test | RUN | 0.237389 | 0.716898 | 1.465011 | 0.001908 | 0.001869 | 0.002020 |
| has_trivial_move_assign_test.test | RUN | 0.221676 | 0.698967 | 1.344058 | 0.002054 | 0.002202 | 0.002056 |
| has_trivial_destructor_test.test | RUN | 0.237953 | 0.712626 | 1.414389 | 0.001796 | 0.001938 | 0.001954 |
| has_trivial_copy_test.test | RUN | 0.232564 | 0.756776 | 1.503454 | 0.001988 | 0.002029 | 0.002172 |
| has_trivial_constr_test.test | RUN | 0.237149 | 0.753672 | 1.467413 | 0.001708 | 0.002056 | 0.002137 |
| has_trivial_assign_test.test | RUN | 0.225148 | 0.754159 | 1.487670 | 0.002034 | 0.002202 | 0.002035 |
| has_right_shift_test.test | RUN | 0.366022 | 1.410304 | 3.110149 | 0.001676 | 0.001814 | 0.002014 |
| has_right_shift_assign_test.test | RUN | 0.348662 | 1.301257 | 2.929141 | 0.001768 | 0.002106 | 0.002037 |
| has_prefix_classes3_test.test | RUN | 0.253159 | 0.758015 | 1.564180 | 0.002100 | 0.002024 | 0.001950 |
| has_prefix_classes2_test.test | RUN | 0.258193 | 0.727518 | 1.551607 | 0.001798 | 0.001747 | 0.002104 |
| has_prefix_classes1_test.test | RUN | 0.247258 | 0.784197 | 1.500760 | 0.001697 | 0.002016 | 0.001961 |
| has_prefix_classes0_test.test | RUN | 0.251448 | 0.759340 | 1.513859 | 0.001874 | 0.001990 | 0.002098 |
| has_pre_increment_test.test | RUN | 0.343724 | 1.873907 | 2.936143 | 0.001900 | 0.001775 | 0.001726 |
| has_pre_decrement_test.test | RUN | 0.337964 | 1.863803 | 2.963824 | 0.001830 | 0.001848 | 0.001532 |
| has_postfix_classes3_test.test | RUN | 0.240321 | 0.750791 | 1.504293 | 0.002220 | 0.001715 | 0.001996 |
| has_postfix_classes2_test.test | RUN | 0.250725 | 0.754583 | 1.504292 | 0.001852 | 0.001804 | 0.002050 |
| has_postfix_classes1_test.test | RUN | 0.238302 | 0.747609 | 1.522804 | 0.001880 | 0.001733 | 0.002028 |
| has_postfix_classes0_test.test | RUN | 0.252786 | 0.750364 | 1.545528 | 0.002082 | 0.001773 | 0.002024 |
| has_post_increment_test.test | RUN | 0.344420 | 1.843370 | 2.995285 | 0.001913 | 0.001847 | 0.002042 |
| has_post_decrement_test.test | RUN | 0.344673 | 1.822573 | 3.025033 | 0.001740 | 0.001779 | 0.001973 |
| has_plus_test.test | RUN | 0.345782 | 1.285306 | 2.873336 | 0.001722 | 0.001708 | 0.001895 |
| has_plus_assign_test.test | RUN | 0.358941 | 1.314228 | 3.007436 | 0.001804 | 0.002026 | 0.001655 |
| has_operator_new_test.test | RUN | 0.228076 | 0.683123 | 1.295167 | 0.001832 | 0.001685 | 0.002046 |
| has_nothrow_destructor_test.test | RUN | 0.242001 | 0.747683 | 1.498681 | 0.001911 | 0.001901 | 0.001563 |
| has_nothrow_copy_test.test | RUN | 0.219734 | 0.702139 | 1.437587 | 0.001712 | 0.001783 | 0.001680 |
| has_nothrow_constr_test.test | RUN | 0.221323 | 0.689348 | 1.366675 | 0.001822 | 0.001876 | 0.001910 |
| has_nothrow_assign_test.test | RUN | 0.224479 | 0.700195 | 1.418047 | 0.001957 | 0.002067 | 0.002075 |
| has_not_equal_to_test.test | RUN | 0.343084 | 1.794412 | 3.003215 | 0.002062 | 0.001861 | 0.002001 |
| has_negate_test.test | RUN | 0.340580 | 1.283692 | 2.893735 | 0.001701 | 0.001800 | 0.001938 |
| has_multiplies_test.test | RUN | 0.345488 | 1.276486 | 2.969409 | 0.001848 | 0.001688 | 0.001962 |
| has_multiplies_assign_test.test | RUN | 0.344575 | 1.235332 | 2.944753 | 0.001950 | 0.002026 | 0.001947 |
| has_modulus_test.test | RUN | 0.340455 | 1.325624 | 2.962873 | 0.001539 | 0.002364 | 0.001951 |
| has_modulus_assign_test.test | RUN | 0.347088 | 1.349906 | 2.970187 | 0.001816 | 0.001921 | 0.001980 |
| has_minus_test.test | RUN | 0.356294 | 1.293594 | 2.970994 | 0.002036 | 0.002146 | 0.002071 |
| has_minus_assign_test.test | RUN | 0.354862 | 1.351863 | 2.991531 | 0.001886 | 0.002232 | 0.002114 |
| has_logical_or_test.test | RUN | 0.345379 | 1.329849 | 2.931231 | 0.002062 | 0.001887 | 0.002001 |
| has_logical_not_test.test | RUN | 0.339868 | 1.291474 | 2.882354 | 0.001789 | 0.001850 | 0.002054 |
| has_logical_and_test.test | RUN | 0.349077 | 1.294608 | 2.989714 | 0.002022 | 0.002074 | 0.001807 |
| has_less_test.test | RUN | 0.348889 | 1.847630 | 2.914297 | 0.001976 | 0.002022 | 0.001986 |
| has_less_equal_test.test | RUN | 0.353198 | 1.848651 | 2.959885 | 0.001787 | 0.001906 | 0.001954 |
| has_left_shift_test.test | RUN | 0.374695 | 1.627568 | 3.629626 | 0.001668 | 0.001978 | 0.001512 |
| has_left_shift_assign_test.test | RUN | 0.339505 | 1.275272 | 2.996322 | 0.001892 | 0.001736 | 0.001928 |
| has_greater_test.test | RUN | 0.346379 | 1.893578 | 2.988616 | 0.001964 | 0.002032 | 0.001604 |
| has_greater_equal_test.test | RUN | 0.352013 | 1.828442 | 2.945021 | 0.001869 | 0.002162 | 0.002006 |
| has_equal_to_test.test | RUN | 0.340462 | 1.812497 | 2.985950 | 0.001834 | 0.001857 | 0.001680 |
| has_divides_test.test | RUN | 0.355277 | 1.315017 | 2.994742 | 0.001966 | 0.001787 | 0.001613 |
| has_divides_assign_test.test | RUN | 0.352647 | 1.374872 | 2.936475 | 0.002050 | 0.001888 | 0.001571 |
| has_dereference_test.test | RUN | 0.342459 | 1.349056 | 2.852754 | 0.001754 | 0.002149 | 0.002038 |
| has_complement_test.test | RUN | 0.331373 | 1.881566 | 2.958072 | 0.001547 | 0.002056 | 0.001748 |
| has_bit_xor_test.test | RUN | 0.340622 | 1.323968 | 2.967307 | 0.002056 | 0.001796 | 0.001719 |
| has_bit_xor_assign_test.test | RUN | 0.345991 | 1.386446 | 2.983958 | 0.001980 | 0.001762 | 0.001952 |
| has_bit_or_test.test | RUN | 0.344053 | 1.252290 | 2.986067 | 0.001875 | 0.001944 | 0.002176 |
| has_bit_or_assign_test.test | RUN | 0.334882 | 1.299344 | 2.969706 | 0.001720 | 0.002012 | 0.001691 |
| has_bit_and_test.test | RUN | 0.335409 | 1.321863 | 2.930189 | 0.002004 | 0.002052 | 0.002006 |
| has_bit_and_assign_test.test | RUN | 0.344558 | 1.298277 | 3.001222 | 0.001878 | 0.001869 | 0.002045 |
| has_binary_classes9_test.test | RUN | 0.374969 | 1.471281 | 3.274612 | 0.001920 | 0.002048 | 0.002018 |
| has_binary_classes8_test.test | RUN | 0.373466 | 1.549409 | 3.225711 | 0.001540 | 0.002374 | 0.001818 |
| has_binary_classes7_test.test | RUN | 0.380319 | 1.550685 | 3.272740 | 0.001904 | 0.002106 | 0.001828 |
| has_binary_classes6_test.test | RUN | 0.373032 | 1.488541 | 3.218185 | 0.001527 | 0.001894 | 0.001919 |
| has_binary_classes5_test.test | RUN | 0.372198 | 1.492845 | 3.287579 | 0.001778 | 0.002092 | 0.002330 |
| has_binary_classes4_test.test | RUN | 0.376039 | 1.567709 | 3.267272 | 0.002126 | 0.002094 | 0.001896 |
| has_binary_classes3_test.test | RUN | 0.378588 | 1.564126 | 3.244824 | 0.001985 | 0.001916 | 0.002097 |
| has_binary_classes2_test.test | RUN | 0.368267 | 1.560502 | 3.236299 | 0.001668 | 0.001723 | 0.002064 |
| has_binary_classes1_test.test | RUN | 0.375527 | 1.546393 | 3.210946 | 0.001687 | 0.001714 | 0.001582 |
| has_binary_classes0_test.test | RUN | 0.364020 | 1.534820 | 3.201340 | 0.002013 | 0.001886 | 0.001966 |
| function_traits_test.test | RUN | 0.166470 | 0.387203 | 0.713543 | 0.001369 | 0.001921 | 0.001947 |
| floating_point_promotion_test.test | RUN | 0.153959 | 0.390508 | 0.662314 | 0.001914 | 0.001797 | 0.001880 |
| extent_test.test | RUN | 0.159573 | 0.385774 | 0.719314 | 0.001616 | 0.001959 | 0.002058 |
| enable_if_test.test | RUN | 0.147312 | 0.349509 | 0.487510 | 0.001900 | 0.001693 | 0.001721 |
| disjunction_test.test | RUN | 0.147485 | 0.347489 | 0.554311 | 0.001628 | 0.001792 | 0.001752 |
| detected_test.test | RUN | 0.145919 | 0.329043 | 0.545387 | 0.002484 | 0.001870 | 0.001922 |
| detected_or_test.test | RUN | 0.151154 | 0.362804 | 0.559149 | 0.001921 | 0.001785 | 0.002018 |
| decay_test.test | RUN | 0.417473 | 1.471128 | 3.524158 | 0.001680 | 0.001718 | 0.001992 |
| cxx14_aliases_test.test | RUN | 0.239081 | 0.518963 | 0.830069 | 0.001799 | 0.001765 | 0.001976 |
| copy_reference_test.test | RUN | 0.157853 | 0.357887 | 0.582178 | 0.001772 | 0.002026 | 0.002141 |
| copy_cv_test.test | RUN | 0.162295 | 0.370799 | 0.588615 | 0.001946 | 0.001835 | 0.002160 |
| copy_cv_ref_test.test | RUN | 0.231263 | 0.646996 | 1.443773 | 0.002321 | 0.001846 | 0.002118 |
| conjunction_test.test | RUN | 0.148683 | 0.352447 | 0.552496 | 0.001784 | 0.001826 | 0.002070 |
| conditional_test.test | RUN | 0.149234 | 0.345465 | 0.558253 | 0.001798 | 0.001684 | 0.002095 |
| common_type_test.test | RUN | 0.209552 | 0.555358 | 1.101030 | 0.001818 | 0.001694 | 0.001954 |
| common_type_sfinae_test.test | RUN | 0.155606 | 0.343797 | 0.481866 | 0.001754 | 0.001835 | 0.002066 |
| common_type_sfinae2_test.test | RUN | 0.156781 | 0.348421 | 0.536861 | 0.001728 | 0.001640 | 0.002122 |
| common_type_6_test.test | RUN | 0.154661 | 0.363792 | 0.552051 | 0.001745 | 0.001934 | 0.001965 |
| common_type_5_test.test | RUN | 0.159584 | 0.355206 | 0.567273 | 0.002028 | 0.001938 | 0.002118 |
| common_type_4_test.test | RUN | 0.169978 | 0.391475 | 0.690279 | 0.001850 | 0.001880 | 0.001672 |
| common_type_3_test.test | RUN | 0.149243 | 0.334319 | 0.543537 | 0.001728 | 0.001628 | 0.001483 |
| common_type_2_test.test | RUN | 0.199066 | 0.557832 | 1.117751 | 0.001946 | 0.002034 | 0.001502 |
| alignment_of_test.test | RUN | 0.158456 | 0.428410 | 0.722746 | 0.001855 | 0.001964 | 0.001928 |
| alignment_of_a2_test.test | RUN | 0.166116 | 0.426906 | 0.717406 | 0.001856 | 0.001791 | 0.002048 |
| aligned_storage_test.test | RUN | 0.162254 | 0.399702 | 0.607299 | 0.001775 | 0.002035 | 0.002143 |
| aligned_storage_empy_test.test | RUN | 0.192913 | 0.474422 | 0.846115 | 0.001978 | 0.002072 | 0.001716 |
| aligned_storage_a2_test.test | RUN | 0.161464 | 0.402522 | 0.644901 | 0.002180 | 0.002174 | 0.002008 |
| add_volatile_test.test | RUN | 0.383149 | 1.288284 | 3.248532 | 0.002016 | 0.001872 | 0.002014 |
| add_rvalue_reference_test.test | RUN | 0.412720 | 1.447773 | 3.823115 | 0.001827 | 0.002012 | 0.001980 |
| add_reference_test.test | RUN | 0.408683 | 1.407157 | 3.775596 | 0.001517 | 0.002036 | 0.002097 |
| add_pointer_test.test | RUN | 0.259110 | 0.770554 | 1.942958 | 0.001754 | 0.001944 | 0.002016 |
| add_lvalue_reference_test.test | RUN | 0.412036 | 1.369371 | 3.781016 | 0.001846 | 0.001812 | 0.001797 |
| add_cv_test.test | RUN | 0.397033 | 1.405755 | 3.501927 | 0.001720 | 0.001734 | 0.001633 |
| add_const_test.test | RUN | 0.390410 | 1.269193 | 3.503357 | 0.002018 | 0.001938 | 0.001716 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.147916 | 0.333079 | 0.532456 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.140984 | 0.338409 | 0.517449 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.144147 | 0.309198 | 0.524998 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.144279 | 0.319188 | 0.539335 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.143379 | 0.320011 | 0.508870 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.144114 | 0.319661 | 0.509611 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.143135 | 0.320794 | 0.479887 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.142949 | 0.317495 | 0.488054 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.142698 | 0.314239 | 0.504724 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.145545 | 0.315742 | 0.492027 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.141451 | 0.316440 | 0.471999 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.141913 | 0.317958 | 0.499344 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.143949 | 0.325082 | 0.504051 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.140902 | 0.310047 | 0.511737 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.141883 | 0.318154 | 0.497039 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.142544 | 0.311377 | 0.501137 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.145738 | 0.316994 | 0.503623 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.144586 | 0.333442 | 0.500167 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.139204 | 0.324777 | 0.508955 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.141268 | 0.317699 | 0.491461 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.143951 | 0.315870 | 0.509573 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.143708 | 0.315310 | 0.511356 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.232244 | 0.730812 | 1.444144 | 0.001807 | 0.001718 | 0.002187 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.219863 | 0.706133 | 1.438143 | 0.001754 | 0.001800 | 0.001624 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.227035 | 0.705652 | 1.403041 | 0.001378 | 0.001524 | 0.001313 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.222544 | 0.693968 | 1.375966 | 0.001477 | 0.001473 | 0.001398 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.133195 | 0.479310 | 0.847905 | 0.001537 | 0.001476 | 0.001455 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.999×, 0.992× | 0.998× |
| clang | 1.020× | 1.019×, 1.021× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001416s | 0.001411s | 0.001399s | byte equality observed |
| add_cv_test.test | 10 | 0.001435s | 0.001406s | 0.001416s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001430s | 0.001408s | 0.001431s | byte equality observed |
| add_pointer_test.test | 10 | 0.001429s | 0.001392s | 0.001427s | byte equality observed |
| add_reference_test.test | 10 | 0.001425s | 0.001382s | 0.001455s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001429s | 0.001391s | 0.001434s | byte equality observed |
| add_volatile_test.test | 10 | 0.001409s | 0.001412s | 0.001448s | byte equality observed |
| aligned_storage_a2_test.test | 9 | 0.001564s | 0.001537s | 0.001583s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001427s | 0.001393s | 0.001444s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001541s | 0.001545s | 0.001534s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001415s | 0.001385s | 0.001406s | byte equality observed |
| alignment_of_test.test | 10 | 0.001430s | 0.001416s | 0.001427s | byte equality observed |
| common_type_2_test.test | 10 | 0.001411s | 0.001427s | 0.001421s | byte equality observed |
| common_type_3_test.test | 10 | 0.001406s | 0.001402s | 0.001404s | byte equality observed |
| common_type_4_test.test | 10 | 0.001408s | 0.001394s | 0.001425s | byte equality observed |
| common_type_5_test.test | 10 | 0.001419s | 0.001406s | 0.001411s | byte equality observed |
| common_type_6_test.test | 10 | 0.001394s | 0.001382s | 0.001429s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001426s | 0.001397s | 0.001447s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001432s | 0.001424s | 0.001430s | byte equality observed |
| common_type_test.test | 10 | 0.001402s | 0.001406s | 0.001406s | byte equality observed |
| conditional_test.test | 10 | 0.001399s | 0.001401s | 0.001430s | byte equality observed |
| conjunction_test.test | 10 | 0.001392s | 0.001399s | 0.001433s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001398s | 0.001418s | 0.001447s | byte equality observed |
| copy_cv_test.test | 10 | 0.001400s | 0.001420s | 0.001405s | byte equality observed |
| copy_reference_test.test | 10 | 0.001412s | 0.001430s | 0.001406s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001418s | 0.001416s | 0.001384s | byte equality observed |
| decay_test.test | 10 | 0.001413s | 0.001399s | 0.001426s | byte equality observed |
| detected_or_test.test | 10 | 0.001396s | 0.001404s | 0.001402s | byte equality observed |
| detected_test.test | 10 | 0.001419s | 0.001413s | 0.001425s | byte equality observed |
| disjunction_test.test | 10 | 0.001418s | 0.001419s | 0.001433s | byte equality observed |
| enable_if_test.test | 10 | 0.001403s | 0.001414s | 0.001399s | byte equality observed |
| extent_test.test | 10 | 0.001372s | 0.001404s | 0.001391s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001388s | 0.001414s | 0.001413s | byte equality observed |
| function_traits_test.test | 10 | 0.001382s | 0.001407s | 0.001406s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001399s | 0.001406s | 0.001430s | byte equality observed |
| has_binary_classes1_test.test | 9 | 0.001414s | 0.001425s | 0.001407s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001394s | 0.001415s | 0.001413s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001401s | 0.001434s | 0.001429s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001406s | 0.001394s | 0.001438s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001414s | 0.001399s | 0.001408s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001425s | 0.001400s | 0.001391s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001408s | 0.001416s | 0.001396s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001420s | 0.001389s | 0.001437s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001408s | 0.001383s | 0.001387s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001413s | 0.001389s | 0.001426s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001416s | 0.001390s | 0.001400s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001399s | 0.001379s | 0.001395s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001420s | 0.001403s | 0.001394s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001389s | 0.001403s | 0.001415s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001413s | 0.001385s | 0.001394s | byte equality observed |
| has_complement_test.test | 10 | 0.001406s | 0.001357s | 0.001392s | byte equality observed |
| has_dereference_test.test | 10 | 0.001409s | 0.001437s | 0.001410s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001412s | 0.001396s | 0.001418s | byte equality observed |
| has_divides_test.test | 10 | 0.001426s | 0.001413s | 0.001402s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001404s | 0.001379s | 0.001430s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001391s | 0.001400s | 0.001429s | byte equality observed |
| has_greater_test.test | 10 | 0.001424s | 0.001401s | 0.001391s | byte equality observed |
| has_left_shift_assign_test.test | 8 | 0.001442s | 0.001421s | 0.001436s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001393s | 0.001390s | 0.001419s | byte equality observed |
| has_less_equal_test.test | 7 | 0.001418s | 0.001405s | 0.001417s | byte equality observed |
| has_less_test.test | 10 | 0.001426s | 0.001396s | 0.001412s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001406s | 0.001392s | 0.001424s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001406s | 0.001380s | 0.001389s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001384s | 0.001426s | 0.001427s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001422s | 0.001407s | 0.001417s | byte equality observed |
| has_minus_test.test | 10 | 0.001393s | 0.001386s | 0.001395s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001401s | 0.001386s | 0.001389s | byte equality observed |
| has_modulus_test.test | 10 | 0.001393s | 0.001389s | 0.001409s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001412s | 0.001416s | 0.001430s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001408s | 0.001404s | 0.001404s | byte equality observed |
| has_negate_test.test | 8 | 0.001423s | 0.001388s | 0.001404s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001418s | 0.001398s | 0.001348s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001403s | 0.001386s | 0.001396s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001413s | 0.001394s | 0.001402s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001387s | 0.001404s | 0.001402s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001403s | 0.001410s | 0.001380s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001406s | 0.001383s | 0.001404s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001388s | 0.001398s | 0.001409s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001406s | 0.001413s | 0.001409s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001395s | 0.001407s | 0.001391s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001403s | 0.001417s | 0.001426s | byte equality observed |
| has_plus_test.test | 10 | 0.001423s | 0.001388s | 0.001427s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001425s | 0.001424s | 0.001400s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001423s | 0.001400s | 0.001398s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001399s | 0.001418s | 0.001411s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001408s | 0.001380s | 0.001376s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001403s | 0.001401s | 0.001384s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001393s | 0.001388s | 0.001403s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001416s | 0.001403s | 0.001392s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001382s | 0.001367s | 0.001425s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001422s | 0.001393s | 0.001429s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001396s | 0.001423s | 0.001409s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001403s | 0.001411s | 0.001381s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001429s | 0.001425s | 0.001389s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001426s | 0.001401s | 0.001421s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001420s | 0.001382s | 0.001410s | byte equality observed |
| has_trivial_assign_test.test | 9 | 0.001509s | 0.001528s | 0.001479s | byte equality observed |
| has_trivial_constr_test.test | 7 | 0.001467s | 0.001483s | 0.001489s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001493s | 0.001482s | 0.001525s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001429s | 0.001424s | 0.001410s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001421s | 0.001384s | 0.001382s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001449s | 0.001405s | 0.001404s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001414s | 0.001425s | 0.001405s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001422s | 0.001410s | 0.001384s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001420s | 0.001417s | 0.001398s | byte equality observed |
| integral_constant_test.test | 10 | 0.000648s | 0.000634s | 0.001393s | byte equality observed |
| is_abstract_test.test | 10 | 0.001420s | 0.001424s | 0.001411s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001425s | 0.001414s | 0.001423s | byte equality observed |
| is_array_test.test | 10 | 0.001397s | 0.001405s | 0.001429s | byte equality observed |
| is_assignable_test.test | 10 | 0.001429s | 0.001434s | 0.001398s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001434s | 0.001395s | 0.001392s | byte equality observed |
| is_base_of_test.test | 10 | 0.001421s | 0.001408s | 0.001415s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001413s | 0.001389s | 0.001413s | byte equality observed |
| is_class_test.test | 10 | 0.001421s | 0.001405s | 0.001422s | byte equality observed |
| is_complete_test.test | 10 | 0.001412s | 0.001395s | 0.001394s | byte equality observed |
| is_complex_test.test | 10 | 0.001397s | 0.001394s | 0.001417s | byte equality observed |
| is_compound_test.test | 10 | 0.001401s | 0.001418s | 0.001409s | byte equality observed |
| is_const_test.test | 10 | 0.001430s | 0.001390s | 0.001419s | byte equality observed |
| is_constructible_test.test | 10 | 0.001403s | 0.001386s | 0.001415s | byte equality observed |
| is_convertible_test.test | 10 | 0.001408s | 0.001377s | 0.001402s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001407s | 0.001414s | 0.001394s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001426s | 0.001371s | 0.001428s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001421s | 0.001382s | 0.001428s | byte equality observed |
| is_destructible_test.test | 10 | 0.001419s | 0.001410s | 0.001419s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001410s | 0.001385s | 0.001420s | byte equality observed |
| is_detected_test.test | 10 | 0.001415s | 0.001409s | 0.001433s | byte equality observed |
| is_empty_test.test | 10 | 0.001410s | 0.001402s | 0.001436s | byte equality observed |
| is_enum_test.test | 10 | 0.001409s | 0.001406s | 0.001416s | byte equality observed |
| is_final_test.test | 10 | 0.001425s | 0.001421s | 0.001413s | byte equality observed |
| is_float_test.test | 10 | 0.001421s | 0.001391s | 0.001398s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001417s | 0.001373s | 0.001407s | byte equality observed |
| is_function_test.test | 10 | 0.001417s | 0.001390s | 0.001394s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001418s | 0.001383s | 0.001402s | byte equality observed |
| is_integral_test.test | 9 | 0.001401s | 0.001405s | 0.001423s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001408s | 0.001378s | 0.001400s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001445s | 0.001412s | 0.001399s | byte equality observed |
| is_member_func_test.test | 10 | 0.001419s | 0.001381s | 0.001427s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001433s | 0.001406s | 0.001404s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001414s | 0.001397s | 0.001454s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001392s | 0.001419s | 0.001440s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001413s | 0.001390s | 0.001411s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001397s | 0.001394s | 0.001427s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001409s | 0.001396s | 0.001398s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 9 | 0.001405s | 0.001387s | 0.001386s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001411s | 0.001368s | 0.001421s | byte equality observed |
| is_object_test.test | 9 | 0.001410s | 0.001393s | 0.001411s | byte equality observed |
| is_pod_test.test | 10 | 0.001408s | 0.001398s | 0.001418s | byte equality observed |
| is_pointer_test.test | 10 | 0.001421s | 0.001382s | 0.001456s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001437s | 0.001404s | 0.001409s | byte equality observed |
| is_reference_test.test | 10 | 0.001395s | 0.001408s | 0.001440s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001389s | 0.001392s | 0.001467s | byte equality observed |
| is_same_test.test | 10 | 0.001439s | 0.001398s | 0.001413s | byte equality observed |
| is_scalar_test.test | 10 | 0.001384s | 0.001420s | 0.001431s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001416s | 0.001385s | 0.001425s | byte equality observed |
| is_signed_test.test | 10 | 0.001404s | 0.001424s | 0.001424s | byte equality observed |
| is_stateless_test.test | 10 | 0.001425s | 0.001404s | 0.001406s | byte equality observed |
| is_swappable_test.test | 10 | 0.001395s | 0.001406s | 0.001429s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001444s | 0.001418s | 0.001452s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001407s | 0.001422s | 0.001413s | byte equality observed |
| is_union_test.test | 10 | 0.001398s | 0.001428s | 0.001416s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001414s | 0.001401s | 0.001443s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001425s | 0.001375s | 0.001400s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001412s | 0.001420s | 0.001419s | byte equality observed |
| is_void_test.test | 10 | 0.001400s | 0.001428s | 0.001423s | byte equality observed |
| is_volatile_test.test | 10 | 0.001420s | 0.001372s | 0.001420s | byte equality observed |
| make_signed_test.test | 10 | 0.001413s | 0.001400s | 0.001401s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001415s | 0.001387s | 0.001412s | byte equality observed |
| make_void_test.test | 10 | 0.001428s | 0.001409s | 0.001406s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000661s | 0.000636s | 0.001403s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000659s | 0.000667s | 0.001429s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000655s | 0.000659s | 0.001398s | byte equality observed |
| negation_test.test | 10 | 0.001471s | 0.001444s | 0.001402s | byte equality observed |
| promote_basic_test.test | 10 | 0.000654s | 0.000666s | 0.001399s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000665s | 0.000650s | 0.001372s | byte equality observed |
| promote_enum_test.test | 10 | 0.000654s | 0.000651s | 0.001423s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000664s | 0.000644s | 0.001412s | byte equality observed |
| rank_test.test | 10 | 0.001446s | 0.001418s | 0.001377s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001437s | 0.001389s | 0.001436s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001431s | 0.001414s | 0.001403s | byte equality observed |
| remove_const_test.test | 10 | 0.001427s | 0.001411s | 0.001401s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001400s | 0.001390s | 0.001393s | byte equality observed |
| remove_cv_test.test | 10 | 0.001437s | 0.001415s | 0.001416s | byte equality observed |
| remove_extent_test.test | 10 | 0.001412s | 0.001409s | 0.001426s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001438s | 0.001393s | 0.001405s | byte equality observed |
| remove_reference_test.test | 10 | 0.001406s | 0.001404s | 0.001427s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001414s | 0.001402s | 0.001377s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001413s | 0.001385s | 0.001411s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001434s | 0.001422s | 0.001391s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001412s | 0.001404s | 0.001416s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001454s | 0.001383s | 0.001412s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001417s | 0.001398s | 0.001426s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001404s | 0.001383s | 0.001403s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001419s | 0.001436s | 0.001394s | byte equality observed |
| type_identity_test.test | 10 | 0.001445s | 0.001415s | 0.001444s | byte equality observed |
| type_traits_test.test | 10 | 0.000662s | 0.000645s | 0.001379s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001563s | 0.001559s | 0.001533s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
