# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.030496 | 0.058821 | 0.092096 | — | — | — |
| complex_h.test | COMPILE | 0.122408 | 0.260104 | 0.359888 | — | — | — |
| mp_size.test | RUN | 0.144660 | 0.864523 | 0.481867 | 0.001352 | 0.001347 | 0.001271 |
| mp_size_2.test | RUN | 0.012451 | 0.029670 | 0.041788 | 0.000477 | 0.000541 | 0.001079 |
| mp_empty.test | RUN | 0.140860 | 0.518830 | 0.456093 | 0.001164 | 0.001311 | 0.001109 |
| mp_empty_2.test | RUN | 0.012864 | 0.030406 | 0.045969 | 0.000491 | 0.000543 | 0.001304 |
| mp_assign.test | RUN | 0.158622 | 1.145857 | 0.622162 | 0.001275 | 0.001278 | 0.000872 |
| mp_assign_2.test | RUN | 0.013159 | 0.030340 | 0.045526 | 0.000527 | 0.000561 | 0.001278 |
| mp_clear.test | RUN | 0.135066 | 0.478227 | 0.466288 | 0.001236 | 0.001371 | 0.001105 |
| mp_clear_2.test | RUN | 0.012428 | 0.030631 | 0.044872 | 0.000585 | 0.000516 | 0.001289 |
| mp_front.test | RUN | 0.147704 | 0.778592 | 0.516816 | 0.001195 | 0.001436 | 0.001265 |
| mp_front_2.test | RUN | 0.012842 | 0.030372 | 0.044638 | 0.000478 | 0.000498 | 0.001157 |
| mp_pop_front.test | RUN | 0.145354 | 0.817846 | 0.526483 | 0.001204 | 0.001187 | 0.001372 |
| mp_pop_front_2.test | RUN | 0.012841 | 0.030243 | 0.043431 | 0.000535 | 0.000555 | 0.001332 |
| mp_second.test | RUN | 0.147385 | 0.505030 | 0.481315 | 0.001279 | 0.001344 | 0.001093 |
| mp_second_2.test | RUN | 0.012905 | 0.030878 | 0.044492 | 0.000444 | 0.000548 | 0.001252 |
| mp_third.test | RUN | 0.140313 | 0.468313 | 0.470220 | 0.001138 | 0.001218 | 0.001338 |
| mp_third_2.test | RUN | 0.012678 | 0.028179 | 0.044851 | 0.000563 | 0.000493 | 0.001164 |
| mp_push_front.test | RUN | 0.185735 | 1.749207 | 0.872831 | 0.001280 | 0.001254 | 0.001373 |
| mp_push_front_2.test | RUN | 0.012747 | 0.030409 | 0.044759 | 0.000518 | 0.000515 | 0.001156 |
| mp_push_back.test | RUN | 0.186026 | 1.762296 | 0.848501 | 0.001319 | 0.001282 | 0.001320 |
| mp_push_back_2.test | RUN | 0.011523 | 0.029294 | 0.045326 | 0.000565 | 0.000492 | 0.001338 |
| mp_rename.test | RUN | 0.173629 | 1.606107 | 0.750760 | 0.001204 | 0.001229 | 0.001291 |
| mp_rename_2.test | RUN | 0.012340 | 0.031076 | 0.046040 | 0.000506 | 0.000543 | 0.001283 |
| mp_append.test | RUN | 0.175812 | 1.813282 | 0.809917 | 0.001240 | 0.001365 | 0.001410 |
| mp_append_2.test | RUN | 0.446607 | 4.119029 | 1.097251 | 0.001444 | 0.001394 | 0.001404 |
| mp_append_3.test | RUN | 0.012771 | 0.030644 | 0.043685 | 0.000533 | 0.000549 | 0.001192 |
| mp_append_sf.test | RUN | 0.133698 | 0.438680 | 0.432843 | 0.001396 | 0.001294 | 0.001194 |
| mp_replace_front.test | RUN | 0.166668 | 1.278963 | 0.655736 | 0.001179 | 0.001278 | 0.001289 |
| mp_replace_front_2.test | RUN | 0.013702 | 0.030463 | 0.045768 | 0.000435 | 0.000503 | 0.001219 |
| mp_replace_second.test | RUN | 0.163854 | 0.820924 | 0.597609 | 0.001315 | 0.001210 | 0.001395 |
| mp_replace_second_2.test | RUN | 0.013508 | 0.030623 | 0.044662 | 0.000527 | 0.000608 | 0.001081 |
| mp_replace_third.test | RUN | 0.147946 | 0.673551 | 0.553046 | 0.001279 | 0.001360 | 0.001319 |
| mp_replace_third_2.test | RUN | 0.012854 | 0.030021 | 0.045696 | 0.000508 | 0.000528 | 0.001432 |
| mp_apply_q.test | RUN | 0.163167 | 1.594079 | 0.733046 | 0.001207 | 0.001424 | 0.001360 |
| mp_apply_q_sf.test | RUN | 0.136450 | 0.456803 | 0.440951 | 0.001501 | 0.001283 | 0.001410 |
| mp_is_list.test | RUN | 0.139343 | 0.533265 | 0.473637 | 0.001137 | 0.001288 | 0.001302 |
| mp_list_c.test | RUN | 0.145455 | 0.650383 | 0.509546 | 0.001174 | 0.001272 | 0.001279 |
| mp_transform_front.test | RUN | 0.155954 | 1.291085 | 0.643772 | 0.001213 | 0.001342 | 0.001238 |
| mp_transform_front_2.test | RUN | 0.012037 | 0.030089 | 0.044693 | 0.000440 | 0.000496 | 0.001182 |
| mp_transform_second.test | RUN | 0.153275 | 1.123986 | 0.599834 | 0.001369 | 0.001235 | 0.001138 |
| mp_transform_second_2.test | RUN | 0.013083 | 0.029634 | 0.045580 | 0.000606 | 0.000576 | 0.001226 |
| mp_transform_third.test | RUN | 0.144567 | 0.859308 | 0.521247 | 0.001196 | 0.001214 | 0.001241 |
| mp_transform_third_2.test | RUN | 0.012929 | 0.029929 | 0.045082 | 0.000505 | 0.000525 | 0.001187 |
| mp_list_v.test | RUN | 0.011427 | 0.031019 | 0.045540 | 0.000586 | 0.000535 | 0.001323 |
| mp_rename_v.test | RUN | 0.013539 | 0.030385 | 0.046674 | 0.000536 | 0.000584 | 0.001232 |
| mp_is_value_list.test | RUN | 0.132704 | 0.329757 | 0.433294 | 0.001314 | 0.001194 | 0.001241 |
| mp_transform.test | RUN | 0.362482 | 2.763749 | 1.381452 | 0.001328 | 0.000841 | 0.001256 |
| mp_transform_2.test | RUN | 0.126470 | 0.290924 | 0.403668 | 0.001264 | 0.001310 | 0.001467 |
| mp_transform_q.test | RUN | 0.352624 | 2.624136 | 1.332557 | 0.001424 | 0.001369 | 0.001372 |
| mp_transform_q_2.test | RUN | 0.337488 | 0.820626 | 1.728371 | 0.001425 | 0.001204 | 0.001352 |
| mp_transform_sf.test | RUN | 0.143945 | 0.449135 | 0.474862 | 0.001157 | 0.001181 | 0.001261 |
| mp_transform_if.test | RUN | 0.175718 | 1.307518 | 0.714239 | 0.001368 | 0.001213 | 0.001162 |
| mp_transform_if_q.test | RUN | 0.176367 | 1.301897 | 0.725166 | 0.001282 | 0.000817 | 0.001287 |
| mp_filter.test | RUN | 0.155486 | 0.753786 | 0.541487 | 0.001215 | 0.001369 | 0.001344 |
| mp_fill.test | RUN | 0.150515 | 0.568927 | 0.505226 | 0.001282 | 0.001393 | 0.001310 |
| mp_fill_2.test | RUN | 0.023032 | 0.045911 | 0.073669 | 0.000461 | 0.000543 | 0.001209 |
| mp_count.test | RUN | 0.309068 | 1.397252 | 0.793954 | 0.001357 | 0.001007 | 0.001268 |
| mp_count_if.test | RUN | 0.317900 | 1.420843 | 0.866484 | 0.001168 | 0.001345 | 0.001129 |
| mp_count_if_q.test | RUN | 0.155765 | 0.922137 | 0.500346 | 0.001214 | 0.001263 | 0.001274 |
| mp_contains.test | RUN | 0.143357 | 0.549436 | 0.475539 | 0.001115 | 0.001092 | 0.001262 |
| mp_starts_with.test | RUN | 0.145632 | 0.558105 | 0.495003 | 0.001193 | 0.001297 | 0.001209 |
| mp_starts_with_sf.test | RUN | 0.141734 | 0.454910 | 0.470781 | 0.001192 | 0.001249 | 0.001236 |
| mp_repeat.test | RUN | 0.196829 | 2.317378 | 0.910722 | 0.001326 | 0.001241 | 0.001186 |
| mp_repeat_2.test | RUN | 0.022443 | 0.049000 | 0.074201 | 0.000521 | 0.000585 | 0.001289 |
| mp_repeat_3.test | RUN | 0.188113 | 0.290214 | 0.464550 | 0.001397 | 0.001291 | 0.001444 |
| mp_product.test | RUN | 0.167772 | 1.396482 | 0.691735 | 0.001197 | 0.001292 | 0.001453 |
| mp_drop.test | RUN | 0.181219 | 1.750509 | 0.784820 | 0.001202 | 0.001275 | 0.001414 |
| mp_drop_2.test | RUN | 0.020331 | 0.047976 | 0.073838 | 0.000576 | 0.000594 | 0.001331 |
| mp_iota.test | RUN | 0.174778 | 1.449747 | 0.681587 | 0.001501 | 0.001340 | 0.001433 |
| mp_iota_2.test | RUN | 0.185946 | 1.780100 | 0.785067 | 0.001277 | 0.001375 | 0.001360 |
| mp_at.test | RUN | 0.151201 | 0.759671 | 0.526799 | 0.001128 | 0.001345 | 0.001293 |
| mp_at_2.test | RUN | 0.022992 | 0.046533 | 0.072569 | 0.000560 | 0.000596 | 0.001186 |
| mp_at_sf.test | RUN | 0.144499 | 0.463549 | 0.463238 | 0.001204 | 0.001445 | 0.001205 |
| mp_take.test | RUN | 0.242737 | 2.293564 | 0.929328 | 0.001441 | 0.001391 | 0.001366 |
| mp_take_2.test | RUN | 0.022380 | 0.047687 | 0.075089 | 0.000548 | 0.000507 | 0.001276 |
| mp_slice.test | RUN | 0.314569 | 2.325562 | 1.217414 | 0.001483 | 0.001449 | 0.001404 |
| mp_slice_2.test | RUN | 0.022779 | 0.047604 | 0.071985 | 0.000617 | 0.000563 | 0.001341 |
| mp_replace.test | RUN | 0.177473 | 1.163828 | 0.744093 | 0.001202 | 0.001367 | 0.001232 |
| mp_replace_if.test | RUN | 0.168880 | 1.029669 | 0.688106 | 0.001174 | 0.001278 | 0.001165 |
| mp_replace_if_q.test | RUN | 0.167322 | 1.039248 | 0.699724 | 0.001180 | 0.001437 | 0.001398 |
| mp_copy_if.test | RUN | 0.173269 | 1.445766 | 0.661995 | 0.001431 | 0.001203 | 0.001216 |
| mp_copy_if_q.test | RUN | 0.173298 | 1.458245 | 0.662462 | 0.001267 | 0.001502 | 0.001235 |
| mp_remove.test | RUN | 0.168527 | 0.977152 | 0.678147 | 0.001364 | 0.001337 | 0.001367 |
| mp_remove_if.test | RUN | 0.177468 | 1.544390 | 0.693054 | 0.001213 | 0.001281 | 0.001280 |
| mp_remove_if_q.test | RUN | 0.180794 | 1.547534 | 0.699967 | 0.001316 | 0.001412 | 0.001312 |
| mp_partition.test | RUN | 0.178294 | 1.450097 | 0.756085 | 0.001287 | 0.001226 | 0.001201 |
| mp_partition_q.test | RUN | 0.180986 | 1.452520 | 0.756663 | 0.001122 | 0.001379 | 0.001412 |
| mp_sort.test | RUN | 0.169140 | 1.031814 | 0.668333 | 0.001398 | 0.001369 | 0.001259 |
| mp_sort_q.test | RUN | 0.173995 | 1.030245 | 0.662275 | 0.001450 | 0.001259 | 0.001200 |
| mp_find.test | RUN | 0.164463 | 1.107065 | 0.570339 | 0.001273 | 0.001136 | 0.001187 |
| mp_find_if.test | RUN | 0.156578 | 1.012344 | 0.546960 | 0.001254 | 0.001313 | 0.001337 |
| mp_find_if_q.test | RUN | 0.169686 | 1.131041 | 0.653839 | 0.001192 | 0.001371 | 0.001180 |
| mp_reverse.test | RUN | 0.363473 | 3.071617 | 1.310887 | 0.001201 | 0.001507 | 0.001430 |
| mp_fold.test | RUN | 0.630341 | 2.393593 | 3.354690 | 0.001288 | 0.001277 | 0.001422 |
| mp_fold_q.test | RUN | 0.161455 | 1.010535 | 0.616860 | 0.001075 | 0.001244 | 0.001403 |
| mp_fold_q_sf.test | RUN | 0.142653 | 0.465080 | 0.482121 | 0.001267 | 0.001210 | 0.001340 |
| mp_reverse_fold.test | RUN | 0.317543 | 2.251339 | 0.934278 | 0.001458 | 0.001408 | 0.001256 |
| mp_reverse_fold_q.test | RUN | 0.166230 | 1.235467 | 0.651986 | 0.001077 | 0.001331 | 0.001277 |
| mp_unique.test | RUN | 0.163460 | 1.120650 | 0.655618 | 0.001045 | 0.001341 | 0.001378 |
| mp_unique_if.test | RUN | 0.317470 | 2.359791 | 1.052577 | 0.001340 | 0.001285 | 0.001375 |
| mp_unique_if_q.test | RUN | 0.287645 | 2.351380 | 0.839175 | 0.001297 | 0.001469 | 0.001318 |
| mp_all_of.test | RUN | 0.450730 | 1.266144 | 1.082452 | 0.001422 | 0.001308 | 0.001270 |
| mp_all_of_q.test | RUN | 0.143503 | 0.547668 | 0.477695 | 0.001231 | 0.001438 | 0.001338 |
| mp_any_of.test | RUN | 0.445287 | 1.315383 | 1.071615 | 0.001136 | 0.001514 | 0.001312 |
| mp_any_of_q.test | RUN | 0.147647 | 0.548783 | 0.454997 | 0.001432 | 0.001496 | 0.001320 |
| mp_none_of.test | RUN | 0.442315 | 1.290524 | 1.078387 | 0.001234 | 0.001256 | 0.001283 |
| mp_none_of_q.test | RUN | 0.148215 | 0.540654 | 0.470782 | 0.001412 | 0.001422 | 0.001289 |
| mp_replace_at.test | RUN | 0.177909 | 1.131401 | 0.749513 | 0.001284 | 0.001277 | 0.001499 |
| mp_replace_at_c.test | RUN | 0.176217 | 1.147865 | 0.739375 | 0.001479 | 0.001291 | 0.001274 |
| mp_for_each.test | RUN | 0.169279 | 0.736571 | 0.768776 | 0.001220 | 0.001219 | 0.000890 |
| mp_insert.test | RUN | 0.299522 | 2.329902 | 1.077993 | 0.001199 | 0.001230 | 0.001345 |
| mp_insert_2.test | RUN | 0.022526 | 0.046112 | 0.069919 | 0.000513 | 0.000416 | 0.001191 |
| mp_erase.test | RUN | 0.329336 | 2.470154 | 1.248734 | 0.001336 | 0.001255 | 0.001067 |
| mp_erase_2.test | RUN | 0.022422 | 0.046057 | 0.075059 | 0.000450 | 0.000523 | 0.001312 |
| mp_with_index.test | RUN | 0.423239 | 4.944093 | 2.724246 | 0.001885 | 0.001976 | 0.001369 |
| mp_with_index_cx.test | RUN | 0.002800 | 0.015114 | 0.022855 | 0.000574 | 0.000598 | 0.001215 |
| mp_from_sequence.test | RUN | 0.174193 | 1.291465 | 0.693848 | 0.001244 | 0.001412 | 0.001249 |
| mp_from_sequence_2.test | RUN | 0.185840 | 1.489850 | 0.773767 | 0.001156 | 0.001286 | 0.001339 |
| mp_from_sequence_3.test | RUN | 0.154534 | 0.655714 | 0.540194 | 0.001368 | 0.001416 | 0.001111 |
| mp_min_element.test | RUN | 0.151791 | 0.598393 | 0.491709 | 0.001179 | 0.001287 | 0.001547 |
| mp_min_element_2.test | RUN | 0.022963 | 0.048796 | 0.074154 | 0.000590 | 0.000618 | 0.001243 |
| mp_min_element_q.test | RUN | 0.150851 | 0.596522 | 0.494360 | 0.001235 | 0.001325 | 0.001246 |
| mp_min_element_q_2.test | RUN | 0.022403 | 0.047587 | 0.070980 | 0.000529 | 0.000470 | 0.001447 |
| mp_max_element.test | RUN | 0.149895 | 0.593540 | 0.485671 | 0.001314 | 0.001304 | 0.001252 |
| mp_max_element_2.test | RUN | 0.023047 | 0.046512 | 0.073591 | 0.000526 | 0.000545 | 0.001123 |
| mp_max_element_q.test | RUN | 0.151257 | 0.603606 | 0.501864 | 0.001430 | 0.001372 | 0.001391 |
| mp_max_element_q_2.test | RUN | 0.022680 | 0.047838 | 0.069726 | 0.000506 | 0.000612 | 0.001159 |
| mp_nth_element.test | RUN | 0.164788 | 0.859257 | 0.615768 | 0.001330 | 0.001391 | 0.001118 |
| mp_nth_element_q.test | RUN | 0.165102 | 0.835743 | 0.614248 | 0.001262 | 0.001409 | 0.001218 |
| mp_back.test | RUN | 0.162437 | 0.705456 | 0.575012 | 0.001209 | 0.001353 | 0.000983 |
| mp_back_2.test | RUN | 0.022663 | 0.048916 | 0.076923 | 0.000545 | 0.000494 | 0.001106 |
| mp_pop_back.test | RUN | 0.502482 | 4.773142 | 1.252029 | 0.001312 | 0.001258 | 0.001237 |
| mp_pop_back_2.test | RUN | 0.022225 | 0.047443 | 0.071773 | 0.000561 | 0.000673 | 0.001318 |
| mp_flatten.test | RUN | 0.187983 | 1.668210 | 0.816051 | 0.001293 | 0.001375 | 0.001069 |
| mp_rotate_left.test | RUN | 0.186331 | 1.803375 | 0.798850 | 0.001156 | 0.001364 | 0.001287 |
| mp_rotate_right.test | RUN | 0.187512 | 1.782711 | 0.825727 | 0.001550 | 0.001377 | 0.001256 |
| mp_power_set.test | RUN | 0.186412 | 1.714742 | 0.816663 | 0.001224 | 0.001406 | 0.001269 |
| mp_partial_sum.test | RUN | 0.275071 | 2.329032 | 0.933026 | 0.001280 | 0.001432 | 0.001246 |
| mp_iterate.test | RUN | 0.165654 | 0.672043 | 0.645996 | 0.001281 | 0.001422 | 0.001189 |
| mp_pairwise_fold.test | RUN | 0.187012 | 1.580905 | 0.844052 | 0.001161 | 0.001408 | 0.001268 |
| mp_pairwise_fold_q.test | RUN | 0.146869 | 0.456155 | 0.473535 | 0.001389 | 0.001391 | 0.001342 |
| mp_sliding_fold.test | RUN | 0.398657 | 3.055042 | 1.568067 | 0.001360 | 0.001445 | 0.001381 |
| mp_sliding_fold_q.test | RUN | 0.411281 | 3.074799 | 1.562024 | 0.001408 | 0.001435 | 0.001194 |
| mp_intersperse.test | RUN | 0.174283 | 1.129059 | 0.721767 | 0.001260 | 0.001371 | 0.001327 |
| mp_split.test | RUN | 0.280814 | 2.187665 | 1.021270 | 0.001414 | 0.001378 | 0.001129 |
| mp_join.test | RUN | 0.196886 | 1.848417 | 0.903309 | 0.001193 | 0.001606 | 0.001307 |
| integral.test | RUN | 0.151121 | 0.807216 | 0.546800 | 0.001372 | 0.001318 | 0.001260 |
| mp_value.test | RUN | 0.009575 | 0.025684 | 0.037371 | 0.000520 | 0.000556 | 0.001353 |
| mp_identity.test | RUN | 0.148266 | 0.718642 | 0.516825 | 0.001311 | 0.001412 | 0.001216 |
| mp_inherit.test | RUN | 0.141321 | 0.512028 | 0.474387 | 0.001271 | 0.001438 | 0.001341 |
| mp_if.test | RUN | 0.141867 | 0.597555 | 0.477833 | 0.001287 | 0.001228 | 0.001322 |
| mp_if_sf.test | RUN | 0.136315 | 0.437265 | 0.439279 | 0.001248 | 0.001303 | 0.001298 |
| mp_eval_if.test | RUN | 0.147584 | 0.641259 | 0.496564 | 0.001336 | 0.001244 | 0.001355 |
| mp_eval_if_sf.test | RUN | 0.136343 | 0.451084 | 0.438984 | 0.001144 | 0.001203 | 0.001264 |
| mp_valid.test | RUN | 0.138921 | 0.453967 | 0.444774 | 0.001213 | 0.001364 | 0.001288 |
| mp_defer.test | RUN | 0.148375 | 0.785363 | 0.542189 | 0.001398 | 0.001443 | 0.001333 |
| mp_quote.test | RUN | 0.146697 | 0.786741 | 0.561729 | 0.001466 | 0.001396 | 0.001416 |
| mp_invoke_q.test | RUN | 0.162797 | 1.038830 | 0.619107 | 0.001301 | 0.001462 | 0.001272 |
| mp_invoke_q_sf.test | RUN | 0.137229 | 0.449056 | 0.444575 | 0.001144 | 0.001292 | 0.001413 |
| mp_quote_trait.test | RUN | 0.151763 | 0.864764 | 0.541417 | 0.001240 | 0.001234 | 0.001401 |
| mp_cond.test | RUN | 0.140262 | 0.523782 | 0.472313 | 0.001183 | 0.001442 | 0.001120 |
| mp_cond_sf.test | RUN | 0.136556 | 0.449476 | 0.442643 | 0.001292 | 0.001322 | 0.001233 |
| mp_not_fn.test | RUN | 0.134853 | 0.446386 | 0.437515 | 0.001162 | 0.001436 | 0.001250 |
| mp_eval_if_not.test | RUN | 0.147972 | 0.638261 | 0.491512 | 0.001253 | 0.001560 | 0.000965 |
| mp_eval_or.test | RUN | 0.137354 | 0.343159 | 0.454876 | 0.001296 | 0.001403 | 0.001302 |
| mp_compose.test | RUN | 0.154100 | 1.057133 | 0.591600 | 0.001494 | 0.001233 | 0.001273 |
| mp_valid_and_true.test | RUN | 0.138840 | 0.538240 | 0.466809 | 0.001224 | 0.001424 | 0.001084 |
| mp_compose_sf.test | COMPILE | 0.033075 | 0.061156 | 0.106293 | — | — | — |
| integer_sequence.test | RUN | 0.165848 | 1.054977 | 0.677884 | 0.001149 | 0.001334 | 0.001097 |
| tuple_for_each.test | RUN | 0.140259 | 0.374091 | 0.485145 | 0.001195 | 0.001331 | 0.001041 |
| tuple_for_each_cx.test | COMPILE | 0.025704 | 0.055439 | 0.082699 | — | — | — |
| tuple_apply.test | RUN | 0.142310 | 0.378162 | 0.474468 | 0.001311 | 0.001434 | 0.001241 |
| tuple_apply_cx.test | COMPILE | 0.037213 | 0.076672 | 0.112084 | — | — | — |
| construct_from_tuple.test | RUN | 0.142503 | 0.406834 | 0.482397 | 0.001381 | 0.001156 | 0.001219 |
| construct_from_tuple_cx.test | COMPILE | 0.038262 | 0.076037 | 0.108910 | — | — | — |
| tuple_transform.test | RUN | 0.226117 | 0.835098 | 0.947450 | 0.001374 | 0.001183 | 0.001132 |
| tuple_transform_2.test | RUN | 0.198441 | 0.610347 | 0.838887 | 0.001526 | 0.001319 | 0.001191 |
| tuple_transform_cx.test | COMPILE | 0.031312 | 0.073237 | 0.110053 | — | — | — |
| mp_set_contains.test | RUN | 0.141228 | 0.542636 | 0.472935 | 0.001261 | 0.001395 | 0.001161 |
| mp_set_push_back.test | RUN | 0.185371 | 1.710183 | 0.833063 | 0.001417 | 0.001501 | 0.001401 |
| mp_set_push_front.test | RUN | 0.265910 | 2.072600 | 0.948931 | 0.001256 | 0.001328 | 0.001126 |
| mp_is_set.test | RUN | 0.144602 | 0.543142 | 0.484089 | 0.001340 | 0.001419 | 0.001298 |
| mp_set_union.test | RUN | 0.179821 | 1.454506 | 0.785051 | 0.001164 | 0.001392 | 0.001363 |
| mp_set_union_sf.test | RUN | 0.138767 | 0.437158 | 0.436839 | 0.001347 | 0.001259 | 0.001411 |
| mp_set_difference.test | RUN | 0.167101 | 1.135788 | 0.677305 | 0.001498 | 0.001197 | 0.001417 |
| mp_set_difference_sf.test | RUN | 0.137542 | 0.431854 | 0.452065 | 0.001192 | 0.001490 | 0.001286 |
| mp_set_intersection.test | RUN | 0.163280 | 1.129733 | 0.648154 | 0.001230 | 0.001380 | 0.001232 |
| mp_set_intersection_sf.test | RUN | 0.139231 | 0.435435 | 0.445933 | 0.001111 | 0.001366 | 0.001246 |
| mp_all.test | RUN | 0.141737 | 0.531281 | 0.475160 | 0.001480 | 0.001402 | 0.001303 |
| mp_all_2.test | RUN | 0.454862 | 1.178605 | 1.074425 | 0.001301 | 0.001436 | 0.001255 |
| mp_and.test | RUN | 0.145597 | 0.543572 | 0.468258 | 0.001155 | 0.001321 | 0.001384 |
| mp_any.test | RUN | 0.140558 | 0.550521 | 0.488240 | 0.001287 | 0.001485 | 0.001459 |
| mp_any_2.test | RUN | 0.453750 | 1.188757 | 1.039756 | 0.001230 | 0.001297 | 0.001539 |
| mp_or.test | RUN | 0.137916 | 0.554731 | 0.487373 | 0.001320 | 0.001558 | 0.001331 |
| mp_same.test | RUN | 0.300313 | 0.927279 | 0.757424 | 0.001498 | 0.001223 | 0.001135 |
| mp_plus.test | RUN | 0.151948 | 0.645150 | 0.523822 | 0.001316 | 0.001354 | 0.001182 |
| mp_less.test | RUN | 0.144050 | 0.534635 | 0.465052 | 0.001352 | 0.001250 | 0.001301 |
| mp_min.test | RUN | 0.142337 | 0.497238 | 0.470986 | 0.001518 | 0.001496 | 0.001348 |
| mp_max.test | RUN | 0.142646 | 0.550933 | 0.479928 | 0.001293 | 0.001414 | 0.001117 |
| mp_similar.test | RUN | 0.140275 | 0.536585 | 0.474746 | 0.001204 | 0.001302 | 0.001114 |
| mp_map_find.test | RUN | 0.168310 | 1.011419 | 0.636968 | 0.001439 | 0.001543 | 0.001344 |
| mp_map_find_2.test | RUN | 0.154026 | 0.381458 | 0.536185 | 0.001348 | 0.001461 | 0.001231 |
| mp_map_find_3.test | RUN | 0.154792 | 0.376912 | 0.541192 | 0.001446 | 0.001154 | 0.001195 |
| mp_map_find_4.test | RUN | 0.145936 | 0.354353 | 0.491418 | 0.001232 | 0.001186 | 0.001132 |
| mp_map_contains.test | RUN | 0.151004 | 0.550107 | 0.490098 | 0.001441 | 0.001425 | 0.001361 |
| mp_map_insert.test | RUN | 0.192351 | 1.906361 | 0.903022 | 0.001504 | 0.001460 | 0.001292 |
| mp_map_replace.test | RUN | 0.286724 | 2.196026 | 1.040580 | 0.001285 | 0.001540 | 0.001240 |
| mp_map_erase.test | RUN | 0.187975 | 1.606511 | 0.856703 | 0.001215 | 0.001352 | 0.001338 |
| mp_map_update.test | RUN | 0.164815 | 1.030255 | 0.663787 | 0.001180 | 0.001334 | 0.001291 |
| mp_map_update_q.test | RUN | 0.164977 | 1.034779 | 0.658073 | 0.001260 | 0.001308 | 0.001044 |
| mp_map_keys.test | RUN | 0.163140 | 0.924809 | 0.638239 | 0.001225 | 0.001412 | 0.001134 |
| mp_is_map.test | RUN | 0.155757 | 0.558800 | 0.508047 | 0.001321 | 0.001069 | 0.001207 |
| mp_bind.test | RUN | 0.185757 | 1.701890 | 0.774827 | 0.001386 | 0.001276 | 0.001203 |
| mp_bind_q.test | RUN | 0.163436 | 1.033475 | 0.608734 | 0.001330 | 0.001313 | 0.000903 |
| mp_bind_front.test | RUN | 0.161940 | 1.154486 | 0.593395 | 0.001270 | 0.001226 | 0.001149 |
| mp_bind_back.test | RUN | 0.165149 | 1.151559 | 0.594014 | 0.001290 | 0.001480 | 0.001111 |
| mp_lambda.test | RUN | 0.419748 | 3.434488 | 1.640715 | 0.001520 | 0.001054 | 0.001123 |
| mpl.test | RUN | 0.337220 | 0.883979 | 1.288154 | 0.001233 | 0.001349 | 0.001329 |
| mpl_list.test | RUN | 0.178745 | 0.665259 | 0.592348 | 0.001195 | 0.001280 | 0.001176 |
| mpl_tuple.test | RUN | 0.179896 | 0.668322 | 0.574310 | 0.001236 | 0.001154 | 0.001212 |
| version.test | RUN | 0.092634 | 0.235635 | 0.300894 | 0.001207 | 0.001296 | 0.001495 |
| mp11_version.test | RUN | 0.111830 | 0.271064 | 0.356127 | 0.001233 | 0.001240 | 0.001134 |
| list_version.test | RUN | 0.093436 | 0.245357 | 0.306302 | 0.001244 | 0.001350 | 0.001374 |
| algorithm_version.test | RUN | 0.105583 | 0.259988 | 0.328187 | 0.001327 | 0.001322 | 0.001232 |
| integral_version.test | RUN | 0.091995 | 0.236224 | 0.294067 | 0.001558 | 0.001243 | 0.001243 |
| utility_version.test | RUN | 0.093963 | 0.238873 | 0.297343 | 0.001349 | 0.001186 | 0.001169 |
| function_version.test | RUN | 0.093640 | 0.243340 | 0.307977 | 0.001383 | 0.001403 | 0.001567 |
| map_version.test | RUN | 0.109287 | 0.253456 | 0.329438 | 0.001384 | 0.001400 | 0.001211 |
| set_version.test | RUN | 0.098816 | 0.246523 | 0.304719 | 0.001597 | 0.001279 | 0.001116 |
| bind_version.test | RUN | 0.104342 | 0.256976 | 0.326211 | 0.001252 | 0.001364 | 0.001396 |
| integer_sequence_version.test | RUN | 0.090787 | 0.232672 | 0.294950 | 0.001363 | 0.001055 | 0.000888 |
| tuple_version.test | RUN | 0.104703 | 0.261084 | 0.222390 | 0.000958 | 0.001398 | 0.000937 |
| mpl_version.test | RUN | 0.075732 | 0.192166 | 0.334161 | 0.000879 | 0.000961 | 0.000961 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.004×, 0.999× | 0.991× |
| clang | 1.095× | 1.090×, 1.100× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000724s | 0.000747s | 0.000741s | byte equality observed |
| bind_version.test | 10 | 0.000725s | 0.000728s | 0.000717s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000731s | 0.000738s | 0.000739s | byte equality observed |
| function_version.test | 10 | 0.000732s | 0.000749s | 0.000755s | byte equality observed |
| integer_sequence.test | 10 | 0.000726s | 0.000754s | 0.000751s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000738s | 0.000740s | 0.000757s | byte equality observed |
| integral.test | 10 | 0.000746s | 0.000760s | 0.000744s | byte equality observed |
| integral_version.test | 10 | 0.000740s | 0.000731s | 0.000762s | byte equality observed |
| list_version.test | 10 | 0.000741s | 0.000748s | 0.000745s | byte equality observed |
| map_version.test | 10 | 0.000740s | 0.000745s | 0.000802s | byte equality observed |
| mp11_version.test | 10 | 0.000741s | 0.000752s | 0.000825s | byte equality observed |
| mp_all.test | 10 | 0.000723s | 0.000758s | 0.000811s | byte equality observed |
| mp_all_2.test | 10 | 0.000739s | 0.000749s | 0.000856s | byte equality observed |
| mp_all_of.test | 10 | 0.000751s | 0.000761s | 0.000829s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000736s | 0.000747s | 0.000848s | byte equality observed |
| mp_and.test | 10 | 0.000749s | 0.000750s | 0.000842s | byte equality observed |
| mp_any.test | 10 | 0.000756s | 0.000760s | 0.000844s | byte equality observed |
| mp_any_2.test | 10 | 0.000746s | 0.000745s | 0.000817s | byte equality observed |
| mp_any_of.test | 10 | 0.000757s | 0.000748s | 0.000837s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000741s | 0.000751s | 0.000847s | byte equality observed |
| mp_append.test | 10 | 0.000759s | 0.000748s | 0.000831s | byte equality observed |
| mp_append_2.test | 10 | 0.000763s | 0.000754s | 0.000816s | byte equality observed |
| mp_append_3.test | 10 | 0.000361s | 0.000352s | 0.000798s | byte equality observed |
| mp_append_sf.test | 10 | 0.000759s | 0.000752s | 0.000793s | byte equality observed |
| mp_apply_q.test | 10 | 0.000751s | 0.000758s | 0.000808s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000748s | 0.000764s | 0.000802s | byte equality observed |
| mp_assign.test | 10 | 0.000758s | 0.000756s | 0.000820s | byte equality observed |
| mp_assign_2.test | 10 | 0.000361s | 0.000347s | 0.000805s | byte equality observed |
| mp_at.test | 10 | 0.000790s | 0.000766s | 0.000804s | byte equality observed |
| mp_at_2.test | 10 | 0.000373s | 0.000356s | 0.000826s | byte equality observed |
| mp_at_sf.test | 10 | 0.000767s | 0.000783s | 0.000799s | byte equality observed |
| mp_back.test | 10 | 0.000783s | 0.000801s | 0.000841s | byte equality observed |
| mp_back_2.test | 10 | 0.000375s | 0.000376s | 0.000795s | byte equality observed |
| mp_bind.test | 10 | 0.000812s | 0.000835s | 0.000793s | byte equality observed |
| mp_bind_back.test | 10 | 0.000789s | 0.000816s | 0.000831s | byte equality observed |
| mp_bind_front.test | 10 | 0.000821s | 0.000845s | 0.000819s | byte equality observed |
| mp_bind_q.test | 10 | 0.000827s | 0.000842s | 0.000831s | byte equality observed |
| mp_clear.test | 10 | 0.000810s | 0.000828s | 0.000818s | byte equality observed |
| mp_clear_2.test | 10 | 0.000366s | 0.000363s | 0.000792s | byte equality observed |
| mp_compose.test | 10 | 0.000801s | 0.000814s | 0.000782s | byte equality observed |
| mp_cond.test | 10 | 0.000789s | 0.000816s | 0.000780s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000818s | 0.000804s | 0.000804s | byte equality observed |
| mp_contains.test | 10 | 0.000820s | 0.000801s | 0.000808s | byte equality observed |
| mp_copy_if.test | 10 | 0.000804s | 0.000823s | 0.000806s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000829s | 0.000812s | 0.000785s | byte equality observed |
| mp_count.test | 10 | 0.000819s | 0.000822s | 0.000807s | byte equality observed |
| mp_count_if.test | 10 | 0.000812s | 0.000835s | 0.000797s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000844s | 0.000809s | 0.000845s | byte equality observed |
| mp_defer.test | 10 | 0.000835s | 0.000833s | 0.000862s | byte equality observed |
| mp_drop.test | 10 | 0.000812s | 0.000821s | 0.000829s | byte equality observed |
| mp_drop_2.test | 10 | 0.000380s | 0.000372s | 0.000785s | byte equality observed |
| mp_empty.test | 10 | 0.000799s | 0.000801s | 0.000784s | byte equality observed |
| mp_empty_2.test | 10 | 0.000376s | 0.000367s | 0.000778s | byte equality observed |
| mp_erase.test | 10 | 0.000829s | 0.000824s | 0.000784s | byte equality observed |
| mp_erase_2.test | 10 | 0.000372s | 0.000372s | 0.000780s | byte equality observed |
| mp_eval_if.test | 10 | 0.000806s | 0.000806s | 0.000809s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000827s | 0.000800s | 0.000838s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000821s | 0.000806s | 0.000794s | byte equality observed |
| mp_eval_or.test | 10 | 0.000814s | 0.000789s | 0.000821s | byte equality observed |
| mp_fill.test | 10 | 0.000808s | 0.000799s | 0.000784s | byte equality observed |
| mp_fill_2.test | 10 | 0.000380s | 0.000378s | 0.000775s | byte equality observed |
| mp_filter.test | 10 | 0.000828s | 0.000796s | 0.000808s | byte equality observed |
| mp_find.test | 10 | 0.000823s | 0.000795s | 0.000782s | byte equality observed |
| mp_find_if.test | 10 | 0.000807s | 0.000801s | 0.000805s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000831s | 0.000824s | 0.000792s | byte equality observed |
| mp_flatten.test | 10 | 0.000793s | 0.000798s | 0.000816s | byte equality observed |
| mp_fold.test | 10 | 0.000841s | 0.000834s | 0.000807s | byte equality observed |
| mp_fold_q.test | 10 | 0.000816s | 0.000818s | 0.000789s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000832s | 0.000829s | 0.000816s | byte equality observed |
| mp_for_each.test | 10 | 0.000850s | 0.000820s | 0.000810s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000827s | 0.000830s | 0.000806s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000831s | 0.000807s | 0.000823s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000816s | 0.000824s | 0.000830s | byte equality observed |
| mp_front.test | 10 | 0.000801s | 0.000820s | 0.000839s | byte equality observed |
| mp_front_2.test | 10 | 0.000382s | 0.000371s | 0.000792s | byte equality observed |
| mp_identity.test | 10 | 0.000811s | 0.000831s | 0.000832s | byte equality observed |
| mp_if.test | 10 | 0.000824s | 0.000821s | 0.000834s | byte equality observed |
| mp_if_sf.test | 10 | 0.000820s | 0.000820s | 0.000840s | byte equality observed |
| mp_inherit.test | 10 | 0.000797s | 0.000801s | 0.000828s | byte equality observed |
| mp_insert.test | 10 | 0.000826s | 0.000806s | 0.000812s | byte equality observed |
| mp_insert_2.test | 10 | 0.000377s | 0.000374s | 0.000787s | byte equality observed |
| mp_intersperse.test | 10 | 0.000803s | 0.000826s | 0.000805s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000809s | 0.000779s | 0.000795s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000831s | 0.000813s | 0.000818s | byte equality observed |
| mp_iota.test | 10 | 0.000824s | 0.000813s | 0.000804s | byte equality observed |
| mp_iota_2.test | 10 | 0.000820s | 0.000837s | 0.000826s | byte equality observed |
| mp_is_list.test | 10 | 0.000812s | 0.000817s | 0.000828s | byte equality observed |
| mp_is_map.test | 10 | 0.000814s | 0.000846s | 0.000802s | byte equality observed |
| mp_is_set.test | 10 | 0.000830s | 0.000857s | 0.000816s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000819s | 0.000817s | 0.000809s | byte equality observed |
| mp_iterate.test | 10 | 0.000829s | 0.000828s | 0.000814s | byte equality observed |
| mp_join.test | 8 | 0.000802s | 0.000851s | 0.000807s | byte equality observed |
| mp_lambda.test | 10 | 0.000821s | 0.000846s | 0.000830s | byte equality observed |
| mp_less.test | 10 | 0.000797s | 0.000821s | 0.000821s | byte equality observed |
| mp_list_c.test | 10 | 0.000798s | 0.000791s | 0.000798s | byte equality observed |
| mp_list_v.test | 10 | 0.000376s | 0.000371s | 0.000821s | byte equality observed |
| mp_map_contains.test | 10 | 0.000809s | 0.000795s | 0.000806s | byte equality observed |
| mp_map_erase.test | 10 | 0.000806s | 0.000816s | 0.000817s | byte equality observed |
| mp_map_find.test | 10 | 0.000817s | 0.000809s | 0.000812s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000814s | 0.000810s | 0.000797s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000803s | 0.000787s | 0.000807s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000810s | 0.000809s | 0.000809s | byte equality observed |
| mp_map_insert.test | 10 | 0.000785s | 0.000804s | 0.000815s | byte equality observed |
| mp_map_keys.test | 10 | 0.000807s | 0.000809s | 0.000824s | byte equality observed |
| mp_map_replace.test | 10 | 0.000813s | 0.000801s | 0.000829s | byte equality observed |
| mp_map_update.test | 10 | 0.000818s | 0.000792s | 0.000816s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000833s | 0.000807s | 0.000816s | byte equality observed |
| mp_max.test | 10 | 0.000812s | 0.000824s | 0.000772s | byte equality observed |
| mp_max_element.test | 10 | 0.000810s | 0.000802s | 0.000797s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000378s | 0.000376s | 0.000788s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000821s | 0.000817s | 0.000804s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000371s | 0.000375s | 0.000797s | byte equality observed |
| mp_min.test | 10 | 0.000831s | 0.000818s | 0.000797s | byte equality observed |
| mp_min_element.test | 10 | 0.000845s | 0.000798s | 0.000821s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000370s | 0.000369s | 0.000793s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000808s | 0.000804s | 0.000781s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000371s | 0.000379s | 0.000794s | byte equality observed |
| mp_none_of.test | 10 | 0.000801s | 0.000821s | 0.000800s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000798s | 0.000825s | 0.000807s | byte equality observed |
| mp_not_fn.test | 10 | 0.000807s | 0.000822s | 0.000837s | byte equality observed |
| mp_nth_element.test | 10 | 0.000801s | 0.000793s | 0.000821s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000813s | 0.000807s | 0.000833s | byte equality observed |
| mp_or.test | 10 | 0.000824s | 0.000863s | 0.000838s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000804s | 0.000845s | 0.000823s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000809s | 0.000820s | 0.000845s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000817s | 0.000840s | 0.000820s | byte equality observed |
| mp_partition.test | 10 | 0.000815s | 0.000824s | 0.000808s | byte equality observed |
| mp_partition_q.test | 10 | 0.000840s | 0.000832s | 0.000818s | byte equality observed |
| mp_plus.test | 10 | 0.000818s | 0.000841s | 0.000808s | byte equality observed |
| mp_pop_back.test | 10 | 0.000828s | 0.000809s | 0.000817s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000373s | 0.000379s | 0.000786s | byte equality observed |
| mp_pop_front.test | 10 | 0.000809s | 0.000810s | 0.000800s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000376s | 0.000367s | 0.000781s | byte equality observed |
| mp_power_set.test | 10 | 0.000808s | 0.000811s | 0.000794s | byte equality observed |
| mp_product.test | 10 | 0.000794s | 0.000806s | 0.000779s | byte equality observed |
| mp_push_back.test | 10 | 0.000816s | 0.000810s | 0.000798s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000373s | 0.000372s | 0.000810s | byte equality observed |
| mp_push_front.test | 10 | 0.000801s | 0.000805s | 0.000794s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000378s | 0.000377s | 0.000789s | byte equality observed |
| mp_quote.test | 10 | 0.000800s | 0.000806s | 0.000813s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000809s | 0.000823s | 0.000811s | byte equality observed |
| mp_remove.test | 10 | 0.000816s | 0.000825s | 0.000801s | byte equality observed |
| mp_remove_if.test | 10 | 0.000809s | 0.000835s | 0.000817s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000826s | 0.000837s | 0.000808s | byte equality observed |
| mp_rename.test | 10 | 0.000826s | 0.000849s | 0.000805s | byte equality observed |
| mp_rename_2.test | 10 | 0.000375s | 0.000371s | 0.000770s | byte equality observed |
| mp_rename_v.test | 10 | 0.000369s | 0.000365s | 0.000769s | byte equality observed |
| mp_repeat.test | 10 | 0.000815s | 0.000821s | 0.000825s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000381s | 0.000368s | 0.000799s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000801s | 0.000825s | 0.000838s | byte equality observed |
| mp_replace.test | 10 | 0.000801s | 0.000821s | 0.000813s | byte equality observed |
| mp_replace_at.test | 10 | 0.000828s | 0.000827s | 0.000810s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000808s | 0.000834s | 0.000827s | byte equality observed |
| mp_replace_front.test | 10 | 0.000803s | 0.000817s | 0.000849s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000379s | 0.000372s | 0.000793s | byte equality observed |
| mp_replace_if.test | 10 | 0.000812s | 0.000793s | 0.000795s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000794s | 0.000776s | 0.000814s | byte equality observed |
| mp_replace_second.test | 10 | 0.000817s | 0.000795s | 0.000819s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000374s | 0.000373s | 0.000838s | byte equality observed |
| mp_replace_third.test | 10 | 0.000806s | 0.000801s | 0.000808s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000377s | 0.000368s | 0.000806s | byte equality observed |
| mp_reverse.test | 10 | 0.000816s | 0.000807s | 0.000818s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000828s | 0.000806s | 0.000813s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000814s | 0.000813s | 0.000779s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000825s | 0.000809s | 0.000810s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000799s | 0.000831s | 0.000798s | byte equality observed |
| mp_same.test | 10 | 0.000808s | 0.000817s | 0.000806s | byte equality observed |
| mp_second.test | 10 | 0.000802s | 0.000811s | 0.000799s | byte equality observed |
| mp_second_2.test | 10 | 0.000376s | 0.000371s | 0.000790s | byte equality observed |
| mp_set_contains.test | 10 | 0.000812s | 0.000800s | 0.000808s | byte equality observed |
| mp_set_difference.test | 10 | 0.000794s | 0.000821s | 0.000819s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000827s | 0.000800s | 0.000827s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000820s | 0.000824s | 0.000819s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000838s | 0.000837s | 0.000834s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000826s | 0.000827s | 0.000834s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000818s | 0.000842s | 0.000819s | byte equality observed |
| mp_set_union.test | 10 | 0.000803s | 0.000836s | 0.000807s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000808s | 0.000814s | 0.000821s | byte equality observed |
| mp_similar.test | 10 | 0.000812s | 0.000782s | 0.000808s | byte equality observed |
| mp_size.test | 10 | 0.000803s | 0.000831s | 0.000804s | byte equality observed |
| mp_size_2.test | 10 | 0.000376s | 0.000376s | 0.000801s | byte equality observed |
| mp_slice.test | 6 | 0.000832s | 0.000847s | 0.000812s | byte equality observed |
| mp_slice_2.test | 10 | 0.000370s | 0.000371s | 0.000820s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000808s | 0.000833s | 0.000816s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000835s | 0.000846s | 0.000830s | byte equality observed |
| mp_sort.test | 10 | 0.000792s | 0.000822s | 0.000865s | byte equality observed |
| mp_sort_q.test | 10 | 0.000805s | 0.000786s | 0.000793s | byte equality observed |
| mp_split.test | 10 | 0.000828s | 0.000815s | 0.000813s | byte equality observed |
| mp_starts_with.test | 10 | 0.000818s | 0.000819s | 0.000807s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000811s | 0.000787s | 0.000784s | byte equality observed |
| mp_take.test | 10 | 0.000798s | 0.000808s | 0.000809s | byte equality observed |
| mp_take_2.test | 10 | 0.000370s | 0.000380s | 0.000814s | byte equality observed |
| mp_third.test | 10 | 0.000797s | 0.000794s | 0.000811s | byte equality observed |
| mp_third_2.test | 10 | 0.000383s | 0.000374s | 0.000784s | byte equality observed |
| mp_transform.test | 10 | 0.000809s | 0.000828s | 0.000793s | byte equality observed |
| mp_transform_2.test | 10 | 0.000774s | 0.000805s | 0.000784s | byte equality observed |
| mp_transform_front.test | 10 | 0.000805s | 0.000798s | 0.000802s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000377s | 0.000367s | 0.000793s | byte equality observed |
| mp_transform_if.test | 10 | 0.000815s | 0.000793s | 0.000789s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000801s | 0.000820s | 0.000794s | byte equality observed |
| mp_transform_q.test | 10 | 0.000826s | 0.000797s | 0.000842s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000825s | 0.000807s | 0.000828s | byte equality observed |
| mp_transform_second.test | 10 | 0.000797s | 0.000821s | 0.000799s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000378s | 0.000377s | 0.000784s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000798s | 0.000821s | 0.000783s | byte equality observed |
| mp_transform_third.test | 10 | 0.000812s | 0.000813s | 0.000813s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000373s | 0.000373s | 0.000811s | byte equality observed |
| mp_unique.test | 10 | 0.000805s | 0.000800s | 0.000807s | byte equality observed |
| mp_unique_if.test | 10 | 0.000849s | 0.000825s | 0.000824s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000815s | 0.000826s | 0.000838s | byte equality observed |
| mp_valid.test | 10 | 0.000814s | 0.000834s | 0.000786s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000830s | 0.000792s | 0.000813s | byte equality observed |
| mp_value.test | 10 | 0.000369s | 0.000375s | 0.000801s | byte equality observed |
| mp_with_index.test | 10 | 0.001144s | 0.001092s | 0.001021s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000366s | 0.000366s | 0.000782s | byte equality observed |
| mpl.test | 10 | 0.000825s | 0.000799s | 0.000826s | byte equality observed |
| mpl_list.test | 10 | 0.000823s | 0.000828s | 0.000839s | byte equality observed |
| mpl_tuple.test | 10 | 0.000817s | 0.000801s | 0.000809s | byte equality observed |
| mpl_version.test | 10 | 0.000821s | 0.000810s | 0.000784s | byte equality observed |
| set_version.test | 10 | 0.000821s | 0.000783s | 0.000792s | byte equality observed |
| tuple_apply.test | 10 | 0.000827s | 0.000813s | 0.000794s | byte equality observed |
| tuple_for_each.test | 10 | 0.000816s | 0.000800s | 0.000839s | byte equality observed |
| tuple_transform.test | 10 | 0.000806s | 0.000809s | 0.000829s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000817s | 0.000795s | 0.000815s | byte equality observed |
| tuple_version.test | 10 | 0.000820s | 0.000835s | 0.000826s | byte equality observed |
| utility_version.test | 10 | 0.000823s | 0.000812s | 0.000827s | byte equality observed |
| version.test | 10 | 0.000814s | 0.000824s | 0.000832s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
