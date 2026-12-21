# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.285467 | 0.625070 | 0.792530 | 0.001079 | 0.001022 | 0.001083 |
| any.test | RUN | 0.277125 | 0.591178 | 0.756991 | 0.001244 | 0.001303 | 0.001102 |
| clear.test | RUN | 0.201741 | 0.557516 | 0.631426 | 0.001216 | 0.001280 | 0.001153 |
| copy.test | RUN | 0.171399 | 0.411952 | 0.509029 | 0.001275 | 0.001248 | 0.001240 |
| count.test | RUN | 0.192256 | 0.456846 | 0.566909 | 0.001198 | 0.001284 | 0.001226 |
| count_if.test | RUN | 0.177794 | 0.421521 | 0.511618 | 0.001180 | 0.001132 | 0.001156 |
| erase.test | RUN | 0.257760 | 0.739809 | 0.855082 | 0.001168 | 0.001177 | 0.001004 |
| erase_key.test | RUN | 0.256469 | 0.732734 | 0.794450 | 0.001226 | 0.001202 | 0.001152 |
| filter.test | RUN | 0.225141 | 0.631884 | 0.734385 | 0.001346 | 0.001195 | 0.001080 |
| filter_if.test | RUN | 0.256133 | 0.738219 | 0.834354 | 0.001174 | 0.001258 | 0.001159 |
| find.test | RUN | 0.218528 | 0.497924 | 0.641685 | 0.001126 | 0.001119 | 0.001102 |
| find_if.test | RUN | 0.207614 | 0.458350 | 0.589459 | 0.001297 | 0.001222 | 0.001183 |
| fold.test | RUN | 0.227184 | 0.582702 | 0.727063 | 0.001288 | 0.001138 | 0.001218 |
| for_each.test | RUN | 0.204537 | 0.528801 | 0.614770 | 0.001355 | 0.001231 | 0.001009 |
| insert.test | RUN | 0.300636 | 0.909734 | 1.012201 | 0.001300 | 0.001340 | 0.001135 |
| insert_range.test | RUN | 0.301281 | 0.918093 | 1.026613 | 0.001303 | 0.001349 | 0.001071 |
| iter_fold.test | RUN | 0.344218 | 0.870563 | 1.176536 | 0.001114 | 0.001350 | 0.001221 |
| move.test | RUN | 0.173379 | 0.417072 | 0.504242 | 0.001347 | 0.001142 | 0.001029 |
| none.test | RUN | 0.274812 | 0.596692 | 0.778302 | 0.001198 | 0.001125 | 0.001060 |
| pop_back.test | RUN | 0.283669 | 0.816070 | 0.902794 | 0.001201 | 0.001290 | 0.001123 |
| pop_front.test | RUN | 0.233967 | 0.662571 | 0.733538 | 0.001281 | 0.001200 | 0.001137 |
| push_back.test | RUN | 0.293533 | 0.934568 | 0.994802 | 0.001201 | 0.001251 | 0.001090 |
| push_front.test | RUN | 0.260881 | 0.769190 | 0.850028 | 0.001275 | 0.001191 | 0.001115 |
| remove.test | RUN | 0.292620 | 0.880894 | 0.998862 | 0.001261 | 0.001260 | 0.001049 |
| remove_if.test | RUN | 0.253579 | 0.737450 | 0.842648 | 0.001158 | 0.001241 | 0.001068 |
| replace.test | RUN | 0.247331 | 0.715045 | 0.799322 | 0.001308 | 0.001258 | 0.001233 |
| replace_if.test | RUN | 0.245422 | 0.701651 | 0.786390 | 0.000944 | 0.001292 | 0.001161 |
| reverse_fold.test | RUN | 0.373427 | 0.981670 | 1.328259 | 0.001375 | 0.001273 | 0.001186 |
| reverse_iter_fold.test | RUN | 0.378603 | 1.013942 | 1.402710 | 0.001192 | 0.001244 | 0.001109 |
| reverse.test | RUN | 0.251133 | 0.739297 | 0.809375 | 0.001237 | 0.001221 | 0.001095 |
| segmented_for_each.test | RUN | 0.413898 | 1.389751 | 1.630367 | 0.001388 | 0.001160 | 0.001068 |
| segmented_find.test | RUN | 0.259682 | 0.747967 | 0.902994 | 0.001311 | 0.001249 | 0.001163 |
| segmented_find_if.test | RUN | 0.256326 | 0.725540 | 0.914661 | 0.001300 | 0.001230 | 0.001037 |
| segmented_fold.test | RUN | 0.326110 | 0.953075 | 1.162196 | 0.001375 | 0.001228 | 0.001148 |
| transform.test | RUN | 0.256513 | 0.777265 | 0.869262 | 0.001187 | 0.001264 | 0.001114 |
| join.test | RUN | 0.194810 | 0.476125 | 0.590101 | 0.001188 | 0.001226 | 0.001227 |
| zip.test | RUN | 0.315564 | 0.866044 | 1.126666 | 0.001155 | 0.001227 | 0.001143 |
| zip2.test | RUN | 0.318376 | 0.838912 | 1.080585 | 0.001266 | 0.001350 | 0.001096 |
| zip_ignore.test | RUN | 0.249145 | 0.578687 | 0.735381 | 0.001136 | 0.001040 | 0.001115 |
| flatten.test | RUN | 0.225655 | 0.648599 | 0.745988 | 0.001309 | 0.001384 | 0.001107 |
| ticket-5490.test | COMPILE | 0.119656 | 0.273888 | 0.336475 | — | — | — |
| as_deque.test | RUN | 0.229298 | 0.599425 | 0.787230 | 0.001184 | 0.001279 | 0.001214 |
| as_list.test | RUN | 0.258333 | 0.751991 | 0.839993 | 0.001252 | 0.001268 | 0.001202 |
| as_map.test | RUN | 0.264728 | 0.746394 | 0.858777 | 0.001151 | 0.001153 | 0.001107 |
| as_map_assoc.test | RUN | 0.252344 | 0.704013 | 0.804579 | 0.001254 | 0.001226 | 0.001162 |
| as_set.test | RUN | 0.292025 | 0.871258 | 1.007283 | 0.001479 | 0.001307 | 0.001045 |
| as_vector.test | RUN | 0.265999 | 0.789583 | 0.856862 | 0.001272 | 0.001155 | 0.001056 |
| boost_tuple.test | RUN | 0.273515 | 0.764598 | 0.874392 | 0.001153 | 0.001053 | 0.001096 |
| boost_tuple_iterator.test | RUN | 0.177162 | 0.453518 | 0.519724 | 0.001076 | 0.001300 | 0.001223 |
| cons.test | RUN | 0.336733 | 0.879502 | 1.018083 | 0.001126 | 0.001132 | 0.001156 |
| convert_boost_tuple.test | RUN | 0.209301 | 0.669529 | 0.680496 | 0.001379 | 0.001402 | 0.000832 |
| convert_deque.test | RUN | 0.207634 | 0.647639 | 0.667994 | 0.001096 | 0.001181 | 0.001082 |
| convert_list.test | RUN | 0.210257 | 0.660705 | 0.684498 | 0.001299 | 0.001139 | 0.001147 |
| convert_std_pair.test | RUN | 0.216510 | 0.666254 | 0.701981 | 0.001305 | 0.001121 | 0.001226 |
| convert_std_tuple.test | RUN | 0.209648 | 0.646875 | 0.686627 | 0.001144 | 0.001153 | 0.001098 |
| convert_vector.test | RUN | 0.209648 | 0.655358 | 0.668913 | 0.001250 | 0.001168 | 0.001139 |
| filter_view.test | RUN | 0.246297 | 0.697787 | 0.800932 | 0.001158 | 0.001239 | 0.001313 |
| hash.test | RUN | 0.246581 | 0.628007 | 0.776551 | 0.000950 | 0.001363 | 0.001364 |
| io.test | RUN | 0.283879 | 0.900613 | 0.945614 | 0.001316 | 0.001480 | 0.001498 |
| iterator_range.test | RUN | 0.240254 | 0.660173 | 0.762199 | 0.001236 | 0.001139 | 0.001388 |
| joint_view.test | RUN | 0.332411 | 1.099097 | 1.177747 | 0.001382 | 0.001292 | 0.001315 |
| list_comparison.test | RUN | 0.180114 | 0.463896 | 0.552406 | 0.001418 | 0.001077 | 0.001154 |
| list_construction.test | RUN | 0.182387 | 0.440307 | 0.527880 | 0.001186 | 0.001104 | 0.001074 |
| list_copy.test | RUN | 0.273748 | 0.807822 | 0.971895 | 0.001504 | 0.001093 | 0.001183 |
| list_iterator.test | RUN | 0.178110 | 0.441683 | 0.515034 | 0.001148 | 0.001254 | 0.001173 |
| list_hash.test | RUN | 0.244656 | 0.915800 | 0.768046 | 0.001142 | 0.001230 | 0.001125 |
| list_make.test | RUN | 0.193634 | 0.494215 | 0.608895 | 0.001272 | 0.001050 | 0.001291 |
| list_misc.test | RUN | 0.242454 | 0.584459 | 0.705268 | 0.001152 | 0.001194 | 0.001137 |
| list_mutate.test | RUN | 0.167481 | 0.391582 | 0.468411 | 0.001177 | 0.001171 | 0.001247 |
| list_nest.test | RUN | 0.337420 | 1.104863 | 1.331421 | 0.001174 | 0.001190 | 0.001059 |
| list_tie.test | RUN | 0.182657 | 0.446962 | 0.535853 | 0.001346 | 0.001167 | 0.001201 |
| list_value_at.test | RUN | 0.179015 | 0.403035 | 0.501801 | 0.001078 | 0.001229 | 0.001092 |
| deque_comparison.test | RUN | 0.182260 | 0.465569 | 0.536184 | 0.001031 | 0.001113 | 0.001089 |
| deque_construction.test | RUN | 0.185740 | 0.432877 | 0.586290 | 0.001340 | 0.001244 | 0.001056 |
| deque_copy.test | RUN | 0.259593 | 0.753504 | 0.858504 | 0.001158 | 0.001035 | 0.001086 |
| deque_iterator.test | RUN | 0.183241 | 0.482048 | 0.531383 | 0.001320 | 0.001357 | 0.001170 |
| deque_hash.test | RUN | 0.247997 | 0.869191 | 0.763783 | 0.001093 | 0.001258 | 0.001309 |
| deque_is_constructible.test | COMPILE | 0.099234 | 0.204652 | 0.241178 | — | — | — |
| deque_make.test | RUN | 0.188598 | 0.473277 | 0.568106 | 0.001334 | 0.001391 | 0.001329 |
| deque_misc.test | RUN | 0.237534 | 0.587541 | 0.694489 | 0.001185 | 0.001167 | 0.001125 |
| deque_move.test | RUN | 0.188542 | 0.475656 | 0.548164 | 0.001108 | 0.001214 | 0.001362 |
| deque_mutate.test | RUN | 0.171479 | 0.382470 | 0.476799 | 0.001182 | 0.001357 | 0.001288 |
| deque_nest.test | RUN | 0.493520 | 1.807016 | 2.163457 | 0.001313 | 0.001247 | 0.001221 |
| deque_tie.test | RUN | 0.171237 | 0.400922 | 0.507556 | 0.001180 | 0.001173 | 0.001008 |
| deque_value_at.test | RUN | 0.171495 | 0.412738 | 0.489967 | 0.001274 | 0.001158 | 0.001091 |
| front_extended_deque.test | RUN | 0.247509 | 0.578790 | 0.756052 | 0.001189 | 0.001275 | 0.001090 |
| back_extended_deque.test | RUN | 0.241193 | 0.587254 | 0.727965 | 0.001262 | 0.001160 | 0.001150 |
| make_list.test | RUN | 0.191455 | 0.501762 | 0.574310 | 0.001427 | 0.001191 | 0.001157 |
| make_vector.test | RUN | 0.194142 | 0.468387 | 0.615817 | 0.001141 | 0.001318 | 0.001150 |
| map.test | RUN | 0.280592 | 0.749383 | 0.820389 | 0.001125 | 0.001290 | 0.001219 |
| map_comparison.test | RUN | 0.184752 | 0.475332 | 0.563639 | 0.001217 | 0.001157 | 0.001198 |
| map_construction.test | RUN | 0.189839 | 0.459230 | 0.553229 | 0.001333 | 0.001110 | 0.001231 |
| map_copy.test | RUN | 0.224201 | 0.578013 | 0.696517 | 0.001188 | 0.001270 | 0.001125 |
| map_misc.test | RUN | 0.241514 | 0.593826 | 0.685019 | 0.001247 | 0.001145 | 0.000985 |
| map_move.test | RUN | 0.191296 | 0.490587 | 0.553442 | 0.001291 | 0.001120 | 0.001123 |
| map_mutate.test | RUN | 0.171873 | 0.395905 | 0.484151 | 0.001159 | 0.001185 | 0.001059 |
| map_tie.test | RUN | 0.174233 | 0.387244 | 0.502694 | 0.001241 | 0.001237 | 0.001151 |
| nil.test | RUN | 0.121139 | 0.274149 | 0.342729 | 0.001302 | 0.001162 | 0.001074 |
| nview.test | RUN | 0.233089 | 0.575377 | 0.704549 | 0.001233 | 0.001520 | 0.001226 |
| reverse_view.test | RUN | 0.336637 | 0.956872 | 1.071490 | 0.001463 | 0.001364 | 0.001298 |
| segmented_iterator_range.test | RUN | 0.361560 | 1.109711 | 1.343666 | 0.001271 | 0.001208 | 0.001175 |
| set.test | RUN | 0.235144 | 0.640737 | 0.730241 | 0.001214 | 0.001224 | 0.001106 |
| single_view.test | RUN | 0.218270 | 0.581779 | 0.666482 | 0.001457 | 0.001254 | 0.001145 |
| std_pair.test | RUN | 0.277400 | 0.743778 | 0.883123 | 0.001352 | 0.001199 | 0.001178 |
| boost_array.test | RUN | 0.218449 | 0.519342 | 0.631992 | 0.001050 | 0.001176 | 0.001190 |
| array.test | RUN | 0.212377 | 0.508969 | 0.616233 | 0.001200 | 0.001316 | 0.001121 |
| std_array.test | RUN | 0.215611 | 0.513691 | 0.648301 | 0.001422 | 0.001154 | 0.001088 |
| tuple_comparison.test | RUN | 0.198190 | 0.490407 | 0.575399 | 0.001260 | 0.001197 | 0.001168 |
| tuple_construction.test | RUN | 0.201222 | 0.468880 | 0.600136 | 0.001253 | 0.001168 | 0.001164 |
| tuple_conversion.test | RUN | 0.423247 | 1.507365 | 1.994234 | 0.001307 | 0.001336 | 0.000969 |
| tuple_copy.test | RUN | 0.278389 | 0.855353 | 1.002808 | 0.001291 | 0.001168 | 0.001231 |
| tuple_element.test | RUN | 0.189277 | 0.439669 | 0.545437 | 0.001139 | 0.001190 | 0.001166 |
| tuple_make.test | RUN | 0.203443 | 0.507302 | 0.617825 | 0.001064 | 0.001160 | 0.001170 |
| tuple_misc.test | RUN | 0.253289 | 0.605649 | 0.733375 | 0.001215 | 0.001106 | 0.001053 |
| tuple_mutate.test | RUN | 0.176944 | 0.413818 | 0.515849 | 0.001291 | 0.001188 | 0.001217 |
| tuple_nest.test | RUN | 0.692887 | 3.091784 | 3.746302 | 0.001190 | 0.001282 | 0.001260 |
| tuple_hash.test | RUN | 0.261284 | 0.910599 | 0.763123 | 0.001193 | 0.001272 | 0.001171 |
| tuple_tie.test | RUN | 0.190848 | 0.454535 | 0.555584 | 0.001343 | 0.001133 | 0.001308 |
| tuple_traits__maybe_variadic.test | RUN | 0.203570 | 0.565826 | 0.610227 | 0.001241 | 0.001069 | 0.001198 |
| tuple_traits__no_variadic.test | RUN | 0.225224 | 0.587021 | 0.645035 | 0.001187 | 0.001212 | 0.001346 |
| transform_view.test | RUN | 0.321031 | 0.941931 | 1.040955 | 0.001491 | 0.001351 | 0.001224 |
| identity_view.test | RUN | 0.295289 | 0.879500 | 1.009241 | 0.001292 | 0.001188 | 0.001191 |
| vector_comparison.test | RUN | 0.185424 | 0.474230 | 0.550316 | 0.001320 | 0.001309 | 0.001064 |
| vector_construction.test | RUN | 0.182806 | 0.447223 | 0.531847 | 0.001168 | 0.001322 | 0.001196 |
| vector_conversion.test | RUN | 0.503358 | 2.016781 | 2.567120 | 0.001228 | 0.001318 | 0.001060 |
| vector_copy.test | RUN | 0.274655 | 0.882544 | 1.008873 | 0.001191 | 0.001219 | 0.001087 |
| vector_iterator.test | RUN | 0.178704 | 0.442103 | 0.539535 | 0.001203 | 0.001211 | 0.001308 |
| vector_make.test | RUN | 0.186942 | 0.472448 | 0.587951 | 0.001160 | 0.001194 | 0.001306 |
| vector_misc.test | RUN | 0.239008 | 0.602550 | 0.701277 | 0.001189 | 0.001122 | 0.001152 |
| vector_move.test | RUN | 0.194868 | 0.481243 | 0.546081 | 0.001225 | 0.001177 | 0.001292 |
| vector_mutate.test | RUN | 0.167317 | 0.384818 | 0.539126 | 0.001088 | 0.001112 | 0.001234 |
| vector_n.test | RUN | 0.208822 | 0.493031 | 0.638840 | 0.001143 | 0.001309 | 0.001227 |
| vector_nest.test | RUN | 0.725293 | 3.311148 | 3.647247 | 0.001282 | 0.001160 | 0.001096 |
| vector_hash.test | RUN | 0.249159 | 0.887630 | 0.746180 | 0.001301 | 0.001199 | 0.001118 |
| vector_tie.test | RUN | 0.183547 | 0.439781 | 0.532424 | 0.001248 | 0.001247 | 0.001092 |
| vector_traits__maybe_variadic.test | RUN | 0.190233 | 0.479023 | 0.553241 | 0.001295 | 0.001159 | 0.001103 |
| vector_traits__no_variadic.test | RUN | 0.204996 | 0.530577 | 0.572383 | 0.001119 | 0.001117 | 0.001195 |
| vector_value_at.test | RUN | 0.171316 | 0.403648 | 0.496311 | 0.001262 | 0.001347 | 0.001150 |
| zip_view.test | RUN | 0.350769 | 0.965014 | 1.299477 | 0.001206 | 0.001186 | 0.001226 |
| zip_view2.test | RUN | 0.285890 | 0.760003 | 0.953091 | 0.001090 | 0.001098 | 0.001082 |
| zip_view_ignore.test | RUN | 0.259526 | 0.704776 | 0.853004 | 0.001378 | 0.001092 | 0.001132 |
| repetitive_view.test | RUN | 0.444904 | 1.251232 | 1.682069 | 0.001326 | 0.001264 | 0.001129 |
| deduce_sequence.test | RUN | 0.216889 | 0.533963 | 0.650392 | 0.001171 | 0.001279 | 0.001128 |
| adapt_adt_named.test | RUN | 0.265931 | 0.765526 | 0.846701 | 0.001184 | 0.001168 | 0.001223 |
| adapt_adt_named_empty.test | RUN | 0.228511 | 0.618615 | 0.698205 | 0.001424 | 0.001275 | 0.001222 |
| adapt_adt.test | RUN | 0.300239 | 1.017107 | 1.020735 | 0.001196 | 0.001166 | 0.001220 |
| adapt_adt_empty.test | RUN | 0.226105 | 0.610773 | 0.702693 | 0.001213 | 0.001168 | 0.001248 |
| adapt_assoc_adt_named.test | RUN | 0.294247 | 0.792254 | 0.917004 | 0.001308 | 0.001279 | 0.001185 |
| adapt_assoc_adt_named_empty.test | RUN | 0.232794 | 0.620626 | 0.691055 | 0.001226 | 0.001108 | 0.001294 |
| adapt_assoc_adt.test | RUN | 0.297321 | 0.838397 | 0.955401 | 0.000995 | 0.001292 | 0.001068 |
| adapt_assoc_adt_empty.test | RUN | 0.226354 | 0.625622 | 0.698356 | 0.001286 | 0.001138 | 0.001053 |
| adapt_assoc_struct_named.test | RUN | 0.292253 | 0.777770 | 0.889440 | 0.001223 | 0.001223 | 0.001085 |
| adapt_assoc_struct_named_empty.test | RUN | 0.231828 | 0.614660 | 0.689037 | 0.001359 | 0.001230 | 0.001206 |
| adapt_assoc_struct.test | RUN | 0.265339 | 0.726956 | 0.825665 | 0.001327 | 0.001098 | 0.001165 |
| adapt_assoc_struct_empty.test | RUN | 0.223056 | 0.602857 | 0.693431 | 0.001195 | 0.001196 | 0.001046 |
| adapt_assoc_tpl_adt.test | RUN | 0.306145 | 0.848303 | 0.971064 | 0.000973 | 0.001234 | 0.001255 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.236784 | 0.616762 | 0.702132 | 0.001485 | 0.001286 | 0.001235 |
| adapt_assoc_tpl_struct.test | RUN | 0.253365 | 0.721321 | 0.813142 | 0.001202 | 0.001246 | 0.001108 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.228519 | 0.605690 | 0.693432 | 0.001346 | 0.000918 | 0.001104 |
| adapt_struct_named.test | RUN | 0.262014 | 0.754018 | 0.825828 | 0.001345 | 0.001316 | 0.001148 |
| adapt_struct_named_empty.test | RUN | 0.231439 | 0.622703 | 0.686438 | 0.001342 | 0.001084 | 0.001114 |
| adapt_struct.test | RUN | 0.287569 | 0.849930 | 0.920315 | 0.001278 | 0.001218 | 0.001167 |
| adapt_struct_empty.test | RUN | 0.228081 | 0.621268 | 0.691414 | 0.001388 | 0.001097 | 0.001142 |
| adapt_tpl_adt.test | RUN | 0.297742 | 0.971463 | 0.972250 | 0.001373 | 0.001144 | 0.001225 |
| adapt_tpl_adt_empty.test | RUN | 0.229978 | 0.616182 | 0.706345 | 0.001272 | 0.001178 | 0.001236 |
| adapt_tpl_struct.test | RUN | 0.242818 | 0.684630 | 0.765613 | 0.001239 | 0.001189 | 0.001080 |
| adapt_tpl_struct_empty.test | RUN | 0.227093 | 0.630011 | 0.701757 | 0.001213 | 0.001095 | 0.001122 |
| adt_attribute_proxy.test | RUN | 0.259734 | 0.588638 | 0.734327 | 0.001246 | 0.001172 | 0.001084 |
| define_struct.test | RUN | 0.309890 | 0.839742 | 0.964639 | 0.001366 | 0.001195 | 0.001058 |
| define_struct_empty.test | RUN | 0.273913 | 0.694810 | 0.798814 | 0.001294 | 0.001170 | 0.001156 |
| define_struct_move.test | RUN | 0.172161 | 0.387432 | 0.458019 | 0.001247 | 0.001133 | 0.001097 |
| define_struct_inline.test | RUN | 0.328955 | 1.000904 | 1.087377 | 0.001348 | 0.001415 | 0.001221 |
| define_struct_inline_empty.test | RUN | 0.269881 | 0.683947 | 0.812018 | 0.001020 | 0.001262 | 0.001202 |
| define_struct_inline_move.test | RUN | 0.171666 | 0.396831 | 0.477917 | 0.001173 | 0.001224 | 0.001248 |
| define_assoc_struct.test | RUN | 0.297383 | 0.788938 | 0.941316 | 0.001332 | 0.001253 | 0.001098 |
| define_assoc_struct_empty.test | RUN | 0.272073 | 0.704697 | 0.788579 | 0.001275 | 0.001288 | 0.001112 |
| define_assoc_struct_move.test | RUN | 0.170720 | 0.383708 | 0.480568 | 0.001305 | 0.001258 | 0.001093 |
| define_tpl_struct.test | RUN | 0.301413 | 0.802213 | 0.923805 | 0.001293 | 0.001152 | 0.001021 |
| define_tpl_struct_empty.test | RUN | 0.268001 | 0.694766 | 0.808146 | 0.001148 | 0.001168 | 0.001092 |
| define_tpl_struct_move.test | RUN | 0.176855 | 0.392403 | 0.479711 | 0.001406 | 0.001227 | 0.001224 |
| define_tpl_struct_inline.test | RUN | 0.324921 | 0.947000 | 1.007414 | 0.001334 | 0.001232 | 0.001127 |
| define_tpl_struct_inline_empty.test | RUN | 0.269602 | 0.713060 | 0.800560 | 0.001196 | 0.001360 | 0.001155 |
| define_tpl_struct_inline_move.test | RUN | 0.172267 | 0.376131 | 0.477947 | 0.001252 | 0.001252 | 0.001208 |
| define_assoc_tpl_struct.test | RUN | 0.303255 | 0.798746 | 0.950316 | 0.001091 | 0.001291 | 0.001266 |
| define_assoc_tpl_struct_empty.test | RUN | 0.270936 | 0.692866 | 0.797152 | 0.001238 | 0.001146 | 0.001061 |
| define_assoc_tpl_struct_move.test | RUN | 0.171004 | 0.390618 | 0.489426 | 0.001209 | 0.001253 | 0.001205 |
| std_tuple.test | RUN | 0.180073 | 0.436936 | 0.528196 | 0.001309 | 0.001200 | 0.001002 |
| std_tuple_iterator.test | RUN | 0.179249 | 0.460207 | 0.535593 | 0.001207 | 0.001033 | 0.001139 |
| ref_vector.test | RUN | 0.200262 | 0.472138 | 0.574158 | 0.001311 | 0.001145 | 0.001225 |
| flatten_view.test | RUN | 0.216747 | 0.584396 | 0.682251 | 0.001296 | 0.001240 | 0.001131 |
| github-159.test | COMPILE | 0.098636 | 0.208576 | 0.249269 | — | — | — |
| github-176.test | RUN | 0.206341 | 0.508133 | 0.580036 | 0.001329 | 0.001129 | 0.001088 |
| size.test | COMPILE | 0.167354 | 0.359386 | 0.450238 | — | — | — |
| fused.test | RUN | 0.237837 | 0.540959 | 0.675664 | 0.001177 | 0.001077 | 0.001145 |
| fused_function_object.test | RUN | 0.175883 | 0.417548 | 0.507646 | 0.001156 | 0.001077 | 0.001163 |
| fused_procedure.test | RUN | 0.230285 | 0.517477 | 0.641172 | 0.001203 | 0.001249 | 0.001245 |
| unfused.test | RUN | 0.180301 | 0.425756 | 0.530520 | 0.001203 | 0.001173 | 0.001138 |
| unfused_typed.test | RUN | 0.188238 | 0.456212 | 0.543226 | 0.001207 | 0.001293 | 0.001302 |
| make_fused.test | RUN | 0.237927 | 0.546468 | 0.673870 | 0.001317 | 0.001113 | 0.001131 |
| make_fused_function_object.test | RUN | 0.185377 | 0.423040 | 0.518191 | 0.001187 | 0.001133 | 0.001238 |
| make_fused_procedure.test | RUN | 0.231727 | 0.511169 | 0.656334 | 0.001397 | 0.001158 | 0.001289 |
| make_unfused.test | RUN | 0.180884 | 0.424076 | 0.521651 | 0.001343 | 0.001248 | 0.001082 |
| invoke.test | RUN | 0.460313 | 1.519319 | 1.779556 | 0.001248 | 0.001192 | 0.001038 |
| invoke_function_object.test | RUN | 0.218414 | 0.554341 | 0.675483 | 0.001374 | 0.001258 | 0.001263 |
| invoke_procedure.test | RUN | 0.365634 | 1.124592 | 1.345908 | 0.001280 | 0.001286 | 0.001149 |
| swap.test | RUN | 0.280608 | 0.679041 | 0.853812 | 0.001332 | 0.001209 | 0.001240 |
| is_sequence.test | COMPILE | 0.045093 | 0.095940 | 0.105241 | — | — | — |
| is_view.test | COMPILE | 0.046508 | 0.095528 | 0.104376 | — | — | — |
| pair_deque.test | COMPILE | 0.100817 | 0.217231 | 0.274260 | — | — | — |
| pair_list.test | COMPILE | 0.096799 | 0.217853 | 0.260813 | — | — | — |
| pair_map.test | COMPILE | 0.101144 | 0.226711 | 0.251664 | — | — | — |
| pair_set.test | COMPILE | 0.101328 | 0.222652 | 0.258625 | — | — | — |
| pair_vector.test | COMPILE | 0.100479 | 0.218519 | 0.254960 | — | — | — |
| pair_nest.test | COMPILE | 0.040335 | 0.087141 | 0.098798 | — | — | — |
| index_sequence.test | COMPILE | 0.033964 | 0.060449 | 0.071886 | — | — | — |
| and.test | COMPILE | 0.025806 | 0.046151 | 0.051850 | — | — | — |
| tag_of.test | COMPILE | 0.045349 | 0.091924 | 0.103344 | — | — | — |
| unused.test | COMPILE | 0.023211 | 0.058364 | 0.060920 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.043761 | 0.094723 | 0.102019 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.027459 | 0.088186 | 0.084254 | — | — | — |
| quick.test | RUN | 0.130661 | 0.299591 | 0.323419 | 0.000372 | 0.000865 | 0.000785 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.990×, 0.996× | 0.992× |
| clang | 1.000× | 0.989×, 1.011× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000824s | 0.000797s | 0.000801s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000781s | 0.000807s | 0.000805s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000801s | 0.000825s | 0.000828s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000832s | 0.000836s | 0.000824s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000848s | 0.000839s | 0.000825s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000805s | 0.000827s | 0.000784s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000821s | 0.000838s | 0.000787s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000801s | 0.000831s | 0.000806s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000818s | 0.000818s | 0.000806s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000814s | 0.000835s | 0.000789s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000821s | 0.000819s | 0.000792s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000808s | 0.000813s | 0.000796s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000824s | 0.000826s | 0.000802s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000813s | 0.000801s | 0.000816s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000808s | 0.000806s | 0.000838s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000804s | 0.000794s | 0.000847s | byte equality observed |
| adapt_struct.test | 10 | 0.000824s | 0.000812s | 0.000799s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000814s | 0.000823s | 0.000807s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000821s | 0.000797s | 0.000827s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000837s | 0.000789s | 0.000858s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000816s | 0.000809s | 0.000813s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000825s | 0.000804s | 0.000831s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000822s | 0.000798s | 0.000838s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000809s | 0.000805s | 0.000800s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000832s | 0.000806s | 0.000817s | byte equality observed |
| all.test | 10 | 0.000810s | 0.000798s | 0.000813s | byte equality observed |
| any.test | 10 | 0.000791s | 0.000818s | 0.000814s | byte equality observed |
| array.test | 10 | 0.000779s | 0.000787s | 0.000787s | byte equality observed |
| as_deque.test | 10 | 0.000791s | 0.000775s | 0.000774s | byte equality observed |
| as_list.test | 10 | 0.000800s | 0.000803s | 0.000838s | byte equality observed |
| as_map.test | 10 | 0.000806s | 0.000845s | 0.000821s | byte equality observed |
| as_map_assoc.test | 10 | 0.000814s | 0.000800s | 0.000835s | byte equality observed |
| as_set.test | 10 | 0.000838s | 0.000812s | 0.000832s | byte equality observed |
| as_vector.test | 10 | 0.000848s | 0.000824s | 0.000832s | byte equality observed |
| back_extended_deque.test | 10 | 0.000799s | 0.000798s | 0.000811s | byte equality observed |
| boost_array.test | 10 | 0.000813s | 0.000827s | 0.000791s | byte equality observed |
| boost_tuple.test | 10 | 0.000818s | 0.000798s | 0.000836s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000776s | 0.000776s | 0.000815s | byte equality observed |
| clear.test | 10 | 0.000813s | 0.000796s | 0.000794s | byte equality observed |
| cons.test | 10 | 0.000825s | 0.000822s | 0.000805s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000797s | 0.000788s | 0.000786s | byte equality observed |
| convert_deque.test | 10 | 0.000790s | 0.000786s | 0.000774s | byte equality observed |
| convert_list.test | 10 | 0.000801s | 0.000779s | 0.000820s | byte equality observed |
| convert_std_pair.test | 10 | 0.000805s | 0.000825s | 0.000786s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000826s | 0.000816s | 0.000791s | byte equality observed |
| convert_vector.test | 10 | 0.000809s | 0.000802s | 0.000801s | byte equality observed |
| copy.test | 10 | 0.000808s | 0.000787s | 0.000802s | byte equality observed |
| count.test | 10 | 0.000809s | 0.000801s | 0.000811s | byte equality observed |
| count_if.test | 10 | 0.000797s | 0.000769s | 0.000802s | byte equality observed |
| deduce_sequence.test | 10 | 0.000785s | 0.000800s | 0.000802s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000800s | 0.000847s | 0.000831s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000807s | 0.000809s | 0.000808s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000795s | 0.000816s | 0.000799s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000797s | 0.000817s | 0.000793s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000818s | 0.000847s | 0.000809s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000808s | 0.000832s | 0.000792s | byte equality observed |
| define_struct.test | 10 | 0.000841s | 0.000809s | 0.000810s | byte equality observed |
| define_struct_empty.test | 10 | 0.000826s | 0.000799s | 0.000782s | byte equality observed |
| define_struct_inline.test | 10 | 0.000827s | 0.000834s | 0.000804s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000806s | 0.000791s | 0.000815s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000799s | 0.000763s | 0.000797s | byte equality observed |
| define_struct_move.test | 10 | 0.000786s | 0.000788s | 0.000810s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000850s | 0.000822s | 0.000820s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000833s | 0.000794s | 0.000784s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000819s | 0.000830s | 0.000790s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000806s | 0.000804s | 0.000797s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000802s | 0.000785s | 0.000792s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000778s | 0.000783s | 0.000782s | byte equality observed |
| deque_comparison.test | 10 | 0.000776s | 0.000802s | 0.000804s | byte equality observed |
| deque_construction.test | 10 | 0.000808s | 0.000809s | 0.000789s | byte equality observed |
| deque_copy.test | 10 | 0.000789s | 0.000801s | 0.000803s | byte equality observed |
| deque_hash.test | 10 | 0.000798s | 0.000808s | 0.000813s | byte equality observed |
| deque_iterator.test | 10 | 0.000800s | 0.000805s | 0.000777s | byte equality observed |
| deque_make.test | 10 | 0.000822s | 0.000802s | 0.000794s | byte equality observed |
| deque_misc.test | 10 | 0.000812s | 0.000835s | 0.000809s | byte equality observed |
| deque_move.test | 10 | 0.000799s | 0.000826s | 0.000821s | byte equality observed |
| deque_mutate.test | 10 | 0.000807s | 0.000797s | 0.000800s | byte equality observed |
| deque_nest.test | 10 | 0.000808s | 0.000818s | 0.000769s | byte equality observed |
| deque_tie.test | 10 | 0.000763s | 0.000819s | 0.000780s | byte equality observed |
| deque_value_at.test | 10 | 0.000776s | 0.000777s | 0.000768s | byte equality observed |
| erase.test | 10 | 0.000776s | 0.000814s | 0.000818s | byte equality observed |
| erase_key.test | 10 | 0.000819s | 0.000844s | 0.000795s | byte equality observed |
| filter.test | 10 | 0.000800s | 0.000804s | 0.000801s | byte equality observed |
| filter_if.test | 10 | 0.000828s | 0.000805s | 0.000820s | byte equality observed |
| filter_view.test | 10 | 0.000845s | 0.000828s | 0.000839s | byte equality observed |
| find.test | 10 | 0.000820s | 0.000788s | 0.000807s | byte equality observed |
| find_if.test | 10 | 0.000792s | 0.000800s | 0.000806s | byte equality observed |
| flatten.test | 10 | 0.000792s | 0.000811s | 0.000799s | byte equality observed |
| flatten_view.test | 10 | 0.000800s | 0.000785s | 0.000799s | byte equality observed |
| fold.test | 10 | 0.000800s | 0.000837s | 0.000804s | byte equality observed |
| for_each.test | 10 | 0.000813s | 0.000823s | 0.000830s | byte equality observed |
| front_extended_deque.test | 10 | 0.000801s | 0.000799s | 0.000789s | byte equality observed |
| fused.test | 10 | 0.000807s | 0.000799s | 0.000798s | byte equality observed |
| fused_function_object.test | 10 | 0.000801s | 0.000793s | 0.000809s | byte equality observed |
| fused_procedure.test | 10 | 0.000788s | 0.000790s | 0.000775s | byte equality observed |
| github-176.test | 10 | 0.000786s | 0.000788s | 0.000798s | byte equality observed |
| hash.test | 10 | 0.000814s | 0.000795s | 0.000786s | byte equality observed |
| identity_view.test | 10 | 0.000826s | 0.000829s | 0.000802s | byte equality observed |
| insert.test | 10 | 0.000817s | 0.000815s | 0.000828s | byte equality observed |
| insert_range.test | 10 | 0.000833s | 0.000822s | 0.000798s | byte equality observed |
| invoke.test | 10 | 0.000788s | 0.000793s | 0.000792s | byte equality observed |
| invoke_function_object.test | 10 | 0.000793s | 0.000801s | 0.000782s | byte equality observed |
| invoke_procedure.test | 10 | 0.000793s | 0.000761s | 0.000808s | byte equality observed |
| io.test | 10 | 0.000885s | 0.000894s | 0.000886s | byte equality observed |
| iter_fold.test | 10 | 0.000802s | 0.000792s | 0.000798s | byte equality observed |
| iterator_range.test | 10 | 0.000810s | 0.000829s | 0.000817s | byte equality observed |
| join.test | 10 | 0.000804s | 0.000797s | 0.000782s | byte equality observed |
| joint_view.test | 10 | 0.000826s | 0.000846s | 0.000814s | byte equality observed |
| list_comparison.test | 10 | 0.000815s | 0.000785s | 0.000818s | byte equality observed |
| list_construction.test | 10 | 0.000783s | 0.000793s | 0.000819s | byte equality observed |
| list_copy.test | 10 | 0.000805s | 0.000783s | 0.000819s | byte equality observed |
| list_hash.test | 10 | 0.000792s | 0.000804s | 0.000826s | byte equality observed |
| list_iterator.test | 10 | 0.000809s | 0.000779s | 0.000815s | byte equality observed |
| list_make.test | 10 | 0.000807s | 0.000771s | 0.000788s | byte equality observed |
| list_misc.test | 10 | 0.000811s | 0.000773s | 0.000802s | byte equality observed |
| list_mutate.test | 10 | 0.000780s | 0.000778s | 0.000805s | byte equality observed |
| list_nest.test | 10 | 0.000786s | 0.000803s | 0.000829s | byte equality observed |
| list_tie.test | 10 | 0.000789s | 0.000787s | 0.000828s | byte equality observed |
| list_value_at.test | 10 | 0.000812s | 0.000780s | 0.000821s | byte equality observed |
| make_fused.test | 10 | 0.000783s | 0.000808s | 0.000809s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000815s | 0.000804s | 0.000817s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000782s | 0.000826s | 0.000777s | byte equality observed |
| make_list.test | 10 | 0.000779s | 0.000843s | 0.000805s | byte equality observed |
| make_unfused.test | 10 | 0.000784s | 0.000827s | 0.000793s | byte equality observed |
| make_vector.test | 10 | 0.000785s | 0.000814s | 0.000822s | byte equality observed |
| map.test | 10 | 0.000816s | 0.000823s | 0.000831s | byte equality observed |
| map_comparison.test | 10 | 0.000796s | 0.000784s | 0.000775s | byte equality observed |
| map_construction.test | 10 | 0.000796s | 0.000783s | 0.000780s | byte equality observed |
| map_copy.test | 10 | 0.000796s | 0.000772s | 0.000808s | byte equality observed |
| map_misc.test | 10 | 0.000805s | 0.000795s | 0.000826s | byte equality observed |
| map_move.test | 10 | 0.000809s | 0.000835s | 0.000815s | byte equality observed |
| map_mutate.test | 10 | 0.000802s | 0.000802s | 0.000822s | byte equality observed |
| map_tie.test | 10 | 0.000820s | 0.000806s | 0.000834s | byte equality observed |
| move.test | 10 | 0.000795s | 0.000796s | 0.000802s | byte equality observed |
| nil.test | 10 | 0.000783s | 0.000774s | 0.000798s | byte equality observed |
| none.test | 10 | 0.000812s | 0.000779s | 0.000810s | byte equality observed |
| nview.test | 10 | 0.000818s | 0.000775s | 0.000780s | byte equality observed |
| pop_back.test | 10 | 0.000826s | 0.000822s | 0.000818s | byte equality observed |
| pop_front.test | 10 | 0.000837s | 0.000817s | 0.000797s | byte equality observed |
| push_back.test | 10 | 0.000826s | 0.000822s | 0.000813s | byte equality observed |
| push_front.test | 10 | 0.000828s | 0.000829s | 0.000778s | byte equality observed |
| quick.test | 10 | 0.000364s | 0.000755s | 0.000774s | byte equality observed |
| ref_vector.test | 10 | 0.000804s | 0.000810s | 0.000812s | byte equality observed |
| remove.test | 10 | 0.000847s | 0.000798s | 0.000806s | byte equality observed |
| remove_if.test | 10 | 0.000829s | 0.000816s | 0.000812s | byte equality observed |
| repetitive_view.test | 10 | 0.000811s | 0.000773s | 0.000791s | byte equality observed |
| replace.test | 10 | 0.000815s | 0.000803s | 0.000794s | byte equality observed |
| replace_if.test | 10 | 0.000835s | 0.000816s | 0.000807s | byte equality observed |
| reverse.test | 10 | 0.000803s | 0.000812s | 0.000806s | byte equality observed |
| reverse_fold.test | 10 | 0.000819s | 0.000781s | 0.000807s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000799s | 0.000792s | 0.000857s | byte equality observed |
| reverse_view.test | 10 | 0.000811s | 0.000789s | 0.000806s | byte equality observed |
| segmented_find.test | 10 | 0.000809s | 0.000785s | 0.000806s | byte equality observed |
| segmented_find_if.test | 10 | 0.000804s | 0.000800s | 0.000764s | byte equality observed |
| segmented_fold.test | 10 | 0.000837s | 0.000823s | 0.000787s | byte equality observed |
| segmented_for_each.test | 10 | 0.000851s | 0.000868s | 0.000832s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000829s | 0.000856s | 0.000833s | byte equality observed |
| set.test | 10 | 0.000849s | 0.000777s | 0.000805s | byte equality observed |
| single_view.test | 10 | 0.000817s | 0.000810s | 0.000798s | byte equality observed |
| std_array.test | 10 | 0.000812s | 0.000806s | 0.000796s | byte equality observed |
| std_pair.test | 10 | 0.000802s | 0.000810s | 0.000792s | byte equality observed |
| std_tuple.test | 10 | 0.000804s | 0.000783s | 0.000777s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000785s | 0.000770s | 0.000804s | byte equality observed |
| swap.test | 10 | 0.000798s | 0.000786s | 0.000795s | byte equality observed |
| transform.test | 10 | 0.000808s | 0.000828s | 0.000808s | byte equality observed |
| transform_view.test | 10 | 0.000825s | 0.000775s | 0.000828s | byte equality observed |
| tuple_comparison.test | 10 | 0.000782s | 0.000763s | 0.000812s | byte equality observed |
| tuple_construction.test | 10 | 0.000787s | 0.000782s | 0.000828s | byte equality observed |
| tuple_conversion.test | 10 | 0.000808s | 0.000756s | 0.000797s | byte equality observed |
| tuple_copy.test | 10 | 0.000813s | 0.000780s | 0.000807s | byte equality observed |
| tuple_element.test | 10 | 0.000762s | 0.000810s | 0.000768s | byte equality observed |
| tuple_hash.test | 10 | 0.000786s | 0.000798s | 0.000783s | byte equality observed |
| tuple_make.test | 10 | 0.000828s | 0.000785s | 0.000786s | byte equality observed |
| tuple_misc.test | 10 | 0.000805s | 0.000785s | 0.000792s | byte equality observed |
| tuple_mutate.test | 10 | 0.000807s | 0.000776s | 0.000816s | byte equality observed |
| tuple_nest.test | 10 | 0.000822s | 0.000779s | 0.000812s | byte equality observed |
| tuple_tie.test | 10 | 0.000810s | 0.000782s | 0.000782s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000826s | 0.000784s | 0.000795s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000807s | 0.000779s | 0.000772s | byte equality observed |
| unfused.test | 10 | 0.000808s | 0.000804s | 0.000788s | byte equality observed |
| unfused_typed.test | 10 | 0.000790s | 0.000799s | 0.000788s | byte equality observed |
| vector_comparison.test | 10 | 0.000786s | 0.000804s | 0.000772s | byte equality observed |
| vector_construction.test | 10 | 0.000796s | 0.000785s | 0.000810s | byte equality observed |
| vector_conversion.test | 10 | 0.000791s | 0.000805s | 0.000813s | byte equality observed |
| vector_copy.test | 10 | 0.000805s | 0.000791s | 0.000809s | byte equality observed |
| vector_hash.test | 10 | 0.000813s | 0.000813s | 0.000793s | byte equality observed |
| vector_iterator.test | 10 | 0.000805s | 0.000790s | 0.000806s | byte equality observed |
| vector_make.test | 10 | 0.000781s | 0.000804s | 0.000773s | byte equality observed |
| vector_misc.test | 10 | 0.000831s | 0.000787s | 0.000795s | byte equality observed |
| vector_move.test | 10 | 0.000822s | 0.000801s | 0.000776s | byte equality observed |
| vector_mutate.test | 10 | 0.000815s | 0.000770s | 0.000786s | byte equality observed |
| vector_n.test | 10 | 0.000795s | 0.000792s | 0.000814s | byte equality observed |
| vector_nest.test | 10 | 0.000818s | 0.000780s | 0.000826s | byte equality observed |
| vector_tie.test | 10 | 0.000819s | 0.000784s | 0.000804s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000809s | 0.000795s | 0.000795s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000799s | 0.000810s | 0.000781s | byte equality observed |
| vector_value_at.test | 10 | 0.000805s | 0.000810s | 0.000789s | byte equality observed |
| zip.test | 10 | 0.000805s | 0.000791s | 0.000812s | byte equality observed |
| zip2.test | 10 | 0.000793s | 0.000801s | 0.000794s | byte equality observed |
| zip_ignore.test | 10 | 0.000810s | 0.000770s | 0.000816s | byte equality observed |
| zip_view.test | 10 | 0.000805s | 0.000822s | 0.000809s | byte equality observed |
| zip_view2.test | 10 | 0.000798s | 0.000819s | 0.000818s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000787s | 0.000808s | 0.000770s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
