# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.287693 | 0.641971 | 0.805035 | 0.001079 | 0.001140 | 0.001098 |
| any.test | RUN | 0.280019 | 0.609944 | 0.762601 | 0.001206 | 0.001227 | 0.001197 |
| clear.test | RUN | 0.206413 | 0.571347 | 0.620747 | 0.001116 | 0.001207 | 0.001240 |
| copy.test | RUN | 0.175561 | 0.420920 | 0.507825 | 0.001051 | 0.001345 | 0.001227 |
| count.test | RUN | 0.191200 | 0.464567 | 0.568675 | 0.001340 | 0.001360 | 0.001220 |
| count_if.test | RUN | 0.183554 | 0.431775 | 0.511669 | 0.001390 | 0.001427 | 0.001062 |
| erase.test | RUN | 0.263684 | 0.780019 | 0.852472 | 0.001287 | 0.001504 | 0.001243 |
| erase_key.test | RUN | 0.255656 | 0.773474 | 0.801743 | 0.001357 | 0.001484 | 0.001163 |
| filter.test | RUN | 0.233187 | 0.651095 | 0.736142 | 0.001312 | 0.001500 | 0.001239 |
| filter_if.test | RUN | 0.260621 | 0.767544 | 0.863849 | 0.001243 | 0.001256 | 0.001231 |
| find.test | RUN | 0.223417 | 0.519411 | 0.650908 | 0.001235 | 0.001329 | 0.001244 |
| find_if.test | RUN | 0.209116 | 0.477877 | 0.595928 | 0.001466 | 0.001340 | 0.001243 |
| fold.test | RUN | 0.234458 | 0.598990 | 0.732831 | 0.001356 | 0.001318 | 0.001271 |
| for_each.test | RUN | 0.206509 | 0.542278 | 0.634308 | 0.001264 | 0.001438 | 0.001240 |
| insert.test | RUN | 0.307275 | 0.955429 | 1.040167 | 0.001235 | 0.001360 | 0.001211 |
| insert_range.test | RUN | 0.307395 | 0.950729 | 1.034690 | 0.001260 | 0.001143 | 0.001133 |
| iter_fold.test | RUN | 0.349848 | 0.901580 | 1.220506 | 0.001302 | 0.001548 | 0.001195 |
| move.test | RUN | 0.181440 | 0.432282 | 0.534722 | 0.001431 | 0.001329 | 0.001001 |
| none.test | RUN | 0.284431 | 0.618780 | 0.782763 | 0.001347 | 0.001459 | 0.001182 |
| pop_back.test | RUN | 0.291135 | 0.850209 | 0.909774 | 0.001213 | 0.001284 | 0.001215 |
| pop_front.test | RUN | 0.241886 | 0.687464 | 0.730467 | 0.001307 | 0.001339 | 0.001058 |
| push_back.test | RUN | 0.298910 | 0.982167 | 1.008712 | 0.001514 | 0.001647 | 0.001082 |
| push_front.test | RUN | 0.263724 | 0.814381 | 0.837540 | 0.001431 | 0.001364 | 0.001028 |
| remove.test | RUN | 0.295111 | 0.925775 | 1.015661 | 0.001338 | 0.001382 | 0.001077 |
| remove_if.test | RUN | 0.263130 | 0.752965 | 0.859069 | 0.001387 | 0.001447 | 0.001207 |
| replace.test | RUN | 0.253289 | 0.750046 | 0.795001 | 0.001557 | 0.001436 | 0.001206 |
| replace_if.test | RUN | 0.247591 | 0.737551 | 0.777562 | 0.001431 | 0.001510 | 0.001123 |
| reverse_fold.test | RUN | 0.391818 | 1.031751 | 1.341657 | 0.001382 | 0.001330 | 0.001131 |
| reverse_iter_fold.test | RUN | 0.406208 | 1.079273 | 1.414303 | 0.001576 | 0.001468 | 0.001125 |
| reverse.test | RUN | 0.245887 | 0.766319 | 0.806660 | 0.001447 | 0.001497 | 0.001126 |
| segmented_for_each.test | RUN | 0.433276 | 1.482647 | 1.640247 | 0.001389 | 0.001358 | 0.001394 |
| segmented_find.test | RUN | 0.267296 | 0.759685 | 0.917493 | 0.001338 | 0.001493 | 0.001212 |
| segmented_find_if.test | RUN | 0.269659 | 0.773825 | 0.914130 | 0.001285 | 0.001295 | 0.001176 |
| segmented_fold.test | RUN | 0.340754 | 1.015168 | 1.175413 | 0.001417 | 0.001575 | 0.001155 |
| transform.test | RUN | 0.261336 | 0.814288 | 0.843741 | 0.001333 | 0.001793 | 0.001149 |
| join.test | RUN | 0.198542 | 0.484387 | 0.587055 | 0.001370 | 0.001491 | 0.001101 |
| zip.test | RUN | 0.339233 | 0.921167 | 1.118899 | 0.001372 | 0.001527 | 0.001115 |
| zip2.test | RUN | 0.330053 | 0.885646 | 1.064274 | 0.001262 | 0.001531 | 0.001048 |
| zip_ignore.test | RUN | 0.249058 | 0.598306 | 0.716335 | 0.001080 | 0.001278 | 0.001209 |
| flatten.test | RUN | 0.236765 | 0.682176 | 0.723605 | 0.001374 | 0.001515 | 0.001109 |
| ticket-5490.test | COMPILE | 0.123157 | 0.286882 | 0.330697 | — | — | — |
| as_deque.test | RUN | 0.235925 | 0.643907 | 0.777852 | 0.001148 | 0.001587 | 0.001204 |
| as_list.test | RUN | 0.267777 | 0.802351 | 0.853645 | 0.001308 | 0.001541 | 0.001147 |
| as_map.test | RUN | 0.262314 | 0.786222 | 0.850825 | 0.001422 | 0.001408 | 0.001215 |
| as_map_assoc.test | RUN | 0.256782 | 0.723817 | 0.792557 | 0.001180 | 0.001463 | 0.001124 |
| as_set.test | RUN | 0.301806 | 0.921842 | 0.976430 | 0.001424 | 0.001315 | 0.001170 |
| as_vector.test | RUN | 0.271625 | 0.822336 | 0.878929 | 0.001235 | 0.001494 | 0.001162 |
| boost_tuple.test | RUN | 0.271788 | 0.815899 | 0.870156 | 0.001368 | 0.001519 | 0.001066 |
| boost_tuple_iterator.test | RUN | 0.182492 | 0.458712 | 0.511683 | 0.001344 | 0.001410 | 0.001140 |
| cons.test | RUN | 0.338441 | 0.915964 | 1.005428 | 0.001175 | 0.001386 | 0.001032 |
| convert_boost_tuple.test | RUN | 0.211845 | 0.691201 | 0.670063 | 0.001222 | 0.001244 | 0.001025 |
| convert_deque.test | RUN | 0.216119 | 0.680282 | 0.671037 | 0.001318 | 0.001401 | 0.001030 |
| convert_list.test | RUN | 0.215134 | 0.712118 | 0.677911 | 0.001177 | 0.001400 | 0.001020 |
| convert_std_pair.test | RUN | 0.225028 | 0.696611 | 0.689521 | 0.001537 | 0.001453 | 0.001104 |
| convert_std_tuple.test | RUN | 0.214822 | 0.677886 | 0.675948 | 0.001295 | 0.001363 | 0.001135 |
| convert_vector.test | RUN | 0.215534 | 0.685320 | 0.670301 | 0.001334 | 0.001346 | 0.001033 |
| filter_view.test | RUN | 0.257504 | 0.723167 | 0.798037 | 0.001339 | 0.001305 | 0.001241 |
| hash.test | RUN | 0.253245 | 0.644666 | 0.764314 | 0.001441 | 0.001267 | 0.001041 |
| io.test | RUN | 0.271472 | 0.943573 | 0.924754 | 0.001380 | 0.001687 | 0.001281 |
| iterator_range.test | RUN | 0.242651 | 0.692990 | 0.749146 | 0.001281 | 0.001497 | 0.001114 |
| joint_view.test | RUN | 0.331162 | 1.159187 | 1.138550 | 0.001504 | 0.001330 | 0.001212 |
| list_comparison.test | RUN | 0.188048 | 0.472757 | 0.540409 | 0.001315 | 0.001164 | 0.001037 |
| list_construction.test | RUN | 0.186246 | 0.461453 | 0.535712 | 0.001147 | 0.001438 | 0.000972 |
| list_copy.test | RUN | 0.284546 | 0.843574 | 0.935565 | 0.001475 | 0.001348 | 0.001184 |
| list_iterator.test | RUN | 0.180976 | 0.453698 | 0.534718 | 0.001255 | 0.001420 | 0.001101 |
| list_hash.test | RUN | 0.254428 | 0.945406 | 0.759093 | 0.001392 | 0.001194 | 0.001163 |
| list_make.test | RUN | 0.198319 | 0.510842 | 0.583604 | 0.001381 | 0.001387 | 0.001179 |
| list_misc.test | RUN | 0.253407 | 0.602739 | 0.705664 | 0.001259 | 0.001426 | 0.001273 |
| list_mutate.test | RUN | 0.174661 | 0.390348 | 0.480955 | 0.001355 | 0.001368 | 0.001237 |
| list_nest.test | RUN | 0.350298 | 1.180276 | 1.313124 | 0.001238 | 0.001286 | 0.001093 |
| list_tie.test | RUN | 0.185276 | 0.455523 | 0.539324 | 0.001301 | 0.001137 | 0.001106 |
| list_value_at.test | RUN | 0.175568 | 0.428609 | 0.493380 | 0.001499 | 0.001335 | 0.001128 |
| deque_comparison.test | RUN | 0.189991 | 0.482182 | 0.557797 | 0.001177 | 0.001733 | 0.000877 |
| deque_construction.test | RUN | 0.186853 | 0.457106 | 0.542670 | 0.001289 | 0.001510 | 0.001124 |
| deque_copy.test | RUN | 0.269182 | 0.790780 | 0.884811 | 0.001495 | 0.001263 | 0.001044 |
| deque_iterator.test | RUN | 0.182360 | 0.482224 | 0.524933 | 0.001255 | 0.001496 | 0.001181 |
| deque_hash.test | RUN | 0.254765 | 0.907732 | 0.772839 | 0.001294 | 0.001453 | 0.001149 |
| deque_is_constructible.test | COMPILE | 0.097713 | 0.207391 | 0.243371 | — | — | — |
| deque_make.test | RUN | 0.188417 | 0.470010 | 0.552069 | 0.001275 | 0.001346 | 0.001146 |
| deque_misc.test | RUN | 0.244963 | 0.610415 | 0.701567 | 0.001166 | 0.001344 | 0.001185 |
| deque_move.test | RUN | 0.189106 | 0.501672 | 0.535644 | 0.001326 | 0.001282 | 0.001195 |
| deque_mutate.test | RUN | 0.172665 | 0.398223 | 0.472085 | 0.001213 | 0.001584 | 0.001044 |
| deque_nest.test | RUN | 0.535849 | 1.888088 | 2.078750 | 0.001297 | 0.001345 | 0.001050 |
| deque_tie.test | RUN | 0.174075 | 0.429647 | 0.510652 | 0.001252 | 0.001696 | 0.001115 |
| deque_value_at.test | RUN | 0.177165 | 0.415817 | 0.482951 | 0.001042 | 0.001296 | 0.001073 |
| front_extended_deque.test | RUN | 0.250691 | 0.624066 | 0.722608 | 0.001259 | 0.001508 | 0.001241 |
| back_extended_deque.test | RUN | 0.251246 | 0.615500 | 0.765145 | 0.001266 | 0.001264 | 0.001141 |
| make_list.test | RUN | 0.194345 | 0.506811 | 0.573012 | 0.001327 | 0.001437 | 0.001243 |
| make_vector.test | RUN | 0.193261 | 0.500059 | 0.550227 | 0.001268 | 0.001545 | 0.001208 |
| map.test | RUN | 0.260596 | 0.789259 | 0.829652 | 0.001423 | 0.001612 | 0.001166 |
| map_comparison.test | RUN | 0.191994 | 0.493655 | 0.553352 | 0.001362 | 0.001368 | 0.001153 |
| map_construction.test | RUN | 0.194904 | 0.474655 | 0.547834 | 0.001122 | 0.001225 | 0.001074 |
| map_copy.test | RUN | 0.226282 | 0.594616 | 0.681889 | 0.001364 | 0.001532 | 0.001106 |
| map_misc.test | RUN | 0.241084 | 0.608748 | 0.683039 | 0.001265 | 0.001501 | 0.001021 |
| map_move.test | RUN | 0.189965 | 0.514445 | 0.554446 | 0.001083 | 0.001693 | 0.001126 |
| map_mutate.test | RUN | 0.169813 | 0.398979 | 0.472715 | 0.001059 | 0.001304 | 0.001157 |
| map_tie.test | RUN | 0.177675 | 0.412216 | 0.488817 | 0.001270 | 0.001253 | 0.001148 |
| nil.test | RUN | 0.119862 | 0.286173 | 0.328669 | 0.001342 | 0.001598 | 0.001146 |
| nview.test | RUN | 0.233636 | 0.592341 | 0.707731 | 0.001300 | 0.001669 | 0.001138 |
| reverse_view.test | RUN | 0.319866 | 1.010496 | 1.029872 | 0.001397 | 0.001441 | 0.001121 |
| segmented_iterator_range.test | RUN | 0.368596 | 1.208969 | 1.281366 | 0.001304 | 0.001386 | 0.001200 |
| set.test | RUN | 0.232838 | 0.667393 | 0.724057 | 0.001244 | 0.001620 | 0.001109 |
| single_view.test | RUN | 0.210941 | 0.609987 | 0.653036 | 0.001465 | 0.001280 | 0.001105 |
| std_pair.test | RUN | 0.274279 | 0.783424 | 0.861017 | 0.001416 | 0.001453 | 0.001291 |
| boost_array.test | RUN | 0.222807 | 0.529240 | 0.626317 | 0.001481 | 0.001480 | 0.001216 |
| array.test | RUN | 0.220101 | 0.528235 | 0.624913 | 0.001337 | 0.001291 | 0.001200 |
| std_array.test | RUN | 0.221926 | 0.541564 | 0.638694 | 0.001284 | 0.001225 | 0.001097 |
| tuple_comparison.test | RUN | 0.202272 | 0.508264 | 0.583269 | 0.001335 | 0.001458 | 0.001112 |
| tuple_construction.test | RUN | 0.205407 | 0.504635 | 0.592488 | 0.001434 | 0.001478 | 0.001111 |
| tuple_conversion.test | RUN | 0.462591 | 1.607844 | 1.966047 | 0.001172 | 0.001265 | 0.001114 |
| tuple_copy.test | RUN | 0.299182 | 0.914435 | 1.025737 | 0.001473 | 0.001544 | 0.001176 |
| tuple_element.test | RUN | 0.188180 | 0.461703 | 0.527655 | 0.001399 | 0.001390 | 0.001145 |
| tuple_make.test | RUN | 0.209403 | 0.525654 | 0.582461 | 0.001362 | 0.001511 | 0.001060 |
| tuple_misc.test | RUN | 0.257890 | 0.638619 | 0.734713 | 0.001387 | 0.001381 | 0.001093 |
| tuple_mutate.test | RUN | 0.182535 | 0.437496 | 0.511470 | 0.001494 | 0.001557 | 0.001260 |
| tuple_nest.test | RUN | 0.788705 | 3.346207 | 3.731533 | 0.001211 | 0.001573 | 0.001157 |
| tuple_hash.test | RUN | 0.262605 | 0.934567 | 0.765300 | 0.001476 | 0.001620 | 0.001167 |
| tuple_tie.test | RUN | 0.196057 | 0.464510 | 0.561647 | 0.001465 | 0.001373 | 0.001190 |
| tuple_traits__maybe_variadic.test | RUN | 0.205490 | 0.580529 | 0.612371 | 0.001260 | 0.001557 | 0.001111 |
| tuple_traits__no_variadic.test | RUN | 0.232179 | 0.603702 | 0.642099 | 0.001299 | 0.001639 | 0.001293 |
| transform_view.test | RUN | 0.310320 | 0.996868 | 1.044375 | 0.001256 | 0.001276 | 0.001358 |
| identity_view.test | RUN | 0.294977 | 0.915194 | 0.996159 | 0.001345 | 0.001268 | 0.001377 |
| vector_comparison.test | RUN | 0.188560 | 0.493009 | 0.567383 | 0.001164 | 0.001580 | 0.001198 |
| vector_construction.test | RUN | 0.187552 | 0.465862 | 0.597069 | 0.001201 | 0.001391 | 0.001157 |
| vector_conversion.test | RUN | 0.559591 | 2.123217 | 2.509054 | 0.001565 | 0.001546 | 0.001090 |
| vector_copy.test | RUN | 0.288579 | 0.904574 | 1.013262 | 0.001108 | 0.001571 | 0.001118 |
| vector_iterator.test | RUN | 0.185280 | 0.469692 | 0.512824 | 0.001224 | 0.001395 | 0.001165 |
| vector_make.test | RUN | 0.193180 | 0.497488 | 0.558861 | 0.001266 | 0.001641 | 0.001153 |
| vector_misc.test | RUN | 0.249660 | 0.605146 | 0.742839 | 0.001002 | 0.001304 | 0.001112 |
| vector_move.test | RUN | 0.190757 | 0.519811 | 0.545177 | 0.001217 | 0.001400 | 0.001299 |
| vector_mutate.test | RUN | 0.171814 | 0.404798 | 0.475592 | 0.001398 | 0.001496 | 0.001227 |
| vector_n.test | RUN | 0.212853 | 0.518892 | 0.650495 | 0.001487 | 0.001579 | 0.001282 |
| vector_nest.test | RUN | 0.795616 | 3.488549 | 3.714931 | 0.001311 | 0.001668 | 0.001135 |
| vector_hash.test | RUN | 0.253814 | 0.925122 | 0.732613 | 0.001194 | 0.001418 | 0.001124 |
| vector_tie.test | RUN | 0.184123 | 0.456488 | 0.540417 | 0.001278 | 0.001527 | 0.001182 |
| vector_traits__maybe_variadic.test | RUN | 0.195152 | 0.505340 | 0.543401 | 0.001372 | 0.001445 | 0.001158 |
| vector_traits__no_variadic.test | RUN | 0.209571 | 0.563053 | 0.567688 | 0.001338 | 0.001522 | 0.001208 |
| vector_value_at.test | RUN | 0.176786 | 0.410925 | 0.506727 | 0.001124 | 0.001538 | 0.001165 |
| zip_view.test | RUN | 0.364666 | 1.028821 | 1.241012 | 0.001534 | 0.001392 | 0.001135 |
| zip_view2.test | RUN | 0.292438 | 0.798271 | 0.959518 | 0.001185 | 0.001359 | 0.001092 |
| zip_view_ignore.test | RUN | 0.273768 | 0.728489 | 0.889113 | 0.001327 | 0.001453 | 0.001297 |
| repetitive_view.test | RUN | 0.474153 | 1.340658 | 1.669063 | 0.001075 | 0.001406 | 0.001056 |
| deduce_sequence.test | RUN | 0.220910 | 0.558924 | 0.656288 | 0.001336 | 0.001443 | 0.001342 |
| adapt_adt_named.test | RUN | 0.269614 | 0.795304 | 0.899838 | 0.001286 | 0.001584 | 0.001195 |
| adapt_adt_named_empty.test | RUN | 0.234838 | 0.636785 | 0.698210 | 0.001191 | 0.001609 | 0.001141 |
| adapt_adt.test | RUN | 0.303944 | 1.052993 | 1.009552 | 0.001448 | 0.001443 | 0.001233 |
| adapt_adt_empty.test | RUN | 0.229897 | 0.636496 | 0.698012 | 0.001421 | 0.001642 | 0.001233 |
| adapt_assoc_adt_named.test | RUN | 0.300739 | 0.833676 | 0.903430 | 0.001186 | 0.001434 | 0.001146 |
| adapt_assoc_adt_named_empty.test | RUN | 0.232907 | 0.619411 | 0.692149 | 0.001288 | 0.001356 | 0.001218 |
| adapt_assoc_adt.test | RUN | 0.308664 | 0.857828 | 0.951567 | 0.001052 | 0.001316 | 0.001164 |
| adapt_assoc_adt_empty.test | RUN | 0.233567 | 0.627302 | 0.690683 | 0.001396 | 0.001274 | 0.001133 |
| adapt_assoc_struct_named.test | RUN | 0.298164 | 0.812095 | 0.888304 | 0.001267 | 0.001626 | 0.001077 |
| adapt_assoc_struct_named_empty.test | RUN | 0.231230 | 0.630311 | 0.689606 | 0.001338 | 0.001543 | 0.001079 |
| adapt_assoc_struct.test | RUN | 0.264544 | 0.777039 | 0.835921 | 0.001211 | 0.001660 | 0.001145 |
| adapt_assoc_struct_empty.test | RUN | 0.228800 | 0.628251 | 0.689503 | 0.001397 | 0.001319 | 0.001019 |
| adapt_assoc_tpl_adt.test | RUN | 0.317831 | 0.886700 | 0.960401 | 0.001228 | 0.001486 | 0.001137 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.234533 | 0.633197 | 0.690371 | 0.001296 | 0.001513 | 0.001202 |
| adapt_assoc_tpl_struct.test | RUN | 0.261466 | 0.764316 | 0.808894 | 0.001332 | 0.001185 | 0.001107 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.228841 | 0.634035 | 0.698776 | 0.001305 | 0.001412 | 0.001036 |
| adapt_struct_named.test | RUN | 0.265085 | 0.774989 | 0.818634 | 0.001337 | 0.001444 | 0.001270 |
| adapt_struct_named_empty.test | RUN | 0.237852 | 0.628828 | 0.687174 | 0.001347 | 0.001390 | 0.001071 |
| adapt_struct.test | RUN | 0.291984 | 0.883982 | 0.929999 | 0.001458 | 0.001446 | 0.001238 |
| adapt_struct_empty.test | RUN | 0.232605 | 0.631536 | 0.694458 | 0.001304 | 0.001564 | 0.001302 |
| adapt_tpl_adt.test | RUN | 0.301254 | 1.027619 | 0.979379 | 0.001201 | 0.001430 | 0.001136 |
| adapt_tpl_adt_empty.test | RUN | 0.233381 | 0.643109 | 0.692930 | 0.001351 | 0.001354 | 0.001158 |
| adapt_tpl_struct.test | RUN | 0.248042 | 0.722165 | 0.766719 | 0.001592 | 0.001325 | 0.001163 |
| adapt_tpl_struct_empty.test | RUN | 0.229980 | 0.632821 | 0.697722 | 0.001394 | 0.001426 | 0.001269 |
| adt_attribute_proxy.test | RUN | 0.265243 | 0.624951 | 0.724850 | 0.001274 | 0.001534 | 0.001290 |
| define_struct.test | RUN | 0.322862 | 0.874737 | 0.979327 | 0.001279 | 0.001504 | 0.001156 |
| define_struct_empty.test | RUN | 0.276183 | 0.707343 | 0.797332 | 0.001401 | 0.001125 | 0.001142 |
| define_struct_move.test | RUN | 0.177402 | 0.402134 | 0.466584 | 0.001512 | 0.001366 | 0.001185 |
| define_struct_inline.test | RUN | 0.340744 | 1.063930 | 1.112367 | 0.001199 | 0.001372 | 0.001148 |
| define_struct_inline_empty.test | RUN | 0.279241 | 0.733222 | 0.804143 | 0.001313 | 0.001320 | 0.001350 |
| define_struct_inline_move.test | RUN | 0.182137 | 0.398153 | 0.486364 | 0.001368 | 0.001347 | 0.001181 |
| define_assoc_struct.test | RUN | 0.302863 | 0.829722 | 0.942964 | 0.001513 | 0.001478 | 0.001120 |
| define_assoc_struct_empty.test | RUN | 0.276531 | 0.710938 | 0.808170 | 0.001269 | 0.001561 | 0.001126 |
| define_assoc_struct_move.test | RUN | 0.180508 | 0.391816 | 0.476428 | 0.001298 | 0.001438 | 0.001093 |
| define_tpl_struct.test | RUN | 0.307964 | 0.838796 | 0.916562 | 0.001361 | 0.001142 | 0.001178 |
| define_tpl_struct_empty.test | RUN | 0.273143 | 0.721863 | 0.807774 | 0.001272 | 0.001261 | 0.001130 |
| define_tpl_struct_move.test | RUN | 0.174713 | 0.405163 | 0.481945 | 0.001444 | 0.001528 | 0.001163 |
| define_tpl_struct_inline.test | RUN | 0.323438 | 0.982429 | 1.022910 | 0.001263 | 0.001402 | 0.001154 |
| define_tpl_struct_inline_empty.test | RUN | 0.274942 | 0.712110 | 0.793611 | 0.001432 | 0.001248 | 0.001183 |
| define_tpl_struct_inline_move.test | RUN | 0.177505 | 0.414641 | 0.480206 | 0.001270 | 0.001565 | 0.001210 |
| define_assoc_tpl_struct.test | RUN | 0.306230 | 0.854521 | 0.956421 | 0.001379 | 0.001473 | 0.001115 |
| define_assoc_tpl_struct_empty.test | RUN | 0.276159 | 0.720946 | 0.796312 | 0.001464 | 0.001551 | 0.001136 |
| define_assoc_tpl_struct_move.test | RUN | 0.174693 | 0.406495 | 0.481517 | 0.001202 | 0.001304 | 0.001069 |
| std_tuple.test | RUN | 0.183453 | 0.449210 | 0.524826 | 0.001231 | 0.001366 | 0.001088 |
| std_tuple_iterator.test | RUN | 0.187288 | 0.481449 | 0.528037 | 0.001492 | 0.001449 | 0.001073 |
| ref_vector.test | RUN | 0.203995 | 0.482873 | 0.571803 | 0.001268 | 0.001584 | 0.001158 |
| flatten_view.test | RUN | 0.219274 | 0.615846 | 0.680366 | 0.001232 | 0.001304 | 0.001193 |
| github-159.test | COMPILE | 0.100432 | 0.216453 | 0.251153 | — | — | — |
| github-176.test | RUN | 0.205458 | 0.544729 | 0.578725 | 0.001382 | 0.001364 | 0.001156 |
| size.test | COMPILE | 0.171774 | 0.369494 | 0.445956 | — | — | — |
| fused.test | RUN | 0.242904 | 0.567428 | 0.670640 | 0.001222 | 0.001410 | 0.001109 |
| fused_function_object.test | RUN | 0.179625 | 0.430896 | 0.501103 | 0.001516 | 0.001219 | 0.001118 |
| fused_procedure.test | RUN | 0.232670 | 0.538089 | 0.634170 | 0.001137 | 0.001273 | 0.001130 |
| unfused.test | RUN | 0.191237 | 0.457626 | 0.522143 | 0.001350 | 0.001377 | 0.001078 |
| unfused_typed.test | RUN | 0.190670 | 0.486067 | 0.542241 | 0.001251 | 0.001333 | 0.001125 |
| make_fused.test | RUN | 0.244174 | 0.572948 | 0.652892 | 0.001183 | 0.001453 | 0.001078 |
| make_fused_function_object.test | RUN | 0.188840 | 0.427196 | 0.526270 | 0.001266 | 0.001380 | 0.001080 |
| make_fused_procedure.test | RUN | 0.236782 | 0.539930 | 0.648722 | 0.001430 | 0.001440 | 0.001105 |
| make_unfused.test | RUN | 0.188807 | 0.447454 | 0.514923 | 0.001413 | 0.001594 | 0.001132 |
| invoke.test | RUN | 0.491771 | 1.629640 | 1.795362 | 0.001369 | 0.001207 | 0.001102 |
| invoke_function_object.test | RUN | 0.228966 | 0.566602 | 0.663863 | 0.001436 | 0.001508 | 0.001174 |
| invoke_procedure.test | RUN | 0.380350 | 1.200759 | 1.328772 | 0.001319 | 0.001573 | 0.001205 |
| swap.test | RUN | 0.285561 | 0.737606 | 0.845859 | 0.001254 | 0.001319 | 0.001151 |
| is_sequence.test | COMPILE | 0.047009 | 0.100819 | 0.106442 | — | — | — |
| is_view.test | COMPILE | 0.046714 | 0.098329 | 0.106093 | — | — | — |
| pair_deque.test | COMPILE | 0.100558 | 0.229955 | 0.275295 | — | — | — |
| pair_list.test | COMPILE | 0.100096 | 0.224693 | 0.260143 | — | — | — |
| pair_map.test | COMPILE | 0.102719 | 0.228704 | 0.257226 | — | — | — |
| pair_set.test | COMPILE | 0.101952 | 0.232751 | 0.258044 | — | — | — |
| pair_vector.test | COMPILE | 0.104160 | 0.226845 | 0.251847 | — | — | — |
| pair_nest.test | COMPILE | 0.042317 | 0.094613 | 0.102117 | — | — | — |
| index_sequence.test | COMPILE | 0.035367 | 0.062769 | 0.072345 | — | — | — |
| and.test | COMPILE | 0.026344 | 0.048987 | 0.053725 | — | — | — |
| tag_of.test | COMPILE | 0.045469 | 0.095339 | 0.098625 | — | — | — |
| unused.test | COMPILE | 0.024298 | 0.061970 | 0.059851 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.044852 | 0.094064 | 0.099197 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.031390 | 0.083556 | 0.080256 | — | — | — |
| quick.test | RUN | 0.133745 | 0.312823 | 0.327791 | 0.000491 | 0.000948 | 0.000765 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.010×, 1.014× | 1.006× |
| clang | 1.006× | 1.001×, 1.011× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000802s | 0.000807s | 0.000812s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000785s | 0.000831s | 0.000794s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000803s | 0.000833s | 0.000798s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000810s | 0.000800s | 0.000795s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000805s | 0.000801s | 0.000827s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000800s | 0.000791s | 0.000794s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000803s | 0.000802s | 0.000820s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000798s | 0.000816s | 0.000820s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000797s | 0.000796s | 0.000838s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000809s | 0.000789s | 0.000825s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000825s | 0.000775s | 0.000809s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000797s | 0.000816s | 0.000829s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000824s | 0.000803s | 0.000794s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000786s | 0.000802s | 0.000810s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000819s | 0.000810s | 0.000791s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000804s | 0.000813s | 0.000782s | byte equality observed |
| adapt_struct.test | 10 | 0.000809s | 0.000824s | 0.000819s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000820s | 0.000797s | 0.000803s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000810s | 0.000818s | 0.000822s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000819s | 0.000807s | 0.000805s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000811s | 0.000801s | 0.000828s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000822s | 0.000819s | 0.000823s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000814s | 0.000822s | 0.000830s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000798s | 0.000806s | 0.000797s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000789s | 0.000785s | 0.000799s | byte equality observed |
| all.test | 10 | 0.000783s | 0.000775s | 0.000802s | byte equality observed |
| any.test | 10 | 0.000785s | 0.000788s | 0.000801s | byte equality observed |
| array.test | 10 | 0.000778s | 0.000801s | 0.000771s | byte equality observed |
| as_deque.test | 10 | 0.000807s | 0.000787s | 0.000807s | byte equality observed |
| as_list.test | 10 | 0.000809s | 0.000802s | 0.000825s | byte equality observed |
| as_map.test | 10 | 0.000822s | 0.000812s | 0.000797s | byte equality observed |
| as_map_assoc.test | 10 | 0.000806s | 0.000783s | 0.000809s | byte equality observed |
| as_set.test | 10 | 0.000823s | 0.000838s | 0.000821s | byte equality observed |
| as_vector.test | 10 | 0.000802s | 0.000815s | 0.000812s | byte equality observed |
| back_extended_deque.test | 10 | 0.000793s | 0.000810s | 0.000786s | byte equality observed |
| boost_array.test | 10 | 0.000772s | 0.000800s | 0.000794s | byte equality observed |
| boost_tuple.test | 10 | 0.000800s | 0.000827s | 0.000832s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000782s | 0.000805s | 0.000808s | byte equality observed |
| clear.test | 10 | 0.000784s | 0.000808s | 0.000808s | byte equality observed |
| cons.test | 10 | 0.000802s | 0.000844s | 0.000833s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000789s | 0.000826s | 0.000786s | byte equality observed |
| convert_deque.test | 10 | 0.000766s | 0.000821s | 0.000781s | byte equality observed |
| convert_list.test | 10 | 0.000796s | 0.000835s | 0.000800s | byte equality observed |
| convert_std_pair.test | 10 | 0.000800s | 0.000832s | 0.000806s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000816s | 0.000838s | 0.000785s | byte equality observed |
| convert_vector.test | 10 | 0.000808s | 0.000816s | 0.000803s | byte equality observed |
| copy.test | 10 | 0.000809s | 0.000807s | 0.000780s | byte equality observed |
| count.test | 10 | 0.000821s | 0.000788s | 0.000785s | byte equality observed |
| count_if.test | 10 | 0.000813s | 0.000799s | 0.000810s | byte equality observed |
| deduce_sequence.test | 10 | 0.000790s | 0.000813s | 0.000818s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000803s | 0.000850s | 0.000797s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000811s | 0.000820s | 0.000791s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000784s | 0.000791s | 0.000818s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000807s | 0.000822s | 0.000798s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000794s | 0.000815s | 0.000826s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000799s | 0.000785s | 0.000826s | byte equality observed |
| define_struct.test | 10 | 0.000798s | 0.000806s | 0.000826s | byte equality observed |
| define_struct_empty.test | 10 | 0.000792s | 0.000794s | 0.000796s | byte equality observed |
| define_struct_inline.test | 10 | 0.000802s | 0.000833s | 0.000822s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000794s | 0.000789s | 0.000782s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000788s | 0.000786s | 0.000805s | byte equality observed |
| define_struct_move.test | 10 | 0.000791s | 0.000806s | 0.000780s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000802s | 0.000809s | 0.000792s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000798s | 0.000806s | 0.000795s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000815s | 0.000803s | 0.000792s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000806s | 0.000837s | 0.000810s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000798s | 0.000790s | 0.000774s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000790s | 0.000798s | 0.000793s | byte equality observed |
| deque_comparison.test | 10 | 0.000794s | 0.000792s | 0.000804s | byte equality observed |
| deque_construction.test | 10 | 0.000795s | 0.000813s | 0.000776s | byte equality observed |
| deque_copy.test | 10 | 0.000809s | 0.000827s | 0.000761s | byte equality observed |
| deque_hash.test | 10 | 0.000791s | 0.000786s | 0.000811s | byte equality observed |
| deque_iterator.test | 10 | 0.000787s | 0.000788s | 0.000792s | byte equality observed |
| deque_make.test | 10 | 0.000774s | 0.000776s | 0.000775s | byte equality observed |
| deque_misc.test | 10 | 0.000813s | 0.000798s | 0.000796s | byte equality observed |
| deque_move.test | 10 | 0.000823s | 0.000798s | 0.000790s | byte equality observed |
| deque_mutate.test | 10 | 0.000775s | 0.000824s | 0.000799s | byte equality observed |
| deque_nest.test | 10 | 0.000799s | 0.000784s | 0.000793s | byte equality observed |
| deque_tie.test | 10 | 0.000773s | 0.000798s | 0.000798s | byte equality observed |
| deque_value_at.test | 10 | 0.000781s | 0.000783s | 0.000807s | byte equality observed |
| erase.test | 10 | 0.000806s | 0.000830s | 0.000848s | byte equality observed |
| erase_key.test | 10 | 0.000820s | 0.000815s | 0.000850s | byte equality observed |
| filter.test | 10 | 0.000776s | 0.000841s | 0.000822s | byte equality observed |
| filter_if.test | 10 | 0.000816s | 0.000846s | 0.000851s | byte equality observed |
| filter_view.test | 10 | 0.000820s | 0.000828s | 0.000848s | byte equality observed |
| find.test | 10 | 0.000814s | 0.000820s | 0.000841s | byte equality observed |
| find_if.test | 10 | 0.000790s | 0.000823s | 0.000817s | byte equality observed |
| flatten.test | 10 | 0.000803s | 0.000816s | 0.000812s | byte equality observed |
| flatten_view.test | 10 | 0.000798s | 0.000817s | 0.000796s | byte equality observed |
| fold.test | 10 | 0.000814s | 0.000845s | 0.000814s | byte equality observed |
| for_each.test | 10 | 0.000850s | 0.000842s | 0.000843s | byte equality observed |
| front_extended_deque.test | 10 | 0.000814s | 0.000802s | 0.000788s | byte equality observed |
| fused.test | 10 | 0.000806s | 0.000783s | 0.000797s | byte equality observed |
| fused_function_object.test | 10 | 0.000800s | 0.000796s | 0.000796s | byte equality observed |
| fused_procedure.test | 10 | 0.000789s | 0.000811s | 0.000800s | byte equality observed |
| github-176.test | 10 | 0.000786s | 0.000837s | 0.000791s | byte equality observed |
| hash.test | 10 | 0.000795s | 0.000845s | 0.000805s | byte equality observed |
| identity_view.test | 10 | 0.000838s | 0.000850s | 0.000801s | byte equality observed |
| insert.test | 10 | 0.000825s | 0.000866s | 0.000815s | byte equality observed |
| insert_range.test | 10 | 0.000822s | 0.000795s | 0.000813s | byte equality observed |
| invoke.test | 10 | 0.000778s | 0.000786s | 0.000790s | byte equality observed |
| invoke_function_object.test | 10 | 0.000796s | 0.000808s | 0.000788s | byte equality observed |
| invoke_procedure.test | 10 | 0.000778s | 0.000818s | 0.000794s | byte equality observed |
| io.test | 10 | 0.000887s | 0.000896s | 0.000884s | byte equality observed |
| iter_fold.test | 10 | 0.000810s | 0.000807s | 0.000803s | byte equality observed |
| iterator_range.test | 10 | 0.000805s | 0.000825s | 0.000814s | byte equality observed |
| join.test | 10 | 0.000791s | 0.000795s | 0.000827s | byte equality observed |
| joint_view.test | 10 | 0.000822s | 0.000824s | 0.000828s | byte equality observed |
| list_comparison.test | 10 | 0.000790s | 0.000785s | 0.000823s | byte equality observed |
| list_construction.test | 10 | 0.000784s | 0.000806s | 0.000782s | byte equality observed |
| list_copy.test | 10 | 0.000783s | 0.000800s | 0.000769s | byte equality observed |
| list_hash.test | 10 | 0.000798s | 0.000811s | 0.000791s | byte equality observed |
| list_iterator.test | 10 | 0.000807s | 0.000810s | 0.000791s | byte equality observed |
| list_make.test | 10 | 0.000791s | 0.000790s | 0.000773s | byte equality observed |
| list_misc.test | 10 | 0.000813s | 0.000797s | 0.000814s | byte equality observed |
| list_mutate.test | 10 | 0.000797s | 0.000774s | 0.000809s | byte equality observed |
| list_nest.test | 10 | 0.000788s | 0.000794s | 0.000780s | byte equality observed |
| list_tie.test | 10 | 0.000789s | 0.000800s | 0.000765s | byte equality observed |
| list_value_at.test | 10 | 0.000775s | 0.000804s | 0.000797s | byte equality observed |
| make_fused.test | 10 | 0.000799s | 0.000828s | 0.000798s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000794s | 0.000815s | 0.000787s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000793s | 0.000804s | 0.000779s | byte equality observed |
| make_list.test | 10 | 0.000811s | 0.000816s | 0.000800s | byte equality observed |
| make_unfused.test | 10 | 0.000804s | 0.000803s | 0.000807s | byte equality observed |
| make_vector.test | 10 | 0.000809s | 0.000818s | 0.000773s | byte equality observed |
| map.test | 10 | 0.000828s | 0.000796s | 0.000806s | byte equality observed |
| map_comparison.test | 10 | 0.000807s | 0.000788s | 0.000786s | byte equality observed |
| map_construction.test | 10 | 0.000804s | 0.000782s | 0.000790s | byte equality observed |
| map_copy.test | 10 | 0.000803s | 0.000795s | 0.000820s | byte equality observed |
| map_misc.test | 10 | 0.000817s | 0.000823s | 0.000849s | byte equality observed |
| map_move.test | 10 | 0.000788s | 0.000822s | 0.000817s | byte equality observed |
| map_mutate.test | 10 | 0.000803s | 0.000835s | 0.000813s | byte equality observed |
| map_tie.test | 10 | 0.000780s | 0.000820s | 0.000818s | byte equality observed |
| move.test | 10 | 0.000796s | 0.000832s | 0.000821s | byte equality observed |
| nil.test | 10 | 0.000812s | 0.000788s | 0.000832s | byte equality observed |
| none.test | 10 | 0.000799s | 0.000780s | 0.000817s | byte equality observed |
| nview.test | 10 | 0.000812s | 0.000795s | 0.000793s | byte equality observed |
| pop_back.test | 10 | 0.000806s | 0.000837s | 0.000805s | byte equality observed |
| pop_front.test | 10 | 0.000826s | 0.000804s | 0.000798s | byte equality observed |
| push_back.test | 10 | 0.000811s | 0.000833s | 0.000795s | byte equality observed |
| push_front.test | 10 | 0.000811s | 0.000815s | 0.000804s | byte equality observed |
| quick.test | 10 | 0.000367s | 0.000768s | 0.000791s | byte equality observed |
| ref_vector.test | 10 | 0.000808s | 0.000782s | 0.000818s | byte equality observed |
| remove.test | 10 | 0.000819s | 0.000795s | 0.000842s | byte equality observed |
| remove_if.test | 10 | 0.000809s | 0.000808s | 0.000860s | byte equality observed |
| repetitive_view.test | 10 | 0.000808s | 0.000798s | 0.000771s | byte equality observed |
| replace.test | 10 | 0.000800s | 0.000814s | 0.000811s | byte equality observed |
| replace_if.test | 10 | 0.000828s | 0.000847s | 0.000823s | byte equality observed |
| reverse.test | 10 | 0.000826s | 0.000854s | 0.000799s | byte equality observed |
| reverse_fold.test | 10 | 0.000813s | 0.000842s | 0.000789s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000811s | 0.000824s | 0.000818s | byte equality observed |
| reverse_view.test | 10 | 0.000814s | 0.000826s | 0.000798s | byte equality observed |
| segmented_find.test | 10 | 0.000779s | 0.000810s | 0.000804s | byte equality observed |
| segmented_find_if.test | 10 | 0.000802s | 0.000792s | 0.000804s | byte equality observed |
| segmented_fold.test | 10 | 0.000831s | 0.000806s | 0.000808s | byte equality observed |
| segmented_for_each.test | 10 | 0.000794s | 0.000797s | 0.000803s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000841s | 0.000831s | 0.000840s | byte equality observed |
| set.test | 10 | 0.000832s | 0.000822s | 0.000820s | byte equality observed |
| single_view.test | 10 | 0.000811s | 0.000821s | 0.000815s | byte equality observed |
| std_array.test | 10 | 0.000790s | 0.000802s | 0.000772s | byte equality observed |
| std_pair.test | 10 | 0.000819s | 0.000791s | 0.000796s | byte equality observed |
| std_tuple.test | 10 | 0.000781s | 0.000822s | 0.000799s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000785s | 0.000811s | 0.000794s | byte equality observed |
| swap.test | 10 | 0.000779s | 0.000796s | 0.000830s | byte equality observed |
| transform.test | 10 | 0.000791s | 0.000791s | 0.000822s | byte equality observed |
| transform_view.test | 10 | 0.000794s | 0.000823s | 0.000833s | byte equality observed |
| tuple_comparison.test | 10 | 0.000780s | 0.000819s | 0.000794s | byte equality observed |
| tuple_construction.test | 10 | 0.000780s | 0.000818s | 0.000814s | byte equality observed |
| tuple_conversion.test | 10 | 0.000781s | 0.000809s | 0.000821s | byte equality observed |
| tuple_copy.test | 10 | 0.000774s | 0.000833s | 0.000816s | byte equality observed |
| tuple_element.test | 10 | 0.000793s | 0.000820s | 0.000807s | byte equality observed |
| tuple_hash.test | 10 | 0.000817s | 0.000793s | 0.000805s | byte equality observed |
| tuple_make.test | 10 | 0.000789s | 0.000800s | 0.000798s | byte equality observed |
| tuple_misc.test | 10 | 0.000806s | 0.000822s | 0.000815s | byte equality observed |
| tuple_mutate.test | 10 | 0.000814s | 0.000816s | 0.000810s | byte equality observed |
| tuple_nest.test | 10 | 0.000808s | 0.000808s | 0.000807s | byte equality observed |
| tuple_tie.test | 10 | 0.000782s | 0.000820s | 0.000806s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000792s | 0.000823s | 0.000813s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000788s | 0.000795s | 0.000834s | byte equality observed |
| unfused.test | 10 | 0.000785s | 0.000817s | 0.000838s | byte equality observed |
| unfused_typed.test | 10 | 0.000777s | 0.000804s | 0.000822s | byte equality observed |
| vector_comparison.test | 10 | 0.000790s | 0.000796s | 0.000817s | byte equality observed |
| vector_construction.test | 10 | 0.000798s | 0.000779s | 0.000814s | byte equality observed |
| vector_conversion.test | 10 | 0.000791s | 0.000773s | 0.000792s | byte equality observed |
| vector_copy.test | 10 | 0.000792s | 0.000763s | 0.000781s | byte equality observed |
| vector_hash.test | 10 | 0.000804s | 0.000805s | 0.000789s | byte equality observed |
| vector_iterator.test | 10 | 0.000788s | 0.000796s | 0.000794s | byte equality observed |
| vector_make.test | 10 | 0.000788s | 0.000793s | 0.000786s | byte equality observed |
| vector_misc.test | 10 | 0.000790s | 0.000782s | 0.000771s | byte equality observed |
| vector_move.test | 10 | 0.000790s | 0.000818s | 0.000795s | byte equality observed |
| vector_mutate.test | 10 | 0.000793s | 0.000802s | 0.000806s | byte equality observed |
| vector_n.test | 10 | 0.000789s | 0.000800s | 0.000832s | byte equality observed |
| vector_nest.test | 10 | 0.000793s | 0.000812s | 0.000807s | byte equality observed |
| vector_tie.test | 10 | 0.000773s | 0.000791s | 0.000779s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000786s | 0.000823s | 0.000803s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000806s | 0.000787s | 0.000759s | byte equality observed |
| vector_value_at.test | 10 | 0.000789s | 0.000779s | 0.000768s | byte equality observed |
| zip.test | 10 | 0.000801s | 0.000789s | 0.000786s | byte equality observed |
| zip2.test | 10 | 0.000803s | 0.000766s | 0.000808s | byte equality observed |
| zip_ignore.test | 10 | 0.000818s | 0.000781s | 0.000809s | byte equality observed |
| zip_view.test | 10 | 0.000787s | 0.000773s | 0.000798s | byte equality observed |
| zip_view2.test | 10 | 0.000783s | 0.000772s | 0.000797s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000785s | 0.000775s | 0.000764s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
