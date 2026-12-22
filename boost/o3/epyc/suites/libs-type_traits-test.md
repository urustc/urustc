# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.175963 | 0.419393 | 0.757987 | 0.001878 | 0.002145 | 0.002040 |
| type_traits_test.test | RUN | 0.233686 | 0.465287 | 0.768811 | 0.000707 | 0.000733 | 0.001518 |
| type_identity_test.test | RUN | 0.523523 | 1.727034 | 4.436688 | 0.001880 | 0.001740 | 0.001785 |
| tricky_rvalue_test.test | RUN | 0.157544 | 0.337472 | 0.600879 | 0.001890 | 0.001891 | 0.001940 |
| tricky_partial_spec_test.test | RUN | 0.199043 | 0.518767 | 0.956381 | 0.001760 | 0.001646 | 0.001848 |
| tricky_is_enum_test.test | RUN | 0.144582 | 0.344948 | 0.539300 | 0.001743 | 0.001808 | 0.002028 |
| tricky_incomplete_type_test.test | RUN | 0.245626 | 0.536771 | 0.973544 | 0.001831 | 0.001978 | 0.001942 |
| tricky_function_type_test.test | RUN | 0.209761 | 0.547581 | 1.031980 | 0.001862 | 0.001729 | 0.001660 |
| tricky_add_pointer_test.test | RUN | 0.335237 | 1.018039 | 2.475173 | 0.001893 | 0.002036 | 0.001913 |
| tricky_abstract_type_test.test | RUN | 0.163014 | 0.326514 | 0.569293 | 0.001704 | 0.001734 | 0.001725 |
| remove_volatile_test.test | RUN | 0.457800 | 1.423414 | 3.847396 | 0.002058 | 0.001774 | 0.001815 |
| remove_reference_test.test | RUN | 0.479438 | 1.491692 | 4.084418 | 0.001839 | 0.001834 | 0.001879 |
| remove_pointer_test.test | RUN | 0.503391 | 1.599257 | 4.222232 | 0.001673 | 0.001927 | 0.001316 |
| remove_extent_test.test | RUN | 0.481474 | 1.545760 | 4.037624 | 0.002026 | 0.002050 | 0.001656 |
| remove_cv_test.test | RUN | 0.472831 | 1.562714 | 4.052089 | 0.002138 | 0.001740 | 0.001842 |
| remove_cv_ref_test.test | RUN | 1.050830 | 3.652251 | 9.764855 | 0.001926 | 0.001763 | 0.001608 |
| remove_const_test.test | RUN | 0.454718 | 1.419890 | 3.835054 | 0.001940 | 0.001853 | 0.001743 |
| remove_bounds_test.test | RUN | 0.487914 | 1.526193 | 3.943891 | 0.002010 | 0.001874 | 0.001432 |
| remove_all_extents_test.test | RUN | 0.481782 | 1.570358 | 3.936457 | 0.001944 | 0.001978 | 0.001705 |
| rank_test.test | RUN | 0.159223 | 0.366282 | 0.591966 | 0.001655 | 0.002046 | 0.001748 |
| promote_mpl_test.test | RUN | 0.120584 | 0.325882 | 0.399645 | 0.000755 | 0.000725 | 0.001945 |
| promote_enum_test.test | RUN | 0.030528 | 0.080827 | 0.088203 | 0.000809 | 0.000907 | 0.001957 |
| promote_enum_msvc_bug_test.test | RUN | 0.026128 | 0.070200 | 0.070341 | 0.000748 | 0.000822 | 0.001810 |
| promote_basic_test.test | RUN | 0.031626 | 0.087416 | 0.105881 | 0.000765 | 0.000895 | 0.001870 |
| negation_test.test | RUN | 0.147909 | 0.314567 | 0.541492 | 0.001820 | 0.002015 | 0.001840 |
| mpl_interop_test3.test | RUN | 0.116826 | 0.294447 | 0.372020 | 0.000735 | 0.000697 | 0.001810 |
| mpl_interop_test2.test | RUN | 0.040357 | 0.082530 | 0.097741 | 0.000720 | 0.000678 | 0.001962 |
| mpl_interop_test1.test | RUN | 0.023841 | 0.062288 | 0.062028 | 0.000694 | 0.000774 | 0.001631 |
| make_void_test.test | RUN | 0.157629 | 0.356486 | 0.606753 | 0.001945 | 0.002068 | 0.001854 |
| make_unsigned_test.test | RUN | 0.193441 | 0.475144 | 0.855691 | 0.002265 | 0.001831 | 0.001694 |
| make_signed_test.test | RUN | 0.192109 | 0.492942 | 0.838849 | 0.001793 | 0.001943 | 0.001616 |
| is_volatile_test.test | RUN | 0.162140 | 0.409005 | 0.686867 | 0.001677 | 0.001766 | 0.001891 |
| is_void_test.test | RUN | 0.162839 | 0.371503 | 0.640277 | 0.001837 | 0.002069 | 0.001839 |
| is_virtual_base_of_test.test | RUN | 0.188483 | 0.489753 | 0.883967 | 0.001708 | 0.001698 | 0.001906 |
| is_unsigned_test.test | RUN | 0.165166 | 0.401085 | 0.643983 | 0.001879 | 0.001652 | 0.001572 |
| is_unscoped_enum_test.test | RUN | 0.158475 | 0.342239 | 0.545565 | 0.001709 | 0.001844 | 0.001496 |
| is_union_test.test | RUN | 0.177347 | 0.443725 | 0.767775 | 0.001892 | 0.001761 | 0.001694 |
| is_unbounded_array_test.test | RUN | 0.160064 | 0.373195 | 0.618722 | 0.002015 | 0.001826 | 0.001776 |
| is_trivially_copyable_test.test | RUN | 0.265389 | 0.782019 | 1.563228 | 0.001694 | 0.001946 | 0.001960 |
| is_swappable_test.test | RUN | 0.216254 | 0.598117 | 1.211280 | 0.001826 | 0.001709 | 0.001894 |
| is_stateless_test.test | RUN | 0.254019 | 0.695969 | 1.338253 | 0.001843 | 0.001805 | 0.001820 |
| is_signed_test.test | RUN | 0.173522 | 0.407060 | 0.672471 | 0.001691 | 0.001778 | 0.001609 |
| is_scoped_enum_test.test | RUN | 0.159386 | 0.346004 | 0.507639 | 0.001708 | 0.001914 | 0.001804 |
| is_scalar_test.test | RUN | 0.214699 | 0.651584 | 1.190216 | 0.001912 | 0.001639 | 0.001622 |
| is_same_test.test | RUN | 0.159084 | 0.381178 | 0.629178 | 0.001818 | 0.001961 | 0.001845 |
| is_rvalue_reference_test.test | RUN | 0.167025 | 0.415201 | 0.682618 | 0.001696 | 0.001730 | 0.001831 |
| is_reference_test.test | RUN | 0.170225 | 0.433046 | 0.708276 | 0.001811 | 0.001770 | 0.001850 |
| is_polymorphic_test.test | RUN | 0.175243 | 0.431239 | 0.756047 | 0.002021 | 0.001680 | 0.001813 |
| is_pointer_test.test | RUN | 0.170380 | 0.423450 | 0.711205 | 0.001822 | 0.001968 | 0.001896 |
| is_pod_test.test | RUN | 0.229651 | 0.707935 | 1.433845 | 0.001738 | 0.001984 | 0.001852 |
| is_object_test.test | RUN | 0.158521 | 0.374115 | 0.590673 | 0.001841 | 0.001829 | 0.001823 |
| is_nothrow_swappable_test.test | RUN | 0.229086 | 0.664749 | 1.269124 | 0.001992 | 0.001913 | 0.001812 |
| is_nothrow_move_constructible_test.test | RUN | 0.228897 | 0.679559 | 1.351767 | 0.001844 | 0.001740 | 0.001474 |
| is_nothrow_move_assignable_test.test | RUN | 0.228386 | 0.694241 | 1.370612 | 0.001757 | 0.001957 | 0.001862 |
| is_noncopyable_test.test | RUN | 0.161049 | 0.364110 | 0.610294 | 0.001714 | 0.001760 | 0.001823 |
| is_member_pointer_test.test | RUN | 0.158479 | 0.371607 | 0.608993 | 0.001973 | 0.001817 | 0.001864 |
| is_member_obj_test.test | RUN | 0.160110 | 0.371958 | 0.645518 | 0.001862 | 0.001746 | 0.001662 |
| is_member_func_test.test | RUN | 0.165023 | 0.410289 | 0.664952 | 0.001809 | 0.001768 | 0.001452 |
| is_lvalue_reference_test.test | RUN | 0.169572 | 0.425117 | 0.727917 | 0.001842 | 0.001839 | 0.001872 |
| is_list_constructible_test.test | RUN | 0.194137 | 0.496745 | 0.797348 | 0.001845 | 0.001860 | 0.001823 |
| is_integral_test.test | RUN | 0.206426 | 0.608335 | 1.170555 | 0.001930 | 0.001818 | 0.001833 |
| is_fundamental_test.test | RUN | 0.208776 | 0.623795 | 1.176158 | 0.001728 | 0.001994 | 0.001845 |
| is_function_test.test | RUN | 0.163144 | 0.400669 | 0.623903 | 0.001708 | 0.001590 | 0.001922 |
| is_floating_point_test.test | RUN | 0.171280 | 0.426671 | 0.706987 | 0.001834 | 0.001699 | 0.001682 |
| is_float_test.test | RUN | 0.172070 | 0.427181 | 0.734871 | 0.001848 | 0.001764 | 0.001748 |
| is_final_test.test | RUN | 0.171003 | 0.433479 | 0.747546 | 0.001708 | 0.001641 | 0.001874 |
| is_enum_test.test | RUN | 0.158256 | 0.355436 | 0.571918 | 0.001684 | 0.001680 | 0.001719 |
| is_empty_test.test | RUN | 0.165495 | 0.395853 | 0.653092 | 0.001834 | 0.001803 | 0.001821 |
| is_detected_test.test | RUN | 0.151440 | 0.345342 | 0.508522 | 0.002056 | 0.001672 | 0.001870 |
| is_detected_exact_test.test | RUN | 0.149998 | 0.336277 | 0.515069 | 0.001852 | 0.001844 | 0.001869 |
| is_destructible_test.test | RUN | 0.230309 | 0.679328 | 1.336640 | 0.002026 | 0.002059 | 0.001751 |
| is_default_constr_test.test | RUN | 0.234981 | 0.682357 | 1.360879 | 0.001962 | 0.001806 | 0.001680 |
| is_copy_constructible_test.test | RUN | 0.242860 | 0.710966 | 1.459238 | 0.001841 | 0.001748 | 0.001790 |
| is_copy_assignable_test.test | RUN | 0.240545 | 0.710553 | 1.454436 | 0.002003 | 0.001863 | 0.001846 |
| is_convertible_test.test | RUN | 0.232323 | 0.645058 | 1.184310 | 0.001966 | 0.002034 | 0.001882 |
| is_constructible_test.test | RUN | 0.177518 | 0.458662 | 0.786278 | 0.001817 | 0.001678 | 0.001896 |
| is_const_test.test | RUN | 0.165524 | 0.391027 | 0.674240 | 0.001585 | 0.001762 | 0.001789 |
| is_compound_test.test | RUN | 0.153397 | 0.353317 | 0.501319 | 0.001830 | 0.001632 | 0.001950 |
| is_complex_test.test | RUN | 0.208174 | 0.450660 | 0.776899 | 0.001959 | 0.001948 | 0.001890 |
| is_complete_test.test | RUN | 0.176426 | 0.475681 | 0.864150 | 0.001835 | 0.001630 | 0.001836 |
| is_class_test.test | RUN | 0.170479 | 0.410010 | 0.692983 | 0.001695 | 0.001643 | 0.001687 |
| is_bounded_array_test.test | RUN | 0.163202 | 0.369209 | 0.637317 | 0.001893 | 0.001907 | 0.001705 |
| is_base_of_test.test | RUN | 0.166000 | 0.402398 | 0.680332 | 0.001777 | 0.002040 | 0.001816 |
| is_base_and_derived_test.test | RUN | 0.160130 | 0.401171 | 0.687650 | 0.002012 | 0.001810 | 0.001656 |
| is_assignable_test.test | RUN | 0.209950 | 0.583500 | 1.081227 | 0.001620 | 0.001912 | 0.001817 |
| is_array_test.test | RUN | 0.164989 | 0.405722 | 0.700849 | 0.001826 | 0.001972 | 0.001552 |
| is_arithmetic_test.test | RUN | 0.199792 | 0.622998 | 1.103761 | 0.001849 | 0.002065 | 0.001828 |
| is_abstract_test.test | RUN | 0.387874 | 1.674115 | 3.694240 | 0.001976 | 0.002044 | 0.001829 |
| integral_constant_test.test | RUN | 0.023622 | 0.060066 | 0.069706 | 0.000949 | 0.000930 | 0.001646 |
| has_virtual_destructor_test.test | RUN | 0.172174 | 0.461033 | 0.804117 | 0.002012 | 0.002070 | 0.001843 |
| has_unary_plus_test.test | RUN | 0.365434 | 1.861893 | 2.913948 | 0.001939 | 0.002084 | 0.001625 |
| has_unary_minus_test.test | RUN | 0.353371 | 1.817406 | 2.904120 | 0.001698 | 0.001755 | 0.001850 |
| has_trivial_move_constructor_test.test | RUN | 0.241958 | 0.706727 | 1.381680 | 0.001861 | 0.001738 | 0.001839 |
| has_trivial_move_assign_test.test | RUN | 0.236323 | 0.646403 | 1.343507 | 0.001768 | 0.001636 | 0.001852 |
| has_trivial_destructor_test.test | RUN | 0.235849 | 0.620399 | 1.386044 | 0.001890 | 0.001818 | 0.001886 |
| has_trivial_copy_test.test | RUN | 0.241974 | 0.738917 | 1.399423 | 0.001734 | 0.001968 | 0.002035 |
| has_trivial_constr_test.test | RUN | 0.244085 | 0.741956 | 1.454663 | 0.001857 | 0.002195 | 0.001895 |
| has_trivial_assign_test.test | RUN | 0.242832 | 0.739151 | 1.448244 | 0.002051 | 0.002033 | 0.001981 |
| has_right_shift_test.test | RUN | 0.374167 | 1.353122 | 3.094596 | 0.001784 | 0.001893 | 0.001812 |
| has_right_shift_assign_test.test | RUN | 0.356773 | 1.306159 | 2.896501 | 0.001726 | 0.002030 | 0.001746 |
| has_prefix_classes3_test.test | RUN | 0.253293 | 0.731141 | 1.466496 | 0.001955 | 0.002072 | 0.001826 |
| has_prefix_classes2_test.test | RUN | 0.255622 | 0.758906 | 1.479566 | 0.001826 | 0.001669 | 0.001893 |
| has_prefix_classes1_test.test | RUN | 0.257927 | 0.746811 | 1.507298 | 0.001894 | 0.002076 | 0.001818 |
| has_prefix_classes0_test.test | RUN | 0.257010 | 0.751871 | 1.512809 | 0.001692 | 0.002260 | 0.001846 |
| has_pre_increment_test.test | RUN | 0.353066 | 1.821829 | 2.866556 | 0.002027 | 0.002109 | 0.001518 |
| has_pre_decrement_test.test | RUN | 0.357144 | 1.792329 | 2.917378 | 0.001841 | 0.002035 | 0.001858 |
| has_postfix_classes3_test.test | RUN | 0.250499 | 0.759712 | 1.510642 | 0.001852 | 0.001730 | 0.001784 |
| has_postfix_classes2_test.test | RUN | 0.252494 | 0.733231 | 1.512410 | 0.001805 | 0.001944 | 0.001914 |
| has_postfix_classes1_test.test | RUN | 0.247088 | 0.758787 | 1.472153 | 0.001749 | 0.001849 | 0.001956 |
| has_postfix_classes0_test.test | RUN | 0.250205 | 0.779752 | 1.447197 | 0.001914 | 0.002095 | 0.001852 |
| has_post_increment_test.test | RUN | 0.360870 | 1.872941 | 2.976329 | 0.001847 | 0.001784 | 0.001805 |
| has_post_decrement_test.test | RUN | 0.363140 | 1.869172 | 2.979875 | 0.001740 | 0.001797 | 0.001821 |
| has_plus_test.test | RUN | 0.367964 | 1.253373 | 2.852326 | 0.002028 | 0.001862 | 0.001726 |
| has_plus_assign_test.test | RUN | 0.363014 | 1.267280 | 2.887456 | 0.001842 | 0.002016 | 0.001799 |
| has_operator_new_test.test | RUN | 0.225031 | 0.679893 | 1.378198 | 0.002010 | 0.001846 | 0.001895 |
| has_nothrow_destructor_test.test | RUN | 0.243288 | 0.749107 | 1.411546 | 0.001801 | 0.001834 | 0.001838 |
| has_nothrow_copy_test.test | RUN | 0.227036 | 0.714540 | 1.373906 | 0.001962 | 0.001695 | 0.001852 |
| has_nothrow_constr_test.test | RUN | 0.221177 | 0.691684 | 1.360276 | 0.001960 | 0.001772 | 0.001834 |
| has_nothrow_assign_test.test | RUN | 0.221640 | 0.699794 | 1.360748 | 0.001945 | 0.002092 | 0.001734 |
| has_not_equal_to_test.test | RUN | 0.355046 | 1.839475 | 2.960717 | 0.001916 | 0.001902 | 0.001817 |
| has_negate_test.test | RUN | 0.347518 | 1.217083 | 2.684964 | 0.001771 | 0.001720 | 0.001478 |
| has_multiplies_test.test | RUN | 0.346656 | 1.250027 | 2.888188 | 0.001785 | 0.001694 | 0.001410 |
| has_multiplies_assign_test.test | RUN | 0.371812 | 1.225228 | 2.852514 | 0.001982 | 0.002059 | 0.001919 |
| has_modulus_test.test | RUN | 0.354624 | 1.271458 | 2.863114 | 0.001868 | 0.001724 | 0.001841 |
| has_modulus_assign_test.test | RUN | 0.350514 | 1.257670 | 2.877624 | 0.001687 | 0.001891 | 0.001904 |
| has_minus_test.test | RUN | 0.356055 | 1.329702 | 2.900198 | 0.001700 | 0.001789 | 0.001677 |
| has_minus_assign_test.test | RUN | 0.369223 | 1.292642 | 2.946080 | 0.001955 | 0.002049 | 0.001836 |
| has_logical_or_test.test | RUN | 0.354877 | 1.292474 | 2.897241 | 0.001755 | 0.001958 | 0.001836 |
| has_logical_not_test.test | RUN | 0.342785 | 1.242682 | 2.802945 | 0.001814 | 0.001923 | 0.001846 |
| has_logical_and_test.test | RUN | 0.346001 | 1.311206 | 2.941426 | 0.001965 | 0.002070 | 0.001708 |
| has_less_test.test | RUN | 0.347294 | 1.787419 | 2.880219 | 0.002118 | 0.002098 | 0.001795 |
| has_less_equal_test.test | RUN | 0.367410 | 1.800409 | 2.925799 | 0.001724 | 0.001760 | 0.001814 |
| has_left_shift_test.test | RUN | 0.398905 | 1.619451 | 3.531146 | 0.001868 | 0.001867 | 0.001794 |
| has_left_shift_assign_test.test | RUN | 0.358469 | 1.286919 | 2.900041 | 0.001956 | 0.001884 | 0.001533 |
| has_greater_test.test | RUN | 0.352124 | 1.822788 | 2.916026 | 0.002030 | 0.001816 | 0.001847 |
| has_greater_equal_test.test | RUN | 0.367629 | 1.771018 | 2.926056 | 0.001756 | 0.002133 | 0.001790 |
| has_equal_to_test.test | RUN | 0.354845 | 1.783652 | 2.888474 | 0.002084 | 0.002016 | 0.001800 |
| has_divides_test.test | RUN | 0.356509 | 1.241324 | 2.928274 | 0.001760 | 0.001776 | 0.001696 |
| has_divides_assign_test.test | RUN | 0.354897 | 1.236946 | 2.882595 | 0.002026 | 0.002018 | 0.001834 |
| has_dereference_test.test | RUN | 0.358169 | 1.265951 | 2.782974 | 0.001691 | 0.001743 | 0.001830 |
| has_complement_test.test | RUN | 0.350280 | 1.814608 | 2.860535 | 0.002076 | 0.002073 | 0.001551 |
| has_bit_xor_test.test | RUN | 0.357258 | 1.254132 | 2.891106 | 0.001851 | 0.002046 | 0.001598 |
| has_bit_xor_assign_test.test | RUN | 0.356455 | 1.266842 | 2.911781 | 0.001924 | 0.001835 | 0.001868 |
| has_bit_or_test.test | RUN | 0.344383 | 1.239330 | 2.955543 | 0.002056 | 0.002108 | 0.001804 |
| has_bit_or_assign_test.test | RUN | 0.364643 | 1.300096 | 2.939224 | 0.001851 | 0.002240 | 0.001602 |
| has_bit_and_test.test | RUN | 0.362673 | 1.299371 | 2.871585 | 0.001529 | 0.001757 | 0.001923 |
| has_bit_and_assign_test.test | RUN | 0.342198 | 1.278667 | 2.883797 | 0.002038 | 0.002096 | 0.001908 |
| has_binary_classes9_test.test | RUN | 0.395232 | 1.572618 | 3.201801 | 0.002004 | 0.002134 | 0.001848 |
| has_binary_classes8_test.test | RUN | 0.388604 | 1.583925 | 3.215140 | 0.002067 | 0.001959 | 0.001540 |
| has_binary_classes7_test.test | RUN | 0.400431 | 1.523983 | 3.217155 | 0.001962 | 0.002056 | 0.001810 |
| has_binary_classes6_test.test | RUN | 0.374640 | 1.465534 | 3.120827 | 0.001959 | 0.002130 | 0.001744 |
| has_binary_classes5_test.test | RUN | 0.387192 | 1.495172 | 3.191714 | 0.001915 | 0.002035 | 0.001889 |
| has_binary_classes4_test.test | RUN | 0.376435 | 1.500988 | 3.209393 | 0.001816 | 0.002028 | 0.001567 |
| has_binary_classes3_test.test | RUN | 0.399469 | 1.520535 | 3.092302 | 0.001996 | 0.002061 | 0.001804 |
| has_binary_classes2_test.test | RUN | 0.395875 | 1.546792 | 3.162448 | 0.002026 | 0.001848 | 0.001802 |
| has_binary_classes1_test.test | RUN | 0.399022 | 1.480570 | 3.129914 | 0.001795 | 0.001698 | 0.001805 |
| has_binary_classes0_test.test | RUN | 0.399741 | 1.558228 | 3.095318 | 0.002052 | 0.001682 | 0.001819 |
| function_traits_test.test | RUN | 0.163295 | 0.404959 | 0.688517 | 0.002039 | 0.001726 | 0.001886 |
| floating_point_promotion_test.test | RUN | 0.157363 | 0.365617 | 0.636882 | 0.001552 | 0.001888 | 0.001758 |
| extent_test.test | RUN | 0.160626 | 0.379228 | 0.692570 | 0.001920 | 0.001691 | 0.001740 |
| enable_if_test.test | RUN | 0.151494 | 0.335258 | 0.512119 | 0.001694 | 0.001955 | 0.001831 |
| disjunction_test.test | RUN | 0.159022 | 0.355348 | 0.545393 | 0.001920 | 0.001908 | 0.001865 |
| detected_test.test | RUN | 0.156547 | 0.323723 | 0.513547 | 0.001858 | 0.001984 | 0.001748 |
| detected_or_test.test | RUN | 0.156362 | 0.341285 | 0.529832 | 0.001992 | 0.001858 | 0.001734 |
| decay_test.test | RUN | 0.455373 | 1.443645 | 3.525650 | 0.001779 | 0.001845 | 0.001913 |
| cxx14_aliases_test.test | RUN | 0.263381 | 0.524793 | 0.927827 | 0.001695 | 0.002060 | 0.001778 |
| copy_reference_test.test | RUN | 0.150849 | 0.353457 | 0.547593 | 0.001887 | 0.002074 | 0.001836 |
| copy_cv_test.test | RUN | 0.159975 | 0.353171 | 0.597968 | 0.002052 | 0.001878 | 0.001794 |
| copy_cv_ref_test.test | RUN | 0.232117 | 0.645080 | 1.349298 | 0.001971 | 0.001744 | 0.001871 |
| conjunction_test.test | RUN | 0.155615 | 0.346793 | 0.573850 | 0.002032 | 0.001946 | 0.001874 |
| conditional_test.test | RUN | 0.156716 | 0.345647 | 0.551826 | 0.001702 | 0.001571 | 0.001780 |
| common_type_test.test | RUN | 0.208318 | 0.546809 | 1.137284 | 0.001882 | 0.001823 | 0.001927 |
| common_type_sfinae_test.test | RUN | 0.144197 | 0.326051 | 0.497131 | 0.001803 | 0.001728 | 0.001845 |
| common_type_sfinae2_test.test | RUN | 0.159623 | 0.357766 | 0.549964 | 0.001646 | 0.001712 | 0.001586 |
| common_type_6_test.test | RUN | 0.165725 | 0.348194 | 0.570750 | 0.001639 | 0.001712 | 0.001837 |
| common_type_5_test.test | RUN | 0.161943 | 0.347664 | 0.563493 | 0.001934 | 0.001775 | 0.001664 |
| common_type_4_test.test | RUN | 0.169275 | 0.376882 | 0.660748 | 0.001985 | 0.001656 | 0.001893 |
| common_type_3_test.test | RUN | 0.152130 | 0.309327 | 0.494486 | 0.001823 | 0.001589 | 0.001590 |
| common_type_2_test.test | RUN | 0.212839 | 0.542864 | 1.057460 | 0.001851 | 0.002004 | 0.001822 |
| alignment_of_test.test | RUN | 0.165650 | 0.423290 | 0.687478 | 0.001852 | 0.001786 | 0.001848 |
| alignment_of_a2_test.test | RUN | 0.163914 | 0.404840 | 0.682794 | 0.002016 | 0.001878 | 0.001749 |
| aligned_storage_test.test | RUN | 0.172122 | 0.411330 | 0.603101 | 0.001908 | 0.001831 | 0.001729 |
| aligned_storage_empy_test.test | RUN | 0.196401 | 0.474260 | 0.823917 | 0.001885 | 0.002093 | 0.001662 |
| aligned_storage_a2_test.test | RUN | 0.166917 | 0.404003 | 0.613528 | 0.002200 | 0.002281 | 0.002049 |
| add_volatile_test.test | RUN | 0.416779 | 1.300814 | 3.162645 | 0.001795 | 0.001788 | 0.001724 |
| add_rvalue_reference_test.test | RUN | 0.472244 | 1.415870 | 3.726294 | 0.001675 | 0.002072 | 0.001827 |
| add_reference_test.test | RUN | 0.458144 | 1.393865 | 3.683954 | 0.001828 | 0.002038 | 0.001853 |
| add_pointer_test.test | RUN | 0.279549 | 0.788825 | 1.848211 | 0.001844 | 0.001658 | 0.001791 |
| add_lvalue_reference_test.test | RUN | 0.457508 | 1.372468 | 3.670509 | 0.001710 | 0.001836 | 0.001867 |
| add_cv_test.test | RUN | 0.434849 | 1.294987 | 3.468084 | 0.001782 | 0.001924 | 0.001880 |
| add_const_test.test | RUN | 0.432972 | 1.378452 | 3.434424 | 0.001800 | 0.001701 | 0.001840 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.152407 | 0.327336 | 0.508536 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.154019 | 0.330820 | 0.520575 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.142244 | 0.307639 | 0.497790 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.144947 | 0.309735 | 0.496583 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.147023 | 0.310379 | 0.480316 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.144850 | 0.321784 | 0.484214 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.147580 | 0.325933 | 0.476811 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.144378 | 0.313656 | 0.482246 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.146547 | 0.318565 | 0.494308 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.148719 | 0.314508 | 0.488786 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.146025 | 0.324307 | 0.494407 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.146922 | 0.315638 | 0.485244 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.149087 | 0.322262 | 0.485182 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.147144 | 0.310772 | 0.488835 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.140424 | 0.324107 | 0.497810 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.143615 | 0.313227 | 0.487460 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.147266 | 0.319426 | 0.486207 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.148558 | 0.314314 | 0.502918 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.146737 | 0.326850 | 0.490361 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.146423 | 0.311344 | 0.481494 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.148634 | 0.316244 | 0.493396 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.147564 | 0.321144 | 0.488563 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.239863 | 0.722834 | 1.391742 | 0.001854 | 0.001950 | 0.001854 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.232968 | 0.692032 | 1.397212 | 0.001744 | 0.001808 | 0.001718 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.237393 | 0.709459 | 1.359838 | 0.001826 | 0.001345 | 0.002074 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.236953 | 0.692953 | 1.358702 | 0.001554 | 0.001486 | 0.001274 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.141739 | 0.469118 | 0.829739 | 0.001647 | 0.001359 | 0.001299 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.002×, 0.998× | 0.998× |
| clang | 1.029× | 1.027×, 1.031× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001402s | 0.001438s | 0.001431s | byte equality observed |
| add_cv_test.test | 10 | 0.001415s | 0.001393s | 0.001419s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001418s | 0.001426s | 0.001394s | byte equality observed |
| add_pointer_test.test | 10 | 0.001403s | 0.001386s | 0.001399s | byte equality observed |
| add_reference_test.test | 9 | 0.001422s | 0.001414s | 0.001420s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001399s | 0.001404s | 0.001433s | byte equality observed |
| add_volatile_test.test | 10 | 0.001402s | 0.001378s | 0.001401s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001548s | 0.001576s | 0.001572s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001383s | 0.001421s | 0.001428s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001534s | 0.001559s | 0.001558s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001428s | 0.001394s | 0.001434s | byte equality observed |
| alignment_of_test.test | 10 | 0.001380s | 0.001425s | 0.001412s | byte equality observed |
| common_type_2_test.test | 10 | 0.001387s | 0.001428s | 0.001406s | byte equality observed |
| common_type_3_test.test | 10 | 0.001374s | 0.001387s | 0.001427s | byte equality observed |
| common_type_4_test.test | 10 | 0.001411s | 0.001401s | 0.001415s | byte equality observed |
| common_type_5_test.test | 10 | 0.001419s | 0.001377s | 0.001416s | byte equality observed |
| common_type_6_test.test | 10 | 0.001413s | 0.001421s | 0.001433s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001407s | 0.001417s | 0.001394s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001397s | 0.001376s | 0.001438s | byte equality observed |
| common_type_test.test | 10 | 0.001398s | 0.001421s | 0.001419s | byte equality observed |
| conditional_test.test | 10 | 0.001407s | 0.001391s | 0.001399s | byte equality observed |
| conjunction_test.test | 9 | 0.001397s | 0.001414s | 0.001417s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001418s | 0.001391s | 0.001415s | byte equality observed |
| copy_cv_test.test | 10 | 0.001393s | 0.001399s | 0.001410s | byte equality observed |
| copy_reference_test.test | 10 | 0.001410s | 0.001413s | 0.001429s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001409s | 0.001443s | 0.001414s | byte equality observed |
| decay_test.test | 10 | 0.001426s | 0.001415s | 0.001444s | byte equality observed |
| detected_or_test.test | 10 | 0.001404s | 0.001417s | 0.001413s | byte equality observed |
| detected_test.test | 10 | 0.001398s | 0.001390s | 0.001443s | byte equality observed |
| disjunction_test.test | 10 | 0.001418s | 0.001377s | 0.001433s | byte equality observed |
| enable_if_test.test | 10 | 0.001392s | 0.001440s | 0.001457s | byte equality observed |
| extent_test.test | 10 | 0.001396s | 0.001444s | 0.001441s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001390s | 0.001403s | 0.001433s | byte equality observed |
| function_traits_test.test | 10 | 0.001404s | 0.001419s | 0.001396s | byte equality observed |
| has_binary_classes0_test.test | 9 | 0.001409s | 0.001388s | 0.001438s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001417s | 0.001409s | 0.001416s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001388s | 0.001444s | 0.001435s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001416s | 0.001430s | 0.001442s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001401s | 0.001403s | 0.001427s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001402s | 0.001409s | 0.001419s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001408s | 0.001402s | 0.001401s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001398s | 0.001459s | 0.001400s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001410s | 0.001405s | 0.001420s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001394s | 0.001429s | 0.001422s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001423s | 0.001410s | 0.001407s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001386s | 0.001438s | 0.001414s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001392s | 0.001438s | 0.001438s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001407s | 0.001413s | 0.001447s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001386s | 0.001378s | 0.001440s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001422s | 0.001441s | 0.001433s | byte equality observed |
| has_complement_test.test | 10 | 0.001417s | 0.001403s | 0.001465s | byte equality observed |
| has_dereference_test.test | 10 | 0.001400s | 0.001425s | 0.001392s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001413s | 0.001437s | 0.001414s | byte equality observed |
| has_divides_test.test | 10 | 0.001426s | 0.001427s | 0.001426s | byte equality observed |
| has_equal_to_test.test | 9 | 0.001426s | 0.001400s | 0.001407s | byte equality observed |
| has_greater_equal_test.test | 9 | 0.001424s | 0.001391s | 0.001441s | byte equality observed |
| has_greater_test.test | 10 | 0.001406s | 0.001423s | 0.001449s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001405s | 0.001413s | 0.001420s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001414s | 0.001385s | 0.001437s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001408s | 0.001410s | 0.001424s | byte equality observed |
| has_less_test.test | 9 | 0.001425s | 0.001410s | 0.001410s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001407s | 0.001396s | 0.001401s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001393s | 0.001435s | 0.001418s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001385s | 0.001390s | 0.001409s | byte equality observed |
| has_minus_assign_test.test | 8 | 0.001407s | 0.001419s | 0.001413s | byte equality observed |
| has_minus_test.test | 10 | 0.001383s | 0.001415s | 0.001404s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001417s | 0.001388s | 0.001412s | byte equality observed |
| has_modulus_test.test | 10 | 0.001432s | 0.001402s | 0.001437s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001388s | 0.001404s | 0.001432s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001408s | 0.001407s | 0.001406s | byte equality observed |
| has_negate_test.test | 10 | 0.001388s | 0.001370s | 0.001407s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001398s | 0.001386s | 0.001451s | byte equality observed |
| has_nothrow_assign_test.test | 9 | 0.001418s | 0.001410s | 0.001404s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001402s | 0.001381s | 0.001445s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001417s | 0.001394s | 0.001432s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001418s | 0.001435s | 0.001402s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001403s | 0.001420s | 0.001424s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001414s | 0.001414s | 0.001391s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001395s | 0.001405s | 0.001424s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001418s | 0.001367s | 0.001406s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001393s | 0.001405s | 0.001412s | byte equality observed |
| has_plus_test.test | 10 | 0.001400s | 0.001422s | 0.001408s | byte equality observed |
| has_post_decrement_test.test | 8 | 0.001411s | 0.001406s | 0.001408s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001416s | 0.001413s | 0.001428s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001422s | 0.001442s | 0.001441s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001399s | 0.001404s | 0.001413s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001422s | 0.001415s | 0.001413s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001410s | 0.001397s | 0.001420s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001390s | 0.001422s | 0.001419s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001404s | 0.001397s | 0.001439s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001390s | 0.001386s | 0.001405s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001396s | 0.001429s | 0.001392s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001434s | 0.001384s | 0.001413s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001419s | 0.001389s | 0.001402s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001419s | 0.001389s | 0.001434s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001421s | 0.001407s | 0.001437s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001496s | 0.001481s | 0.001517s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001476s | 0.001459s | 0.001503s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001510s | 0.001486s | 0.001533s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001443s | 0.001457s | 0.001414s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001387s | 0.001414s | 0.001387s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001409s | 0.001409s | 0.001441s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001408s | 0.001421s | 0.001444s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001439s | 0.001420s | 0.001429s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001413s | 0.001394s | 0.001429s | byte equality observed |
| integral_constant_test.test | 10 | 0.000650s | 0.000649s | 0.001410s | byte equality observed |
| is_abstract_test.test | 9 | 0.001406s | 0.001411s | 0.001399s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001417s | 0.001397s | 0.001400s | byte equality observed |
| is_array_test.test | 10 | 0.001419s | 0.001389s | 0.001399s | byte equality observed |
| is_assignable_test.test | 10 | 0.001422s | 0.001393s | 0.001414s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001416s | 0.001402s | 0.001408s | byte equality observed |
| is_base_of_test.test | 8 | 0.001416s | 0.001394s | 0.001425s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001435s | 0.001390s | 0.001430s | byte equality observed |
| is_class_test.test | 10 | 0.001408s | 0.001397s | 0.001412s | byte equality observed |
| is_complete_test.test | 10 | 0.001400s | 0.001418s | 0.001407s | byte equality observed |
| is_complex_test.test | 10 | 0.001413s | 0.001423s | 0.001403s | byte equality observed |
| is_compound_test.test | 10 | 0.001420s | 0.001415s | 0.001419s | byte equality observed |
| is_const_test.test | 10 | 0.001405s | 0.001382s | 0.001422s | byte equality observed |
| is_constructible_test.test | 10 | 0.001410s | 0.001409s | 0.001416s | byte equality observed |
| is_convertible_test.test | 10 | 0.001404s | 0.001392s | 0.001406s | byte equality observed |
| is_copy_assignable_test.test | 8 | 0.001400s | 0.001383s | 0.001396s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001425s | 0.001378s | 0.001383s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001394s | 0.001420s | 0.001431s | byte equality observed |
| is_destructible_test.test | 10 | 0.001401s | 0.001386s | 0.001425s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001422s | 0.001399s | 0.001406s | byte equality observed |
| is_detected_test.test | 10 | 0.001421s | 0.001405s | 0.001435s | byte equality observed |
| is_empty_test.test | 10 | 0.001404s | 0.001426s | 0.001413s | byte equality observed |
| is_enum_test.test | 10 | 0.001424s | 0.001389s | 0.001408s | byte equality observed |
| is_final_test.test | 10 | 0.001397s | 0.001397s | 0.001393s | byte equality observed |
| is_float_test.test | 10 | 0.001402s | 0.001428s | 0.001422s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001421s | 0.001396s | 0.001396s | byte equality observed |
| is_function_test.test | 10 | 0.001410s | 0.001438s | 0.001400s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001410s | 0.001393s | 0.001415s | byte equality observed |
| is_integral_test.test | 10 | 0.001407s | 0.001425s | 0.001395s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001405s | 0.001390s | 0.001387s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001408s | 0.001417s | 0.001409s | byte equality observed |
| is_member_func_test.test | 10 | 0.001401s | 0.001426s | 0.001423s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001406s | 0.001414s | 0.001407s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001418s | 0.001404s | 0.001401s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001424s | 0.001407s | 0.001406s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001403s | 0.001411s | 0.001392s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001420s | 0.001436s | 0.001402s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001423s | 0.001408s | 0.001422s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001420s | 0.001409s | 0.001388s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001418s | 0.001417s | 0.001437s | byte equality observed |
| is_object_test.test | 10 | 0.001414s | 0.001401s | 0.001402s | byte equality observed |
| is_pod_test.test | 10 | 0.001419s | 0.001432s | 0.001398s | byte equality observed |
| is_pointer_test.test | 10 | 0.001418s | 0.001408s | 0.001400s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001410s | 0.001421s | 0.001437s | byte equality observed |
| is_reference_test.test | 10 | 0.001396s | 0.001401s | 0.001397s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001423s | 0.001415s | 0.001449s | byte equality observed |
| is_same_test.test | 10 | 0.001415s | 0.001389s | 0.001435s | byte equality observed |
| is_scalar_test.test | 10 | 0.001438s | 0.001402s | 0.001413s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001420s | 0.001374s | 0.001444s | byte equality observed |
| is_signed_test.test | 10 | 0.001430s | 0.001390s | 0.001398s | byte equality observed |
| is_stateless_test.test | 10 | 0.001395s | 0.001397s | 0.001394s | byte equality observed |
| is_swappable_test.test | 10 | 0.001391s | 0.001415s | 0.001430s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001462s | 0.001446s | 0.001404s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001427s | 0.001415s | 0.001434s | byte equality observed |
| is_union_test.test | 10 | 0.001430s | 0.001424s | 0.001464s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001391s | 0.001378s | 0.001410s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001404s | 0.001414s | 0.001379s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001398s | 0.001387s | 0.001401s | byte equality observed |
| is_void_test.test | 10 | 0.001396s | 0.001416s | 0.001418s | byte equality observed |
| is_volatile_test.test | 10 | 0.001429s | 0.001387s | 0.001427s | byte equality observed |
| make_signed_test.test | 10 | 0.001395s | 0.001403s | 0.001413s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001403s | 0.001424s | 0.001431s | byte equality observed |
| make_void_test.test | 10 | 0.001452s | 0.001428s | 0.001441s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000653s | 0.000647s | 0.001416s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000669s | 0.000666s | 0.001416s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000663s | 0.000654s | 0.001400s | byte equality observed |
| negation_test.test | 10 | 0.001467s | 0.001464s | 0.001394s | byte equality observed |
| promote_basic_test.test | 10 | 0.000661s | 0.000670s | 0.001402s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000656s | 0.000662s | 0.001411s | byte equality observed |
| promote_enum_test.test | 10 | 0.000658s | 0.000656s | 0.001403s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000657s | 0.000670s | 0.001407s | byte equality observed |
| rank_test.test | 10 | 0.001435s | 0.001409s | 0.001400s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001447s | 0.001425s | 0.001407s | byte equality observed |
| remove_bounds_test.test | 9 | 0.001396s | 0.001457s | 0.001403s | byte equality observed |
| remove_const_test.test | 10 | 0.001430s | 0.001382s | 0.001428s | byte equality observed |
| remove_cv_ref_test.test | 9 | 0.001404s | 0.001390s | 0.001419s | byte equality observed |
| remove_cv_test.test | 10 | 0.001379s | 0.001395s | 0.001432s | byte equality observed |
| remove_extent_test.test | 9 | 0.001424s | 0.001430s | 0.001410s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001421s | 0.001415s | 0.001431s | byte equality observed |
| remove_reference_test.test | 10 | 0.001410s | 0.001406s | 0.001392s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001426s | 0.001406s | 0.001443s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001399s | 0.001433s | 0.001423s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001420s | 0.001415s | 0.001434s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001411s | 0.001365s | 0.001403s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001407s | 0.001403s | 0.001443s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001405s | 0.001384s | 0.001450s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001420s | 0.001396s | 0.001414s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001424s | 0.001393s | 0.001426s | byte equality observed |
| type_identity_test.test | 10 | 0.001434s | 0.001427s | 0.001415s | byte equality observed |
| type_traits_test.test | 10 | 0.000649s | 0.000644s | 0.001428s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001574s | 0.001538s | 0.001572s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
