# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.275486 | 0.615992 | 0.806566 | 0.001050 | 0.001049 | 0.001140 |
| any.test | RUN | 0.266608 | 0.585225 | 0.760988 | 0.001085 | 0.001251 | 0.001405 |
| clear.test | RUN | 0.200692 | 0.551523 | 0.626383 | 0.001126 | 0.001320 | 0.001377 |
| copy.test | RUN | 0.168034 | 0.414291 | 0.506828 | 0.001388 | 0.001083 | 0.001173 |
| count.test | RUN | 0.183188 | 0.460816 | 0.572535 | 0.001042 | 0.001081 | 0.001075 |
| count_if.test | RUN | 0.173289 | 0.421946 | 0.522775 | 0.001196 | 0.001134 | 0.001259 |
| erase.test | RUN | 0.255383 | 0.754231 | 0.851268 | 0.001104 | 0.001440 | 0.000998 |
| erase_key.test | RUN | 0.247349 | 0.748700 | 0.807141 | 0.001122 | 0.001192 | 0.001176 |
| filter.test | RUN | 0.219744 | 0.637573 | 0.729851 | 0.001315 | 0.001235 | 0.001372 |
| filter_if.test | RUN | 0.247770 | 0.749072 | 0.848972 | 0.001229 | 0.001281 | 0.001210 |
| find.test | RUN | 0.212671 | 0.507644 | 0.645516 | 0.001124 | 0.001223 | 0.001282 |
| find_if.test | RUN | 0.198626 | 0.469405 | 0.591217 | 0.001225 | 0.001178 | 0.001308 |
| fold.test | RUN | 0.221658 | 0.581948 | 0.732611 | 0.001361 | 0.001378 | 0.001201 |
| for_each.test | RUN | 0.198777 | 0.523829 | 0.636266 | 0.001335 | 0.001343 | 0.001124 |
| insert.test | RUN | 0.297896 | 0.937087 | 1.036736 | 0.001076 | 0.001337 | 0.001436 |
| insert_range.test | RUN | 0.289614 | 0.944621 | 1.043246 | 0.001271 | 0.001257 | 0.001110 |
| iter_fold.test | RUN | 0.332940 | 0.867907 | 1.214339 | 0.001187 | 0.001391 | 0.001282 |
| move.test | RUN | 0.171885 | 0.418952 | 0.508772 | 0.001263 | 0.001023 | 0.001068 |
| none.test | RUN | 0.269932 | 0.602821 | 0.780148 | 0.001073 | 0.001297 | 0.001244 |
| pop_back.test | RUN | 0.275075 | 0.821726 | 0.912640 | 0.001159 | 0.001239 | 0.001368 |
| pop_front.test | RUN | 0.223679 | 0.666339 | 0.742795 | 0.001140 | 0.001082 | 0.001152 |
| push_back.test | RUN | 0.284479 | 0.950795 | 1.003107 | 0.001208 | 0.001328 | 0.001195 |
| push_front.test | RUN | 0.254172 | 0.796510 | 0.850141 | 0.001220 | 0.001296 | 0.001004 |
| remove.test | RUN | 0.282340 | 0.884444 | 0.987222 | 0.001182 | 0.001241 | 0.001136 |
| remove_if.test | RUN | 0.252051 | 0.741257 | 0.856872 | 0.001235 | 0.001484 | 0.000822 |
| replace.test | RUN | 0.246317 | 0.730782 | 0.804216 | 0.001206 | 0.001367 | 0.001274 |
| replace_if.test | RUN | 0.238024 | 0.732926 | 0.783165 | 0.001245 | 0.001300 | 0.001294 |
| reverse_fold.test | RUN | 0.356848 | 0.986586 | 1.338647 | 0.001089 | 0.001176 | 0.001153 |
| reverse_iter_fold.test | RUN | 0.364786 | 1.023830 | 1.405393 | 0.001095 | 0.001310 | 0.000842 |
| reverse.test | RUN | 0.241528 | 0.753059 | 0.810355 | 0.001240 | 0.001268 | 0.001114 |
| segmented_for_each.test | RUN | 0.405991 | 1.420544 | 1.649477 | 0.001070 | 0.001430 | 0.001158 |
| segmented_find.test | RUN | 0.255797 | 0.728177 | 0.932607 | 0.001132 | 0.001260 | 0.001318 |
| segmented_find_if.test | RUN | 0.249226 | 0.735299 | 0.915405 | 0.001089 | 0.001131 | 0.001198 |
| segmented_fold.test | RUN | 0.313185 | 0.987884 | 1.171963 | 0.001108 | 0.001290 | 0.001178 |
| transform.test | RUN | 0.251444 | 0.792686 | 0.859756 | 0.001260 | 0.001334 | 0.001262 |
| join.test | RUN | 0.186115 | 0.475796 | 0.594798 | 0.001295 | 0.001266 | 0.001263 |
| zip.test | RUN | 0.312508 | 0.882981 | 1.123995 | 0.001133 | 0.001234 | 0.001300 |
| zip2.test | RUN | 0.313547 | 0.871354 | 1.072474 | 0.001093 | 0.001328 | 0.001224 |
| zip_ignore.test | RUN | 0.237687 | 0.579570 | 0.713320 | 0.001217 | 0.001190 | 0.001096 |
| flatten.test | RUN | 0.222455 | 0.662466 | 0.735196 | 0.001142 | 0.001279 | 0.001197 |
| ticket-5490.test | COMPILE | 0.118987 | 0.279249 | 0.327183 | — | — | — |
| as_deque.test | RUN | 0.223878 | 0.620960 | 0.785445 | 0.001245 | 0.001279 | 0.001261 |
| as_list.test | RUN | 0.260264 | 0.781690 | 0.849124 | 0.001272 | 0.001110 | 0.001145 |
| as_map.test | RUN | 0.259612 | 0.759740 | 0.854181 | 0.001134 | 0.001359 | 0.001161 |
| as_map_assoc.test | RUN | 0.246547 | 0.705196 | 0.803070 | 0.001116 | 0.001470 | 0.001181 |
| as_set.test | RUN | 0.286185 | 0.889965 | 1.005431 | 0.001372 | 0.001369 | 0.001012 |
| as_vector.test | RUN | 0.255915 | 0.790125 | 0.888974 | 0.001077 | 0.001509 | 0.001094 |
| boost_tuple.test | RUN | 0.264262 | 0.783174 | 0.846967 | 0.001063 | 0.001316 | 0.001121 |
| boost_tuple_iterator.test | RUN | 0.173283 | 0.449538 | 0.518796 | 0.001199 | 0.001232 | 0.001143 |
| cons.test | RUN | 0.326977 | 0.887175 | 1.026183 | 0.001083 | 0.001011 | 0.001257 |
| convert_boost_tuple.test | RUN | 0.204266 | 0.685258 | 0.678467 | 0.001259 | 0.001329 | 0.001217 |
| convert_deque.test | RUN | 0.200369 | 0.664316 | 0.670034 | 0.000885 | 0.001212 | 0.001209 |
| convert_list.test | RUN | 0.205931 | 0.678249 | 0.669131 | 0.001137 | 0.001230 | 0.001010 |
| convert_std_pair.test | RUN | 0.216337 | 0.679090 | 0.681781 | 0.001129 | 0.001185 | 0.001161 |
| convert_std_tuple.test | RUN | 0.205141 | 0.659675 | 0.674446 | 0.001369 | 0.001368 | 0.001310 |
| convert_vector.test | RUN | 0.203488 | 0.656134 | 0.666600 | 0.001098 | 0.001086 | 0.001165 |
| filter_view.test | RUN | 0.246279 | 0.703520 | 0.792633 | 0.001089 | 0.001242 | 0.001126 |
| hash.test | RUN | 0.242606 | 0.634092 | 0.762604 | 0.001316 | 0.001357 | 0.001115 |
| io.test | RUN | 0.279614 | 0.921367 | 0.921677 | 0.001258 | 0.001499 | 0.001423 |
| iterator_range.test | RUN | 0.239215 | 0.676413 | 0.748135 | 0.001123 | 0.001380 | 0.001094 |
| joint_view.test | RUN | 0.319096 | 1.127175 | 1.159812 | 0.001255 | 0.001236 | 0.001275 |
| list_comparison.test | RUN | 0.173606 | 0.476765 | 0.544597 | 0.001380 | 0.001359 | 0.001100 |
| list_construction.test | RUN | 0.171872 | 0.438439 | 0.546876 | 0.001220 | 0.001109 | 0.001142 |
| list_copy.test | RUN | 0.260033 | 0.820809 | 0.935297 | 0.001116 | 0.001374 | 0.001116 |
| list_iterator.test | RUN | 0.173038 | 0.444563 | 0.532342 | 0.001065 | 0.001209 | 0.001199 |
| list_hash.test | RUN | 0.234450 | 0.937704 | 0.761666 | 0.001118 | 0.001226 | 0.001113 |
| list_make.test | RUN | 0.186728 | 0.500860 | 0.573636 | 0.001193 | 0.001312 | 0.001136 |
| list_misc.test | RUN | 0.235466 | 0.574612 | 0.703341 | 0.001028 | 0.001254 | 0.001068 |
| list_mutate.test | RUN | 0.170016 | 0.394488 | 0.477183 | 0.001114 | 0.001131 | 0.001125 |
| list_nest.test | RUN | 0.326151 | 1.130124 | 1.316321 | 0.001067 | 0.001183 | 0.001185 |
| list_tie.test | RUN | 0.174096 | 0.439571 | 0.542864 | 0.001224 | 0.001340 | 0.001129 |
| list_value_at.test | RUN | 0.166952 | 0.426854 | 0.500902 | 0.001183 | 0.001286 | 0.000841 |
| deque_comparison.test | RUN | 0.173469 | 0.462773 | 0.535054 | 0.001119 | 0.001223 | 0.001119 |
| deque_construction.test | RUN | 0.177046 | 0.440193 | 0.572477 | 0.001177 | 0.001212 | 0.001214 |
| deque_copy.test | RUN | 0.252706 | 0.764932 | 0.858321 | 0.001197 | 0.001282 | 0.001234 |
| deque_iterator.test | RUN | 0.171413 | 0.474409 | 0.536120 | 0.001232 | 0.001245 | 0.001249 |
| deque_hash.test | RUN | 0.244944 | 0.888950 | 0.757857 | 0.000995 | 0.001283 | 0.001126 |
| deque_is_constructible.test | COMPILE | 0.093579 | 0.205823 | 0.246928 | — | — | — |
| deque_make.test | RUN | 0.175472 | 0.468134 | 0.576778 | 0.001198 | 0.001316 | 0.001219 |
| deque_misc.test | RUN | 0.234058 | 0.585983 | 0.700782 | 0.001065 | 0.001368 | 0.001118 |
| deque_move.test | RUN | 0.182441 | 0.492532 | 0.534693 | 0.001271 | 0.001159 | 0.001096 |
| deque_mutate.test | RUN | 0.160678 | 0.391208 | 0.477201 | 0.001257 | 0.001357 | 0.001088 |
| deque_nest.test | RUN | 0.483065 | 1.840797 | 2.121598 | 0.001289 | 0.001197 | 0.001172 |
| deque_tie.test | RUN | 0.169567 | 0.415954 | 0.512701 | 0.001259 | 0.001419 | 0.001136 |
| deque_value_at.test | RUN | 0.165339 | 0.407759 | 0.480447 | 0.001255 | 0.001231 | 0.001100 |
| front_extended_deque.test | RUN | 0.240006 | 0.610041 | 0.734824 | 0.001075 | 0.001585 | 0.001192 |
| back_extended_deque.test | RUN | 0.241533 | 0.605417 | 0.765310 | 0.001253 | 0.001337 | 0.001264 |
| make_list.test | RUN | 0.186986 | 0.501522 | 0.575761 | 0.001160 | 0.001354 | 0.001282 |
| make_vector.test | RUN | 0.186494 | 0.495946 | 0.566516 | 0.001180 | 0.001139 | 0.001222 |
| map.test | RUN | 0.263324 | 0.761923 | 0.827323 | 0.001090 | 0.001259 | 0.001188 |
| map_comparison.test | RUN | 0.178888 | 0.483279 | 0.554689 | 0.001457 | 0.001398 | 0.001105 |
| map_construction.test | RUN | 0.181838 | 0.458734 | 0.551947 | 0.001081 | 0.001366 | 0.001055 |
| map_copy.test | RUN | 0.219605 | 0.597605 | 0.682995 | 0.001066 | 0.001446 | 0.001188 |
| map_misc.test | RUN | 0.220945 | 0.587193 | 0.692547 | 0.001246 | 0.001321 | 0.001066 |
| map_move.test | RUN | 0.184494 | 0.503507 | 0.549436 | 0.001118 | 0.001229 | 0.001110 |
| map_mutate.test | RUN | 0.162776 | 0.401546 | 0.480644 | 0.001110 | 0.001220 | 0.001099 |
| map_tie.test | RUN | 0.163210 | 0.399728 | 0.495004 | 0.001126 | 0.001272 | 0.001100 |
| nil.test | RUN | 0.117793 | 0.279214 | 0.339070 | 0.001311 | 0.001199 | 0.001225 |
| nview.test | RUN | 0.224689 | 0.588774 | 0.702210 | 0.001231 | 0.001318 | 0.001097 |
| reverse_view.test | RUN | 0.315476 | 0.990433 | 1.047875 | 0.001137 | 0.001298 | 0.001201 |
| segmented_iterator_range.test | RUN | 0.346736 | 1.153822 | 1.311012 | 0.001344 | 0.001244 | 0.001301 |
| set.test | RUN | 0.229680 | 0.654292 | 0.735346 | 0.001129 | 0.001450 | 0.001182 |
| single_view.test | RUN | 0.212050 | 0.600431 | 0.671059 | 0.001232 | 0.001388 | 0.001171 |
| std_pair.test | RUN | 0.261186 | 0.772441 | 0.855671 | 0.001114 | 0.001546 | 0.001160 |
| boost_array.test | RUN | 0.210568 | 0.537406 | 0.633430 | 0.001225 | 0.001228 | 0.001182 |
| array.test | RUN | 0.215144 | 0.522297 | 0.614560 | 0.001181 | 0.001325 | 0.001266 |
| std_array.test | RUN | 0.214018 | 0.518809 | 0.638919 | 0.001172 | 0.001298 | 0.001159 |
| tuple_comparison.test | RUN | 0.191863 | 0.489623 | 0.589810 | 0.001296 | 0.001235 | 0.001137 |
| tuple_construction.test | RUN | 0.192805 | 0.494817 | 0.582133 | 0.001210 | 0.001303 | 0.001161 |
| tuple_conversion.test | RUN | 0.407718 | 1.558515 | 1.940271 | 0.001091 | 0.001326 | 0.001106 |
| tuple_copy.test | RUN | 0.284541 | 0.898538 | 1.019127 | 0.001272 | 0.001192 | 0.001019 |
| tuple_element.test | RUN | 0.176091 | 0.431957 | 0.546697 | 0.001154 | 0.001269 | 0.001241 |
| tuple_make.test | RUN | 0.196148 | 0.505810 | 0.606724 | 0.001067 | 0.001249 | 0.001099 |
| tuple_misc.test | RUN | 0.235602 | 0.634980 | 0.736125 | 0.001252 | 0.001263 | 0.001094 |
| tuple_mutate.test | RUN | 0.172772 | 0.411153 | 0.512652 | 0.001340 | 0.001243 | 0.000997 |
| tuple_nest.test | RUN | 0.665930 | 3.196154 | 3.708612 | 0.001199 | 0.001499 | 0.001204 |
| tuple_hash.test | RUN | 0.247993 | 0.913396 | 0.770553 | 0.001088 | 0.001419 | 0.000975 |
| tuple_tie.test | RUN | 0.185724 | 0.460780 | 0.568376 | 0.001125 | 0.001373 | 0.001152 |
| tuple_traits__maybe_variadic.test | RUN | 0.196931 | 0.571232 | 0.594500 | 0.000894 | 0.001144 | 0.001135 |
| tuple_traits__no_variadic.test | RUN | 0.217163 | 0.579198 | 0.640665 | 0.001075 | 0.001244 | 0.001291 |
| transform_view.test | RUN | 0.304611 | 0.951989 | 1.043791 | 0.001218 | 0.001272 | 0.001185 |
| identity_view.test | RUN | 0.287373 | 0.875757 | 0.992675 | 0.001205 | 0.001231 | 0.001297 |
| vector_comparison.test | RUN | 0.179218 | 0.474629 | 0.558414 | 0.000956 | 0.001214 | 0.001153 |
| vector_construction.test | RUN | 0.177298 | 0.452634 | 0.591111 | 0.001010 | 0.001143 | 0.001135 |
| vector_conversion.test | RUN | 0.482386 | 2.046802 | 2.472578 | 0.001279 | 0.001238 | 0.001264 |
| vector_copy.test | RUN | 0.266386 | 0.878383 | 1.015083 | 0.001142 | 0.001272 | 0.001057 |
| vector_iterator.test | RUN | 0.168698 | 0.461229 | 0.511076 | 0.001242 | 0.001156 | 0.001116 |
| vector_make.test | RUN | 0.183547 | 0.494397 | 0.556856 | 0.001182 | 0.001266 | 0.001288 |
| vector_misc.test | RUN | 0.234652 | 0.594543 | 0.752170 | 0.001063 | 0.001179 | 0.001120 |
| vector_move.test | RUN | 0.180968 | 0.489634 | 0.547130 | 0.001274 | 0.001252 | 0.001261 |
| vector_mutate.test | RUN | 0.163607 | 0.395788 | 0.476659 | 0.001003 | 0.001262 | 0.001116 |
| vector_n.test | RUN | 0.201051 | 0.500620 | 0.646133 | 0.001166 | 0.001418 | 0.001208 |
| vector_nest.test | RUN | 0.688685 | 3.414463 | 3.724353 | 0.001058 | 0.001224 | 0.001104 |
| vector_hash.test | RUN | 0.240664 | 0.896679 | 0.744756 | 0.001239 | 0.001246 | 0.001139 |
| vector_tie.test | RUN | 0.176953 | 0.440514 | 0.542531 | 0.001176 | 0.001179 | 0.001125 |
| vector_traits__maybe_variadic.test | RUN | 0.183387 | 0.529498 | 0.547878 | 0.001311 | 0.001310 | 0.001264 |
| vector_traits__no_variadic.test | RUN | 0.201815 | 0.537076 | 0.572403 | 0.001223 | 0.001204 | 0.001098 |
| vector_value_at.test | RUN | 0.166020 | 0.409167 | 0.510287 | 0.001049 | 0.001183 | 0.001151 |
| zip_view.test | RUN | 0.334196 | 0.973728 | 1.263533 | 0.001381 | 0.001256 | 0.001264 |
| zip_view2.test | RUN | 0.272691 | 0.759006 | 0.997029 | 0.001263 | 0.001206 | 0.001157 |
| zip_view_ignore.test | RUN | 0.260039 | 0.697550 | 0.849023 | 0.001130 | 0.001384 | 0.001039 |
| repetitive_view.test | RUN | 0.436337 | 1.296307 | 1.705741 | 0.001329 | 0.001342 | 0.001089 |
| deduce_sequence.test | RUN | 0.208656 | 0.553134 | 0.649191 | 0.001252 | 0.001432 | 0.001080 |
| adapt_adt_named.test | RUN | 0.256380 | 0.792031 | 0.820977 | 0.001134 | 0.001462 | 0.001176 |
| adapt_adt_named_empty.test | RUN | 0.226487 | 0.606809 | 0.687641 | 0.001116 | 0.001364 | 0.001210 |
| adapt_adt.test | RUN | 0.287771 | 1.031606 | 1.029434 | 0.001404 | 0.001265 | 0.001176 |
| adapt_adt_empty.test | RUN | 0.220581 | 0.615442 | 0.691038 | 0.001246 | 0.001349 | 0.001235 |
| adapt_assoc_adt_named.test | RUN | 0.286818 | 0.799384 | 0.923476 | 0.001142 | 0.001278 | 0.001174 |
| adapt_assoc_adt_named_empty.test | RUN | 0.225748 | 0.633374 | 0.693980 | 0.000898 | 0.001313 | 0.001383 |
| adapt_assoc_adt.test | RUN | 0.290402 | 0.836209 | 0.965088 | 0.001243 | 0.001356 | 0.001257 |
| adapt_assoc_adt_empty.test | RUN | 0.222824 | 0.619704 | 0.697530 | 0.001403 | 0.001256 | 0.001106 |
| adapt_assoc_struct_named.test | RUN | 0.279990 | 0.796456 | 0.897078 | 0.001107 | 0.001338 | 0.001236 |
| adapt_assoc_struct_named_empty.test | RUN | 0.219289 | 0.625456 | 0.687822 | 0.001140 | 0.001355 | 0.001261 |
| adapt_assoc_struct.test | RUN | 0.257088 | 0.751185 | 0.850386 | 0.001211 | 0.001308 | 0.001365 |
| adapt_assoc_struct_empty.test | RUN | 0.219614 | 0.615667 | 0.688184 | 0.001132 | 0.001238 | 0.001293 |
| adapt_assoc_tpl_adt.test | RUN | 0.301174 | 0.861693 | 0.994653 | 0.001152 | 0.001356 | 0.001234 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.224461 | 0.626651 | 0.701749 | 0.001151 | 0.001334 | 0.001317 |
| adapt_assoc_tpl_struct.test | RUN | 0.242455 | 0.730863 | 0.824226 | 0.001200 | 0.001317 | 0.001323 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.222999 | 0.616113 | 0.697130 | 0.001075 | 0.001302 | 0.001222 |
| adapt_struct_named.test | RUN | 0.250166 | 0.766591 | 0.835043 | 0.001141 | 0.001329 | 0.001198 |
| adapt_struct_named_empty.test | RUN | 0.220608 | 0.624475 | 0.702825 | 0.001104 | 0.001324 | 0.001226 |
| adapt_struct.test | RUN | 0.274760 | 0.862741 | 0.932407 | 0.001191 | 0.001300 | 0.001259 |
| adapt_struct_empty.test | RUN | 0.218795 | 0.615091 | 0.691980 | 0.001189 | 0.001372 | 0.001204 |
| adapt_tpl_adt.test | RUN | 0.291424 | 1.010428 | 0.973903 | 0.001065 | 0.001387 | 0.001171 |
| adapt_tpl_adt_empty.test | RUN | 0.228541 | 0.629861 | 0.698530 | 0.001113 | 0.001380 | 0.001332 |
| adapt_tpl_struct.test | RUN | 0.230512 | 0.701494 | 0.766322 | 0.001255 | 0.001283 | 0.001312 |
| adapt_tpl_struct_empty.test | RUN | 0.218939 | 0.622565 | 0.705581 | 0.001160 | 0.001288 | 0.001264 |
| adt_attribute_proxy.test | RUN | 0.244919 | 0.611715 | 0.740154 | 0.001202 | 0.001362 | 0.001174 |
| define_struct.test | RUN | 0.306120 | 0.859684 | 0.977982 | 0.001241 | 0.001459 | 0.001282 |
| define_struct_empty.test | RUN | 0.263274 | 0.694908 | 0.794195 | 0.001130 | 0.001198 | 0.001249 |
| define_struct_move.test | RUN | 0.168111 | 0.407998 | 0.469429 | 0.001162 | 0.001146 | 0.001135 |
| define_struct_inline.test | RUN | 0.313169 | 1.035446 | 1.108018 | 0.001163 | 0.001339 | 0.001228 |
| define_struct_inline_empty.test | RUN | 0.261192 | 0.712613 | 0.797616 | 0.001187 | 0.001322 | 0.001325 |
| define_struct_inline_move.test | RUN | 0.172615 | 0.402229 | 0.480493 | 0.001127 | 0.001395 | 0.001569 |
| define_assoc_struct.test | RUN | 0.289425 | 0.823838 | 0.944372 | 0.001288 | 0.001395 | 0.001161 |
| define_assoc_struct_empty.test | RUN | 0.264430 | 0.707444 | 0.816750 | 0.001127 | 0.001484 | 0.001213 |
| define_assoc_struct_move.test | RUN | 0.162915 | 0.393275 | 0.473222 | 0.001316 | 0.001647 | 0.001260 |
| define_tpl_struct.test | RUN | 0.290991 | 0.831172 | 0.933727 | 0.001267 | 0.001610 | 0.001188 |
| define_tpl_struct_empty.test | RUN | 0.266584 | 0.718462 | 0.816712 | 0.001157 | 0.001276 | 0.001172 |
| define_tpl_struct_move.test | RUN | 0.165669 | 0.394940 | 0.485903 | 0.001070 | 0.001230 | 0.001125 |
| define_tpl_struct_inline.test | RUN | 0.301522 | 0.967040 | 1.029190 | 0.001272 | 0.001271 | 0.001209 |
| define_tpl_struct_inline_empty.test | RUN | 0.255315 | 0.710300 | 0.813515 | 0.001232 | 0.001193 | 0.001212 |
| define_tpl_struct_inline_move.test | RUN | 0.167427 | 0.408449 | 0.480666 | 0.001099 | 0.001316 | 0.001197 |
| define_assoc_tpl_struct.test | RUN | 0.290823 | 0.848131 | 0.938851 | 0.001242 | 0.001329 | 0.001311 |
| define_assoc_tpl_struct_empty.test | RUN | 0.252039 | 0.706315 | 0.820981 | 0.001146 | 0.001326 | 0.001234 |
| define_assoc_tpl_struct_move.test | RUN | 0.168488 | 0.404358 | 0.480080 | 0.001220 | 0.001392 | 0.001154 |
| std_tuple.test | RUN | 0.181793 | 0.438417 | 0.530787 | 0.001117 | 0.001330 | 0.001093 |
| std_tuple_iterator.test | RUN | 0.176279 | 0.471626 | 0.532473 | 0.001197 | 0.001326 | 0.001137 |
| ref_vector.test | RUN | 0.196071 | 0.476454 | 0.577467 | 0.001187 | 0.001373 | 0.001224 |
| flatten_view.test | RUN | 0.214565 | 0.598558 | 0.683496 | 0.001148 | 0.001161 | 0.001172 |
| github-159.test | COMPILE | 0.093603 | 0.214285 | 0.252018 | — | — | — |
| github-176.test | RUN | 0.189759 | 0.529061 | 0.568449 | 0.001254 | 0.001370 | 0.001140 |
| size.test | COMPILE | 0.164486 | 0.366607 | 0.453481 | — | — | — |
| fused.test | RUN | 0.231436 | 0.550890 | 0.672701 | 0.001131 | 0.001410 | 0.001114 |
| fused_function_object.test | RUN | 0.173618 | 0.418949 | 0.513710 | 0.001117 | 0.001254 | 0.001200 |
| fused_procedure.test | RUN | 0.223995 | 0.536306 | 0.638513 | 0.001187 | 0.001215 | 0.001101 |
| unfused.test | RUN | 0.173616 | 0.437862 | 0.521868 | 0.001127 | 0.001259 | 0.001176 |
| unfused_typed.test | RUN | 0.181547 | 0.470427 | 0.547293 | 0.001181 | 0.001360 | 0.001372 |
| make_fused.test | RUN | 0.230430 | 0.547774 | 0.673038 | 0.001208 | 0.001271 | 0.001093 |
| make_fused_function_object.test | RUN | 0.179114 | 0.428925 | 0.511650 | 0.001220 | 0.001174 | 0.001175 |
| make_fused_procedure.test | RUN | 0.225179 | 0.528191 | 0.645551 | 0.001168 | 0.001341 | 0.001124 |
| make_unfused.test | RUN | 0.174499 | 0.428072 | 0.515079 | 0.001322 | 0.001229 | 0.001197 |
| invoke.test | RUN | 0.429574 | 1.558059 | 1.811480 | 0.001156 | 0.001247 | 0.001202 |
| invoke_function_object.test | RUN | 0.216405 | 0.560079 | 0.660189 | 0.001258 | 0.001307 | 0.001181 |
| invoke_procedure.test | RUN | 0.350862 | 1.163426 | 1.351995 | 0.001257 | 0.001325 | 0.001109 |
| swap.test | RUN | 0.272272 | 0.719207 | 0.852820 | 0.001103 | 0.001355 | 0.001283 |
| is_sequence.test | COMPILE | 0.044491 | 0.100059 | 0.107126 | — | — | — |
| is_view.test | COMPILE | 0.043813 | 0.097257 | 0.105705 | — | — | — |
| pair_deque.test | COMPILE | 0.097443 | 0.226742 | 0.276260 | — | — | — |
| pair_list.test | COMPILE | 0.093923 | 0.217090 | 0.275717 | — | — | — |
| pair_map.test | COMPILE | 0.100893 | 0.227630 | 0.254262 | — | — | — |
| pair_set.test | COMPILE | 0.100926 | 0.229674 | 0.260335 | — | — | — |
| pair_vector.test | COMPILE | 0.098493 | 0.224254 | 0.248953 | — | — | — |
| pair_nest.test | COMPILE | 0.039943 | 0.093220 | 0.097766 | — | — | — |
| index_sequence.test | COMPILE | 0.033463 | 0.061125 | 0.073961 | — | — | — |
| and.test | COMPILE | 0.025698 | 0.046720 | 0.053424 | — | — | — |
| tag_of.test | COMPILE | 0.043206 | 0.090750 | 0.097873 | — | — | — |
| unused.test | COMPILE | 0.022619 | 0.060862 | 0.060311 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.041608 | 0.078167 | 0.082326 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.026356 | 0.088576 | 0.079759 | — | — | — |
| quick.test | RUN | 0.125273 | 0.325675 | 0.337596 | 0.000372 | 0.000864 | 0.000869 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.004×, 0.992× | 0.997× |
| clang | 0.996× | 0.996×, 0.997× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000813s | 0.000787s | 0.000803s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000806s | 0.000778s | 0.000804s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000821s | 0.000782s | 0.000809s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000804s | 0.000783s | 0.000798s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000815s | 0.000806s | 0.000778s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000837s | 0.000815s | 0.000807s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000816s | 0.000784s | 0.000783s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000792s | 0.000794s | 0.000795s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000798s | 0.000807s | 0.000805s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000814s | 0.000798s | 0.000798s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000806s | 0.000786s | 0.000789s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000800s | 0.000786s | 0.000805s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000799s | 0.000805s | 0.000807s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000803s | 0.000785s | 0.000820s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000809s | 0.000806s | 0.000788s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000781s | 0.000794s | 0.000801s | byte equality observed |
| adapt_struct.test | 10 | 0.000805s | 0.000790s | 0.000794s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000787s | 0.000778s | 0.000811s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000797s | 0.000793s | 0.000811s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000814s | 0.000817s | 0.000771s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000809s | 0.000775s | 0.000781s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000822s | 0.000830s | 0.000821s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000817s | 0.000782s | 0.000813s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000790s | 0.000813s | 0.000807s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000776s | 0.000823s | 0.000804s | byte equality observed |
| all.test | 10 | 0.000790s | 0.000775s | 0.000829s | byte equality observed |
| any.test | 10 | 0.000794s | 0.000805s | 0.000799s | byte equality observed |
| array.test | 10 | 0.000799s | 0.000794s | 0.000805s | byte equality observed |
| as_deque.test | 10 | 0.000797s | 0.000780s | 0.000814s | byte equality observed |
| as_list.test | 10 | 0.000793s | 0.000805s | 0.000834s | byte equality observed |
| as_map.test | 10 | 0.000825s | 0.000807s | 0.000771s | byte equality observed |
| as_map_assoc.test | 10 | 0.000807s | 0.000797s | 0.000797s | byte equality observed |
| as_set.test | 10 | 0.000852s | 0.000799s | 0.000776s | byte equality observed |
| as_vector.test | 10 | 0.000826s | 0.000786s | 0.000801s | byte equality observed |
| back_extended_deque.test | 10 | 0.000791s | 0.000752s | 0.000746s | byte equality observed |
| boost_array.test | 10 | 0.000789s | 0.000790s | 0.000773s | byte equality observed |
| boost_tuple.test | 10 | 0.000798s | 0.000827s | 0.000803s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000793s | 0.000808s | 0.000788s | byte equality observed |
| clear.test | 10 | 0.000818s | 0.000808s | 0.000813s | byte equality observed |
| cons.test | 10 | 0.000837s | 0.000825s | 0.000836s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000796s | 0.000834s | 0.000802s | byte equality observed |
| convert_deque.test | 10 | 0.000791s | 0.000830s | 0.000828s | byte equality observed |
| convert_list.test | 10 | 0.000811s | 0.000808s | 0.000819s | byte equality observed |
| convert_std_pair.test | 10 | 0.000817s | 0.000803s | 0.000799s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000810s | 0.000786s | 0.000770s | byte equality observed |
| convert_vector.test | 10 | 0.000793s | 0.000768s | 0.000787s | byte equality observed |
| copy.test | 10 | 0.000797s | 0.000788s | 0.000787s | byte equality observed |
| count.test | 10 | 0.000792s | 0.000797s | 0.000797s | byte equality observed |
| count_if.test | 10 | 0.000781s | 0.000794s | 0.000837s | byte equality observed |
| deduce_sequence.test | 10 | 0.000761s | 0.000810s | 0.000791s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000800s | 0.000794s | 0.000808s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000794s | 0.000780s | 0.000826s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000810s | 0.000777s | 0.000793s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000819s | 0.000780s | 0.000798s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000816s | 0.000778s | 0.000797s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000809s | 0.000780s | 0.000788s | byte equality observed |
| define_struct.test | 10 | 0.000803s | 0.000809s | 0.000793s | byte equality observed |
| define_struct_empty.test | 10 | 0.000809s | 0.000780s | 0.000801s | byte equality observed |
| define_struct_inline.test | 10 | 0.000822s | 0.000787s | 0.000805s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000797s | 0.000777s | 0.000773s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000777s | 0.000797s | 0.000782s | byte equality observed |
| define_struct_move.test | 10 | 0.000787s | 0.000789s | 0.000770s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000797s | 0.000796s | 0.000789s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000794s | 0.000796s | 0.000788s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000805s | 0.000807s | 0.000811s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000824s | 0.000781s | 0.000775s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000790s | 0.000781s | 0.000793s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000780s | 0.000792s | 0.000780s | byte equality observed |
| deque_comparison.test | 10 | 0.000806s | 0.000804s | 0.000783s | byte equality observed |
| deque_construction.test | 10 | 0.000789s | 0.000815s | 0.000782s | byte equality observed |
| deque_copy.test | 10 | 0.000799s | 0.000813s | 0.000800s | byte equality observed |
| deque_hash.test | 10 | 0.000793s | 0.000796s | 0.000760s | byte equality observed |
| deque_iterator.test | 10 | 0.000776s | 0.000776s | 0.000803s | byte equality observed |
| deque_make.test | 10 | 0.000776s | 0.000777s | 0.000784s | byte equality observed |
| deque_misc.test | 10 | 0.000790s | 0.000817s | 0.000802s | byte equality observed |
| deque_move.test | 10 | 0.000790s | 0.000800s | 0.000812s | byte equality observed |
| deque_mutate.test | 10 | 0.000790s | 0.000812s | 0.000786s | byte equality observed |
| deque_nest.test | 10 | 0.000774s | 0.000818s | 0.000790s | byte equality observed |
| deque_tie.test | 10 | 0.000799s | 0.000791s | 0.000768s | byte equality observed |
| deque_value_at.test | 10 | 0.000807s | 0.000774s | 0.000774s | byte equality observed |
| erase.test | 10 | 0.000823s | 0.000776s | 0.000799s | byte equality observed |
| erase_key.test | 10 | 0.000833s | 0.000837s | 0.000791s | byte equality observed |
| filter.test | 10 | 0.000797s | 0.000800s | 0.000783s | byte equality observed |
| filter_if.test | 10 | 0.000810s | 0.000820s | 0.000805s | byte equality observed |
| filter_view.test | 10 | 0.000832s | 0.000825s | 0.000812s | byte equality observed |
| find.test | 10 | 0.000785s | 0.000817s | 0.000808s | byte equality observed |
| find_if.test | 10 | 0.000805s | 0.000793s | 0.000833s | byte equality observed |
| flatten.test | 10 | 0.000784s | 0.000773s | 0.000820s | byte equality observed |
| flatten_view.test | 10 | 0.000818s | 0.000791s | 0.000816s | byte equality observed |
| fold.test | 10 | 0.000837s | 0.000779s | 0.000820s | byte equality observed |
| for_each.test | 10 | 0.000828s | 0.000822s | 0.000814s | byte equality observed |
| front_extended_deque.test | 10 | 0.000795s | 0.000765s | 0.000786s | byte equality observed |
| fused.test | 10 | 0.000768s | 0.000767s | 0.000782s | byte equality observed |
| fused_function_object.test | 10 | 0.000771s | 0.000800s | 0.000755s | byte equality observed |
| fused_procedure.test | 10 | 0.000801s | 0.000789s | 0.000797s | byte equality observed |
| github-176.test | 10 | 0.000778s | 0.000791s | 0.000800s | byte equality observed |
| hash.test | 10 | 0.000819s | 0.000833s | 0.000805s | byte equality observed |
| identity_view.test | 10 | 0.000829s | 0.000819s | 0.000812s | byte equality observed |
| insert.test | 10 | 0.000845s | 0.000839s | 0.000850s | byte equality observed |
| insert_range.test | 10 | 0.000841s | 0.000811s | 0.000793s | byte equality observed |
| invoke.test | 10 | 0.000782s | 0.000771s | 0.000788s | byte equality observed |
| invoke_function_object.test | 10 | 0.000764s | 0.000761s | 0.000752s | byte equality observed |
| invoke_procedure.test | 10 | 0.000802s | 0.000761s | 0.000801s | byte equality observed |
| io.test | 10 | 0.000888s | 0.000868s | 0.000866s | byte equality observed |
| iter_fold.test | 10 | 0.000796s | 0.000814s | 0.000814s | byte equality observed |
| iterator_range.test | 10 | 0.000806s | 0.000803s | 0.000801s | byte equality observed |
| join.test | 10 | 0.000758s | 0.000769s | 0.000801s | byte equality observed |
| joint_view.test | 10 | 0.000814s | 0.000806s | 0.000826s | byte equality observed |
| list_comparison.test | 10 | 0.000794s | 0.000805s | 0.000782s | byte equality observed |
| list_construction.test | 10 | 0.000788s | 0.000758s | 0.000802s | byte equality observed |
| list_copy.test | 10 | 0.000801s | 0.000778s | 0.000806s | byte equality observed |
| list_hash.test | 10 | 0.000796s | 0.000801s | 0.000789s | byte equality observed |
| list_iterator.test | 10 | 0.000785s | 0.000774s | 0.000779s | byte equality observed |
| list_make.test | 10 | 0.000766s | 0.000784s | 0.000789s | byte equality observed |
| list_misc.test | 10 | 0.000796s | 0.000774s | 0.000794s | byte equality observed |
| list_mutate.test | 10 | 0.000783s | 0.000758s | 0.000784s | byte equality observed |
| list_nest.test | 10 | 0.000774s | 0.000773s | 0.000780s | byte equality observed |
| list_tie.test | 10 | 0.000778s | 0.000806s | 0.000793s | byte equality observed |
| list_value_at.test | 10 | 0.000779s | 0.000808s | 0.000782s | byte equality observed |
| make_fused.test | 10 | 0.000774s | 0.000788s | 0.000777s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000779s | 0.000810s | 0.000766s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000783s | 0.000811s | 0.000782s | byte equality observed |
| make_list.test | 10 | 0.000812s | 0.000796s | 0.000794s | byte equality observed |
| make_unfused.test | 10 | 0.000773s | 0.000782s | 0.000803s | byte equality observed |
| make_vector.test | 10 | 0.000805s | 0.000793s | 0.000812s | byte equality observed |
| map.test | 10 | 0.000806s | 0.000790s | 0.000794s | byte equality observed |
| map_comparison.test | 10 | 0.000803s | 0.000782s | 0.000783s | byte equality observed |
| map_construction.test | 10 | 0.000807s | 0.000771s | 0.000768s | byte equality observed |
| map_copy.test | 10 | 0.000809s | 0.000781s | 0.000758s | byte equality observed |
| map_misc.test | 10 | 0.000811s | 0.000781s | 0.000792s | byte equality observed |
| map_move.test | 10 | 0.000823s | 0.000797s | 0.000777s | byte equality observed |
| map_mutate.test | 10 | 0.000793s | 0.000780s | 0.000788s | byte equality observed |
| map_tie.test | 10 | 0.000805s | 0.000791s | 0.000808s | byte equality observed |
| move.test | 10 | 0.000791s | 0.000800s | 0.000788s | byte equality observed |
| nil.test | 10 | 0.000771s | 0.000795s | 0.000792s | byte equality observed |
| none.test | 10 | 0.000793s | 0.000781s | 0.000783s | byte equality observed |
| nview.test | 10 | 0.000791s | 0.000788s | 0.000779s | byte equality observed |
| pop_back.test | 10 | 0.000813s | 0.000826s | 0.000804s | byte equality observed |
| pop_front.test | 10 | 0.000796s | 0.000831s | 0.000819s | byte equality observed |
| push_back.test | 10 | 0.000825s | 0.000840s | 0.000816s | byte equality observed |
| push_front.test | 10 | 0.000820s | 0.000807s | 0.000786s | byte equality observed |
| quick.test | 10 | 0.000359s | 0.000751s | 0.000770s | byte equality observed |
| ref_vector.test | 10 | 0.000773s | 0.000813s | 0.000776s | byte equality observed |
| remove.test | 10 | 0.000806s | 0.000808s | 0.000815s | byte equality observed |
| remove_if.test | 10 | 0.000808s | 0.000807s | 0.000790s | byte equality observed |
| repetitive_view.test | 10 | 0.000785s | 0.000782s | 0.000790s | byte equality observed |
| replace.test | 10 | 0.000807s | 0.000789s | 0.000781s | byte equality observed |
| replace_if.test | 10 | 0.000817s | 0.000812s | 0.000838s | byte equality observed |
| reverse.test | 10 | 0.000800s | 0.000851s | 0.000811s | byte equality observed |
| reverse_fold.test | 10 | 0.000826s | 0.000828s | 0.000798s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000818s | 0.000790s | 0.000802s | byte equality observed |
| reverse_view.test | 10 | 0.000799s | 0.000811s | 0.000797s | byte equality observed |
| segmented_find.test | 10 | 0.000789s | 0.000768s | 0.000772s | byte equality observed |
| segmented_find_if.test | 10 | 0.000784s | 0.000776s | 0.000817s | byte equality observed |
| segmented_fold.test | 10 | 0.000803s | 0.000826s | 0.000839s | byte equality observed |
| segmented_for_each.test | 10 | 0.000819s | 0.000825s | 0.000821s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000813s | 0.000813s | 0.000815s | byte equality observed |
| set.test | 10 | 0.000816s | 0.000789s | 0.000780s | byte equality observed |
| single_view.test | 10 | 0.000819s | 0.000825s | 0.000810s | byte equality observed |
| std_array.test | 10 | 0.000775s | 0.000792s | 0.000806s | byte equality observed |
| std_pair.test | 10 | 0.000796s | 0.000797s | 0.000817s | byte equality observed |
| std_tuple.test | 10 | 0.000799s | 0.000790s | 0.000786s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000789s | 0.000769s | 0.000794s | byte equality observed |
| swap.test | 10 | 0.000775s | 0.000797s | 0.000806s | byte equality observed |
| transform.test | 10 | 0.000797s | 0.000788s | 0.000802s | byte equality observed |
| transform_view.test | 10 | 0.000793s | 0.000809s | 0.000830s | byte equality observed |
| tuple_comparison.test | 10 | 0.000791s | 0.000801s | 0.000780s | byte equality observed |
| tuple_construction.test | 10 | 0.000768s | 0.000783s | 0.000773s | byte equality observed |
| tuple_conversion.test | 10 | 0.000781s | 0.000781s | 0.000788s | byte equality observed |
| tuple_copy.test | 10 | 0.000777s | 0.000807s | 0.000813s | byte equality observed |
| tuple_element.test | 10 | 0.000786s | 0.000753s | 0.000794s | byte equality observed |
| tuple_hash.test | 10 | 0.000799s | 0.000783s | 0.000785s | byte equality observed |
| tuple_make.test | 10 | 0.000815s | 0.000774s | 0.000765s | byte equality observed |
| tuple_misc.test | 10 | 0.000794s | 0.000786s | 0.000792s | byte equality observed |
| tuple_mutate.test | 10 | 0.000796s | 0.000786s | 0.000771s | byte equality observed |
| tuple_nest.test | 10 | 0.000775s | 0.000797s | 0.000762s | byte equality observed |
| tuple_tie.test | 10 | 0.000785s | 0.000812s | 0.000774s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000800s | 0.000779s | 0.000774s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000795s | 0.000798s | 0.000753s | byte equality observed |
| unfused.test | 10 | 0.000795s | 0.000802s | 0.000779s | byte equality observed |
| unfused_typed.test | 10 | 0.000792s | 0.000779s | 0.000803s | byte equality observed |
| vector_comparison.test | 10 | 0.000776s | 0.000769s | 0.000781s | byte equality observed |
| vector_construction.test | 10 | 0.000794s | 0.000808s | 0.000790s | byte equality observed |
| vector_conversion.test | 10 | 0.000771s | 0.000781s | 0.000786s | byte equality observed |
| vector_copy.test | 10 | 0.000805s | 0.000799s | 0.000780s | byte equality observed |
| vector_hash.test | 10 | 0.000805s | 0.000792s | 0.000785s | byte equality observed |
| vector_iterator.test | 10 | 0.000813s | 0.000799s | 0.000755s | byte equality observed |
| vector_make.test | 10 | 0.000807s | 0.000788s | 0.000789s | byte equality observed |
| vector_misc.test | 10 | 0.000830s | 0.000774s | 0.000779s | byte equality observed |
| vector_move.test | 10 | 0.000835s | 0.000797s | 0.000816s | byte equality observed |
| vector_mutate.test | 10 | 0.000789s | 0.000795s | 0.000829s | byte equality observed |
| vector_n.test | 10 | 0.000791s | 0.000823s | 0.000793s | byte equality observed |
| vector_nest.test | 10 | 0.000794s | 0.000781s | 0.000815s | byte equality observed |
| vector_tie.test | 10 | 0.000785s | 0.000790s | 0.000818s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000813s | 0.000815s | 0.000788s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000811s | 0.000769s | 0.000785s | byte equality observed |
| vector_value_at.test | 10 | 0.000782s | 0.000808s | 0.000804s | byte equality observed |
| zip.test | 10 | 0.000786s | 0.000797s | 0.000765s | byte equality observed |
| zip2.test | 10 | 0.000784s | 0.000794s | 0.000770s | byte equality observed |
| zip_ignore.test | 10 | 0.000775s | 0.000793s | 0.000794s | byte equality observed |
| zip_view.test | 10 | 0.000787s | 0.000776s | 0.000803s | byte equality observed |
| zip_view2.test | 10 | 0.000793s | 0.000810s | 0.000783s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000769s | 0.000781s | 0.000792s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
