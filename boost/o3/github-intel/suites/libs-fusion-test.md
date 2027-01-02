# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.293636 | 0.645970 | 0.830462 | 0.001198 | 0.001185 | 0.001320 |
| any.test | RUN | 0.279089 | 0.606135 | 0.788445 | 0.001319 | 0.001279 | 0.001393 |
| clear.test | RUN | 0.208525 | 0.573662 | 0.646069 | 0.001468 | 0.001441 | 0.001295 |
| copy.test | RUN | 0.176299 | 0.420358 | 0.528549 | 0.001330 | 0.001473 | 0.001216 |
| count.test | RUN | 0.198697 | 0.468098 | 0.584004 | 0.001474 | 0.001367 | 0.001340 |
| count_if.test | RUN | 0.182157 | 0.429807 | 0.536623 | 0.001311 | 0.001435 | 0.001139 |
| erase.test | RUN | 0.266557 | 0.787526 | 0.871284 | 0.001423 | 0.001414 | 0.001239 |
| erase_key.test | RUN | 0.259526 | 0.771669 | 0.829831 | 0.001208 | 0.001277 | 0.001292 |
| filter.test | RUN | 0.234778 | 0.640952 | 0.748884 | 0.001565 | 0.001424 | 0.001502 |
| filter_if.test | RUN | 0.263698 | 0.759844 | 0.878840 | 0.001393 | 0.001161 | 0.001344 |
| find.test | RUN | 0.225587 | 0.508762 | 0.665830 | 0.001284 | 0.001389 | 0.001297 |
| find_if.test | RUN | 0.212944 | 0.480976 | 0.610855 | 0.001434 | 0.001155 | 0.001471 |
| fold.test | RUN | 0.233986 | 0.590391 | 0.760368 | 0.001595 | 0.001561 | 0.001413 |
| for_each.test | RUN | 0.207324 | 0.541541 | 0.653165 | 0.001322 | 0.001393 | 0.001335 |
| insert.test | RUN | 0.311372 | 0.965994 | 1.082767 | 0.001427 | 0.001399 | 0.001345 |
| insert_range.test | RUN | 0.310387 | 0.972695 | 1.080907 | 0.001212 | 0.001322 | 0.001144 |
| iter_fold.test | RUN | 0.352753 | 0.905377 | 1.276164 | 0.001474 | 0.001485 | 0.001487 |
| move.test | RUN | 0.179685 | 0.433038 | 0.550772 | 0.001274 | 0.001308 | 0.001341 |
| none.test | RUN | 0.282626 | 0.614312 | 0.799701 | 0.001169 | 0.001311 | 0.001137 |
| pop_back.test | RUN | 0.289652 | 0.845220 | 0.978417 | 0.001266 | 0.001576 | 0.001404 |
| pop_front.test | RUN | 0.237140 | 0.685088 | 0.753282 | 0.001358 | 0.001319 | 0.001406 |
| push_back.test | RUN | 0.302481 | 0.975732 | 1.052166 | 0.001266 | 0.001623 | 0.001409 |
| push_front.test | RUN | 0.271930 | 0.813509 | 0.885660 | 0.001554 | 0.001460 | 0.001286 |
| remove.test | RUN | 0.296527 | 0.942534 | 1.058220 | 0.001265 | 0.001241 | 0.001242 |
| remove_if.test | RUN | 0.264232 | 0.761191 | 0.911193 | 0.001344 | 0.001453 | 0.001529 |
| replace.test | RUN | 0.252210 | 0.741076 | 0.833829 | 0.001457 | 0.001529 | 0.001347 |
| replace_if.test | RUN | 0.249065 | 0.735565 | 0.822207 | 0.001468 | 0.001566 | 0.001380 |
| reverse_fold.test | RUN | 0.392357 | 1.028554 | 1.384653 | 0.001429 | 0.001382 | 0.001471 |
| reverse_iter_fold.test | RUN | 0.391518 | 1.075114 | 1.441731 | 0.001265 | 0.001392 | 0.001178 |
| reverse.test | RUN | 0.252750 | 0.766773 | 0.838581 | 0.001455 | 0.001361 | 0.001189 |
| segmented_for_each.test | RUN | 0.426721 | 1.434675 | 1.725444 | 0.001644 | 0.001266 | 0.001381 |
| segmented_find.test | RUN | 0.274572 | 0.748353 | 0.960341 | 0.001249 | 0.001408 | 0.001198 |
| segmented_find_if.test | RUN | 0.265796 | 0.766173 | 0.938488 | 0.001123 | 0.001508 | 0.000947 |
| segmented_fold.test | RUN | 0.339729 | 0.991574 | 1.221189 | 0.001416 | 0.001474 | 0.001328 |
| transform.test | RUN | 0.263808 | 0.796749 | 0.885215 | 0.001294 | 0.001547 | 0.001456 |
| join.test | RUN | 0.196702 | 0.483300 | 0.623756 | 0.001505 | 0.001326 | 0.001338 |
| zip.test | RUN | 0.334761 | 0.897605 | 1.189452 | 0.001467 | 0.001333 | 0.001241 |
| zip2.test | RUN | 0.334791 | 0.881247 | 1.129923 | 0.001240 | 0.001537 | 0.001187 |
| zip_ignore.test | RUN | 0.250808 | 0.597618 | 0.748528 | 0.001353 | 0.001299 | 0.001184 |
| flatten.test | RUN | 0.232520 | 0.681264 | 0.775358 | 0.001345 | 0.001559 | 0.001358 |
| ticket-5490.test | COMPILE | 0.123904 | 0.281622 | 0.339665 | — | — | — |
| as_deque.test | RUN | 0.236165 | 0.639553 | 0.802023 | 0.001307 | 0.001587 | 0.001404 |
| as_list.test | RUN | 0.272573 | 0.790839 | 0.873666 | 0.001471 | 0.001227 | 0.001340 |
| as_map.test | RUN | 0.264539 | 0.763905 | 0.874425 | 0.001307 | 0.001464 | 0.001321 |
| as_map_assoc.test | RUN | 0.260041 | 0.717129 | 0.835770 | 0.001155 | 0.001420 | 0.001277 |
| as_set.test | RUN | 0.304226 | 0.919552 | 1.026842 | 0.001301 | 0.001286 | 0.001220 |
| as_vector.test | RUN | 0.270303 | 0.806044 | 0.907353 | 0.001273 | 0.001181 | 0.001420 |
| boost_tuple.test | RUN | 0.273638 | 0.797006 | 0.882018 | 0.001371 | 0.001160 | 0.001222 |
| boost_tuple_iterator.test | RUN | 0.180405 | 0.462031 | 0.535626 | 0.001310 | 0.001340 | 0.001187 |
| cons.test | RUN | 0.347764 | 0.902791 | 1.067154 | 0.001384 | 0.001460 | 0.001404 |
| convert_boost_tuple.test | RUN | 0.216985 | 0.693109 | 0.692698 | 0.000974 | 0.001361 | 0.001337 |
| convert_deque.test | RUN | 0.215227 | 0.685986 | 0.689970 | 0.001183 | 0.001291 | 0.001165 |
| convert_list.test | RUN | 0.215813 | 0.689905 | 0.697690 | 0.001304 | 0.001354 | 0.001183 |
| convert_std_pair.test | RUN | 0.226664 | 0.693268 | 0.712697 | 0.001292 | 0.001566 | 0.001210 |
| convert_std_tuple.test | RUN | 0.215890 | 0.659398 | 0.692866 | 0.001436 | 0.001370 | 0.001204 |
| convert_vector.test | RUN | 0.217120 | 0.655531 | 0.689612 | 0.001291 | 0.001131 | 0.001080 |
| filter_view.test | RUN | 0.262445 | 0.722610 | 0.831360 | 0.001518 | 0.001379 | 0.001334 |
| hash.test | RUN | 0.253298 | 0.642622 | 0.774228 | 0.001458 | 0.001427 | 0.001472 |
| io.test | RUN | 0.286174 | 0.933711 | 0.948456 | 0.001486 | 0.001794 | 0.001621 |
| iterator_range.test | RUN | 0.246332 | 0.686624 | 0.782199 | 0.001183 | 0.001340 | 0.001399 |
| joint_view.test | RUN | 0.336022 | 1.147802 | 1.203538 | 0.001454 | 0.001256 | 0.001384 |
| list_comparison.test | RUN | 0.190079 | 0.467387 | 0.588628 | 0.001287 | 0.001378 | 0.001123 |
| list_construction.test | RUN | 0.179636 | 0.459426 | 0.550505 | 0.001234 | 0.001225 | 0.001114 |
| list_copy.test | RUN | 0.280797 | 0.842076 | 0.981333 | 0.001193 | 0.001210 | 0.001388 |
| list_iterator.test | RUN | 0.180272 | 0.453668 | 0.541071 | 0.001334 | 0.001259 | 0.001393 |
| list_hash.test | RUN | 0.255556 | 0.949465 | 0.811924 | 0.001379 | 0.001287 | 0.001527 |
| list_make.test | RUN | 0.198218 | 0.504715 | 0.598163 | 0.001536 | 0.001353 | 0.001229 |
| list_misc.test | RUN | 0.250318 | 0.586183 | 0.744634 | 0.001328 | 0.001552 | 0.001513 |
| list_mutate.test | RUN | 0.175038 | 0.404674 | 0.497732 | 0.001312 | 0.001352 | 0.001404 |
| list_nest.test | RUN | 0.348716 | 1.189779 | 1.372207 | 0.001240 | 0.001293 | 0.001233 |
| list_tie.test | RUN | 0.188331 | 0.447230 | 0.545574 | 0.001243 | 0.001344 | 0.001446 |
| list_value_at.test | RUN | 0.179578 | 0.433962 | 0.549118 | 0.001240 | 0.001454 | 0.001328 |
| deque_comparison.test | RUN | 0.187333 | 0.477511 | 0.560783 | 0.001130 | 0.001359 | 0.001411 |
| deque_construction.test | RUN | 0.187768 | 0.450146 | 0.566215 | 0.001524 | 0.001466 | 0.001284 |
| deque_copy.test | RUN | 0.261862 | 0.785350 | 0.912569 | 0.001329 | 0.001307 | 0.001551 |
| deque_iterator.test | RUN | 0.180389 | 0.488888 | 0.537017 | 0.001604 | 0.001215 | 0.001374 |
| deque_hash.test | RUN | 0.253181 | 0.900859 | 0.799889 | 0.001164 | 0.001611 | 0.001270 |
| deque_is_constructible.test | COMPILE | 0.099701 | 0.205923 | 0.250140 | — | — | — |
| deque_make.test | RUN | 0.187449 | 0.494897 | 0.584246 | 0.001477 | 0.001231 | 0.001316 |
| deque_misc.test | RUN | 0.240202 | 0.592582 | 0.728317 | 0.001280 | 0.001347 | 0.001358 |
| deque_move.test | RUN | 0.190715 | 0.514251 | 0.562961 | 0.001296 | 0.001244 | 0.001135 |
| deque_mutate.test | RUN | 0.167364 | 0.408981 | 0.494746 | 0.001211 | 0.001408 | 0.001278 |
| deque_nest.test | RUN | 0.504522 | 1.905025 | 2.213264 | 0.001365 | 0.001436 | 0.001507 |
| deque_tie.test | RUN | 0.179857 | 0.423418 | 0.528034 | 0.001395 | 0.001290 | 0.001342 |
| deque_value_at.test | RUN | 0.172678 | 0.427829 | 0.502375 | 0.001251 | 0.001201 | 0.001170 |
| front_extended_deque.test | RUN | 0.246387 | 0.613761 | 0.760670 | 0.001299 | 0.001599 | 0.001410 |
| back_extended_deque.test | RUN | 0.247036 | 0.633512 | 0.788393 | 0.001240 | 0.001547 | 0.001342 |
| make_list.test | RUN | 0.193111 | 0.517525 | 0.598028 | 0.001535 | 0.001431 | 0.001284 |
| make_vector.test | RUN | 0.193518 | 0.499947 | 0.579287 | 0.001382 | 0.001492 | 0.001423 |
| map.test | RUN | 0.276904 | 0.791860 | 0.864191 | 0.001356 | 0.001223 | 0.001203 |
| map_comparison.test | RUN | 0.190043 | 0.482980 | 0.585690 | 0.001450 | 0.001533 | 0.001167 |
| map_construction.test | RUN | 0.189165 | 0.462126 | 0.560631 | 0.001216 | 0.001322 | 0.001350 |
| map_copy.test | RUN | 0.229492 | 0.604322 | 0.713055 | 0.001360 | 0.001613 | 0.001468 |
| map_misc.test | RUN | 0.242566 | 0.607062 | 0.714067 | 0.001415 | 0.001216 | 0.001182 |
| map_move.test | RUN | 0.195486 | 0.520507 | 0.568903 | 0.001290 | 0.001234 | 0.001179 |
| map_mutate.test | RUN | 0.171195 | 0.401319 | 0.496943 | 0.001108 | 0.001300 | 0.001370 |
| map_tie.test | RUN | 0.179324 | 0.398191 | 0.506893 | 0.001476 | 0.001281 | 0.001486 |
| nil.test | RUN | 0.121651 | 0.292058 | 0.343458 | 0.001343 | 0.001272 | 0.001380 |
| nview.test | RUN | 0.237384 | 0.604476 | 0.728859 | 0.001177 | 0.001456 | 0.001408 |
| reverse_view.test | RUN | 0.325800 | 1.003205 | 1.086227 | 0.001459 | 0.001622 | 0.001374 |
| segmented_iterator_range.test | RUN | 0.366270 | 1.190072 | 1.362994 | 0.001469 | 0.001526 | 0.001442 |
| set.test | RUN | 0.236811 | 0.681467 | 0.755820 | 0.001343 | 0.001507 | 0.001511 |
| single_view.test | RUN | 0.217836 | 0.609519 | 0.690234 | 0.001357 | 0.001420 | 0.001331 |
| std_pair.test | RUN | 0.271974 | 0.789454 | 0.890628 | 0.001348 | 0.001487 | 0.001429 |
| boost_array.test | RUN | 0.224347 | 0.533862 | 0.660357 | 0.001335 | 0.001483 | 0.001259 |
| array.test | RUN | 0.218336 | 0.531921 | 0.656667 | 0.001145 | 0.001318 | 0.001298 |
| std_array.test | RUN | 0.216021 | 0.528166 | 0.640245 | 0.001351 | 0.001351 | 0.001260 |
| tuple_comparison.test | RUN | 0.197824 | 0.500587 | 0.605477 | 0.001401 | 0.001521 | 0.001375 |
| tuple_construction.test | RUN | 0.201194 | 0.500768 | 0.610386 | 0.001416 | 0.001494 | 0.001213 |
| tuple_conversion.test | RUN | 0.432912 | 1.589986 | 2.041080 | 0.001367 | 0.001266 | 0.001411 |
| tuple_copy.test | RUN | 0.289689 | 0.911591 | 1.063908 | 0.001371 | 0.001192 | 0.001519 |
| tuple_element.test | RUN | 0.190978 | 0.447370 | 0.561914 | 0.001160 | 0.001344 | 0.001312 |
| tuple_make.test | RUN | 0.206166 | 0.519057 | 0.639156 | 0.001396 | 0.001458 | 0.001187 |
| tuple_misc.test | RUN | 0.256520 | 0.632074 | 0.773398 | 0.001271 | 0.001297 | 0.001206 |
| tuple_mutate.test | RUN | 0.184253 | 0.427369 | 0.578453 | 0.001431 | 0.001202 | 0.001310 |
| tuple_nest.test | RUN | 0.723483 | 3.261628 | 3.904573 | 0.001445 | 0.001488 | 0.001310 |
| tuple_hash.test | RUN | 0.261056 | 0.940293 | 0.807068 | 0.001398 | 0.001296 | 0.001442 |
| tuple_tie.test | RUN | 0.193248 | 0.462351 | 0.587252 | 0.001439 | 0.001653 | 0.001273 |
| tuple_traits__maybe_variadic.test | RUN | 0.204290 | 0.573724 | 0.614412 | 0.001254 | 0.001394 | 0.001183 |
| tuple_traits__no_variadic.test | RUN | 0.230251 | 0.603934 | 0.663472 | 0.001260 | 0.001342 | 0.001535 |
| transform_view.test | RUN | 0.314331 | 0.993096 | 1.081615 | 0.001491 | 0.001135 | 0.001550 |
| identity_view.test | RUN | 0.302171 | 0.903999 | 1.031551 | 0.001237 | 0.001370 | 0.001251 |
| vector_comparison.test | RUN | 0.185064 | 0.474935 | 0.584044 | 0.001048 | 0.001340 | 0.001465 |
| vector_construction.test | RUN | 0.190139 | 0.438726 | 0.617192 | 0.001270 | 0.001517 | 0.001503 |
| vector_conversion.test | RUN | 0.508079 | 2.113980 | 2.629654 | 0.001456 | 0.001207 | 0.001494 |
| vector_copy.test | RUN | 0.280852 | 0.897799 | 1.051435 | 0.001211 | 0.001404 | 0.001455 |
| vector_iterator.test | RUN | 0.177021 | 0.482118 | 0.536528 | 0.001232 | 0.001292 | 0.001321 |
| vector_make.test | RUN | 0.196789 | 0.493892 | 0.582572 | 0.001122 | 0.001299 | 0.001298 |
| vector_misc.test | RUN | 0.243418 | 0.607900 | 0.728084 | 0.001346 | 0.001340 | 0.001505 |
| vector_move.test | RUN | 0.187390 | 0.499341 | 0.584273 | 0.001212 | 0.001500 | 0.001544 |
| vector_mutate.test | RUN | 0.168222 | 0.405671 | 0.494418 | 0.001298 | 0.001204 | 0.001395 |
| vector_n.test | RUN | 0.210876 | 0.515515 | 0.665584 | 0.001437 | 0.001495 | 0.001310 |
| vector_nest.test | RUN | 0.749050 | 3.508512 | 3.901465 | 0.001471 | 0.001543 | 0.001220 |
| vector_hash.test | RUN | 0.247238 | 0.900638 | 0.769779 | 0.001484 | 0.001416 | 0.001207 |
| vector_tie.test | RUN | 0.182825 | 0.437953 | 0.552451 | 0.001283 | 0.001230 | 0.001311 |
| vector_traits__maybe_variadic.test | RUN | 0.193849 | 0.546900 | 0.558964 | 0.001454 | 0.001517 | 0.001482 |
| vector_traits__no_variadic.test | RUN | 0.206326 | 0.555763 | 0.601855 | 0.001286 | 0.001157 | 0.001258 |
| vector_value_at.test | RUN | 0.173911 | 0.427475 | 0.509457 | 0.001207 | 0.001231 | 0.001297 |
| zip_view.test | RUN | 0.355768 | 0.999037 | 1.326736 | 0.001315 | 0.001215 | 0.001306 |
| zip_view2.test | RUN | 0.290195 | 0.771303 | 0.990306 | 0.001434 | 0.001417 | 0.001153 |
| zip_view_ignore.test | RUN | 0.261602 | 0.702808 | 0.877436 | 0.001043 | 0.001295 | 0.001412 |
| repetitive_view.test | RUN | 0.448540 | 1.345480 | 1.738591 | 0.001342 | 0.001336 | 0.001318 |
| deduce_sequence.test | RUN | 0.221751 | 0.556657 | 0.748385 | 0.001154 | 0.001560 | 0.001248 |
| adapt_adt_named.test | RUN | 0.259821 | 0.802362 | 0.847083 | 0.001215 | 0.001354 | 0.001104 |
| adapt_adt_named_empty.test | RUN | 0.229510 | 0.635876 | 0.719772 | 0.001464 | 0.001019 | 0.001281 |
| adapt_adt.test | RUN | 0.316349 | 1.042522 | 1.052361 | 0.001510 | 0.001429 | 0.001365 |
| adapt_adt_empty.test | RUN | 0.236312 | 0.624108 | 0.714584 | 0.001678 | 0.001371 | 0.001312 |
| adapt_assoc_adt_named.test | RUN | 0.297646 | 0.817863 | 0.940910 | 0.001416 | 0.001232 | 0.001513 |
| adapt_assoc_adt_named_empty.test | RUN | 0.238800 | 0.629177 | 0.714201 | 0.001460 | 0.001205 | 0.001557 |
| adapt_assoc_adt.test | RUN | 0.307167 | 0.854474 | 0.993835 | 0.001144 | 0.001476 | 0.001477 |
| adapt_assoc_adt_empty.test | RUN | 0.231377 | 0.639190 | 0.727912 | 0.001239 | 0.001474 | 0.001188 |
| adapt_assoc_struct_named.test | RUN | 0.287288 | 0.812469 | 0.924036 | 0.001161 | 0.001498 | 0.001322 |
| adapt_assoc_struct_named_empty.test | RUN | 0.226858 | 0.646507 | 0.710857 | 0.001324 | 0.001448 | 0.001180 |
| adapt_assoc_struct.test | RUN | 0.261720 | 0.760708 | 0.864727 | 0.001219 | 0.001305 | 0.001448 |
| adapt_assoc_struct_empty.test | RUN | 0.227298 | 0.620030 | 0.709982 | 0.001339 | 0.001070 | 0.001256 |
| adapt_assoc_tpl_adt.test | RUN | 0.305860 | 0.883450 | 1.011048 | 0.001434 | 0.001520 | 0.001270 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.229022 | 0.628358 | 0.715493 | 0.001218 | 0.001410 | 0.001504 |
| adapt_assoc_tpl_struct.test | RUN | 0.258102 | 0.738222 | 0.839366 | 0.001262 | 0.001502 | 0.001193 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.220835 | 0.628779 | 0.714428 | 0.001338 | 0.001279 | 0.001167 |
| adapt_struct_named.test | RUN | 0.261836 | 0.767945 | 0.845608 | 0.001375 | 0.001258 | 0.001209 |
| adapt_struct_named_empty.test | RUN | 0.233817 | 0.632907 | 0.713390 | 0.001370 | 0.001346 | 0.001628 |
| adapt_struct.test | RUN | 0.289428 | 0.883308 | 0.970073 | 0.001211 | 0.001615 | 0.001283 |
| adapt_struct_empty.test | RUN | 0.227804 | 0.625916 | 0.717999 | 0.001365 | 0.001567 | 0.001172 |
| adapt_tpl_adt.test | RUN | 0.301378 | 1.035667 | 1.017940 | 0.001293 | 0.001262 | 0.001212 |
| adapt_tpl_adt_empty.test | RUN | 0.237144 | 0.641831 | 0.721056 | 0.000994 | 0.001436 | 0.001448 |
| adapt_tpl_struct.test | RUN | 0.240056 | 0.730050 | 0.790406 | 0.001199 | 0.001392 | 0.001326 |
| adapt_tpl_struct_empty.test | RUN | 0.227392 | 0.627232 | 0.730994 | 0.001232 | 0.001270 | 0.001353 |
| adt_attribute_proxy.test | RUN | 0.252373 | 0.628778 | 0.751034 | 0.001428 | 0.001396 | 0.001238 |
| define_struct.test | RUN | 0.308669 | 0.879104 | 1.019196 | 0.001348 | 0.001211 | 0.001325 |
| define_struct_empty.test | RUN | 0.269057 | 0.706634 | 0.815515 | 0.001397 | 0.001503 | 0.001461 |
| define_struct_move.test | RUN | 0.171865 | 0.407820 | 0.479187 | 0.001546 | 0.001521 | 0.001308 |
| define_struct_inline.test | RUN | 0.327181 | 1.044887 | 1.149466 | 0.001143 | 0.001257 | 0.001472 |
| define_struct_inline_empty.test | RUN | 0.269063 | 0.709436 | 0.813316 | 0.001318 | 0.001176 | 0.001206 |
| define_struct_inline_move.test | RUN | 0.173563 | 0.412533 | 0.495094 | 0.001317 | 0.001435 | 0.001505 |
| define_assoc_struct.test | RUN | 0.303089 | 0.832069 | 0.961442 | 0.001251 | 0.001509 | 0.001368 |
| define_assoc_struct_empty.test | RUN | 0.269573 | 0.705748 | 0.842394 | 0.001300 | 0.001499 | 0.001274 |
| define_assoc_struct_move.test | RUN | 0.169488 | 0.393015 | 0.502603 | 0.001121 | 0.001509 | 0.001532 |
| define_tpl_struct.test | RUN | 0.300821 | 0.836802 | 0.972430 | 0.001354 | 0.001459 | 0.001235 |
| define_tpl_struct_empty.test | RUN | 0.274099 | 0.712388 | 0.833679 | 0.001406 | 0.001315 | 0.001305 |
| define_tpl_struct_move.test | RUN | 0.174069 | 0.399234 | 0.491563 | 0.001298 | 0.001309 | 0.001304 |
| define_tpl_struct_inline.test | RUN | 0.317288 | 0.976882 | 1.061776 | 0.001265 | 0.001403 | 0.001378 |
| define_tpl_struct_inline_empty.test | RUN | 0.271218 | 0.702790 | 0.819884 | 0.001390 | 0.001420 | 0.001383 |
| define_tpl_struct_inline_move.test | RUN | 0.175057 | 0.407005 | 0.494447 | 0.001383 | 0.001512 | 0.001230 |
| define_assoc_tpl_struct.test | RUN | 0.303550 | 0.843118 | 0.991420 | 0.001522 | 0.001406 | 0.001336 |
| define_assoc_tpl_struct_empty.test | RUN | 0.275149 | 0.704398 | 0.835929 | 0.001352 | 0.001377 | 0.001247 |
| define_assoc_tpl_struct_move.test | RUN | 0.173710 | 0.401686 | 0.491640 | 0.001430 | 0.001461 | 0.001296 |
| std_tuple.test | RUN | 0.177977 | 0.462894 | 0.547368 | 0.001096 | 0.001175 | 0.001360 |
| std_tuple_iterator.test | RUN | 0.179192 | 0.474827 | 0.560235 | 0.001282 | 0.001340 | 0.001375 |
| ref_vector.test | RUN | 0.201095 | 0.481236 | 0.592470 | 0.001312 | 0.001441 | 0.001515 |
| flatten_view.test | RUN | 0.217364 | 0.604488 | 0.700033 | 0.001302 | 0.001213 | 0.001487 |
| github-159.test | COMPILE | 0.098981 | 0.218028 | 0.258620 | — | — | — |
| github-176.test | RUN | 0.201938 | 0.526580 | 0.593065 | 0.001349 | 0.001530 | 0.001317 |
| size.test | COMPILE | 0.170687 | 0.373489 | 0.468127 | — | — | — |
| fused.test | RUN | 0.236575 | 0.570223 | 0.692320 | 0.001242 | 0.001376 | 0.001390 |
| fused_function_object.test | RUN | 0.177641 | 0.432022 | 0.525423 | 0.001240 | 0.001246 | 0.001278 |
| fused_procedure.test | RUN | 0.226891 | 0.538627 | 0.652336 | 0.001333 | 0.001189 | 0.001055 |
| unfused.test | RUN | 0.190160 | 0.440867 | 0.541546 | 0.001341 | 0.001254 | 0.001244 |
| unfused_typed.test | RUN | 0.185407 | 0.473219 | 0.558552 | 0.001532 | 0.001417 | 0.001320 |
| make_fused.test | RUN | 0.233979 | 0.556694 | 0.690295 | 0.001227 | 0.001201 | 0.001154 |
| make_fused_function_object.test | RUN | 0.179651 | 0.438240 | 0.523142 | 0.001130 | 0.001191 | 0.001191 |
| make_fused_procedure.test | RUN | 0.232968 | 0.542709 | 0.655940 | 0.001352 | 0.001297 | 0.001295 |
| make_unfused.test | RUN | 0.181103 | 0.435478 | 0.534541 | 0.001208 | 0.001405 | 0.001311 |
| invoke.test | RUN | 0.474024 | 1.618218 | 1.886404 | 0.001204 | 0.001559 | 0.001432 |
| invoke_function_object.test | RUN | 0.227191 | 0.579806 | 0.685398 | 0.001276 | 0.001541 | 0.001317 |
| invoke_procedure.test | RUN | 0.366488 | 1.179934 | 1.367348 | 0.001478 | 0.001442 | 0.001271 |
| swap.test | RUN | 0.281444 | 0.715573 | 0.875970 | 0.001346 | 0.001452 | 0.001347 |
| is_sequence.test | COMPILE | 0.044509 | 0.098265 | 0.106893 | — | — | — |
| is_view.test | COMPILE | 0.046340 | 0.098637 | 0.106876 | — | — | — |
| pair_deque.test | COMPILE | 0.102091 | 0.225217 | 0.263135 | — | — | — |
| pair_list.test | COMPILE | 0.097449 | 0.217293 | 0.255154 | — | — | — |
| pair_map.test | COMPILE | 0.101746 | 0.229202 | 0.290771 | — | — | — |
| pair_set.test | COMPILE | 0.101410 | 0.230580 | 0.269600 | — | — | — |
| pair_vector.test | COMPILE | 0.099597 | 0.224559 | 0.263440 | — | — | — |
| pair_nest.test | COMPILE | 0.041169 | 0.092024 | 0.102921 | — | — | — |
| index_sequence.test | COMPILE | 0.034540 | 0.061012 | 0.078479 | — | — | — |
| and.test | COMPILE | 0.025490 | 0.048655 | 0.054753 | — | — | — |
| tag_of.test | COMPILE | 0.041911 | 0.095515 | 0.102389 | — | — | — |
| unused.test | COMPILE | 0.024065 | 0.061538 | 0.064217 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.035246 | 0.096720 | 0.109844 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.031035 | 0.078790 | 0.100584 | — | — | — |
| quick.test | RUN | 0.133197 | 0.311744 | 0.343111 | 0.000410 | 0.000928 | 0.000920 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.004×, 0.999× | 0.995× |
| clang | 0.998× | 1.002×, 0.993× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000846s | 0.000849s | 0.000835s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000843s | 0.000823s | 0.000846s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000845s | 0.000840s | 0.000818s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000839s | 0.000822s | 0.000823s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000822s | 0.000816s | 0.000808s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000823s | 0.000837s | 0.000816s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000836s | 0.000819s | 0.000818s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000836s | 0.000824s | 0.000816s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000832s | 0.000845s | 0.000842s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000860s | 0.000842s | 0.000832s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000840s | 0.000842s | 0.000862s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000832s | 0.000824s | 0.000826s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000841s | 0.000816s | 0.000833s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000863s | 0.000837s | 0.000845s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000851s | 0.000854s | 0.000823s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000841s | 0.000820s | 0.000807s | byte equality observed |
| adapt_struct.test | 10 | 0.000826s | 0.000822s | 0.000825s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000819s | 0.000800s | 0.000830s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000826s | 0.000848s | 0.000858s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000821s | 0.000847s | 0.000854s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000858s | 0.000829s | 0.000817s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000842s | 0.000845s | 0.000809s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000824s | 0.000824s | 0.000824s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000807s | 0.000830s | 0.000791s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000814s | 0.000811s | 0.000824s | byte equality observed |
| all.test | 10 | 0.000829s | 0.000802s | 0.000774s | byte equality observed |
| any.test | 10 | 0.000817s | 0.000792s | 0.000830s | byte equality observed |
| array.test | 10 | 0.000821s | 0.000816s | 0.000790s | byte equality observed |
| as_deque.test | 10 | 0.000807s | 0.000795s | 0.000813s | byte equality observed |
| as_list.test | 10 | 0.000846s | 0.000815s | 0.000846s | byte equality observed |
| as_map.test | 10 | 0.000827s | 0.000828s | 0.000865s | byte equality observed |
| as_map_assoc.test | 10 | 0.000832s | 0.000815s | 0.000878s | byte equality observed |
| as_set.test | 10 | 0.000847s | 0.000829s | 0.000894s | byte equality observed |
| as_vector.test | 10 | 0.000835s | 0.000843s | 0.000866s | byte equality observed |
| back_extended_deque.test | 10 | 0.000800s | 0.000832s | 0.000826s | byte equality observed |
| boost_array.test | 10 | 0.000811s | 0.000826s | 0.000807s | byte equality observed |
| boost_tuple.test | 10 | 0.000819s | 0.000818s | 0.000833s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000815s | 0.000841s | 0.000836s | byte equality observed |
| clear.test | 10 | 0.000823s | 0.000854s | 0.000844s | byte equality observed |
| cons.test | 10 | 0.000835s | 0.000845s | 0.000852s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000852s | 0.000820s | 0.000835s | byte equality observed |
| convert_deque.test | 10 | 0.000825s | 0.000807s | 0.000815s | byte equality observed |
| convert_list.test | 10 | 0.000850s | 0.000835s | 0.000812s | byte equality observed |
| convert_std_pair.test | 10 | 0.000824s | 0.000801s | 0.000810s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000821s | 0.000824s | 0.000790s | byte equality observed |
| convert_vector.test | 10 | 0.000782s | 0.000814s | 0.000815s | byte equality observed |
| copy.test | 10 | 0.000819s | 0.000826s | 0.000824s | byte equality observed |
| count.test | 10 | 0.000831s | 0.000789s | 0.000825s | byte equality observed |
| count_if.test | 10 | 0.000823s | 0.000815s | 0.000791s | byte equality observed |
| deduce_sequence.test | 10 | 0.000812s | 0.000823s | 0.000783s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000844s | 0.000832s | 0.000829s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000842s | 0.000841s | 0.000817s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000830s | 0.000800s | 0.000790s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000841s | 0.000826s | 0.000811s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000849s | 0.000849s | 0.000841s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000806s | 0.000788s | 0.000838s | byte equality observed |
| define_struct.test | 10 | 0.000821s | 0.000840s | 0.000859s | byte equality observed |
| define_struct_empty.test | 10 | 0.000831s | 0.000824s | 0.000817s | byte equality observed |
| define_struct_inline.test | 10 | 0.000827s | 0.000834s | 0.000822s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000815s | 0.000822s | 0.000810s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000804s | 0.000814s | 0.000797s | byte equality observed |
| define_struct_move.test | 10 | 0.000814s | 0.000785s | 0.000793s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000812s | 0.000812s | 0.000817s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000835s | 0.000788s | 0.000819s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000844s | 0.000816s | 0.000810s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000855s | 0.000829s | 0.000829s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000830s | 0.000813s | 0.000780s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000786s | 0.000820s | 0.000804s | byte equality observed |
| deque_comparison.test | 10 | 0.000807s | 0.000798s | 0.000785s | byte equality observed |
| deque_construction.test | 10 | 0.000830s | 0.000792s | 0.000813s | byte equality observed |
| deque_copy.test | 10 | 0.000831s | 0.000791s | 0.000823s | byte equality observed |
| deque_hash.test | 10 | 0.000831s | 0.000837s | 0.000821s | byte equality observed |
| deque_iterator.test | 10 | 0.000802s | 0.000809s | 0.000862s | byte equality observed |
| deque_make.test | 10 | 0.000831s | 0.000832s | 0.000832s | byte equality observed |
| deque_misc.test | 10 | 0.000840s | 0.000808s | 0.000846s | byte equality observed |
| deque_move.test | 10 | 0.000820s | 0.000837s | 0.000845s | byte equality observed |
| deque_mutate.test | 10 | 0.000816s | 0.000808s | 0.000797s | byte equality observed |
| deque_nest.test | 10 | 0.000798s | 0.000817s | 0.000825s | byte equality observed |
| deque_tie.test | 10 | 0.000811s | 0.000795s | 0.000811s | byte equality observed |
| deque_value_at.test | 10 | 0.000819s | 0.000816s | 0.000801s | byte equality observed |
| erase.test | 10 | 0.000848s | 0.000810s | 0.000829s | byte equality observed |
| erase_key.test | 10 | 0.000853s | 0.000821s | 0.000853s | byte equality observed |
| filter.test | 10 | 0.000840s | 0.000867s | 0.000854s | byte equality observed |
| filter_if.test | 10 | 0.000830s | 0.000850s | 0.000809s | byte equality observed |
| filter_view.test | 10 | 0.000846s | 0.000811s | 0.000821s | byte equality observed |
| find.test | 10 | 0.000856s | 0.000817s | 0.000821s | byte equality observed |
| find_if.test | 10 | 0.000828s | 0.000805s | 0.000847s | byte equality observed |
| flatten.test | 10 | 0.000838s | 0.000826s | 0.000857s | byte equality observed |
| flatten_view.test | 10 | 0.000842s | 0.000825s | 0.000837s | byte equality observed |
| fold.test | 10 | 0.000811s | 0.000842s | 0.000833s | byte equality observed |
| for_each.test | 10 | 0.000818s | 0.000858s | 0.000846s | byte equality observed |
| front_extended_deque.test | 10 | 0.000829s | 0.000826s | 0.000831s | byte equality observed |
| fused.test | 10 | 0.000796s | 0.000825s | 0.000813s | byte equality observed |
| fused_function_object.test | 10 | 0.000789s | 0.000841s | 0.000818s | byte equality observed |
| fused_procedure.test | 10 | 0.000813s | 0.000828s | 0.000821s | byte equality observed |
| github-176.test | 10 | 0.000808s | 0.000814s | 0.000839s | byte equality observed |
| hash.test | 10 | 0.000806s | 0.000851s | 0.000815s | byte equality observed |
| identity_view.test | 10 | 0.000839s | 0.000858s | 0.000831s | byte equality observed |
| insert.test | 10 | 0.000848s | 0.000874s | 0.000853s | byte equality observed |
| insert_range.test | 10 | 0.000862s | 0.000850s | 0.000873s | byte equality observed |
| invoke.test | 10 | 0.000822s | 0.000832s | 0.000829s | byte equality observed |
| invoke_function_object.test | 10 | 0.000816s | 0.000831s | 0.000809s | byte equality observed |
| invoke_procedure.test | 10 | 0.000810s | 0.000826s | 0.000811s | byte equality observed |
| io.test | 10 | 0.000894s | 0.000894s | 0.000929s | byte equality observed |
| iter_fold.test | 10 | 0.000813s | 0.000805s | 0.000814s | byte equality observed |
| iterator_range.test | 10 | 0.000816s | 0.000831s | 0.000817s | byte equality observed |
| join.test | 10 | 0.000816s | 0.000789s | 0.000811s | byte equality observed |
| joint_view.test | 10 | 0.000829s | 0.000847s | 0.000837s | byte equality observed |
| list_comparison.test | 10 | 0.000793s | 0.000830s | 0.000835s | byte equality observed |
| list_construction.test | 10 | 0.000827s | 0.000804s | 0.000841s | byte equality observed |
| list_copy.test | 10 | 0.000817s | 0.000840s | 0.000838s | byte equality observed |
| list_hash.test | 10 | 0.000812s | 0.000832s | 0.000812s | byte equality observed |
| list_iterator.test | 10 | 0.000793s | 0.000803s | 0.000834s | byte equality observed |
| list_make.test | 10 | 0.000822s | 0.000811s | 0.000809s | byte equality observed |
| list_misc.test | 10 | 0.000820s | 0.000795s | 0.000807s | byte equality observed |
| list_mutate.test | 10 | 0.000816s | 0.000796s | 0.000818s | byte equality observed |
| list_nest.test | 10 | 0.000807s | 0.000818s | 0.000815s | byte equality observed |
| list_tie.test | 10 | 0.000798s | 0.000828s | 0.000796s | byte equality observed |
| list_value_at.test | 10 | 0.000817s | 0.000822s | 0.000777s | byte equality observed |
| make_fused.test | 10 | 0.000807s | 0.000848s | 0.000811s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000800s | 0.000843s | 0.000784s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000810s | 0.000828s | 0.000808s | byte equality observed |
| make_list.test | 10 | 0.000816s | 0.000848s | 0.000822s | byte equality observed |
| make_unfused.test | 10 | 0.000812s | 0.000838s | 0.000799s | byte equality observed |
| make_vector.test | 10 | 0.000819s | 0.000782s | 0.000825s | byte equality observed |
| map.test | 10 | 0.000817s | 0.000795s | 0.000837s | byte equality observed |
| map_comparison.test | 10 | 0.000779s | 0.000827s | 0.000781s | byte equality observed |
| map_construction.test | 10 | 0.000805s | 0.000770s | 0.000800s | byte equality observed |
| map_copy.test | 10 | 0.000835s | 0.000799s | 0.000817s | byte equality observed |
| map_misc.test | 10 | 0.000824s | 0.000797s | 0.000835s | byte equality observed |
| map_move.test | 10 | 0.000844s | 0.000813s | 0.000839s | byte equality observed |
| map_mutate.test | 10 | 0.000828s | 0.000797s | 0.000808s | byte equality observed |
| map_tie.test | 10 | 0.000818s | 0.000804s | 0.000802s | byte equality observed |
| move.test | 10 | 0.000799s | 0.000805s | 0.000791s | byte equality observed |
| nil.test | 10 | 0.000820s | 0.000784s | 0.000781s | byte equality observed |
| none.test | 10 | 0.000822s | 0.000798s | 0.000805s | byte equality observed |
| nview.test | 10 | 0.000821s | 0.000796s | 0.000786s | byte equality observed |
| pop_back.test | 10 | 0.000857s | 0.000842s | 0.000817s | byte equality observed |
| pop_front.test | 10 | 0.000864s | 0.000819s | 0.000841s | byte equality observed |
| push_back.test | 10 | 0.000848s | 0.000853s | 0.000818s | byte equality observed |
| push_front.test | 10 | 0.000873s | 0.000859s | 0.000829s | byte equality observed |
| quick.test | 10 | 0.000378s | 0.000792s | 0.000779s | byte equality observed |
| ref_vector.test | 10 | 0.000812s | 0.000805s | 0.000804s | byte equality observed |
| remove.test | 10 | 0.000826s | 0.000847s | 0.000842s | byte equality observed |
| remove_if.test | 10 | 0.000845s | 0.000834s | 0.000860s | byte equality observed |
| repetitive_view.test | 10 | 0.000786s | 0.000829s | 0.000824s | byte equality observed |
| replace.test | 10 | 0.000819s | 0.000810s | 0.000807s | byte equality observed |
| replace_if.test | 10 | 0.000842s | 0.000819s | 0.000829s | byte equality observed |
| reverse.test | 10 | 0.000822s | 0.000846s | 0.000815s | byte equality observed |
| reverse_fold.test | 10 | 0.000829s | 0.000839s | 0.000820s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000838s | 0.000787s | 0.000800s | byte equality observed |
| reverse_view.test | 10 | 0.000846s | 0.000813s | 0.000834s | byte equality observed |
| segmented_find.test | 10 | 0.000815s | 0.000831s | 0.000815s | byte equality observed |
| segmented_find_if.test | 10 | 0.000792s | 0.000823s | 0.000808s | byte equality observed |
| segmented_fold.test | 10 | 0.000810s | 0.000851s | 0.000834s | byte equality observed |
| segmented_for_each.test | 10 | 0.000814s | 0.000831s | 0.000824s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000842s | 0.000848s | 0.000837s | byte equality observed |
| set.test | 10 | 0.000825s | 0.000852s | 0.000820s | byte equality observed |
| single_view.test | 10 | 0.000825s | 0.000832s | 0.000843s | byte equality observed |
| std_array.test | 10 | 0.000800s | 0.000797s | 0.000795s | byte equality observed |
| std_pair.test | 10 | 0.000812s | 0.000821s | 0.000838s | byte equality observed |
| std_tuple.test | 10 | 0.000809s | 0.000823s | 0.000841s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000813s | 0.000836s | 0.000811s | byte equality observed |
| swap.test | 10 | 0.000812s | 0.000840s | 0.000814s | byte equality observed |
| transform.test | 10 | 0.000829s | 0.000852s | 0.000854s | byte equality observed |
| transform_view.test | 10 | 0.000854s | 0.000855s | 0.000837s | byte equality observed |
| tuple_comparison.test | 10 | 0.000825s | 0.000807s | 0.000842s | byte equality observed |
| tuple_construction.test | 10 | 0.000837s | 0.000798s | 0.000802s | byte equality observed |
| tuple_conversion.test | 10 | 0.000836s | 0.000812s | 0.000819s | byte equality observed |
| tuple_copy.test | 10 | 0.000824s | 0.000802s | 0.000824s | byte equality observed |
| tuple_element.test | 10 | 0.000830s | 0.000817s | 0.000836s | byte equality observed |
| tuple_hash.test | 10 | 0.000850s | 0.000824s | 0.000831s | byte equality observed |
| tuple_make.test | 10 | 0.000826s | 0.000820s | 0.000795s | byte equality observed |
| tuple_misc.test | 10 | 0.000814s | 0.000828s | 0.000842s | byte equality observed |
| tuple_mutate.test | 10 | 0.000810s | 0.000798s | 0.000824s | byte equality observed |
| tuple_nest.test | 10 | 0.000814s | 0.000797s | 0.000787s | byte equality observed |
| tuple_tie.test | 10 | 0.000828s | 0.000790s | 0.000819s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000824s | 0.000805s | 0.000849s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000799s | 0.000827s | 0.000813s | byte equality observed |
| unfused.test | 10 | 0.000828s | 0.000811s | 0.000787s | byte equality observed |
| unfused_typed.test | 10 | 0.000802s | 0.000825s | 0.000792s | byte equality observed |
| vector_comparison.test | 10 | 0.000822s | 0.000840s | 0.000804s | byte equality observed |
| vector_construction.test | 10 | 0.000785s | 0.000842s | 0.000828s | byte equality observed |
| vector_conversion.test | 10 | 0.000809s | 0.000810s | 0.000804s | byte equality observed |
| vector_copy.test | 10 | 0.000817s | 0.000849s | 0.000824s | byte equality observed |
| vector_hash.test | 10 | 0.000827s | 0.000867s | 0.000853s | byte equality observed |
| vector_iterator.test | 10 | 0.000820s | 0.000817s | 0.000835s | byte equality observed |
| vector_make.test | 10 | 0.000829s | 0.000794s | 0.000800s | byte equality observed |
| vector_misc.test | 10 | 0.000823s | 0.000809s | 0.000817s | byte equality observed |
| vector_move.test | 10 | 0.000828s | 0.000816s | 0.000814s | byte equality observed |
| vector_mutate.test | 10 | 0.000811s | 0.000811s | 0.000810s | byte equality observed |
| vector_n.test | 10 | 0.000811s | 0.000820s | 0.000822s | byte equality observed |
| vector_nest.test | 10 | 0.000807s | 0.000784s | 0.000802s | byte equality observed |
| vector_tie.test | 10 | 0.000815s | 0.000814s | 0.000799s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000824s | 0.000833s | 0.000818s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000850s | 0.000850s | 0.000823s | byte equality observed |
| vector_value_at.test | 10 | 0.000818s | 0.000859s | 0.000838s | byte equality observed |
| zip.test | 10 | 0.000816s | 0.000843s | 0.000812s | byte equality observed |
| zip2.test | 10 | 0.000806s | 0.000810s | 0.000834s | byte equality observed |
| zip_ignore.test | 10 | 0.000840s | 0.000802s | 0.000839s | byte equality observed |
| zip_view.test | 10 | 0.000822s | 0.000797s | 0.000838s | byte equality observed |
| zip_view2.test | 10 | 0.000825s | 0.000836s | 0.000795s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000794s | 0.000792s | 0.000800s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
