# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.162409 | 0.448867 | 0.756420 | 0.001908 | 0.001910 | 0.002184 |
| type_traits_test.test | RUN | 0.238971 | 0.462284 | 0.807603 | 0.000693 | 0.000787 | 0.001890 |
| type_identity_test.test | RUN | 0.478356 | 1.766003 | 4.525355 | 0.001960 | 0.001892 | 0.001920 |
| tricky_rvalue_test.test | RUN | 0.151435 | 0.361896 | 0.606453 | 0.001776 | 0.001783 | 0.001837 |
| tricky_partial_spec_test.test | RUN | 0.194521 | 0.539743 | 1.006108 | 0.002030 | 0.001720 | 0.001686 |
| tricky_is_enum_test.test | RUN | 0.144625 | 0.347589 | 0.557324 | 0.001853 | 0.002044 | 0.002010 |
| tricky_incomplete_type_test.test | RUN | 0.243332 | 0.540024 | 0.956397 | 0.001703 | 0.001715 | 0.001865 |
| tricky_function_type_test.test | RUN | 0.204630 | 0.560913 | 1.124084 | 0.001929 | 0.001703 | 0.001854 |
| tricky_add_pointer_test.test | RUN | 0.308000 | 1.042416 | 2.496285 | 0.001892 | 0.002030 | 0.002028 |
| tricky_abstract_type_test.test | RUN | 0.156708 | 0.352608 | 0.576242 | 0.001699 | 0.001786 | 0.001934 |
| remove_volatile_test.test | RUN | 0.430213 | 1.438803 | 3.944854 | 0.002050 | 0.001840 | 0.002022 |
| remove_reference_test.test | RUN | 0.441727 | 1.519535 | 4.136264 | 0.001883 | 0.001840 | 0.002032 |
| remove_pointer_test.test | RUN | 0.455896 | 1.644339 | 4.393653 | 0.001862 | 0.002110 | 0.001780 |
| remove_extent_test.test | RUN | 0.446892 | 1.578795 | 4.196141 | 0.001949 | 0.002143 | 0.001639 |
| remove_cv_test.test | RUN | 0.437125 | 1.546693 | 4.181918 | 0.002068 | 0.001817 | 0.002175 |
| remove_cv_ref_test.test | RUN | 0.916706 | 3.687475 | 10.086374 | 0.001848 | 0.001635 | 0.001933 |
| remove_const_test.test | RUN | 0.414212 | 1.430168 | 3.958739 | 0.001854 | 0.002099 | 0.001969 |
| remove_bounds_test.test | RUN | 0.448945 | 1.527730 | 4.204098 | 0.002008 | 0.001891 | 0.002036 |
| remove_all_extents_test.test | RUN | 0.431400 | 1.615621 | 4.195461 | 0.001736 | 0.001976 | 0.001870 |
| rank_test.test | RUN | 0.151323 | 0.372324 | 0.619912 | 0.001574 | 0.001894 | 0.001822 |
| promote_mpl_test.test | RUN | 0.121298 | 0.315253 | 0.415493 | 0.000808 | 0.000949 | 0.001783 |
| promote_enum_test.test | RUN | 0.030039 | 0.082829 | 0.091778 | 0.000694 | 0.000914 | 0.001585 |
| promote_enum_msvc_bug_test.test | RUN | 0.026964 | 0.072475 | 0.067027 | 0.000781 | 0.000868 | 0.001658 |
| promote_basic_test.test | RUN | 0.033333 | 0.097609 | 0.094014 | 0.000737 | 0.000931 | 0.002086 |
| negation_test.test | RUN | 0.149589 | 0.336423 | 0.492417 | 0.001898 | 0.001905 | 0.001760 |
| mpl_interop_test3.test | RUN | 0.115131 | 0.303984 | 0.353272 | 0.000828 | 0.000739 | 0.001817 |
| mpl_interop_test2.test | RUN | 0.042434 | 0.083491 | 0.089818 | 0.000709 | 0.000740 | 0.001786 |
| mpl_interop_test1.test | RUN | 0.021685 | 0.061803 | 0.059268 | 0.000740 | 0.000796 | 0.001936 |
| make_void_test.test | RUN | 0.156007 | 0.357266 | 0.617468 | 0.001898 | 0.002026 | 0.002032 |
| make_unsigned_test.test | RUN | 0.183206 | 0.471540 | 0.880040 | 0.001668 | 0.001830 | 0.001871 |
| make_signed_test.test | RUN | 0.186928 | 0.499904 | 0.860198 | 0.001619 | 0.001602 | 0.001926 |
| is_volatile_test.test | RUN | 0.169059 | 0.414759 | 0.697719 | 0.001684 | 0.001704 | 0.001849 |
| is_void_test.test | RUN | 0.157420 | 0.382050 | 0.629939 | 0.001715 | 0.002086 | 0.002080 |
| is_virtual_base_of_test.test | RUN | 0.181226 | 0.496200 | 0.880628 | 0.001589 | 0.001694 | 0.001844 |
| is_unsigned_test.test | RUN | 0.160672 | 0.387510 | 0.643787 | 0.001688 | 0.001841 | 0.001808 |
| is_unscoped_enum_test.test | RUN | 0.157865 | 0.366902 | 0.551058 | 0.001716 | 0.001853 | 0.002056 |
| is_union_test.test | RUN | 0.173115 | 0.451356 | 0.842786 | 0.001743 | 0.001834 | 0.001910 |
| is_unbounded_array_test.test | RUN | 0.159307 | 0.367934 | 0.638917 | 0.001736 | 0.002116 | 0.001930 |
| is_trivially_copyable_test.test | RUN | 0.260891 | 0.827168 | 1.632119 | 0.002046 | 0.001718 | 0.002069 |
| is_swappable_test.test | RUN | 0.215337 | 0.607656 | 1.217200 | 0.001645 | 0.002080 | 0.001649 |
| is_stateless_test.test | RUN | 0.243884 | 0.686755 | 1.432591 | 0.001706 | 0.001708 | 0.001734 |
| is_signed_test.test | RUN | 0.163308 | 0.382723 | 0.676706 | 0.001888 | 0.001701 | 0.001710 |
| is_scoped_enum_test.test | RUN | 0.157536 | 0.351693 | 0.569083 | 0.001818 | 0.002090 | 0.002018 |
| is_scalar_test.test | RUN | 0.217704 | 0.646886 | 1.261283 | 0.001722 | 0.001741 | 0.002022 |
| is_same_test.test | RUN | 0.159666 | 0.378164 | 0.595337 | 0.001724 | 0.002008 | 0.002002 |
| is_rvalue_reference_test.test | RUN | 0.167945 | 0.428055 | 0.734859 | 0.001687 | 0.001746 | 0.001952 |
| is_reference_test.test | RUN | 0.168592 | 0.419979 | 0.735831 | 0.001797 | 0.001914 | 0.001880 |
| is_polymorphic_test.test | RUN | 0.173425 | 0.447605 | 0.803242 | 0.001748 | 0.002036 | 0.002000 |
| is_pointer_test.test | RUN | 0.171073 | 0.438215 | 0.763849 | 0.001851 | 0.001810 | 0.001752 |
| is_pod_test.test | RUN | 0.231185 | 0.711378 | 1.439143 | 0.001794 | 0.001950 | 0.002016 |
| is_object_test.test | RUN | 0.156898 | 0.379022 | 0.597349 | 0.001854 | 0.001937 | 0.001747 |
| is_nothrow_swappable_test.test | RUN | 0.235466 | 0.652693 | 1.338155 | 0.001954 | 0.002043 | 0.002006 |
| is_nothrow_move_constructible_test.test | RUN | 0.224059 | 0.721661 | 1.417126 | 0.001756 | 0.001662 | 0.001627 |
| is_nothrow_move_assignable_test.test | RUN | 0.227402 | 0.711088 | 1.423427 | 0.001555 | 0.002130 | 0.001668 |
| is_noncopyable_test.test | RUN | 0.164323 | 0.361460 | 0.582852 | 0.001823 | 0.001870 | 0.001823 |
| is_member_pointer_test.test | RUN | 0.156011 | 0.376229 | 0.608447 | 0.001968 | 0.001952 | 0.002043 |
| is_member_obj_test.test | RUN | 0.156106 | 0.376117 | 0.651842 | 0.002034 | 0.001848 | 0.001839 |
| is_member_func_test.test | RUN | 0.163972 | 0.412496 | 0.698824 | 0.001780 | 0.001865 | 0.001679 |
| is_lvalue_reference_test.test | RUN | 0.167645 | 0.433512 | 0.742104 | 0.001780 | 0.002016 | 0.001463 |
| is_list_constructible_test.test | RUN | 0.194829 | 0.496140 | 0.878361 | 0.001838 | 0.002080 | 0.002086 |
| is_integral_test.test | RUN | 0.203751 | 0.613343 | 1.165767 | 0.001870 | 0.001754 | 0.001419 |
| is_fundamental_test.test | RUN | 0.207784 | 0.626092 | 1.208892 | 0.001814 | 0.001843 | 0.001711 |
| is_function_test.test | RUN | 0.166340 | 0.386201 | 0.675485 | 0.001834 | 0.001814 | 0.001986 |
| is_floating_point_test.test | RUN | 0.171259 | 0.429287 | 0.745361 | 0.001872 | 0.002110 | 0.001840 |
| is_float_test.test | RUN | 0.169863 | 0.440887 | 0.789883 | 0.001785 | 0.002076 | 0.002066 |
| is_final_test.test | RUN | 0.169226 | 0.443721 | 0.778999 | 0.001766 | 0.001704 | 0.001821 |
| is_enum_test.test | RUN | 0.155441 | 0.365114 | 0.591025 | 0.001513 | 0.001680 | 0.001656 |
| is_empty_test.test | RUN | 0.169126 | 0.403823 | 0.692128 | 0.001886 | 0.002068 | 0.002074 |
| is_detected_test.test | RUN | 0.154616 | 0.342819 | 0.514870 | 0.001765 | 0.002032 | 0.001876 |
| is_detected_exact_test.test | RUN | 0.151459 | 0.345658 | 0.552848 | 0.001695 | 0.001852 | 0.002106 |
| is_destructible_test.test | RUN | 0.218000 | 0.668482 | 1.418117 | 0.001696 | 0.002137 | 0.002006 |
| is_default_constr_test.test | RUN | 0.221303 | 0.714816 | 1.355017 | 0.001915 | 0.002069 | 0.002056 |
| is_copy_constructible_test.test | RUN | 0.239597 | 0.752980 | 1.434935 | 0.001928 | 0.001924 | 0.002048 |
| is_copy_assignable_test.test | RUN | 0.237781 | 0.733304 | 1.500904 | 0.001704 | 0.001994 | 0.002026 |
| is_convertible_test.test | RUN | 0.225683 | 0.651973 | 1.172215 | 0.001840 | 0.002070 | 0.002108 |
| is_constructible_test.test | RUN | 0.187634 | 0.469315 | 0.888900 | 0.001796 | 0.001778 | 0.001785 |
| is_const_test.test | RUN | 0.163172 | 0.406626 | 0.693152 | 0.001865 | 0.001711 | 0.001673 |
| is_compound_test.test | RUN | 0.154052 | 0.341085 | 0.540199 | 0.001667 | 0.002036 | 0.002093 |
| is_complex_test.test | RUN | 0.203467 | 0.466023 | 0.803477 | 0.001941 | 0.001989 | 0.002008 |
| is_complete_test.test | RUN | 0.179627 | 0.497828 | 0.932160 | 0.001759 | 0.001831 | 0.001524 |
| is_class_test.test | RUN | 0.166312 | 0.426167 | 0.760745 | 0.001738 | 0.001802 | 0.002087 |
| is_bounded_array_test.test | RUN | 0.156941 | 0.390346 | 0.620266 | 0.001701 | 0.001786 | 0.001880 |
| is_base_of_test.test | RUN | 0.164210 | 0.417287 | 0.734848 | 0.001896 | 0.001969 | 0.001710 |
| is_base_and_derived_test.test | RUN | 0.165498 | 0.409646 | 0.706912 | 0.001655 | 0.001964 | 0.002075 |
| is_assignable_test.test | RUN | 0.201887 | 0.593766 | 1.122930 | 0.001870 | 0.002105 | 0.001906 |
| is_array_test.test | RUN | 0.163444 | 0.410073 | 0.718780 | 0.001852 | 0.001916 | 0.002020 |
| is_arithmetic_test.test | RUN | 0.197122 | 0.605621 | 1.196216 | 0.001859 | 0.002044 | 0.001983 |
| is_abstract_test.test | RUN | 0.381854 | 1.596924 | 3.808681 | 0.001922 | 0.001961 | 0.001644 |
| integral_constant_test.test | RUN | 0.022713 | 0.060372 | 0.073200 | 0.000857 | 0.000931 | 0.001845 |
| has_virtual_destructor_test.test | RUN | 0.168039 | 0.459052 | 0.858776 | 0.001992 | 0.002117 | 0.002146 |
| has_unary_plus_test.test | RUN | 0.358835 | 1.830766 | 3.064345 | 0.001843 | 0.002111 | 0.001967 |
| has_unary_minus_test.test | RUN | 0.350697 | 1.844319 | 2.957151 | 0.001755 | 0.001823 | 0.002050 |
| has_trivial_move_constructor_test.test | RUN | 0.234190 | 0.712398 | 1.432044 | 0.001766 | 0.001944 | 0.001952 |
| has_trivial_move_assign_test.test | RUN | 0.230190 | 0.665012 | 1.283193 | 0.001920 | 0.002124 | 0.002102 |
| has_trivial_destructor_test.test | RUN | 0.235987 | 0.630947 | 1.493279 | 0.001835 | 0.001818 | 0.001759 |
| has_trivial_copy_test.test | RUN | 0.242545 | 0.754817 | 1.514132 | 0.002050 | 0.002099 | 0.001668 |
| has_trivial_constr_test.test | RUN | 0.238508 | 0.751621 | 1.446217 | 0.001804 | 0.001923 | 0.001976 |
| has_trivial_assign_test.test | RUN | 0.238101 | 0.743273 | 1.460495 | 0.002046 | 0.001999 | 0.002093 |
| has_right_shift_test.test | RUN | 0.367423 | 1.399549 | 3.126693 | 0.001740 | 0.001959 | 0.001818 |
| has_right_shift_assign_test.test | RUN | 0.341783 | 1.310610 | 2.965120 | 0.001782 | 0.001874 | 0.001724 |
| has_prefix_classes3_test.test | RUN | 0.248053 | 0.756860 | 1.521884 | 0.002034 | 0.001671 | 0.001836 |
| has_prefix_classes2_test.test | RUN | 0.254636 | 0.745899 | 1.481272 | 0.001794 | 0.001886 | 0.002092 |
| has_prefix_classes1_test.test | RUN | 0.252999 | 0.776694 | 1.528641 | 0.001857 | 0.002026 | 0.002038 |
| has_prefix_classes0_test.test | RUN | 0.249031 | 0.770316 | 1.533448 | 0.001784 | 0.002093 | 0.001959 |
| has_pre_increment_test.test | RUN | 0.344620 | 1.867881 | 2.998062 | 0.001726 | 0.001968 | 0.001578 |
| has_pre_decrement_test.test | RUN | 0.344054 | 1.831499 | 2.938000 | 0.001852 | 0.002096 | 0.001676 |
| has_postfix_classes3_test.test | RUN | 0.256618 | 0.778201 | 1.537618 | 0.001904 | 0.001874 | 0.002012 |
| has_postfix_classes2_test.test | RUN | 0.258437 | 0.764666 | 1.520562 | 0.001729 | 0.001835 | 0.002103 |
| has_postfix_classes1_test.test | RUN | 0.259308 | 0.764235 | 1.542894 | 0.001908 | 0.002106 | 0.002039 |
| has_postfix_classes0_test.test | RUN | 0.257665 | 0.780602 | 1.534291 | 0.001738 | 0.002040 | 0.002106 |
| has_post_increment_test.test | RUN | 0.346501 | 1.875526 | 3.016264 | 0.001688 | 0.002008 | 0.002046 |
| has_post_decrement_test.test | RUN | 0.342479 | 1.892281 | 3.024155 | 0.001800 | 0.001759 | 0.001759 |
| has_plus_test.test | RUN | 0.350435 | 1.255146 | 2.948513 | 0.001898 | 0.001609 | 0.002130 |
| has_plus_assign_test.test | RUN | 0.358406 | 1.247003 | 3.030846 | 0.001742 | 0.002100 | 0.001974 |
| has_operator_new_test.test | RUN | 0.233935 | 0.700733 | 1.322446 | 0.001760 | 0.001572 | 0.001596 |
| has_nothrow_destructor_test.test | RUN | 0.240497 | 0.754994 | 1.489877 | 0.001682 | 0.002080 | 0.001958 |
| has_nothrow_copy_test.test | RUN | 0.233766 | 0.724866 | 1.444798 | 0.001918 | 0.001847 | 0.002003 |
| has_nothrow_constr_test.test | RUN | 0.225854 | 0.709324 | 1.422010 | 0.001812 | 0.001926 | 0.001781 |
| has_nothrow_assign_test.test | RUN | 0.226630 | 0.712734 | 1.385667 | 0.001935 | 0.002064 | 0.001372 |
| has_not_equal_to_test.test | RUN | 0.356423 | 1.838408 | 3.028830 | 0.001801 | 0.001835 | 0.002002 |
| has_negate_test.test | RUN | 0.340051 | 1.292863 | 2.838780 | 0.001908 | 0.001433 | 0.001988 |
| has_multiplies_test.test | RUN | 0.346023 | 1.288803 | 2.979125 | 0.001868 | 0.001823 | 0.001855 |
| has_multiplies_assign_test.test | RUN | 0.353374 | 1.238828 | 2.957993 | 0.001925 | 0.002142 | 0.001604 |
| has_modulus_test.test | RUN | 0.342005 | 1.280594 | 2.946709 | 0.001893 | 0.001703 | 0.002030 |
| has_modulus_assign_test.test | RUN | 0.351765 | 1.269244 | 2.986464 | 0.001942 | 0.001929 | 0.002009 |
| has_minus_test.test | RUN | 0.357621 | 1.323072 | 3.015436 | 0.001837 | 0.002084 | 0.001612 |
| has_minus_assign_test.test | RUN | 0.364251 | 1.297545 | 2.994046 | 0.001848 | 0.001870 | 0.001672 |
| has_logical_or_test.test | RUN | 0.354535 | 1.314947 | 3.005648 | 0.001986 | 0.001810 | 0.001987 |
| has_logical_not_test.test | RUN | 0.347168 | 1.254689 | 2.875538 | 0.002030 | 0.001872 | 0.002005 |
| has_logical_and_test.test | RUN | 0.355726 | 1.308205 | 3.018021 | 0.001868 | 0.001857 | 0.001661 |
| has_less_test.test | RUN | 0.354043 | 1.807570 | 2.978008 | 0.001835 | 0.002110 | 0.001602 |
| has_less_equal_test.test | RUN | 0.348619 | 1.843525 | 3.012403 | 0.001846 | 0.001738 | 0.001972 |
| has_left_shift_test.test | RUN | 0.391112 | 1.618621 | 3.668380 | 0.002014 | 0.001709 | 0.001716 |
| has_left_shift_assign_test.test | RUN | 0.346865 | 1.283821 | 2.958051 | 0.001728 | 0.001669 | 0.001725 |
| has_greater_test.test | RUN | 0.355988 | 1.844762 | 3.015628 | 0.001860 | 0.001856 | 0.001614 |
| has_greater_equal_test.test | RUN | 0.345244 | 1.805949 | 2.966306 | 0.001821 | 0.001716 | 0.001959 |
| has_equal_to_test.test | RUN | 0.349707 | 1.797812 | 3.011731 | 0.001980 | 0.001848 | 0.001764 |
| has_divides_test.test | RUN | 0.341875 | 1.242119 | 3.004435 | 0.001604 | 0.002072 | 0.001828 |
| has_divides_assign_test.test | RUN | 0.346259 | 1.315993 | 2.886547 | 0.001832 | 0.001726 | 0.001842 |
| has_dereference_test.test | RUN | 0.348559 | 1.253743 | 2.904100 | 0.001890 | 0.001892 | 0.002200 |
| has_complement_test.test | RUN | 0.336195 | 1.828562 | 2.946676 | 0.001908 | 0.002090 | 0.001929 |
| has_bit_xor_test.test | RUN | 0.340911 | 1.265558 | 3.022050 | 0.001620 | 0.001839 | 0.001976 |
| has_bit_xor_assign_test.test | RUN | 0.357024 | 1.303052 | 2.969464 | 0.001861 | 0.001790 | 0.001705 |
| has_bit_or_test.test | RUN | 0.351703 | 1.294132 | 3.013024 | 0.001820 | 0.001864 | 0.001990 |
| has_bit_or_assign_test.test | RUN | 0.331585 | 1.312927 | 3.002273 | 0.001990 | 0.001943 | 0.001834 |
| has_bit_and_test.test | RUN | 0.332457 | 1.298492 | 2.938368 | 0.001692 | 0.001846 | 0.001846 |
| has_bit_and_assign_test.test | RUN | 0.342215 | 1.303517 | 3.002104 | 0.001962 | 0.002092 | 0.002010 |
| has_binary_classes9_test.test | RUN | 0.382713 | 1.546598 | 3.315024 | 0.002103 | 0.002016 | 0.001966 |
| has_binary_classes8_test.test | RUN | 0.380685 | 1.482636 | 3.306725 | 0.001737 | 0.002102 | 0.001713 |
| has_binary_classes7_test.test | RUN | 0.372520 | 1.531923 | 3.296046 | 0.001521 | 0.001937 | 0.001660 |
| has_binary_classes6_test.test | RUN | 0.379007 | 1.449004 | 3.251545 | 0.002034 | 0.002026 | 0.001570 |
| has_binary_classes5_test.test | RUN | 0.380963 | 1.519751 | 3.300223 | 0.001780 | 0.001992 | 0.001956 |
| has_binary_classes4_test.test | RUN | 0.374686 | 1.520326 | 3.285491 | 0.001840 | 0.002130 | 0.001784 |
| has_binary_classes3_test.test | RUN | 0.381949 | 1.518235 | 3.284153 | 0.001631 | 0.002022 | 0.001666 |
| has_binary_classes2_test.test | RUN | 0.379387 | 1.504605 | 3.272883 | 0.001825 | 0.002049 | 0.001841 |
| has_binary_classes1_test.test | RUN | 0.381337 | 1.551798 | 3.279983 | 0.001817 | 0.001899 | 0.001686 |
| has_binary_classes0_test.test | RUN | 0.384340 | 1.542523 | 3.205104 | 0.001716 | 0.001671 | 0.001969 |
| function_traits_test.test | RUN | 0.167316 | 0.394031 | 0.717098 | 0.001728 | 0.001921 | 0.001871 |
| floating_point_promotion_test.test | RUN | 0.163077 | 0.382252 | 0.669631 | 0.001790 | 0.002042 | 0.001605 |
| extent_test.test | RUN | 0.166736 | 0.402700 | 0.684691 | 0.001686 | 0.001906 | 0.001599 |
| enable_if_test.test | RUN | 0.153067 | 0.323761 | 0.544362 | 0.001883 | 0.001887 | 0.001621 |
| disjunction_test.test | RUN | 0.159735 | 0.347828 | 0.585378 | 0.001682 | 0.002010 | 0.002005 |
| detected_test.test | RUN | 0.155376 | 0.329399 | 0.533061 | 0.002126 | 0.001873 | 0.001674 |
| detected_or_test.test | RUN | 0.154381 | 0.351396 | 0.565980 | 0.001760 | 0.001768 | 0.002089 |
| decay_test.test | RUN | 0.429831 | 1.495140 | 3.490190 | 0.001726 | 0.001666 | 0.002034 |
| cxx14_aliases_test.test | RUN | 0.258220 | 0.514601 | 0.921358 | 0.001782 | 0.001687 | 0.002070 |
| copy_reference_test.test | RUN | 0.155799 | 0.356390 | 0.593554 | 0.001777 | 0.001698 | 0.001814 |
| copy_cv_test.test | RUN | 0.168264 | 0.376672 | 0.664456 | 0.001790 | 0.001949 | 0.002026 |
| copy_cv_ref_test.test | RUN | 0.234228 | 0.653540 | 1.422503 | 0.001783 | 0.002076 | 0.002060 |
| conjunction_test.test | RUN | 0.153885 | 0.348522 | 0.584737 | 0.001731 | 0.001864 | 0.002046 |
| conditional_test.test | RUN | 0.156358 | 0.355503 | 0.570467 | 0.001739 | 0.001704 | 0.002092 |
| common_type_test.test | RUN | 0.207316 | 0.554183 | 1.148075 | 0.001798 | 0.002000 | 0.001772 |
| common_type_sfinae_test.test | RUN | 0.151950 | 0.329778 | 0.560527 | 0.001750 | 0.001748 | 0.001977 |
| common_type_sfinae2_test.test | RUN | 0.158390 | 0.356291 | 0.570529 | 0.001739 | 0.001767 | 0.001639 |
| common_type_6_test.test | RUN | 0.163715 | 0.368597 | 0.589505 | 0.001826 | 0.001756 | 0.001938 |
| common_type_5_test.test | RUN | 0.167455 | 0.346880 | 0.587648 | 0.001815 | 0.001709 | 0.001799 |
| common_type_4_test.test | RUN | 0.176044 | 0.399354 | 0.681775 | 0.001806 | 0.002076 | 0.001906 |
| common_type_3_test.test | RUN | 0.153208 | 0.325515 | 0.524487 | 0.001489 | 0.001612 | 0.001604 |
| common_type_2_test.test | RUN | 0.209061 | 0.567454 | 1.118366 | 0.001904 | 0.002130 | 0.001448 |
| alignment_of_test.test | RUN | 0.168237 | 0.426280 | 0.723684 | 0.001435 | 0.001963 | 0.001730 |
| alignment_of_a2_test.test | RUN | 0.165744 | 0.420110 | 0.730516 | 0.001828 | 0.001952 | 0.001608 |
| aligned_storage_test.test | RUN | 0.169347 | 0.417410 | 0.674649 | 0.001863 | 0.001725 | 0.001595 |
| aligned_storage_empy_test.test | RUN | 0.188453 | 0.492233 | 0.869325 | 0.001815 | 0.001944 | 0.001946 |
| aligned_storage_a2_test.test | RUN | 0.169126 | 0.413383 | 0.658875 | 0.001424 | 0.002026 | 0.001856 |
| add_volatile_test.test | RUN | 0.374918 | 1.231099 | 3.280740 | 0.001707 | 0.001644 | 0.002063 |
| add_rvalue_reference_test.test | RUN | 0.415743 | 1.389486 | 3.854692 | 0.001683 | 0.001656 | 0.002058 |
| add_reference_test.test | RUN | 0.400480 | 1.425923 | 3.784889 | 0.001759 | 0.002062 | 0.002026 |
| add_pointer_test.test | RUN | 0.258324 | 0.789764 | 1.931575 | 0.001722 | 0.001929 | 0.002070 |
| add_lvalue_reference_test.test | RUN | 0.410946 | 1.387926 | 3.783093 | 0.001739 | 0.001889 | 0.001874 |
| add_cv_test.test | RUN | 0.392067 | 1.308160 | 3.463184 | 0.001773 | 0.001717 | 0.001963 |
| add_const_test.test | RUN | 0.385510 | 1.400357 | 3.560779 | 0.001744 | 0.001777 | 0.001844 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.150567 | 0.325544 | 0.539220 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.144816 | 0.340350 | 0.559632 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.141916 | 0.315563 | 0.515052 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.142213 | 0.326199 | 0.470300 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.141818 | 0.318959 | 0.511973 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.144243 | 0.329487 | 0.506673 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.146582 | 0.319009 | 0.511158 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.142749 | 0.326546 | 0.507338 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.143018 | 0.314906 | 0.501448 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.144920 | 0.331001 | 0.506116 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.143238 | 0.316710 | 0.505505 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.143785 | 0.328749 | 0.506788 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.143640 | 0.313919 | 0.507241 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.147593 | 0.326113 | 0.517413 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.144066 | 0.314289 | 0.507155 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.141054 | 0.326662 | 0.504038 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.141122 | 0.316932 | 0.513919 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.146702 | 0.328509 | 0.525238 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.144607 | 0.316302 | 0.508766 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.143159 | 0.318456 | 0.509855 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.147191 | 0.321282 | 0.500123 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.145978 | 0.323534 | 0.520318 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.234967 | 0.711014 | 1.458981 | 0.001726 | 0.001862 | 0.002038 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.225600 | 0.704246 | 1.446077 | 0.001736 | 0.001748 | 0.001866 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.230630 | 0.705801 | 1.414999 | 0.001624 | 0.001435 | 0.001442 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.230794 | 0.701720 | 1.398790 | 0.001483 | 0.001496 | 0.001412 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.130467 | 0.437602 | 0.870603 | 0.001363 | 0.001591 | 0.001273 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.999×, 1.000× | 1.003× |
| clang | 1.025× | 1.027×, 1.023× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001459s | 0.001415s | 0.001421s | byte equality observed |
| add_cv_test.test | 10 | 0.001434s | 0.001449s | 0.001413s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001443s | 0.001425s | 0.001423s | byte equality observed |
| add_pointer_test.test | 10 | 0.001443s | 0.001417s | 0.001377s | byte equality observed |
| add_reference_test.test | 10 | 0.001420s | 0.001425s | 0.001397s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001451s | 0.001418s | 0.001415s | byte equality observed |
| add_volatile_test.test | 10 | 0.001439s | 0.001449s | 0.001430s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001560s | 0.001530s | 0.001592s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001419s | 0.001399s | 0.001445s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001570s | 0.001577s | 0.001601s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001415s | 0.001408s | 0.001437s | byte equality observed |
| alignment_of_test.test | 10 | 0.001411s | 0.001412s | 0.001448s | byte equality observed |
| common_type_2_test.test | 10 | 0.001435s | 0.001404s | 0.001410s | byte equality observed |
| common_type_3_test.test | 10 | 0.001412s | 0.001396s | 0.001410s | byte equality observed |
| common_type_4_test.test | 10 | 0.001405s | 0.001448s | 0.001407s | byte equality observed |
| common_type_5_test.test | 10 | 0.001418s | 0.001409s | 0.001421s | byte equality observed |
| common_type_6_test.test | 10 | 0.001434s | 0.001433s | 0.001404s | byte equality observed |
| common_type_sfinae2_test.test | 9 | 0.001414s | 0.001441s | 0.001440s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001406s | 0.001437s | 0.001416s | byte equality observed |
| common_type_test.test | 10 | 0.001429s | 0.001414s | 0.001387s | byte equality observed |
| conditional_test.test | 10 | 0.001426s | 0.001411s | 0.001388s | byte equality observed |
| conjunction_test.test | 10 | 0.001389s | 0.001445s | 0.001421s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001416s | 0.001374s | 0.001422s | byte equality observed |
| copy_cv_test.test | 10 | 0.001412s | 0.001425s | 0.001436s | byte equality observed |
| copy_reference_test.test | 10 | 0.001431s | 0.001435s | 0.001413s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001417s | 0.001420s | 0.001414s | byte equality observed |
| decay_test.test | 10 | 0.001427s | 0.001422s | 0.001427s | byte equality observed |
| detected_or_test.test | 10 | 0.001420s | 0.001402s | 0.001404s | byte equality observed |
| detected_test.test | 10 | 0.001437s | 0.001397s | 0.001419s | byte equality observed |
| disjunction_test.test | 10 | 0.001404s | 0.001415s | 0.001435s | byte equality observed |
| enable_if_test.test | 10 | 0.001398s | 0.001417s | 0.001399s | byte equality observed |
| extent_test.test | 10 | 0.001411s | 0.001418s | 0.001460s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001419s | 0.001415s | 0.001420s | byte equality observed |
| function_traits_test.test | 10 | 0.001401s | 0.001448s | 0.001409s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001413s | 0.001417s | 0.001426s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001410s | 0.001431s | 0.001420s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001427s | 0.001421s | 0.001401s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001409s | 0.001424s | 0.001442s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001424s | 0.001399s | 0.001424s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001425s | 0.001404s | 0.001437s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001402s | 0.001416s | 0.001431s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001430s | 0.001417s | 0.001412s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001403s | 0.001426s | 0.001428s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001421s | 0.001412s | 0.001415s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001402s | 0.001418s | 0.001415s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001424s | 0.001407s | 0.001418s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001419s | 0.001411s | 0.001436s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001429s | 0.001417s | 0.001391s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001433s | 0.001429s | 0.001392s | byte equality observed |
| has_bit_xor_test.test | 8 | 0.001410s | 0.001435s | 0.001399s | byte equality observed |
| has_complement_test.test | 9 | 0.001415s | 0.001378s | 0.001430s | byte equality observed |
| has_dereference_test.test | 10 | 0.001429s | 0.001386s | 0.001407s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001404s | 0.001393s | 0.001412s | byte equality observed |
| has_divides_test.test | 10 | 0.001407s | 0.001404s | 0.001410s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001405s | 0.001418s | 0.001353s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001408s | 0.001447s | 0.001420s | byte equality observed |
| has_greater_test.test | 10 | 0.001390s | 0.001405s | 0.001400s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001437s | 0.001427s | 0.001405s | byte equality observed |
| has_left_shift_test.test | 9 | 0.001423s | 0.001437s | 0.001415s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001422s | 0.001418s | 0.001404s | byte equality observed |
| has_less_test.test | 10 | 0.001410s | 0.001449s | 0.001375s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001399s | 0.001432s | 0.001386s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001417s | 0.001425s | 0.001391s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001389s | 0.001421s | 0.001438s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001409s | 0.001441s | 0.001435s | byte equality observed |
| has_minus_test.test | 10 | 0.001436s | 0.001398s | 0.001407s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001395s | 0.001426s | 0.001405s | byte equality observed |
| has_modulus_test.test | 10 | 0.001422s | 0.001420s | 0.001414s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001439s | 0.001401s | 0.001416s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001421s | 0.001429s | 0.001405s | byte equality observed |
| has_negate_test.test | 10 | 0.001403s | 0.001425s | 0.001401s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001430s | 0.001415s | 0.001401s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001406s | 0.001432s | 0.001409s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001419s | 0.001426s | 0.001436s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001432s | 0.001410s | 0.001443s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001402s | 0.001418s | 0.001383s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001426s | 0.001431s | 0.001406s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001408s | 0.001418s | 0.001407s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001434s | 0.001401s | 0.001395s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001404s | 0.001419s | 0.001408s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001433s | 0.001398s | 0.001409s | byte equality observed |
| has_plus_test.test | 10 | 0.001416s | 0.001437s | 0.001424s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001441s | 0.001383s | 0.001415s | byte equality observed |
| has_post_increment_test.test | 9 | 0.001386s | 0.001410s | 0.001419s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001423s | 0.001413s | 0.001416s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001422s | 0.001442s | 0.001396s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001411s | 0.001389s | 0.001419s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001395s | 0.001370s | 0.001403s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001414s | 0.001428s | 0.001395s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001409s | 0.001407s | 0.001399s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001405s | 0.001422s | 0.001438s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001408s | 0.001417s | 0.001418s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001418s | 0.001412s | 0.001419s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001409s | 0.001411s | 0.001419s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001425s | 0.001415s | 0.001396s | byte equality observed |
| has_right_shift_test.test | 9 | 0.001428s | 0.001401s | 0.001414s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001498s | 0.001502s | 0.001503s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001470s | 0.001481s | 0.001514s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001488s | 0.001517s | 0.001510s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001408s | 0.001407s | 0.001398s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001441s | 0.001424s | 0.001423s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001414s | 0.001429s | 0.001413s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001383s | 0.001419s | 0.001409s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001432s | 0.001432s | 0.001397s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001418s | 0.001421s | 0.001409s | byte equality observed |
| integral_constant_test.test | 10 | 0.000642s | 0.000662s | 0.001415s | byte equality observed |
| is_abstract_test.test | 10 | 0.001416s | 0.001426s | 0.001415s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001425s | 0.001447s | 0.001402s | byte equality observed |
| is_array_test.test | 10 | 0.001408s | 0.001436s | 0.001402s | byte equality observed |
| is_assignable_test.test | 10 | 0.001413s | 0.001436s | 0.001404s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001394s | 0.001425s | 0.001386s | byte equality observed |
| is_base_of_test.test | 10 | 0.001408s | 0.001394s | 0.001412s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001406s | 0.001430s | 0.001404s | byte equality observed |
| is_class_test.test | 10 | 0.001408s | 0.001436s | 0.001401s | byte equality observed |
| is_complete_test.test | 10 | 0.001403s | 0.001409s | 0.001388s | byte equality observed |
| is_complex_test.test | 10 | 0.001421s | 0.001425s | 0.001397s | byte equality observed |
| is_compound_test.test | 10 | 0.001416s | 0.001407s | 0.001415s | byte equality observed |
| is_const_test.test | 10 | 0.001430s | 0.001415s | 0.001414s | byte equality observed |
| is_constructible_test.test | 10 | 0.001427s | 0.001425s | 0.001463s | byte equality observed |
| is_convertible_test.test | 10 | 0.001404s | 0.001402s | 0.001372s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001393s | 0.001416s | 0.001390s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001403s | 0.001417s | 0.001396s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001407s | 0.001401s | 0.001391s | byte equality observed |
| is_destructible_test.test | 10 | 0.001395s | 0.001404s | 0.001396s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001421s | 0.001419s | 0.001417s | byte equality observed |
| is_detected_test.test | 10 | 0.001400s | 0.001410s | 0.001407s | byte equality observed |
| is_empty_test.test | 10 | 0.001428s | 0.001424s | 0.001397s | byte equality observed |
| is_enum_test.test | 10 | 0.001397s | 0.001402s | 0.001405s | byte equality observed |
| is_final_test.test | 10 | 0.001414s | 0.001432s | 0.001386s | byte equality observed |
| is_float_test.test | 10 | 0.001414s | 0.001441s | 0.001409s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001422s | 0.001429s | 0.001427s | byte equality observed |
| is_function_test.test | 10 | 0.001433s | 0.001390s | 0.001368s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001429s | 0.001409s | 0.001410s | byte equality observed |
| is_integral_test.test | 9 | 0.001418s | 0.001426s | 0.001375s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001425s | 0.001422s | 0.001403s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001416s | 0.001394s | 0.001363s | byte equality observed |
| is_member_func_test.test | 10 | 0.001420s | 0.001412s | 0.001398s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001408s | 0.001451s | 0.001428s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001422s | 0.001413s | 0.001415s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001423s | 0.001414s | 0.001411s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001414s | 0.001408s | 0.001430s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001404s | 0.001417s | 0.001432s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001403s | 0.001398s | 0.001409s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001389s | 0.001432s | 0.001443s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001408s | 0.001422s | 0.001406s | byte equality observed |
| is_object_test.test | 10 | 0.001417s | 0.001412s | 0.001401s | byte equality observed |
| is_pod_test.test | 10 | 0.001407s | 0.001389s | 0.001431s | byte equality observed |
| is_pointer_test.test | 10 | 0.001416s | 0.001423s | 0.001395s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001421s | 0.001400s | 0.001425s | byte equality observed |
| is_reference_test.test | 10 | 0.001409s | 0.001418s | 0.001424s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001403s | 0.001434s | 0.001394s | byte equality observed |
| is_same_test.test | 10 | 0.001393s | 0.001402s | 0.001404s | byte equality observed |
| is_scalar_test.test | 10 | 0.001420s | 0.001408s | 0.001411s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001425s | 0.001410s | 0.001462s | byte equality observed |
| is_signed_test.test | 10 | 0.001416s | 0.001405s | 0.001426s | byte equality observed |
| is_stateless_test.test | 10 | 0.001407s | 0.001410s | 0.001421s | byte equality observed |
| is_swappable_test.test | 10 | 0.001407s | 0.001440s | 0.001405s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001470s | 0.001449s | 0.001491s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001428s | 0.001421s | 0.001399s | byte equality observed |
| is_union_test.test | 10 | 0.001390s | 0.001395s | 0.001436s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001425s | 0.001414s | 0.001426s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001410s | 0.001404s | 0.001422s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001420s | 0.001386s | 0.001445s | byte equality observed |
| is_void_test.test | 9 | 0.001386s | 0.001419s | 0.001440s | byte equality observed |
| is_volatile_test.test | 10 | 0.001395s | 0.001413s | 0.001411s | byte equality observed |
| make_signed_test.test | 10 | 0.001414s | 0.001446s | 0.001436s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001432s | 0.001431s | 0.001397s | byte equality observed |
| make_void_test.test | 10 | 0.001401s | 0.001431s | 0.001398s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000658s | 0.000668s | 0.001441s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000661s | 0.000650s | 0.001393s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000669s | 0.000678s | 0.001409s | byte equality observed |
| negation_test.test | 9 | 0.001457s | 0.001442s | 0.001422s | byte equality observed |
| promote_basic_test.test | 10 | 0.000667s | 0.000662s | 0.001418s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000669s | 0.000660s | 0.001408s | byte equality observed |
| promote_enum_test.test | 10 | 0.000658s | 0.000667s | 0.001416s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000653s | 0.000654s | 0.001430s | byte equality observed |
| rank_test.test | 10 | 0.001436s | 0.001448s | 0.001397s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001443s | 0.001408s | 0.001404s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001443s | 0.001429s | 0.001437s | byte equality observed |
| remove_const_test.test | 10 | 0.001393s | 0.001401s | 0.001407s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001416s | 0.001400s | 0.001412s | byte equality observed |
| remove_cv_test.test | 10 | 0.001404s | 0.001403s | 0.001421s | byte equality observed |
| remove_extent_test.test | 10 | 0.001429s | 0.001390s | 0.001425s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001442s | 0.001412s | 0.001391s | byte equality observed |
| remove_reference_test.test | 10 | 0.001404s | 0.001417s | 0.001457s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001393s | 0.001425s | 0.001381s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001424s | 0.001426s | 0.001428s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001410s | 0.001418s | 0.001417s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001415s | 0.001364s | 0.001396s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001405s | 0.001421s | 0.001448s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001398s | 0.001401s | 0.001378s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001413s | 0.001429s | 0.001425s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001407s | 0.001391s | 0.001427s | byte equality observed |
| type_identity_test.test | 10 | 0.001453s | 0.001416s | 0.001423s | byte equality observed |
| type_traits_test.test | 10 | 0.000653s | 0.000666s | 0.001421s | byte equality observed |
| type_with_alignment_test.test | 9 | 0.001599s | 0.001589s | 0.001629s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
