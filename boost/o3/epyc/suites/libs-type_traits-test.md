# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.172011 | 0.447437 | 0.757181 | 0.001767 | 0.001881 | 0.002297 |
| type_traits_test.test | RUN | 0.231428 | 0.468682 | 0.828945 | 0.000770 | 0.000819 | 0.002058 |
| type_identity_test.test | RUN | 0.524537 | 1.734316 | 4.477967 | 0.001508 | 0.001667 | 0.002044 |
| tricky_rvalue_test.test | RUN | 0.155555 | 0.357132 | 0.592203 | 0.001623 | 0.001876 | 0.001700 |
| tricky_partial_spec_test.test | RUN | 0.190948 | 0.524637 | 0.963787 | 0.001718 | 0.001933 | 0.002042 |
| tricky_is_enum_test.test | RUN | 0.148412 | 0.340691 | 0.557122 | 0.001678 | 0.002012 | 0.002157 |
| tricky_incomplete_type_test.test | RUN | 0.245666 | 0.547463 | 0.992977 | 0.001859 | 0.002012 | 0.002067 |
| tricky_function_type_test.test | RUN | 0.203386 | 0.571632 | 1.076090 | 0.001844 | 0.001906 | 0.001959 |
| tricky_add_pointer_test.test | RUN | 0.320221 | 1.004821 | 2.535488 | 0.001880 | 0.002104 | 0.001928 |
| tricky_abstract_type_test.test | RUN | 0.158551 | 0.351020 | 0.579454 | 0.001720 | 0.001686 | 0.001850 |
| remove_volatile_test.test | RUN | 0.457213 | 1.427291 | 3.925940 | 0.001918 | 0.001942 | 0.002166 |
| remove_reference_test.test | RUN | 0.478558 | 1.556497 | 4.137995 | 0.001843 | 0.002088 | 0.002074 |
| remove_pointer_test.test | RUN | 0.500874 | 1.574957 | 4.295370 | 0.001853 | 0.001909 | 0.001850 |
| remove_extent_test.test | RUN | 0.478921 | 1.553547 | 4.077978 | 0.001963 | 0.002120 | 0.002030 |
| remove_cv_test.test | RUN | 0.470365 | 1.553023 | 4.126643 | 0.001952 | 0.001961 | 0.002017 |
| remove_cv_ref_test.test | RUN | 1.075729 | 3.684523 | 10.101676 | 0.001886 | 0.001729 | 0.001896 |
| remove_const_test.test | RUN | 0.464386 | 1.453551 | 3.960400 | 0.002038 | 0.002054 | 0.002030 |
| remove_bounds_test.test | RUN | 0.485943 | 1.514455 | 4.143114 | 0.001783 | 0.002051 | 0.002030 |
| remove_all_extents_test.test | RUN | 0.487715 | 1.600839 | 4.124503 | 0.002001 | 0.001849 | 0.001983 |
| rank_test.test | RUN | 0.157317 | 0.371928 | 0.536098 | 0.001740 | 0.002063 | 0.001604 |
| promote_mpl_test.test | RUN | 0.123331 | 0.327673 | 0.386378 | 0.000746 | 0.000853 | 0.001742 |
| promote_enum_test.test | RUN | 0.029391 | 0.081548 | 0.089466 | 0.000844 | 0.000953 | 0.001748 |
| promote_enum_msvc_bug_test.test | RUN | 0.028112 | 0.069011 | 0.068002 | 0.000696 | 0.000921 | 0.001869 |
| promote_basic_test.test | RUN | 0.034069 | 0.091418 | 0.094669 | 0.000682 | 0.000732 | 0.002023 |
| negation_test.test | RUN | 0.149725 | 0.333570 | 0.479944 | 0.001674 | 0.001900 | 0.001688 |
| mpl_interop_test3.test | RUN | 0.119896 | 0.302768 | 0.347396 | 0.000685 | 0.000909 | 0.001729 |
| mpl_interop_test2.test | RUN | 0.043250 | 0.084114 | 0.087949 | 0.000724 | 0.000783 | 0.001828 |
| mpl_interop_test1.test | RUN | 0.023320 | 0.061301 | 0.058687 | 0.000711 | 0.000725 | 0.002003 |
| make_void_test.test | RUN | 0.158160 | 0.365276 | 0.607525 | 0.001899 | 0.002088 | 0.001952 |
| make_unsigned_test.test | RUN | 0.187971 | 0.502385 | 0.849797 | 0.001665 | 0.001834 | 0.001982 |
| make_signed_test.test | RUN | 0.187195 | 0.504950 | 0.885923 | 0.001561 | 0.001692 | 0.001989 |
| is_volatile_test.test | RUN | 0.163533 | 0.406456 | 0.691158 | 0.001569 | 0.002021 | 0.002080 |
| is_void_test.test | RUN | 0.161981 | 0.374865 | 0.630590 | 0.001850 | 0.002094 | 0.001812 |
| is_virtual_base_of_test.test | RUN | 0.192083 | 0.497057 | 0.895313 | 0.001536 | 0.001499 | 0.002000 |
| is_unsigned_test.test | RUN | 0.161528 | 0.393213 | 0.646394 | 0.001864 | 0.001706 | 0.001883 |
| is_unscoped_enum_test.test | RUN | 0.155216 | 0.353389 | 0.549046 | 0.001630 | 0.001792 | 0.002087 |
| is_union_test.test | RUN | 0.177444 | 0.450387 | 0.796290 | 0.001942 | 0.002098 | 0.001721 |
| is_unbounded_array_test.test | RUN | 0.159092 | 0.380578 | 0.598243 | 0.001746 | 0.001981 | 0.001896 |
| is_trivially_copyable_test.test | RUN | 0.262610 | 0.815089 | 1.650229 | 0.001851 | 0.002046 | 0.001896 |
| is_swappable_test.test | RUN | 0.216460 | 0.601445 | 1.234128 | 0.001824 | 0.002034 | 0.001993 |
| is_stateless_test.test | RUN | 0.247731 | 0.687991 | 1.327543 | 0.001755 | 0.001870 | 0.001961 |
| is_signed_test.test | RUN | 0.167152 | 0.382532 | 0.699772 | 0.001626 | 0.001698 | 0.001832 |
| is_scoped_enum_test.test | RUN | 0.161986 | 0.349266 | 0.574416 | 0.001738 | 0.001873 | 0.001940 |
| is_scalar_test.test | RUN | 0.216570 | 0.635063 | 1.267245 | 0.001846 | 0.001730 | 0.002018 |
| is_same_test.test | RUN | 0.154261 | 0.381682 | 0.638319 | 0.001880 | 0.001683 | 0.002025 |
| is_rvalue_reference_test.test | RUN | 0.167340 | 0.419681 | 0.717957 | 0.001740 | 0.001689 | 0.001777 |
| is_reference_test.test | RUN | 0.167368 | 0.429083 | 0.802362 | 0.001697 | 0.002044 | 0.001718 |
| is_polymorphic_test.test | RUN | 0.176511 | 0.443868 | 0.778588 | 0.001854 | 0.001790 | 0.002032 |
| is_pointer_test.test | RUN | 0.169864 | 0.428804 | 0.743068 | 0.002054 | 0.001664 | 0.002038 |
| is_pod_test.test | RUN | 0.224858 | 0.723633 | 1.442899 | 0.001656 | 0.002026 | 0.001887 |
| is_object_test.test | RUN | 0.153990 | 0.370044 | 0.618007 | 0.001757 | 0.002098 | 0.001956 |
| is_nothrow_swappable_test.test | RUN | 0.222833 | 0.641558 | 1.280553 | 0.001780 | 0.001744 | 0.001959 |
| is_nothrow_move_constructible_test.test | RUN | 0.225543 | 0.656475 | 1.404319 | 0.001795 | 0.001642 | 0.001936 |
| is_nothrow_move_assignable_test.test | RUN | 0.226458 | 0.686575 | 1.389987 | 0.001484 | 0.001886 | 0.001990 |
| is_noncopyable_test.test | RUN | 0.160740 | 0.368524 | 0.574908 | 0.001654 | 0.001770 | 0.001704 |
| is_member_pointer_test.test | RUN | 0.160584 | 0.377110 | 0.591148 | 0.001800 | 0.001792 | 0.001871 |
| is_member_obj_test.test | RUN | 0.159933 | 0.382134 | 0.612257 | 0.002036 | 0.001657 | 0.001988 |
| is_member_func_test.test | RUN | 0.162400 | 0.402037 | 0.658901 | 0.001729 | 0.001824 | 0.002028 |
| is_lvalue_reference_test.test | RUN | 0.166693 | 0.433648 | 0.729030 | 0.001557 | 0.001891 | 0.001340 |
| is_list_constructible_test.test | RUN | 0.192880 | 0.483326 | 0.822486 | 0.001832 | 0.001960 | 0.001999 |
| is_integral_test.test | RUN | 0.211058 | 0.595480 | 1.182845 | 0.001856 | 0.001962 | 0.001889 |
| is_fundamental_test.test | RUN | 0.210535 | 0.599077 | 1.182271 | 0.001626 | 0.001729 | 0.001910 |
| is_function_test.test | RUN | 0.168019 | 0.397586 | 0.666709 | 0.001435 | 0.001988 | 0.001709 |
| is_floating_point_test.test | RUN | 0.165385 | 0.421698 | 0.740043 | 0.001885 | 0.001890 | 0.001824 |
| is_float_test.test | RUN | 0.170884 | 0.430235 | 0.743598 | 0.001606 | 0.001810 | 0.001598 |
| is_final_test.test | RUN | 0.172385 | 0.433249 | 0.779147 | 0.001627 | 0.001692 | 0.001738 |
| is_enum_test.test | RUN | 0.159407 | 0.367921 | 0.606122 | 0.001703 | 0.001737 | 0.001548 |
| is_empty_test.test | RUN | 0.163380 | 0.398728 | 0.657607 | 0.001946 | 0.001886 | 0.001565 |
| is_detected_test.test | RUN | 0.150889 | 0.348693 | 0.539011 | 0.001679 | 0.001762 | 0.001926 |
| is_detected_exact_test.test | RUN | 0.150369 | 0.332604 | 0.552097 | 0.001898 | 0.001969 | 0.001688 |
| is_destructible_test.test | RUN | 0.219826 | 0.660257 | 1.404741 | 0.001878 | 0.001974 | 0.001739 |
| is_default_constr_test.test | RUN | 0.222102 | 0.685834 | 1.378665 | 0.001835 | 0.001906 | 0.001866 |
| is_copy_constructible_test.test | RUN | 0.233602 | 0.723487 | 1.512366 | 0.001869 | 0.001803 | 0.001756 |
| is_copy_assignable_test.test | RUN | 0.242134 | 0.720767 | 1.491852 | 0.001650 | 0.001782 | 0.001540 |
| is_convertible_test.test | RUN | 0.230204 | 0.658190 | 1.212293 | 0.001856 | 0.001958 | 0.002034 |
| is_constructible_test.test | RUN | 0.174030 | 0.459049 | 0.878961 | 0.001805 | 0.001952 | 0.001967 |
| is_const_test.test | RUN | 0.164172 | 0.400946 | 0.703959 | 0.001717 | 0.001778 | 0.001559 |
| is_compound_test.test | RUN | 0.152166 | 0.354870 | 0.583674 | 0.001803 | 0.001631 | 0.001780 |
| is_complex_test.test | RUN | 0.206045 | 0.460472 | 0.790030 | 0.001716 | 0.001890 | 0.001827 |
| is_complete_test.test | RUN | 0.177271 | 0.485096 | 0.856300 | 0.001803 | 0.001598 | 0.002011 |
| is_class_test.test | RUN | 0.172715 | 0.410023 | 0.754190 | 0.001770 | 0.001661 | 0.001554 |
| is_bounded_array_test.test | RUN | 0.156735 | 0.366421 | 0.640103 | 0.001735 | 0.001769 | 0.001340 |
| is_base_of_test.test | RUN | 0.166208 | 0.412705 | 0.722548 | 0.001893 | 0.001888 | 0.001897 |
| is_base_and_derived_test.test | RUN | 0.160916 | 0.404947 | 0.691168 | 0.001680 | 0.001754 | 0.002053 |
| is_assignable_test.test | RUN | 0.203934 | 0.570206 | 1.152472 | 0.001686 | 0.001822 | 0.001958 |
| is_array_test.test | RUN | 0.164944 | 0.395310 | 0.718431 | 0.002022 | 0.001688 | 0.001970 |
| is_arithmetic_test.test | RUN | 0.197296 | 0.585066 | 1.112254 | 0.001790 | 0.002031 | 0.001958 |
| is_abstract_test.test | RUN | 0.387307 | 1.601863 | 3.811696 | 0.001953 | 0.001858 | 0.001848 |
| integral_constant_test.test | RUN | 0.023442 | 0.064468 | 0.072388 | 0.000837 | 0.000881 | 0.001509 |
| has_virtual_destructor_test.test | RUN | 0.176814 | 0.486941 | 0.827921 | 0.001904 | 0.001978 | 0.001975 |
| has_unary_plus_test.test | RUN | 0.354360 | 1.859731 | 2.979949 | 0.001785 | 0.001791 | 0.001861 |
| has_unary_minus_test.test | RUN | 0.349233 | 1.798514 | 2.968511 | 0.001574 | 0.001789 | 0.001974 |
| has_trivial_move_constructor_test.test | RUN | 0.239209 | 0.671337 | 1.413650 | 0.001785 | 0.001690 | 0.001961 |
| has_trivial_move_assign_test.test | RUN | 0.235437 | 0.676035 | 1.393235 | 0.001806 | 0.002012 | 0.001956 |
| has_trivial_destructor_test.test | RUN | 0.235629 | 0.693613 | 1.432516 | 0.001886 | 0.001535 | 0.001925 |
| has_trivial_copy_test.test | RUN | 0.245234 | 0.733422 | 1.470901 | 0.001515 | 0.002090 | 0.002259 |
| has_trivial_constr_test.test | RUN | 0.244587 | 0.738236 | 1.492216 | 0.001906 | 0.001954 | 0.002140 |
| has_trivial_assign_test.test | RUN | 0.243550 | 0.727959 | 1.479315 | 0.001976 | 0.001936 | 0.002046 |
| has_right_shift_test.test | RUN | 0.375162 | 1.347913 | 3.149313 | 0.001750 | 0.001968 | 0.001737 |
| has_right_shift_assign_test.test | RUN | 0.348380 | 1.294022 | 2.946611 | 0.001669 | 0.002229 | 0.001824 |
| has_prefix_classes3_test.test | RUN | 0.246389 | 0.738471 | 1.495751 | 0.001637 | 0.001780 | 0.001863 |
| has_prefix_classes2_test.test | RUN | 0.257721 | 0.748911 | 1.527646 | 0.001772 | 0.001710 | 0.002022 |
| has_prefix_classes1_test.test | RUN | 0.256012 | 0.746250 | 1.548441 | 0.001796 | 0.002080 | 0.001908 |
| has_prefix_classes0_test.test | RUN | 0.254677 | 0.747512 | 1.504045 | 0.001740 | 0.001990 | 0.002038 |
| has_pre_increment_test.test | RUN | 0.349647 | 1.807676 | 2.918521 | 0.001746 | 0.001870 | 0.002035 |
| has_pre_decrement_test.test | RUN | 0.349824 | 1.827645 | 2.939594 | 0.001830 | 0.001992 | 0.002010 |
| has_postfix_classes3_test.test | RUN | 0.250268 | 0.762164 | 1.540765 | 0.002036 | 0.001720 | 0.001954 |
| has_postfix_classes2_test.test | RUN | 0.255869 | 0.697967 | 1.547208 | 0.001763 | 0.001780 | 0.001667 |
| has_postfix_classes1_test.test | RUN | 0.256148 | 0.706133 | 1.517592 | 0.001738 | 0.002066 | 0.001948 |
| has_postfix_classes0_test.test | RUN | 0.242247 | 0.778482 | 1.505834 | 0.001687 | 0.002004 | 0.001905 |
| has_post_increment_test.test | RUN | 0.355443 | 1.852090 | 2.984744 | 0.002045 | 0.001576 | 0.001790 |
| has_post_decrement_test.test | RUN | 0.361566 | 1.838627 | 3.007054 | 0.001765 | 0.002004 | 0.001710 |
| has_plus_test.test | RUN | 0.354099 | 1.266094 | 2.969618 | 0.001663 | 0.001993 | 0.001938 |
| has_plus_assign_test.test | RUN | 0.368606 | 1.237130 | 2.998139 | 0.001685 | 0.001898 | 0.001975 |
| has_operator_new_test.test | RUN | 0.240375 | 0.682597 | 1.315369 | 0.001829 | 0.001975 | 0.001819 |
| has_nothrow_destructor_test.test | RUN | 0.242508 | 0.750556 | 1.456596 | 0.001658 | 0.001778 | 0.001969 |
| has_nothrow_copy_test.test | RUN | 0.235158 | 0.710477 | 1.413196 | 0.001793 | 0.002032 | 0.001880 |
| has_nothrow_constr_test.test | RUN | 0.226736 | 0.693313 | 1.421792 | 0.001680 | 0.001874 | 0.001727 |
| has_nothrow_assign_test.test | RUN | 0.231493 | 0.686120 | 1.405028 | 0.001965 | 0.002020 | 0.001646 |
| has_not_equal_to_test.test | RUN | 0.372659 | 1.773155 | 2.988801 | 0.001884 | 0.002069 | 0.001847 |
| has_negate_test.test | RUN | 0.340932 | 1.223539 | 2.822607 | 0.001844 | 0.001865 | 0.002013 |
| has_multiplies_test.test | RUN | 0.362386 | 1.319015 | 2.994324 | 0.001672 | 0.002091 | 0.001954 |
| has_multiplies_assign_test.test | RUN | 0.363522 | 1.288306 | 2.967874 | 0.001974 | 0.001975 | 0.001900 |
| has_modulus_test.test | RUN | 0.347748 | 1.307938 | 2.890859 | 0.001890 | 0.001937 | 0.001948 |
| has_modulus_assign_test.test | RUN | 0.352074 | 1.278926 | 2.960558 | 0.001797 | 0.001808 | 0.001874 |
| has_minus_test.test | RUN | 0.367198 | 1.277284 | 2.972657 | 0.001751 | 0.002058 | 0.001952 |
| has_minus_assign_test.test | RUN | 0.363863 | 1.295225 | 3.008002 | 0.001778 | 0.002089 | 0.002096 |
| has_logical_or_test.test | RUN | 0.360628 | 1.325067 | 2.945421 | 0.002000 | 0.001916 | 0.002086 |
| has_logical_not_test.test | RUN | 0.346139 | 1.283888 | 2.756703 | 0.001806 | 0.002000 | 0.001900 |
| has_logical_and_test.test | RUN | 0.345257 | 1.276863 | 2.954769 | 0.001736 | 0.001952 | 0.001908 |
| has_less_test.test | RUN | 0.368021 | 1.791662 | 3.008999 | 0.001774 | 0.002054 | 0.002035 |
| has_less_equal_test.test | RUN | 0.360816 | 1.792537 | 2.941435 | 0.001794 | 0.001696 | 0.002006 |
| has_left_shift_test.test | RUN | 0.395362 | 1.612939 | 3.705965 | 0.001862 | 0.001896 | 0.002018 |
| has_left_shift_assign_test.test | RUN | 0.355195 | 1.235160 | 2.980605 | 0.001733 | 0.001975 | 0.001894 |
| has_greater_test.test | RUN | 0.357602 | 1.824855 | 2.990822 | 0.001807 | 0.001840 | 0.002090 |
| has_greater_equal_test.test | RUN | 0.366780 | 1.755426 | 2.988230 | 0.001966 | 0.001926 | 0.002026 |
| has_equal_to_test.test | RUN | 0.348181 | 1.754503 | 3.008909 | 0.001786 | 0.001892 | 0.001659 |
| has_divides_test.test | RUN | 0.348537 | 1.257421 | 2.998749 | 0.001596 | 0.001668 | 0.002028 |
| has_divides_assign_test.test | RUN | 0.361753 | 1.283006 | 2.973645 | 0.001786 | 0.001856 | 0.001917 |
| has_dereference_test.test | RUN | 0.350557 | 1.268472 | 2.768113 | 0.001998 | 0.001856 | 0.001973 |
| has_complement_test.test | RUN | 0.346748 | 1.830438 | 2.953922 | 0.001749 | 0.002017 | 0.001868 |
| has_bit_xor_test.test | RUN | 0.352402 | 1.275423 | 2.965279 | 0.001588 | 0.001925 | 0.001604 |
| has_bit_xor_assign_test.test | RUN | 0.353076 | 1.228926 | 2.919003 | 0.001856 | 0.001842 | 0.001816 |
| has_bit_or_test.test | RUN | 0.353728 | 1.257700 | 2.973055 | 0.001709 | 0.001852 | 0.001900 |
| has_bit_or_assign_test.test | RUN | 0.346986 | 1.297531 | 2.925292 | 0.001751 | 0.002039 | 0.001953 |
| has_bit_and_test.test | RUN | 0.351928 | 1.325314 | 2.934469 | 0.001682 | 0.001930 | 0.001889 |
| has_bit_and_assign_test.test | RUN | 0.357970 | 1.256642 | 3.010174 | 0.001881 | 0.002022 | 0.001900 |
| has_binary_classes9_test.test | RUN | 0.376089 | 1.501998 | 3.337426 | 0.001789 | 0.001857 | 0.001817 |
| has_binary_classes8_test.test | RUN | 0.378438 | 1.491433 | 3.204370 | 0.001709 | 0.001982 | 0.001791 |
| has_binary_classes7_test.test | RUN | 0.372312 | 1.469781 | 3.187014 | 0.001631 | 0.001750 | 0.001706 |
| has_binary_classes6_test.test | RUN | 0.380267 | 1.421039 | 3.316375 | 0.001842 | 0.002080 | 0.001896 |
| has_binary_classes5_test.test | RUN | 0.376383 | 1.462811 | 3.322251 | 0.001901 | 0.001791 | 0.001849 |
| has_binary_classes4_test.test | RUN | 0.374231 | 1.467078 | 3.224680 | 0.001620 | 0.002086 | 0.001784 |
| has_binary_classes3_test.test | RUN | 0.373420 | 1.489613 | 3.197677 | 0.001550 | 0.002012 | 0.001860 |
| has_binary_classes2_test.test | RUN | 0.385668 | 1.505120 | 3.293441 | 0.001690 | 0.002067 | 0.001936 |
| has_binary_classes1_test.test | RUN | 0.374135 | 1.496648 | 3.236972 | 0.001998 | 0.001829 | 0.001796 |
| has_binary_classes0_test.test | RUN | 0.383490 | 1.524519 | 3.120347 | 0.001755 | 0.001464 | 0.001794 |
| function_traits_test.test | RUN | 0.165154 | 0.402624 | 0.731278 | 0.001760 | 0.001912 | 0.001846 |
| floating_point_promotion_test.test | RUN | 0.158733 | 0.379671 | 0.671027 | 0.002016 | 0.001514 | 0.001941 |
| extent_test.test | RUN | 0.159348 | 0.387863 | 0.706721 | 0.001618 | 0.002006 | 0.001916 |
| enable_if_test.test | RUN | 0.144470 | 0.328668 | 0.508300 | 0.001932 | 0.001727 | 0.002028 |
| disjunction_test.test | RUN | 0.149631 | 0.347662 | 0.524617 | 0.001709 | 0.001978 | 0.001733 |
| detected_test.test | RUN | 0.146682 | 0.320455 | 0.506017 | 0.001895 | 0.002085 | 0.001724 |
| detected_or_test.test | RUN | 0.148717 | 0.347861 | 0.541141 | 0.001854 | 0.001801 | 0.001569 |
| decay_test.test | RUN | 0.458400 | 1.440858 | 3.524831 | 0.001851 | 0.001726 | 0.001612 |
| cxx14_aliases_test.test | RUN | 0.247963 | 0.512109 | 0.907375 | 0.001484 | 0.001922 | 0.002046 |
| copy_reference_test.test | RUN | 0.153564 | 0.339379 | 0.571370 | 0.001876 | 0.001718 | 0.001866 |
| copy_cv_test.test | RUN | 0.165918 | 0.365684 | 0.629590 | 0.001893 | 0.001887 | 0.001670 |
| copy_cv_ref_test.test | RUN | 0.233100 | 0.642822 | 1.409433 | 0.001758 | 0.001503 | 0.001922 |
| conjunction_test.test | RUN | 0.156972 | 0.360841 | 0.572906 | 0.001655 | 0.001727 | 0.001842 |
| conditional_test.test | RUN | 0.152390 | 0.333754 | 0.572771 | 0.001722 | 0.001853 | 0.001858 |
| common_type_test.test | RUN | 0.209653 | 0.553933 | 1.129117 | 0.001830 | 0.001656 | 0.001594 |
| common_type_sfinae_test.test | RUN | 0.156544 | 0.326335 | 0.544162 | 0.001876 | 0.001665 | 0.001880 |
| common_type_sfinae2_test.test | RUN | 0.159062 | 0.364985 | 0.560634 | 0.001698 | 0.001522 | 0.001678 |
| common_type_6_test.test | RUN | 0.159238 | 0.361453 | 0.611781 | 0.001714 | 0.001774 | 0.001944 |
| common_type_5_test.test | RUN | 0.160082 | 0.354317 | 0.566102 | 0.001956 | 0.001684 | 0.001913 |
| common_type_4_test.test | RUN | 0.171689 | 0.381048 | 0.706506 | 0.001850 | 0.001703 | 0.001924 |
| common_type_3_test.test | RUN | 0.147954 | 0.313536 | 0.518964 | 0.001726 | 0.001828 | 0.001944 |
| common_type_2_test.test | RUN | 0.206829 | 0.543088 | 1.074585 | 0.001811 | 0.002098 | 0.001567 |
| alignment_of_test.test | RUN | 0.164059 | 0.421674 | 0.682768 | 0.001963 | 0.001829 | 0.001577 |
| alignment_of_a2_test.test | RUN | 0.168317 | 0.425987 | 0.702360 | 0.002046 | 0.001625 | 0.001772 |
| aligned_storage_test.test | RUN | 0.169468 | 0.395481 | 0.623966 | 0.001786 | 0.002024 | 0.001850 |
| aligned_storage_empy_test.test | RUN | 0.189515 | 0.470111 | 0.839819 | 0.001885 | 0.002028 | 0.001984 |
| aligned_storage_a2_test.test | RUN | 0.166676 | 0.397893 | 0.634899 | 0.001936 | 0.002243 | 0.001858 |
| add_volatile_test.test | RUN | 0.404935 | 1.253141 | 3.312640 | 0.002031 | 0.001770 | 0.001878 |
| add_rvalue_reference_test.test | RUN | 0.462444 | 1.404264 | 3.776589 | 0.001737 | 0.001641 | 0.001848 |
| add_reference_test.test | RUN | 0.446208 | 1.438524 | 3.662028 | 0.001796 | 0.002052 | 0.001868 |
| add_pointer_test.test | RUN | 0.277759 | 0.778919 | 1.927655 | 0.001612 | 0.001790 | 0.001880 |
| add_lvalue_reference_test.test | RUN | 0.454320 | 1.456694 | 3.770908 | 0.001780 | 0.001445 | 0.001824 |
| add_cv_test.test | RUN | 0.433985 | 1.284974 | 3.481323 | 0.001672 | 0.001860 | 0.001931 |
| add_const_test.test | RUN | 0.431763 | 1.287309 | 3.461093 | 0.001758 | 0.001680 | 0.001824 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.149762 | 0.326146 | 0.526765 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.152160 | 0.334160 | 0.544956 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.141194 | 0.306755 | 0.513747 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.144085 | 0.309459 | 0.530139 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.146244 | 0.287814 | 0.502361 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.142107 | 0.288552 | 0.506646 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.145896 | 0.318761 | 0.470918 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.144616 | 0.311381 | 0.512147 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.145036 | 0.305745 | 0.507884 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.144635 | 0.307279 | 0.510577 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.144687 | 0.318163 | 0.496707 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.145970 | 0.312319 | 0.513347 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.147918 | 0.307195 | 0.515419 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.147246 | 0.316909 | 0.517452 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.143048 | 0.316963 | 0.511600 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.145167 | 0.287014 | 0.507217 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.143757 | 0.286220 | 0.509114 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.147806 | 0.312397 | 0.517819 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.145754 | 0.324334 | 0.514029 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.144917 | 0.279855 | 0.514822 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.145668 | 0.280242 | 0.514678 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.144655 | 0.308286 | 0.500171 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.237702 | 0.711812 | 1.453128 | 0.001845 | 0.001736 | 0.002031 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.230525 | 0.680952 | 1.394100 | 0.001776 | 0.001744 | 0.001740 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.237133 | 0.706388 | 1.389169 | 0.001936 | 0.001573 | 0.001854 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.234757 | 0.698993 | 1.395332 | 0.001772 | 0.001402 | 0.001452 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.128225 | 0.436302 | 0.879943 | 0.001405 | 0.001526 | 0.001393 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.006×, 0.999× | 0.997× |
| clang | 1.020× | 1.019×, 1.020× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001425s | 0.001398s | 0.001382s | byte equality observed |
| add_cv_test.test | 10 | 0.001416s | 0.001402s | 0.001382s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001437s | 0.001375s | 0.001362s | byte equality observed |
| add_pointer_test.test | 9 | 0.001413s | 0.001386s | 0.001374s | byte equality observed |
| add_reference_test.test | 9 | 0.001386s | 0.001377s | 0.001378s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001421s | 0.001418s | 0.001369s | byte equality observed |
| add_volatile_test.test | 10 | 0.001424s | 0.001387s | 0.001385s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001547s | 0.001551s | 0.001552s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001382s | 0.001393s | 0.001394s | byte equality observed |
| aligned_storage_test.test | 9 | 0.001531s | 0.001513s | 0.001547s | byte equality observed |
| alignment_of_a2_test.test | 8 | 0.001399s | 0.001411s | 0.001420s | byte equality observed |
| alignment_of_test.test | 10 | 0.001411s | 0.001398s | 0.001371s | byte equality observed |
| common_type_2_test.test | 10 | 0.001426s | 0.001389s | 0.001381s | byte equality observed |
| common_type_3_test.test | 10 | 0.001400s | 0.001400s | 0.001390s | byte equality observed |
| common_type_4_test.test | 10 | 0.001410s | 0.001422s | 0.001387s | byte equality observed |
| common_type_5_test.test | 10 | 0.001397s | 0.001406s | 0.001400s | byte equality observed |
| common_type_6_test.test | 10 | 0.001412s | 0.001354s | 0.001373s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001394s | 0.001399s | 0.001392s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001414s | 0.001376s | 0.001394s | byte equality observed |
| common_type_test.test | 10 | 0.001394s | 0.001399s | 0.001368s | byte equality observed |
| conditional_test.test | 10 | 0.001417s | 0.001369s | 0.001398s | byte equality observed |
| conjunction_test.test | 10 | 0.001399s | 0.001389s | 0.001383s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001419s | 0.001384s | 0.001372s | byte equality observed |
| copy_cv_test.test | 10 | 0.001391s | 0.001394s | 0.001413s | byte equality observed |
| copy_reference_test.test | 10 | 0.001394s | 0.001401s | 0.001398s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001402s | 0.001411s | 0.001376s | byte equality observed |
| decay_test.test | 10 | 0.001431s | 0.001452s | 0.001396s | byte equality observed |
| detected_or_test.test | 10 | 0.001384s | 0.001396s | 0.001420s | byte equality observed |
| detected_test.test | 10 | 0.001430s | 0.001411s | 0.001398s | byte equality observed |
| disjunction_test.test | 10 | 0.001416s | 0.001404s | 0.001407s | byte equality observed |
| enable_if_test.test | 10 | 0.001401s | 0.001414s | 0.001382s | byte equality observed |
| extent_test.test | 10 | 0.001412s | 0.001403s | 0.001400s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001406s | 0.001417s | 0.001413s | byte equality observed |
| function_traits_test.test | 10 | 0.001425s | 0.001405s | 0.001385s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001416s | 0.001392s | 0.001393s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001408s | 0.001367s | 0.001409s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001388s | 0.001443s | 0.001404s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001389s | 0.001413s | 0.001400s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001406s | 0.001411s | 0.001406s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001434s | 0.001399s | 0.001397s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001400s | 0.001399s | 0.001387s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001422s | 0.001391s | 0.001384s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001404s | 0.001437s | 0.001401s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001402s | 0.001398s | 0.001391s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001428s | 0.001386s | 0.001408s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001415s | 0.001408s | 0.001402s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001420s | 0.001405s | 0.001395s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001420s | 0.001401s | 0.001396s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001409s | 0.001395s | 0.001409s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001403s | 0.001412s | 0.001390s | byte equality observed |
| has_complement_test.test | 10 | 0.001392s | 0.001389s | 0.001409s | byte equality observed |
| has_dereference_test.test | 10 | 0.001417s | 0.001446s | 0.001417s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001411s | 0.001402s | 0.001423s | byte equality observed |
| has_divides_test.test | 10 | 0.001420s | 0.001351s | 0.001411s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001421s | 0.001396s | 0.001403s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001399s | 0.001379s | 0.001406s | byte equality observed |
| has_greater_test.test | 10 | 0.001421s | 0.001403s | 0.001411s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001395s | 0.001406s | 0.001359s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001408s | 0.001421s | 0.001407s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001386s | 0.001380s | 0.001399s | byte equality observed |
| has_less_test.test | 10 | 0.001415s | 0.001382s | 0.001407s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001388s | 0.001434s | 0.001395s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001391s | 0.001419s | 0.001382s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001420s | 0.001400s | 0.001415s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001410s | 0.001422s | 0.001392s | byte equality observed |
| has_minus_test.test | 10 | 0.001414s | 0.001424s | 0.001395s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001389s | 0.001409s | 0.001417s | byte equality observed |
| has_modulus_test.test | 10 | 0.001386s | 0.001403s | 0.001433s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001430s | 0.001376s | 0.001420s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001424s | 0.001436s | 0.001363s | byte equality observed |
| has_negate_test.test | 10 | 0.001396s | 0.001358s | 0.001415s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001387s | 0.001408s | 0.001407s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001411s | 0.001396s | 0.001432s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001399s | 0.001438s | 0.001365s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001384s | 0.001406s | 0.001401s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001407s | 0.001403s | 0.001413s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001405s | 0.001412s | 0.001389s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001423s | 0.001401s | 0.001400s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001425s | 0.001422s | 0.001405s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001416s | 0.001403s | 0.001419s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001411s | 0.001433s | 0.001387s | byte equality observed |
| has_plus_test.test | 10 | 0.001405s | 0.001401s | 0.001418s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001424s | 0.001419s | 0.001361s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001400s | 0.001361s | 0.001422s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001403s | 0.001380s | 0.001404s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001391s | 0.001429s | 0.001371s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001378s | 0.001375s | 0.001406s | byte equality observed |
| has_postfix_classes3_test.test | 9 | 0.001412s | 0.001426s | 0.001397s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001398s | 0.001409s | 0.001413s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001410s | 0.001405s | 0.001406s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001407s | 0.001433s | 0.001395s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001400s | 0.001397s | 0.001389s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001421s | 0.001380s | 0.001364s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001433s | 0.001395s | 0.001392s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001372s | 0.001416s | 0.001424s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001416s | 0.001422s | 0.001401s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001485s | 0.001505s | 0.001502s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001445s | 0.001440s | 0.001508s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001502s | 0.001502s | 0.001527s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001389s | 0.001410s | 0.001410s | byte equality observed |
| has_trivial_move_assign_test.test | 8 | 0.001418s | 0.001408s | 0.001422s | byte equality observed |
| has_trivial_move_constructor_test.test | 9 | 0.001400s | 0.001396s | 0.001376s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001390s | 0.001403s | 0.001420s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001408s | 0.001400s | 0.001391s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001423s | 0.001407s | 0.001403s | byte equality observed |
| integral_constant_test.test | 10 | 0.000633s | 0.000651s | 0.001368s | byte equality observed |
| is_abstract_test.test | 10 | 0.001402s | 0.001426s | 0.001388s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001404s | 0.001387s | 0.001413s | byte equality observed |
| is_array_test.test | 10 | 0.001398s | 0.001414s | 0.001386s | byte equality observed |
| is_assignable_test.test | 10 | 0.001402s | 0.001390s | 0.001384s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001399s | 0.001404s | 0.001393s | byte equality observed |
| is_base_of_test.test | 10 | 0.001381s | 0.001416s | 0.001430s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001389s | 0.001420s | 0.001391s | byte equality observed |
| is_class_test.test | 10 | 0.001405s | 0.001407s | 0.001390s | byte equality observed |
| is_complete_test.test | 10 | 0.001372s | 0.001393s | 0.001409s | byte equality observed |
| is_complex_test.test | 10 | 0.001400s | 0.001363s | 0.001409s | byte equality observed |
| is_compound_test.test | 10 | 0.001410s | 0.001368s | 0.001404s | byte equality observed |
| is_const_test.test | 10 | 0.001391s | 0.001393s | 0.001400s | byte equality observed |
| is_constructible_test.test | 10 | 0.001388s | 0.001411s | 0.001411s | byte equality observed |
| is_convertible_test.test | 10 | 0.001379s | 0.001407s | 0.001391s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001412s | 0.001405s | 0.001403s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001406s | 0.001397s | 0.001394s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001400s | 0.001414s | 0.001396s | byte equality observed |
| is_destructible_test.test | 10 | 0.001416s | 0.001414s | 0.001419s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001408s | 0.001385s | 0.001411s | byte equality observed |
| is_detected_test.test | 10 | 0.001393s | 0.001402s | 0.001374s | byte equality observed |
| is_empty_test.test | 10 | 0.001409s | 0.001415s | 0.001412s | byte equality observed |
| is_enum_test.test | 10 | 0.001386s | 0.001409s | 0.001419s | byte equality observed |
| is_final_test.test | 10 | 0.001397s | 0.001378s | 0.001396s | byte equality observed |
| is_float_test.test | 10 | 0.001373s | 0.001388s | 0.001404s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001407s | 0.001395s | 0.001384s | byte equality observed |
| is_function_test.test | 10 | 0.001394s | 0.001390s | 0.001390s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001402s | 0.001413s | 0.001400s | byte equality observed |
| is_integral_test.test | 10 | 0.001398s | 0.001408s | 0.001358s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001391s | 0.001392s | 0.001390s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001398s | 0.001392s | 0.001398s | byte equality observed |
| is_member_func_test.test | 10 | 0.001387s | 0.001400s | 0.001420s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001387s | 0.001403s | 0.001398s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001401s | 0.001416s | 0.001397s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001375s | 0.001430s | 0.001405s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001401s | 0.001405s | 0.001413s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001385s | 0.001400s | 0.001409s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001396s | 0.001377s | 0.001378s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001403s | 0.001390s | 0.001392s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001408s | 0.001405s | 0.001396s | byte equality observed |
| is_object_test.test | 10 | 0.001372s | 0.001398s | 0.001418s | byte equality observed |
| is_pod_test.test | 10 | 0.001417s | 0.001399s | 0.001411s | byte equality observed |
| is_pointer_test.test | 10 | 0.001403s | 0.001430s | 0.001379s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001418s | 0.001406s | 0.001396s | byte equality observed |
| is_reference_test.test | 10 | 0.001410s | 0.001427s | 0.001387s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001385s | 0.001428s | 0.001396s | byte equality observed |
| is_same_test.test | 10 | 0.001393s | 0.001414s | 0.001395s | byte equality observed |
| is_scalar_test.test | 10 | 0.001402s | 0.001412s | 0.001401s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001390s | 0.001375s | 0.001406s | byte equality observed |
| is_signed_test.test | 10 | 0.001386s | 0.001429s | 0.001393s | byte equality observed |
| is_stateless_test.test | 10 | 0.001417s | 0.001401s | 0.001409s | byte equality observed |
| is_swappable_test.test | 10 | 0.001395s | 0.001424s | 0.001411s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001426s | 0.001450s | 0.001467s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001397s | 0.001421s | 0.001392s | byte equality observed |
| is_union_test.test | 10 | 0.001397s | 0.001418s | 0.001416s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001413s | 0.001426s | 0.001418s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001406s | 0.001405s | 0.001419s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001407s | 0.001371s | 0.001394s | byte equality observed |
| is_void_test.test | 10 | 0.001401s | 0.001419s | 0.001371s | byte equality observed |
| is_volatile_test.test | 10 | 0.001390s | 0.001392s | 0.001410s | byte equality observed |
| make_signed_test.test | 10 | 0.001394s | 0.001404s | 0.001434s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001407s | 0.001430s | 0.001375s | byte equality observed |
| make_void_test.test | 10 | 0.001434s | 0.001442s | 0.001405s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000642s | 0.000661s | 0.001395s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000659s | 0.000656s | 0.001418s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000663s | 0.000658s | 0.001421s | byte equality observed |
| negation_test.test | 10 | 0.001455s | 0.001435s | 0.001381s | byte equality observed |
| promote_basic_test.test | 10 | 0.000652s | 0.000663s | 0.001367s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000654s | 0.000647s | 0.001393s | byte equality observed |
| promote_enum_test.test | 10 | 0.000649s | 0.000664s | 0.001373s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000651s | 0.000659s | 0.001404s | byte equality observed |
| rank_test.test | 10 | 0.001403s | 0.001435s | 0.001408s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001414s | 0.001411s | 0.001399s | byte equality observed |
| remove_bounds_test.test | 9 | 0.001438s | 0.001387s | 0.001380s | byte equality observed |
| remove_const_test.test | 10 | 0.001400s | 0.001447s | 0.001411s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001398s | 0.001394s | 0.001393s | byte equality observed |
| remove_cv_test.test | 10 | 0.001418s | 0.001425s | 0.001399s | byte equality observed |
| remove_extent_test.test | 10 | 0.001392s | 0.001429s | 0.001399s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001409s | 0.001432s | 0.001401s | byte equality observed |
| remove_reference_test.test | 10 | 0.001412s | 0.001416s | 0.001400s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001403s | 0.001385s | 0.001389s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001392s | 0.001429s | 0.001393s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001402s | 0.001396s | 0.001390s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001382s | 0.001397s | 0.001414s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001396s | 0.001433s | 0.001395s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001414s | 0.001444s | 0.001404s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001389s | 0.001394s | 0.001384s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001396s | 0.001429s | 0.001386s | byte equality observed |
| type_identity_test.test | 10 | 0.001409s | 0.001456s | 0.001397s | byte equality observed |
| type_traits_test.test | 10 | 0.000656s | 0.000639s | 0.001376s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001587s | 0.001585s | 0.001560s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
