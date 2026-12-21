# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.184948 | 0.445519 | 0.773461 | 0.002010 | 0.002081 | 0.002241 |
| type_traits_test.test | RUN | 0.244009 | 0.470550 | 0.802832 | 0.000704 | 0.000711 | 0.001746 |
| type_identity_test.test | RUN | 0.540989 | 1.729186 | 4.525946 | 0.002060 | 0.001713 | 0.001833 |
| tricky_rvalue_test.test | RUN | 0.161913 | 0.358260 | 0.602904 | 0.001976 | 0.001920 | 0.001883 |
| tricky_partial_spec_test.test | RUN | 0.200663 | 0.520305 | 1.004875 | 0.001846 | 0.001757 | 0.001579 |
| tricky_is_enum_test.test | RUN | 0.156733 | 0.328312 | 0.553709 | 0.002063 | 0.001648 | 0.001934 |
| tricky_incomplete_type_test.test | RUN | 0.250733 | 0.532211 | 0.925979 | 0.001995 | 0.001998 | 0.001683 |
| tricky_function_type_test.test | RUN | 0.214314 | 0.555871 | 1.116260 | 0.001884 | 0.001749 | 0.001889 |
| tricky_add_pointer_test.test | RUN | 0.355940 | 1.033075 | 2.486678 | 0.002080 | 0.001990 | 0.001936 |
| tricky_abstract_type_test.test | RUN | 0.163150 | 0.347700 | 0.570904 | 0.001788 | 0.001818 | 0.001921 |
| remove_volatile_test.test | RUN | 0.470187 | 1.439282 | 3.903328 | 0.002094 | 0.001856 | 0.001868 |
| remove_reference_test.test | RUN | 0.484123 | 1.515042 | 4.069336 | 0.001795 | 0.002014 | 0.001952 |
| remove_pointer_test.test | RUN | 0.507120 | 1.605982 | 4.276738 | 0.001998 | 0.002029 | 0.001834 |
| remove_extent_test.test | RUN | 0.501375 | 1.529307 | 4.075800 | 0.001750 | 0.002000 | 0.002034 |
| remove_cv_test.test | RUN | 0.484608 | 1.544434 | 4.084100 | 0.002007 | 0.001936 | 0.001961 |
| remove_cv_ref_test.test | RUN | 1.076068 | 3.723589 | 10.232319 | 0.001706 | 0.001902 | 0.001777 |
| remove_const_test.test | RUN | 0.467255 | 1.458482 | 3.886930 | 0.002059 | 0.001950 | 0.001943 |
| remove_bounds_test.test | RUN | 0.501636 | 1.561607 | 4.079498 | 0.001869 | 0.002000 | 0.002017 |
| remove_all_extents_test.test | RUN | 0.488215 | 1.577866 | 4.135880 | 0.001897 | 0.002000 | 0.001768 |
| rank_test.test | RUN | 0.162778 | 0.346740 | 0.614206 | 0.001814 | 0.001933 | 0.002097 |
| promote_mpl_test.test | RUN | 0.125732 | 0.323551 | 0.408781 | 0.000722 | 0.000798 | 0.001720 |
| promote_enum_test.test | RUN | 0.029262 | 0.082886 | 0.090259 | 0.000854 | 0.000854 | 0.001858 |
| promote_enum_msvc_bug_test.test | RUN | 0.026703 | 0.070560 | 0.072831 | 0.000775 | 0.000806 | 0.001638 |
| promote_basic_test.test | RUN | 0.035014 | 0.097575 | 0.092392 | 0.000934 | 0.000867 | 0.001970 |
| negation_test.test | RUN | 0.152095 | 0.326092 | 0.492158 | 0.001976 | 0.001896 | 0.001814 |
| mpl_interop_test3.test | RUN | 0.117869 | 0.296977 | 0.351084 | 0.000682 | 0.000762 | 0.001891 |
| mpl_interop_test2.test | RUN | 0.043112 | 0.081596 | 0.087259 | 0.000818 | 0.000663 | 0.002018 |
| mpl_interop_test1.test | RUN | 0.022967 | 0.060978 | 0.066405 | 0.000740 | 0.000901 | 0.002136 |
| make_void_test.test | RUN | 0.159708 | 0.347081 | 0.611919 | 0.001734 | 0.001981 | 0.001964 |
| make_unsigned_test.test | RUN | 0.188103 | 0.488535 | 0.855101 | 0.001772 | 0.001862 | 0.001617 |
| make_signed_test.test | RUN | 0.196510 | 0.475105 | 0.861254 | 0.001714 | 0.001868 | 0.002026 |
| is_volatile_test.test | RUN | 0.172686 | 0.415599 | 0.707531 | 0.001736 | 0.001652 | 0.002030 |
| is_void_test.test | RUN | 0.161510 | 0.376151 | 0.644924 | 0.001902 | 0.002044 | 0.001607 |
| is_virtual_base_of_test.test | RUN | 0.189296 | 0.481823 | 0.927824 | 0.001589 | 0.001698 | 0.001863 |
| is_unsigned_test.test | RUN | 0.166345 | 0.389243 | 0.664759 | 0.001879 | 0.001810 | 0.001976 |
| is_unscoped_enum_test.test | RUN | 0.158057 | 0.348714 | 0.570061 | 0.001657 | 0.001718 | 0.001992 |
| is_union_test.test | RUN | 0.179255 | 0.452030 | 0.809810 | 0.001775 | 0.002166 | 0.001690 |
| is_unbounded_array_test.test | RUN | 0.166480 | 0.372961 | 0.616467 | 0.001768 | 0.002084 | 0.002085 |
| is_trivially_copyable_test.test | RUN | 0.268110 | 0.788218 | 1.639017 | 0.001812 | 0.001908 | 0.002044 |
| is_swappable_test.test | RUN | 0.219111 | 0.605399 | 1.197020 | 0.002054 | 0.001788 | 0.001894 |
| is_stateless_test.test | RUN | 0.253360 | 0.702986 | 1.437825 | 0.001747 | 0.001729 | 0.001901 |
| is_signed_test.test | RUN | 0.170021 | 0.410408 | 0.686677 | 0.002084 | 0.001842 | 0.001742 |
| is_scoped_enum_test.test | RUN | 0.162989 | 0.354036 | 0.535455 | 0.001766 | 0.002105 | 0.001931 |
| is_scalar_test.test | RUN | 0.213553 | 0.647319 | 1.269843 | 0.001806 | 0.001693 | 0.001721 |
| is_same_test.test | RUN | 0.162324 | 0.379234 | 0.609995 | 0.001960 | 0.002111 | 0.002094 |
| is_rvalue_reference_test.test | RUN | 0.175108 | 0.425933 | 0.749802 | 0.001620 | 0.001850 | 0.001664 |
| is_reference_test.test | RUN | 0.178022 | 0.423164 | 0.741923 | 0.001695 | 0.002136 | 0.001886 |
| is_polymorphic_test.test | RUN | 0.170608 | 0.454036 | 0.797773 | 0.001878 | 0.001895 | 0.001994 |
| is_pointer_test.test | RUN | 0.175185 | 0.435893 | 0.788369 | 0.001978 | 0.001690 | 0.001980 |
| is_pod_test.test | RUN | 0.232962 | 0.713629 | 1.484041 | 0.001740 | 0.002102 | 0.001953 |
| is_object_test.test | RUN | 0.162376 | 0.361636 | 0.563233 | 0.001768 | 0.001829 | 0.001748 |
| is_nothrow_swappable_test.test | RUN | 0.229394 | 0.659002 | 1.335760 | 0.002040 | 0.001748 | 0.001922 |
| is_nothrow_move_constructible_test.test | RUN | 0.228133 | 0.687521 | 1.451182 | 0.001846 | 0.001496 | 0.001594 |
| is_nothrow_move_assignable_test.test | RUN | 0.234541 | 0.704746 | 1.357394 | 0.001767 | 0.002344 | 0.001731 |
| is_noncopyable_test.test | RUN | 0.167952 | 0.374652 | 0.639798 | 0.001944 | 0.001708 | 0.001667 |
| is_member_pointer_test.test | RUN | 0.166302 | 0.374442 | 0.591112 | 0.001835 | 0.002036 | 0.002023 |
| is_member_obj_test.test | RUN | 0.161510 | 0.374697 | 0.658128 | 0.001764 | 0.001747 | 0.001512 |
| is_member_func_test.test | RUN | 0.168207 | 0.394836 | 0.682733 | 0.001758 | 0.001692 | 0.001668 |
| is_lvalue_reference_test.test | RUN | 0.171518 | 0.435645 | 0.753546 | 0.001913 | 0.002184 | 0.001919 |
| is_list_constructible_test.test | RUN | 0.195045 | 0.486509 | 0.819423 | 0.001788 | 0.001862 | 0.002034 |
| is_integral_test.test | RUN | 0.213729 | 0.582948 | 1.130649 | 0.001753 | 0.001818 | 0.001966 |
| is_fundamental_test.test | RUN | 0.217798 | 0.599587 | 1.271350 | 0.001768 | 0.001690 | 0.002084 |
| is_function_test.test | RUN | 0.171468 | 0.391146 | 0.686946 | 0.001886 | 0.001669 | 0.001964 |
| is_floating_point_test.test | RUN | 0.181978 | 0.433767 | 0.789921 | 0.001774 | 0.001772 | 0.001806 |
| is_float_test.test | RUN | 0.175429 | 0.434517 | 0.730411 | 0.001713 | 0.001940 | 0.001910 |
| is_final_test.test | RUN | 0.173472 | 0.431812 | 0.780047 | 0.001876 | 0.001659 | 0.001690 |
| is_enum_test.test | RUN | 0.161483 | 0.364185 | 0.568699 | 0.001791 | 0.001672 | 0.001952 |
| is_empty_test.test | RUN | 0.167397 | 0.402651 | 0.692698 | 0.001840 | 0.002026 | 0.001988 |
| is_detected_test.test | RUN | 0.154314 | 0.338911 | 0.510665 | 0.001891 | 0.001648 | 0.002203 |
| is_detected_exact_test.test | RUN | 0.151519 | 0.337416 | 0.539982 | 0.001763 | 0.001412 | 0.002026 |
| is_destructible_test.test | RUN | 0.226786 | 0.693011 | 1.406534 | 0.002024 | 0.002122 | 0.001814 |
| is_default_constr_test.test | RUN | 0.232177 | 0.667284 | 1.419956 | 0.001960 | 0.001910 | 0.001864 |
| is_copy_constructible_test.test | RUN | 0.245515 | 0.692706 | 1.491583 | 0.001812 | 0.001866 | 0.002054 |
| is_copy_assignable_test.test | RUN | 0.249188 | 0.719185 | 1.458960 | 0.001803 | 0.001650 | 0.002135 |
| is_convertible_test.test | RUN | 0.236017 | 0.645150 | 1.222786 | 0.001918 | 0.002189 | 0.001728 |
| is_constructible_test.test | RUN | 0.182205 | 0.465113 | 0.890604 | 0.001793 | 0.001778 | 0.002009 |
| is_const_test.test | RUN | 0.170435 | 0.414608 | 0.672846 | 0.002007 | 0.001761 | 0.001710 |
| is_compound_test.test | RUN | 0.156758 | 0.344679 | 0.572535 | 0.001609 | 0.001906 | 0.001981 |
| is_complex_test.test | RUN | 0.210410 | 0.465352 | 0.772850 | 0.001893 | 0.002136 | 0.002036 |
| is_complete_test.test | RUN | 0.181178 | 0.483010 | 0.906169 | 0.001806 | 0.001651 | 0.001443 |
| is_class_test.test | RUN | 0.170094 | 0.429152 | 0.781881 | 0.002120 | 0.001810 | 0.001894 |
| is_bounded_array_test.test | RUN | 0.160257 | 0.380216 | 0.606993 | 0.001785 | 0.001900 | 0.001738 |
| is_base_of_test.test | RUN | 0.167119 | 0.417648 | 0.729563 | 0.001861 | 0.002098 | 0.001855 |
| is_base_and_derived_test.test | RUN | 0.163523 | 0.419633 | 0.715462 | 0.001794 | 0.001845 | 0.001987 |
| is_assignable_test.test | RUN | 0.209743 | 0.599300 | 1.098926 | 0.001703 | 0.002148 | 0.001668 |
| is_array_test.test | RUN | 0.168470 | 0.417861 | 0.714978 | 0.001912 | 0.001764 | 0.001924 |
| is_arithmetic_test.test | RUN | 0.204618 | 0.606246 | 1.149140 | 0.001894 | 0.002150 | 0.001860 |
| is_abstract_test.test | RUN | 0.399483 | 1.669460 | 3.804280 | 0.001928 | 0.001806 | 0.002063 |
| integral_constant_test.test | RUN | 0.024382 | 0.061216 | 0.073798 | 0.000932 | 0.000838 | 0.001980 |
| has_virtual_destructor_test.test | RUN | 0.183498 | 0.459939 | 0.877523 | 0.002000 | 0.002187 | 0.001885 |
| has_unary_plus_test.test | RUN | 0.361944 | 1.852487 | 3.007312 | 0.002058 | 0.002082 | 0.002042 |
| has_unary_minus_test.test | RUN | 0.367137 | 1.858197 | 2.948868 | 0.001809 | 0.002006 | 0.002068 |
| has_trivial_move_constructor_test.test | RUN | 0.249162 | 0.718972 | 1.433720 | 0.001898 | 0.001924 | 0.002060 |
| has_trivial_move_assign_test.test | RUN | 0.237061 | 0.670622 | 1.333822 | 0.002102 | 0.001790 | 0.002074 |
| has_trivial_destructor_test.test | RUN | 0.235303 | 0.659575 | 1.421913 | 0.002088 | 0.001972 | 0.002071 |
| has_trivial_copy_test.test | RUN | 0.244640 | 0.768845 | 1.525104 | 0.002059 | 0.002064 | 0.002169 |
| has_trivial_constr_test.test | RUN | 0.245635 | 0.761440 | 1.506736 | 0.001835 | 0.002310 | 0.002124 |
| has_trivial_assign_test.test | RUN | 0.237320 | 0.765000 | 1.495058 | 0.002083 | 0.002294 | 0.001994 |
| has_right_shift_test.test | RUN | 0.391780 | 1.436864 | 3.173316 | 0.001837 | 0.001990 | 0.001946 |
| has_right_shift_assign_test.test | RUN | 0.368399 | 1.342173 | 2.954035 | 0.001982 | 0.001982 | 0.001908 |
| has_prefix_classes3_test.test | RUN | 0.259826 | 0.741551 | 1.584221 | 0.001958 | 0.001936 | 0.001869 |
| has_prefix_classes2_test.test | RUN | 0.262545 | 0.779435 | 1.581869 | 0.001613 | 0.001998 | 0.001808 |
| has_prefix_classes1_test.test | RUN | 0.256651 | 0.774804 | 1.536916 | 0.001623 | 0.001888 | 0.001895 |
| has_prefix_classes0_test.test | RUN | 0.254924 | 0.765833 | 1.490435 | 0.001854 | 0.002017 | 0.002054 |
| has_pre_increment_test.test | RUN | 0.356659 | 1.824523 | 2.944364 | 0.001862 | 0.001933 | 0.001702 |
| has_pre_decrement_test.test | RUN | 0.359773 | 1.817956 | 2.998666 | 0.001954 | 0.001862 | 0.001448 |
| has_postfix_classes3_test.test | RUN | 0.248686 | 0.792568 | 1.487575 | 0.002134 | 0.001707 | 0.001737 |
| has_postfix_classes2_test.test | RUN | 0.256090 | 0.773717 | 1.570020 | 0.001716 | 0.001864 | 0.001825 |
| has_postfix_classes1_test.test | RUN | 0.256990 | 0.790935 | 1.507943 | 0.002056 | 0.001931 | 0.001836 |
| has_postfix_classes0_test.test | RUN | 0.256949 | 0.794877 | 1.548772 | 0.001738 | 0.002133 | 0.001929 |
| has_post_increment_test.test | RUN | 0.366222 | 1.887751 | 2.990025 | 0.002072 | 0.001919 | 0.001926 |
| has_post_decrement_test.test | RUN | 0.363665 | 1.928650 | 3.020089 | 0.001784 | 0.001680 | 0.001901 |
| has_plus_test.test | RUN | 0.362957 | 1.262166 | 2.992107 | 0.002020 | 0.001736 | 0.001860 |
| has_plus_assign_test.test | RUN | 0.371913 | 1.288125 | 3.030963 | 0.001902 | 0.001896 | 0.001856 |
| has_operator_new_test.test | RUN | 0.233036 | 0.694167 | 1.378525 | 0.001919 | 0.001710 | 0.001798 |
| has_nothrow_destructor_test.test | RUN | 0.249365 | 0.762246 | 1.439443 | 0.001778 | 0.001772 | 0.001878 |
| has_nothrow_copy_test.test | RUN | 0.226263 | 0.738249 | 1.454648 | 0.002004 | 0.001744 | 0.001986 |
| has_nothrow_constr_test.test | RUN | 0.223113 | 0.708534 | 1.402982 | 0.002062 | 0.001766 | 0.001521 |
| has_nothrow_assign_test.test | RUN | 0.229629 | 0.702981 | 1.383255 | 0.002012 | 0.002110 | 0.001865 |
| has_not_equal_to_test.test | RUN | 0.380046 | 1.804929 | 3.037178 | 0.001859 | 0.002086 | 0.001851 |
| has_negate_test.test | RUN | 0.357523 | 1.301999 | 2.880043 | 0.001858 | 0.002064 | 0.001864 |
| has_multiplies_test.test | RUN | 0.356358 | 1.274430 | 2.970431 | 0.001934 | 0.001658 | 0.002004 |
| has_multiplies_assign_test.test | RUN | 0.363373 | 1.345823 | 2.964627 | 0.002029 | 0.002189 | 0.001881 |
| has_modulus_test.test | RUN | 0.371626 | 1.327063 | 2.939674 | 0.001844 | 0.001565 | 0.001874 |
| has_modulus_assign_test.test | RUN | 0.353049 | 1.347932 | 2.970396 | 0.002052 | 0.001796 | 0.001953 |
| has_minus_test.test | RUN | 0.380462 | 1.342452 | 2.960786 | 0.001808 | 0.002128 | 0.002062 |
| has_minus_assign_test.test | RUN | 0.363374 | 1.315980 | 2.948548 | 0.002029 | 0.001994 | 0.001785 |
| has_logical_or_test.test | RUN | 0.374542 | 1.350663 | 2.993648 | 0.001884 | 0.002158 | 0.001823 |
| has_logical_not_test.test | RUN | 0.347824 | 1.336628 | 2.880217 | 0.002088 | 0.001784 | 0.002043 |
| has_logical_and_test.test | RUN | 0.377962 | 1.333986 | 3.024789 | 0.002012 | 0.002040 | 0.001696 |
| has_less_test.test | RUN | 0.361432 | 1.836370 | 2.927530 | 0.002060 | 0.002064 | 0.001927 |
| has_less_equal_test.test | RUN | 0.378343 | 1.748913 | 2.989293 | 0.001900 | 0.002016 | 0.001848 |
| has_left_shift_test.test | RUN | 0.416874 | 1.685573 | 3.692527 | 0.002050 | 0.001758 | 0.001832 |
| has_left_shift_assign_test.test | RUN | 0.353877 | 1.276735 | 2.993673 | 0.001760 | 0.001950 | 0.001344 |
| has_greater_test.test | RUN | 0.376518 | 1.788456 | 2.922942 | 0.002068 | 0.001782 | 0.001628 |
| has_greater_equal_test.test | RUN | 0.366050 | 1.779760 | 3.026789 | 0.001776 | 0.002034 | 0.001855 |
| has_equal_to_test.test | RUN | 0.362101 | 1.771688 | 2.969408 | 0.002018 | 0.001882 | 0.001965 |
| has_divides_test.test | RUN | 0.357637 | 1.240704 | 2.992581 | 0.001961 | 0.002052 | 0.001591 |
| has_divides_assign_test.test | RUN | 0.360384 | 1.350440 | 2.969093 | 0.002066 | 0.001867 | 0.001536 |
| has_dereference_test.test | RUN | 0.362784 | 1.332389 | 2.886781 | 0.001697 | 0.001874 | 0.001869 |
| has_complement_test.test | RUN | 0.363213 | 1.859318 | 2.969585 | 0.001930 | 0.002114 | 0.001850 |
| has_bit_xor_test.test | RUN | 0.359953 | 1.294098 | 3.008078 | 0.001800 | 0.002132 | 0.001491 |
| has_bit_xor_assign_test.test | RUN | 0.349627 | 1.224315 | 2.982206 | 0.002100 | 0.002232 | 0.001563 |
| has_bit_or_test.test | RUN | 0.374117 | 1.336446 | 2.931648 | 0.001936 | 0.001963 | 0.001852 |
| has_bit_or_assign_test.test | RUN | 0.373601 | 1.323023 | 2.984247 | 0.001992 | 0.002074 | 0.001879 |
| has_bit_and_test.test | RUN | 0.348865 | 1.331261 | 3.015607 | 0.001734 | 0.002165 | 0.001630 |
| has_bit_and_assign_test.test | RUN | 0.360953 | 1.294081 | 2.988541 | 0.002030 | 0.002058 | 0.001598 |
| has_binary_classes9_test.test | RUN | 0.399346 | 1.556897 | 3.277744 | 0.001937 | 0.002188 | 0.001906 |
| has_binary_classes8_test.test | RUN | 0.391200 | 1.526674 | 3.192732 | 0.001659 | 0.002122 | 0.001949 |
| has_binary_classes7_test.test | RUN | 0.392964 | 1.529848 | 3.246897 | 0.002034 | 0.002144 | 0.001828 |
| has_binary_classes6_test.test | RUN | 0.382915 | 1.459639 | 3.261878 | 0.002012 | 0.002002 | 0.001857 |
| has_binary_classes5_test.test | RUN | 0.385874 | 1.518769 | 3.247910 | 0.002082 | 0.002111 | 0.001834 |
| has_binary_classes4_test.test | RUN | 0.381291 | 1.537302 | 3.224364 | 0.001724 | 0.002024 | 0.001718 |
| has_binary_classes3_test.test | RUN | 0.383046 | 1.604504 | 3.204949 | 0.001893 | 0.001950 | 0.001916 |
| has_binary_classes2_test.test | RUN | 0.383984 | 1.558819 | 3.341106 | 0.002085 | 0.002116 | 0.001934 |
| has_binary_classes1_test.test | RUN | 0.394170 | 1.532092 | 3.300922 | 0.001964 | 0.001940 | 0.001704 |
| has_binary_classes0_test.test | RUN | 0.403298 | 1.567624 | 3.189734 | 0.001958 | 0.001782 | 0.001932 |
| function_traits_test.test | RUN | 0.162814 | 0.388794 | 0.687529 | 0.002058 | 0.001792 | 0.001871 |
| floating_point_promotion_test.test | RUN | 0.168885 | 0.397981 | 0.633033 | 0.001667 | 0.002018 | 0.001912 |
| extent_test.test | RUN | 0.163603 | 0.390219 | 0.682026 | 0.001937 | 0.001776 | 0.001643 |
| enable_if_test.test | RUN | 0.152077 | 0.331352 | 0.532708 | 0.001932 | 0.001712 | 0.001822 |
| disjunction_test.test | RUN | 0.164541 | 0.363973 | 0.575855 | 0.001958 | 0.001838 | 0.001894 |
| detected_test.test | RUN | 0.159239 | 0.333438 | 0.536658 | 0.001836 | 0.001844 | 0.001764 |
| detected_or_test.test | RUN | 0.156520 | 0.356445 | 0.566585 | 0.001952 | 0.001724 | 0.001866 |
| decay_test.test | RUN | 0.466061 | 1.473123 | 3.523022 | 0.001764 | 0.001817 | 0.001736 |
| cxx14_aliases_test.test | RUN | 0.251901 | 0.550440 | 0.884997 | 0.001702 | 0.002094 | 0.001623 |
| copy_reference_test.test | RUN | 0.167492 | 0.346750 | 0.591376 | 0.001722 | 0.002116 | 0.001951 |
| copy_cv_test.test | RUN | 0.165239 | 0.374361 | 0.624204 | 0.001710 | 0.001899 | 0.001938 |
| copy_cv_ref_test.test | RUN | 0.242851 | 0.650539 | 1.464747 | 0.001701 | 0.001614 | 0.001888 |
| conjunction_test.test | RUN | 0.160039 | 0.353740 | 0.568928 | 0.001860 | 0.002043 | 0.001584 |
| conditional_test.test | RUN | 0.155788 | 0.354747 | 0.554278 | 0.001868 | 0.001833 | 0.001601 |
| common_type_test.test | RUN | 0.217435 | 0.553445 | 1.138372 | 0.001904 | 0.001842 | 0.001822 |
| common_type_sfinae_test.test | RUN | 0.152168 | 0.345625 | 0.543778 | 0.001932 | 0.001969 | 0.001955 |
| common_type_sfinae2_test.test | RUN | 0.160315 | 0.353360 | 0.534492 | 0.001756 | 0.001864 | 0.001713 |
| common_type_6_test.test | RUN | 0.169275 | 0.361231 | 0.598916 | 0.001860 | 0.001608 | 0.001926 |
| common_type_5_test.test | RUN | 0.160067 | 0.370546 | 0.562223 | 0.001923 | 0.001877 | 0.001995 |
| common_type_4_test.test | RUN | 0.176514 | 0.405257 | 0.713038 | 0.002020 | 0.001757 | 0.001659 |
| common_type_3_test.test | RUN | 0.154310 | 0.340784 | 0.537267 | 0.001504 | 0.001822 | 0.001768 |
| common_type_2_test.test | RUN | 0.212852 | 0.561997 | 1.110290 | 0.001698 | 0.002068 | 0.001666 |
| alignment_of_test.test | RUN | 0.169224 | 0.418379 | 0.715515 | 0.001768 | 0.002084 | 0.001593 |
| alignment_of_a2_test.test | RUN | 0.176377 | 0.433935 | 0.717390 | 0.001773 | 0.001772 | 0.001674 |
| aligned_storage_test.test | RUN | 0.180215 | 0.423844 | 0.649745 | 0.001831 | 0.001914 | 0.002012 |
| aligned_storage_empy_test.test | RUN | 0.202765 | 0.485446 | 0.841682 | 0.001894 | 0.002154 | 0.001796 |
| aligned_storage_a2_test.test | RUN | 0.175646 | 0.409347 | 0.658527 | 0.002001 | 0.002112 | 0.001877 |
| add_volatile_test.test | RUN | 0.434575 | 1.271443 | 3.324943 | 0.001702 | 0.002036 | 0.001888 |
| add_rvalue_reference_test.test | RUN | 0.476926 | 1.456740 | 3.808484 | 0.002056 | 0.001722 | 0.001872 |
| add_reference_test.test | RUN | 0.461553 | 1.401045 | 3.744404 | 0.001929 | 0.002066 | 0.001903 |
| add_pointer_test.test | RUN | 0.289231 | 0.775251 | 1.923778 | 0.001644 | 0.001780 | 0.001864 |
| add_lvalue_reference_test.test | RUN | 0.446019 | 1.472166 | 3.778500 | 0.001909 | 0.001578 | 0.001840 |
| add_cv_test.test | RUN | 0.425891 | 1.289502 | 3.493177 | 0.002044 | 0.001790 | 0.001821 |
| add_const_test.test | RUN | 0.446773 | 1.288313 | 3.501937 | 0.002046 | 0.001685 | 0.001575 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.155248 | 0.328389 | 0.525041 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.155429 | 0.336762 | 0.531452 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.145818 | 0.307785 | 0.505024 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.145329 | 0.314323 | 0.484386 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.149121 | 0.314395 | 0.462654 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.141994 | 0.315498 | 0.510557 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.147530 | 0.318333 | 0.472038 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.148429 | 0.285279 | 0.513894 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.145451 | 0.285099 | 0.500008 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.150153 | 0.322656 | 0.505885 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.146099 | 0.322433 | 0.513326 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.146814 | 0.320021 | 0.503902 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.149095 | 0.319246 | 0.507027 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.151701 | 0.321334 | 0.509473 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.145964 | 0.320759 | 0.515601 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.147005 | 0.319458 | 0.504581 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.145413 | 0.320281 | 0.507813 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.147457 | 0.332901 | 0.525774 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.147941 | 0.335885 | 0.518338 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.146226 | 0.322694 | 0.500571 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.149295 | 0.321889 | 0.505017 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.149957 | 0.328540 | 0.509628 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.243773 | 0.723119 | 1.428517 | 0.001849 | 0.002197 | 0.001875 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.236848 | 0.707376 | 1.422070 | 0.001956 | 0.002138 | 0.001763 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.238187 | 0.712225 | 1.398108 | 0.001810 | 0.001316 | 0.001814 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.238100 | 0.698181 | 1.374943 | 0.001639 | 0.001490 | 0.001327 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.135727 | 0.504311 | 0.838329 | 0.001518 | 0.001787 | 0.001381 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.997×, 1.002× | 0.998× |
| clang | 1.025× | 1.025×, 1.024× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001444s | 0.001409s | 0.001432s | byte equality observed |
| add_cv_test.test | 10 | 0.001456s | 0.001459s | 0.001410s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001411s | 0.001429s | 0.001460s | byte equality observed |
| add_pointer_test.test | 10 | 0.001406s | 0.001419s | 0.001417s | byte equality observed |
| add_reference_test.test | 10 | 0.001417s | 0.001420s | 0.001414s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001441s | 0.001426s | 0.001423s | byte equality observed |
| add_volatile_test.test | 10 | 0.001411s | 0.001432s | 0.001462s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001567s | 0.001582s | 0.001601s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001403s | 0.001436s | 0.001442s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001583s | 0.001584s | 0.001553s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001408s | 0.001451s | 0.001443s | byte equality observed |
| alignment_of_test.test | 10 | 0.001436s | 0.001416s | 0.001417s | byte equality observed |
| common_type_2_test.test | 5 | 0.001406s | 0.001429s | 0.001401s | byte equality observed |
| common_type_3_test.test | 10 | 0.001412s | 0.001402s | 0.001407s | byte equality observed |
| common_type_4_test.test | 9 | 0.001391s | 0.001438s | 0.001400s | byte equality observed |
| common_type_5_test.test | 10 | 0.001419s | 0.001446s | 0.001421s | byte equality observed |
| common_type_6_test.test | 10 | 0.001393s | 0.001414s | 0.001420s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001411s | 0.001419s | 0.001443s | byte equality observed |
| common_type_sfinae_test.test | 9 | 0.001390s | 0.001414s | 0.001405s | byte equality observed |
| common_type_test.test | 10 | 0.001410s | 0.001414s | 0.001444s | byte equality observed |
| conditional_test.test | 10 | 0.001397s | 0.001446s | 0.001411s | byte equality observed |
| conjunction_test.test | 10 | 0.001427s | 0.001432s | 0.001442s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001407s | 0.001472s | 0.001437s | byte equality observed |
| copy_cv_test.test | 10 | 0.001432s | 0.001430s | 0.001418s | byte equality observed |
| copy_reference_test.test | 10 | 0.001431s | 0.001433s | 0.001426s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001430s | 0.001406s | 0.001424s | byte equality observed |
| decay_test.test | 10 | 0.001424s | 0.001427s | 0.001411s | byte equality observed |
| detected_or_test.test | 10 | 0.001426s | 0.001418s | 0.001420s | byte equality observed |
| detected_test.test | 10 | 0.001420s | 0.001408s | 0.001402s | byte equality observed |
| disjunction_test.test | 10 | 0.001430s | 0.001425s | 0.001454s | byte equality observed |
| enable_if_test.test | 10 | 0.001454s | 0.001404s | 0.001437s | byte equality observed |
| extent_test.test | 10 | 0.001418s | 0.001432s | 0.001399s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001417s | 0.001420s | 0.001422s | byte equality observed |
| function_traits_test.test | 10 | 0.001415s | 0.001423s | 0.001396s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001407s | 0.001406s | 0.001385s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001405s | 0.001426s | 0.001431s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001399s | 0.001418s | 0.001436s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001425s | 0.001430s | 0.001418s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001410s | 0.001397s | 0.001431s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001431s | 0.001411s | 0.001405s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001447s | 0.001397s | 0.001414s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001418s | 0.001412s | 0.001415s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001436s | 0.001398s | 0.001432s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001412s | 0.001413s | 0.001406s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001419s | 0.001397s | 0.001442s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001423s | 0.001414s | 0.001430s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001389s | 0.001422s | 0.001415s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001416s | 0.001419s | 0.001414s | byte equality observed |
| has_bit_xor_assign_test.test | 9 | 0.001432s | 0.001419s | 0.001407s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001409s | 0.001418s | 0.001429s | byte equality observed |
| has_complement_test.test | 10 | 0.001424s | 0.001413s | 0.001394s | byte equality observed |
| has_dereference_test.test | 10 | 0.001409s | 0.001423s | 0.001437s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001417s | 0.001432s | 0.001400s | byte equality observed |
| has_divides_test.test | 10 | 0.001440s | 0.001440s | 0.001413s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001419s | 0.001426s | 0.001394s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001417s | 0.001422s | 0.001414s | byte equality observed |
| has_greater_test.test | 10 | 0.001409s | 0.001418s | 0.001417s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001413s | 0.001430s | 0.001420s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001404s | 0.001412s | 0.001397s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001421s | 0.001426s | 0.001436s | byte equality observed |
| has_less_test.test | 10 | 0.001413s | 0.001408s | 0.001409s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001438s | 0.001397s | 0.001389s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001443s | 0.001413s | 0.001432s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001420s | 0.001405s | 0.001414s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001420s | 0.001423s | 0.001429s | byte equality observed |
| has_minus_test.test | 10 | 0.001429s | 0.001378s | 0.001420s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001436s | 0.001388s | 0.001453s | byte equality observed |
| has_modulus_test.test | 10 | 0.001429s | 0.001388s | 0.001406s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001413s | 0.001448s | 0.001421s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001399s | 0.001413s | 0.001422s | byte equality observed |
| has_negate_test.test | 10 | 0.001409s | 0.001410s | 0.001454s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001398s | 0.001394s | 0.001414s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001432s | 0.001413s | 0.001439s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001418s | 0.001428s | 0.001402s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001419s | 0.001386s | 0.001429s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001422s | 0.001425s | 0.001405s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001422s | 0.001434s | 0.001429s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001436s | 0.001429s | 0.001418s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001453s | 0.001365s | 0.001399s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001437s | 0.001369s | 0.001408s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001420s | 0.001439s | 0.001435s | byte equality observed |
| has_plus_test.test | 10 | 0.001414s | 0.001423s | 0.001403s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001418s | 0.001398s | 0.001434s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001436s | 0.001414s | 0.001400s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001451s | 0.001391s | 0.001410s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001404s | 0.001426s | 0.001425s | byte equality observed |
| has_postfix_classes2_test.test | 9 | 0.001425s | 0.001404s | 0.001452s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001428s | 0.001391s | 0.001408s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001419s | 0.001399s | 0.001398s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001426s | 0.001409s | 0.001409s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001436s | 0.001445s | 0.001448s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001434s | 0.001411s | 0.001422s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001429s | 0.001404s | 0.001442s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001420s | 0.001398s | 0.001408s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001445s | 0.001395s | 0.001428s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001444s | 0.001435s | 0.001405s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001517s | 0.001498s | 0.001510s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001491s | 0.001461s | 0.001524s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001517s | 0.001542s | 0.001584s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001424s | 0.001418s | 0.001465s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001426s | 0.001406s | 0.001412s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001440s | 0.001434s | 0.001418s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001422s | 0.001419s | 0.001414s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001417s | 0.001434s | 0.001432s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001425s | 0.001445s | 0.001413s | byte equality observed |
| integral_constant_test.test | 10 | 0.000659s | 0.000665s | 0.001430s | byte equality observed |
| is_abstract_test.test | 10 | 0.001419s | 0.001441s | 0.001452s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001447s | 0.001417s | 0.001435s | byte equality observed |
| is_array_test.test | 10 | 0.001443s | 0.001412s | 0.001444s | byte equality observed |
| is_assignable_test.test | 10 | 0.001440s | 0.001440s | 0.001433s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001431s | 0.001401s | 0.001412s | byte equality observed |
| is_base_of_test.test | 10 | 0.001401s | 0.001415s | 0.001447s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001412s | 0.001421s | 0.001448s | byte equality observed |
| is_class_test.test | 10 | 0.001412s | 0.001449s | 0.001422s | byte equality observed |
| is_complete_test.test | 10 | 0.001428s | 0.001415s | 0.001395s | byte equality observed |
| is_complex_test.test | 10 | 0.001411s | 0.001370s | 0.001434s | byte equality observed |
| is_compound_test.test | 10 | 0.001423s | 0.001417s | 0.001427s | byte equality observed |
| is_const_test.test | 10 | 0.001406s | 0.001421s | 0.001403s | byte equality observed |
| is_constructible_test.test | 10 | 0.001408s | 0.001432s | 0.001417s | byte equality observed |
| is_convertible_test.test | 10 | 0.001428s | 0.001440s | 0.001397s | byte equality observed |
| is_copy_assignable_test.test | 8 | 0.001442s | 0.001426s | 0.001449s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001425s | 0.001405s | 0.001410s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001421s | 0.001425s | 0.001405s | byte equality observed |
| is_destructible_test.test | 10 | 0.001424s | 0.001423s | 0.001438s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001420s | 0.001435s | 0.001436s | byte equality observed |
| is_detected_test.test | 10 | 0.001415s | 0.001438s | 0.001422s | byte equality observed |
| is_empty_test.test | 10 | 0.001448s | 0.001424s | 0.001398s | byte equality observed |
| is_enum_test.test | 10 | 0.001407s | 0.001408s | 0.001378s | byte equality observed |
| is_final_test.test | 10 | 0.001409s | 0.001414s | 0.001439s | byte equality observed |
| is_float_test.test | 10 | 0.001424s | 0.001438s | 0.001440s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001424s | 0.001407s | 0.001428s | byte equality observed |
| is_function_test.test | 9 | 0.001406s | 0.001410s | 0.001396s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001414s | 0.001419s | 0.001410s | byte equality observed |
| is_integral_test.test | 10 | 0.001440s | 0.001409s | 0.001441s | byte equality observed |
| is_list_constructible_test.test | 9 | 0.001414s | 0.001401s | 0.001402s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001430s | 0.001408s | 0.001450s | byte equality observed |
| is_member_func_test.test | 10 | 0.001419s | 0.001420s | 0.001396s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001425s | 0.001420s | 0.001428s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001407s | 0.001397s | 0.001442s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001436s | 0.001429s | 0.001425s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001417s | 0.001453s | 0.001437s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001425s | 0.001432s | 0.001424s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001432s | 0.001453s | 0.001410s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001430s | 0.001421s | 0.001442s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001405s | 0.001397s | 0.001423s | byte equality observed |
| is_object_test.test | 10 | 0.001410s | 0.001414s | 0.001436s | byte equality observed |
| is_pod_test.test | 10 | 0.001417s | 0.001442s | 0.001445s | byte equality observed |
| is_pointer_test.test | 10 | 0.001434s | 0.001435s | 0.001428s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001416s | 0.001438s | 0.001422s | byte equality observed |
| is_reference_test.test | 10 | 0.001410s | 0.001433s | 0.001474s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001422s | 0.001413s | 0.001413s | byte equality observed |
| is_same_test.test | 10 | 0.001426s | 0.001413s | 0.001410s | byte equality observed |
| is_scalar_test.test | 10 | 0.001413s | 0.001419s | 0.001411s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001425s | 0.001419s | 0.001422s | byte equality observed |
| is_signed_test.test | 10 | 0.001412s | 0.001424s | 0.001404s | byte equality observed |
| is_stateless_test.test | 10 | 0.001409s | 0.001423s | 0.001431s | byte equality observed |
| is_swappable_test.test | 10 | 0.001397s | 0.001449s | 0.001393s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001464s | 0.001477s | 0.001432s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001420s | 0.001427s | 0.001408s | byte equality observed |
| is_union_test.test | 7 | 0.001406s | 0.001454s | 0.001456s | byte equality observed |
| is_unscoped_enum_test.test | 9 | 0.001432s | 0.001416s | 0.001421s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001415s | 0.001450s | 0.001417s | byte equality observed |
| is_virtual_base_of_test.test | 9 | 0.001430s | 0.001407s | 0.001435s | byte equality observed |
| is_void_test.test | 10 | 0.001428s | 0.001424s | 0.001431s | byte equality observed |
| is_volatile_test.test | 10 | 0.001422s | 0.001447s | 0.001453s | byte equality observed |
| make_signed_test.test | 10 | 0.001446s | 0.001447s | 0.001432s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001436s | 0.001455s | 0.001369s | byte equality observed |
| make_void_test.test | 10 | 0.001427s | 0.001447s | 0.001388s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000659s | 0.000668s | 0.001438s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000669s | 0.000668s | 0.001414s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000666s | 0.000668s | 0.001397s | byte equality observed |
| negation_test.test | 10 | 0.001474s | 0.001524s | 0.001411s | byte equality observed |
| promote_basic_test.test | 10 | 0.000661s | 0.000660s | 0.001414s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000661s | 0.000670s | 0.001419s | byte equality observed |
| promote_enum_test.test | 10 | 0.000669s | 0.000667s | 0.001394s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000652s | 0.000671s | 0.001426s | byte equality observed |
| rank_test.test | 10 | 0.001442s | 0.001471s | 0.001410s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001455s | 0.001449s | 0.001411s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001443s | 0.001402s | 0.001407s | byte equality observed |
| remove_const_test.test | 10 | 0.001423s | 0.001412s | 0.001402s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001439s | 0.001415s | 0.001363s | byte equality observed |
| remove_cv_test.test | 10 | 0.001427s | 0.001443s | 0.001409s | byte equality observed |
| remove_extent_test.test | 10 | 0.001428s | 0.001451s | 0.001395s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001404s | 0.001436s | 0.001433s | byte equality observed |
| remove_reference_test.test | 10 | 0.001428s | 0.001405s | 0.001407s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001416s | 0.001433s | 0.001422s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001413s | 0.001432s | 0.001420s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001414s | 0.001439s | 0.001427s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001446s | 0.001418s | 0.001419s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001408s | 0.001412s | 0.001402s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001454s | 0.001419s | 0.001401s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001429s | 0.001434s | 0.001387s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001446s | 0.001453s | 0.001403s | byte equality observed |
| type_identity_test.test | 10 | 0.001451s | 0.001435s | 0.001430s | byte equality observed |
| type_traits_test.test | 10 | 0.000655s | 0.000644s | 0.001420s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001612s | 0.001586s | 0.001604s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
