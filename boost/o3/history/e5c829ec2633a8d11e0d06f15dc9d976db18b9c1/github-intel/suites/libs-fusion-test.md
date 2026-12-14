# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.281436 | 0.634625 | 0.807311 | 0.001124 | 0.001206 | 0.001124 |
| any.test | RUN | 0.276848 | 0.597185 | 0.762154 | 0.001283 | 0.001358 | 0.001281 |
| clear.test | RUN | 0.199946 | 0.560094 | 0.642106 | 0.001105 | 0.001469 | 0.001192 |
| copy.test | RUN | 0.170236 | 0.413118 | 0.528929 | 0.001143 | 0.001386 | 0.001272 |
| count.test | RUN | 0.182710 | 0.460215 | 0.564253 | 0.001242 | 0.001368 | 0.001163 |
| count_if.test | RUN | 0.175368 | 0.427639 | 0.527909 | 0.001123 | 0.001428 | 0.001218 |
| erase.test | RUN | 0.254430 | 0.777034 | 0.859494 | 0.001148 | 0.001480 | 0.001194 |
| erase_key.test | RUN | 0.245102 | 0.766969 | 0.811680 | 0.001177 | 0.001342 | 0.001004 |
| filter.test | RUN | 0.222567 | 0.640084 | 0.730521 | 0.001254 | 0.001453 | 0.001242 |
| filter_if.test | RUN | 0.253540 | 0.755902 | 0.853639 | 0.001198 | 0.001189 | 0.001189 |
| find.test | RUN | 0.212123 | 0.511710 | 0.655134 | 0.001169 | 0.001385 | 0.001130 |
| find_if.test | RUN | 0.202760 | 0.475078 | 0.601907 | 0.001123 | 0.001318 | 0.001254 |
| fold.test | RUN | 0.224676 | 0.590263 | 0.733485 | 0.001318 | 0.001349 | 0.001127 |
| for_each.test | RUN | 0.201522 | 0.532981 | 0.639682 | 0.001107 | 0.001476 | 0.001084 |
| insert.test | RUN | 0.294383 | 0.964901 | 1.030149 | 0.001204 | 0.001641 | 0.001181 |
| insert_range.test | RUN | 0.294912 | 0.949352 | 1.041686 | 0.001142 | 0.001280 | 0.001325 |
| iter_fold.test | RUN | 0.341286 | 0.903437 | 1.222209 | 0.001199 | 0.001501 | 0.001318 |
| move.test | RUN | 0.175396 | 0.427413 | 0.520609 | 0.001296 | 0.001276 | 0.001137 |
| none.test | RUN | 0.278724 | 0.626285 | 0.787580 | 0.001050 | 0.001320 | 0.001140 |
| pop_back.test | RUN | 0.278072 | 0.834689 | 0.963654 | 0.001210 | 0.001359 | 0.001361 |
| pop_front.test | RUN | 0.232458 | 0.676974 | 0.738512 | 0.001340 | 0.001346 | 0.001234 |
| push_back.test | RUN | 0.295887 | 0.984345 | 1.042595 | 0.001339 | 0.001571 | 0.001362 |
| push_front.test | RUN | 0.256184 | 0.807135 | 0.849057 | 0.001388 | 0.001305 | 0.001202 |
| remove.test | RUN | 0.281994 | 0.916032 | 1.032542 | 0.001183 | 0.001304 | 0.001152 |
| remove_if.test | RUN | 0.247619 | 0.754015 | 0.854648 | 0.001234 | 0.001488 | 0.001347 |
| replace.test | RUN | 0.244262 | 0.739713 | 0.813252 | 0.001372 | 0.001387 | 0.001256 |
| replace_if.test | RUN | 0.237017 | 0.733565 | 0.781680 | 0.001275 | 0.001343 | 0.001195 |
| reverse_fold.test | RUN | 0.361824 | 1.002505 | 1.344738 | 0.001338 | 0.001304 | 0.001229 |
| reverse_iter_fold.test | RUN | 0.379858 | 1.049220 | 1.434448 | 0.001248 | 0.001239 | 0.001059 |
| reverse.test | RUN | 0.235099 | 0.767206 | 0.813200 | 0.001344 | 0.001410 | 0.001373 |
| segmented_for_each.test | RUN | 0.407607 | 1.401343 | 1.680248 | 0.001312 | 0.001357 | 0.001330 |
| segmented_find.test | RUN | 0.248145 | 0.740716 | 0.922323 | 0.001100 | 0.001345 | 0.001098 |
| segmented_find_if.test | RUN | 0.259224 | 0.750548 | 0.949233 | 0.001100 | 0.001231 | 0.001147 |
| segmented_fold.test | RUN | 0.319997 | 0.997082 | 1.208026 | 0.001171 | 0.001448 | 0.001767 |
| transform.test | RUN | 0.252424 | 0.800619 | 0.861752 | 0.001251 | 0.001336 | 0.001351 |
| join.test | RUN | 0.193543 | 0.470152 | 0.601112 | 0.001143 | 0.001316 | 0.001285 |
| zip.test | RUN | 0.331020 | 0.889610 | 1.149744 | 0.001322 | 0.001400 | 0.001329 |
| zip2.test | RUN | 0.315511 | 0.866299 | 1.081857 | 0.001148 | 0.001226 | 0.001147 |
| zip_ignore.test | RUN | 0.240097 | 0.593687 | 0.717308 | 0.001148 | 0.001278 | 0.001245 |
| flatten.test | RUN | 0.231027 | 0.658412 | 0.760003 | 0.001167 | 0.001280 | 0.001124 |
| ticket-5490.test | COMPILE | 0.119431 | 0.276597 | 0.345800 | — | — | — |
| as_deque.test | RUN | 0.228760 | 0.628668 | 0.784620 | 0.001261 | 0.001325 | 0.001151 |
| as_list.test | RUN | 0.253315 | 0.789115 | 0.882145 | 0.001246 | 0.001223 | 0.001207 |
| as_map.test | RUN | 0.252841 | 0.769325 | 0.861590 | 0.001122 | 0.001172 | 0.001179 |
| as_map_assoc.test | RUN | 0.246605 | 0.706661 | 0.817117 | 0.001125 | 0.001469 | 0.001149 |
| as_set.test | RUN | 0.287469 | 0.902415 | 1.003967 | 0.001310 | 0.001435 | 0.001212 |
| as_vector.test | RUN | 0.255953 | 0.800138 | 0.882426 | 0.001113 | 0.001346 | 0.001177 |
| boost_tuple.test | RUN | 0.256218 | 0.786180 | 0.868267 | 0.001046 | 0.001310 | 0.001261 |
| boost_tuple_iterator.test | RUN | 0.169001 | 0.457737 | 0.515996 | 0.001273 | 0.001308 | 0.001213 |
| cons.test | RUN | 0.321926 | 0.881272 | 1.021582 | 0.001084 | 0.001194 | 0.001060 |
| convert_boost_tuple.test | RUN | 0.204645 | 0.684666 | 0.681137 | 0.001312 | 0.001223 | 0.001221 |
| convert_deque.test | RUN | 0.206790 | 0.665298 | 0.673148 | 0.001216 | 0.001168 | 0.001082 |
| convert_list.test | RUN | 0.205603 | 0.688737 | 0.695699 | 0.001046 | 0.001142 | 0.001221 |
| convert_std_pair.test | RUN | 0.216430 | 0.691691 | 0.694262 | 0.001180 | 0.001292 | 0.001041 |
| convert_std_tuple.test | RUN | 0.206213 | 0.679549 | 0.670468 | 0.001079 | 0.001064 | 0.001123 |
| convert_vector.test | RUN | 0.198957 | 0.672786 | 0.681197 | 0.001143 | 0.001090 | 0.001283 |
| filter_view.test | RUN | 0.253413 | 0.703279 | 0.809897 | 0.001213 | 0.001308 | 0.001184 |
| hash.test | RUN | 0.244783 | 0.650131 | 0.754087 | 0.001374 | 0.001377 | 0.001313 |
| io.test | RUN | 0.261316 | 0.921929 | 0.928478 | 0.001231 | 0.001560 | 0.001323 |
| iterator_range.test | RUN | 0.235886 | 0.692172 | 0.757496 | 0.001204 | 0.001422 | 0.001171 |
| joint_view.test | RUN | 0.318145 | 1.141447 | 1.158030 | 0.001267 | 0.001337 | 0.001328 |
| list_comparison.test | RUN | 0.181948 | 0.477344 | 0.547303 | 0.001139 | 0.001271 | 0.001105 |
| list_construction.test | RUN | 0.177342 | 0.453728 | 0.538833 | 0.001115 | 0.001238 | 0.001283 |
| list_copy.test | RUN | 0.268439 | 0.843010 | 0.942813 | 0.001131 | 0.001476 | 0.001254 |
| list_iterator.test | RUN | 0.175478 | 0.442924 | 0.508052 | 0.001195 | 0.001394 | 0.001241 |
| list_hash.test | RUN | 0.240878 | 0.945992 | 0.778283 | 0.001173 | 0.001517 | 0.001309 |
| list_make.test | RUN | 0.186674 | 0.507220 | 0.611268 | 0.001260 | 0.001375 | 0.001193 |
| list_misc.test | RUN | 0.238509 | 0.583815 | 0.706129 | 0.001259 | 0.001257 | 0.001230 |
| list_mutate.test | RUN | 0.168377 | 0.403358 | 0.481393 | 0.001063 | 0.001415 | 0.001265 |
| list_nest.test | RUN | 0.326356 | 1.160943 | 1.340484 | 0.001191 | 0.001306 | 0.001070 |
| list_tie.test | RUN | 0.177686 | 0.453419 | 0.534723 | 0.001243 | 0.001161 | 0.001306 |
| list_value_at.test | RUN | 0.172501 | 0.424184 | 0.498694 | 0.001118 | 0.001307 | 0.001358 |
| deque_comparison.test | RUN | 0.179019 | 0.477348 | 0.582101 | 0.000792 | 0.001287 | 0.001297 |
| deque_construction.test | RUN | 0.176391 | 0.454952 | 0.544375 | 0.001189 | 0.001584 | 0.001116 |
| deque_copy.test | RUN | 0.257360 | 0.790522 | 0.895984 | 0.001227 | 0.001443 | 0.001130 |
| deque_iterator.test | RUN | 0.177212 | 0.475886 | 0.523364 | 0.001187 | 0.001468 | 0.001281 |
| deque_hash.test | RUN | 0.242573 | 0.908322 | 0.782856 | 0.001095 | 0.001378 | 0.001192 |
| deque_is_constructible.test | COMPILE | 0.090183 | 0.206463 | 0.244188 | — | — | — |
| deque_make.test | RUN | 0.174697 | 0.464470 | 0.562805 | 0.001147 | 0.001417 | 0.001152 |
| deque_misc.test | RUN | 0.230179 | 0.598965 | 0.694502 | 0.001024 | 0.001236 | 0.001150 |
| deque_move.test | RUN | 0.182408 | 0.507949 | 0.540758 | 0.001160 | 0.001361 | 0.001203 |
| deque_mutate.test | RUN | 0.162535 | 0.402445 | 0.476769 | 0.001226 | 0.001561 | 0.001280 |
| deque_nest.test | RUN | 0.486884 | 1.867456 | 2.145001 | 0.001339 | 0.001243 | 0.001176 |
| deque_tie.test | RUN | 0.167903 | 0.424849 | 0.507380 | 0.001234 | 0.001268 | 0.001167 |
| deque_value_at.test | RUN | 0.158836 | 0.426433 | 0.494753 | 0.001066 | 0.001256 | 0.000837 |
| front_extended_deque.test | RUN | 0.235969 | 0.618067 | 0.745716 | 0.001084 | 0.001471 | 0.001252 |
| back_extended_deque.test | RUN | 0.233666 | 0.615966 | 0.738661 | 0.001194 | 0.001300 | 0.001267 |
| make_list.test | RUN | 0.187078 | 0.512582 | 0.578482 | 0.001269 | 0.001371 | 0.001420 |
| make_vector.test | RUN | 0.183193 | 0.493527 | 0.605010 | 0.001258 | 0.001378 | 0.001511 |
| map.test | RUN | 0.251683 | 0.778052 | 0.831075 | 0.001204 | 0.001435 | 0.001199 |
| map_comparison.test | RUN | 0.176139 | 0.481034 | 0.560593 | 0.001122 | 0.001508 | 0.001272 |
| map_construction.test | RUN | 0.184744 | 0.458110 | 0.571819 | 0.001071 | 0.001254 | 0.001082 |
| map_copy.test | RUN | 0.214815 | 0.601497 | 0.673055 | 0.001128 | 0.001491 | 0.001194 |
| map_misc.test | RUN | 0.234657 | 0.595899 | 0.692234 | 0.001341 | 0.001363 | 0.001046 |
| map_move.test | RUN | 0.188516 | 0.503842 | 0.562170 | 0.001246 | 0.001324 | 0.001160 |
| map_mutate.test | RUN | 0.164617 | 0.400196 | 0.482333 | 0.001099 | 0.001247 | 0.001205 |
| map_tie.test | RUN | 0.173887 | 0.405658 | 0.491116 | 0.001247 | 0.001340 | 0.001216 |
| nil.test | RUN | 0.115360 | 0.285155 | 0.342857 | 0.001051 | 0.001366 | 0.001221 |
| nview.test | RUN | 0.232379 | 0.584981 | 0.720101 | 0.001199 | 0.001403 | 0.001233 |
| reverse_view.test | RUN | 0.305276 | 1.002147 | 1.059337 | 0.001348 | 0.001255 | 0.001360 |
| segmented_iterator_range.test | RUN | 0.352214 | 1.186555 | 1.324366 | 0.001158 | 0.001368 | 0.001163 |
| set.test | RUN | 0.221559 | 0.655417 | 0.739258 | 0.001140 | 0.001407 | 0.001150 |
| single_view.test | RUN | 0.207627 | 0.598074 | 0.681365 | 0.001187 | 0.001241 | 0.001159 |
| std_pair.test | RUN | 0.259312 | 0.772812 | 0.856331 | 0.001179 | 0.001426 | 0.001168 |
| boost_array.test | RUN | 0.222579 | 0.525288 | 0.637963 | 0.001233 | 0.001514 | 0.001326 |
| array.test | RUN | 0.212218 | 0.518382 | 0.640503 | 0.001474 | 0.001264 | 0.001186 |
| std_array.test | RUN | 0.217519 | 0.526718 | 0.621023 | 0.001085 | 0.001184 | 0.001187 |
| tuple_comparison.test | RUN | 0.196166 | 0.504570 | 0.575184 | 0.001197 | 0.001315 | 0.001304 |
| tuple_construction.test | RUN | 0.194655 | 0.499037 | 0.589304 | 0.001352 | 0.001426 | 0.001300 |
| tuple_conversion.test | RUN | 0.432516 | 1.564228 | 1.953119 | 0.000915 | 0.001388 | 0.001220 |
| tuple_copy.test | RUN | 0.283937 | 0.897763 | 1.031395 | 0.001182 | 0.001408 | 0.001045 |
| tuple_element.test | RUN | 0.179367 | 0.448042 | 0.545032 | 0.001096 | 0.001386 | 0.001293 |
| tuple_make.test | RUN | 0.199002 | 0.518013 | 0.620811 | 0.001123 | 0.001421 | 0.001276 |
| tuple_misc.test | RUN | 0.239240 | 0.636668 | 0.744650 | 0.001213 | 0.001375 | 0.001265 |
| tuple_mutate.test | RUN | 0.174308 | 0.413684 | 0.552081 | 0.001335 | 0.001316 | 0.001287 |
| tuple_nest.test | RUN | 0.745339 | 3.296440 | 3.737817 | 0.001118 | 0.001438 | 0.001399 |
| tuple_hash.test | RUN | 0.259043 | 0.937079 | 0.778186 | 0.001491 | 0.001496 | 0.001031 |
| tuple_tie.test | RUN | 0.184469 | 0.465491 | 0.575165 | 0.001357 | 0.001606 | 0.001265 |
| tuple_traits__maybe_variadic.test | RUN | 0.199838 | 0.568870 | 0.605317 | 0.001198 | 0.001413 | 0.000938 |
| tuple_traits__no_variadic.test | RUN | 0.221099 | 0.593312 | 0.662884 | 0.001122 | 0.001403 | 0.001282 |
| transform_view.test | RUN | 0.296925 | 0.972031 | 1.052577 | 0.001201 | 0.001496 | 0.001278 |
| identity_view.test | RUN | 0.286243 | 0.900823 | 0.988690 | 0.001196 | 0.001350 | 0.001427 |
| vector_comparison.test | RUN | 0.182700 | 0.488021 | 0.585887 | 0.001108 | 0.001323 | 0.001453 |
| vector_construction.test | RUN | 0.183469 | 0.444320 | 0.547674 | 0.001088 | 0.001538 | 0.001425 |
| vector_conversion.test | RUN | 0.531351 | 2.125248 | 2.511000 | 0.001376 | 0.001556 | 0.001061 |
| vector_copy.test | RUN | 0.271314 | 0.904011 | 1.026616 | 0.001226 | 0.001553 | 0.001163 |
| vector_iterator.test | RUN | 0.175572 | 0.471885 | 0.542953 | 0.001493 | 0.001294 | 0.001160 |
| vector_make.test | RUN | 0.190418 | 0.499892 | 0.575379 | 0.001213 | 0.001362 | 0.001356 |
| vector_misc.test | RUN | 0.241301 | 0.614139 | 0.698773 | 0.001130 | 0.001282 | 0.001149 |
| vector_move.test | RUN | 0.184852 | 0.493893 | 0.549368 | 0.001111 | 0.001545 | 0.001410 |
| vector_mutate.test | RUN | 0.164002 | 0.395928 | 0.533690 | 0.001340 | 0.001359 | 0.001199 |
| vector_n.test | RUN | 0.206659 | 0.507606 | 0.644123 | 0.001353 | 0.001458 | 0.001179 |
| vector_nest.test | RUN | 0.762272 | 3.477615 | 3.729161 | 0.001103 | 0.001404 | 0.001199 |
| vector_hash.test | RUN | 0.245050 | 0.907872 | 0.746506 | 0.001314 | 0.001158 | 0.001270 |
| vector_tie.test | RUN | 0.178867 | 0.457264 | 0.530419 | 0.001158 | 0.001530 | 0.001205 |
| vector_traits__maybe_variadic.test | RUN | 0.187524 | 0.499933 | 0.547712 | 0.001386 | 0.001428 | 0.001281 |
| vector_traits__no_variadic.test | RUN | 0.206627 | 0.541966 | 0.581124 | 0.001113 | 0.001535 | 0.001152 |
| vector_value_at.test | RUN | 0.169940 | 0.422930 | 0.495904 | 0.001174 | 0.001400 | 0.001169 |
| zip_view.test | RUN | 0.338354 | 1.004033 | 1.302907 | 0.001324 | 0.001556 | 0.001035 |
| zip_view2.test | RUN | 0.278783 | 0.779851 | 0.961730 | 0.001100 | 0.001300 | 0.001092 |
| zip_view_ignore.test | RUN | 0.263510 | 0.719155 | 0.850601 | 0.001197 | 0.001452 | 0.001069 |
| repetitive_view.test | RUN | 0.439353 | 1.335621 | 1.681874 | 0.001108 | 0.001458 | 0.001236 |
| deduce_sequence.test | RUN | 0.212341 | 0.549834 | 0.649158 | 0.001254 | 0.001529 | 0.001253 |
| adapt_adt_named.test | RUN | 0.263666 | 0.794717 | 0.866342 | 0.001170 | 0.001451 | 0.001312 |
| adapt_adt_named_empty.test | RUN | 0.226363 | 0.634844 | 0.687887 | 0.001245 | 0.001379 | 0.001404 |
| adapt_adt.test | RUN | 0.291412 | 1.050676 | 1.036657 | 0.001366 | 0.001407 | 0.001244 |
| adapt_adt_empty.test | RUN | 0.225077 | 0.635866 | 0.682642 | 0.001266 | 0.001633 | 0.001168 |
| adapt_assoc_adt_named.test | RUN | 0.282600 | 0.818943 | 0.906278 | 0.001102 | 0.001567 | 0.001480 |
| adapt_assoc_adt_named_empty.test | RUN | 0.227410 | 0.642894 | 0.697963 | 0.001152 | 0.001432 | 0.001352 |
| adapt_assoc_adt.test | RUN | 0.293833 | 0.849536 | 0.969247 | 0.001059 | 0.001151 | 0.001144 |
| adapt_assoc_adt_empty.test | RUN | 0.225275 | 0.639504 | 0.693398 | 0.001174 | 0.001236 | 0.001346 |
| adapt_assoc_struct_named.test | RUN | 0.282097 | 0.813669 | 0.912485 | 0.001199 | 0.001396 | 0.001430 |
| adapt_assoc_struct_named_empty.test | RUN | 0.220719 | 0.631299 | 0.687462 | 0.001307 | 0.001314 | 0.001301 |
| adapt_assoc_struct.test | RUN | 0.256035 | 0.770780 | 0.846191 | 0.001263 | 0.001488 | 0.001226 |
| adapt_assoc_struct_empty.test | RUN | 0.218874 | 0.634433 | 0.695279 | 0.001369 | 0.001367 | 0.001115 |
| adapt_assoc_tpl_adt.test | RUN | 0.305781 | 0.883394 | 0.980822 | 0.001219 | 0.001402 | 0.001176 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.228576 | 0.638229 | 0.691892 | 0.001332 | 0.001213 | 0.001023 |
| adapt_assoc_tpl_struct.test | RUN | 0.246755 | 0.753641 | 0.821396 | 0.001224 | 0.001319 | 0.001272 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.221527 | 0.641169 | 0.692242 | 0.001002 | 0.001270 | 0.001129 |
| adapt_struct_named.test | RUN | 0.252333 | 0.783283 | 0.833332 | 0.001158 | 0.001185 | 0.001303 |
| adapt_struct_named_empty.test | RUN | 0.222600 | 0.632361 | 0.690110 | 0.001162 | 0.001243 | 0.001422 |
| adapt_struct.test | RUN | 0.276390 | 0.886476 | 0.936620 | 0.001330 | 0.001470 | 0.001242 |
| adapt_struct_empty.test | RUN | 0.220102 | 0.636543 | 0.684682 | 0.001330 | 0.001364 | 0.001238 |
| adapt_tpl_adt.test | RUN | 0.287636 | 1.012265 | 0.973369 | 0.001294 | 0.001491 | 0.001136 |
| adapt_tpl_adt_empty.test | RUN | 0.227060 | 0.642316 | 0.700867 | 0.001279 | 0.001525 | 0.001205 |
| adapt_tpl_struct.test | RUN | 0.237648 | 0.709759 | 0.763434 | 0.001285 | 0.001363 | 0.001301 |
| adapt_tpl_struct_empty.test | RUN | 0.219776 | 0.637786 | 0.702731 | 0.001288 | 0.001366 | 0.001128 |
| adt_attribute_proxy.test | RUN | 0.251778 | 0.618990 | 0.728641 | 0.001215 | 0.001394 | 0.001143 |
| define_struct.test | RUN | 0.307548 | 0.873786 | 0.983501 | 0.001286 | 0.001307 | 0.000894 |
| define_struct_empty.test | RUN | 0.267885 | 0.696307 | 0.804125 | 0.001210 | 0.001427 | 0.001326 |
| define_struct_move.test | RUN | 0.167031 | 0.402174 | 0.474799 | 0.001177 | 0.001459 | 0.001160 |
| define_struct_inline.test | RUN | 0.324861 | 1.050167 | 1.113906 | 0.001386 | 0.001452 | 0.001301 |
| define_struct_inline_empty.test | RUN | 0.264783 | 0.718605 | 0.807870 | 0.001278 | 0.001320 | 0.001312 |
| define_struct_inline_move.test | RUN | 0.172152 | 0.399071 | 0.484131 | 0.001221 | 0.001318 | 0.001253 |
| define_assoc_struct.test | RUN | 0.293648 | 0.828838 | 0.927258 | 0.001326 | 0.001563 | 0.001207 |
| define_assoc_struct_empty.test | RUN | 0.262362 | 0.721413 | 0.814828 | 0.001173 | 0.001424 | 0.001310 |
| define_assoc_struct_move.test | RUN | 0.172371 | 0.399612 | 0.476001 | 0.001193 | 0.001359 | 0.001150 |
| define_tpl_struct.test | RUN | 0.290069 | 0.844082 | 0.913991 | 0.001153 | 0.001504 | 0.001196 |
| define_tpl_struct_empty.test | RUN | 0.265265 | 0.711553 | 0.807331 | 0.001326 | 0.001582 | 0.001166 |
| define_tpl_struct_move.test | RUN | 0.167103 | 0.405927 | 0.475654 | 0.001081 | 0.001270 | 0.001264 |
| define_tpl_struct_inline.test | RUN | 0.309887 | 0.984750 | 1.012126 | 0.001167 | 0.001280 | 0.001189 |
| define_tpl_struct_inline_empty.test | RUN | 0.259726 | 0.717673 | 0.793666 | 0.001266 | 0.001374 | 0.001206 |
| define_tpl_struct_inline_move.test | RUN | 0.172876 | 0.398141 | 0.487239 | 0.001168 | 0.001452 | 0.001435 |
| define_assoc_tpl_struct.test | RUN | 0.299095 | 0.861803 | 0.944032 | 0.001205 | 0.001474 | 0.001215 |
| define_assoc_tpl_struct_empty.test | RUN | 0.265642 | 0.718138 | 0.808718 | 0.001300 | 0.001382 | 0.001085 |
| define_assoc_tpl_struct_move.test | RUN | 0.170319 | 0.399327 | 0.481487 | 0.001042 | 0.001432 | 0.001173 |
| std_tuple.test | RUN | 0.181581 | 0.456763 | 0.538811 | 0.001114 | 0.001249 | 0.001136 |
| std_tuple_iterator.test | RUN | 0.177814 | 0.480248 | 0.527861 | 0.001365 | 0.001241 | 0.001219 |
| ref_vector.test | RUN | 0.192357 | 0.476996 | 0.571612 | 0.001175 | 0.001544 | 0.001143 |
| flatten_view.test | RUN | 0.211719 | 0.604685 | 0.684525 | 0.001297 | 0.001178 | 0.001091 |
| github-159.test | COMPILE | 0.096814 | 0.216998 | 0.254620 | — | — | — |
| github-176.test | RUN | 0.200029 | 0.534192 | 0.585413 | 0.001095 | 0.001455 | 0.001165 |
| size.test | COMPILE | 0.167488 | 0.371077 | 0.432072 | — | — | — |
| fused.test | RUN | 0.231436 | 0.559847 | 0.663872 | 0.001155 | 0.001427 | 0.001192 |
| fused_function_object.test | RUN | 0.179771 | 0.428608 | 0.505666 | 0.001322 | 0.001132 | 0.001166 |
| fused_procedure.test | RUN | 0.225471 | 0.543459 | 0.636599 | 0.001106 | 0.001294 | 0.001172 |
| unfused.test | RUN | 0.180244 | 0.443238 | 0.526214 | 0.001234 | 0.001406 | 0.001183 |
| unfused_typed.test | RUN | 0.182655 | 0.478013 | 0.546471 | 0.001202 | 0.001254 | 0.001286 |
| make_fused.test | RUN | 0.233805 | 0.555105 | 0.673032 | 0.001202 | 0.001344 | 0.001252 |
| make_fused_function_object.test | RUN | 0.181395 | 0.436257 | 0.510923 | 0.001173 | 0.001235 | 0.001136 |
| make_fused_procedure.test | RUN | 0.228155 | 0.546688 | 0.645041 | 0.001325 | 0.001466 | 0.001291 |
| make_unfused.test | RUN | 0.178333 | 0.435005 | 0.515506 | 0.001328 | 0.001392 | 0.001218 |
| invoke.test | RUN | 0.461542 | 1.595093 | 1.789499 | 0.001405 | 0.001350 | 0.001216 |
| invoke_function_object.test | RUN | 0.214423 | 0.569735 | 0.664088 | 0.001335 | 0.001424 | 0.001171 |
| invoke_procedure.test | RUN | 0.367674 | 1.190136 | 1.346299 | 0.001211 | 0.001103 | 0.001208 |
| swap.test | RUN | 0.273129 | 0.695135 | 0.817294 | 0.001094 | 0.001288 | 0.001175 |
| is_sequence.test | COMPILE | 0.046148 | 0.099266 | 0.105306 | — | — | — |
| is_view.test | COMPILE | 0.044658 | 0.099713 | 0.105037 | — | — | — |
| pair_deque.test | COMPILE | 0.098703 | 0.223401 | 0.254023 | — | — | — |
| pair_list.test | COMPILE | 0.093461 | 0.219346 | 0.245825 | — | — | — |
| pair_map.test | COMPILE | 0.099996 | 0.228162 | 0.256027 | — | — | — |
| pair_set.test | COMPILE | 0.100305 | 0.233341 | 0.259960 | — | — | — |
| pair_vector.test | COMPILE | 0.098899 | 0.224442 | 0.248549 | — | — | — |
| pair_nest.test | COMPILE | 0.040720 | 0.091096 | 0.096257 | — | — | — |
| index_sequence.test | COMPILE | 0.034000 | 0.063101 | 0.072919 | — | — | — |
| and.test | COMPILE | 0.025937 | 0.048678 | 0.052227 | — | — | — |
| tag_of.test | COMPILE | 0.043444 | 0.095399 | 0.103999 | — | — | — |
| unused.test | COMPILE | 0.023212 | 0.061632 | 0.063307 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.037555 | 0.095792 | 0.099137 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.032646 | 0.075358 | 0.093274 | — | — | — |
| quick.test | RUN | 0.133753 | 0.312633 | 0.320851 | 0.000358 | 0.000995 | 0.000848 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.002×, 1.004× | 1.001× |
| clang | 1.004× | 1.001×, 1.008× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000800s | 0.000806s | 0.000826s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000794s | 0.000815s | 0.000792s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000823s | 0.000826s | 0.000828s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000833s | 0.000800s | 0.000839s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000812s | 0.000825s | 0.000803s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000829s | 0.000794s | 0.000810s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000852s | 0.000802s | 0.000791s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 6 | 0.000830s | 0.000823s | 0.000792s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000812s | 0.000807s | 0.000816s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000796s | 0.000812s | 0.000820s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000823s | 0.000832s | 0.000837s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000827s | 0.000836s | 0.000827s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000805s | 0.000794s | 0.000819s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000839s | 0.000811s | 0.000848s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000822s | 0.000834s | 0.000807s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000824s | 0.000821s | 0.000803s | byte equality observed |
| adapt_struct.test | 10 | 0.000820s | 0.000815s | 0.000829s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000794s | 0.000799s | 0.000802s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000823s | 0.000804s | 0.000814s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000824s | 0.000794s | 0.000807s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000824s | 0.000819s | 0.000781s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000813s | 0.000820s | 0.000826s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000800s | 0.000832s | 0.000798s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000809s | 0.000823s | 0.000803s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000782s | 0.000784s | 0.000826s | byte equality observed |
| all.test | 10 | 0.000774s | 0.000798s | 0.000813s | byte equality observed |
| any.test | 10 | 0.000787s | 0.000789s | 0.000791s | byte equality observed |
| array.test | 10 | 0.000773s | 0.000809s | 0.000811s | byte equality observed |
| as_deque.test | 10 | 0.000786s | 0.000830s | 0.000802s | byte equality observed |
| as_list.test | 10 | 0.000811s | 0.000817s | 0.000823s | byte equality observed |
| as_map.test | 10 | 0.000799s | 0.000830s | 0.000800s | byte equality observed |
| as_map_assoc.test | 10 | 0.000820s | 0.000836s | 0.000794s | byte equality observed |
| as_set.test | 10 | 0.000815s | 0.000804s | 0.000826s | byte equality observed |
| as_vector.test | 10 | 0.000836s | 0.000806s | 0.000805s | byte equality observed |
| back_extended_deque.test | 10 | 0.000803s | 0.000774s | 0.000766s | byte equality observed |
| boost_array.test | 10 | 0.000793s | 0.000786s | 0.000795s | byte equality observed |
| boost_tuple.test | 10 | 0.000827s | 0.000816s | 0.000810s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000830s | 0.000783s | 0.000772s | byte equality observed |
| clear.test | 10 | 0.000809s | 0.000796s | 0.000806s | byte equality observed |
| cons.test | 10 | 0.000807s | 0.000805s | 0.000805s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000793s | 0.000768s | 0.000800s | byte equality observed |
| convert_deque.test | 10 | 0.000799s | 0.000792s | 0.000822s | byte equality observed |
| convert_list.test | 10 | 0.000807s | 0.000792s | 0.000816s | byte equality observed |
| convert_std_pair.test | 10 | 0.000794s | 0.000784s | 0.000809s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000792s | 0.000781s | 0.000775s | byte equality observed |
| convert_vector.test | 10 | 0.000805s | 0.000772s | 0.000820s | byte equality observed |
| copy.test | 10 | 0.000797s | 0.000793s | 0.000790s | byte equality observed |
| count.test | 10 | 0.000799s | 0.000778s | 0.000801s | byte equality observed |
| count_if.test | 10 | 0.000776s | 0.000807s | 0.000800s | byte equality observed |
| deduce_sequence.test | 10 | 0.000817s | 0.000806s | 0.000787s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000827s | 0.000808s | 0.000805s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000815s | 0.000817s | 0.000809s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000803s | 0.000789s | 0.000822s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000834s | 0.000819s | 0.000794s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000812s | 0.000798s | 0.000820s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000785s | 0.000765s | 0.000778s | byte equality observed |
| define_struct.test | 10 | 0.000806s | 0.000814s | 0.000817s | byte equality observed |
| define_struct_empty.test | 10 | 0.000800s | 0.000819s | 0.000819s | byte equality observed |
| define_struct_inline.test | 10 | 0.000797s | 0.000804s | 0.000845s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000823s | 0.000788s | 0.000843s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000767s | 0.000795s | 0.000804s | byte equality observed |
| define_struct_move.test | 10 | 0.000783s | 0.000790s | 0.000804s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000832s | 0.000793s | 0.000827s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000827s | 0.000824s | 0.000797s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000827s | 0.000803s | 0.000818s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000838s | 0.000820s | 0.000800s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000793s | 0.000803s | 0.000802s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000798s | 0.000813s | 0.000795s | byte equality observed |
| deque_comparison.test | 10 | 0.000795s | 0.000796s | 0.000802s | byte equality observed |
| deque_construction.test | 10 | 0.000797s | 0.000817s | 0.000792s | byte equality observed |
| deque_copy.test | 10 | 0.000791s | 0.000775s | 0.000803s | byte equality observed |
| deque_hash.test | 10 | 0.000797s | 0.000807s | 0.000787s | byte equality observed |
| deque_iterator.test | 10 | 0.000796s | 0.000755s | 0.000799s | byte equality observed |
| deque_make.test | 10 | 0.000791s | 0.000786s | 0.000790s | byte equality observed |
| deque_misc.test | 10 | 0.000802s | 0.000784s | 0.000849s | byte equality observed |
| deque_move.test | 10 | 0.000798s | 0.000803s | 0.000815s | byte equality observed |
| deque_mutate.test | 10 | 0.000812s | 0.000787s | 0.000776s | byte equality observed |
| deque_nest.test | 10 | 0.000805s | 0.000773s | 0.000774s | byte equality observed |
| deque_tie.test | 10 | 0.000807s | 0.000825s | 0.000778s | byte equality observed |
| deque_value_at.test | 10 | 0.000800s | 0.000800s | 0.000782s | byte equality observed |
| erase.test | 10 | 0.000810s | 0.000802s | 0.000827s | byte equality observed |
| erase_key.test | 10 | 0.000830s | 0.000814s | 0.000822s | byte equality observed |
| filter.test | 10 | 0.000806s | 0.000835s | 0.000809s | byte equality observed |
| filter_if.test | 10 | 0.000818s | 0.000820s | 0.000827s | byte equality observed |
| filter_view.test | 10 | 0.000812s | 0.000825s | 0.000855s | byte equality observed |
| find.test | 10 | 0.000823s | 0.000799s | 0.000814s | byte equality observed |
| find_if.test | 10 | 0.000809s | 0.000800s | 0.000786s | byte equality observed |
| flatten.test | 10 | 0.000818s | 0.000784s | 0.000790s | byte equality observed |
| flatten_view.test | 10 | 0.000815s | 0.000816s | 0.000806s | byte equality observed |
| fold.test | 10 | 0.000814s | 0.000800s | 0.000787s | byte equality observed |
| for_each.test | 10 | 0.000828s | 0.000832s | 0.000814s | byte equality observed |
| front_extended_deque.test | 10 | 0.000803s | 0.000798s | 0.000803s | byte equality observed |
| fused.test | 10 | 0.000786s | 0.000803s | 0.000825s | byte equality observed |
| fused_function_object.test | 10 | 0.000781s | 0.000794s | 0.000835s | byte equality observed |
| fused_procedure.test | 10 | 0.000804s | 0.000814s | 0.000796s | byte equality observed |
| github-176.test | 10 | 0.000786s | 0.000803s | 0.000863s | byte equality observed |
| hash.test | 10 | 0.000803s | 0.000778s | 0.000817s | byte equality observed |
| identity_view.test | 10 | 0.000788s | 0.000787s | 0.000818s | byte equality observed |
| insert.test | 10 | 0.000820s | 0.000814s | 0.000863s | byte equality observed |
| insert_range.test | 10 | 0.000806s | 0.000802s | 0.000842s | byte equality observed |
| invoke.test | 10 | 0.000819s | 0.000803s | 0.000791s | byte equality observed |
| invoke_function_object.test | 10 | 0.000783s | 0.000793s | 0.000794s | byte equality observed |
| invoke_procedure.test | 10 | 0.000794s | 0.000786s | 0.000815s | byte equality observed |
| io.test | 10 | 0.000867s | 0.000878s | 0.000895s | byte equality observed |
| iter_fold.test | 10 | 0.000801s | 0.000799s | 0.000822s | byte equality observed |
| iterator_range.test | 10 | 0.000828s | 0.000857s | 0.000828s | byte equality observed |
| join.test | 10 | 0.000783s | 0.000780s | 0.000786s | byte equality observed |
| joint_view.test | 10 | 0.000814s | 0.000803s | 0.000812s | byte equality observed |
| list_comparison.test | 10 | 0.000784s | 0.000792s | 0.000804s | byte equality observed |
| list_construction.test | 10 | 0.000781s | 0.000793s | 0.000820s | byte equality observed |
| list_copy.test | 10 | 0.000790s | 0.000819s | 0.000840s | byte equality observed |
| list_hash.test | 10 | 0.000780s | 0.000824s | 0.000796s | byte equality observed |
| list_iterator.test | 10 | 0.000818s | 0.000793s | 0.000800s | byte equality observed |
| list_make.test | 10 | 0.000795s | 0.000813s | 0.000803s | byte equality observed |
| list_misc.test | 10 | 0.000808s | 0.000764s | 0.000825s | byte equality observed |
| list_mutate.test | 10 | 0.000777s | 0.000804s | 0.000805s | byte equality observed |
| list_nest.test | 10 | 0.000775s | 0.000789s | 0.000786s | byte equality observed |
| list_tie.test | 10 | 0.000809s | 0.000764s | 0.000801s | byte equality observed |
| list_value_at.test | 10 | 0.000803s | 0.000818s | 0.000795s | byte equality observed |
| make_fused.test | 10 | 0.000787s | 0.000814s | 0.000804s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000783s | 0.000786s | 0.000816s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000783s | 0.000791s | 0.000784s | byte equality observed |
| make_list.test | 10 | 0.000792s | 0.000801s | 0.000800s | byte equality observed |
| make_unfused.test | 10 | 0.000805s | 0.000803s | 0.000781s | byte equality observed |
| make_vector.test | 10 | 0.000769s | 0.000791s | 0.000804s | byte equality observed |
| map.test | 10 | 0.000811s | 0.000827s | 0.000829s | byte equality observed |
| map_comparison.test | 10 | 0.000804s | 0.000813s | 0.000800s | byte equality observed |
| map_construction.test | 10 | 0.000790s | 0.000763s | 0.000811s | byte equality observed |
| map_copy.test | 10 | 0.000780s | 0.000780s | 0.000835s | byte equality observed |
| map_misc.test | 10 | 0.000804s | 0.000795s | 0.000808s | byte equality observed |
| map_move.test | 10 | 0.000815s | 0.000782s | 0.000826s | byte equality observed |
| map_mutate.test | 10 | 0.000803s | 0.000780s | 0.000801s | byte equality observed |
| map_tie.test | 10 | 0.000790s | 0.000772s | 0.000799s | byte equality observed |
| move.test | 10 | 0.000793s | 0.000791s | 0.000808s | byte equality observed |
| nil.test | 10 | 0.000805s | 0.000797s | 0.000802s | byte equality observed |
| none.test | 10 | 0.000794s | 0.000806s | 0.000780s | byte equality observed |
| nview.test | 10 | 0.000780s | 0.000806s | 0.000798s | byte equality observed |
| pop_back.test | 10 | 0.000813s | 0.000791s | 0.000795s | byte equality observed |
| pop_front.test | 10 | 0.000802s | 0.000798s | 0.000825s | byte equality observed |
| push_back.test | 10 | 0.000817s | 0.000810s | 0.000830s | byte equality observed |
| push_front.test | 10 | 0.000802s | 0.000832s | 0.000788s | byte equality observed |
| quick.test | 10 | 0.000359s | 0.000774s | 0.000802s | byte equality observed |
| ref_vector.test | 10 | 0.000800s | 0.000817s | 0.000790s | byte equality observed |
| remove.test | 10 | 0.000848s | 0.000807s | 0.000851s | byte equality observed |
| remove_if.test | 10 | 0.000812s | 0.000834s | 0.000830s | byte equality observed |
| repetitive_view.test | 10 | 0.000798s | 0.000790s | 0.000811s | byte equality observed |
| replace.test | 10 | 0.000820s | 0.000797s | 0.000820s | byte equality observed |
| replace_if.test | 10 | 0.000821s | 0.000841s | 0.000816s | byte equality observed |
| reverse.test | 10 | 0.000821s | 0.000800s | 0.000855s | byte equality observed |
| reverse_fold.test | 10 | 0.000779s | 0.000769s | 0.000813s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000814s | 0.000789s | 0.000814s | byte equality observed |
| reverse_view.test | 10 | 0.000800s | 0.000803s | 0.000788s | byte equality observed |
| segmented_find.test | 10 | 0.000784s | 0.000783s | 0.000811s | byte equality observed |
| segmented_find_if.test | 10 | 0.000797s | 0.000785s | 0.000844s | byte equality observed |
| segmented_fold.test | 10 | 0.000820s | 0.000806s | 0.000823s | byte equality observed |
| segmented_for_each.test | 10 | 0.000841s | 0.000804s | 0.000838s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000830s | 0.000843s | 0.000868s | byte equality observed |
| set.test | 10 | 0.000821s | 0.000832s | 0.000850s | byte equality observed |
| single_view.test | 10 | 0.000806s | 0.000815s | 0.000797s | byte equality observed |
| std_array.test | 10 | 0.000793s | 0.000772s | 0.000789s | byte equality observed |
| std_pair.test | 10 | 0.000793s | 0.000808s | 0.000819s | byte equality observed |
| std_tuple.test | 10 | 0.000776s | 0.000836s | 0.000790s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000804s | 0.000803s | 0.000785s | byte equality observed |
| swap.test | 10 | 0.000805s | 0.000802s | 0.000803s | byte equality observed |
| transform.test | 10 | 0.000832s | 0.000821s | 0.000855s | byte equality observed |
| transform_view.test | 10 | 0.000834s | 0.000803s | 0.000865s | byte equality observed |
| tuple_comparison.test | 10 | 0.000804s | 0.000774s | 0.000810s | byte equality observed |
| tuple_construction.test | 10 | 0.000790s | 0.000777s | 0.000776s | byte equality observed |
| tuple_conversion.test | 10 | 0.000809s | 0.000806s | 0.000786s | byte equality observed |
| tuple_copy.test | 10 | 0.000812s | 0.000800s | 0.000776s | byte equality observed |
| tuple_element.test | 10 | 0.000787s | 0.000799s | 0.000802s | byte equality observed |
| tuple_hash.test | 10 | 0.000801s | 0.000810s | 0.000797s | byte equality observed |
| tuple_make.test | 10 | 0.000792s | 0.000792s | 0.000798s | byte equality observed |
| tuple_misc.test | 10 | 0.000824s | 0.000779s | 0.000800s | byte equality observed |
| tuple_mutate.test | 10 | 0.000774s | 0.000783s | 0.000816s | byte equality observed |
| tuple_nest.test | 10 | 0.000776s | 0.000813s | 0.000795s | byte equality observed |
| tuple_tie.test | 10 | 0.000795s | 0.000784s | 0.000811s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000776s | 0.000801s | 0.000818s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000779s | 0.000809s | 0.000768s | byte equality observed |
| unfused.test | 10 | 0.000768s | 0.000817s | 0.000777s | byte equality observed |
| unfused_typed.test | 10 | 0.000786s | 0.000784s | 0.000792s | byte equality observed |
| vector_comparison.test | 10 | 0.000803s | 0.000824s | 0.000770s | byte equality observed |
| vector_construction.test | 10 | 0.000791s | 0.000794s | 0.000811s | byte equality observed |
| vector_conversion.test | 10 | 0.000801s | 0.000837s | 0.000780s | byte equality observed |
| vector_copy.test | 10 | 0.000820s | 0.000792s | 0.000780s | byte equality observed |
| vector_hash.test | 10 | 0.000819s | 0.000786s | 0.000779s | byte equality observed |
| vector_iterator.test | 10 | 0.000782s | 0.000788s | 0.000783s | byte equality observed |
| vector_make.test | 10 | 0.000808s | 0.000801s | 0.000810s | byte equality observed |
| vector_misc.test | 10 | 0.000814s | 0.000778s | 0.000823s | byte equality observed |
| vector_move.test | 10 | 0.000798s | 0.000828s | 0.000815s | byte equality observed |
| vector_mutate.test | 10 | 0.000803s | 0.000809s | 0.000772s | byte equality observed |
| vector_n.test | 10 | 0.000808s | 0.000777s | 0.000800s | byte equality observed |
| vector_nest.test | 10 | 0.000811s | 0.000782s | 0.000790s | byte equality observed |
| vector_tie.test | 10 | 0.000783s | 0.000779s | 0.000791s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000780s | 0.000782s | 0.000792s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000784s | 0.000798s | 0.000816s | byte equality observed |
| vector_value_at.test | 10 | 0.000802s | 0.000829s | 0.000808s | byte equality observed |
| zip.test | 10 | 0.000780s | 0.000812s | 0.000784s | byte equality observed |
| zip2.test | 10 | 0.000785s | 0.000808s | 0.000798s | byte equality observed |
| zip_ignore.test | 10 | 0.000784s | 0.000783s | 0.000799s | byte equality observed |
| zip_view.test | 10 | 0.000798s | 0.000808s | 0.000807s | byte equality observed |
| zip_view2.test | 10 | 0.000793s | 0.000805s | 0.000815s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000773s | 0.000777s | 0.000785s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
