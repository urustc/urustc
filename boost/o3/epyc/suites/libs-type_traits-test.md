# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.170005 | 0.458305 | 0.793622 | 0.002054 | 0.002145 | 0.001954 |
| type_traits_test.test | RUN | 0.246004 | 0.487137 | 0.810981 | 0.000711 | 0.000807 | 0.001668 |
| type_identity_test.test | RUN | 0.476959 | 1.794480 | 4.586422 | 0.001820 | 0.001730 | 0.002074 |
| tricky_rvalue_test.test | RUN | 0.157166 | 0.370210 | 0.603590 | 0.001899 | 0.001966 | 0.002134 |
| tricky_partial_spec_test.test | RUN | 0.201855 | 0.524370 | 1.044002 | 0.001770 | 0.001700 | 0.002103 |
| tricky_is_enum_test.test | RUN | 0.149276 | 0.346723 | 0.562741 | 0.001835 | 0.001915 | 0.002076 |
| tricky_incomplete_type_test.test | RUN | 0.257389 | 0.544330 | 0.922778 | 0.002154 | 0.001896 | 0.001970 |
| tricky_function_type_test.test | RUN | 0.212412 | 0.577521 | 1.086040 | 0.002194 | 0.002059 | 0.002015 |
| tricky_add_pointer_test.test | RUN | 0.322536 | 1.048310 | 2.570626 | 0.002036 | 0.002094 | 0.002011 |
| tricky_abstract_type_test.test | RUN | 0.170839 | 0.373761 | 0.598837 | 0.001912 | 0.002079 | 0.002132 |
| remove_volatile_test.test | RUN | 0.433119 | 1.456850 | 3.934870 | 0.002108 | 0.001856 | 0.002218 |
| remove_reference_test.test | RUN | 0.457041 | 1.545201 | 4.223704 | 0.002052 | 0.001894 | 0.002060 |
| remove_pointer_test.test | RUN | 0.457022 | 1.641676 | 4.422176 | 0.001972 | 0.001928 | 0.001605 |
| remove_extent_test.test | RUN | 0.458405 | 1.567440 | 4.101098 | 0.002494 | 0.002046 | 0.001911 |
| remove_cv_test.test | RUN | 0.446142 | 1.531563 | 4.257247 | 0.002212 | 0.002074 | 0.002137 |
| remove_cv_ref_test.test | RUN | 0.956398 | 3.640216 | 10.281668 | 0.001930 | 0.001773 | 0.002088 |
| remove_const_test.test | RUN | 0.428647 | 1.477674 | 3.971925 | 0.002078 | 0.002151 | 0.001688 |
| remove_bounds_test.test | RUN | 0.461795 | 1.571604 | 4.149773 | 0.002046 | 0.001748 | 0.002108 |
| remove_all_extents_test.test | RUN | 0.439111 | 1.513536 | 4.260364 | 0.002181 | 0.001888 | 0.002034 |
| rank_test.test | RUN | 0.163047 | 0.356113 | 0.559974 | 0.001678 | 0.001718 | 0.001766 |
| promote_mpl_test.test | RUN | 0.131543 | 0.314470 | 0.403829 | 0.000719 | 0.000894 | 0.001666 |
| promote_enum_test.test | RUN | 0.031223 | 0.076084 | 0.093064 | 0.000828 | 0.000949 | 0.001809 |
| promote_enum_msvc_bug_test.test | RUN | 0.027797 | 0.065733 | 0.075895 | 0.000751 | 0.000755 | 0.001679 |
| promote_basic_test.test | RUN | 0.033176 | 0.092910 | 0.101935 | 0.000796 | 0.000960 | 0.002108 |
| negation_test.test | RUN | 0.153202 | 0.336452 | 0.499043 | 0.001742 | 0.002024 | 0.001964 |
| mpl_interop_test3.test | RUN | 0.124428 | 0.301346 | 0.353016 | 0.000741 | 0.000827 | 0.001804 |
| mpl_interop_test2.test | RUN | 0.043593 | 0.081727 | 0.085537 | 0.000803 | 0.000780 | 0.002084 |
| mpl_interop_test1.test | RUN | 0.026232 | 0.062897 | 0.065205 | 0.000754 | 0.000879 | 0.002091 |
| make_void_test.test | RUN | 0.166838 | 0.367539 | 0.612540 | 0.001813 | 0.002120 | 0.001768 |
| make_unsigned_test.test | RUN | 0.192992 | 0.496005 | 0.868636 | 0.001771 | 0.001811 | 0.001883 |
| make_signed_test.test | RUN | 0.191867 | 0.489509 | 0.878591 | 0.001755 | 0.001967 | 0.002080 |
| is_volatile_test.test | RUN | 0.172152 | 0.419667 | 0.752785 | 0.001748 | 0.002018 | 0.001907 |
| is_void_test.test | RUN | 0.166307 | 0.381154 | 0.657228 | 0.001930 | 0.002130 | 0.002102 |
| is_virtual_base_of_test.test | RUN | 0.191860 | 0.485287 | 0.895114 | 0.001809 | 0.001699 | 0.001976 |
| is_unsigned_test.test | RUN | 0.171558 | 0.394981 | 0.672305 | 0.001626 | 0.001770 | 0.001716 |
| is_unscoped_enum_test.test | RUN | 0.163355 | 0.345207 | 0.568370 | 0.001976 | 0.001626 | 0.002054 |
| is_union_test.test | RUN | 0.181320 | 0.449508 | 0.771924 | 0.002108 | 0.002054 | 0.002036 |
| is_unbounded_array_test.test | RUN | 0.160008 | 0.379192 | 0.657293 | 0.001827 | 0.002199 | 0.002106 |
| is_trivially_copyable_test.test | RUN | 0.273123 | 0.806445 | 1.653549 | 0.001826 | 0.002002 | 0.002008 |
| is_swappable_test.test | RUN | 0.223448 | 0.609365 | 1.253569 | 0.001712 | 0.002046 | 0.002042 |
| is_stateless_test.test | RUN | 0.250010 | 0.712642 | 1.361765 | 0.001920 | 0.001818 | 0.002055 |
| is_signed_test.test | RUN | 0.172676 | 0.415327 | 0.698404 | 0.001814 | 0.002009 | 0.002226 |
| is_scoped_enum_test.test | RUN | 0.168156 | 0.357964 | 0.567665 | 0.001660 | 0.001932 | 0.001928 |
| is_scalar_test.test | RUN | 0.215558 | 0.658015 | 1.257746 | 0.002004 | 0.001769 | 0.001901 |
| is_same_test.test | RUN | 0.166753 | 0.383548 | 0.613751 | 0.001645 | 0.001773 | 0.002054 |
| is_rvalue_reference_test.test | RUN | 0.172860 | 0.433332 | 0.782614 | 0.001866 | 0.001756 | 0.001780 |
| is_reference_test.test | RUN | 0.173049 | 0.438247 | 0.755505 | 0.001809 | 0.001984 | 0.001543 |
| is_polymorphic_test.test | RUN | 0.175882 | 0.464345 | 0.796628 | 0.002079 | 0.001693 | 0.002102 |
| is_pointer_test.test | RUN | 0.176969 | 0.451105 | 0.793311 | 0.001948 | 0.001768 | 0.002264 |
| is_pod_test.test | RUN | 0.235718 | 0.734077 | 1.469692 | 0.001854 | 0.001965 | 0.002158 |
| is_object_test.test | RUN | 0.162565 | 0.385810 | 0.564088 | 0.001685 | 0.001684 | 0.002194 |
| is_nothrow_swappable_test.test | RUN | 0.230076 | 0.655396 | 1.413752 | 0.002064 | 0.001963 | 0.002092 |
| is_nothrow_move_constructible_test.test | RUN | 0.225311 | 0.691962 | 1.402335 | 0.001734 | 0.001866 | 0.001619 |
| is_nothrow_move_assignable_test.test | RUN | 0.224879 | 0.708778 | 1.417034 | 0.001754 | 0.002120 | 0.001972 |
| is_noncopyable_test.test | RUN | 0.163638 | 0.385831 | 0.618002 | 0.001858 | 0.001943 | 0.001642 |
| is_member_pointer_test.test | RUN | 0.160978 | 0.381284 | 0.613410 | 0.001930 | 0.001794 | 0.002094 |
| is_member_obj_test.test | RUN | 0.163441 | 0.374400 | 0.654381 | 0.001660 | 0.001726 | 0.001782 |
| is_member_func_test.test | RUN | 0.170316 | 0.431419 | 0.715077 | 0.002016 | 0.001823 | 0.001777 |
| is_lvalue_reference_test.test | RUN | 0.173837 | 0.435843 | 0.752260 | 0.001644 | 0.001918 | 0.002094 |
| is_list_constructible_test.test | RUN | 0.193481 | 0.512924 | 0.867233 | 0.002028 | 0.001763 | 0.002096 |
| is_integral_test.test | RUN | 0.196161 | 0.615331 | 1.168865 | 0.001872 | 0.001924 | 0.001712 |
| is_fundamental_test.test | RUN | 0.199424 | 0.647440 | 1.199686 | 0.001778 | 0.001932 | 0.001868 |
| is_function_test.test | RUN | 0.170069 | 0.425247 | 0.698862 | 0.001795 | 0.001917 | 0.001958 |
| is_floating_point_test.test | RUN | 0.171237 | 0.429856 | 0.789889 | 0.002084 | 0.002028 | 0.001970 |
| is_float_test.test | RUN | 0.172678 | 0.433663 | 0.767501 | 0.001510 | 0.001762 | 0.002080 |
| is_final_test.test | RUN | 0.170965 | 0.433623 | 0.802365 | 0.001764 | 0.001590 | 0.001908 |
| is_enum_test.test | RUN | 0.159944 | 0.365868 | 0.600280 | 0.001756 | 0.001884 | 0.001945 |
| is_empty_test.test | RUN | 0.168196 | 0.404302 | 0.685711 | 0.001920 | 0.001877 | 0.002039 |
| is_detected_test.test | RUN | 0.154732 | 0.346673 | 0.550825 | 0.002038 | 0.001822 | 0.002148 |
| is_detected_exact_test.test | RUN | 0.160888 | 0.345580 | 0.515836 | 0.001811 | 0.001986 | 0.002050 |
| is_destructible_test.test | RUN | 0.229330 | 0.684509 | 1.385864 | 0.001850 | 0.002172 | 0.002012 |
| is_default_constr_test.test | RUN | 0.227342 | 0.720133 | 1.384221 | 0.002034 | 0.001878 | 0.002097 |
| is_copy_constructible_test.test | RUN | 0.245091 | 0.779802 | 1.547733 | 0.001816 | 0.002151 | 0.002005 |
| is_copy_assignable_test.test | RUN | 0.242182 | 0.719556 | 1.490519 | 0.001712 | 0.002159 | 0.001728 |
| is_convertible_test.test | RUN | 0.236652 | 0.654170 | 1.227903 | 0.001798 | 0.002126 | 0.001930 |
| is_constructible_test.test | RUN | 0.188120 | 0.478565 | 0.869609 | 0.001779 | 0.001830 | 0.001720 |
| is_const_test.test | RUN | 0.169257 | 0.415355 | 0.705534 | 0.001912 | 0.001809 | 0.001946 |
| is_compound_test.test | RUN | 0.159896 | 0.343472 | 0.594711 | 0.001718 | 0.002018 | 0.001857 |
| is_complex_test.test | RUN | 0.212403 | 0.467426 | 0.843730 | 0.001922 | 0.002162 | 0.001760 |
| is_complete_test.test | RUN | 0.181530 | 0.503484 | 0.919703 | 0.001854 | 0.001869 | 0.002050 |
| is_class_test.test | RUN | 0.175104 | 0.431818 | 0.771576 | 0.001841 | 0.001767 | 0.001634 |
| is_bounded_array_test.test | RUN | 0.164594 | 0.397296 | 0.671971 | 0.001493 | 0.001898 | 0.001845 |
| is_base_of_test.test | RUN | 0.175113 | 0.412678 | 0.750034 | 0.001973 | 0.002222 | 0.001771 |
| is_base_and_derived_test.test | RUN | 0.165137 | 0.422224 | 0.717480 | 0.001860 | 0.002050 | 0.001705 |
| is_assignable_test.test | RUN | 0.211493 | 0.609809 | 1.124862 | 0.001876 | 0.002227 | 0.001912 |
| is_array_test.test | RUN | 0.169149 | 0.422728 | 0.730062 | 0.001789 | 0.001995 | 0.002020 |
| is_arithmetic_test.test | RUN | 0.204414 | 0.633966 | 1.221627 | 0.001883 | 0.002234 | 0.002025 |
| is_abstract_test.test | RUN | 0.389227 | 1.728749 | 3.840560 | 0.002132 | 0.001932 | 0.002120 |
| integral_constant_test.test | RUN | 0.024251 | 0.063305 | 0.064213 | 0.001052 | 0.000877 | 0.001716 |
| has_virtual_destructor_test.test | RUN | 0.176284 | 0.484504 | 0.879584 | 0.002034 | 0.002204 | 0.002036 |
| has_unary_plus_test.test | RUN | 0.361476 | 1.959795 | 2.996827 | 0.002072 | 0.002208 | 0.002071 |
| has_unary_minus_test.test | RUN | 0.343141 | 1.885723 | 2.992664 | 0.001755 | 0.002099 | 0.002104 |
| has_trivial_move_constructor_test.test | RUN | 0.248772 | 0.740672 | 1.479656 | 0.002056 | 0.001600 | 0.001913 |
| has_trivial_move_assign_test.test | RUN | 0.245399 | 0.649194 | 1.330542 | 0.002039 | 0.001918 | 0.002146 |
| has_trivial_destructor_test.test | RUN | 0.231131 | 0.688084 | 1.429720 | 0.002042 | 0.001864 | 0.002112 |
| has_trivial_copy_test.test | RUN | 0.234816 | 0.826155 | 1.526219 | 0.001695 | 0.002497 | 0.002298 |
| has_trivial_constr_test.test | RUN | 0.247332 | 0.801771 | 1.529813 | 0.002008 | 0.001840 | 0.002224 |
| has_trivial_assign_test.test | RUN | 0.238073 | 0.787418 | 1.509055 | 0.002205 | 0.001820 | 0.002192 |
| has_right_shift_test.test | RUN | 0.383170 | 1.486220 | 3.128976 | 0.001810 | 0.002174 | 0.002104 |
| has_right_shift_assign_test.test | RUN | 0.355935 | 1.329033 | 2.994230 | 0.001743 | 0.002122 | 0.002172 |
| has_prefix_classes3_test.test | RUN | 0.260896 | 0.769071 | 1.608605 | 0.001828 | 0.002204 | 0.001930 |
| has_prefix_classes2_test.test | RUN | 0.257080 | 0.757798 | 1.560012 | 0.001998 | 0.001821 | 0.001672 |
| has_prefix_classes1_test.test | RUN | 0.253952 | 0.804785 | 1.532647 | 0.002174 | 0.001836 | 0.002114 |
| has_prefix_classes0_test.test | RUN | 0.259686 | 0.786234 | 1.557164 | 0.001956 | 0.001882 | 0.002136 |
| has_pre_increment_test.test | RUN | 0.352301 | 1.887569 | 3.008724 | 0.002163 | 0.001734 | 0.001593 |
| has_pre_decrement_test.test | RUN | 0.352225 | 1.831923 | 2.993154 | 0.002102 | 0.002226 | 0.001962 |
| has_postfix_classes3_test.test | RUN | 0.248039 | 0.803623 | 1.596006 | 0.002160 | 0.002318 | 0.001904 |
| has_postfix_classes2_test.test | RUN | 0.260697 | 0.793614 | 1.502079 | 0.001814 | 0.001988 | 0.001781 |
| has_postfix_classes1_test.test | RUN | 0.259994 | 0.807990 | 1.582489 | 0.002111 | 0.002236 | 0.002117 |
| has_postfix_classes0_test.test | RUN | 0.248775 | 0.810088 | 1.584919 | 0.001870 | 0.001901 | 0.001911 |
| has_post_increment_test.test | RUN | 0.354447 | 1.893803 | 2.986400 | 0.002014 | 0.001848 | 0.002104 |
| has_post_decrement_test.test | RUN | 0.353423 | 1.938148 | 3.015384 | 0.001850 | 0.001684 | 0.002251 |
| has_plus_test.test | RUN | 0.351089 | 1.304066 | 3.023832 | 0.002056 | 0.001889 | 0.001830 |
| has_plus_assign_test.test | RUN | 0.363022 | 1.275662 | 3.029518 | 0.001926 | 0.001955 | 0.001980 |
| has_operator_new_test.test | RUN | 0.232069 | 0.692060 | 1.400529 | 0.002151 | 0.002134 | 0.001910 |
| has_nothrow_destructor_test.test | RUN | 0.245159 | 0.790231 | 1.534369 | 0.001862 | 0.002088 | 0.001967 |
| has_nothrow_copy_test.test | RUN | 0.230789 | 0.725536 | 1.473706 | 0.001972 | 0.001848 | 0.001888 |
| has_nothrow_constr_test.test | RUN | 0.227275 | 0.730704 | 1.437016 | 0.002120 | 0.002160 | 0.001529 |
| has_nothrow_assign_test.test | RUN | 0.222316 | 0.704917 | 1.431640 | 0.002140 | 0.002149 | 0.002180 |
| has_not_equal_to_test.test | RUN | 0.359576 | 1.879344 | 3.091764 | 0.001972 | 0.002114 | 0.002068 |
| has_negate_test.test | RUN | 0.345969 | 1.285215 | 2.858891 | 0.002008 | 0.001772 | 0.001774 |
| has_multiplies_test.test | RUN | 0.356167 | 1.313403 | 2.943131 | 0.002004 | 0.001961 | 0.001488 |
| has_multiplies_assign_test.test | RUN | 0.360211 | 1.290500 | 3.037102 | 0.002070 | 0.001938 | 0.002167 |
| has_modulus_test.test | RUN | 0.362775 | 1.349620 | 3.031286 | 0.002082 | 0.001788 | 0.002064 |
| has_modulus_assign_test.test | RUN | 0.344837 | 1.320161 | 3.032824 | 0.001926 | 0.002016 | 0.001697 |
| has_minus_test.test | RUN | 0.362258 | 1.288344 | 3.044436 | 0.002128 | 0.001631 | 0.001640 |
| has_minus_assign_test.test | RUN | 0.355260 | 1.279661 | 3.047536 | 0.001848 | 0.001934 | 0.001924 |
| has_logical_or_test.test | RUN | 0.346083 | 1.387076 | 3.078091 | 0.001924 | 0.001834 | 0.002159 |
| has_logical_not_test.test | RUN | 0.351619 | 1.352865 | 2.952034 | 0.001976 | 0.001906 | 0.001750 |
| has_logical_and_test.test | RUN | 0.358413 | 1.323869 | 3.025351 | 0.001959 | 0.002302 | 0.001934 |
| has_less_test.test | RUN | 0.347559 | 1.825706 | 3.030926 | 0.001996 | 0.002234 | 0.001896 |
| has_less_equal_test.test | RUN | 0.353538 | 1.896862 | 3.093070 | 0.002068 | 0.001668 | 0.002075 |
| has_left_shift_test.test | RUN | 0.404993 | 1.709684 | 3.599466 | 0.002164 | 0.002028 | 0.002154 |
| has_left_shift_assign_test.test | RUN | 0.359877 | 1.326215 | 3.011000 | 0.002060 | 0.001804 | 0.001826 |
| has_greater_test.test | RUN | 0.341822 | 1.862987 | 3.110993 | 0.002148 | 0.002106 | 0.002210 |
| has_greater_equal_test.test | RUN | 0.364657 | 1.791496 | 3.059347 | 0.001982 | 0.001682 | 0.002077 |
| has_equal_to_test.test | RUN | 0.351269 | 1.786653 | 3.048637 | 0.001789 | 0.002194 | 0.001950 |
| has_divides_test.test | RUN | 0.348865 | 1.310729 | 2.937436 | 0.001748 | 0.002138 | 0.002218 |
| has_divides_assign_test.test | RUN | 0.360794 | 1.332556 | 3.055608 | 0.002072 | 0.002148 | 0.002118 |
| has_dereference_test.test | RUN | 0.351115 | 1.396495 | 2.923814 | 0.002156 | 0.002142 | 0.002090 |
| has_complement_test.test | RUN | 0.353437 | 1.914191 | 2.987980 | 0.001730 | 0.002122 | 0.001934 |
| has_bit_xor_test.test | RUN | 0.344136 | 1.329686 | 2.961667 | 0.001790 | 0.002003 | 0.002058 |
| has_bit_xor_assign_test.test | RUN | 0.347338 | 1.405722 | 3.023823 | 0.002102 | 0.001818 | 0.002115 |
| has_bit_or_test.test | RUN | 0.362398 | 1.370793 | 3.024593 | 0.001816 | 0.002174 | 0.002160 |
| has_bit_or_assign_test.test | RUN | 0.350042 | 1.312180 | 3.016139 | 0.002066 | 0.002126 | 0.001732 |
| has_bit_and_test.test | RUN | 0.357128 | 1.355598 | 2.995260 | 0.002013 | 0.002100 | 0.002046 |
| has_bit_and_assign_test.test | RUN | 0.346225 | 1.386729 | 3.035890 | 0.002059 | 0.001924 | 0.001914 |
| has_binary_classes9_test.test | RUN | 0.386138 | 1.579442 | 3.318831 | 0.001898 | 0.002201 | 0.002074 |
| has_binary_classes8_test.test | RUN | 0.384459 | 1.587481 | 3.272498 | 0.002118 | 0.002133 | 0.001923 |
| has_binary_classes7_test.test | RUN | 0.376177 | 1.621896 | 3.314840 | 0.002032 | 0.002130 | 0.002148 |
| has_binary_classes6_test.test | RUN | 0.368459 | 1.520930 | 3.223997 | 0.002184 | 0.001878 | 0.002162 |
| has_binary_classes5_test.test | RUN | 0.377482 | 1.525396 | 3.327039 | 0.002096 | 0.001880 | 0.002114 |
| has_binary_classes4_test.test | RUN | 0.382304 | 1.570765 | 3.323092 | 0.001779 | 0.002082 | 0.001694 |
| has_binary_classes3_test.test | RUN | 0.384682 | 1.601649 | 3.286573 | 0.001788 | 0.002041 | 0.002190 |
| has_binary_classes2_test.test | RUN | 0.374876 | 1.593456 | 3.311117 | 0.002092 | 0.002165 | 0.002106 |
| has_binary_classes1_test.test | RUN | 0.387554 | 1.542935 | 3.260032 | 0.001991 | 0.002026 | 0.001650 |
| has_binary_classes0_test.test | RUN | 0.381809 | 1.589641 | 3.281162 | 0.001912 | 0.002107 | 0.002126 |
| function_traits_test.test | RUN | 0.164822 | 0.392646 | 0.738556 | 0.001863 | 0.001753 | 0.001959 |
| floating_point_promotion_test.test | RUN | 0.160878 | 0.391870 | 0.692530 | 0.001784 | 0.001932 | 0.002197 |
| extent_test.test | RUN | 0.175786 | 0.395475 | 0.729567 | 0.001960 | 0.001688 | 0.001897 |
| enable_if_test.test | RUN | 0.161736 | 0.343452 | 0.507104 | 0.001758 | 0.001910 | 0.002052 |
| disjunction_test.test | RUN | 0.164036 | 0.369450 | 0.572824 | 0.001781 | 0.002098 | 0.001856 |
| detected_test.test | RUN | 0.149305 | 0.332902 | 0.543759 | 0.001791 | 0.002110 | 0.001742 |
| detected_or_test.test | RUN | 0.162057 | 0.355501 | 0.594146 | 0.001990 | 0.002051 | 0.001778 |
| decay_test.test | RUN | 0.429292 | 1.477107 | 3.602893 | 0.002094 | 0.001758 | 0.001989 |
| cxx14_aliases_test.test | RUN | 0.258206 | 0.515770 | 0.984978 | 0.001901 | 0.002023 | 0.001838 |
| copy_reference_test.test | RUN | 0.162823 | 0.357399 | 0.538688 | 0.001911 | 0.002050 | 0.002022 |
| copy_cv_test.test | RUN | 0.164307 | 0.364882 | 0.618622 | 0.002078 | 0.002079 | 0.001741 |
| copy_cv_ref_test.test | RUN | 0.226404 | 0.653533 | 1.491532 | 0.001700 | 0.001768 | 0.002046 |
| conjunction_test.test | RUN | 0.161625 | 0.366440 | 0.584006 | 0.001770 | 0.001990 | 0.001877 |
| conditional_test.test | RUN | 0.161357 | 0.355226 | 0.567362 | 0.002030 | 0.001820 | 0.001633 |
| common_type_test.test | RUN | 0.218905 | 0.564485 | 1.146846 | 0.001898 | 0.001715 | 0.002022 |
| common_type_sfinae_test.test | RUN | 0.153514 | 0.342378 | 0.547298 | 0.001954 | 0.001817 | 0.002162 |
| common_type_sfinae2_test.test | RUN | 0.161578 | 0.347065 | 0.602634 | 0.001908 | 0.001867 | 0.001837 |
| common_type_6_test.test | RUN | 0.158849 | 0.369444 | 0.588063 | 0.001949 | 0.001864 | 0.001772 |
| common_type_5_test.test | RUN | 0.168664 | 0.357216 | 0.594413 | 0.001950 | 0.001937 | 0.001734 |
| common_type_4_test.test | RUN | 0.178810 | 0.392092 | 0.697373 | 0.001687 | 0.001710 | 0.002136 |
| common_type_3_test.test | RUN | 0.152833 | 0.335619 | 0.533065 | 0.001972 | 0.001809 | 0.001918 |
| common_type_2_test.test | RUN | 0.218986 | 0.553372 | 1.137463 | 0.002065 | 0.002108 | 0.002063 |
| alignment_of_test.test | RUN | 0.179763 | 0.420758 | 0.702637 | 0.002114 | 0.001871 | 0.001524 |
| alignment_of_a2_test.test | RUN | 0.164817 | 0.436789 | 0.698151 | 0.001792 | 0.001782 | 0.001998 |
| aligned_storage_test.test | RUN | 0.172116 | 0.408561 | 0.653269 | 0.001914 | 0.002136 | 0.001912 |
| aligned_storage_empy_test.test | RUN | 0.205201 | 0.475374 | 0.879454 | 0.001885 | 0.002176 | 0.002218 |
| aligned_storage_a2_test.test | RUN | 0.178597 | 0.408420 | 0.644061 | 0.001882 | 0.002288 | 0.002424 |
| add_volatile_test.test | RUN | 0.386794 | 1.285075 | 3.345165 | 0.002024 | 0.002088 | 0.002056 |
| add_rvalue_reference_test.test | RUN | 0.432879 | 1.468505 | 3.821459 | 0.002102 | 0.001884 | 0.001942 |
| add_reference_test.test | RUN | 0.422208 | 1.431699 | 3.775934 | 0.002046 | 0.002116 | 0.002080 |
| add_pointer_test.test | RUN | 0.271995 | 0.785244 | 1.968295 | 0.002128 | 0.001807 | 0.002146 |
| add_lvalue_reference_test.test | RUN | 0.421570 | 1.478916 | 3.722913 | 0.001974 | 0.001933 | 0.002130 |
| add_cv_test.test | RUN | 0.410112 | 1.313515 | 3.627523 | 0.002064 | 0.001845 | 0.002193 |
| add_const_test.test | RUN | 0.410304 | 1.309822 | 3.594361 | 0.002033 | 0.001880 | 0.002225 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.147170 | 0.332865 | 0.522682 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.153655 | 0.337345 | 0.562064 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.141665 | 0.312502 | 0.520491 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.151315 | 0.316173 | 0.471790 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.151895 | 0.318587 | 0.488691 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.147844 | 0.316485 | 0.491370 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.149533 | 0.329952 | 0.508198 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.150568 | 0.325338 | 0.504748 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.149105 | 0.332554 | 0.530411 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.149301 | 0.325748 | 0.532071 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.148127 | 0.327623 | 0.508775 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.153385 | 0.318892 | 0.492705 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.150735 | 0.331128 | 0.518183 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.150725 | 0.323138 | 0.534868 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.148111 | 0.323754 | 0.507816 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.154299 | 0.316078 | 0.501514 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.149380 | 0.323121 | 0.518751 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.153257 | 0.322229 | 0.538246 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.148663 | 0.328338 | 0.506908 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.151163 | 0.323068 | 0.512783 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.152598 | 0.322015 | 0.528566 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.151911 | 0.330388 | 0.531466 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.242803 | 0.733946 | 1.455697 | 0.001918 | 0.002148 | 0.001859 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.241101 | 0.712533 | 1.407879 | 0.002090 | 0.001859 | 0.002143 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.234195 | 0.728589 | 1.472856 | 0.001860 | 0.001510 | 0.001368 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.238087 | 0.709811 | 1.444466 | 0.001649 | 0.001586 | 0.001513 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.159098 | 0.513109 | 0.852221 | 0.001544 | 0.001580 | 0.001611 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.007×, 0.996× | 0.989× |
| clang | 1.021× | 1.017×, 1.025× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001472s | 0.001436s | 0.001417s | byte equality observed |
| add_cv_test.test | 10 | 0.001423s | 0.001445s | 0.001472s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001436s | 0.001439s | 0.001444s | byte equality observed |
| add_pointer_test.test | 10 | 0.001429s | 0.001454s | 0.001421s | byte equality observed |
| add_reference_test.test | 10 | 0.001453s | 0.001421s | 0.001435s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001443s | 0.001428s | 0.001448s | byte equality observed |
| add_volatile_test.test | 10 | 0.001456s | 0.001423s | 0.001478s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001586s | 0.001598s | 0.001612s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001450s | 0.001422s | 0.001460s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001601s | 0.001632s | 0.001599s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001433s | 0.001444s | 0.001479s | byte equality observed |
| alignment_of_test.test | 10 | 0.001436s | 0.001455s | 0.001467s | byte equality observed |
| common_type_2_test.test | 10 | 0.001458s | 0.001445s | 0.001448s | byte equality observed |
| common_type_3_test.test | 10 | 0.001411s | 0.001440s | 0.001433s | byte equality observed |
| common_type_4_test.test | 10 | 0.001441s | 0.001434s | 0.001453s | byte equality observed |
| common_type_5_test.test | 10 | 0.001446s | 0.001433s | 0.001467s | byte equality observed |
| common_type_6_test.test | 9 | 0.001465s | 0.001458s | 0.001416s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001449s | 0.001430s | 0.001447s | byte equality observed |
| common_type_sfinae_test.test | 9 | 0.001440s | 0.001452s | 0.001460s | byte equality observed |
| common_type_test.test | 10 | 0.001420s | 0.001454s | 0.001428s | byte equality observed |
| conditional_test.test | 10 | 0.001447s | 0.001453s | 0.001424s | byte equality observed |
| conjunction_test.test | 10 | 0.001451s | 0.001447s | 0.001401s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001424s | 0.001485s | 0.001444s | byte equality observed |
| copy_cv_test.test | 10 | 0.001425s | 0.001454s | 0.001426s | byte equality observed |
| copy_reference_test.test | 10 | 0.001468s | 0.001445s | 0.001458s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001440s | 0.001451s | 0.001430s | byte equality observed |
| decay_test.test | 10 | 0.001458s | 0.001445s | 0.001414s | byte equality observed |
| detected_or_test.test | 10 | 0.001439s | 0.001455s | 0.001416s | byte equality observed |
| detected_test.test | 10 | 0.001436s | 0.001444s | 0.001427s | byte equality observed |
| disjunction_test.test | 10 | 0.001439s | 0.001437s | 0.001440s | byte equality observed |
| enable_if_test.test | 10 | 0.001421s | 0.001452s | 0.001466s | byte equality observed |
| extent_test.test | 10 | 0.001430s | 0.001418s | 0.001439s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001443s | 0.001432s | 0.001411s | byte equality observed |
| function_traits_test.test | 10 | 0.001441s | 0.001428s | 0.001459s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001468s | 0.001443s | 0.001426s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001417s | 0.001440s | 0.001464s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001443s | 0.001448s | 0.001433s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001449s | 0.001432s | 0.001397s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001427s | 0.001430s | 0.001433s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001442s | 0.001410s | 0.001442s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001437s | 0.001448s | 0.001451s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001435s | 0.001420s | 0.001441s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001447s | 0.001451s | 0.001439s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001429s | 0.001444s | 0.001452s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001439s | 0.001448s | 0.001433s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001444s | 0.001418s | 0.001433s | byte equality observed |
| has_bit_or_assign_test.test | 9 | 0.001427s | 0.001438s | 0.001438s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001447s | 0.001461s | 0.001457s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001420s | 0.001435s | 0.001436s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001441s | 0.001427s | 0.001426s | byte equality observed |
| has_complement_test.test | 10 | 0.001428s | 0.001452s | 0.001438s | byte equality observed |
| has_dereference_test.test | 10 | 0.001443s | 0.001451s | 0.001402s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001434s | 0.001430s | 0.001416s | byte equality observed |
| has_divides_test.test | 10 | 0.001424s | 0.001435s | 0.001428s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001447s | 0.001424s | 0.001414s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001445s | 0.001449s | 0.001426s | byte equality observed |
| has_greater_test.test | 10 | 0.001455s | 0.001462s | 0.001427s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001446s | 0.001425s | 0.001409s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001434s | 0.001447s | 0.001426s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001439s | 0.001446s | 0.001430s | byte equality observed |
| has_less_test.test | 10 | 0.001438s | 0.001418s | 0.001452s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001412s | 0.001430s | 0.001427s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001432s | 0.001429s | 0.001427s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001436s | 0.001441s | 0.001442s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001443s | 0.001470s | 0.001434s | byte equality observed |
| has_minus_test.test | 10 | 0.001429s | 0.001435s | 0.001462s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001446s | 0.001451s | 0.001459s | byte equality observed |
| has_modulus_test.test | 9 | 0.001424s | 0.001453s | 0.001413s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001418s | 0.001464s | 0.001429s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001440s | 0.001411s | 0.001468s | byte equality observed |
| has_negate_test.test | 10 | 0.001439s | 0.001430s | 0.001430s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001458s | 0.001452s | 0.001475s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001434s | 0.001445s | 0.001459s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001450s | 0.001460s | 0.001463s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001439s | 0.001422s | 0.001406s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001444s | 0.001467s | 0.001423s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001451s | 0.001423s | 0.001430s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001449s | 0.001421s | 0.001443s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001426s | 0.001439s | 0.001433s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001451s | 0.001466s | 0.001450s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001462s | 0.001436s | 0.001425s | byte equality observed |
| has_plus_test.test | 10 | 0.001424s | 0.001433s | 0.001456s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001425s | 0.001444s | 0.001428s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001460s | 0.001433s | 0.001409s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001455s | 0.001441s | 0.001463s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001413s | 0.001444s | 0.001428s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001433s | 0.001411s | 0.001449s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001433s | 0.001452s | 0.001432s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001432s | 0.001453s | 0.001439s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001409s | 0.001454s | 0.001423s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001430s | 0.001438s | 0.001415s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001437s | 0.001455s | 0.001474s | byte equality observed |
| has_prefix_classes2_test.test | 9 | 0.001437s | 0.001445s | 0.001441s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001424s | 0.001433s | 0.001427s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001416s | 0.001421s | 0.001448s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001460s | 0.001478s | 0.001429s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001536s | 0.001523s | 0.001536s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001504s | 0.001502s | 0.001534s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001555s | 0.001514s | 0.001543s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001446s | 0.001461s | 0.001423s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001427s | 0.001430s | 0.001485s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001454s | 0.001456s | 0.001434s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001458s | 0.001438s | 0.001401s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001421s | 0.001474s | 0.001440s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001436s | 0.001460s | 0.001443s | byte equality observed |
| integral_constant_test.test | 10 | 0.000673s | 0.000666s | 0.001454s | byte equality observed |
| is_abstract_test.test | 10 | 0.001444s | 0.001453s | 0.001414s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001443s | 0.001437s | 0.001459s | byte equality observed |
| is_array_test.test | 10 | 0.001434s | 0.001405s | 0.001415s | byte equality observed |
| is_assignable_test.test | 10 | 0.001441s | 0.001427s | 0.001430s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001444s | 0.001412s | 0.001439s | byte equality observed |
| is_base_of_test.test | 10 | 0.001426s | 0.001426s | 0.001436s | byte equality observed |
| is_bounded_array_test.test | 8 | 0.001424s | 0.001436s | 0.001423s | byte equality observed |
| is_class_test.test | 9 | 0.001416s | 0.001458s | 0.001404s | byte equality observed |
| is_complete_test.test | 10 | 0.001432s | 0.001395s | 0.001421s | byte equality observed |
| is_complex_test.test | 10 | 0.001429s | 0.001461s | 0.001412s | byte equality observed |
| is_compound_test.test | 10 | 0.001434s | 0.001429s | 0.001416s | byte equality observed |
| is_const_test.test | 10 | 0.001425s | 0.001453s | 0.001426s | byte equality observed |
| is_constructible_test.test | 10 | 0.001442s | 0.001455s | 0.001423s | byte equality observed |
| is_convertible_test.test | 10 | 0.001438s | 0.001450s | 0.001413s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001444s | 0.001442s | 0.001423s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001437s | 0.001452s | 0.001423s | byte equality observed |
| is_default_constr_test.test | 7 | 0.001447s | 0.001435s | 0.001461s | byte equality observed |
| is_destructible_test.test | 9 | 0.001452s | 0.001439s | 0.001424s | byte equality observed |
| is_detected_exact_test.test | 9 | 0.001440s | 0.001446s | 0.001433s | byte equality observed |
| is_detected_test.test | 10 | 0.001435s | 0.001447s | 0.001448s | byte equality observed |
| is_empty_test.test | 10 | 0.001448s | 0.001424s | 0.001429s | byte equality observed |
| is_enum_test.test | 10 | 0.001430s | 0.001402s | 0.001427s | byte equality observed |
| is_final_test.test | 10 | 0.001439s | 0.001449s | 0.001431s | byte equality observed |
| is_float_test.test | 10 | 0.001440s | 0.001435s | 0.001449s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001427s | 0.001449s | 0.001432s | byte equality observed |
| is_function_test.test | 10 | 0.001450s | 0.001430s | 0.001430s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001458s | 0.001426s | 0.001427s | byte equality observed |
| is_integral_test.test | 10 | 0.001440s | 0.001423s | 0.001457s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001450s | 0.001436s | 0.001427s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001428s | 0.001423s | 0.001409s | byte equality observed |
| is_member_func_test.test | 10 | 0.001423s | 0.001420s | 0.001445s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001400s | 0.001440s | 0.001425s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001414s | 0.001442s | 0.001444s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001456s | 0.001429s | 0.001393s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001457s | 0.001470s | 0.001418s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001425s | 0.001436s | 0.001449s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001439s | 0.001449s | 0.001431s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001468s | 0.001425s | 0.001441s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001426s | 0.001412s | 0.001413s | byte equality observed |
| is_object_test.test | 10 | 0.001442s | 0.001426s | 0.001429s | byte equality observed |
| is_pod_test.test | 10 | 0.001437s | 0.001443s | 0.001420s | byte equality observed |
| is_pointer_test.test | 10 | 0.001451s | 0.001473s | 0.001421s | byte equality observed |
| is_polymorphic_test.test | 9 | 0.001416s | 0.001428s | 0.001390s | byte equality observed |
| is_reference_test.test | 10 | 0.001432s | 0.001414s | 0.001416s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001446s | 0.001401s | 0.001441s | byte equality observed |
| is_same_test.test | 10 | 0.001452s | 0.001426s | 0.001408s | byte equality observed |
| is_scalar_test.test | 10 | 0.001442s | 0.001429s | 0.001419s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001416s | 0.001445s | 0.001399s | byte equality observed |
| is_signed_test.test | 10 | 0.001424s | 0.001412s | 0.001422s | byte equality observed |
| is_stateless_test.test | 10 | 0.001451s | 0.001472s | 0.001428s | byte equality observed |
| is_swappable_test.test | 10 | 0.001447s | 0.001430s | 0.001452s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001501s | 0.001515s | 0.001462s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001436s | 0.001422s | 0.001421s | byte equality observed |
| is_union_test.test | 9 | 0.001422s | 0.001440s | 0.001451s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001472s | 0.001430s | 0.001455s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001431s | 0.001370s | 0.001428s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001458s | 0.001444s | 0.001402s | byte equality observed |
| is_void_test.test | 10 | 0.001422s | 0.001446s | 0.001423s | byte equality observed |
| is_volatile_test.test | 10 | 0.001444s | 0.001428s | 0.001456s | byte equality observed |
| make_signed_test.test | 10 | 0.001425s | 0.001458s | 0.001455s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001448s | 0.001470s | 0.001395s | byte equality observed |
| make_void_test.test | 10 | 0.001479s | 0.001490s | 0.001413s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000670s | 0.000677s | 0.001447s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000678s | 0.000677s | 0.001445s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000678s | 0.000685s | 0.001454s | byte equality observed |
| negation_test.test | 10 | 0.001527s | 0.001531s | 0.001456s | byte equality observed |
| promote_basic_test.test | 10 | 0.000673s | 0.000684s | 0.001432s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000682s | 0.000681s | 0.001458s | byte equality observed |
| promote_enum_test.test | 10 | 0.000674s | 0.000675s | 0.001445s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000668s | 0.000676s | 0.001445s | byte equality observed |
| rank_test.test | 8 | 0.001471s | 0.001482s | 0.001425s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001459s | 0.001482s | 0.001463s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001474s | 0.001434s | 0.001455s | byte equality observed |
| remove_const_test.test | 10 | 0.001450s | 0.001458s | 0.001440s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001453s | 0.001440s | 0.001441s | byte equality observed |
| remove_cv_test.test | 10 | 0.001427s | 0.001429s | 0.001440s | byte equality observed |
| remove_extent_test.test | 10 | 0.001445s | 0.001439s | 0.001464s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001447s | 0.001472s | 0.001446s | byte equality observed |
| remove_reference_test.test | 10 | 0.001406s | 0.001420s | 0.001444s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001448s | 0.001422s | 0.001441s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001433s | 0.001408s | 0.001432s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001436s | 0.001456s | 0.001441s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001421s | 0.001459s | 0.001446s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001429s | 0.001452s | 0.001466s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001445s | 0.001418s | 0.001428s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001451s | 0.001430s | 0.001433s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001429s | 0.001466s | 0.001431s | byte equality observed |
| type_identity_test.test | 9 | 0.001492s | 0.001467s | 0.001488s | byte equality observed |
| type_traits_test.test | 10 | 0.000657s | 0.000678s | 0.001422s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001609s | 0.001607s | 0.001581s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
