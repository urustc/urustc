# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.163641 | 0.416741 | 0.656328 | 0.002047 | 0.001895 | 0.001891 |
| type_traits_test.test | RUN | 0.213688 | 0.432510 | 0.641876 | 0.000696 | 0.000808 | 0.001826 |
| type_identity_test.test | RUN | 0.457161 | 1.511130 | 3.837485 | 0.002019 | 0.002160 | 0.002040 |
| tricky_rvalue_test.test | RUN | 0.143850 | 0.329917 | 0.514434 | 0.001918 | 0.002138 | 0.002046 |
| tricky_partial_spec_test.test | RUN | 0.172541 | 0.478446 | 0.869899 | 0.001838 | 0.001965 | 0.001908 |
| tricky_is_enum_test.test | RUN | 0.140027 | 0.318066 | 0.462790 | 0.001901 | 0.001865 | 0.002358 |
| tricky_incomplete_type_test.test | RUN | 0.226958 | 0.485571 | 0.742975 | 0.001775 | 0.001887 | 0.002030 |
| tricky_function_type_test.test | RUN | 0.188614 | 0.513149 | 0.904169 | 0.001980 | 0.001752 | 0.002101 |
| tricky_add_pointer_test.test | RUN | 0.289950 | 0.883187 | 2.144803 | 0.002070 | 0.002158 | 0.001996 |
| tricky_abstract_type_test.test | RUN | 0.145494 | 0.330847 | 0.483542 | 0.001936 | 0.001938 | 0.002068 |
| remove_volatile_test.test | RUN | 0.397994 | 1.301648 | 3.328820 | 0.002043 | 0.002089 | 0.001744 |
| remove_reference_test.test | RUN | 0.420063 | 1.309030 | 3.530070 | 0.002146 | 0.001982 | 0.002110 |
| remove_pointer_test.test | RUN | 0.437561 | 1.354425 | 3.711003 | 0.002020 | 0.001982 | 0.002074 |
| remove_extent_test.test | RUN | 0.424345 | 1.380876 | 3.521684 | 0.002085 | 0.002148 | 0.001799 |
| remove_cv_test.test | RUN | 0.414129 | 1.362958 | 3.554287 | 0.002100 | 0.001982 | 0.002114 |
| remove_cv_ref_test.test | RUN | 0.917177 | 3.149486 | 8.653334 | 0.001778 | 0.001818 | 0.002012 |
| remove_const_test.test | RUN | 0.415125 | 1.243223 | 3.403676 | 0.002088 | 0.002068 | 0.001759 |
| remove_bounds_test.test | RUN | 0.436143 | 1.373330 | 3.565746 | 0.002176 | 0.001863 | 0.001955 |
| remove_all_extents_test.test | RUN | 0.435907 | 1.350748 | 3.535946 | 0.001924 | 0.001846 | 0.001892 |
| rank_test.test | RUN | 0.144548 | 0.330594 | 0.464051 | 0.001868 | 0.001943 | 0.001900 |
| promote_mpl_test.test | RUN | 0.117804 | 0.293244 | 0.348309 | 0.000753 | 0.000821 | 0.001962 |
| promote_enum_test.test | RUN | 0.027874 | 0.077217 | 0.080810 | 0.000776 | 0.000905 | 0.002096 |
| promote_enum_msvc_bug_test.test | RUN | 0.025905 | 0.065282 | 0.066243 | 0.000726 | 0.000723 | 0.001671 |
| promote_basic_test.test | RUN | 0.032096 | 0.080870 | 0.082162 | 0.000922 | 0.000800 | 0.002132 |
| negation_test.test | RUN | 0.138681 | 0.299135 | 0.405867 | 0.001982 | 0.001512 | 0.002124 |
| mpl_interop_test3.test | RUN | 0.113105 | 0.281696 | 0.305192 | 0.000739 | 0.000724 | 0.002066 |
| mpl_interop_test2.test | RUN | 0.042186 | 0.078938 | 0.082324 | 0.000673 | 0.000763 | 0.001720 |
| mpl_interop_test1.test | RUN | 0.022271 | 0.059109 | 0.066183 | 0.000711 | 0.000883 | 0.002095 |
| make_void_test.test | RUN | 0.146989 | 0.319899 | 0.495085 | 0.001929 | 0.002096 | 0.002048 |
| make_unsigned_test.test | RUN | 0.175228 | 0.438815 | 0.748966 | 0.001827 | 0.001929 | 0.002074 |
| make_signed_test.test | RUN | 0.175248 | 0.443191 | 0.706199 | 0.001816 | 0.002033 | 0.002214 |
| is_volatile_test.test | RUN | 0.154004 | 0.361102 | 0.563656 | 0.001900 | 0.002064 | 0.002157 |
| is_void_test.test | RUN | 0.147967 | 0.339617 | 0.506821 | 0.002097 | 0.002142 | 0.002150 |
| is_virtual_base_of_test.test | RUN | 0.171108 | 0.441062 | 0.698435 | 0.001765 | 0.001789 | 0.001697 |
| is_unsigned_test.test | RUN | 0.150699 | 0.372828 | 0.577717 | 0.001608 | 0.001716 | 0.001791 |
| is_unscoped_enum_test.test | RUN | 0.144321 | 0.316241 | 0.484887 | 0.001430 | 0.001882 | 0.001630 |
| is_union_test.test | RUN | 0.159802 | 0.401598 | 0.663558 | 0.002016 | 0.002186 | 0.002062 |
| is_unbounded_array_test.test | RUN | 0.146175 | 0.346267 | 0.547524 | 0.001786 | 0.002187 | 0.002000 |
| is_trivially_copyable_test.test | RUN | 0.239100 | 0.722124 | 1.429346 | 0.001783 | 0.002050 | 0.001851 |
| is_swappable_test.test | RUN | 0.194602 | 0.524651 | 0.948609 | 0.001808 | 0.001830 | 0.001974 |
| is_stateless_test.test | RUN | 0.227151 | 0.637277 | 1.176481 | 0.001792 | 0.002086 | 0.002022 |
| is_signed_test.test | RUN | 0.158479 | 0.370577 | 0.528323 | 0.002018 | 0.001831 | 0.001916 |
| is_scoped_enum_test.test | RUN | 0.145795 | 0.320628 | 0.431830 | 0.001712 | 0.001762 | 0.001878 |
| is_scalar_test.test | RUN | 0.194078 | 0.565921 | 1.058683 | 0.002050 | 0.001939 | 0.001700 |
| is_same_test.test | RUN | 0.147138 | 0.338626 | 0.515578 | 0.001948 | 0.001880 | 0.002135 |
| is_rvalue_reference_test.test | RUN | 0.155275 | 0.370859 | 0.597419 | 0.001790 | 0.001980 | 0.002034 |
| is_reference_test.test | RUN | 0.156134 | 0.386284 | 0.653022 | 0.001874 | 0.001942 | 0.001776 |
| is_polymorphic_test.test | RUN | 0.158159 | 0.405379 | 0.653952 | 0.002012 | 0.001745 | 0.002054 |
| is_pointer_test.test | RUN | 0.156633 | 0.386392 | 0.659072 | 0.002046 | 0.001868 | 0.001919 |
| is_pod_test.test | RUN | 0.208073 | 0.635265 | 1.202504 | 0.001784 | 0.002156 | 0.002120 |
| is_object_test.test | RUN | 0.143916 | 0.325392 | 0.476409 | 0.001746 | 0.001978 | 0.002107 |
| is_nothrow_swappable_test.test | RUN | 0.213245 | 0.600250 | 1.131356 | 0.002075 | 0.001862 | 0.001952 |
| is_nothrow_move_constructible_test.test | RUN | 0.207244 | 0.604292 | 1.180171 | 0.001868 | 0.001734 | 0.001786 |
| is_nothrow_move_assignable_test.test | RUN | 0.205642 | 0.622068 | 1.142995 | 0.001786 | 0.001840 | 0.001710 |
| is_noncopyable_test.test | RUN | 0.148262 | 0.331134 | 0.506279 | 0.001717 | 0.001849 | 0.001996 |
| is_member_pointer_test.test | RUN | 0.150464 | 0.344028 | 0.510190 | 0.002060 | 0.001894 | 0.002080 |
| is_member_obj_test.test | RUN | 0.149824 | 0.345109 | 0.507342 | 0.001835 | 0.001741 | 0.001978 |
| is_member_func_test.test | RUN | 0.153436 | 0.364632 | 0.595052 | 0.001868 | 0.001974 | 0.001928 |
| is_lvalue_reference_test.test | RUN | 0.161335 | 0.384573 | 0.647106 | 0.001746 | 0.001930 | 0.001706 |
| is_list_constructible_test.test | RUN | 0.176194 | 0.448570 | 0.686010 | 0.002016 | 0.002017 | 0.002070 |
| is_integral_test.test | RUN | 0.186556 | 0.526466 | 0.960590 | 0.001974 | 0.001889 | 0.002034 |
| is_fundamental_test.test | RUN | 0.193374 | 0.557980 | 1.020294 | 0.001874 | 0.002054 | 0.002030 |
| is_function_test.test | RUN | 0.152307 | 0.372568 | 0.585677 | 0.001925 | 0.001778 | 0.001676 |
| is_floating_point_test.test | RUN | 0.155707 | 0.402676 | 0.634700 | 0.001990 | 0.001861 | 0.002108 |
| is_float_test.test | RUN | 0.151674 | 0.391196 | 0.603369 | 0.001746 | 0.002032 | 0.002047 |
| is_final_test.test | RUN | 0.152084 | 0.399018 | 0.632277 | 0.002076 | 0.001767 | 0.001943 |
| is_enum_test.test | RUN | 0.143220 | 0.340105 | 0.488209 | 0.001807 | 0.001840 | 0.001728 |
| is_empty_test.test | RUN | 0.156580 | 0.364346 | 0.579822 | 0.001949 | 0.001884 | 0.002191 |
| is_detected_test.test | RUN | 0.140382 | 0.310623 | 0.432882 | 0.001848 | 0.001778 | 0.001907 |
| is_detected_exact_test.test | RUN | 0.140681 | 0.316216 | 0.445941 | 0.002048 | 0.001766 | 0.002105 |
| is_destructible_test.test | RUN | 0.206165 | 0.603872 | 1.131375 | 0.002000 | 0.002089 | 0.002136 |
| is_default_constr_test.test | RUN | 0.207379 | 0.610213 | 1.111842 | 0.002004 | 0.002106 | 0.002066 |
| is_copy_constructible_test.test | RUN | 0.217046 | 0.643759 | 1.220218 | 0.001968 | 0.001745 | 0.002070 |
| is_copy_assignable_test.test | RUN | 0.216003 | 0.636400 | 1.289606 | 0.001548 | 0.001860 | 0.002058 |
| is_convertible_test.test | RUN | 0.208817 | 0.570324 | 0.978854 | 0.001842 | 0.002156 | 0.002007 |
| is_constructible_test.test | RUN | 0.166348 | 0.424838 | 0.719304 | 0.001747 | 0.001615 | 0.001562 |
| is_const_test.test | RUN | 0.148438 | 0.356783 | 0.578692 | 0.001767 | 0.001914 | 0.001888 |
| is_compound_test.test | RUN | 0.140781 | 0.330091 | 0.443368 | 0.001905 | 0.001794 | 0.001918 |
| is_complex_test.test | RUN | 0.188068 | 0.413711 | 0.658699 | 0.001952 | 0.002121 | 0.001904 |
| is_complete_test.test | RUN | 0.165521 | 0.431192 | 0.731503 | 0.001803 | 0.001866 | 0.001816 |
| is_class_test.test | RUN | 0.156369 | 0.378036 | 0.651745 | 0.001882 | 0.001832 | 0.001801 |
| is_bounded_array_test.test | RUN | 0.143844 | 0.334622 | 0.559744 | 0.001846 | 0.001857 | 0.001674 |
| is_base_of_test.test | RUN | 0.155752 | 0.373859 | 0.615776 | 0.001858 | 0.002244 | 0.001961 |
| is_base_and_derived_test.test | RUN | 0.152395 | 0.371836 | 0.604036 | 0.001743 | 0.001881 | 0.001847 |
| is_assignable_test.test | RUN | 0.189538 | 0.520629 | 0.898166 | 0.001926 | 0.001840 | 0.001928 |
| is_array_test.test | RUN | 0.148001 | 0.368096 | 0.594121 | 0.001950 | 0.001823 | 0.001896 |
| is_arithmetic_test.test | RUN | 0.181229 | 0.530829 | 0.968129 | 0.001746 | 0.002102 | 0.001702 |
| is_abstract_test.test | RUN | 0.350306 | 1.436430 | 3.290715 | 0.001794 | 0.001932 | 0.002072 |
| integral_constant_test.test | RUN | 0.021652 | 0.058472 | 0.066194 | 0.000862 | 0.000893 | 0.001928 |
| has_virtual_destructor_test.test | RUN | 0.164463 | 0.433313 | 0.699018 | 0.002104 | 0.002164 | 0.002059 |
| has_unary_plus_test.test | RUN | 0.322489 | 1.649027 | 2.589264 | 0.001978 | 0.001916 | 0.002171 |
| has_unary_minus_test.test | RUN | 0.313268 | 1.602684 | 2.506088 | 0.001870 | 0.001831 | 0.002106 |
| has_trivial_move_constructor_test.test | RUN | 0.217811 | 0.593439 | 1.229433 | 0.001709 | 0.001920 | 0.002094 |
| has_trivial_move_assign_test.test | RUN | 0.211841 | 0.634128 | 1.139776 | 0.002073 | 0.002046 | 0.002011 |
| has_trivial_destructor_test.test | RUN | 0.215349 | 0.633835 | 1.231132 | 0.002022 | 0.001911 | 0.001910 |
| has_trivial_copy_test.test | RUN | 0.216675 | 0.673682 | 1.259486 | 0.001942 | 0.002156 | 0.002221 |
| has_trivial_constr_test.test | RUN | 0.222193 | 0.664763 | 1.251352 | 0.001815 | 0.002098 | 0.002253 |
| has_trivial_assign_test.test | RUN | 0.215199 | 0.670230 | 1.233775 | 0.002186 | 0.002119 | 0.002174 |
| has_right_shift_test.test | RUN | 0.337788 | 1.198504 | 2.668335 | 0.001913 | 0.002020 | 0.001916 |
| has_right_shift_assign_test.test | RUN | 0.314518 | 1.159658 | 2.511404 | 0.001804 | 0.002108 | 0.001689 |
| has_prefix_classes3_test.test | RUN | 0.229506 | 0.682200 | 1.337902 | 0.001849 | 0.002134 | 0.002014 |
| has_prefix_classes2_test.test | RUN | 0.231438 | 0.651124 | 1.337102 | 0.001898 | 0.002060 | 0.001915 |
| has_prefix_classes1_test.test | RUN | 0.227361 | 0.683029 | 1.254533 | 0.001958 | 0.002136 | 0.002132 |
| has_prefix_classes0_test.test | RUN | 0.233901 | 0.692457 | 1.287634 | 0.001887 | 0.001874 | 0.002072 |
| has_pre_increment_test.test | RUN | 0.317090 | 1.572344 | 2.523666 | 0.001650 | 0.001838 | 0.001952 |
| has_pre_decrement_test.test | RUN | 0.314160 | 1.602856 | 2.501222 | 0.002046 | 0.002076 | 0.001540 |
| has_postfix_classes3_test.test | RUN | 0.232498 | 0.699528 | 1.349074 | 0.001697 | 0.001964 | 0.001951 |
| has_postfix_classes2_test.test | RUN | 0.227080 | 0.645685 | 1.282738 | 0.001886 | 0.001913 | 0.001934 |
| has_postfix_classes1_test.test | RUN | 0.227213 | 0.685615 | 1.305010 | 0.001863 | 0.002072 | 0.002038 |
| has_postfix_classes0_test.test | RUN | 0.224852 | 0.678432 | 1.329590 | 0.001942 | 0.002024 | 0.001994 |
| has_post_increment_test.test | RUN | 0.314212 | 1.594404 | 2.546168 | 0.001942 | 0.002094 | 0.001851 |
| has_post_decrement_test.test | RUN | 0.314229 | 1.616522 | 2.550799 | 0.001788 | 0.001932 | 0.001894 |
| has_plus_test.test | RUN | 0.318445 | 1.172623 | 2.505964 | 0.001860 | 0.001955 | 0.001987 |
| has_plus_assign_test.test | RUN | 0.327782 | 1.126887 | 2.547661 | 0.001866 | 0.001959 | 0.001685 |
| has_operator_new_test.test | RUN | 0.211877 | 0.614219 | 1.164413 | 0.002114 | 0.002053 | 0.001758 |
| has_nothrow_destructor_test.test | RUN | 0.213606 | 0.663590 | 1.219002 | 0.001719 | 0.002081 | 0.001772 |
| has_nothrow_copy_test.test | RUN | 0.211310 | 0.634430 | 1.201998 | 0.001904 | 0.001759 | 0.001967 |
| has_nothrow_constr_test.test | RUN | 0.195503 | 0.622813 | 1.211336 | 0.001974 | 0.002006 | 0.001856 |
| has_nothrow_assign_test.test | RUN | 0.204891 | 0.614597 | 1.199475 | 0.002056 | 0.002088 | 0.001953 |
| has_not_equal_to_test.test | RUN | 0.323977 | 1.538721 | 2.579534 | 0.002124 | 0.002116 | 0.002102 |
| has_negate_test.test | RUN | 0.304514 | 1.139416 | 2.435824 | 0.001770 | 0.001893 | 0.001978 |
| has_multiplies_test.test | RUN | 0.321842 | 1.127563 | 2.588265 | 0.001980 | 0.001915 | 0.001915 |
| has_multiplies_assign_test.test | RUN | 0.323202 | 1.143365 | 2.575553 | 0.001896 | 0.002074 | 0.001850 |
| has_modulus_test.test | RUN | 0.309439 | 1.135767 | 2.519431 | 0.002062 | 0.001895 | 0.002158 |
| has_modulus_assign_test.test | RUN | 0.314156 | 1.170912 | 2.509351 | 0.001849 | 0.001907 | 0.002054 |
| has_minus_test.test | RUN | 0.323474 | 1.143030 | 2.598189 | 0.001983 | 0.002234 | 0.002148 |
| has_minus_assign_test.test | RUN | 0.329491 | 1.143159 | 2.609692 | 0.002046 | 0.002098 | 0.002110 |
| has_logical_or_test.test | RUN | 0.319118 | 1.175881 | 2.518865 | 0.001936 | 0.002028 | 0.002054 |
| has_logical_not_test.test | RUN | 0.307015 | 1.138210 | 2.545765 | 0.001864 | 0.001814 | 0.002076 |
| has_logical_and_test.test | RUN | 0.320547 | 1.136454 | 2.549243 | 0.002118 | 0.002108 | 0.001970 |
| has_less_test.test | RUN | 0.323260 | 1.594937 | 2.564160 | 0.002060 | 0.002134 | 0.002090 |
| has_less_equal_test.test | RUN | 0.320519 | 1.533777 | 2.554053 | 0.002026 | 0.001607 | 0.002096 |
| has_left_shift_test.test | RUN | 0.356303 | 1.490719 | 3.164680 | 0.002070 | 0.001800 | 0.002128 |
| has_left_shift_assign_test.test | RUN | 0.311835 | 1.143767 | 2.574103 | 0.001944 | 0.002086 | 0.002060 |
| has_greater_test.test | RUN | 0.316528 | 1.567590 | 2.528860 | 0.001912 | 0.002052 | 0.001491 |
| has_greater_equal_test.test | RUN | 0.325882 | 1.499347 | 2.549884 | 0.002086 | 0.002158 | 0.002142 |
| has_equal_to_test.test | RUN | 0.320206 | 1.531886 | 2.605747 | 0.002062 | 0.002034 | 0.001858 |
| has_divides_test.test | RUN | 0.305729 | 1.145512 | 2.567902 | 0.002114 | 0.001970 | 0.001856 |
| has_divides_assign_test.test | RUN | 0.318743 | 1.139526 | 2.501560 | 0.001923 | 0.002130 | 0.001881 |
| has_dereference_test.test | RUN | 0.312887 | 1.140852 | 2.424163 | 0.002032 | 0.002074 | 0.002114 |
| has_complement_test.test | RUN | 0.309166 | 1.570281 | 2.563035 | 0.001876 | 0.002139 | 0.001941 |
| has_bit_xor_test.test | RUN | 0.315744 | 1.136565 | 2.569940 | 0.001914 | 0.002096 | 0.002018 |
| has_bit_xor_assign_test.test | RUN | 0.311326 | 1.135370 | 2.505059 | 0.002075 | 0.002108 | 0.001759 |
| has_bit_or_test.test | RUN | 0.324080 | 1.124628 | 2.486497 | 0.001974 | 0.002163 | 0.001848 |
| has_bit_or_assign_test.test | RUN | 0.325124 | 1.148905 | 2.567309 | 0.001959 | 0.002121 | 0.001732 |
| has_bit_and_test.test | RUN | 0.313284 | 1.154905 | 2.507313 | 0.002047 | 0.002082 | 0.001885 |
| has_bit_and_assign_test.test | RUN | 0.316305 | 1.129381 | 2.565109 | 0.002052 | 0.002057 | 0.002060 |
| has_binary_classes9_test.test | RUN | 0.341705 | 1.334177 | 2.782407 | 0.001943 | 0.002062 | 0.002158 |
| has_binary_classes8_test.test | RUN | 0.344116 | 1.358350 | 2.820731 | 0.001963 | 0.001836 | 0.001833 |
| has_binary_classes7_test.test | RUN | 0.338207 | 1.336615 | 2.821815 | 0.001954 | 0.002158 | 0.001786 |
| has_binary_classes6_test.test | RUN | 0.329725 | 1.311807 | 2.762337 | 0.002136 | 0.002129 | 0.001876 |
| has_binary_classes5_test.test | RUN | 0.334372 | 1.328782 | 2.770590 | 0.001866 | 0.002110 | 0.002072 |
| has_binary_classes4_test.test | RUN | 0.345797 | 1.392462 | 2.838937 | 0.001946 | 0.001956 | 0.001884 |
| has_binary_classes3_test.test | RUN | 0.346240 | 1.354721 | 2.847177 | 0.001941 | 0.002214 | 0.001782 |
| has_binary_classes2_test.test | RUN | 0.337905 | 1.363770 | 2.755309 | 0.002014 | 0.001984 | 0.002000 |
| has_binary_classes1_test.test | RUN | 0.341648 | 1.325238 | 2.742893 | 0.001731 | 0.002005 | 0.001641 |
| has_binary_classes0_test.test | RUN | 0.341557 | 1.366897 | 2.755550 | 0.001978 | 0.001759 | 0.002110 |
| function_traits_test.test | RUN | 0.155197 | 0.375894 | 0.617333 | 0.001960 | 0.002068 | 0.001920 |
| floating_point_promotion_test.test | RUN | 0.145721 | 0.339823 | 0.564290 | 0.001854 | 0.002102 | 0.001990 |
| extent_test.test | RUN | 0.145707 | 0.356283 | 0.600663 | 0.001617 | 0.001816 | 0.002088 |
| enable_if_test.test | RUN | 0.135144 | 0.292833 | 0.395397 | 0.001681 | 0.001755 | 0.002012 |
| disjunction_test.test | RUN | 0.143753 | 0.320852 | 0.467585 | 0.001904 | 0.001881 | 0.001880 |
| detected_test.test | RUN | 0.133036 | 0.302807 | 0.430961 | 0.002018 | 0.001810 | 0.001962 |
| detected_or_test.test | RUN | 0.141753 | 0.320628 | 0.503506 | 0.001870 | 0.001739 | 0.002059 |
| decay_test.test | RUN | 0.397541 | 1.265134 | 2.982356 | 0.001850 | 0.001819 | 0.001828 |
| cxx14_aliases_test.test | RUN | 0.223638 | 0.488265 | 0.698072 | 0.001684 | 0.002178 | 0.002064 |
| copy_reference_test.test | RUN | 0.147115 | 0.314667 | 0.501673 | 0.001842 | 0.001988 | 0.001843 |
| copy_cv_test.test | RUN | 0.146567 | 0.334482 | 0.493323 | 0.002020 | 0.001788 | 0.002086 |
| copy_cv_ref_test.test | RUN | 0.213969 | 0.573199 | 1.172804 | 0.001764 | 0.001723 | 0.002090 |
| conjunction_test.test | RUN | 0.142173 | 0.324974 | 0.505096 | 0.001988 | 0.001932 | 0.002051 |
| conditional_test.test | RUN | 0.137855 | 0.330193 | 0.486418 | 0.001686 | 0.001709 | 0.002010 |
| common_type_test.test | RUN | 0.189005 | 0.497591 | 0.991061 | 0.002094 | 0.001583 | 0.001758 |
| common_type_sfinae_test.test | RUN | 0.135535 | 0.304956 | 0.409927 | 0.001986 | 0.001842 | 0.001908 |
| common_type_sfinae2_test.test | RUN | 0.140430 | 0.319962 | 0.449729 | 0.001652 | 0.001788 | 0.001606 |
| common_type_6_test.test | RUN | 0.143267 | 0.335178 | 0.482964 | 0.001658 | 0.001746 | 0.001977 |
| common_type_5_test.test | RUN | 0.147680 | 0.324240 | 0.498821 | 0.002122 | 0.001838 | 0.001679 |
| common_type_4_test.test | RUN | 0.151039 | 0.358197 | 0.563975 | 0.001685 | 0.001708 | 0.001579 |
| common_type_3_test.test | RUN | 0.135556 | 0.301983 | 0.437532 | 0.002055 | 0.001618 | 0.001905 |
| common_type_2_test.test | RUN | 0.188194 | 0.488615 | 0.920817 | 0.001712 | 0.002102 | 0.001694 |
| alignment_of_test.test | RUN | 0.148988 | 0.386287 | 0.602297 | 0.001928 | 0.001770 | 0.001836 |
| alignment_of_a2_test.test | RUN | 0.151040 | 0.391209 | 0.608253 | 0.001988 | 0.001606 | 0.001794 |
| aligned_storage_test.test | RUN | 0.161806 | 0.390888 | 0.555282 | 0.002062 | 0.001945 | 0.001882 |
| aligned_storage_empy_test.test | RUN | 0.183733 | 0.436096 | 0.728132 | 0.001952 | 0.002122 | 0.001936 |
| aligned_storage_a2_test.test | RUN | 0.154424 | 0.378232 | 0.545052 | 0.002478 | 0.002210 | 0.002160 |
| add_volatile_test.test | RUN | 0.387997 | 1.102804 | 2.805049 | 0.001832 | 0.002056 | 0.002034 |
| add_rvalue_reference_test.test | RUN | 0.436964 | 1.269839 | 3.219019 | 0.001833 | 0.001822 | 0.002047 |
| add_reference_test.test | RUN | 0.410629 | 1.212651 | 3.223638 | 0.001833 | 0.002038 | 0.002014 |
| add_pointer_test.test | RUN | 0.248720 | 0.692810 | 1.653302 | 0.001929 | 0.001833 | 0.002054 |
| add_lvalue_reference_test.test | RUN | 0.400852 | 1.212770 | 3.192471 | 0.001871 | 0.001935 | 0.002072 |
| add_cv_test.test | RUN | 0.380490 | 1.135347 | 3.049824 | 0.001743 | 0.001745 | 0.001766 |
| add_const_test.test | RUN | 0.378511 | 1.185102 | 2.938286 | 0.001887 | 0.001936 | 0.002167 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.140072 | 0.298547 | 0.438103 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.138508 | 0.306152 | 0.456739 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.129939 | 0.290983 | 0.435067 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.131292 | 0.285284 | 0.398376 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.132073 | 0.291531 | 0.422034 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.135165 | 0.294159 | 0.380336 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.136215 | 0.283811 | 0.439683 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.133694 | 0.290238 | 0.417518 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.132805 | 0.285137 | 0.434969 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.133669 | 0.292818 | 0.423655 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.134625 | 0.285369 | 0.409997 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.133591 | 0.291539 | 0.411738 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.137891 | 0.286050 | 0.413928 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.138914 | 0.292722 | 0.417610 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.131571 | 0.291148 | 0.411876 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.133615 | 0.286864 | 0.412444 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.135392 | 0.289673 | 0.416066 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.136766 | 0.287575 | 0.426576 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.132056 | 0.299159 | 0.417061 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.133246 | 0.288331 | 0.407633 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.136386 | 0.295422 | 0.421600 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.135336 | 0.289468 | 0.430272 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.211071 | 0.627770 | 1.225141 | 0.001941 | 0.001976 | 0.001907 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.203270 | 0.624252 | 1.210658 | 0.001740 | 0.001849 | 0.001847 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.206441 | 0.625691 | 1.182289 | 0.002034 | 0.001608 | 0.001868 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.209055 | 0.617137 | 1.185336 | 0.001516 | 0.001583 | 0.001502 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.132265 | 0.420556 | 0.715013 | 0.001502 | 0.001514 | 0.001512 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.001×, 1.003× | 1.002× |
| clang | 1.032× | 1.027×, 1.037× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001453s | 0.001428s | 0.001435s | byte equality observed |
| add_cv_test.test | 10 | 0.001462s | 0.001449s | 0.001424s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001453s | 0.001441s | 0.001437s | byte equality observed |
| add_pointer_test.test | 10 | 0.001456s | 0.001407s | 0.001424s | byte equality observed |
| add_reference_test.test | 10 | 0.001447s | 0.001429s | 0.001426s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001452s | 0.001448s | 0.001440s | byte equality observed |
| add_volatile_test.test | 10 | 0.001453s | 0.001410s | 0.001466s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001588s | 0.001592s | 0.001582s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001444s | 0.001446s | 0.001438s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001566s | 0.001587s | 0.001594s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001440s | 0.001426s | 0.001470s | byte equality observed |
| alignment_of_test.test | 10 | 0.001435s | 0.001463s | 0.001451s | byte equality observed |
| common_type_2_test.test | 10 | 0.001439s | 0.001435s | 0.001455s | byte equality observed |
| common_type_3_test.test | 10 | 0.001454s | 0.001436s | 0.001439s | byte equality observed |
| common_type_4_test.test | 10 | 0.001449s | 0.001437s | 0.001412s | byte equality observed |
| common_type_5_test.test | 10 | 0.001432s | 0.001410s | 0.001432s | byte equality observed |
| common_type_6_test.test | 10 | 0.001419s | 0.001415s | 0.001458s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001416s | 0.001434s | 0.001457s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001430s | 0.001452s | 0.001431s | byte equality observed |
| common_type_test.test | 10 | 0.001420s | 0.001423s | 0.001409s | byte equality observed |
| conditional_test.test | 10 | 0.001430s | 0.001434s | 0.001439s | byte equality observed |
| conjunction_test.test | 10 | 0.001428s | 0.001438s | 0.001439s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001419s | 0.001424s | 0.001456s | byte equality observed |
| copy_cv_test.test | 10 | 0.001440s | 0.001438s | 0.001435s | byte equality observed |
| copy_reference_test.test | 10 | 0.001427s | 0.001413s | 0.001442s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001439s | 0.001408s | 0.001463s | byte equality observed |
| decay_test.test | 10 | 0.001435s | 0.001443s | 0.001417s | byte equality observed |
| detected_or_test.test | 10 | 0.001412s | 0.001458s | 0.001434s | byte equality observed |
| detected_test.test | 10 | 0.001431s | 0.001437s | 0.001433s | byte equality observed |
| disjunction_test.test | 10 | 0.001431s | 0.001435s | 0.001448s | byte equality observed |
| enable_if_test.test | 10 | 0.001441s | 0.001432s | 0.001455s | byte equality observed |
| extent_test.test | 10 | 0.001423s | 0.001419s | 0.001420s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001437s | 0.001427s | 0.001411s | byte equality observed |
| function_traits_test.test | 10 | 0.001420s | 0.001442s | 0.001443s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001418s | 0.001424s | 0.001464s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001425s | 0.001429s | 0.001429s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001419s | 0.001437s | 0.001436s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001428s | 0.001421s | 0.001445s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001438s | 0.001419s | 0.001443s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001442s | 0.001436s | 0.001436s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001439s | 0.001407s | 0.001433s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001442s | 0.001453s | 0.001443s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001439s | 0.001425s | 0.001433s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001413s | 0.001444s | 0.001452s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001439s | 0.001451s | 0.001420s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001433s | 0.001468s | 0.001435s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001422s | 0.001433s | 0.001443s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001452s | 0.001409s | 0.001442s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001436s | 0.001436s | 0.001446s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001444s | 0.001421s | 0.001438s | byte equality observed |
| has_complement_test.test | 10 | 0.001447s | 0.001406s | 0.001450s | byte equality observed |
| has_dereference_test.test | 10 | 0.001423s | 0.001429s | 0.001435s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001413s | 0.001432s | 0.001449s | byte equality observed |
| has_divides_test.test | 10 | 0.001423s | 0.001427s | 0.001427s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001436s | 0.001431s | 0.001419s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001410s | 0.001452s | 0.001437s | byte equality observed |
| has_greater_test.test | 10 | 0.001414s | 0.001430s | 0.001422s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001429s | 0.001455s | 0.001423s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001450s | 0.001439s | 0.001437s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001429s | 0.001436s | 0.001403s | byte equality observed |
| has_less_test.test | 10 | 0.001434s | 0.001429s | 0.001450s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001425s | 0.001416s | 0.001451s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001426s | 0.001448s | 0.001414s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001417s | 0.001419s | 0.001427s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001425s | 0.001431s | 0.001433s | byte equality observed |
| has_minus_test.test | 10 | 0.001427s | 0.001457s | 0.001442s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001429s | 0.001456s | 0.001438s | byte equality observed |
| has_modulus_test.test | 10 | 0.001435s | 0.001444s | 0.001428s | byte equality observed |
| has_multiplies_assign_test.test | 9 | 0.001426s | 0.001438s | 0.001441s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001419s | 0.001464s | 0.001436s | byte equality observed |
| has_negate_test.test | 10 | 0.001416s | 0.001413s | 0.001439s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001440s | 0.001444s | 0.001426s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001430s | 0.001423s | 0.001436s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001415s | 0.001438s | 0.001423s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001419s | 0.001439s | 0.001453s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001415s | 0.001441s | 0.001429s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001428s | 0.001436s | 0.001433s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001440s | 0.001452s | 0.001438s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001450s | 0.001426s | 0.001433s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001434s | 0.001463s | 0.001428s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001421s | 0.001433s | 0.001439s | byte equality observed |
| has_plus_test.test | 10 | 0.001416s | 0.001427s | 0.001438s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001431s | 0.001458s | 0.001429s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001447s | 0.001471s | 0.001440s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001411s | 0.001433s | 0.001447s | byte equality observed |
| has_postfix_classes1_test.test | 9 | 0.001423s | 0.001448s | 0.001428s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001423s | 0.001425s | 0.001456s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001422s | 0.001409s | 0.001419s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001433s | 0.001453s | 0.001458s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001424s | 0.001448s | 0.001448s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001430s | 0.001424s | 0.001438s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001420s | 0.001410s | 0.001433s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001434s | 0.001456s | 0.001419s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001420s | 0.001430s | 0.001405s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001429s | 0.001430s | 0.001451s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001418s | 0.001444s | 0.001455s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001516s | 0.001513s | 0.001542s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001511s | 0.001498s | 0.001541s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001517s | 0.001550s | 0.001576s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001427s | 0.001449s | 0.001452s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001438s | 0.001447s | 0.001431s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001432s | 0.001448s | 0.001432s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001435s | 0.001458s | 0.001424s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001427s | 0.001454s | 0.001424s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001431s | 0.001442s | 0.001423s | byte equality observed |
| integral_constant_test.test | 10 | 0.000659s | 0.000683s | 0.001422s | byte equality observed |
| is_abstract_test.test | 10 | 0.001439s | 0.001440s | 0.001408s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001427s | 0.001430s | 0.001435s | byte equality observed |
| is_array_test.test | 10 | 0.001419s | 0.001409s | 0.001437s | byte equality observed |
| is_assignable_test.test | 10 | 0.001419s | 0.001427s | 0.001445s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001428s | 0.001433s | 0.001426s | byte equality observed |
| is_base_of_test.test | 10 | 0.001418s | 0.001447s | 0.001451s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001429s | 0.001451s | 0.001442s | byte equality observed |
| is_class_test.test | 9 | 0.001440s | 0.001458s | 0.001440s | byte equality observed |
| is_complete_test.test | 10 | 0.001435s | 0.001419s | 0.001441s | byte equality observed |
| is_complex_test.test | 10 | 0.001441s | 0.001434s | 0.001435s | byte equality observed |
| is_compound_test.test | 10 | 0.001432s | 0.001419s | 0.001457s | byte equality observed |
| is_const_test.test | 8 | 0.001427s | 0.001422s | 0.001440s | byte equality observed |
| is_constructible_test.test | 10 | 0.001426s | 0.001444s | 0.001410s | byte equality observed |
| is_convertible_test.test | 10 | 0.001448s | 0.001431s | 0.001441s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001431s | 0.001442s | 0.001434s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001448s | 0.001433s | 0.001447s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001453s | 0.001430s | 0.001424s | byte equality observed |
| is_destructible_test.test | 10 | 0.001443s | 0.001427s | 0.001446s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001423s | 0.001445s | 0.001431s | byte equality observed |
| is_detected_test.test | 8 | 0.001441s | 0.001450s | 0.001430s | byte equality observed |
| is_empty_test.test | 10 | 0.001446s | 0.001430s | 0.001455s | byte equality observed |
| is_enum_test.test | 10 | 0.001425s | 0.001423s | 0.001445s | byte equality observed |
| is_final_test.test | 10 | 0.001403s | 0.001429s | 0.001442s | byte equality observed |
| is_float_test.test | 10 | 0.001433s | 0.001432s | 0.001427s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001413s | 0.001450s | 0.001429s | byte equality observed |
| is_function_test.test | 9 | 0.001423s | 0.001431s | 0.001440s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001413s | 0.001446s | 0.001436s | byte equality observed |
| is_integral_test.test | 10 | 0.001430s | 0.001436s | 0.001455s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001423s | 0.001425s | 0.001425s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001418s | 0.001420s | 0.001439s | byte equality observed |
| is_member_func_test.test | 10 | 0.001418s | 0.001429s | 0.001439s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001426s | 0.001425s | 0.001408s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001429s | 0.001407s | 0.001416s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001429s | 0.001442s | 0.001435s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001426s | 0.001420s | 0.001448s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001437s | 0.001467s | 0.001446s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001440s | 0.001432s | 0.001421s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001427s | 0.001435s | 0.001425s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001400s | 0.001430s | 0.001454s | byte equality observed |
| is_object_test.test | 10 | 0.001421s | 0.001413s | 0.001448s | byte equality observed |
| is_pod_test.test | 10 | 0.001435s | 0.001422s | 0.001448s | byte equality observed |
| is_pointer_test.test | 10 | 0.001421s | 0.001429s | 0.001427s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001434s | 0.001425s | 0.001434s | byte equality observed |
| is_reference_test.test | 10 | 0.001456s | 0.001438s | 0.001430s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001425s | 0.001449s | 0.001477s | byte equality observed |
| is_same_test.test | 10 | 0.001427s | 0.001403s | 0.001410s | byte equality observed |
| is_scalar_test.test | 10 | 0.001433s | 0.001432s | 0.001459s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001437s | 0.001427s | 0.001454s | byte equality observed |
| is_signed_test.test | 10 | 0.001438s | 0.001419s | 0.001445s | byte equality observed |
| is_stateless_test.test | 8 | 0.001419s | 0.001430s | 0.001445s | byte equality observed |
| is_swappable_test.test | 10 | 0.001451s | 0.001436s | 0.001471s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001484s | 0.001469s | 0.001508s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001439s | 0.001435s | 0.001485s | byte equality observed |
| is_union_test.test | 10 | 0.001425s | 0.001401s | 0.001452s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001417s | 0.001420s | 0.001461s | byte equality observed |
| is_unsigned_test.test | 9 | 0.001437s | 0.001435s | 0.001456s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001420s | 0.001434s | 0.001419s | byte equality observed |
| is_void_test.test | 10 | 0.001414s | 0.001419s | 0.001432s | byte equality observed |
| is_volatile_test.test | 10 | 0.001417s | 0.001407s | 0.001445s | byte equality observed |
| make_signed_test.test | 10 | 0.001447s | 0.001445s | 0.001440s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001421s | 0.001448s | 0.001435s | byte equality observed |
| make_void_test.test | 10 | 0.001444s | 0.001479s | 0.001458s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000666s | 0.000670s | 0.001439s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000670s | 0.000660s | 0.001455s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000676s | 0.000673s | 0.001461s | byte equality observed |
| negation_test.test | 10 | 0.001466s | 0.001463s | 0.001445s | byte equality observed |
| promote_basic_test.test | 10 | 0.000670s | 0.000664s | 0.001451s | byte equality observed |
| promote_enum_msvc_bug_test.test | 9 | 0.000666s | 0.000675s | 0.001422s | byte equality observed |
| promote_enum_test.test | 10 | 0.000652s | 0.000662s | 0.001433s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000667s | 0.000656s | 0.001447s | byte equality observed |
| rank_test.test | 10 | 0.001447s | 0.001453s | 0.001473s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001443s | 0.001451s | 0.001459s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001447s | 0.001415s | 0.001440s | byte equality observed |
| remove_const_test.test | 10 | 0.001443s | 0.001421s | 0.001445s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001437s | 0.001416s | 0.001423s | byte equality observed |
| remove_cv_test.test | 10 | 0.001423s | 0.001441s | 0.001473s | byte equality observed |
| remove_extent_test.test | 10 | 0.001418s | 0.001438s | 0.001482s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001451s | 0.001452s | 0.001431s | byte equality observed |
| remove_reference_test.test | 10 | 0.001440s | 0.001450s | 0.001430s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001427s | 0.001437s | 0.001451s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001416s | 0.001426s | 0.001429s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001424s | 0.001443s | 0.001424s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001421s | 0.001415s | 0.001419s | byte equality observed |
| tricky_incomplete_type_test.test | 9 | 0.001428s | 0.001438s | 0.001438s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001419s | 0.001432s | 0.001421s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001424s | 0.001435s | 0.001428s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001436s | 0.001442s | 0.001420s | byte equality observed |
| type_identity_test.test | 10 | 0.001444s | 0.001442s | 0.001422s | byte equality observed |
| type_traits_test.test | 10 | 0.000665s | 0.000669s | 0.001458s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001615s | 0.001622s | 0.001585s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
