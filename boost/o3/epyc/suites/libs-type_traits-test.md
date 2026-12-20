# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.167177 | 0.451381 | 0.786335 | 0.001806 | 0.002071 | 0.002262 |
| type_traits_test.test | RUN | 0.237837 | 0.475154 | 0.787218 | 0.000795 | 0.000882 | 0.001908 |
| type_identity_test.test | RUN | 0.476859 | 1.765953 | 4.531139 | 0.001879 | 0.001892 | 0.001911 |
| tricky_rvalue_test.test | RUN | 0.155314 | 0.358590 | 0.605128 | 0.001940 | 0.001754 | 0.001623 |
| tricky_partial_spec_test.test | RUN | 0.185876 | 0.524805 | 1.023242 | 0.001772 | 0.001894 | 0.002168 |
| tricky_is_enum_test.test | RUN | 0.152349 | 0.350085 | 0.555624 | 0.001737 | 0.001832 | 0.002021 |
| tricky_incomplete_type_test.test | RUN | 0.244248 | 0.546746 | 0.953039 | 0.001816 | 0.001776 | 0.001967 |
| tricky_function_type_test.test | RUN | 0.206075 | 0.554218 | 1.082845 | 0.001940 | 0.001798 | 0.001744 |
| tricky_add_pointer_test.test | RUN | 0.308179 | 1.052373 | 2.513702 | 0.001958 | 0.002064 | 0.001946 |
| tricky_abstract_type_test.test | RUN | 0.155736 | 0.361242 | 0.590309 | 0.001860 | 0.001882 | 0.001767 |
| remove_volatile_test.test | RUN | 0.409958 | 1.473726 | 3.950071 | 0.001920 | 0.001822 | 0.001942 |
| remove_reference_test.test | RUN | 0.439715 | 1.501477 | 4.114786 | 0.001866 | 0.001795 | 0.001996 |
| remove_pointer_test.test | RUN | 0.462089 | 1.574492 | 4.290228 | 0.001930 | 0.002018 | 0.001903 |
| remove_extent_test.test | RUN | 0.456129 | 1.553401 | 4.122694 | 0.001930 | 0.001987 | 0.001982 |
| remove_cv_test.test | RUN | 0.457696 | 1.578996 | 4.142390 | 0.001961 | 0.001867 | 0.001948 |
| remove_cv_ref_test.test | RUN | 0.939024 | 3.662476 | 10.158270 | 0.001760 | 0.001741 | 0.001765 |
| remove_const_test.test | RUN | 0.425628 | 1.402615 | 3.964300 | 0.001810 | 0.001976 | 0.001954 |
| remove_bounds_test.test | RUN | 0.447674 | 1.561237 | 4.223872 | 0.001867 | 0.001656 | 0.002104 |
| remove_all_extents_test.test | RUN | 0.426534 | 1.504712 | 4.044487 | 0.001774 | 0.001842 | 0.001426 |
| rank_test.test | RUN | 0.150325 | 0.354965 | 0.616373 | 0.001788 | 0.001843 | 0.002104 |
| promote_mpl_test.test | RUN | 0.125580 | 0.310565 | 0.418080 | 0.000866 | 0.000898 | 0.002057 |
| promote_enum_test.test | RUN | 0.030584 | 0.073800 | 0.105362 | 0.000832 | 0.000992 | 0.002033 |
| promote_enum_msvc_bug_test.test | RUN | 0.028422 | 0.065170 | 0.076132 | 0.000705 | 0.000845 | 0.001816 |
| promote_basic_test.test | RUN | 0.032950 | 0.092117 | 0.108802 | 0.000723 | 0.000898 | 0.001994 |
| negation_test.test | RUN | 0.152455 | 0.335695 | 0.550088 | 0.001705 | 0.001724 | 0.002020 |
| mpl_interop_test3.test | RUN | 0.120527 | 0.299321 | 0.378569 | 0.000680 | 0.000723 | 0.001937 |
| mpl_interop_test2.test | RUN | 0.043436 | 0.083494 | 0.090179 | 0.000716 | 0.000720 | 0.001494 |
| mpl_interop_test1.test | RUN | 0.023869 | 0.060178 | 0.058797 | 0.000708 | 0.000770 | 0.001967 |
| make_void_test.test | RUN | 0.158697 | 0.364009 | 0.634500 | 0.001794 | 0.002006 | 0.002004 |
| make_unsigned_test.test | RUN | 0.183805 | 0.498582 | 0.860860 | 0.001563 | 0.001775 | 0.001746 |
| make_signed_test.test | RUN | 0.182815 | 0.485254 | 0.881434 | 0.001754 | 0.001687 | 0.001970 |
| is_volatile_test.test | RUN | 0.164595 | 0.423051 | 0.685650 | 0.001359 | 0.001921 | 0.001992 |
| is_void_test.test | RUN | 0.157270 | 0.381307 | 0.633416 | 0.001780 | 0.001902 | 0.001936 |
| is_virtual_base_of_test.test | RUN | 0.186688 | 0.490389 | 0.897642 | 0.001885 | 0.001713 | 0.001794 |
| is_unsigned_test.test | RUN | 0.161101 | 0.399678 | 0.652001 | 0.001746 | 0.001806 | 0.001949 |
| is_unscoped_enum_test.test | RUN | 0.153981 | 0.350237 | 0.569224 | 0.001575 | 0.001759 | 0.001607 |
| is_union_test.test | RUN | 0.174793 | 0.448960 | 0.822907 | 0.001710 | 0.001892 | 0.002075 |
| is_unbounded_array_test.test | RUN | 0.158742 | 0.387175 | 0.635572 | 0.001748 | 0.002016 | 0.001956 |
| is_trivially_copyable_test.test | RUN | 0.258266 | 0.810441 | 1.671380 | 0.001620 | 0.002129 | 0.001967 |
| is_swappable_test.test | RUN | 0.213929 | 0.615260 | 1.210264 | 0.001788 | 0.001941 | 0.001940 |
| is_stateless_test.test | RUN | 0.243479 | 0.691846 | 1.390002 | 0.001691 | 0.001752 | 0.001963 |
| is_signed_test.test | RUN | 0.166380 | 0.383390 | 0.699810 | 0.001860 | 0.001940 | 0.001770 |
| is_scoped_enum_test.test | RUN | 0.158828 | 0.349718 | 0.525998 | 0.001737 | 0.001940 | 0.001548 |
| is_scalar_test.test | RUN | 0.210780 | 0.650951 | 1.258898 | 0.001703 | 0.001854 | 0.001692 |
| is_same_test.test | RUN | 0.155849 | 0.378499 | 0.648704 | 0.001910 | 0.001738 | 0.002100 |
| is_rvalue_reference_test.test | RUN | 0.166166 | 0.419132 | 0.739632 | 0.001700 | 0.001917 | 0.001840 |
| is_reference_test.test | RUN | 0.166557 | 0.423516 | 0.786449 | 0.001692 | 0.002060 | 0.001800 |
| is_polymorphic_test.test | RUN | 0.169900 | 0.451012 | 0.779895 | 0.002004 | 0.001850 | 0.001952 |
| is_pointer_test.test | RUN | 0.168353 | 0.448282 | 0.806616 | 0.001740 | 0.001886 | 0.001888 |
| is_pod_test.test | RUN | 0.231637 | 0.739528 | 1.421400 | 0.001811 | 0.002112 | 0.002026 |
| is_object_test.test | RUN | 0.160765 | 0.371114 | 0.604687 | 0.001736 | 0.001869 | 0.001978 |
| is_nothrow_swappable_test.test | RUN | 0.231659 | 0.657884 | 1.362776 | 0.001926 | 0.001940 | 0.002076 |
| is_nothrow_move_constructible_test.test | RUN | 0.222972 | 0.707941 | 1.387478 | 0.001754 | 0.001836 | 0.001631 |
| is_nothrow_move_assignable_test.test | RUN | 0.220656 | 0.702739 | 1.379919 | 0.001666 | 0.001728 | 0.002033 |
| is_noncopyable_test.test | RUN | 0.158951 | 0.362353 | 0.643219 | 0.001700 | 0.001865 | 0.001732 |
| is_member_pointer_test.test | RUN | 0.159778 | 0.384067 | 0.600634 | 0.001927 | 0.002184 | 0.001963 |
| is_member_obj_test.test | RUN | 0.158350 | 0.389918 | 0.656256 | 0.001909 | 0.001745 | 0.002060 |
| is_member_func_test.test | RUN | 0.159584 | 0.407948 | 0.668266 | 0.001506 | 0.001837 | 0.001790 |
| is_lvalue_reference_test.test | RUN | 0.162369 | 0.452268 | 0.762261 | 0.001666 | 0.001906 | 0.002011 |
| is_list_constructible_test.test | RUN | 0.189261 | 0.502862 | 0.808297 | 0.001942 | 0.001912 | 0.002067 |
| is_integral_test.test | RUN | 0.203975 | 0.608707 | 1.201818 | 0.001719 | 0.001850 | 0.001829 |
| is_fundamental_test.test | RUN | 0.207756 | 0.623539 | 1.171848 | 0.001654 | 0.002078 | 0.001796 |
| is_function_test.test | RUN | 0.165603 | 0.412965 | 0.702382 | 0.001486 | 0.001942 | 0.001981 |
| is_floating_point_test.test | RUN | 0.170187 | 0.432846 | 0.762279 | 0.001812 | 0.001955 | 0.001952 |
| is_float_test.test | RUN | 0.166759 | 0.433767 | 0.752649 | 0.001746 | 0.001862 | 0.002010 |
| is_final_test.test | RUN | 0.165848 | 0.435114 | 0.768369 | 0.001731 | 0.001957 | 0.002012 |
| is_enum_test.test | RUN | 0.157328 | 0.376276 | 0.573766 | 0.001656 | 0.001686 | 0.001878 |
| is_empty_test.test | RUN | 0.170159 | 0.409734 | 0.656540 | 0.001766 | 0.001822 | 0.001930 |
| is_detected_test.test | RUN | 0.152491 | 0.353157 | 0.508676 | 0.001835 | 0.001794 | 0.001934 |
| is_detected_exact_test.test | RUN | 0.153528 | 0.346073 | 0.515590 | 0.001714 | 0.001972 | 0.002066 |
| is_destructible_test.test | RUN | 0.222058 | 0.689943 | 1.391057 | 0.001845 | 0.002020 | 0.002008 |
| is_default_constr_test.test | RUN | 0.221035 | 0.690413 | 1.389781 | 0.001831 | 0.001979 | 0.002056 |
| is_copy_constructible_test.test | RUN | 0.235519 | 0.738704 | 1.517100 | 0.001872 | 0.001982 | 0.001978 |
| is_copy_assignable_test.test | RUN | 0.233360 | 0.718619 | 1.491168 | 0.001783 | 0.001835 | 0.001995 |
| is_convertible_test.test | RUN | 0.225942 | 0.643591 | 1.215781 | 0.001862 | 0.002051 | 0.001867 |
| is_constructible_test.test | RUN | 0.185703 | 0.478884 | 0.841545 | 0.001680 | 0.001868 | 0.002004 |
| is_const_test.test | RUN | 0.160480 | 0.417207 | 0.720645 | 0.001553 | 0.001686 | 0.001535 |
| is_compound_test.test | RUN | 0.151714 | 0.339303 | 0.551419 | 0.001896 | 0.001860 | 0.001529 |
| is_complex_test.test | RUN | 0.193958 | 0.458005 | 0.820543 | 0.001849 | 0.002034 | 0.001931 |
| is_complete_test.test | RUN | 0.180919 | 0.478108 | 0.894276 | 0.001858 | 0.001834 | 0.001820 |
| is_class_test.test | RUN | 0.167480 | 0.421829 | 0.767450 | 0.001604 | 0.001802 | 0.001620 |
| is_bounded_array_test.test | RUN | 0.159056 | 0.376475 | 0.655289 | 0.001728 | 0.001776 | 0.001640 |
| is_base_of_test.test | RUN | 0.166038 | 0.414963 | 0.741517 | 0.001950 | 0.002124 | 0.001841 |
| is_base_and_derived_test.test | RUN | 0.163650 | 0.415129 | 0.725687 | 0.001617 | 0.002005 | 0.001917 |
| is_assignable_test.test | RUN | 0.196549 | 0.595511 | 1.127710 | 0.001646 | 0.001968 | 0.001842 |
| is_array_test.test | RUN | 0.157346 | 0.399075 | 0.696013 | 0.001719 | 0.001819 | 0.001752 |
| is_arithmetic_test.test | RUN | 0.202037 | 0.600957 | 1.194831 | 0.001932 | 0.002069 | 0.002032 |
| is_abstract_test.test | RUN | 0.384987 | 1.617083 | 3.934241 | 0.001885 | 0.001866 | 0.001865 |
| integral_constant_test.test | RUN | 0.020721 | 0.061920 | 0.062634 | 0.000881 | 0.000899 | 0.001537 |
| has_virtual_destructor_test.test | RUN | 0.174232 | 0.460407 | 0.852117 | 0.001952 | 0.002041 | 0.002058 |
| has_unary_plus_test.test | RUN | 0.348322 | 1.830601 | 2.970813 | 0.001879 | 0.001754 | 0.002085 |
| has_unary_minus_test.test | RUN | 0.341329 | 1.829681 | 2.911805 | 0.001780 | 0.002136 | 0.002064 |
| has_trivial_move_constructor_test.test | RUN | 0.238428 | 0.710729 | 1.473640 | 0.002052 | 0.001971 | 0.001909 |
| has_trivial_move_assign_test.test | RUN | 0.230091 | 0.706911 | 1.393190 | 0.001993 | 0.001960 | 0.002047 |
| has_trivial_destructor_test.test | RUN | 0.236830 | 0.726037 | 1.465448 | 0.001695 | 0.002016 | 0.001879 |
| has_trivial_copy_test.test | RUN | 0.240798 | 0.749354 | 1.485516 | 0.002146 | 0.002221 | 0.002131 |
| has_trivial_constr_test.test | RUN | 0.240947 | 0.755568 | 1.529799 | 0.001841 | 0.001901 | 0.002158 |
| has_trivial_assign_test.test | RUN | 0.239840 | 0.743846 | 1.486352 | 0.002030 | 0.002096 | 0.002070 |
| has_right_shift_test.test | RUN | 0.368202 | 1.412157 | 3.127622 | 0.001897 | 0.001869 | 0.001872 |
| has_right_shift_assign_test.test | RUN | 0.358750 | 1.328191 | 2.936611 | 0.001895 | 0.002083 | 0.002010 |
| has_prefix_classes3_test.test | RUN | 0.253300 | 0.769228 | 1.598365 | 0.001852 | 0.001823 | 0.002118 |
| has_prefix_classes2_test.test | RUN | 0.262798 | 0.764539 | 1.581219 | 0.001764 | 0.002036 | 0.002006 |
| has_prefix_classes1_test.test | RUN | 0.253334 | 0.764880 | 1.467628 | 0.001761 | 0.002052 | 0.001958 |
| has_prefix_classes0_test.test | RUN | 0.249937 | 0.758781 | 1.544826 | 0.001951 | 0.001989 | 0.001981 |
| has_pre_increment_test.test | RUN | 0.345650 | 1.855951 | 3.017570 | 0.001648 | 0.001984 | 0.001693 |
| has_pre_decrement_test.test | RUN | 0.343356 | 1.844688 | 2.961929 | 0.001870 | 0.002058 | 0.001990 |
| has_postfix_classes3_test.test | RUN | 0.243713 | 0.764934 | 1.597698 | 0.001790 | 0.001845 | 0.001965 |
| has_postfix_classes2_test.test | RUN | 0.246609 | 0.715469 | 1.522832 | 0.001578 | 0.001728 | 0.001522 |
| has_postfix_classes1_test.test | RUN | 0.245638 | 0.793511 | 1.518535 | 0.001849 | 0.001815 | 0.002021 |
| has_postfix_classes0_test.test | RUN | 0.249089 | 0.774030 | 1.582370 | 0.001620 | 0.001864 | 0.002050 |
| has_post_increment_test.test | RUN | 0.349940 | 1.864307 | 3.026293 | 0.001738 | 0.001931 | 0.001985 |
| has_post_decrement_test.test | RUN | 0.341573 | 1.880031 | 3.027525 | 0.001885 | 0.001878 | 0.002020 |
| has_plus_test.test | RUN | 0.343497 | 1.287749 | 2.974802 | 0.002018 | 0.001882 | 0.001916 |
| has_plus_assign_test.test | RUN | 0.354932 | 1.264598 | 3.065381 | 0.001733 | 0.001607 | 0.001638 |
| has_operator_new_test.test | RUN | 0.226435 | 0.682059 | 1.340763 | 0.001865 | 0.001980 | 0.001850 |
| has_nothrow_destructor_test.test | RUN | 0.233992 | 0.735900 | 1.480083 | 0.001747 | 0.001969 | 0.002037 |
| has_nothrow_copy_test.test | RUN | 0.229635 | 0.712794 | 1.444700 | 0.001804 | 0.001841 | 0.001808 |
| has_nothrow_constr_test.test | RUN | 0.227493 | 0.679647 | 1.436716 | 0.001705 | 0.001640 | 0.001905 |
| has_nothrow_assign_test.test | RUN | 0.218201 | 0.693557 | 1.403636 | 0.001935 | 0.001944 | 0.002065 |
| has_not_equal_to_test.test | RUN | 0.359403 | 1.756144 | 3.040961 | 0.001706 | 0.001996 | 0.001944 |
| has_negate_test.test | RUN | 0.341743 | 1.290515 | 2.859957 | 0.001932 | 0.001636 | 0.001833 |
| has_multiplies_test.test | RUN | 0.341425 | 1.265196 | 2.947399 | 0.001812 | 0.001737 | 0.001942 |
| has_multiplies_assign_test.test | RUN | 0.349375 | 1.311376 | 2.959549 | 0.001966 | 0.002037 | 0.001968 |
| has_modulus_test.test | RUN | 0.354369 | 1.299682 | 2.951293 | 0.002038 | 0.002175 | 0.002004 |
| has_modulus_assign_test.test | RUN | 0.343397 | 1.296704 | 3.010606 | 0.001888 | 0.001623 | 0.001924 |
| has_minus_test.test | RUN | 0.357499 | 1.288463 | 3.018677 | 0.001714 | 0.001972 | 0.002046 |
| has_minus_assign_test.test | RUN | 0.353519 | 1.324546 | 3.031727 | 0.002012 | 0.002010 | 0.001493 |
| has_logical_or_test.test | RUN | 0.354686 | 1.331525 | 3.013218 | 0.001914 | 0.001763 | 0.002010 |
| has_logical_not_test.test | RUN | 0.326865 | 1.300694 | 2.912826 | 0.002042 | 0.001868 | 0.001842 |
| has_logical_and_test.test | RUN | 0.360476 | 1.301603 | 2.991306 | 0.001989 | 0.001956 | 0.001789 |
| has_less_test.test | RUN | 0.350729 | 1.789237 | 3.014675 | 0.001962 | 0.002084 | 0.002094 |
| has_less_equal_test.test | RUN | 0.355255 | 1.740423 | 3.005146 | 0.001856 | 0.001612 | 0.001936 |
| has_left_shift_test.test | RUN | 0.390398 | 1.622790 | 3.616612 | 0.002110 | 0.001892 | 0.001964 |
| has_left_shift_assign_test.test | RUN | 0.336340 | 1.234839 | 2.993493 | 0.001753 | 0.001761 | 0.001793 |
| has_greater_test.test | RUN | 0.344052 | 1.812156 | 2.975538 | 0.001949 | 0.001783 | 0.001772 |
| has_greater_equal_test.test | RUN | 0.358279 | 1.769993 | 3.020059 | 0.001794 | 0.001684 | 0.001968 |
| has_equal_to_test.test | RUN | 0.358066 | 1.751275 | 3.023527 | 0.001636 | 0.001617 | 0.001779 |
| has_divides_test.test | RUN | 0.337114 | 1.286406 | 2.952432 | 0.001912 | 0.001848 | 0.001686 |
| has_divides_assign_test.test | RUN | 0.353545 | 1.238085 | 2.903963 | 0.001928 | 0.001822 | 0.001883 |
| has_dereference_test.test | RUN | 0.343284 | 1.209450 | 2.882452 | 0.001970 | 0.001872 | 0.001860 |
| has_complement_test.test | RUN | 0.336795 | 1.822548 | 2.975664 | 0.001930 | 0.002084 | 0.001701 |
| has_bit_xor_test.test | RUN | 0.341590 | 1.272478 | 2.932756 | 0.001700 | 0.002032 | 0.001888 |
| has_bit_xor_assign_test.test | RUN | 0.345626 | 1.324191 | 2.942280 | 0.001853 | 0.002064 | 0.001872 |
| has_bit_or_test.test | RUN | 0.348384 | 1.216750 | 2.972920 | 0.001875 | 0.002044 | 0.002009 |
| has_bit_or_assign_test.test | RUN | 0.341207 | 1.305152 | 3.035842 | 0.001585 | 0.001970 | 0.001758 |
| has_bit_and_test.test | RUN | 0.348099 | 1.316698 | 3.012300 | 0.001943 | 0.001855 | 0.001954 |
| has_bit_and_assign_test.test | RUN | 0.339726 | 1.297629 | 3.003257 | 0.001724 | 0.002024 | 0.001833 |
| has_binary_classes9_test.test | RUN | 0.376730 | 1.509542 | 3.255532 | 0.001958 | 0.002078 | 0.002078 |
| has_binary_classes8_test.test | RUN | 0.380684 | 1.559810 | 3.310663 | 0.001642 | 0.001956 | 0.001732 |
| has_binary_classes7_test.test | RUN | 0.365980 | 1.532775 | 3.247202 | 0.001940 | 0.001885 | 0.001875 |
| has_binary_classes6_test.test | RUN | 0.364231 | 1.475723 | 3.350313 | 0.001915 | 0.001974 | 0.002001 |
| has_binary_classes5_test.test | RUN | 0.367954 | 1.500672 | 3.323187 | 0.001832 | 0.002026 | 0.001966 |
| has_binary_classes4_test.test | RUN | 0.367706 | 1.545295 | 3.253662 | 0.001889 | 0.001996 | 0.001555 |
| has_binary_classes3_test.test | RUN | 0.366967 | 1.507653 | 3.263414 | 0.001694 | 0.001839 | 0.001391 |
| has_binary_classes2_test.test | RUN | 0.372417 | 1.544108 | 3.252028 | 0.001886 | 0.002012 | 0.002047 |
| has_binary_classes1_test.test | RUN | 0.376685 | 1.562475 | 3.277866 | 0.001801 | 0.001761 | 0.001920 |
| has_binary_classes0_test.test | RUN | 0.381853 | 1.562068 | 3.187911 | 0.001830 | 0.001660 | 0.001966 |
| function_traits_test.test | RUN | 0.166567 | 0.382709 | 0.730564 | 0.001737 | 0.001986 | 0.001916 |
| floating_point_promotion_test.test | RUN | 0.166235 | 0.389118 | 0.674181 | 0.001971 | 0.002081 | 0.001790 |
| extent_test.test | RUN | 0.170433 | 0.390409 | 0.698894 | 0.001697 | 0.001694 | 0.001687 |
| enable_if_test.test | RUN | 0.153612 | 0.324584 | 0.545545 | 0.001844 | 0.002130 | 0.002104 |
| disjunction_test.test | RUN | 0.150104 | 0.357333 | 0.596552 | 0.001837 | 0.002066 | 0.001682 |
| detected_test.test | RUN | 0.146112 | 0.330297 | 0.503601 | 0.001971 | 0.002022 | 0.001716 |
| detected_or_test.test | RUN | 0.147656 | 0.348157 | 0.570399 | 0.001814 | 0.001889 | 0.001893 |
| decay_test.test | RUN | 0.402426 | 1.458474 | 3.571882 | 0.001747 | 0.002020 | 0.001863 |
| cxx14_aliases_test.test | RUN | 0.242966 | 0.520760 | 0.878990 | 0.001804 | 0.001866 | 0.001783 |
| copy_reference_test.test | RUN | 0.153856 | 0.353831 | 0.592256 | 0.001755 | 0.001950 | 0.001814 |
| copy_cv_test.test | RUN | 0.155540 | 0.369840 | 0.603475 | 0.001771 | 0.001966 | 0.001798 |
| copy_cv_ref_test.test | RUN | 0.237056 | 0.647305 | 1.449862 | 0.001574 | 0.001906 | 0.002092 |
| conjunction_test.test | RUN | 0.161944 | 0.355366 | 0.567836 | 0.001826 | 0.001770 | 0.001981 |
| conditional_test.test | RUN | 0.153215 | 0.362447 | 0.540993 | 0.001725 | 0.001738 | 0.001851 |
| common_type_test.test | RUN | 0.209273 | 0.556522 | 1.109458 | 0.001887 | 0.001745 | 0.001840 |
| common_type_sfinae_test.test | RUN | 0.151062 | 0.349961 | 0.541683 | 0.001762 | 0.002059 | 0.002006 |
| common_type_sfinae2_test.test | RUN | 0.155407 | 0.355862 | 0.577267 | 0.001879 | 0.001924 | 0.001609 |
| common_type_6_test.test | RUN | 0.158165 | 0.372652 | 0.562240 | 0.001708 | 0.002014 | 0.001902 |
| common_type_5_test.test | RUN | 0.160649 | 0.364306 | 0.574163 | 0.001974 | 0.001876 | 0.001385 |
| common_type_4_test.test | RUN | 0.172081 | 0.395949 | 0.692569 | 0.001884 | 0.001858 | 0.001975 |
| common_type_3_test.test | RUN | 0.151350 | 0.344605 | 0.496891 | 0.001718 | 0.001890 | 0.001852 |
| common_type_2_test.test | RUN | 0.204363 | 0.556366 | 1.153958 | 0.001758 | 0.002026 | 0.001836 |
| alignment_of_test.test | RUN | 0.163678 | 0.432657 | 0.732604 | 0.001924 | 0.001894 | 0.001586 |
| alignment_of_a2_test.test | RUN | 0.166770 | 0.419242 | 0.713211 | 0.001909 | 0.001945 | 0.001917 |
| aligned_storage_test.test | RUN | 0.170724 | 0.424698 | 0.656949 | 0.001794 | 0.001956 | 0.002110 |
| aligned_storage_empy_test.test | RUN | 0.197497 | 0.476720 | 0.883173 | 0.001662 | 0.002182 | 0.002105 |
| aligned_storage_a2_test.test | RUN | 0.168270 | 0.406855 | 0.621244 | 0.001820 | 0.002256 | 0.002148 |
| add_volatile_test.test | RUN | 0.368595 | 1.305628 | 3.383315 | 0.001829 | 0.001691 | 0.002138 |
| add_rvalue_reference_test.test | RUN | 0.412020 | 1.425463 | 3.810089 | 0.001712 | 0.001877 | 0.002032 |
| add_reference_test.test | RUN | 0.412486 | 1.400226 | 3.731762 | 0.001685 | 0.002116 | 0.001980 |
| add_pointer_test.test | RUN | 0.264872 | 0.786884 | 1.970739 | 0.001662 | 0.001924 | 0.001981 |
| add_lvalue_reference_test.test | RUN | 0.406329 | 1.368541 | 3.752483 | 0.001500 | 0.001742 | 0.002078 |
| add_cv_test.test | RUN | 0.385966 | 1.302710 | 3.602932 | 0.001732 | 0.001774 | 0.001966 |
| add_const_test.test | RUN | 0.394044 | 1.402443 | 3.591933 | 0.001631 | 0.001767 | 0.001932 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.147893 | 0.333496 | 0.534337 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.150550 | 0.338162 | 0.539680 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.143459 | 0.309084 | 0.528254 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.142865 | 0.319688 | 0.536720 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.143438 | 0.325216 | 0.472581 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.142682 | 0.311532 | 0.527923 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.145855 | 0.323477 | 0.514148 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.144162 | 0.308946 | 0.508516 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.144039 | 0.307151 | 0.505735 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.147702 | 0.321799 | 0.500167 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.146734 | 0.318505 | 0.491071 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.147960 | 0.312922 | 0.506087 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.148131 | 0.319139 | 0.509594 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.145847 | 0.329857 | 0.513239 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.146892 | 0.326645 | 0.507216 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.143459 | 0.316199 | 0.502997 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.144301 | 0.319345 | 0.499098 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.145964 | 0.330131 | 0.520473 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.147395 | 0.324318 | 0.504194 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.143668 | 0.321247 | 0.502303 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.145693 | 0.313380 | 0.518829 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.150627 | 0.325119 | 0.519730 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.239069 | 0.720607 | 1.474007 | 0.001698 | 0.001854 | 0.001879 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.221950 | 0.700803 | 1.415835 | 0.001862 | 0.001956 | 0.001784 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.226414 | 0.699563 | 1.450680 | 0.001611 | 0.001722 | 0.001342 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.234628 | 0.705789 | 1.402545 | 0.001355 | 0.001468 | 0.001423 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.128439 | 0.463281 | 0.828164 | 0.001498 | 0.001334 | 0.001326 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.997×, 1.001× | 1.001× |
| clang | 1.023× | 1.024×, 1.022× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001457s | 0.001409s | 0.001431s | byte equality observed |
| add_cv_test.test | 10 | 0.001425s | 0.001416s | 0.001420s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001464s | 0.001416s | 0.001409s | byte equality observed |
| add_pointer_test.test | 9 | 0.001409s | 0.001432s | 0.001381s | byte equality observed |
| add_reference_test.test | 10 | 0.001426s | 0.001418s | 0.001425s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001444s | 0.001436s | 0.001428s | byte equality observed |
| add_volatile_test.test | 10 | 0.001411s | 0.001419s | 0.001441s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001585s | 0.001562s | 0.001559s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001439s | 0.001414s | 0.001407s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001589s | 0.001552s | 0.001575s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001432s | 0.001431s | 0.001428s | byte equality observed |
| alignment_of_test.test | 10 | 0.001453s | 0.001436s | 0.001404s | byte equality observed |
| common_type_2_test.test | 10 | 0.001409s | 0.001418s | 0.001402s | byte equality observed |
| common_type_3_test.test | 10 | 0.001406s | 0.001415s | 0.001418s | byte equality observed |
| common_type_4_test.test | 10 | 0.001429s | 0.001428s | 0.001414s | byte equality observed |
| common_type_5_test.test | 10 | 0.001399s | 0.001402s | 0.001424s | byte equality observed |
| common_type_6_test.test | 10 | 0.001420s | 0.001418s | 0.001418s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001400s | 0.001410s | 0.001405s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001404s | 0.001403s | 0.001422s | byte equality observed |
| common_type_test.test | 10 | 0.001410s | 0.001399s | 0.001404s | byte equality observed |
| conditional_test.test | 10 | 0.001430s | 0.001399s | 0.001416s | byte equality observed |
| conjunction_test.test | 10 | 0.001394s | 0.001420s | 0.001402s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001407s | 0.001421s | 0.001379s | byte equality observed |
| copy_cv_test.test | 10 | 0.001404s | 0.001418s | 0.001377s | byte equality observed |
| copy_reference_test.test | 10 | 0.001402s | 0.001405s | 0.001391s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001413s | 0.001395s | 0.001396s | byte equality observed |
| decay_test.test | 10 | 0.001417s | 0.001397s | 0.001433s | byte equality observed |
| detected_or_test.test | 10 | 0.001392s | 0.001404s | 0.001433s | byte equality observed |
| detected_test.test | 10 | 0.001420s | 0.001376s | 0.001401s | byte equality observed |
| disjunction_test.test | 10 | 0.001430s | 0.001391s | 0.001396s | byte equality observed |
| enable_if_test.test | 10 | 0.001410s | 0.001421s | 0.001412s | byte equality observed |
| extent_test.test | 10 | 0.001419s | 0.001398s | 0.001413s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001398s | 0.001417s | 0.001391s | byte equality observed |
| function_traits_test.test | 10 | 0.001401s | 0.001406s | 0.001417s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001408s | 0.001401s | 0.001418s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001408s | 0.001443s | 0.001421s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001394s | 0.001419s | 0.001412s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001395s | 0.001424s | 0.001416s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001393s | 0.001414s | 0.001432s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001397s | 0.001402s | 0.001428s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001411s | 0.001399s | 0.001423s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001429s | 0.001398s | 0.001412s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001416s | 0.001405s | 0.001397s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001412s | 0.001396s | 0.001412s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001414s | 0.001413s | 0.001437s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001404s | 0.001400s | 0.001393s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001415s | 0.001432s | 0.001417s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001417s | 0.001395s | 0.001454s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001413s | 0.001434s | 0.001424s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001422s | 0.001447s | 0.001434s | byte equality observed |
| has_complement_test.test | 10 | 0.001422s | 0.001418s | 0.001426s | byte equality observed |
| has_dereference_test.test | 10 | 0.001416s | 0.001420s | 0.001414s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001414s | 0.001428s | 0.001409s | byte equality observed |
| has_divides_test.test | 10 | 0.001377s | 0.001378s | 0.001411s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001420s | 0.001408s | 0.001411s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001413s | 0.001413s | 0.001421s | byte equality observed |
| has_greater_test.test | 10 | 0.001401s | 0.001424s | 0.001436s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001419s | 0.001436s | 0.001401s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001422s | 0.001412s | 0.001409s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001418s | 0.001413s | 0.001429s | byte equality observed |
| has_less_test.test | 10 | 0.001420s | 0.001390s | 0.001379s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001396s | 0.001417s | 0.001429s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001419s | 0.001396s | 0.001384s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001424s | 0.001443s | 0.001398s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001423s | 0.001405s | 0.001423s | byte equality observed |
| has_minus_test.test | 10 | 0.001407s | 0.001413s | 0.001413s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001413s | 0.001415s | 0.001392s | byte equality observed |
| has_modulus_test.test | 10 | 0.001429s | 0.001411s | 0.001404s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001425s | 0.001415s | 0.001421s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001426s | 0.001404s | 0.001431s | byte equality observed |
| has_negate_test.test | 10 | 0.001414s | 0.001393s | 0.001436s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001421s | 0.001404s | 0.001399s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001414s | 0.001407s | 0.001398s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001391s | 0.001389s | 0.001394s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001429s | 0.001403s | 0.001411s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001427s | 0.001409s | 0.001391s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001419s | 0.001432s | 0.001421s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001386s | 0.001418s | 0.001414s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001408s | 0.001416s | 0.001389s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001427s | 0.001369s | 0.001445s | byte equality observed |
| has_plus_assign_test.test | 7 | 0.001383s | 0.001406s | 0.001411s | byte equality observed |
| has_plus_test.test | 10 | 0.001406s | 0.001397s | 0.001411s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001415s | 0.001396s | 0.001393s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001404s | 0.001387s | 0.001379s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001408s | 0.001433s | 0.001390s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001388s | 0.001393s | 0.001395s | byte equality observed |
| has_postfix_classes2_test.test | 6 | 0.001429s | 0.001401s | 0.001407s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001398s | 0.001403s | 0.001383s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001412s | 0.001407s | 0.001435s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001413s | 0.001401s | 0.001405s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001430s | 0.001432s | 0.001390s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001426s | 0.001393s | 0.001394s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001390s | 0.001396s | 0.001410s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001409s | 0.001427s | 0.001418s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001426s | 0.001424s | 0.001379s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001442s | 0.001399s | 0.001403s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001530s | 0.001473s | 0.001478s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001460s | 0.001475s | 0.001510s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001495s | 0.001510s | 0.001559s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001437s | 0.001389s | 0.001408s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001397s | 0.001397s | 0.001379s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001410s | 0.001400s | 0.001424s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001398s | 0.001421s | 0.001409s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001441s | 0.001409s | 0.001404s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001438s | 0.001451s | 0.001399s | byte equality observed |
| integral_constant_test.test | 10 | 0.000660s | 0.000655s | 0.001415s | byte equality observed |
| is_abstract_test.test | 10 | 0.001412s | 0.001407s | 0.001402s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001415s | 0.001436s | 0.001424s | byte equality observed |
| is_array_test.test | 10 | 0.001398s | 0.001410s | 0.001436s | byte equality observed |
| is_assignable_test.test | 10 | 0.001417s | 0.001406s | 0.001406s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001426s | 0.001412s | 0.001386s | byte equality observed |
| is_base_of_test.test | 10 | 0.001396s | 0.001420s | 0.001391s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001419s | 0.001414s | 0.001400s | byte equality observed |
| is_class_test.test | 10 | 0.001425s | 0.001408s | 0.001393s | byte equality observed |
| is_complete_test.test | 10 | 0.001415s | 0.001444s | 0.001442s | byte equality observed |
| is_complex_test.test | 10 | 0.001412s | 0.001391s | 0.001386s | byte equality observed |
| is_compound_test.test | 10 | 0.001387s | 0.001427s | 0.001412s | byte equality observed |
| is_const_test.test | 10 | 0.001428s | 0.001442s | 0.001414s | byte equality observed |
| is_constructible_test.test | 10 | 0.001413s | 0.001366s | 0.001425s | byte equality observed |
| is_convertible_test.test | 10 | 0.001384s | 0.001422s | 0.001390s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001395s | 0.001434s | 0.001422s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001411s | 0.001438s | 0.001436s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001406s | 0.001427s | 0.001401s | byte equality observed |
| is_destructible_test.test | 10 | 0.001410s | 0.001414s | 0.001413s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001398s | 0.001423s | 0.001431s | byte equality observed |
| is_detected_test.test | 10 | 0.001404s | 0.001436s | 0.001404s | byte equality observed |
| is_empty_test.test | 10 | 0.001423s | 0.001417s | 0.001424s | byte equality observed |
| is_enum_test.test | 10 | 0.001390s | 0.001405s | 0.001406s | byte equality observed |
| is_final_test.test | 10 | 0.001421s | 0.001413s | 0.001416s | byte equality observed |
| is_float_test.test | 10 | 0.001449s | 0.001416s | 0.001417s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001433s | 0.001367s | 0.001416s | byte equality observed |
| is_function_test.test | 10 | 0.001410s | 0.001395s | 0.001431s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001421s | 0.001400s | 0.001432s | byte equality observed |
| is_integral_test.test | 10 | 0.001395s | 0.001417s | 0.001402s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001393s | 0.001424s | 0.001427s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001403s | 0.001415s | 0.001421s | byte equality observed |
| is_member_func_test.test | 10 | 0.001435s | 0.001400s | 0.001438s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001413s | 0.001393s | 0.001429s | byte equality observed |
| is_member_pointer_test.test | 9 | 0.001400s | 0.001409s | 0.001430s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001413s | 0.001405s | 0.001419s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001404s | 0.001404s | 0.001425s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001409s | 0.001423s | 0.001429s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001400s | 0.001402s | 0.001398s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001394s | 0.001417s | 0.001379s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001401s | 0.001441s | 0.001405s | byte equality observed |
| is_object_test.test | 10 | 0.001406s | 0.001424s | 0.001396s | byte equality observed |
| is_pod_test.test | 10 | 0.001409s | 0.001367s | 0.001389s | byte equality observed |
| is_pointer_test.test | 10 | 0.001419s | 0.001411s | 0.001455s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001404s | 0.001438s | 0.001419s | byte equality observed |
| is_reference_test.test | 10 | 0.001399s | 0.001422s | 0.001407s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001420s | 0.001424s | 0.001399s | byte equality observed |
| is_same_test.test | 10 | 0.001414s | 0.001398s | 0.001389s | byte equality observed |
| is_scalar_test.test | 10 | 0.001410s | 0.001417s | 0.001401s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001418s | 0.001426s | 0.001408s | byte equality observed |
| is_signed_test.test | 10 | 0.001420s | 0.001419s | 0.001389s | byte equality observed |
| is_stateless_test.test | 10 | 0.001440s | 0.001430s | 0.001381s | byte equality observed |
| is_swappable_test.test | 10 | 0.001402s | 0.001385s | 0.001428s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001447s | 0.001419s | 0.001493s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001417s | 0.001429s | 0.001400s | byte equality observed |
| is_union_test.test | 10 | 0.001417s | 0.001391s | 0.001401s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001419s | 0.001406s | 0.001439s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001433s | 0.001395s | 0.001421s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001430s | 0.001377s | 0.001396s | byte equality observed |
| is_void_test.test | 10 | 0.001413s | 0.001387s | 0.001386s | byte equality observed |
| is_volatile_test.test | 10 | 0.001391s | 0.001426s | 0.001411s | byte equality observed |
| make_signed_test.test | 10 | 0.001428s | 0.001390s | 0.001429s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001425s | 0.001424s | 0.001403s | byte equality observed |
| make_void_test.test | 10 | 0.001428s | 0.001467s | 0.001406s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000662s | 0.000652s | 0.001387s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000663s | 0.000656s | 0.001388s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000667s | 0.000667s | 0.001396s | byte equality observed |
| negation_test.test | 10 | 0.001465s | 0.001510s | 0.001404s | byte equality observed |
| promote_basic_test.test | 10 | 0.000648s | 0.000671s | 0.001401s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000657s | 0.000659s | 0.001387s | byte equality observed |
| promote_enum_test.test | 10 | 0.000646s | 0.000675s | 0.001415s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000647s | 0.000657s | 0.001390s | byte equality observed |
| rank_test.test | 10 | 0.001449s | 0.001428s | 0.001421s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001428s | 0.001416s | 0.001420s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001429s | 0.001466s | 0.001389s | byte equality observed |
| remove_const_test.test | 10 | 0.001413s | 0.001385s | 0.001405s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001420s | 0.001409s | 0.001426s | byte equality observed |
| remove_cv_test.test | 10 | 0.001417s | 0.001382s | 0.001428s | byte equality observed |
| remove_extent_test.test | 10 | 0.001416s | 0.001424s | 0.001386s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001417s | 0.001407s | 0.001419s | byte equality observed |
| remove_reference_test.test | 10 | 0.001403s | 0.001397s | 0.001366s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001420s | 0.001424s | 0.001432s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001415s | 0.001423s | 0.001412s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001417s | 0.001347s | 0.001387s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001399s | 0.001400s | 0.001367s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001385s | 0.001398s | 0.001417s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001405s | 0.001411s | 0.001421s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001407s | 0.001442s | 0.001416s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001388s | 0.001416s | 0.001398s | byte equality observed |
| type_identity_test.test | 10 | 0.001446s | 0.001428s | 0.001416s | byte equality observed |
| type_traits_test.test | 10 | 0.000655s | 0.000641s | 0.001427s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001585s | 0.001588s | 0.001544s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
