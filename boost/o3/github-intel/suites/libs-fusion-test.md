# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.278140 | 0.624727 | 0.797038 | 0.001128 | 0.001019 | 0.001125 |
| any.test | RUN | 0.269915 | 0.590407 | 0.762677 | 0.001257 | 0.001265 | 0.001230 |
| clear.test | RUN | 0.197655 | 0.563635 | 0.620977 | 0.001116 | 0.001239 | 0.001168 |
| copy.test | RUN | 0.168863 | 0.419462 | 0.503059 | 0.001197 | 0.001310 | 0.001250 |
| count.test | RUN | 0.189261 | 0.459092 | 0.575161 | 0.001204 | 0.001314 | 0.001328 |
| count_if.test | RUN | 0.174362 | 0.423405 | 0.525495 | 0.001107 | 0.001372 | 0.001186 |
| erase.test | RUN | 0.262161 | 0.764145 | 0.858030 | 0.001198 | 0.001254 | 0.000960 |
| erase_key.test | RUN | 0.249607 | 0.749245 | 0.820310 | 0.001220 | 0.001341 | 0.001161 |
| filter.test | RUN | 0.221165 | 0.631235 | 0.722342 | 0.001197 | 0.001441 | 0.001205 |
| filter_if.test | RUN | 0.251692 | 0.740688 | 0.858860 | 0.001198 | 0.001174 | 0.001312 |
| find.test | RUN | 0.216297 | 0.517582 | 0.645187 | 0.001173 | 0.001263 | 0.001218 |
| find_if.test | RUN | 0.203758 | 0.463247 | 0.593014 | 0.001178 | 0.000958 | 0.001261 |
| fold.test | RUN | 0.224370 | 0.577864 | 0.726598 | 0.001342 | 0.001309 | 0.001250 |
| for_each.test | RUN | 0.197693 | 0.531134 | 0.639331 | 0.001412 | 0.001333 | 0.001236 |
| insert.test | RUN | 0.298128 | 0.947882 | 1.038121 | 0.001244 | 0.001290 | 0.001221 |
| insert_range.test | RUN | 0.291598 | 0.934034 | 1.031456 | 0.001184 | 0.001303 | 0.001198 |
| iter_fold.test | RUN | 0.333372 | 0.880005 | 1.203174 | 0.001273 | 0.001395 | 0.001160 |
| move.test | RUN | 0.173263 | 0.420498 | 0.518911 | 0.001230 | 0.001280 | 0.001053 |
| none.test | RUN | 0.270283 | 0.606444 | 0.790772 | 0.001127 | 0.001311 | 0.001128 |
| pop_back.test | RUN | 0.277645 | 0.807524 | 0.907015 | 0.001212 | 0.001302 | 0.001163 |
| pop_front.test | RUN | 0.230272 | 0.673814 | 0.743441 | 0.001203 | 0.001345 | 0.001160 |
| push_back.test | RUN | 0.287317 | 0.954603 | 1.003690 | 0.001227 | 0.001277 | 0.001260 |
| push_front.test | RUN | 0.255861 | 0.782595 | 0.863390 | 0.001231 | 0.001190 | 0.001228 |
| remove.test | RUN | 0.286709 | 0.883476 | 1.015743 | 0.001182 | 0.001256 | 0.001227 |
| remove_if.test | RUN | 0.245944 | 0.735296 | 0.875170 | 0.001256 | 0.001260 | 0.001196 |
| replace.test | RUN | 0.242028 | 0.714183 | 0.804335 | 0.001332 | 0.001389 | 0.001242 |
| replace_if.test | RUN | 0.236696 | 0.718582 | 0.788679 | 0.001362 | 0.001370 | 0.001201 |
| reverse_fold.test | RUN | 0.368133 | 0.993298 | 1.359985 | 0.001350 | 0.001251 | 0.001285 |
| reverse_iter_fold.test | RUN | 0.378099 | 1.026127 | 1.428032 | 0.001345 | 0.001224 | 0.000985 |
| reverse.test | RUN | 0.239965 | 0.755167 | 0.813871 | 0.001356 | 0.001325 | 0.001073 |
| segmented_for_each.test | RUN | 0.399253 | 1.404498 | 1.662169 | 0.001414 | 0.001238 | 0.001298 |
| segmented_find.test | RUN | 0.249707 | 0.742408 | 0.935285 | 0.000885 | 0.001338 | 0.001060 |
| segmented_find_if.test | RUN | 0.258442 | 0.747748 | 0.915366 | 0.001288 | 0.000882 | 0.001120 |
| segmented_fold.test | RUN | 0.318652 | 0.980831 | 1.159464 | 0.001340 | 0.001293 | 0.001213 |
| transform.test | RUN | 0.252454 | 0.790964 | 0.862414 | 0.001197 | 0.001328 | 0.001304 |
| join.test | RUN | 0.186778 | 0.474441 | 0.590390 | 0.001319 | 0.001312 | 0.001301 |
| zip.test | RUN | 0.314326 | 0.901531 | 1.126443 | 0.001235 | 0.001358 | 0.001331 |
| zip2.test | RUN | 0.318386 | 0.847566 | 1.084571 | 0.001359 | 0.001163 | 0.001208 |
| zip_ignore.test | RUN | 0.230258 | 0.599100 | 0.721424 | 0.001284 | 0.001382 | 0.001139 |
| flatten.test | RUN | 0.219810 | 0.653521 | 0.734692 | 0.001115 | 0.001284 | 0.001140 |
| ticket-5490.test | COMPILE | 0.119036 | 0.283739 | 0.333090 | — | — | — |
| as_deque.test | RUN | 0.227267 | 0.616813 | 0.779965 | 0.001369 | 0.001181 | 0.001284 |
| as_list.test | RUN | 0.257489 | 0.774796 | 0.862118 | 0.001370 | 0.001264 | 0.001276 |
| as_map.test | RUN | 0.255836 | 0.756138 | 0.859760 | 0.001190 | 0.001240 | 0.001173 |
| as_map_assoc.test | RUN | 0.245448 | 0.700884 | 0.822446 | 0.001118 | 0.001259 | 0.001306 |
| as_set.test | RUN | 0.286069 | 0.884134 | 1.013842 | 0.001103 | 0.001276 | 0.001065 |
| as_vector.test | RUN | 0.257443 | 0.780155 | 0.896214 | 0.001106 | 0.001303 | 0.001147 |
| boost_tuple.test | RUN | 0.261607 | 0.780975 | 0.889142 | 0.001123 | 0.001340 | 0.001218 |
| boost_tuple_iterator.test | RUN | 0.174427 | 0.448552 | 0.538504 | 0.001145 | 0.001243 | 0.001044 |
| cons.test | RUN | 0.327779 | 0.872505 | 1.030464 | 0.001151 | 0.001231 | 0.001195 |
| convert_boost_tuple.test | RUN | 0.205814 | 0.668248 | 0.688853 | 0.001440 | 0.001295 | 0.001364 |
| convert_deque.test | RUN | 0.204231 | 0.664132 | 0.686452 | 0.001175 | 0.001271 | 0.001176 |
| convert_list.test | RUN | 0.206762 | 0.685655 | 0.676855 | 0.001018 | 0.001148 | 0.001200 |
| convert_std_pair.test | RUN | 0.215224 | 0.679796 | 0.696346 | 0.001242 | 0.001304 | 0.001106 |
| convert_std_tuple.test | RUN | 0.202783 | 0.667133 | 0.669504 | 0.001218 | 0.001356 | 0.001130 |
| convert_vector.test | RUN | 0.203752 | 0.667441 | 0.681360 | 0.001079 | 0.001304 | 0.001140 |
| filter_view.test | RUN | 0.244376 | 0.699729 | 0.813955 | 0.001080 | 0.001340 | 0.001132 |
| hash.test | RUN | 0.245155 | 0.634246 | 0.756231 | 0.001166 | 0.001416 | 0.001170 |
| io.test | RUN | 0.274948 | 0.905133 | 0.945875 | 0.001287 | 0.001526 | 0.001371 |
| iterator_range.test | RUN | 0.232796 | 0.676080 | 0.760989 | 0.001169 | 0.001272 | 0.001211 |
| joint_view.test | RUN | 0.316225 | 1.111940 | 1.181576 | 0.001422 | 0.001380 | 0.001325 |
| list_comparison.test | RUN | 0.182388 | 0.462929 | 0.557573 | 0.001197 | 0.001185 | 0.000894 |
| list_construction.test | RUN | 0.175826 | 0.450051 | 0.538778 | 0.001211 | 0.001246 | 0.001141 |
| list_copy.test | RUN | 0.267449 | 0.821052 | 0.958813 | 0.001102 | 0.001217 | 0.001183 |
| list_iterator.test | RUN | 0.172170 | 0.455087 | 0.532287 | 0.001087 | 0.001121 | 0.001149 |
| list_hash.test | RUN | 0.238287 | 0.914385 | 0.762719 | 0.001254 | 0.001166 | 0.001180 |
| list_make.test | RUN | 0.185966 | 0.497883 | 0.585680 | 0.001357 | 0.001241 | 0.001336 |
| list_misc.test | RUN | 0.232316 | 0.586035 | 0.710412 | 0.001201 | 0.001261 | 0.001205 |
| list_mutate.test | RUN | 0.160593 | 0.389616 | 0.487802 | 0.001174 | 0.001266 | 0.001283 |
| list_nest.test | RUN | 0.326185 | 1.156676 | 1.329068 | 0.001144 | 0.001272 | 0.001155 |
| list_tie.test | RUN | 0.176089 | 0.440758 | 0.539495 | 0.001308 | 0.001347 | 0.001121 |
| list_value_at.test | RUN | 0.169365 | 0.422896 | 0.496402 | 0.001225 | 0.001245 | 0.001258 |
| deque_comparison.test | RUN | 0.175745 | 0.474950 | 0.542377 | 0.001042 | 0.001461 | 0.001276 |
| deque_construction.test | RUN | 0.179090 | 0.449944 | 0.584129 | 0.001298 | 0.001395 | 0.001120 |
| deque_copy.test | RUN | 0.252933 | 0.772933 | 0.873433 | 0.001272 | 0.001249 | 0.001156 |
| deque_iterator.test | RUN | 0.177283 | 0.476272 | 0.523467 | 0.001231 | 0.001239 | 0.001118 |
| deque_hash.test | RUN | 0.242115 | 0.897932 | 0.778787 | 0.001063 | 0.001351 | 0.001093 |
| deque_is_constructible.test | COMPILE | 0.092180 | 0.206554 | 0.244155 | — | — | — |
| deque_make.test | RUN | 0.176857 | 0.484526 | 0.563888 | 0.001390 | 0.001422 | 0.001113 |
| deque_misc.test | RUN | 0.236318 | 0.584525 | 0.702342 | 0.001212 | 0.001150 | 0.001116 |
| deque_move.test | RUN | 0.184335 | 0.492984 | 0.542485 | 0.001199 | 0.001261 | 0.001151 |
| deque_mutate.test | RUN | 0.163597 | 0.394182 | 0.479490 | 0.001342 | 0.001396 | 0.001106 |
| deque_nest.test | RUN | 0.485543 | 1.857526 | 2.095982 | 0.001237 | 0.001218 | 0.001142 |
| deque_tie.test | RUN | 0.170279 | 0.435490 | 0.512681 | 0.001256 | 0.001206 | 0.001208 |
| deque_value_at.test | RUN | 0.167846 | 0.407549 | 0.484614 | 0.001049 | 0.001240 | 0.001108 |
| front_extended_deque.test | RUN | 0.246835 | 0.603764 | 0.730312 | 0.001258 | 0.001319 | 0.001222 |
| back_extended_deque.test | RUN | 0.239471 | 0.617486 | 0.764771 | 0.001143 | 0.001244 | 0.001281 |
| make_list.test | RUN | 0.189803 | 0.500168 | 0.579382 | 0.001148 | 0.001215 | 0.001145 |
| make_vector.test | RUN | 0.191837 | 0.481548 | 0.563533 | 0.001153 | 0.001416 | 0.001103 |
| map.test | RUN | 0.264998 | 0.760931 | 0.827582 | 0.001361 | 0.001216 | 0.001191 |
| map_comparison.test | RUN | 0.182119 | 0.484276 | 0.561799 | 0.001317 | 0.001184 | 0.001221 |
| map_construction.test | RUN | 0.180123 | 0.471550 | 0.552068 | 0.001113 | 0.001206 | 0.001105 |
| map_copy.test | RUN | 0.212970 | 0.581218 | 0.684587 | 0.001203 | 0.001381 | 0.001116 |
| map_misc.test | RUN | 0.234472 | 0.603295 | 0.695594 | 0.001121 | 0.001239 | 0.001057 |
| map_move.test | RUN | 0.183963 | 0.496560 | 0.565790 | 0.001258 | 0.001237 | 0.001188 |
| map_mutate.test | RUN | 0.163465 | 0.410322 | 0.481483 | 0.001083 | 0.001237 | 0.001180 |
| map_tie.test | RUN | 0.169203 | 0.395882 | 0.492933 | 0.001151 | 0.001377 | 0.001154 |
| nil.test | RUN | 0.113364 | 0.286120 | 0.330787 | 0.001222 | 0.001366 | 0.001240 |
| nview.test | RUN | 0.230591 | 0.595243 | 0.711577 | 0.001156 | 0.001288 | 0.001364 |
| reverse_view.test | RUN | 0.307393 | 0.976662 | 1.048407 | 0.001370 | 0.001129 | 0.001212 |
| segmented_iterator_range.test | RUN | 0.349688 | 1.148636 | 1.305084 | 0.001275 | 0.001290 | 0.001086 |
| set.test | RUN | 0.223119 | 0.662174 | 0.737299 | 0.001234 | 0.001365 | 0.001462 |
| single_view.test | RUN | 0.211055 | 0.596746 | 0.669786 | 0.001256 | 0.001361 | 0.001189 |
| std_pair.test | RUN | 0.264533 | 0.782982 | 0.867882 | 0.001184 | 0.001230 | 0.001164 |
| boost_array.test | RUN | 0.218262 | 0.537295 | 0.638736 | 0.001514 | 0.001272 | 0.001226 |
| array.test | RUN | 0.212130 | 0.526174 | 0.620895 | 0.001233 | 0.001348 | 0.001042 |
| std_array.test | RUN | 0.211610 | 0.526719 | 0.636391 | 0.001327 | 0.001264 | 0.001160 |
| tuple_comparison.test | RUN | 0.196852 | 0.497300 | 0.589332 | 0.001153 | 0.001366 | 0.001346 |
| tuple_construction.test | RUN | 0.193167 | 0.501502 | 0.602052 | 0.001325 | 0.001311 | 0.001139 |
| tuple_conversion.test | RUN | 0.411622 | 1.559690 | 1.960273 | 0.001291 | 0.001107 | 0.001362 |
| tuple_copy.test | RUN | 0.277895 | 0.903517 | 1.035743 | 0.001375 | 0.001296 | 0.001090 |
| tuple_element.test | RUN | 0.181331 | 0.433210 | 0.531036 | 0.001140 | 0.001349 | 0.001241 |
| tuple_make.test | RUN | 0.201208 | 0.508725 | 0.585503 | 0.001122 | 0.001382 | 0.001098 |
| tuple_misc.test | RUN | 0.249144 | 0.627444 | 0.796654 | 0.001150 | 0.001321 | 0.001180 |
| tuple_mutate.test | RUN | 0.176428 | 0.422912 | 0.511336 | 0.001327 | 0.001267 | 0.001276 |
| tuple_nest.test | RUN | 0.684364 | 3.239264 | 3.684273 | 0.001260 | 0.001348 | 0.001305 |
| tuple_hash.test | RUN | 0.253169 | 0.926678 | 0.801194 | 0.001178 | 0.001425 | 0.001126 |
| tuple_tie.test | RUN | 0.188148 | 0.461745 | 0.555147 | 0.001291 | 0.001265 | 0.001002 |
| tuple_traits__maybe_variadic.test | RUN | 0.197876 | 0.577466 | 0.593736 | 0.001131 | 0.001370 | 0.001283 |
| tuple_traits__no_variadic.test | RUN | 0.215552 | 0.585182 | 0.642331 | 0.001329 | 0.001228 | 0.001373 |
| transform_view.test | RUN | 0.311583 | 0.963248 | 1.071952 | 0.001398 | 0.001408 | 0.001179 |
| identity_view.test | RUN | 0.289991 | 0.890748 | 0.995813 | 0.001064 | 0.001198 | 0.001205 |
| vector_comparison.test | RUN | 0.182843 | 0.487281 | 0.562126 | 0.001159 | 0.001206 | 0.001206 |
| vector_construction.test | RUN | 0.179801 | 0.442904 | 0.598882 | 0.001088 | 0.001384 | 0.001303 |
| vector_conversion.test | RUN | 0.496325 | 2.090710 | 2.492138 | 0.001340 | 0.001252 | 0.001148 |
| vector_copy.test | RUN | 0.277603 | 0.884689 | 1.011839 | 0.001186 | 0.001358 | 0.001258 |
| vector_iterator.test | RUN | 0.175417 | 0.472568 | 0.518452 | 0.001344 | 0.001297 | 0.001200 |
| vector_make.test | RUN | 0.189837 | 0.493670 | 0.559224 | 0.001342 | 0.001309 | 0.001397 |
| vector_misc.test | RUN | 0.244236 | 0.600128 | 0.733389 | 0.001224 | 0.001184 | 0.001180 |
| vector_move.test | RUN | 0.187778 | 0.495422 | 0.545438 | 0.001336 | 0.001227 | 0.001223 |
| vector_mutate.test | RUN | 0.164708 | 0.406840 | 0.459429 | 0.001019 | 0.001131 | 0.001231 |
| vector_n.test | RUN | 0.204981 | 0.514923 | 0.641653 | 0.001384 | 0.001324 | 0.001310 |
| vector_nest.test | RUN | 0.724907 | 3.409736 | 3.697790 | 0.001227 | 0.001450 | 0.001191 |
| vector_hash.test | RUN | 0.240416 | 0.900074 | 0.738142 | 0.001306 | 0.001426 | 0.001198 |
| vector_tie.test | RUN | 0.172231 | 0.438467 | 0.522759 | 0.001270 | 0.001156 | 0.001140 |
| vector_traits__maybe_variadic.test | RUN | 0.187047 | 0.537788 | 0.555460 | 0.001281 | 0.001397 | 0.001301 |
| vector_traits__no_variadic.test | RUN | 0.196663 | 0.542352 | 0.575178 | 0.001156 | 0.001270 | 0.001176 |
| vector_value_at.test | RUN | 0.168373 | 0.394191 | 0.489809 | 0.001056 | 0.001405 | 0.001159 |
| zip_view.test | RUN | 0.337838 | 0.999555 | 1.299448 | 0.001533 | 0.001198 | 0.001170 |
| zip_view2.test | RUN | 0.273587 | 0.780719 | 0.953855 | 0.001193 | 0.001137 | 0.001198 |
| zip_view_ignore.test | RUN | 0.260075 | 0.714071 | 0.849376 | 0.001200 | 0.001425 | 0.001111 |
| repetitive_view.test | RUN | 0.433786 | 1.327505 | 1.647137 | 0.001404 | 0.001365 | 0.001085 |
| deduce_sequence.test | RUN | 0.219904 | 0.554012 | 0.645747 | 0.001488 | 0.001562 | 0.001247 |
| adapt_adt_named.test | RUN | 0.256054 | 0.787204 | 0.878480 | 0.001296 | 0.001335 | 0.001249 |
| adapt_adt_named_empty.test | RUN | 0.224012 | 0.639026 | 0.704724 | 0.001199 | 0.001312 | 0.001265 |
| adapt_adt.test | RUN | 0.297504 | 1.040808 | 1.005292 | 0.001362 | 0.001432 | 0.001259 |
| adapt_adt_empty.test | RUN | 0.219602 | 0.636312 | 0.690073 | 0.001228 | 0.001374 | 0.001178 |
| adapt_assoc_adt_named.test | RUN | 0.288918 | 0.811805 | 0.908303 | 0.001177 | 0.001272 | 0.001166 |
| adapt_assoc_adt_named_empty.test | RUN | 0.224457 | 0.631588 | 0.694193 | 0.001132 | 0.001499 | 0.001356 |
| adapt_assoc_adt.test | RUN | 0.290778 | 0.846137 | 0.947999 | 0.001186 | 0.001116 | 0.001153 |
| adapt_assoc_adt_empty.test | RUN | 0.222696 | 0.628658 | 0.683968 | 0.001251 | 0.001498 | 0.001119 |
| adapt_assoc_struct_named.test | RUN | 0.275239 | 0.801859 | 0.884210 | 0.001149 | 0.001268 | 0.001007 |
| adapt_assoc_struct_named_empty.test | RUN | 0.219133 | 0.632448 | 0.680736 | 0.001202 | 0.001149 | 0.001136 |
| adapt_assoc_struct.test | RUN | 0.253939 | 0.754908 | 0.849118 | 0.001281 | 0.001327 | 0.001200 |
| adapt_assoc_struct_empty.test | RUN | 0.216531 | 0.627343 | 0.691506 | 0.001293 | 0.001567 | 0.001272 |
| adapt_assoc_tpl_adt.test | RUN | 0.305875 | 0.876487 | 0.979371 | 0.001294 | 0.001450 | 0.001160 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.223877 | 0.634021 | 0.703212 | 0.001312 | 0.001375 | 0.001270 |
| adapt_assoc_tpl_struct.test | RUN | 0.247611 | 0.742967 | 0.809444 | 0.001334 | 0.001269 | 0.001126 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.221315 | 0.634040 | 0.693694 | 0.001174 | 0.001486 | 0.001120 |
| adapt_struct_named.test | RUN | 0.248993 | 0.769756 | 0.825537 | 0.001282 | 0.001248 | 0.001185 |
| adapt_struct_named_empty.test | RUN | 0.227357 | 0.629961 | 0.687739 | 0.001155 | 0.001348 | 0.001256 |
| adapt_struct.test | RUN | 0.282811 | 0.872839 | 0.941411 | 0.001377 | 0.001296 | 0.001105 |
| adapt_struct_empty.test | RUN | 0.222211 | 0.630370 | 0.704338 | 0.001326 | 0.001368 | 0.001225 |
| adapt_tpl_adt.test | RUN | 0.291118 | 1.004475 | 0.971664 | 0.001171 | 0.001336 | 0.001140 |
| adapt_tpl_adt_empty.test | RUN | 0.223822 | 0.636039 | 0.699870 | 0.001306 | 0.001457 | 0.001146 |
| adapt_tpl_struct.test | RUN | 0.235179 | 0.701459 | 0.758555 | 0.001235 | 0.001139 | 0.001166 |
| adapt_tpl_struct_empty.test | RUN | 0.220528 | 0.641011 | 0.714241 | 0.001168 | 0.001345 | 0.001146 |
| adt_attribute_proxy.test | RUN | 0.245180 | 0.605585 | 0.730363 | 0.001119 | 0.001412 | 0.001146 |
| define_struct.test | RUN | 0.294434 | 0.864087 | 0.956800 | 0.001095 | 0.001282 | 0.001216 |
| define_struct_empty.test | RUN | 0.259190 | 0.709175 | 0.797939 | 0.001215 | 0.001274 | 0.001082 |
| define_struct_move.test | RUN | 0.166274 | 0.399939 | 0.469591 | 0.001160 | 0.001598 | 0.001086 |
| define_struct_inline.test | RUN | 0.318838 | 1.021031 | 1.100777 | 0.001274 | 0.001503 | 0.001200 |
| define_struct_inline_empty.test | RUN | 0.266627 | 0.699184 | 0.786819 | 0.001345 | 0.001219 | 0.001114 |
| define_struct_inline_move.test | RUN | 0.174972 | 0.397290 | 0.478987 | 0.001189 | 0.000930 | 0.001092 |
| define_assoc_struct.test | RUN | 0.291614 | 0.819054 | 0.943020 | 0.001384 | 0.001410 | 0.001320 |
| define_assoc_struct_empty.test | RUN | 0.258804 | 0.706015 | 0.799731 | 0.001343 | 0.001256 | 0.001121 |
| define_assoc_struct_move.test | RUN | 0.167978 | 0.391586 | 0.471639 | 0.001183 | 0.001308 | 0.001247 |
| define_tpl_struct.test | RUN | 0.296163 | 0.837798 | 0.930063 | 0.001219 | 0.001286 | 0.001098 |
| define_tpl_struct_empty.test | RUN | 0.264291 | 0.704298 | 0.796882 | 0.001121 | 0.001348 | 0.001059 |
| define_tpl_struct_move.test | RUN | 0.170305 | 0.403856 | 0.472957 | 0.001292 | 0.001270 | 0.001041 |
| define_tpl_struct_inline.test | RUN | 0.312340 | 0.960893 | 1.014807 | 0.001368 | 0.001330 | 0.001167 |
| define_tpl_struct_inline_empty.test | RUN | 0.264971 | 0.708372 | 0.810562 | 0.001329 | 0.001383 | 0.001329 |
| define_tpl_struct_inline_move.test | RUN | 0.171172 | 0.399146 | 0.483778 | 0.001204 | 0.001358 | 0.001279 |
| define_assoc_tpl_struct.test | RUN | 0.299533 | 0.837459 | 0.938063 | 0.001198 | 0.001372 | 0.001095 |
| define_assoc_tpl_struct_empty.test | RUN | 0.265538 | 0.707603 | 0.814666 | 0.001434 | 0.001289 | 0.001123 |
| define_assoc_tpl_struct_move.test | RUN | 0.172846 | 0.401915 | 0.472788 | 0.001246 | 0.001402 | 0.001106 |
| std_tuple.test | RUN | 0.176955 | 0.447086 | 0.525604 | 0.001158 | 0.001343 | 0.001187 |
| std_tuple_iterator.test | RUN | 0.178613 | 0.469594 | 0.525983 | 0.001239 | 0.001324 | 0.001057 |
| ref_vector.test | RUN | 0.197303 | 0.474552 | 0.564483 | 0.001525 | 0.001324 | 0.001192 |
| flatten_view.test | RUN | 0.208953 | 0.596262 | 0.674994 | 0.001249 | 0.001480 | 0.001195 |
| github-159.test | COMPILE | 0.097066 | 0.217103 | 0.247734 | — | — | — |
| github-176.test | RUN | 0.197034 | 0.535558 | 0.566954 | 0.001141 | 0.001291 | 0.001093 |
| size.test | COMPILE | 0.167626 | 0.366651 | 0.452335 | — | — | — |
| fused.test | RUN | 0.229952 | 0.553448 | 0.664430 | 0.001061 | 0.001342 | 0.001211 |
| fused_function_object.test | RUN | 0.175106 | 0.418671 | 0.504576 | 0.001062 | 0.001363 | 0.001091 |
| fused_procedure.test | RUN | 0.222515 | 0.536149 | 0.628947 | 0.001350 | 0.001296 | 0.001095 |
| unfused.test | RUN | 0.181257 | 0.433654 | 0.519812 | 0.001120 | 0.001486 | 0.001039 |
| unfused_typed.test | RUN | 0.181471 | 0.473567 | 0.535081 | 0.001334 | 0.001377 | 0.001187 |
| make_fused.test | RUN | 0.230184 | 0.556109 | 0.661270 | 0.001180 | 0.001207 | 0.001090 |
| make_fused_function_object.test | RUN | 0.170427 | 0.429329 | 0.509662 | 0.001126 | 0.001138 | 0.001120 |
| make_fused_procedure.test | RUN | 0.230480 | 0.525807 | 0.632616 | 0.001266 | 0.001371 | 0.001112 |
| make_unfused.test | RUN | 0.175604 | 0.434706 | 0.515518 | 0.001227 | 0.001270 | 0.001200 |
| invoke.test | RUN | 0.453127 | 1.571629 | 1.779777 | 0.001134 | 0.001194 | 0.001058 |
| invoke_function_object.test | RUN | 0.217351 | 0.555149 | 0.657387 | 0.001256 | 0.001423 | 0.001117 |
| invoke_procedure.test | RUN | 0.359211 | 1.160363 | 1.314073 | 0.001247 | 0.001229 | 0.001213 |
| swap.test | RUN | 0.269699 | 0.706924 | 0.837952 | 0.001125 | 0.001290 | 0.001178 |
| is_sequence.test | COMPILE | 0.043829 | 0.099536 | 0.105252 | — | — | — |
| is_view.test | COMPILE | 0.044664 | 0.095672 | 0.105751 | — | — | — |
| pair_deque.test | COMPILE | 0.095705 | 0.226501 | 0.257992 | — | — | — |
| pair_list.test | COMPILE | 0.094088 | 0.219273 | 0.241984 | — | — | — |
| pair_map.test | COMPILE | 0.098914 | 0.226389 | 0.273375 | — | — | — |
| pair_set.test | COMPILE | 0.100432 | 0.229117 | 0.259353 | — | — | — |
| pair_vector.test | COMPILE | 0.098332 | 0.222288 | 0.248467 | — | — | — |
| pair_nest.test | COMPILE | 0.038203 | 0.090816 | 0.097696 | — | — | — |
| index_sequence.test | COMPILE | 0.033619 | 0.062599 | 0.071106 | — | — | — |
| and.test | COMPILE | 0.024761 | 0.046769 | 0.050709 | — | — | — |
| tag_of.test | COMPILE | 0.044735 | 0.095721 | 0.098371 | — | — | — |
| unused.test | COMPILE | 0.023135 | 0.060649 | 0.058439 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.043437 | 0.079811 | 0.091670 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.030665 | 0.088654 | 0.074917 | — | — | — |
| quick.test | RUN | 0.128330 | 0.316741 | 0.326964 | 0.000394 | 0.000959 | 0.000829 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 1.002×, 0.992× | 0.999× |
| clang | 1.001× | 0.998×, 1.004× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000789s | 0.000794s | 0.000807s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000801s | 0.000800s | 0.000779s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000833s | 0.000780s | 0.000819s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000789s | 0.000810s | 0.000792s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000813s | 0.000788s | 0.000806s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000826s | 0.000777s | 0.000834s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000799s | 0.000803s | 0.000795s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000803s | 0.000771s | 0.000782s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000797s | 0.000781s | 0.000816s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000802s | 0.000832s | 0.000786s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000817s | 0.000796s | 0.000811s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000823s | 0.000794s | 0.000791s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000796s | 0.000825s | 0.000772s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000814s | 0.000790s | 0.000801s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000810s | 0.000806s | 0.000809s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000801s | 0.000811s | 0.000809s | byte equality observed |
| adapt_struct.test | 10 | 0.000801s | 0.000782s | 0.000810s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000803s | 0.000767s | 0.000796s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000837s | 0.000795s | 0.000791s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000828s | 0.000816s | 0.000800s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000819s | 0.000791s | 0.000783s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000809s | 0.000783s | 0.000788s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000815s | 0.000796s | 0.000813s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000797s | 0.000807s | 0.000822s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000781s | 0.000791s | 0.000791s | byte equality observed |
| all.test | 10 | 0.000777s | 0.000772s | 0.000799s | byte equality observed |
| any.test | 10 | 0.000791s | 0.000783s | 0.000771s | byte equality observed |
| array.test | 10 | 0.000813s | 0.000770s | 0.000762s | byte equality observed |
| as_deque.test | 10 | 0.000801s | 0.000768s | 0.000772s | byte equality observed |
| as_list.test | 10 | 0.000827s | 0.000797s | 0.000818s | byte equality observed |
| as_map.test | 10 | 0.000806s | 0.000831s | 0.000797s | byte equality observed |
| as_map_assoc.test | 10 | 0.000787s | 0.000827s | 0.000814s | byte equality observed |
| as_set.test | 10 | 0.000826s | 0.000811s | 0.000844s | byte equality observed |
| as_vector.test | 10 | 0.000814s | 0.000789s | 0.000830s | byte equality observed |
| back_extended_deque.test | 10 | 0.000792s | 0.000781s | 0.000759s | byte equality observed |
| boost_array.test | 10 | 0.000790s | 0.000756s | 0.000770s | byte equality observed |
| boost_tuple.test | 10 | 0.000800s | 0.000825s | 0.000765s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000794s | 0.000823s | 0.000792s | byte equality observed |
| clear.test | 10 | 0.000814s | 0.000803s | 0.000783s | byte equality observed |
| cons.test | 10 | 0.000823s | 0.000813s | 0.000815s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000840s | 0.000803s | 0.000821s | byte equality observed |
| convert_deque.test | 10 | 0.000782s | 0.000803s | 0.000803s | byte equality observed |
| convert_list.test | 10 | 0.000807s | 0.000801s | 0.000805s | byte equality observed |
| convert_std_pair.test | 10 | 0.000803s | 0.000772s | 0.000810s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000792s | 0.000785s | 0.000793s | byte equality observed |
| convert_vector.test | 10 | 0.000775s | 0.000789s | 0.000792s | byte equality observed |
| copy.test | 10 | 0.000772s | 0.000780s | 0.000762s | byte equality observed |
| count.test | 10 | 0.000774s | 0.000783s | 0.000788s | byte equality observed |
| count_if.test | 10 | 0.000778s | 0.000783s | 0.000792s | byte equality observed |
| deduce_sequence.test | 10 | 0.000782s | 0.000779s | 0.000797s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000782s | 0.000803s | 0.000775s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000795s | 0.000816s | 0.000817s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000782s | 0.000801s | 0.000803s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000810s | 0.000815s | 0.000812s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000817s | 0.000825s | 0.000785s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000803s | 0.000750s | 0.000798s | byte equality observed |
| define_struct.test | 10 | 0.000786s | 0.000782s | 0.000785s | byte equality observed |
| define_struct_empty.test | 10 | 0.000788s | 0.000790s | 0.000801s | byte equality observed |
| define_struct_inline.test | 10 | 0.000821s | 0.000797s | 0.000793s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000799s | 0.000769s | 0.000811s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000780s | 0.000810s | 0.000773s | byte equality observed |
| define_struct_move.test | 10 | 0.000785s | 0.000803s | 0.000784s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000801s | 0.000813s | 0.000774s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000779s | 0.000813s | 0.000793s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000815s | 0.000788s | 0.000808s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000809s | 0.000830s | 0.000815s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000794s | 0.000782s | 0.000780s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000776s | 0.000775s | 0.000794s | byte equality observed |
| deque_comparison.test | 10 | 0.000796s | 0.000763s | 0.000798s | byte equality observed |
| deque_construction.test | 10 | 0.000807s | 0.000779s | 0.000776s | byte equality observed |
| deque_copy.test | 10 | 0.000803s | 0.000811s | 0.000786s | byte equality observed |
| deque_hash.test | 10 | 0.000805s | 0.000820s | 0.000804s | byte equality observed |
| deque_iterator.test | 10 | 0.000811s | 0.000791s | 0.000779s | byte equality observed |
| deque_make.test | 10 | 0.000822s | 0.000842s | 0.000791s | byte equality observed |
| deque_misc.test | 10 | 0.000822s | 0.000788s | 0.000821s | byte equality observed |
| deque_move.test | 10 | 0.000808s | 0.000799s | 0.000809s | byte equality observed |
| deque_mutate.test | 10 | 0.000793s | 0.000769s | 0.000770s | byte equality observed |
| deque_nest.test | 10 | 0.000788s | 0.000793s | 0.000785s | byte equality observed |
| deque_tie.test | 10 | 0.000757s | 0.000765s | 0.000808s | byte equality observed |
| deque_value_at.test | 10 | 0.000773s | 0.000774s | 0.000833s | byte equality observed |
| erase.test | 10 | 0.000789s | 0.000804s | 0.000817s | byte equality observed |
| erase_key.test | 10 | 0.000818s | 0.000810s | 0.000830s | byte equality observed |
| filter.test | 10 | 0.000792s | 0.000807s | 0.000824s | byte equality observed |
| filter_if.test | 10 | 0.000804s | 0.000841s | 0.000809s | byte equality observed |
| filter_view.test | 10 | 0.000825s | 0.000832s | 0.000817s | byte equality observed |
| find.test | 10 | 0.000813s | 0.000825s | 0.000778s | byte equality observed |
| find_if.test | 10 | 0.000830s | 0.000782s | 0.000782s | byte equality observed |
| flatten.test | 10 | 0.000817s | 0.000793s | 0.000792s | byte equality observed |
| flatten_view.test | 10 | 0.000793s | 0.000794s | 0.000817s | byte equality observed |
| fold.test | 10 | 0.000797s | 0.000807s | 0.000798s | byte equality observed |
| for_each.test | 10 | 0.000829s | 0.000802s | 0.000812s | byte equality observed |
| front_extended_deque.test | 10 | 0.000794s | 0.000782s | 0.000782s | byte equality observed |
| fused.test | 10 | 0.000793s | 0.000795s | 0.000786s | byte equality observed |
| fused_function_object.test | 10 | 0.000784s | 0.000814s | 0.000794s | byte equality observed |
| fused_procedure.test | 10 | 0.000774s | 0.000801s | 0.000784s | byte equality observed |
| github-176.test | 10 | 0.000792s | 0.000767s | 0.000808s | byte equality observed |
| hash.test | 10 | 0.000798s | 0.000786s | 0.000803s | byte equality observed |
| identity_view.test | 10 | 0.000797s | 0.000772s | 0.000824s | byte equality observed |
| insert.test | 10 | 0.000804s | 0.000799s | 0.000823s | byte equality observed |
| insert_range.test | 10 | 0.000816s | 0.000816s | 0.000814s | byte equality observed |
| invoke.test | 10 | 0.000803s | 0.000811s | 0.000785s | byte equality observed |
| invoke_function_object.test | 10 | 0.000792s | 0.000752s | 0.000804s | byte equality observed |
| invoke_procedure.test | 10 | 0.000784s | 0.000785s | 0.000793s | byte equality observed |
| io.test | 10 | 0.000880s | 0.000866s | 0.000869s | byte equality observed |
| iter_fold.test | 10 | 0.000781s | 0.000796s | 0.000772s | byte equality observed |
| iterator_range.test | 10 | 0.000817s | 0.000790s | 0.000801s | byte equality observed |
| join.test | 10 | 0.000776s | 0.000783s | 0.000753s | byte equality observed |
| joint_view.test | 10 | 0.000813s | 0.000800s | 0.000781s | byte equality observed |
| list_comparison.test | 10 | 0.000785s | 0.000761s | 0.000786s | byte equality observed |
| list_construction.test | 10 | 0.000802s | 0.000770s | 0.000767s | byte equality observed |
| list_copy.test | 10 | 0.000775s | 0.000789s | 0.000790s | byte equality observed |
| list_hash.test | 10 | 0.000784s | 0.000785s | 0.000774s | byte equality observed |
| list_iterator.test | 10 | 0.000813s | 0.000785s | 0.000755s | byte equality observed |
| list_make.test | 10 | 0.000799s | 0.000821s | 0.000793s | byte equality observed |
| list_misc.test | 10 | 0.000779s | 0.000798s | 0.000783s | byte equality observed |
| list_mutate.test | 10 | 0.000780s | 0.000789s | 0.000789s | byte equality observed |
| list_nest.test | 10 | 0.000758s | 0.000786s | 0.000829s | byte equality observed |
| list_tie.test | 10 | 0.000798s | 0.000767s | 0.000837s | byte equality observed |
| list_value_at.test | 10 | 0.000785s | 0.000784s | 0.000805s | byte equality observed |
| make_fused.test | 10 | 0.000775s | 0.000797s | 0.000802s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000780s | 0.000789s | 0.000798s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000769s | 0.000782s | 0.000769s | byte equality observed |
| make_list.test | 10 | 0.000777s | 0.000791s | 0.000791s | byte equality observed |
| make_unfused.test | 10 | 0.000789s | 0.000779s | 0.000775s | byte equality observed |
| make_vector.test | 10 | 0.000783s | 0.000761s | 0.000791s | byte equality observed |
| map.test | 10 | 0.000799s | 0.000807s | 0.000823s | byte equality observed |
| map_comparison.test | 10 | 0.000783s | 0.000756s | 0.000784s | byte equality observed |
| map_construction.test | 10 | 0.000793s | 0.000794s | 0.000791s | byte equality observed |
| map_copy.test | 10 | 0.000779s | 0.000803s | 0.000801s | byte equality observed |
| map_misc.test | 10 | 0.000800s | 0.000814s | 0.000804s | byte equality observed |
| map_move.test | 10 | 0.000779s | 0.000773s | 0.000801s | byte equality observed |
| map_mutate.test | 10 | 0.000804s | 0.000810s | 0.000761s | byte equality observed |
| map_tie.test | 10 | 0.000814s | 0.000803s | 0.000809s | byte equality observed |
| move.test | 10 | 0.000797s | 0.000789s | 0.000804s | byte equality observed |
| nil.test | 10 | 0.000806s | 0.000768s | 0.000810s | byte equality observed |
| none.test | 10 | 0.000770s | 0.000788s | 0.000806s | byte equality observed |
| nview.test | 10 | 0.000767s | 0.000778s | 0.000807s | byte equality observed |
| pop_back.test | 10 | 0.000826s | 0.000816s | 0.000785s | byte equality observed |
| pop_front.test | 10 | 0.000835s | 0.000802s | 0.000828s | byte equality observed |
| push_back.test | 10 | 0.000819s | 0.000815s | 0.000808s | byte equality observed |
| push_front.test | 10 | 0.000797s | 0.000803s | 0.000812s | byte equality observed |
| quick.test | 10 | 0.000357s | 0.000786s | 0.000800s | byte equality observed |
| ref_vector.test | 10 | 0.000789s | 0.000794s | 0.000783s | byte equality observed |
| remove.test | 10 | 0.000818s | 0.000794s | 0.000823s | byte equality observed |
| remove_if.test | 10 | 0.000805s | 0.000821s | 0.000810s | byte equality observed |
| repetitive_view.test | 10 | 0.000786s | 0.000767s | 0.000783s | byte equality observed |
| replace.test | 10 | 0.000806s | 0.000806s | 0.000808s | byte equality observed |
| replace_if.test | 10 | 0.000818s | 0.000802s | 0.000791s | byte equality observed |
| reverse.test | 10 | 0.000815s | 0.000809s | 0.000805s | byte equality observed |
| reverse_fold.test | 10 | 0.000806s | 0.000814s | 0.000799s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000808s | 0.000785s | 0.000805s | byte equality observed |
| reverse_view.test | 10 | 0.000828s | 0.000811s | 0.000791s | byte equality observed |
| segmented_find.test | 10 | 0.000787s | 0.000816s | 0.000780s | byte equality observed |
| segmented_find_if.test | 10 | 0.000811s | 0.000781s | 0.000814s | byte equality observed |
| segmented_fold.test | 10 | 0.000822s | 0.000803s | 0.000827s | byte equality observed |
| segmented_for_each.test | 10 | 0.000805s | 0.000780s | 0.000828s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000814s | 0.000822s | 0.000839s | byte equality observed |
| set.test | 10 | 0.000799s | 0.000807s | 0.000791s | byte equality observed |
| single_view.test | 10 | 0.000811s | 0.000787s | 0.000798s | byte equality observed |
| std_array.test | 10 | 0.000795s | 0.000789s | 0.000814s | byte equality observed |
| std_pair.test | 10 | 0.000797s | 0.000813s | 0.000794s | byte equality observed |
| std_tuple.test | 10 | 0.000815s | 0.000802s | 0.000780s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000802s | 0.000784s | 0.000779s | byte equality observed |
| swap.test | 10 | 0.000813s | 0.000770s | 0.000804s | byte equality observed |
| transform.test | 10 | 0.000826s | 0.000824s | 0.000808s | byte equality observed |
| transform_view.test | 10 | 0.000823s | 0.000822s | 0.000804s | byte equality observed |
| tuple_comparison.test | 10 | 0.000777s | 0.000782s | 0.000815s | byte equality observed |
| tuple_construction.test | 10 | 0.000789s | 0.000770s | 0.000833s | byte equality observed |
| tuple_conversion.test | 10 | 0.000792s | 0.000804s | 0.000804s | byte equality observed |
| tuple_copy.test | 10 | 0.000812s | 0.000772s | 0.000783s | byte equality observed |
| tuple_element.test | 10 | 0.000813s | 0.000794s | 0.000785s | byte equality observed |
| tuple_hash.test | 10 | 0.000809s | 0.000789s | 0.000826s | byte equality observed |
| tuple_make.test | 10 | 0.000813s | 0.000789s | 0.000797s | byte equality observed |
| tuple_misc.test | 10 | 0.000818s | 0.000789s | 0.000776s | byte equality observed |
| tuple_mutate.test | 10 | 0.000797s | 0.000803s | 0.000790s | byte equality observed |
| tuple_nest.test | 10 | 0.000806s | 0.000828s | 0.000799s | byte equality observed |
| tuple_tie.test | 10 | 0.000798s | 0.000822s | 0.000803s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000797s | 0.000772s | 0.000775s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000797s | 0.000788s | 0.000791s | byte equality observed |
| unfused.test | 10 | 0.000781s | 0.000775s | 0.000747s | byte equality observed |
| unfused_typed.test | 10 | 0.000803s | 0.000782s | 0.000781s | byte equality observed |
| vector_comparison.test | 10 | 0.000793s | 0.000793s | 0.000790s | byte equality observed |
| vector_construction.test | 10 | 0.000794s | 0.000814s | 0.000784s | byte equality observed |
| vector_conversion.test | 10 | 0.000778s | 0.000819s | 0.000764s | byte equality observed |
| vector_copy.test | 10 | 0.000791s | 0.000764s | 0.000798s | byte equality observed |
| vector_hash.test | 10 | 0.000790s | 0.000807s | 0.000801s | byte equality observed |
| vector_iterator.test | 10 | 0.000789s | 0.000794s | 0.000781s | byte equality observed |
| vector_make.test | 10 | 0.000780s | 0.000760s | 0.000806s | byte equality observed |
| vector_misc.test | 10 | 0.000772s | 0.000778s | 0.000797s | byte equality observed |
| vector_move.test | 10 | 0.000796s | 0.000802s | 0.000819s | byte equality observed |
| vector_mutate.test | 10 | 0.000772s | 0.000792s | 0.000783s | byte equality observed |
| vector_n.test | 10 | 0.000786s | 0.000801s | 0.000797s | byte equality observed |
| vector_nest.test | 10 | 0.000792s | 0.000805s | 0.000791s | byte equality observed |
| vector_tie.test | 10 | 0.000815s | 0.000802s | 0.000786s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000807s | 0.000780s | 0.000780s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000790s | 0.000803s | 0.000786s | byte equality observed |
| vector_value_at.test | 10 | 0.000799s | 0.000810s | 0.000768s | byte equality observed |
| zip.test | 10 | 0.000795s | 0.000824s | 0.000784s | byte equality observed |
| zip2.test | 10 | 0.000794s | 0.000821s | 0.000784s | byte equality observed |
| zip_ignore.test | 10 | 0.000799s | 0.000822s | 0.000783s | byte equality observed |
| zip_view.test | 10 | 0.000809s | 0.000824s | 0.000800s | byte equality observed |
| zip_view2.test | 10 | 0.000785s | 0.000795s | 0.000792s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000766s | 0.000774s | 0.000767s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
