# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.099762 | 0.241738 | 0.318595 | 0.001360 | 0.001658 | 0.001276 |
| type_traits_test.test | RUN | 0.134584 | 0.258906 | 0.315786 | 0.000574 | 0.000570 | 0.001384 |
| type_identity_test.test | RUN | 0.254320 | 0.854913 | 1.718222 | 0.001467 | 0.001726 | 0.001477 |
| tricky_rvalue_test.test | RUN | 0.091009 | 0.195769 | 0.252858 | 0.001587 | 0.001512 | 0.001534 |
| tricky_partial_spec_test.test | RUN | 0.108822 | 0.297308 | 0.404331 | 0.001460 | 0.001688 | 0.001495 |
| tricky_is_enum_test.test | RUN | 0.086492 | 0.193806 | 0.238698 | 0.001585 | 0.001624 | 0.001340 |
| tricky_incomplete_type_test.test | RUN | 0.142697 | 0.303753 | 0.380688 | 0.001416 | 0.001285 | 0.001216 |
| tricky_function_type_test.test | RUN | 0.114170 | 0.304289 | 0.474363 | 0.001426 | 0.001623 | 0.001646 |
| tricky_add_pointer_test.test | RUN | 0.171650 | 0.490598 | 0.968402 | 0.001565 | 0.001636 | 0.001486 |
| tricky_abstract_type_test.test | RUN | 0.089239 | 0.194081 | 0.244642 | 0.001592 | 0.001373 | 0.001576 |
| remove_volatile_test.test | RUN | 0.228625 | 0.726795 | 1.456141 | 0.001586 | 0.001758 | 0.001398 |
| remove_reference_test.test | RUN | 0.235032 | 0.792140 | 1.522767 | 0.001598 | 0.001509 | 0.001469 |
| remove_pointer_test.test | RUN | 0.243611 | 0.818917 | 1.621872 | 0.001676 | 0.001360 | 0.001436 |
| remove_extent_test.test | RUN | 0.231362 | 0.778356 | 1.525101 | 0.001419 | 0.001658 | 0.001452 |
| remove_cv_test.test | RUN | 0.226189 | 0.789127 | 1.511023 | 0.001561 | 0.001774 | 0.001640 |
| remove_cv_ref_test.test | RUN | 0.480499 | 1.930622 | 3.736337 | 0.001540 | 0.001331 | 0.001304 |
| remove_const_test.test | RUN | 0.220610 | 0.753014 | 1.515697 | 0.001546 | 0.001668 | 0.001542 |
| remove_bounds_test.test | RUN | 0.233609 | 0.797709 | 1.571810 | 0.001652 | 0.001675 | 0.001452 |
| remove_all_extents_test.test | RUN | 0.240054 | 0.802375 | 1.473740 | 0.001346 | 0.001408 | 0.001370 |
| rank_test.test | RUN | 0.091141 | 0.206415 | 0.264115 | 0.001446 | 0.001642 | 0.001508 |
| promote_mpl_test.test | RUN | 0.070802 | 0.176041 | 0.188765 | 0.000535 | 0.000782 | 0.001438 |
| promote_enum_test.test | RUN | 0.018649 | 0.046500 | 0.052039 | 0.000528 | 0.000538 | 0.001435 |
| promote_enum_msvc_bug_test.test | RUN | 0.017423 | 0.042340 | 0.043733 | 0.000504 | 0.000601 | 0.001423 |
| promote_basic_test.test | RUN | 0.020544 | 0.056499 | 0.050475 | 0.000537 | 0.001140 | 0.001452 |
| negation_test.test | RUN | 0.081455 | 0.205443 | 0.226108 | 0.001266 | 0.001499 | 0.001324 |
| mpl_interop_test3.test | RUN | 0.061936 | 0.174102 | 0.174660 | 0.000600 | 0.000553 | 0.001102 |
| mpl_interop_test2.test | RUN | 0.025790 | 0.051112 | 0.052225 | 0.000559 | 0.000576 | 0.001511 |
| mpl_interop_test1.test | RUN | 0.014319 | 0.036913 | 0.038539 | 0.000641 | 0.000738 | 0.001458 |
| make_void_test.test | RUN | 0.083505 | 0.194118 | 0.254236 | 0.001530 | 0.001189 | 0.001328 |
| make_unsigned_test.test | RUN | 0.095442 | 0.249052 | 0.339539 | 0.001351 | 0.001422 | 0.001525 |
| make_signed_test.test | RUN | 0.101714 | 0.251451 | 0.346137 | 0.001368 | 0.001313 | 0.001468 |
| is_volatile_test.test | RUN | 0.093409 | 0.222097 | 0.279565 | 0.001485 | 0.001660 | 0.001138 |
| is_void_test.test | RUN | 0.087116 | 0.208571 | 0.255717 | 0.001545 | 0.001577 | 0.001458 |
| is_virtual_base_of_test.test | RUN | 0.101465 | 0.258628 | 0.367094 | 0.001510 | 0.001354 | 0.002248 |
| is_unsigned_test.test | RUN | 0.091675 | 0.213387 | 0.275267 | 0.001419 | 0.001424 | 0.001420 |
| is_unscoped_enum_test.test | RUN | 0.089754 | 0.191294 | 0.258012 | 0.001515 | 0.001384 | 0.001460 |
| is_union_test.test | RUN | 0.094219 | 0.243112 | 0.347377 | 0.001420 | 0.001648 | 0.001404 |
| is_unbounded_array_test.test | RUN | 0.087088 | 0.209799 | 0.283035 | 0.001300 | 0.001443 | 0.001520 |
| is_trivially_copyable_test.test | RUN | 0.140151 | 0.422624 | 0.680293 | 0.001680 | 0.001514 | 0.001337 |
| is_swappable_test.test | RUN | 0.114082 | 0.323671 | 0.509752 | 0.001395 | 0.001676 | 0.001421 |
| is_stateless_test.test | RUN | 0.127089 | 0.374640 | 0.563549 | 0.001368 | 0.001656 | 0.001213 |
| is_signed_test.test | RUN | 0.088721 | 0.211891 | 0.280043 | 0.001509 | 0.001581 | 0.001405 |
| is_scoped_enum_test.test | RUN | 0.086559 | 0.201876 | 0.253676 | 0.001468 | 0.001776 | 0.001418 |
| is_scalar_test.test | RUN | 0.116228 | 0.353300 | 0.510934 | 0.001656 | 0.001690 | 0.001432 |
| is_same_test.test | RUN | 0.088543 | 0.221429 | 0.288832 | 0.001426 | 0.001356 | 0.001357 |
| is_rvalue_reference_test.test | RUN | 0.091393 | 0.240090 | 0.321803 | 0.001478 | 0.001680 | 0.001374 |
| is_reference_test.test | RUN | 0.092177 | 0.237872 | 0.312292 | 0.001458 | 0.001675 | 0.001478 |
| is_polymorphic_test.test | RUN | 0.096321 | 0.256871 | 0.353323 | 0.001605 | 0.001341 | 0.001484 |
| is_pointer_test.test | RUN | 0.093251 | 0.249943 | 0.333853 | 0.001638 | 0.001418 | 0.001506 |
| is_pod_test.test | RUN | 0.120398 | 0.403856 | 0.584864 | 0.001410 | 0.001648 | 0.001400 |
| is_object_test.test | RUN | 0.088619 | 0.215555 | 0.270052 | 0.001421 | 0.001351 | 0.001320 |
| is_nothrow_swappable_test.test | RUN | 0.123418 | 0.381433 | 0.572499 | 0.001667 | 0.001496 | 0.001320 |
| is_nothrow_move_constructible_test.test | RUN | 0.122252 | 0.392318 | 0.577292 | 0.001488 | 0.001542 | 0.001354 |
| is_nothrow_move_assignable_test.test | RUN | 0.118995 | 0.403757 | 0.564918 | 0.001432 | 0.001615 | 0.001613 |
| is_noncopyable_test.test | RUN | 0.087361 | 0.220144 | 0.272262 | 0.001204 | 0.001616 | 0.001364 |
| is_member_pointer_test.test | RUN | 0.092648 | 0.217555 | 0.289797 | 0.001651 | 0.001692 | 0.001540 |
| is_member_obj_test.test | RUN | 0.092478 | 0.218999 | 0.288079 | 0.001537 | 0.001562 | 0.001481 |
| is_member_func_test.test | RUN | 0.093431 | 0.231561 | 0.301272 | 0.001127 | 0.001383 | 0.001192 |
| is_lvalue_reference_test.test | RUN | 0.093204 | 0.244252 | 0.350278 | 0.001216 | 0.001645 | 0.001488 |
| is_list_constructible_test.test | RUN | 0.108313 | 0.281504 | 0.369527 | 0.001601 | 0.001489 | 0.001492 |
| is_integral_test.test | RUN | 0.107092 | 0.330948 | 0.466436 | 0.001483 | 0.001424 | 0.001357 |
| is_fundamental_test.test | RUN | 0.110675 | 0.353541 | 0.516240 | 0.001292 | 0.001389 | 0.001334 |
| is_function_test.test | RUN | 0.089669 | 0.237724 | 0.291429 | 0.001321 | 0.001535 | 0.001376 |
| is_floating_point_test.test | RUN | 0.095103 | 0.241402 | 0.300750 | 0.001567 | 0.001425 | 0.001527 |
| is_float_test.test | RUN | 0.091055 | 0.242735 | 0.325547 | 0.001519 | 0.001435 | 0.001380 |
| is_final_test.test | RUN | 0.091849 | 0.249240 | 0.306346 | 0.001346 | 0.001507 | 0.001198 |
| is_enum_test.test | RUN | 0.085546 | 0.213764 | 0.258005 | 0.001311 | 0.001500 | 0.001222 |
| is_empty_test.test | RUN | 0.094793 | 0.233668 | 0.297411 | 0.001677 | 0.001576 | 0.001223 |
| is_detected_test.test | RUN | 0.087085 | 0.205345 | 0.232466 | 0.001655 | 0.001582 | 0.001511 |
| is_detected_exact_test.test | RUN | 0.085527 | 0.198860 | 0.244400 | 0.001358 | 0.001552 | 0.001466 |
| is_destructible_test.test | RUN | 0.122086 | 0.359862 | 0.536119 | 0.001502 | 0.001864 | 0.001475 |
| is_default_constr_test.test | RUN | 0.125410 | 0.370610 | 0.586701 | 0.001752 | 0.001552 | 0.001491 |
| is_copy_constructible_test.test | RUN | 0.127936 | 0.423214 | 0.591280 | 0.001643 | 0.001580 | 0.001372 |
| is_copy_assignable_test.test | RUN | 0.129062 | 0.390722 | 0.603009 | 0.001312 | 0.001598 | 0.001172 |
| is_convertible_test.test | RUN | 0.127797 | 0.355836 | 0.491924 | 0.001489 | 0.001304 | 0.001493 |
| is_constructible_test.test | RUN | 0.107068 | 0.266752 | 0.340828 | 0.001588 | 0.001690 | 0.002179 |
| is_const_test.test | RUN | 0.087555 | 0.225653 | 0.281081 | 0.001398 | 0.001232 | 0.001211 |
| is_compound_test.test | RUN | 0.085811 | 0.202497 | 0.227744 | 0.001236 | 0.001653 | 0.001368 |
| is_complex_test.test | RUN | 0.119534 | 0.263664 | 0.335270 | 0.001602 | 0.001668 | 0.001554 |
| is_complete_test.test | RUN | 0.100879 | 0.270369 | 0.375274 | 0.001434 | 0.001253 | 0.001485 |
| is_class_test.test | RUN | 0.096358 | 0.240603 | 0.305867 | 0.001508 | 0.001376 | 0.001305 |
| is_bounded_array_test.test | RUN | 0.090338 | 0.212630 | 0.279841 | 0.001596 | 0.001382 | 0.001069 |
| is_base_of_test.test | RUN | 0.096883 | 0.237431 | 0.314266 | 0.001548 | 0.001614 | 0.001538 |
| is_base_and_derived_test.test | RUN | 0.096041 | 0.233737 | 0.314754 | 0.001678 | 0.001445 | 0.001341 |
| is_assignable_test.test | RUN | 0.115384 | 0.327884 | 0.460523 | 0.001308 | 0.001531 | 0.001433 |
| is_array_test.test | RUN | 0.092419 | 0.232209 | 0.279972 | 0.001475 | 0.001741 | 0.001521 |
| is_arithmetic_test.test | RUN | 0.116382 | 0.360235 | 0.460416 | 0.001630 | 0.001661 | 0.001552 |
| is_abstract_test.test | RUN | 0.199023 | 0.950657 | 1.499781 | 0.001658 | 0.001657 | 0.001231 |
| integral_constant_test.test | RUN | 0.014142 | 0.039676 | 0.042641 | 0.000738 | 0.000787 | 0.001492 |
| has_virtual_destructor_test.test | RUN | 0.098902 | 0.256978 | 0.364336 | 0.001313 | 0.001580 | 0.001456 |
| has_unary_plus_test.test | RUN | 0.186672 | 0.979368 | 1.206658 | 0.001478 | 0.001572 | 0.001550 |
| has_unary_minus_test.test | RUN | 0.184529 | 0.956094 | 1.182615 | 0.001656 | 0.001562 | 0.001561 |
| has_trivial_move_constructor_test.test | RUN | 0.132735 | 0.408937 | 0.568141 | 0.001346 | 0.001427 | 0.001502 |
| has_trivial_move_assign_test.test | RUN | 0.129516 | 0.383402 | 0.569202 | 0.001418 | 0.001678 | 0.001616 |
| has_trivial_destructor_test.test | RUN | 0.126578 | 0.408767 | 0.604001 | 0.001437 | 0.001670 | 0.001455 |
| has_trivial_copy_test.test | RUN | 0.131594 | 0.416396 | 0.619225 | 0.001781 | 0.001730 | 0.001273 |
| has_trivial_constr_test.test | RUN | 0.138898 | 0.430626 | 0.608388 | 0.001376 | 0.001625 | 0.001658 |
| has_trivial_assign_test.test | RUN | 0.137453 | 0.421880 | 0.591724 | 0.001433 | 0.001711 | 0.001571 |
| has_right_shift_test.test | RUN | 0.196302 | 0.760291 | 1.306117 | 0.001595 | 0.001645 | 0.001550 |
| has_right_shift_assign_test.test | RUN | 0.179363 | 0.696143 | 1.222818 | 0.001451 | 0.001472 | 0.001418 |
| has_prefix_classes3_test.test | RUN | 0.134198 | 0.426489 | 0.611430 | 0.001298 | 0.001489 | 0.001489 |
| has_prefix_classes2_test.test | RUN | 0.133495 | 0.422987 | 0.620869 | 0.001272 | 0.001739 | 0.001249 |
| has_prefix_classes1_test.test | RUN | 0.138617 | 0.421060 | 0.629423 | 0.001610 | 0.001749 | 0.001472 |
| has_prefix_classes0_test.test | RUN | 0.137611 | 0.427057 | 0.640921 | 0.001465 | 0.001755 | 0.001481 |
| has_pre_increment_test.test | RUN | 0.183440 | 1.017861 | 1.158262 | 0.001392 | 0.001706 | 0.001188 |
| has_pre_decrement_test.test | RUN | 0.181170 | 1.007327 | 1.167215 | 0.001574 | 0.001426 | 0.001358 |
| has_postfix_classes3_test.test | RUN | 0.134465 | 0.439372 | 0.637278 | 0.001551 | 0.001657 | 0.001315 |
| has_postfix_classes2_test.test | RUN | 0.136169 | 0.438772 | 0.583315 | 0.001574 | 0.001480 | 0.001510 |
| has_postfix_classes1_test.test | RUN | 0.133717 | 0.438729 | 0.634658 | 0.001347 | 0.001666 | 0.001535 |
| has_postfix_classes0_test.test | RUN | 0.133941 | 0.445627 | 0.628610 | 0.001463 | 0.001498 | 0.001336 |
| has_post_increment_test.test | RUN | 0.186325 | 1.034388 | 1.200816 | 0.001624 | 0.001818 | 0.001526 |
| has_post_decrement_test.test | RUN | 0.183427 | 1.049176 | 1.211594 | 0.001463 | 0.001508 | 0.001537 |
| has_plus_test.test | RUN | 0.180961 | 0.764695 | 1.181646 | 0.001585 | 0.001680 | 0.001590 |
| has_plus_assign_test.test | RUN | 0.186366 | 0.760445 | 1.199399 | 0.001594 | 0.001870 | 0.001232 |
| has_operator_new_test.test | RUN | 0.126937 | 0.368117 | 0.558580 | 0.001576 | 0.001740 | 0.001329 |
| has_nothrow_destructor_test.test | RUN | 0.127854 | 0.425008 | 0.592683 | 0.001450 | 0.001606 | 0.001486 |
| has_nothrow_copy_test.test | RUN | 0.126494 | 0.399416 | 0.601194 | 0.001324 | 0.001560 | 0.001573 |
| has_nothrow_constr_test.test | RUN | 0.124007 | 0.391340 | 0.585653 | 0.001332 | 0.001652 | 0.001289 |
| has_nothrow_assign_test.test | RUN | 0.124974 | 0.415094 | 0.567559 | 0.001532 | 0.001644 | 0.001015 |
| has_not_equal_to_test.test | RUN | 0.186035 | 1.003029 | 1.245470 | 0.001525 | 0.001481 | 0.001626 |
| has_negate_test.test | RUN | 0.175303 | 0.727643 | 1.137091 | 0.001427 | 0.001625 | 0.001354 |
| has_multiplies_test.test | RUN | 0.180640 | 0.758199 | 1.245981 | 0.001353 | 0.001155 | 0.001423 |
| has_multiplies_assign_test.test | RUN | 0.187517 | 0.720352 | 1.250902 | 0.001416 | 0.001724 | 0.001568 |
| has_modulus_test.test | RUN | 0.181474 | 0.759242 | 1.204462 | 0.001638 | 0.001396 | 0.001635 |
| has_modulus_assign_test.test | RUN | 0.186667 | 0.755198 | 1.245652 | 0.001426 | 0.001509 | 0.001664 |
| has_minus_test.test | RUN | 0.186547 | 0.775661 | 1.207766 | 0.001328 | 0.001331 | 0.001511 |
| has_minus_assign_test.test | RUN | 0.193416 | 0.731030 | 1.264560 | 0.001733 | 0.001749 | 0.001381 |
| has_logical_or_test.test | RUN | 0.185715 | 0.762884 | 1.227323 | 0.001609 | 0.001671 | 0.001621 |
| has_logical_not_test.test | RUN | 0.180950 | 0.751128 | 1.156020 | 0.001393 | 0.001524 | 0.001569 |
| has_logical_and_test.test | RUN | 0.184304 | 0.757857 | 1.244240 | 0.001456 | 0.001369 | 0.001569 |
| has_less_test.test | RUN | 0.189787 | 0.953488 | 1.253882 | 0.001494 | 0.001767 | 0.001277 |
| has_less_equal_test.test | RUN | 0.188477 | 0.933014 | 1.227920 | 0.001638 | 0.001477 | 0.001619 |
| has_left_shift_test.test | RUN | 0.206816 | 0.875667 | 1.587512 | 0.001218 | 0.001235 | 0.001614 |
| has_left_shift_assign_test.test | RUN | 0.185916 | 0.697976 | 1.270034 | 0.001406 | 0.001774 | 0.001509 |
| has_greater_test.test | RUN | 0.187613 | 0.919065 | 1.286523 | 0.001546 | 0.001682 | 0.001606 |
| has_greater_equal_test.test | RUN | 0.184538 | 0.905793 | 1.249619 | 0.001657 | 0.001425 | 0.001558 |
| has_equal_to_test.test | RUN | 0.182856 | 0.893506 | 1.211242 | 0.001327 | 0.001551 | 0.001474 |
| has_divides_test.test | RUN | 0.179917 | 0.695917 | 1.261322 | 0.001219 | 0.001999 | 0.001356 |
| has_divides_assign_test.test | RUN | 0.180680 | 0.707245 | 1.235106 | 0.001432 | 0.001717 | 0.001534 |
| has_dereference_test.test | RUN | 0.175567 | 0.689579 | 1.144634 | 0.001518 | 0.001770 | 0.001690 |
| has_complement_test.test | RUN | 0.175943 | 0.967150 | 1.178370 | 0.001447 | 0.001646 | 0.001454 |
| has_bit_xor_test.test | RUN | 0.178573 | 0.714240 | 1.219683 | 0.001355 | 0.001495 | 0.002408 |
| has_bit_xor_assign_test.test | RUN | 0.181588 | 0.718276 | 1.212174 | 0.001447 | 0.001713 | 0.001563 |
| has_bit_or_test.test | RUN | 0.183584 | 0.709219 | 1.219500 | 0.001647 | 0.001745 | 0.001640 |
| has_bit_or_assign_test.test | RUN | 0.182806 | 0.719055 | 1.292154 | 0.001357 | 0.001391 | 0.001641 |
| has_bit_and_test.test | RUN | 0.181369 | 0.683686 | 1.263187 | 0.001338 | 0.001516 | 0.001475 |
| has_bit_and_assign_test.test | RUN | 0.182670 | 0.652176 | 1.289901 | 0.001480 | 0.001570 | 0.001689 |
| has_binary_classes9_test.test | RUN | 0.202766 | 0.775344 | 1.366993 | 0.001698 | 0.001578 | 0.001652 |
| has_binary_classes8_test.test | RUN | 0.197239 | 0.792123 | 1.384012 | 0.001420 | 0.001461 | 0.001490 |
| has_binary_classes7_test.test | RUN | 0.201689 | 0.791829 | 1.411702 | 0.001271 | 0.001384 | 0.001209 |
| has_binary_classes6_test.test | RUN | 0.201528 | 0.740621 | 1.391734 | 0.001484 | 0.001476 | 0.001501 |
| has_binary_classes5_test.test | RUN | 0.199616 | 0.783765 | 1.357830 | 0.001386 | 0.001556 | 0.001582 |
| has_binary_classes4_test.test | RUN | 0.196920 | 0.803182 | 1.350035 | 0.001134 | 0.001615 | 0.001430 |
| has_binary_classes3_test.test | RUN | 0.199875 | 0.827846 | 1.370030 | 0.001410 | 0.001516 | 0.001563 |
| has_binary_classes2_test.test | RUN | 0.205018 | 0.810454 | 1.348749 | 0.001529 | 0.001537 | 0.001493 |
| has_binary_classes1_test.test | RUN | 0.200458 | 0.766332 | 1.326193 | 0.001524 | 0.001681 | 0.001583 |
| has_binary_classes0_test.test | RUN | 0.200598 | 0.794416 | 1.316086 | 0.001527 | 0.001256 | 0.001368 |
| function_traits_test.test | RUN | 0.093586 | 0.207631 | 0.312256 | 0.001266 | 0.001568 | 0.001485 |
| floating_point_promotion_test.test | RUN | 0.089994 | 0.201872 | 0.293113 | 0.001420 | 0.001475 | 0.001353 |
| extent_test.test | RUN | 0.089739 | 0.209228 | 0.312554 | 0.001414 | 0.001360 | 0.001567 |
| enable_if_test.test | RUN | 0.087303 | 0.183299 | 0.228666 | 0.001592 | 0.001305 | 0.001570 |
| disjunction_test.test | RUN | 0.089250 | 0.191414 | 0.243494 | 0.001470 | 0.001589 | 0.001564 |
| detected_test.test | RUN | 0.087320 | 0.178799 | 0.228487 | 0.001666 | 0.001291 | 0.001249 |
| detected_or_test.test | RUN | 0.089899 | 0.187050 | 0.250102 | 0.001415 | 0.001251 | 0.001403 |
| decay_test.test | RUN | 0.228278 | 0.687607 | 1.426304 | 0.001721 | 0.001632 | 0.001341 |
| cxx14_aliases_test.test | RUN | 0.143225 | 0.277319 | 0.393514 | 0.001799 | 0.001557 | 0.001256 |
| copy_reference_test.test | RUN | 0.090230 | 0.184750 | 0.255736 | 0.001428 | 0.001526 | 0.001455 |
| copy_cv_test.test | RUN | 0.092162 | 0.196160 | 0.262921 | 0.001664 | 0.001355 | 0.001487 |
| copy_cv_ref_test.test | RUN | 0.129966 | 0.315395 | 0.583740 | 0.001394 | 0.001239 | 0.001390 |
| conjunction_test.test | RUN | 0.088030 | 0.182922 | 0.251462 | 0.001325 | 0.001478 | 0.001166 |
| conditional_test.test | RUN | 0.084746 | 0.182345 | 0.241094 | 0.001318 | 0.001352 | 0.001249 |
| common_type_test.test | RUN | 0.117462 | 0.275232 | 0.436597 | 0.001280 | 0.001310 | 0.001354 |
| common_type_sfinae_test.test | RUN | 0.084010 | 0.175375 | 0.223246 | 0.001381 | 0.001286 | 0.001493 |
| common_type_sfinae2_test.test | RUN | 0.086521 | 0.185115 | 0.241669 | 0.001402 | 0.001302 | 0.001505 |
| common_type_6_test.test | RUN | 0.089948 | 0.179685 | 0.242989 | 0.001348 | 0.001350 | 0.001534 |
| common_type_5_test.test | RUN | 0.092458 | 0.188441 | 0.253997 | 0.001425 | 0.001592 | 0.001230 |
| common_type_4_test.test | RUN | 0.093550 | 0.206608 | 0.309411 | 0.001348 | 0.001382 | 0.001471 |
| common_type_3_test.test | RUN | 0.084130 | 0.178032 | 0.238437 | 0.001320 | 0.001223 | 0.001290 |
| common_type_2_test.test | RUN | 0.113074 | 0.264829 | 0.461602 | 0.001499 | 0.001638 | 0.001538 |
| alignment_of_test.test | RUN | 0.093025 | 0.221749 | 0.319352 | 0.001408 | 0.001338 | 0.001363 |
| alignment_of_a2_test.test | RUN | 0.092030 | 0.220701 | 0.322653 | 0.001320 | 0.001205 | 0.001264 |
| aligned_storage_test.test | RUN | 0.093481 | 0.216889 | 0.295258 | 0.001385 | 0.001528 | 0.001448 |
| aligned_storage_empy_test.test | RUN | 0.102528 | 0.246737 | 0.379930 | 0.001247 | 0.001650 | 0.001434 |
| aligned_storage_a2_test.test | RUN | 0.090560 | 0.215580 | 0.291982 | 0.001484 | 0.001732 | 0.001418 |
| add_volatile_test.test | RUN | 0.201875 | 0.601392 | 1.271050 | 0.001594 | 0.001484 | 0.001471 |
| add_rvalue_reference_test.test | RUN | 0.223853 | 0.677623 | 1.418343 | 0.001530 | 0.001420 | 0.001590 |
| add_reference_test.test | RUN | 0.213867 | 0.674964 | 1.450910 | 0.001576 | 0.001451 | 0.001646 |
| add_pointer_test.test | RUN | 0.139911 | 0.388313 | 0.761164 | 0.001546 | 0.001327 | 0.001471 |
| add_lvalue_reference_test.test | RUN | 0.218400 | 0.697005 | 1.457687 | 0.001716 | 0.001546 | 0.001471 |
| add_cv_test.test | RUN | 0.210008 | 0.654095 | 1.349845 | 0.002792 | 0.001328 | 0.001115 |
| add_const_test.test | RUN | 0.209859 | 0.641321 | 1.334853 | 0.002721 | 0.001253 | 0.001573 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.080819 | 0.172557 | 0.226191 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.086484 | 0.179828 | 0.233319 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.100539 | 0.166384 | 0.229246 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.099203 | 0.163772 | 0.223811 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.079986 | 0.166279 | 0.209642 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.078345 | 0.166321 | 0.209029 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.077513 | 0.164340 | 0.215668 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.076847 | 0.162786 | 0.213581 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.078962 | 0.165629 | 0.215599 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.078717 | 0.168650 | 0.213942 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.077359 | 0.163788 | 0.222678 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.077680 | 0.169169 | 0.221050 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.075970 | 0.160681 | 0.219465 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.073804 | 0.158643 | 0.221024 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.070591 | 0.168494 | 0.219207 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.079550 | 0.167571 | 0.217497 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.076646 | 0.163655 | 0.210072 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.077977 | 0.170666 | 0.218942 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.081106 | 0.159132 | 0.217299 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.080833 | 0.163858 | 0.218849 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.083087 | 0.157177 | 0.219229 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.079594 | 0.160101 | 0.220055 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.130736 | 0.336280 | 0.588599 | 0.001271 | 0.001591 | 0.001299 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.122584 | 0.361149 | 0.569012 | 0.001629 | 0.001314 | 0.001070 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.122547 | 0.351871 | 0.580651 | 0.001200 | 0.000955 | 0.001198 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.122836 | 0.355609 | 0.574892 | 0.001276 | 0.001113 | 0.001385 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.079800 | 0.278522 | 0.312637 | 0.001239 | 0.001104 | 0.001096 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 0.996×, 1.014× | 0.981× |
| clang | 1.045× | 1.033×, 1.058× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000879s | 0.000856s | 0.000914s | byte equality observed |
| add_cv_test.test | 10 | 0.000882s | 0.000853s | 0.000931s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000905s | 0.000865s | 0.000902s | byte equality observed |
| add_pointer_test.test | 10 | 0.000890s | 0.000851s | 0.000931s | byte equality observed |
| add_reference_test.test | 10 | 0.000888s | 0.000885s | 0.000898s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000880s | 0.000853s | 0.000912s | byte equality observed |
| add_volatile_test.test | 10 | 0.000884s | 0.000862s | 0.000907s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000975s | 0.000946s | 0.001008s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000893s | 0.000865s | 0.000928s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000979s | 0.000958s | 0.000998s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000882s | 0.000863s | 0.000908s | byte equality observed |
| alignment_of_test.test | 10 | 0.000894s | 0.000864s | 0.000911s | byte equality observed |
| common_type_2_test.test | 10 | 0.000883s | 0.000874s | 0.000877s | byte equality observed |
| common_type_3_test.test | 10 | 0.000869s | 0.000852s | 0.000874s | byte equality observed |
| common_type_4_test.test | 10 | 0.000881s | 0.000852s | 0.000930s | byte equality observed |
| common_type_5_test.test | 10 | 0.000859s | 0.000854s | 0.000893s | byte equality observed |
| common_type_6_test.test | 10 | 0.000876s | 0.000878s | 0.000890s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000861s | 0.000876s | 0.000914s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000862s | 0.000870s | 0.000904s | byte equality observed |
| common_type_test.test | 10 | 0.000879s | 0.000877s | 0.000888s | byte equality observed |
| conditional_test.test | 10 | 0.000866s | 0.000847s | 0.000912s | byte equality observed |
| conjunction_test.test | 10 | 0.000862s | 0.000861s | 0.000874s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000873s | 0.000866s | 0.000893s | byte equality observed |
| copy_cv_test.test | 10 | 0.000858s | 0.000865s | 0.000899s | byte equality observed |
| copy_reference_test.test | 10 | 0.000878s | 0.000892s | 0.000893s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000871s | 0.000851s | 0.000919s | byte equality observed |
| decay_test.test | 10 | 0.000885s | 0.000878s | 0.000896s | byte equality observed |
| detected_or_test.test | 10 | 0.000878s | 0.000844s | 0.000909s | byte equality observed |
| detected_test.test | 10 | 0.000876s | 0.000875s | 0.000884s | byte equality observed |
| disjunction_test.test | 10 | 0.000871s | 0.000863s | 0.000895s | byte equality observed |
| enable_if_test.test | 10 | 0.000890s | 0.000862s | 0.000908s | byte equality observed |
| extent_test.test | 10 | 0.000887s | 0.000877s | 0.000897s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000881s | 0.000874s | 0.000902s | byte equality observed |
| function_traits_test.test | 10 | 0.000887s | 0.000886s | 0.000898s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000895s | 0.000872s | 0.000881s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000864s | 0.000867s | 0.000885s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000874s | 0.000871s | 0.000892s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000876s | 0.000878s | 0.000906s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000867s | 0.000887s | 0.000914s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000860s | 0.000868s | 0.000884s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000873s | 0.000868s | 0.000901s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000866s | 0.000882s | 0.000884s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000886s | 0.000842s | 0.000886s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000860s | 0.000885s | 0.000905s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000878s | 0.000858s | 0.000911s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000864s | 0.000864s | 0.000923s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000867s | 0.000883s | 0.000916s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000870s | 0.000882s | 0.000908s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000863s | 0.000892s | 0.000951s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000871s | 0.000880s | 0.000906s | byte equality observed |
| has_complement_test.test | 10 | 0.000856s | 0.000879s | 0.000906s | byte equality observed |
| has_dereference_test.test | 10 | 0.000866s | 0.000850s | 0.000903s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000876s | 0.000866s | 0.000920s | byte equality observed |
| has_divides_test.test | 10 | 0.000874s | 0.000858s | 0.000885s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000867s | 0.000867s | 0.000920s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000860s | 0.000846s | 0.000893s | byte equality observed |
| has_greater_test.test | 10 | 0.000894s | 0.000849s | 0.000895s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000876s | 0.000864s | 0.000900s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000891s | 0.000861s | 0.000893s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000860s | 0.000845s | 0.000892s | byte equality observed |
| has_less_test.test | 10 | 0.000880s | 0.000870s | 0.000916s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000872s | 0.000840s | 0.000880s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000883s | 0.000876s | 0.000900s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000870s | 0.000840s | 0.000876s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000876s | 0.000856s | 0.000910s | byte equality observed |
| has_minus_test.test | 10 | 0.000864s | 0.000894s | 0.000907s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000873s | 0.000872s | 0.000911s | byte equality observed |
| has_modulus_test.test | 10 | 0.000875s | 0.000847s | 0.000879s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000892s | 0.000871s | 0.000900s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000888s | 0.000856s | 0.000905s | byte equality observed |
| has_negate_test.test | 10 | 0.000896s | 0.000869s | 0.000887s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000862s | 0.000834s | 0.000895s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000904s | 0.000836s | 0.000905s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000864s | 0.000863s | 0.000883s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000883s | 0.000865s | 0.000893s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000851s | 0.000837s | 0.000884s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000865s | 0.000868s | 0.000895s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000884s | 0.000876s | 0.000879s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000881s | 0.000846s | 0.000891s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000870s | 0.000845s | 0.000894s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000888s | 0.000863s | 0.000915s | byte equality observed |
| has_plus_test.test | 10 | 0.000864s | 0.000849s | 0.000924s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000874s | 0.000835s | 0.000914s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000870s | 0.000843s | 0.000907s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000868s | 0.000846s | 0.000904s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000871s | 0.000834s | 0.000905s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000876s | 0.000847s | 0.000913s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000875s | 0.000844s | 0.000897s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000865s | 0.000852s | 0.000889s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000861s | 0.000841s | 0.000920s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000896s | 0.000849s | 0.000926s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000875s | 0.000857s | 0.000907s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000873s | 0.000857s | 0.000896s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000871s | 0.000846s | 0.000915s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000877s | 0.000862s | 0.000917s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000865s | 0.000842s | 0.000906s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000930s | 0.000906s | 0.001007s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000938s | 0.000900s | 0.000960s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000912s | 0.000910s | 0.001007s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000861s | 0.000851s | 0.000913s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000867s | 0.000857s | 0.000887s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000866s | 0.000843s | 0.000933s | byte equality observed |
| has_unary_minus_test.test | 7 | 0.000884s | 0.000867s | 0.000907s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000858s | 0.000841s | 0.000901s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000877s | 0.000870s | 0.000889s | byte equality observed |
| integral_constant_test.test | 10 | 0.000424s | 0.000422s | 0.000905s | byte equality observed |
| is_abstract_test.test | 10 | 0.000894s | 0.000881s | 0.000893s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000859s | 0.000848s | 0.000901s | byte equality observed |
| is_array_test.test | 10 | 0.000869s | 0.000855s | 0.000893s | byte equality observed |
| is_assignable_test.test | 10 | 0.000861s | 0.000837s | 0.000891s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000868s | 0.000845s | 0.000896s | byte equality observed |
| is_base_of_test.test | 10 | 0.000871s | 0.000855s | 0.000888s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000854s | 0.000864s | 0.000937s | byte equality observed |
| is_class_test.test | 10 | 0.000872s | 0.000867s | 0.000892s | byte equality observed |
| is_complete_test.test | 10 | 0.000871s | 0.000852s | 0.000914s | byte equality observed |
| is_complex_test.test | 10 | 0.000860s | 0.000867s | 0.000897s | byte equality observed |
| is_compound_test.test | 10 | 0.000865s | 0.000888s | 0.000905s | byte equality observed |
| is_const_test.test | 10 | 0.000863s | 0.000873s | 0.000889s | byte equality observed |
| is_constructible_test.test | 10 | 0.000867s | 0.000874s | 0.000896s | byte equality observed |
| is_convertible_test.test | 10 | 0.000861s | 0.000852s | 0.000910s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000874s | 0.000871s | 0.000892s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000864s | 0.000851s | 0.000894s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000874s | 0.000861s | 0.000910s | byte equality observed |
| is_destructible_test.test | 10 | 0.000894s | 0.000857s | 0.000924s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000869s | 0.000863s | 0.000885s | byte equality observed |
| is_detected_test.test | 10 | 0.000856s | 0.000876s | 0.000896s | byte equality observed |
| is_empty_test.test | 10 | 0.000891s | 0.000876s | 0.000921s | byte equality observed |
| is_enum_test.test | 10 | 0.000871s | 0.000857s | 0.000892s | byte equality observed |
| is_final_test.test | 10 | 0.000879s | 0.000850s | 0.000924s | byte equality observed |
| is_float_test.test | 10 | 0.000869s | 0.000860s | 0.000930s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000880s | 0.000859s | 0.000888s | byte equality observed |
| is_function_test.test | 10 | 0.000884s | 0.000857s | 0.000912s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000861s | 0.000857s | 0.000884s | byte equality observed |
| is_integral_test.test | 10 | 0.000892s | 0.000858s | 0.000891s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000856s | 0.000846s | 0.000885s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000859s | 0.000858s | 0.000878s | byte equality observed |
| is_member_func_test.test | 10 | 0.000884s | 0.000838s | 0.000902s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000864s | 0.000857s | 0.000883s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000878s | 0.000843s | 0.000898s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000859s | 0.000851s | 0.000889s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000861s | 0.000874s | 0.000922s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000873s | 0.000845s | 0.000895s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000871s | 0.000852s | 0.000912s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000879s | 0.000861s | 0.000907s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000884s | 0.000824s | 0.000897s | byte equality observed |
| is_object_test.test | 10 | 0.000877s | 0.000871s | 0.000886s | byte equality observed |
| is_pod_test.test | 10 | 0.000879s | 0.000819s | 0.000910s | byte equality observed |
| is_pointer_test.test | 10 | 0.000877s | 0.000833s | 0.000891s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000891s | 0.000862s | 0.000888s | byte equality observed |
| is_reference_test.test | 10 | 0.000869s | 0.000839s | 0.000891s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000883s | 0.000838s | 0.000903s | byte equality observed |
| is_same_test.test | 10 | 0.000873s | 0.000829s | 0.000892s | byte equality observed |
| is_scalar_test.test | 10 | 0.000872s | 0.000843s | 0.000906s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000886s | 0.000837s | 0.000909s | byte equality observed |
| is_signed_test.test | 10 | 0.000876s | 0.000824s | 0.000892s | byte equality observed |
| is_stateless_test.test | 10 | 0.000869s | 0.000842s | 0.000904s | byte equality observed |
| is_swappable_test.test | 10 | 0.000876s | 0.000815s | 0.000922s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000902s | 0.000871s | 0.000926s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000862s | 0.000813s | 0.000903s | byte equality observed |
| is_union_test.test | 10 | 0.000871s | 0.000839s | 0.000889s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000882s | 0.000820s | 0.000910s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000865s | 0.000830s | 0.000924s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000878s | 0.000829s | 0.000911s | byte equality observed |
| is_void_test.test | 10 | 0.000865s | 0.000848s | 0.000928s | byte equality observed |
| is_volatile_test.test | 10 | 0.000870s | 0.000836s | 0.000904s | byte equality observed |
| make_signed_test.test | 10 | 0.000880s | 0.000839s | 0.000905s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000856s | 0.000840s | 0.000891s | byte equality observed |
| make_void_test.test | 10 | 0.000889s | 0.000842s | 0.000907s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000427s | 0.000411s | 0.000908s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000431s | 0.000430s | 0.000892s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000441s | 0.000428s | 0.000897s | byte equality observed |
| negation_test.test | 10 | 0.000975s | 0.000933s | 0.000902s | byte equality observed |
| promote_basic_test.test | 10 | 0.000430s | 0.000429s | 0.000894s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000433s | 0.000415s | 0.000884s | byte equality observed |
| promote_enum_test.test | 10 | 0.000441s | 0.000416s | 0.000912s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000435s | 0.000401s | 0.000881s | byte equality observed |
| rank_test.test | 10 | 0.000950s | 0.000889s | 0.000913s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000906s | 0.000860s | 0.000911s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000903s | 0.000865s | 0.000896s | byte equality observed |
| remove_const_test.test | 10 | 0.000862s | 0.000868s | 0.000904s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000876s | 0.000859s | 0.000906s | byte equality observed |
| remove_cv_test.test | 10 | 0.000878s | 0.000869s | 0.000926s | byte equality observed |
| remove_extent_test.test | 10 | 0.000904s | 0.000886s | 0.000944s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000877s | 0.000859s | 0.000893s | byte equality observed |
| remove_reference_test.test | 10 | 0.000909s | 0.000865s | 0.000901s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000866s | 0.000857s | 0.000883s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000882s | 0.000846s | 0.000897s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000870s | 0.000866s | 0.000906s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000875s | 0.000863s | 0.000915s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000881s | 0.000864s | 0.000908s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000880s | 0.000879s | 0.000917s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000876s | 0.000892s | 0.000909s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000874s | 0.000863s | 0.000910s | byte equality observed |
| type_identity_test.test | 10 | 0.000903s | 0.000892s | 0.000948s | byte equality observed |
| type_traits_test.test | 10 | 0.000437s | 0.000411s | 0.000916s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000996s | 0.000973s | 0.001023s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
