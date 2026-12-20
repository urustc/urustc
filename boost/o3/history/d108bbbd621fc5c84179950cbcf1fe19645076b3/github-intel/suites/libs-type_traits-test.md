# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.133449 | 0.373153 | 0.482095 | 0.001455 | 0.001641 | 0.001423 |
| type_traits_test.test | RUN | 0.175507 | 0.382255 | 0.473534 | 0.000602 | 0.000628 | 0.001342 |
| type_identity_test.test | RUN | 0.387004 | 1.318543 | 2.649488 | 0.001511 | 0.001586 | 0.001501 |
| tricky_rvalue_test.test | RUN | 0.116729 | 0.299911 | 0.377461 | 0.001341 | 0.001515 | 0.001210 |
| tricky_partial_spec_test.test | RUN | 0.150986 | 0.418095 | 0.615692 | 0.001596 | 0.001609 | 0.001133 |
| tricky_is_enum_test.test | RUN | 0.117353 | 0.281764 | 0.357481 | 0.001432 | 0.001651 | 0.001340 |
| tricky_incomplete_type_test.test | RUN | 0.192068 | 0.433853 | 0.590664 | 0.001456 | 0.001451 | 0.001345 |
| tricky_function_type_test.test | RUN | 0.154748 | 0.453380 | 0.694420 | 0.001520 | 0.001459 | 0.001197 |
| tricky_add_pointer_test.test | RUN | 0.243710 | 0.788033 | 1.509680 | 0.001420 | 0.001595 | 0.001440 |
| tricky_abstract_type_test.test | RUN | 0.118222 | 0.272585 | 0.367556 | 0.001339 | 0.001492 | 0.001396 |
| remove_volatile_test.test | RUN | 0.341780 | 1.157963 | 2.288864 | 0.001562 | 0.001627 | 0.001520 |
| remove_reference_test.test | RUN | 0.365058 | 1.219295 | 2.457379 | 0.001543 | 0.001672 | 0.001354 |
| remove_pointer_test.test | RUN | 0.375232 | 1.263436 | 2.595369 | 0.001490 | 0.001372 | 0.001342 |
| remove_extent_test.test | RUN | 0.368885 | 1.239375 | 2.498757 | 0.001436 | 0.001527 | 0.001415 |
| remove_cv_test.test | RUN | 0.355283 | 1.227621 | 2.470807 | 0.001449 | 0.001723 | 0.001361 |
| remove_cv_ref_test.test | RUN | 0.798310 | 2.939756 | 5.951750 | 0.001352 | 0.001440 | 0.001314 |
| remove_const_test.test | RUN | 0.342511 | 1.165957 | 2.367167 | 0.001424 | 0.001578 | 0.001353 |
| remove_bounds_test.test | RUN | 0.355971 | 1.222725 | 2.530614 | 0.001612 | 0.001571 | 0.001385 |
| remove_all_extents_test.test | RUN | 0.360576 | 1.216833 | 2.400977 | 0.001723 | 0.001372 | 0.001307 |
| rank_test.test | RUN | 0.119200 | 0.294634 | 0.386294 | 0.001392 | 0.001516 | 0.001408 |
| promote_mpl_test.test | RUN | 0.102546 | 0.271921 | 0.280365 | 0.000574 | 0.000655 | 0.001342 |
| promote_enum_test.test | RUN | 0.022957 | 0.063433 | 0.064522 | 0.000556 | 0.000635 | 0.001186 |
| promote_enum_msvc_bug_test.test | RUN | 0.020783 | 0.053736 | 0.048778 | 0.000617 | 0.000571 | 0.001258 |
| promote_basic_test.test | RUN | 0.024386 | 0.072734 | 0.063712 | 0.000603 | 0.000526 | 0.001218 |
| negation_test.test | RUN | 0.112585 | 0.275539 | 0.331746 | 0.001596 | 0.001442 | 0.001309 |
| mpl_interop_test3.test | RUN | 0.091177 | 0.266212 | 0.267486 | 0.000620 | 0.000591 | 0.001239 |
| mpl_interop_test2.test | RUN | 0.032618 | 0.072910 | 0.065115 | 0.000558 | 0.000645 | 0.001242 |
| mpl_interop_test1.test | RUN | 0.017574 | 0.051817 | 0.045375 | 0.000519 | 0.000590 | 0.001217 |
| make_void_test.test | RUN | 0.119548 | 0.293609 | 0.383542 | 0.001540 | 0.001598 | 0.001339 |
| make_unsigned_test.test | RUN | 0.139103 | 0.395121 | 0.541200 | 0.001247 | 0.001480 | 0.001251 |
| make_signed_test.test | RUN | 0.140234 | 0.393782 | 0.541863 | 0.001264 | 0.001495 | 0.001246 |
| is_volatile_test.test | RUN | 0.124229 | 0.335641 | 0.416383 | 0.001397 | 0.001357 | 0.001305 |
| is_void_test.test | RUN | 0.124947 | 0.311646 | 0.405294 | 0.001502 | 0.001600 | 0.001238 |
| is_virtual_base_of_test.test | RUN | 0.143754 | 0.398004 | 0.553947 | 0.001409 | 0.001542 | 0.001294 |
| is_unsigned_test.test | RUN | 0.124585 | 0.321148 | 0.402243 | 0.001201 | 0.001493 | 0.001345 |
| is_unscoped_enum_test.test | RUN | 0.118509 | 0.293649 | 0.349816 | 0.001206 | 0.001488 | 0.001352 |
| is_union_test.test | RUN | 0.135906 | 0.368449 | 0.506704 | 0.001364 | 0.001504 | 0.001308 |
| is_unbounded_array_test.test | RUN | 0.123018 | 0.313410 | 0.394057 | 0.001340 | 0.001411 | 0.001503 |
| is_trivially_copyable_test.test | RUN | 0.196902 | 0.646115 | 1.003413 | 0.001356 | 0.001626 | 0.001337 |
| is_swappable_test.test | RUN | 0.157961 | 0.501425 | 0.740657 | 0.001339 | 0.001598 | 0.001281 |
| is_stateless_test.test | RUN | 0.181811 | 0.564061 | 0.856736 | 0.001344 | 0.001412 | 0.001289 |
| is_signed_test.test | RUN | 0.127890 | 0.330608 | 0.414249 | 0.001441 | 0.001454 | 0.001159 |
| is_scoped_enum_test.test | RUN | 0.122337 | 0.289661 | 0.346891 | 0.001594 | 0.001554 | 0.001255 |
| is_scalar_test.test | RUN | 0.163931 | 0.514231 | 0.749122 | 0.001514 | 0.001711 | 0.001389 |
| is_same_test.test | RUN | 0.122904 | 0.312226 | 0.391242 | 0.001467 | 0.001477 | 0.001457 |
| is_rvalue_reference_test.test | RUN | 0.128169 | 0.346646 | 0.467472 | 0.001409 | 0.001582 | 0.001287 |
| is_reference_test.test | RUN | 0.128371 | 0.343930 | 0.468974 | 0.001464 | 0.001518 | 0.001176 |
| is_polymorphic_test.test | RUN | 0.131182 | 0.368150 | 0.483930 | 0.001412 | 0.001438 | 0.001388 |
| is_pointer_test.test | RUN | 0.130970 | 0.355721 | 0.499324 | 0.001614 | 0.001395 | 0.001337 |
| is_pod_test.test | RUN | 0.171518 | 0.576933 | 0.901635 | 0.001552 | 0.001552 | 0.001419 |
| is_object_test.test | RUN | 0.119329 | 0.303883 | 0.378994 | 0.001508 | 0.001603 | 0.001371 |
| is_nothrow_swappable_test.test | RUN | 0.177603 | 0.539698 | 0.832305 | 0.001645 | 0.001590 | 0.001367 |
| is_nothrow_move_constructible_test.test | RUN | 0.174787 | 0.552511 | 0.895384 | 0.001489 | 0.001499 | 0.001224 |
| is_nothrow_move_assignable_test.test | RUN | 0.174585 | 0.557058 | 0.895209 | 0.001516 | 0.001583 | 0.001314 |
| is_noncopyable_test.test | RUN | 0.125497 | 0.301177 | 0.386866 | 0.001338 | 0.001509 | 0.001392 |
| is_member_pointer_test.test | RUN | 0.126104 | 0.302126 | 0.396404 | 0.001495 | 0.001564 | 0.001408 |
| is_member_obj_test.test | RUN | 0.124270 | 0.311919 | 0.407101 | 0.001368 | 0.001406 | 0.001350 |
| is_member_func_test.test | RUN | 0.126221 | 0.335258 | 0.422922 | 0.001442 | 0.001683 | 0.001310 |
| is_lvalue_reference_test.test | RUN | 0.127961 | 0.345434 | 0.464455 | 0.001363 | 0.001387 | 0.001154 |
| is_list_constructible_test.test | RUN | 0.150329 | 0.410842 | 0.518039 | 0.001573 | 0.001540 | 0.001379 |
| is_integral_test.test | RUN | 0.153151 | 0.473906 | 0.718085 | 0.001469 | 0.001426 | 0.001220 |
| is_fundamental_test.test | RUN | 0.158035 | 0.485599 | 0.728199 | 0.001368 | 0.001495 | 0.001335 |
| is_function_test.test | RUN | 0.128266 | 0.329744 | 0.424632 | 0.001357 | 0.001568 | 0.001288 |
| is_floating_point_test.test | RUN | 0.131740 | 0.349775 | 0.467607 | 0.001444 | 0.001456 | 0.001180 |
| is_float_test.test | RUN | 0.132222 | 0.352006 | 0.475395 | 0.001474 | 0.001429 | 0.001482 |
| is_final_test.test | RUN | 0.133112 | 0.358598 | 0.489183 | 0.001133 | 0.001470 | 0.001390 |
| is_enum_test.test | RUN | 0.121686 | 0.293411 | 0.366575 | 0.001314 | 0.001326 | 0.001291 |
| is_empty_test.test | RUN | 0.126375 | 0.323670 | 0.436854 | 0.001510 | 0.001409 | 0.001234 |
| is_detected_test.test | RUN | 0.118055 | 0.286684 | 0.335666 | 0.001601 | 0.001511 | 0.001367 |
| is_detected_exact_test.test | RUN | 0.117471 | 0.282000 | 0.344727 | 0.001486 | 0.001461 | 0.001303 |
| is_destructible_test.test | RUN | 0.167622 | 0.546199 | 0.843210 | 0.001387 | 0.001564 | 0.001440 |
| is_default_constr_test.test | RUN | 0.175107 | 0.552066 | 0.854931 | 0.001582 | 0.001531 | 0.001489 |
| is_copy_constructible_test.test | RUN | 0.180502 | 0.590535 | 0.887893 | 0.001144 | 0.001672 | 0.001462 |
| is_copy_assignable_test.test | RUN | 0.180327 | 0.581256 | 0.903380 | 0.001383 | 0.001560 | 0.001399 |
| is_convertible_test.test | RUN | 0.169323 | 0.513579 | 0.735824 | 0.001386 | 0.001668 | 0.001276 |
| is_constructible_test.test | RUN | 0.141245 | 0.383192 | 0.522597 | 0.001519 | 0.001478 | 0.001401 |
| is_const_test.test | RUN | 0.121252 | 0.334617 | 0.419909 | 0.001502 | 0.001586 | 0.001323 |
| is_compound_test.test | RUN | 0.114264 | 0.297349 | 0.341633 | 0.001500 | 0.001302 | 0.001217 |
| is_complex_test.test | RUN | 0.155368 | 0.373870 | 0.493941 | 0.001434 | 0.001670 | 0.001528 |
| is_complete_test.test | RUN | 0.137900 | 0.392060 | 0.568191 | 0.001317 | 0.001278 | 0.001249 |
| is_class_test.test | RUN | 0.125019 | 0.351112 | 0.485962 | 0.001436 | 0.001574 | 0.001174 |
| is_bounded_array_test.test | RUN | 0.118230 | 0.315691 | 0.404688 | 0.001521 | 0.001396 | 0.001287 |
| is_base_of_test.test | RUN | 0.124713 | 0.337556 | 0.450166 | 0.001421 | 0.001615 | 0.001596 |
| is_base_and_derived_test.test | RUN | 0.123176 | 0.320770 | 0.437855 | 0.001518 | 0.001079 | 0.001052 |
| is_assignable_test.test | RUN | 0.158205 | 0.465423 | 0.699812 | 0.001261 | 0.001387 | 0.001350 |
| is_array_test.test | RUN | 0.125614 | 0.320182 | 0.448923 | 0.001077 | 0.001470 | 0.001325 |
| is_arithmetic_test.test | RUN | 0.157486 | 0.481783 | 0.739942 | 0.001324 | 0.001667 | 0.001417 |
| is_abstract_test.test | RUN | 0.292705 | 1.256336 | 2.591988 | 0.001508 | 0.001612 | 0.001404 |
| integral_constant_test.test | RUN | 0.017497 | 0.050147 | 0.046672 | 0.000583 | 0.000616 | 0.001355 |
| has_virtual_destructor_test.test | RUN | 0.132855 | 0.378807 | 0.538686 | 0.001500 | 0.001643 | 0.001275 |
| has_unary_plus_test.test | RUN | 0.259729 | 1.326906 | 1.896407 | 0.001646 | 0.001601 | 0.001749 |
| has_unary_minus_test.test | RUN | 0.254982 | 1.287644 | 1.863487 | 0.001359 | 0.001474 | 0.001427 |
| has_trivial_move_constructor_test.test | RUN | 0.176790 | 0.568617 | 0.909083 | 0.001507 | 0.001486 | 0.001483 |
| has_trivial_move_assign_test.test | RUN | 0.175890 | 0.556373 | 0.888997 | 0.001460 | 0.001530 | 0.001418 |
| has_trivial_destructor_test.test | RUN | 0.174041 | 0.567578 | 0.872375 | 0.001366 | 0.001427 | 0.001386 |
| has_trivial_copy_test.test | RUN | 0.180393 | 0.592322 | 0.936934 | 0.001578 | 0.001720 | 0.001547 |
| has_trivial_constr_test.test | RUN | 0.179622 | 0.607474 | 0.929094 | 0.001357 | 0.001633 | 0.001342 |
| has_trivial_assign_test.test | RUN | 0.174721 | 0.592649 | 0.936602 | 0.001472 | 0.001698 | 0.001499 |
| has_right_shift_test.test | RUN | 0.268571 | 1.071604 | 2.028875 | 0.001444 | 0.001539 | 0.001368 |
| has_right_shift_assign_test.test | RUN | 0.261946 | 1.028299 | 1.891747 | 0.001244 | 0.001474 | 0.001378 |
| has_prefix_classes3_test.test | RUN | 0.186595 | 0.619878 | 0.971571 | 0.001316 | 0.001576 | 0.001281 |
| has_prefix_classes2_test.test | RUN | 0.184434 | 0.612016 | 0.946577 | 0.001379 | 0.001509 | 0.001252 |
| has_prefix_classes1_test.test | RUN | 0.188535 | 0.615905 | 0.917227 | 0.001560 | 0.001512 | 0.001395 |
| has_prefix_classes0_test.test | RUN | 0.190158 | 0.616632 | 0.975938 | 0.001347 | 0.001518 | 0.001380 |
| has_pre_increment_test.test | RUN | 0.268591 | 1.293129 | 1.884782 | 0.001416 | 0.001436 | 0.001432 |
| has_pre_decrement_test.test | RUN | 0.265529 | 1.301964 | 1.874267 | 0.001398 | 0.001445 | 0.001312 |
| has_postfix_classes3_test.test | RUN | 0.188080 | 0.604486 | 0.995246 | 0.001518 | 0.001401 | 0.001399 |
| has_postfix_classes2_test.test | RUN | 0.187912 | 0.591029 | 0.923073 | 0.001387 | 0.001470 | 0.001369 |
| has_postfix_classes1_test.test | RUN | 0.188464 | 0.615863 | 0.952419 | 0.001404 | 0.001579 | 0.001327 |
| has_postfix_classes0_test.test | RUN | 0.187899 | 0.618455 | 0.930566 | 0.001373 | 0.001561 | 0.001369 |
| has_post_increment_test.test | RUN | 0.259150 | 1.300937 | 1.963507 | 0.001529 | 0.001612 | 0.001326 |
| has_post_decrement_test.test | RUN | 0.267051 | 1.308777 | 1.954029 | 0.001411 | 0.001553 | 0.001401 |
| has_plus_test.test | RUN | 0.262555 | 1.015483 | 1.962583 | 0.001442 | 0.001578 | 0.001286 |
| has_plus_assign_test.test | RUN | 0.274039 | 1.027560 | 1.965406 | 0.001356 | 0.001503 | 0.001291 |
| has_operator_new_test.test | RUN | 0.172467 | 0.536227 | 0.796571 | 0.001570 | 0.001480 | 0.001427 |
| has_nothrow_destructor_test.test | RUN | 0.177134 | 0.593790 | 0.906184 | 0.001133 | 0.001495 | 0.001472 |
| has_nothrow_copy_test.test | RUN | 0.171603 | 0.562410 | 0.896216 | 0.001465 | 0.001434 | 0.001378 |
| has_nothrow_constr_test.test | RUN | 0.165971 | 0.558853 | 0.905825 | 0.001189 | 0.001355 | 0.001359 |
| has_nothrow_assign_test.test | RUN | 0.169539 | 0.562027 | 0.900000 | 0.001596 | 0.001594 | 0.001091 |
| has_not_equal_to_test.test | RUN | 0.265434 | 1.293039 | 1.954042 | 0.001376 | 0.001444 | 0.001448 |
| has_negate_test.test | RUN | 0.260506 | 0.995175 | 1.799561 | 0.001396 | 0.001656 | 0.001433 |
| has_multiplies_test.test | RUN | 0.267909 | 1.032855 | 1.980587 | 0.001354 | 0.001482 | 0.001404 |
| has_multiplies_assign_test.test | RUN | 0.268980 | 0.994892 | 1.980899 | 0.001421 | 0.001560 | 0.001307 |
| has_modulus_test.test | RUN | 0.262292 | 1.027621 | 1.919199 | 0.001489 | 0.001512 | 0.001371 |
| has_modulus_assign_test.test | RUN | 0.261632 | 1.027304 | 1.896095 | 0.001472 | 0.001651 | 0.001384 |
| has_minus_test.test | RUN | 0.264916 | 1.023724 | 2.007250 | 0.001280 | 0.001497 | 0.001419 |
| has_minus_assign_test.test | RUN | 0.275934 | 1.021774 | 2.008150 | 0.001411 | 0.001566 | 0.001093 |
| has_logical_or_test.test | RUN | 0.269980 | 1.016768 | 1.929147 | 0.001447 | 0.001550 | 0.001420 |
| has_logical_not_test.test | RUN | 0.260699 | 0.963187 | 1.895911 | 0.001436 | 0.001423 | 0.001378 |
| has_logical_and_test.test | RUN | 0.267706 | 1.027584 | 1.878495 | 0.001274 | 0.001513 | 0.001424 |
| has_less_test.test | RUN | 0.267088 | 1.273163 | 1.908190 | 0.001450 | 0.001470 | 0.001399 |
| has_less_equal_test.test | RUN | 0.269932 | 1.257453 | 1.871047 | 0.001345 | 0.001341 | 0.001360 |
| has_left_shift_test.test | RUN | 0.291554 | 1.305268 | 2.415223 | 0.001446 | 0.001604 | 0.001198 |
| has_left_shift_assign_test.test | RUN | 0.263619 | 1.009999 | 1.913235 | 0.001458 | 0.001490 | 0.001285 |
| has_greater_test.test | RUN | 0.262813 | 1.230063 | 1.863325 | 0.001503 | 0.001546 | 0.001320 |
| has_greater_equal_test.test | RUN | 0.270807 | 1.302757 | 1.887162 | 0.001616 | 0.001388 | 0.001494 |
| has_equal_to_test.test | RUN | 0.270600 | 1.293191 | 1.961071 | 0.001509 | 0.001565 | 0.001367 |
| has_divides_test.test | RUN | 0.268108 | 1.000339 | 1.870928 | 0.001456 | 0.001538 | 0.001343 |
| has_divides_assign_test.test | RUN | 0.265259 | 0.999688 | 1.941218 | 0.001537 | 0.001564 | 0.001331 |
| has_dereference_test.test | RUN | 0.257762 | 0.997406 | 1.811002 | 0.001522 | 0.001660 | 0.001430 |
| has_complement_test.test | RUN | 0.256179 | 1.295619 | 1.884900 | 0.001421 | 0.001498 | 0.001200 |
| has_bit_xor_test.test | RUN | 0.255906 | 1.015674 | 1.939765 | 0.001412 | 0.001515 | 0.001372 |
| has_bit_xor_assign_test.test | RUN | 0.265145 | 1.002235 | 1.960330 | 0.001458 | 0.001596 | 0.001324 |
| has_bit_or_test.test | RUN | 0.267241 | 1.027822 | 1.908316 | 0.001523 | 0.001562 | 0.001366 |
| has_bit_or_assign_test.test | RUN | 0.264204 | 1.024004 | 1.821822 | 0.000983 | 0.001472 | 0.001423 |
| has_bit_and_test.test | RUN | 0.268173 | 1.022692 | 1.975956 | 0.001559 | 0.001398 | 0.001262 |
| has_bit_and_assign_test.test | RUN | 0.246082 | 1.022095 | 1.965891 | 0.001592 | 0.001444 | 0.001180 |
| has_binary_classes9_test.test | RUN | 0.289135 | 1.200236 | 2.078875 | 0.001533 | 0.001545 | 0.001437 |
| has_binary_classes8_test.test | RUN | 0.288360 | 1.225130 | 2.057751 | 0.001319 | 0.001643 | 0.001498 |
| has_binary_classes7_test.test | RUN | 0.285398 | 1.200400 | 2.155153 | 0.001507 | 0.001506 | 0.001415 |
| has_binary_classes6_test.test | RUN | 0.280016 | 1.182056 | 2.146932 | 0.001548 | 0.001516 | 0.001356 |
| has_binary_classes5_test.test | RUN | 0.285600 | 1.182304 | 2.085620 | 0.001489 | 0.001483 | 0.001443 |
| has_binary_classes4_test.test | RUN | 0.289619 | 1.217243 | 2.089870 | 0.001636 | 0.001623 | 0.001428 |
| has_binary_classes3_test.test | RUN | 0.290604 | 1.232581 | 2.211095 | 0.001482 | 0.001822 | 0.001283 |
| has_binary_classes2_test.test | RUN | 0.297556 | 1.226405 | 2.195332 | 0.001369 | 0.001353 | 0.001347 |
| has_binary_classes1_test.test | RUN | 0.288579 | 1.195075 | 2.128465 | 0.001434 | 0.001337 | 0.001450 |
| has_binary_classes0_test.test | RUN | 0.283405 | 1.208236 | 2.110752 | 0.001590 | 0.001458 | 0.001426 |
| function_traits_test.test | RUN | 0.129688 | 0.317530 | 0.450761 | 0.001442 | 0.001582 | 0.001347 |
| floating_point_promotion_test.test | RUN | 0.120872 | 0.315308 | 0.419766 | 0.001499 | 0.001452 | 0.001262 |
| extent_test.test | RUN | 0.127519 | 0.315439 | 0.451731 | 0.001472 | 0.001566 | 0.001460 |
| enable_if_test.test | RUN | 0.116590 | 0.272553 | 0.351877 | 0.001460 | 0.001477 | 0.001354 |
| disjunction_test.test | RUN | 0.118711 | 0.283803 | 0.348360 | 0.001546 | 0.001459 | 0.001390 |
| detected_test.test | RUN | 0.114042 | 0.269945 | 0.335011 | 0.001644 | 0.001420 | 0.001462 |
| detected_or_test.test | RUN | 0.120771 | 0.287462 | 0.362092 | 0.001511 | 0.001419 | 0.001406 |
| decay_test.test | RUN | 0.339079 | 1.093756 | 2.130677 | 0.001398 | 0.001485 | 0.001387 |
| cxx14_aliases_test.test | RUN | 0.189017 | 0.411054 | 0.568518 | 0.001531 | 0.001300 | 0.001330 |
| copy_reference_test.test | RUN | 0.117163 | 0.281615 | 0.372206 | 0.001403 | 0.001505 | 0.001351 |
| copy_cv_test.test | RUN | 0.122346 | 0.295263 | 0.389511 | 0.001471 | 0.001522 | 0.001400 |
| copy_cv_ref_test.test | RUN | 0.182313 | 0.485332 | 0.857543 | 0.001347 | 0.001560 | 0.001403 |
| conjunction_test.test | RUN | 0.115603 | 0.278040 | 0.382754 | 0.001459 | 0.001506 | 0.001238 |
| conditional_test.test | RUN | 0.118331 | 0.281771 | 0.369956 | 0.001487 | 0.001378 | 0.001295 |
| common_type_test.test | RUN | 0.169282 | 0.428086 | 0.699062 | 0.001574 | 0.001570 | 0.001359 |
| common_type_sfinae_test.test | RUN | 0.118040 | 0.264940 | 0.321777 | 0.001549 | 0.001392 | 0.001490 |
| common_type_sfinae2_test.test | RUN | 0.121474 | 0.280487 | 0.356574 | 0.001370 | 0.001372 | 0.001409 |
| common_type_6_test.test | RUN | 0.123168 | 0.287031 | 0.372073 | 0.001334 | 0.001610 | 0.001393 |
| common_type_5_test.test | RUN | 0.126659 | 0.291629 | 0.374859 | 0.001554 | 0.001550 | 0.001301 |
| common_type_4_test.test | RUN | 0.130574 | 0.323435 | 0.442669 | 0.001515 | 0.001460 | 0.001313 |
| common_type_3_test.test | RUN | 0.114042 | 0.282040 | 0.320482 | 0.001360 | 0.001462 | 0.001473 |
| common_type_2_test.test | RUN | 0.156749 | 0.425342 | 0.705702 | 0.001492 | 0.001392 | 0.001419 |
| alignment_of_test.test | RUN | 0.130624 | 0.336789 | 0.465530 | 0.001479 | 0.001508 | 0.001430 |
| alignment_of_a2_test.test | RUN | 0.129938 | 0.331540 | 0.446089 | 0.001509 | 0.001485 | 0.001262 |
| aligned_storage_test.test | RUN | 0.132379 | 0.328229 | 0.415512 | 0.001439 | 0.001388 | 0.001313 |
| aligned_storage_empy_test.test | RUN | 0.148085 | 0.370962 | 0.552995 | 0.001391 | 0.001569 | 0.001246 |
| aligned_storage_a2_test.test | RUN | 0.131012 | 0.330240 | 0.406632 | 0.001674 | 0.001506 | 0.001454 |
| add_volatile_test.test | RUN | 0.297718 | 0.969524 | 1.986266 | 0.001586 | 0.001366 | 0.001409 |
| add_rvalue_reference_test.test | RUN | 0.341159 | 1.099607 | 2.226217 | 0.001458 | 0.001564 | 0.001333 |
| add_reference_test.test | RUN | 0.332234 | 1.091533 | 2.309005 | 0.001344 | 0.001505 | 0.001483 |
| add_pointer_test.test | RUN | 0.202955 | 0.628411 | 1.169800 | 0.001455 | 0.001332 | 0.001408 |
| add_lvalue_reference_test.test | RUN | 0.345009 | 1.102076 | 2.356720 | 0.001510 | 0.001497 | 0.001324 |
| add_cv_test.test | RUN | 0.329094 | 1.031010 | 2.199955 | 0.001297 | 0.001477 | 0.001425 |
| add_const_test.test | RUN | 0.330012 | 1.027697 | 2.126518 | 0.001408 | 0.001436 | 0.001366 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.110491 | 0.268464 | 0.345083 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.118338 | 0.268985 | 0.357559 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.108371 | 0.247456 | 0.339389 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.110685 | 0.258969 | 0.319581 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.110692 | 0.258444 | 0.319033 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.108077 | 0.253379 | 0.319332 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.110606 | 0.258027 | 0.327719 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.108778 | 0.254966 | 0.326145 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.106612 | 0.263222 | 0.326983 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.106728 | 0.258761 | 0.331254 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.106684 | 0.255732 | 0.321920 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.110335 | 0.250871 | 0.320984 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.111125 | 0.256653 | 0.322959 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.110944 | 0.248621 | 0.320383 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.110866 | 0.249521 | 0.316729 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.110628 | 0.253524 | 0.318349 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.110271 | 0.254393 | 0.325932 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.107238 | 0.261867 | 0.326426 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.113706 | 0.257672 | 0.323947 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.106059 | 0.255248 | 0.321928 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.105054 | 0.256783 | 0.319547 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.109338 | 0.258518 | 0.323209 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.180005 | 0.548391 | 0.915502 | 0.001504 | 0.001506 | 0.001275 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.171654 | 0.548270 | 0.906696 | 0.001410 | 0.001499 | 0.001238 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.173106 | 0.550484 | 0.885638 | 0.001029 | 0.001127 | 0.001023 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.174420 | 0.551092 | 0.876637 | 0.001487 | 0.001103 | 0.001473 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.107385 | 0.391312 | 0.495538 | 0.001092 | 0.001020 | 0.001013 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.982×, 1.017× | 0.997× |
| clang | 1.033× | 1.013×, 1.052× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000960s | 0.000939s | 0.000996s | byte equality observed |
| add_cv_test.test | 10 | 0.000981s | 0.000931s | 0.001046s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000996s | 0.000937s | 0.001033s | byte equality observed |
| add_pointer_test.test | 10 | 0.000960s | 0.000978s | 0.001027s | byte equality observed |
| add_reference_test.test | 9 | 0.000976s | 0.000947s | 0.001032s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001002s | 0.000965s | 0.001013s | byte equality observed |
| add_volatile_test.test | 9 | 0.001007s | 0.000942s | 0.001061s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001057s | 0.000999s | 0.001091s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000966s | 0.000930s | 0.001034s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001012s | 0.001030s | 0.001101s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000955s | 0.000952s | 0.001060s | byte equality observed |
| alignment_of_test.test | 10 | 0.000990s | 0.001011s | 0.001081s | byte equality observed |
| common_type_2_test.test | 10 | 0.000934s | 0.000936s | 0.001066s | byte equality observed |
| common_type_3_test.test | 10 | 0.000989s | 0.000958s | 0.001101s | byte equality observed |
| common_type_4_test.test | 10 | 0.000987s | 0.000989s | 0.001075s | byte equality observed |
| common_type_5_test.test | 10 | 0.000990s | 0.000923s | 0.001092s | byte equality observed |
| common_type_6_test.test | 10 | 0.000996s | 0.000981s | 0.001120s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001002s | 0.000988s | 0.001129s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000972s | 0.000968s | 0.001083s | byte equality observed |
| common_type_test.test | 10 | 0.000963s | 0.001020s | 0.001102s | byte equality observed |
| conditional_test.test | 10 | 0.000979s | 0.000966s | 0.001082s | byte equality observed |
| conjunction_test.test | 10 | 0.000995s | 0.000944s | 0.001120s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000947s | 0.000989s | 0.001108s | byte equality observed |
| copy_cv_test.test | 10 | 0.000961s | 0.000950s | 0.001092s | byte equality observed |
| copy_reference_test.test | 10 | 0.000981s | 0.000939s | 0.001135s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001048s | 0.000970s | 0.001115s | byte equality observed |
| decay_test.test | 10 | 0.001062s | 0.000968s | 0.001099s | byte equality observed |
| detected_or_test.test | 10 | 0.001028s | 0.000962s | 0.001104s | byte equality observed |
| detected_test.test | 10 | 0.001030s | 0.000932s | 0.001066s | byte equality observed |
| disjunction_test.test | 10 | 0.001008s | 0.000952s | 0.001109s | byte equality observed |
| enable_if_test.test | 10 | 0.001031s | 0.000974s | 0.001081s | byte equality observed |
| extent_test.test | 10 | 0.001006s | 0.000935s | 0.001091s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001036s | 0.000914s | 0.001112s | byte equality observed |
| function_traits_test.test | 10 | 0.001028s | 0.000957s | 0.001073s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001042s | 0.000975s | 0.001115s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001017s | 0.000974s | 0.001105s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001015s | 0.000978s | 0.001074s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001023s | 0.000990s | 0.001064s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000979s | 0.000989s | 0.001100s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001010s | 0.001062s | 0.001096s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001028s | 0.001022s | 0.001077s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001021s | 0.001034s | 0.001083s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001044s | 0.001070s | 0.001060s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001027s | 0.001011s | 0.001042s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001035s | 0.001021s | 0.001048s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001017s | 0.000999s | 0.001092s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001017s | 0.001017s | 0.001091s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001025s | 0.000999s | 0.001081s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001024s | 0.001019s | 0.001127s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001025s | 0.000968s | 0.001069s | byte equality observed |
| has_complement_test.test | 10 | 0.001012s | 0.001011s | 0.001119s | byte equality observed |
| has_dereference_test.test | 10 | 0.001031s | 0.000994s | 0.001119s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001017s | 0.001014s | 0.001100s | byte equality observed |
| has_divides_test.test | 10 | 0.001049s | 0.001031s | 0.001094s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001031s | 0.001035s | 0.001104s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001057s | 0.001043s | 0.001089s | byte equality observed |
| has_greater_test.test | 10 | 0.001041s | 0.001027s | 0.001090s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001104s | 0.001047s | 0.001100s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001095s | 0.001069s | 0.001115s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001075s | 0.001046s | 0.001100s | byte equality observed |
| has_less_test.test | 10 | 0.001077s | 0.001015s | 0.001089s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001082s | 0.001027s | 0.001116s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001117s | 0.001045s | 0.001101s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001105s | 0.001010s | 0.001123s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001113s | 0.001064s | 0.001101s | byte equality observed |
| has_minus_test.test | 10 | 0.001102s | 0.001035s | 0.001118s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001113s | 0.001005s | 0.001070s | byte equality observed |
| has_modulus_test.test | 10 | 0.001105s | 0.001051s | 0.001093s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001103s | 0.001066s | 0.001105s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001104s | 0.001074s | 0.001074s | byte equality observed |
| has_negate_test.test | 10 | 0.001099s | 0.001092s | 0.001092s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001104s | 0.001083s | 0.001096s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001099s | 0.001098s | 0.001103s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001101s | 0.001088s | 0.001103s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001089s | 0.001086s | 0.001124s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001096s | 0.001100s | 0.001133s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001086s | 0.001115s | 0.001139s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001086s | 0.001108s | 0.001126s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001109s | 0.001084s | 0.001125s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001079s | 0.001078s | 0.001104s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001101s | 0.001067s | 0.001124s | byte equality observed |
| has_plus_test.test | 10 | 0.001088s | 0.001091s | 0.001114s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001074s | 0.001059s | 0.001123s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001079s | 0.001069s | 0.001123s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001100s | 0.001108s | 0.001095s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001096s | 0.001120s | 0.001091s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001098s | 0.001091s | 0.001086s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001085s | 0.001118s | 0.001063s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001085s | 0.001084s | 0.001091s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001084s | 0.001114s | 0.001092s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001087s | 0.001084s | 0.001098s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001079s | 0.001105s | 0.001093s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001095s | 0.001103s | 0.001087s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001097s | 0.001085s | 0.001085s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001094s | 0.001103s | 0.001078s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001093s | 0.001116s | 0.001095s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001140s | 0.001157s | 0.001152s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001136s | 0.001140s | 0.001128s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001130s | 0.001135s | 0.001184s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001105s | 0.001107s | 0.001053s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001113s | 0.001106s | 0.001098s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001099s | 0.001094s | 0.001104s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001089s | 0.001080s | 0.001073s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001086s | 0.001071s | 0.001105s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001104s | 0.001084s | 0.001057s | byte equality observed |
| integral_constant_test.test | 10 | 0.000498s | 0.000488s | 0.001096s | byte equality observed |
| is_abstract_test.test | 10 | 0.001093s | 0.001100s | 0.001043s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001103s | 0.001097s | 0.001103s | byte equality observed |
| is_array_test.test | 10 | 0.001088s | 0.001088s | 0.001073s | byte equality observed |
| is_assignable_test.test | 10 | 0.001109s | 0.001092s | 0.001074s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001083s | 0.001114s | 0.001070s | byte equality observed |
| is_base_of_test.test | 10 | 0.001099s | 0.001099s | 0.001087s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001097s | 0.001102s | 0.001101s | byte equality observed |
| is_class_test.test | 10 | 0.001088s | 0.001094s | 0.001098s | byte equality observed |
| is_complete_test.test | 10 | 0.001102s | 0.001086s | 0.001090s | byte equality observed |
| is_complex_test.test | 10 | 0.001103s | 0.001106s | 0.001100s | byte equality observed |
| is_compound_test.test | 10 | 0.001089s | 0.001107s | 0.001138s | byte equality observed |
| is_const_test.test | 10 | 0.001095s | 0.001100s | 0.001137s | byte equality observed |
| is_constructible_test.test | 10 | 0.001096s | 0.001098s | 0.001109s | byte equality observed |
| is_convertible_test.test | 10 | 0.001105s | 0.001088s | 0.001115s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001107s | 0.001082s | 0.001099s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001115s | 0.001105s | 0.001091s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001095s | 0.001116s | 0.001094s | byte equality observed |
| is_destructible_test.test | 10 | 0.001103s | 0.001114s | 0.001069s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001104s | 0.001105s | 0.001092s | byte equality observed |
| is_detected_test.test | 10 | 0.001091s | 0.001127s | 0.001097s | byte equality observed |
| is_empty_test.test | 10 | 0.001118s | 0.001098s | 0.001103s | byte equality observed |
| is_enum_test.test | 10 | 0.001104s | 0.001117s | 0.001117s | byte equality observed |
| is_final_test.test | 10 | 0.001116s | 0.001129s | 0.001105s | byte equality observed |
| is_float_test.test | 10 | 0.001109s | 0.001110s | 0.001089s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001120s | 0.001104s | 0.001086s | byte equality observed |
| is_function_test.test | 10 | 0.001133s | 0.001113s | 0.001090s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001101s | 0.001111s | 0.001123s | byte equality observed |
| is_integral_test.test | 10 | 0.001106s | 0.001093s | 0.001093s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001103s | 0.001109s | 0.001099s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001113s | 0.001097s | 0.001095s | byte equality observed |
| is_member_func_test.test | 10 | 0.001102s | 0.001088s | 0.001108s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001106s | 0.001080s | 0.001097s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001125s | 0.001101s | 0.001104s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001102s | 0.001105s | 0.001123s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001117s | 0.001092s | 0.001140s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001104s | 0.001103s | 0.001120s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001107s | 0.001082s | 0.001100s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001105s | 0.001096s | 0.001087s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001096s | 0.001059s | 0.001085s | byte equality observed |
| is_object_test.test | 10 | 0.001102s | 0.001089s | 0.001096s | byte equality observed |
| is_pod_test.test | 10 | 0.001094s | 0.001104s | 0.001104s | byte equality observed |
| is_pointer_test.test | 10 | 0.001083s | 0.001096s | 0.001119s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001091s | 0.001106s | 0.001118s | byte equality observed |
| is_reference_test.test | 10 | 0.001101s | 0.001092s | 0.001121s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001096s | 0.001085s | 0.001078s | byte equality observed |
| is_same_test.test | 10 | 0.001094s | 0.001086s | 0.001108s | byte equality observed |
| is_scalar_test.test | 10 | 0.001093s | 0.001063s | 0.001090s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001096s | 0.001098s | 0.001081s | byte equality observed |
| is_signed_test.test | 10 | 0.001094s | 0.001081s | 0.001122s | byte equality observed |
| is_stateless_test.test | 7 | 0.001096s | 0.001094s | 0.001136s | byte equality observed |
| is_swappable_test.test | 10 | 0.001089s | 0.001098s | 0.001088s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001118s | 0.001129s | 0.001107s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001089s | 0.001107s | 0.001098s | byte equality observed |
| is_union_test.test | 10 | 0.001093s | 0.001113s | 0.001090s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001110s | 0.001070s | 0.001095s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001114s | 0.001074s | 0.001112s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001086s | 0.001072s | 0.001098s | byte equality observed |
| is_void_test.test | 10 | 0.001101s | 0.001068s | 0.001072s | byte equality observed |
| is_volatile_test.test | 10 | 0.001092s | 0.001074s | 0.001077s | byte equality observed |
| make_signed_test.test | 10 | 0.001098s | 0.001096s | 0.001076s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001089s | 0.001089s | 0.001076s | byte equality observed |
| make_void_test.test | 10 | 0.001109s | 0.001093s | 0.001066s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000494s | 0.000480s | 0.001128s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000499s | 0.000485s | 0.001123s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000492s | 0.000479s | 0.001113s | byte equality observed |
| negation_test.test | 10 | 0.001104s | 0.001084s | 0.001102s | byte equality observed |
| promote_basic_test.test | 10 | 0.000494s | 0.000487s | 0.001110s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000484s | 0.000476s | 0.001112s | byte equality observed |
| promote_enum_test.test | 10 | 0.000485s | 0.000480s | 0.001119s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000489s | 0.000488s | 0.001107s | byte equality observed |
| rank_test.test | 10 | 0.001102s | 0.001096s | 0.001103s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001106s | 0.001064s | 0.001099s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001095s | 0.001102s | 0.001093s | byte equality observed |
| remove_const_test.test | 10 | 0.001110s | 0.001088s | 0.001102s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001103s | 0.001086s | 0.001111s | byte equality observed |
| remove_cv_test.test | 10 | 0.001094s | 0.001091s | 0.001114s | byte equality observed |
| remove_extent_test.test | 10 | 0.001092s | 0.001080s | 0.001102s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001085s | 0.001099s | 0.001102s | byte equality observed |
| remove_reference_test.test | 8 | 0.001086s | 0.001100s | 0.001106s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001108s | 0.001112s | 0.001095s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001087s | 0.001116s | 0.001089s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001099s | 0.001130s | 0.001099s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001093s | 0.001132s | 0.001088s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001099s | 0.001115s | 0.001088s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001097s | 0.001115s | 0.001086s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001117s | 0.001127s | 0.001119s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001098s | 0.001115s | 0.001097s | byte equality observed |
| type_identity_test.test | 10 | 0.001122s | 0.001114s | 0.001121s | byte equality observed |
| type_traits_test.test | 10 | 0.000492s | 0.000489s | 0.001143s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001188s | 0.001207s | 0.001211s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
