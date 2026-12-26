# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.285404 | 0.632852 | 0.812766 | 0.001203 | 0.001187 | 0.001056 |
| any.test | RUN | 0.274163 | 0.598857 | 0.775828 | 0.001122 | 0.001294 | 0.001032 |
| clear.test | RUN | 0.202373 | 0.551720 | 0.643803 | 0.001375 | 0.001414 | 0.001226 |
| copy.test | RUN | 0.171779 | 0.416181 | 0.508157 | 0.001268 | 0.001435 | 0.001206 |
| count.test | RUN | 0.191789 | 0.462566 | 0.565352 | 0.001107 | 0.001442 | 0.001215 |
| count_if.test | RUN | 0.180255 | 0.428011 | 0.517060 | 0.001208 | 0.001190 | 0.001284 |
| erase.test | RUN | 0.258995 | 0.767742 | 0.855888 | 0.001181 | 0.001317 | 0.001192 |
| erase_key.test | RUN | 0.254794 | 0.766904 | 0.805456 | 0.001277 | 0.001376 | 0.001346 |
| filter.test | RUN | 0.226833 | 0.646952 | 0.726113 | 0.001432 | 0.001361 | 0.001091 |
| filter_if.test | RUN | 0.253896 | 0.756714 | 0.846544 | 0.001388 | 0.001242 | 0.001157 |
| find.test | RUN | 0.222705 | 0.519488 | 0.647193 | 0.001145 | 0.001171 | 0.001166 |
| find_if.test | RUN | 0.207888 | 0.466878 | 0.603430 | 0.001206 | 0.001310 | 0.001168 |
| fold.test | RUN | 0.227951 | 0.600662 | 0.740186 | 0.001372 | 0.001233 | 0.001216 |
| for_each.test | RUN | 0.203447 | 0.551170 | 0.638485 | 0.001276 | 0.001390 | 0.001153 |
| insert.test | RUN | 0.309216 | 0.940625 | 1.038154 | 0.001358 | 0.001213 | 0.001229 |
| insert_range.test | RUN | 0.304148 | 0.946628 | 1.048150 | 0.001345 | 0.001255 | 0.001129 |
| iter_fold.test | RUN | 0.344670 | 0.887763 | 1.232119 | 0.001299 | 0.001253 | 0.001198 |
| move.test | RUN | 0.175719 | 0.429830 | 0.540168 | 0.001303 | 0.001254 | 0.001121 |
| none.test | RUN | 0.274850 | 0.612050 | 0.791718 | 0.001326 | 0.001340 | 0.001260 |
| pop_back.test | RUN | 0.274758 | 0.845543 | 0.915731 | 0.001342 | 0.001421 | 0.001099 |
| pop_front.test | RUN | 0.231034 | 0.684159 | 0.736762 | 0.001205 | 0.001214 | 0.001076 |
| push_back.test | RUN | 0.285889 | 0.962310 | 1.007092 | 0.001284 | 0.001420 | 0.001312 |
| push_front.test | RUN | 0.271251 | 0.805070 | 0.860093 | 0.001273 | 0.001194 | 0.001153 |
| remove.test | RUN | 0.288005 | 0.920247 | 1.003490 | 0.001241 | 0.001323 | 0.001134 |
| remove_if.test | RUN | 0.256622 | 0.748493 | 0.874498 | 0.001186 | 0.001241 | 0.001079 |
| replace.test | RUN | 0.250074 | 0.743359 | 0.801351 | 0.001181 | 0.001255 | 0.001239 |
| replace_if.test | RUN | 0.253820 | 0.741423 | 0.789790 | 0.001368 | 0.001382 | 0.001202 |
| reverse_fold.test | RUN | 0.370313 | 1.007213 | 1.366510 | 0.001268 | 0.001284 | 0.001126 |
| reverse_iter_fold.test | RUN | 0.385016 | 1.045607 | 1.421542 | 0.001314 | 0.001296 | 0.001291 |
| reverse.test | RUN | 0.239118 | 0.754744 | 0.822382 | 0.001233 | 0.001236 | 0.001202 |
| segmented_for_each.test | RUN | 0.415906 | 1.429825 | 1.683367 | 0.001153 | 0.001306 | 0.001144 |
| segmented_find.test | RUN | 0.263762 | 0.748111 | 0.916802 | 0.001264 | 0.001445 | 0.001155 |
| segmented_find_if.test | RUN | 0.257401 | 0.758335 | 0.935796 | 0.001255 | 0.001182 | 0.001115 |
| segmented_fold.test | RUN | 0.321582 | 0.991478 | 1.189691 | 0.001251 | 0.001400 | 0.001117 |
| transform.test | RUN | 0.260091 | 0.793999 | 0.857449 | 0.001290 | 0.001433 | 0.001153 |
| join.test | RUN | 0.190878 | 0.477747 | 0.593705 | 0.001383 | 0.001322 | 0.001175 |
| zip.test | RUN | 0.323936 | 0.888545 | 1.128430 | 0.001226 | 0.001376 | 0.001044 |
| zip2.test | RUN | 0.326902 | 0.859760 | 1.079595 | 0.001146 | 0.001322 | 0.001086 |
| zip_ignore.test | RUN | 0.242267 | 0.587605 | 0.711629 | 0.001396 | 0.001336 | 0.001004 |
| flatten.test | RUN | 0.225567 | 0.668653 | 0.741252 | 0.001153 | 0.001249 | 0.001152 |
| ticket-5490.test | COMPILE | 0.120156 | 0.277522 | 0.336386 | — | — | — |
| as_deque.test | RUN | 0.230244 | 0.626367 | 0.780525 | 0.001378 | 0.001286 | 0.001124 |
| as_list.test | RUN | 0.264546 | 0.781594 | 0.849982 | 0.001425 | 0.001218 | 0.001177 |
| as_map.test | RUN | 0.269985 | 0.767139 | 0.860174 | 0.001202 | 0.001194 | 0.001114 |
| as_map_assoc.test | RUN | 0.251225 | 0.717374 | 0.818074 | 0.001194 | 0.001340 | 0.001121 |
| as_set.test | RUN | 0.297189 | 0.901391 | 1.010188 | 0.001198 | 0.001289 | 0.001130 |
| as_vector.test | RUN | 0.263485 | 0.801184 | 0.895522 | 0.000834 | 0.001378 | 0.001047 |
| boost_tuple.test | RUN | 0.269111 | 0.798414 | 0.881693 | 0.001075 | 0.001301 | 0.001063 |
| boost_tuple_iterator.test | RUN | 0.179570 | 0.454842 | 0.536237 | 0.001187 | 0.001275 | 0.001311 |
| cons.test | RUN | 0.336475 | 0.889345 | 1.029510 | 0.001201 | 0.001273 | 0.001145 |
| convert_boost_tuple.test | RUN | 0.212064 | 0.685999 | 0.675820 | 0.001218 | 0.001143 | 0.001276 |
| convert_deque.test | RUN | 0.212816 | 0.674246 | 0.672146 | 0.001164 | 0.001168 | 0.001207 |
| convert_list.test | RUN | 0.209737 | 0.693359 | 0.682059 | 0.001019 | 0.001267 | 0.001130 |
| convert_std_pair.test | RUN | 0.219887 | 0.687862 | 0.691856 | 0.001076 | 0.001302 | 0.001185 |
| convert_std_tuple.test | RUN | 0.208164 | 0.673173 | 0.674677 | 0.001359 | 0.001318 | 0.001259 |
| convert_vector.test | RUN | 0.208780 | 0.679789 | 0.677980 | 0.001118 | 0.001343 | 0.001051 |
| filter_view.test | RUN | 0.250211 | 0.707398 | 0.814169 | 0.001123 | 0.001236 | 0.001121 |
| hash.test | RUN | 0.250629 | 0.637486 | 0.759792 | 0.001321 | 0.001345 | 0.001265 |
| io.test | RUN | 0.278946 | 0.909632 | 0.940019 | 0.001177 | 0.001458 | 0.001312 |
| iterator_range.test | RUN | 0.238786 | 0.679006 | 0.756802 | 0.001218 | 0.001377 | 0.001267 |
| joint_view.test | RUN | 0.327140 | 1.133650 | 1.181942 | 0.001209 | 0.001102 | 0.001189 |
| list_comparison.test | RUN | 0.183207 | 0.456888 | 0.584849 | 0.001181 | 0.000915 | 0.000840 |
| list_construction.test | RUN | 0.181261 | 0.447122 | 0.535291 | 0.001030 | 0.001365 | 0.001098 |
| list_copy.test | RUN | 0.271670 | 0.834574 | 0.944493 | 0.001211 | 0.001106 | 0.001152 |
| list_iterator.test | RUN | 0.176542 | 0.450212 | 0.533153 | 0.001147 | 0.001434 | 0.001115 |
| list_hash.test | RUN | 0.244171 | 0.927902 | 0.780629 | 0.000998 | 0.001234 | 0.001254 |
| list_make.test | RUN | 0.193565 | 0.501612 | 0.597736 | 0.001368 | 0.001281 | 0.001114 |
| list_misc.test | RUN | 0.244435 | 0.594826 | 0.717989 | 0.001165 | 0.001280 | 0.001167 |
| list_mutate.test | RUN | 0.167422 | 0.390463 | 0.482468 | 0.001313 | 0.001177 | 0.001221 |
| list_nest.test | RUN | 0.333317 | 1.146218 | 1.345374 | 0.001131 | 0.001288 | 0.001302 |
| list_tie.test | RUN | 0.179960 | 0.442747 | 0.545325 | 0.001341 | 0.001145 | 0.001204 |
| list_value_at.test | RUN | 0.171812 | 0.426080 | 0.540193 | 0.001309 | 0.001251 | 0.001253 |
| deque_comparison.test | RUN | 0.182620 | 0.477200 | 0.542067 | 0.001190 | 0.001345 | 0.001181 |
| deque_construction.test | RUN | 0.181995 | 0.450154 | 0.564237 | 0.001346 | 0.001240 | 0.001297 |
| deque_copy.test | RUN | 0.259807 | 0.775449 | 0.887060 | 0.001156 | 0.001226 | 0.001260 |
| deque_iterator.test | RUN | 0.179463 | 0.479191 | 0.541655 | 0.001352 | 0.001317 | 0.001170 |
| deque_hash.test | RUN | 0.250918 | 0.893192 | 0.784323 | 0.001150 | 0.001457 | 0.001192 |
| deque_is_constructible.test | COMPILE | 0.097897 | 0.205925 | 0.244546 | — | — | — |
| deque_make.test | RUN | 0.185781 | 0.476716 | 0.579714 | 0.001394 | 0.001460 | 0.001220 |
| deque_misc.test | RUN | 0.238326 | 0.582633 | 0.699917 | 0.001073 | 0.001103 | 0.001384 |
| deque_move.test | RUN | 0.186820 | 0.493170 | 0.557688 | 0.001218 | 0.001317 | 0.001173 |
| deque_mutate.test | RUN | 0.165177 | 0.398373 | 0.479789 | 0.001118 | 0.001472 | 0.001094 |
| deque_nest.test | RUN | 0.489614 | 1.902863 | 2.155859 | 0.001219 | 0.001409 | 0.001275 |
| deque_tie.test | RUN | 0.170363 | 0.421962 | 0.506298 | 0.001126 | 0.001249 | 0.001176 |
| deque_value_at.test | RUN | 0.168744 | 0.427751 | 0.495982 | 0.001088 | 0.001285 | 0.001227 |
| front_extended_deque.test | RUN | 0.247907 | 0.617045 | 0.760004 | 0.001280 | 0.001363 | 0.001161 |
| back_extended_deque.test | RUN | 0.242137 | 0.625115 | 0.732619 | 0.001238 | 0.001549 | 0.001208 |
| make_list.test | RUN | 0.189476 | 0.514554 | 0.574373 | 0.001376 | 0.001374 | 0.001028 |
| make_vector.test | RUN | 0.190992 | 0.498039 | 0.611541 | 0.001222 | 0.001421 | 0.001242 |
| map.test | RUN | 0.273653 | 0.782847 | 0.840064 | 0.001421 | 0.001521 | 0.001128 |
| map_comparison.test | RUN | 0.183665 | 0.485701 | 0.569333 | 0.001379 | 0.001420 | 0.001241 |
| map_construction.test | RUN | 0.187752 | 0.465392 | 0.546635 | 0.001267 | 0.001446 | 0.001102 |
| map_copy.test | RUN | 0.226166 | 0.608102 | 0.702728 | 0.001138 | 0.001408 | 0.001247 |
| map_misc.test | RUN | 0.237817 | 0.607809 | 0.702687 | 0.001222 | 0.001307 | 0.001342 |
| map_move.test | RUN | 0.191755 | 0.513594 | 0.569171 | 0.001227 | 0.001332 | 0.001128 |
| map_mutate.test | RUN | 0.171887 | 0.405317 | 0.479262 | 0.001112 | 0.001294 | 0.001158 |
| map_tie.test | RUN | 0.175875 | 0.407943 | 0.497508 | 0.001229 | 0.001296 | 0.001241 |
| nil.test | RUN | 0.118478 | 0.282723 | 0.343847 | 0.001329 | 0.001382 | 0.001254 |
| nview.test | RUN | 0.232544 | 0.593456 | 0.727457 | 0.001255 | 0.001381 | 0.001146 |
| reverse_view.test | RUN | 0.326698 | 1.012982 | 1.074977 | 0.001362 | 0.001405 | 0.001191 |
| segmented_iterator_range.test | RUN | 0.356483 | 1.188066 | 1.350852 | 0.000956 | 0.001483 | 0.001235 |
| set.test | RUN | 0.231018 | 0.662889 | 0.746866 | 0.001264 | 0.001503 | 0.001151 |
| single_view.test | RUN | 0.213324 | 0.607326 | 0.686368 | 0.001307 | 0.001392 | 0.001234 |
| std_pair.test | RUN | 0.269828 | 0.775632 | 0.879313 | 0.001185 | 0.001368 | 0.001161 |
| boost_array.test | RUN | 0.219407 | 0.528672 | 0.646386 | 0.001136 | 0.001370 | 0.001107 |
| array.test | RUN | 0.222636 | 0.533581 | 0.643116 | 0.001208 | 0.001382 | 0.001195 |
| std_array.test | RUN | 0.216972 | 0.533035 | 0.642119 | 0.001302 | 0.001480 | 0.001221 |
| tuple_comparison.test | RUN | 0.200623 | 0.501958 | 0.592804 | 0.001308 | 0.001430 | 0.001148 |
| tuple_construction.test | RUN | 0.191554 | 0.499633 | 0.603154 | 0.001149 | 0.001377 | 0.001267 |
| tuple_conversion.test | RUN | 0.418806 | 1.583017 | 1.998260 | 0.001210 | 0.001127 | 0.001267 |
| tuple_copy.test | RUN | 0.283343 | 0.913246 | 1.044906 | 0.001272 | 0.001359 | 0.001139 |
| tuple_element.test | RUN | 0.187230 | 0.451560 | 0.552545 | 0.001226 | 0.001371 | 0.001347 |
| tuple_make.test | RUN | 0.202221 | 0.524686 | 0.621180 | 0.001084 | 0.001283 | 0.001170 |
| tuple_misc.test | RUN | 0.249559 | 0.640551 | 0.752989 | 0.001191 | 0.001269 | 0.001127 |
| tuple_mutate.test | RUN | 0.179230 | 0.417942 | 0.522585 | 0.001406 | 0.001267 | 0.001285 |
| tuple_nest.test | RUN | 0.685715 | 3.304606 | 3.818667 | 0.001341 | 0.001415 | 0.001308 |
| tuple_hash.test | RUN | 0.260674 | 0.934370 | 0.780173 | 0.001360 | 0.001367 | 0.001141 |
| tuple_tie.test | RUN | 0.187343 | 0.478147 | 0.570603 | 0.001414 | 0.001548 | 0.001237 |
| tuple_traits__maybe_variadic.test | RUN | 0.199944 | 0.571217 | 0.614734 | 0.001214 | 0.001256 | 0.001244 |
| tuple_traits__no_variadic.test | RUN | 0.228745 | 0.592379 | 0.650521 | 0.001152 | 0.001333 | 0.001303 |
| transform_view.test | RUN | 0.313779 | 0.979078 | 1.079654 | 0.001248 | 0.001445 | 0.001242 |
| identity_view.test | RUN | 0.292749 | 0.910729 | 0.995963 | 0.001212 | 0.001261 | 0.001119 |
| vector_comparison.test | RUN | 0.184005 | 0.493923 | 0.563194 | 0.001162 | 0.001439 | 0.001300 |
| vector_construction.test | RUN | 0.181320 | 0.449902 | 0.539953 | 0.001149 | 0.001425 | 0.001274 |
| vector_conversion.test | RUN | 0.492393 | 2.131118 | 2.609448 | 0.001351 | 0.001316 | 0.001264 |
| vector_copy.test | RUN | 0.275376 | 0.898209 | 1.010426 | 0.001124 | 0.001232 | 0.000812 |
| vector_iterator.test | RUN | 0.174135 | 0.481929 | 0.561083 | 0.001174 | 0.001236 | 0.001152 |
| vector_make.test | RUN | 0.188224 | 0.502971 | 0.583715 | 0.001307 | 0.001339 | 0.001299 |
| vector_misc.test | RUN | 0.246689 | 0.607881 | 0.712458 | 0.001093 | 0.001189 | 0.001331 |
| vector_move.test | RUN | 0.188284 | 0.508171 | 0.556298 | 0.001168 | 0.001212 | 0.001149 |
| vector_mutate.test | RUN | 0.166709 | 0.410570 | 0.542042 | 0.001102 | 0.001200 | 0.001308 |
| vector_n.test | RUN | 0.206692 | 0.519726 | 0.651962 | 0.001227 | 0.001388 | 0.001176 |
| vector_nest.test | RUN | 0.713828 | 3.473436 | 3.771063 | 0.001240 | 0.001370 | 0.001047 |
| vector_hash.test | RUN | 0.242611 | 0.911834 | 0.753439 | 0.001226 | 0.001393 | 0.001102 |
| vector_tie.test | RUN | 0.175231 | 0.445877 | 0.530198 | 0.001319 | 0.001224 | 0.001260 |
| vector_traits__maybe_variadic.test | RUN | 0.193593 | 0.546275 | 0.570647 | 0.001299 | 0.001318 | 0.001300 |
| vector_traits__no_variadic.test | RUN | 0.205748 | 0.554150 | 0.585799 | 0.001407 | 0.001539 | 0.001077 |
| vector_value_at.test | RUN | 0.173373 | 0.396101 | 0.512227 | 0.001159 | 0.001300 | 0.001164 |
| zip_view.test | RUN | 0.355316 | 1.018673 | 1.324829 | 0.001433 | 0.001219 | 0.001312 |
| zip_view2.test | RUN | 0.288110 | 0.777157 | 0.977239 | 0.001178 | 0.001280 | 0.001239 |
| zip_view_ignore.test | RUN | 0.264001 | 0.709776 | 0.866482 | 0.001174 | 0.001223 | 0.000986 |
| repetitive_view.test | RUN | 0.446261 | 1.316108 | 1.677335 | 0.001340 | 0.001441 | 0.001244 |
| deduce_sequence.test | RUN | 0.223554 | 0.556767 | 0.716199 | 0.001241 | 0.001140 | 0.000995 |
| adapt_adt_named.test | RUN | 0.259460 | 0.817107 | 0.843507 | 0.001170 | 0.001438 | 0.001311 |
| adapt_adt_named_empty.test | RUN | 0.228858 | 0.630402 | 0.707254 | 0.001211 | 0.001374 | 0.001299 |
| adapt_adt.test | RUN | 0.300425 | 1.040712 | 1.037758 | 0.000971 | 0.001413 | 0.001174 |
| adapt_adt_empty.test | RUN | 0.225800 | 0.614171 | 0.720407 | 0.001216 | 0.001404 | 0.001248 |
| adapt_assoc_adt_named.test | RUN | 0.290503 | 0.802027 | 0.930970 | 0.001238 | 0.001383 | 0.001269 |
| adapt_assoc_adt_named_empty.test | RUN | 0.227018 | 0.630971 | 0.703935 | 0.001187 | 0.001241 | 0.001204 |
| adapt_assoc_adt.test | RUN | 0.293531 | 0.842044 | 0.972356 | 0.001191 | 0.001270 | 0.001304 |
| adapt_assoc_adt_empty.test | RUN | 0.228368 | 0.618698 | 0.700933 | 0.001239 | 0.001285 | 0.001181 |
| adapt_assoc_struct_named.test | RUN | 0.282925 | 0.803135 | 0.914109 | 0.001124 | 0.001503 | 0.001327 |
| adapt_assoc_struct_named_empty.test | RUN | 0.225742 | 0.627070 | 0.704172 | 0.001169 | 0.001416 | 0.001260 |
| adapt_assoc_struct.test | RUN | 0.261485 | 0.754602 | 0.848228 | 0.001324 | 0.001266 | 0.001149 |
| adapt_assoc_struct_empty.test | RUN | 0.223847 | 0.627486 | 0.693017 | 0.001174 | 0.001422 | 0.001212 |
| adapt_assoc_tpl_adt.test | RUN | 0.305049 | 0.875373 | 0.990958 | 0.001171 | 0.001391 | 0.001238 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.226107 | 0.623807 | 0.709552 | 0.001334 | 0.001370 | 0.001372 |
| adapt_assoc_tpl_struct.test | RUN | 0.254595 | 0.738366 | 0.835903 | 0.001209 | 0.001233 | 0.001127 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.229328 | 0.625581 | 0.709020 | 0.001240 | 0.001374 | 0.001196 |
| adapt_struct_named.test | RUN | 0.254608 | 0.773223 | 0.841328 | 0.001173 | 0.001390 | 0.001259 |
| adapt_struct_named_empty.test | RUN | 0.225140 | 0.625693 | 0.707354 | 0.001189 | 0.001460 | 0.001153 |
| adapt_struct.test | RUN | 0.283153 | 0.872327 | 0.944279 | 0.001207 | 0.001280 | 0.001206 |
| adapt_struct_empty.test | RUN | 0.225902 | 0.621092 | 0.703328 | 0.001332 | 0.001372 | 0.001168 |
| adapt_tpl_adt.test | RUN | 0.292446 | 1.016667 | 1.000163 | 0.001217 | 0.001347 | 0.001107 |
| adapt_tpl_adt_empty.test | RUN | 0.228379 | 0.639520 | 0.705004 | 0.001216 | 0.001313 | 0.001288 |
| adapt_tpl_struct.test | RUN | 0.243031 | 0.704981 | 0.776554 | 0.001203 | 0.001265 | 0.001301 |
| adapt_tpl_struct_empty.test | RUN | 0.224559 | 0.617717 | 0.706555 | 0.001376 | 0.001288 | 0.001131 |
| adt_attribute_proxy.test | RUN | 0.254856 | 0.618605 | 0.738283 | 0.001241 | 0.001319 | 0.001142 |
| define_struct.test | RUN | 0.314749 | 0.862738 | 0.992390 | 0.001200 | 0.001093 | 0.001197 |
| define_struct_empty.test | RUN | 0.272149 | 0.705423 | 0.822505 | 0.001208 | 0.001308 | 0.001242 |
| define_struct_move.test | RUN | 0.163915 | 0.389107 | 0.474474 | 0.001322 | 0.001279 | 0.001271 |
| define_struct_inline.test | RUN | 0.325916 | 1.038764 | 1.122024 | 0.001241 | 0.001421 | 0.001268 |
| define_struct_inline_empty.test | RUN | 0.267613 | 0.727419 | 0.820552 | 0.001205 | 0.001294 | 0.001252 |
| define_struct_inline_move.test | RUN | 0.177039 | 0.386764 | 0.495960 | 0.001288 | 0.001332 | 0.001255 |
| define_assoc_struct.test | RUN | 0.304908 | 0.824753 | 0.948601 | 0.001231 | 0.001438 | 0.001187 |
| define_assoc_struct_empty.test | RUN | 0.267312 | 0.706932 | 0.830899 | 0.001113 | 0.001478 | 0.001185 |
| define_assoc_struct_move.test | RUN | 0.170283 | 0.391106 | 0.475516 | 0.001422 | 0.001275 | 0.001380 |
| define_tpl_struct.test | RUN | 0.296741 | 0.832032 | 0.934327 | 0.001270 | 0.001221 | 0.001161 |
| define_tpl_struct_empty.test | RUN | 0.274748 | 0.700096 | 0.815744 | 0.001137 | 0.001241 | 0.001154 |
| define_tpl_struct_move.test | RUN | 0.172521 | 0.402976 | 0.489972 | 0.001227 | 0.001284 | 0.001128 |
| define_tpl_struct_inline.test | RUN | 0.310507 | 0.969261 | 1.045980 | 0.001257 | 0.001395 | 0.001307 |
| define_tpl_struct_inline_empty.test | RUN | 0.268319 | 0.708192 | 0.813889 | 0.001262 | 0.001304 | 0.001210 |
| define_tpl_struct_inline_move.test | RUN | 0.167925 | 0.399779 | 0.489806 | 0.001283 | 0.001306 | 0.001318 |
| define_assoc_tpl_struct.test | RUN | 0.297041 | 0.837653 | 0.983050 | 0.001349 | 0.001352 | 0.001293 |
| define_assoc_tpl_struct_empty.test | RUN | 0.267565 | 0.704009 | 0.822522 | 0.001188 | 0.001233 | 0.001131 |
| define_assoc_tpl_struct_move.test | RUN | 0.169604 | 0.405250 | 0.499433 | 0.001026 | 0.001230 | 0.001268 |
| std_tuple.test | RUN | 0.179939 | 0.450523 | 0.545161 | 0.001248 | 0.001253 | 0.001124 |
| std_tuple_iterator.test | RUN | 0.180334 | 0.475413 | 0.544253 | 0.001257 | 0.001388 | 0.001195 |
| ref_vector.test | RUN | 0.200184 | 0.479773 | 0.585818 | 0.001266 | 0.001240 | 0.001210 |
| flatten_view.test | RUN | 0.214626 | 0.600792 | 0.692563 | 0.001167 | 0.000985 | 0.001160 |
| github-159.test | COMPILE | 0.097301 | 0.221245 | 0.262001 | — | — | — |
| github-176.test | RUN | 0.200031 | 0.535801 | 0.575111 | 0.001304 | 0.001248 | 0.001123 |
| size.test | COMPILE | 0.166235 | 0.366094 | 0.465265 | — | — | — |
| fused.test | RUN | 0.232530 | 0.563989 | 0.681711 | 0.001292 | 0.001311 | 0.001236 |
| fused_function_object.test | RUN | 0.176153 | 0.431358 | 0.513303 | 0.001483 | 0.001185 | 0.001174 |
| fused_procedure.test | RUN | 0.225472 | 0.533948 | 0.654652 | 0.001090 | 0.001439 | 0.001163 |
| unfused.test | RUN | 0.183165 | 0.443300 | 0.534222 | 0.001227 | 0.001272 | 0.001208 |
| unfused_typed.test | RUN | 0.183883 | 0.479856 | 0.548306 | 0.001356 | 0.001278 | 0.001209 |
| make_fused.test | RUN | 0.233689 | 0.566145 | 0.680214 | 0.001176 | 0.001252 | 0.001207 |
| make_fused_function_object.test | RUN | 0.180775 | 0.424250 | 0.512657 | 0.001241 | 0.001419 | 0.001070 |
| make_fused_procedure.test | RUN | 0.232977 | 0.540175 | 0.656514 | 0.001126 | 0.001258 | 0.001293 |
| make_unfused.test | RUN | 0.175051 | 0.436735 | 0.529725 | 0.001202 | 0.001336 | 0.001183 |
| invoke.test | RUN | 0.452639 | 1.594546 | 1.813369 | 0.001177 | 0.001210 | 0.001125 |
| invoke_function_object.test | RUN | 0.223768 | 0.570221 | 0.669868 | 0.001221 | 0.001391 | 0.001291 |
| invoke_procedure.test | RUN | 0.363740 | 1.197680 | 1.356166 | 0.001348 | 0.001226 | 0.001208 |
| swap.test | RUN | 0.273630 | 0.705139 | 0.858054 | 0.001197 | 0.001343 | 0.001236 |
| is_sequence.test | COMPILE | 0.044759 | 0.100460 | 0.106731 | — | — | — |
| is_view.test | COMPILE | 0.043816 | 0.099947 | 0.105688 | — | — | — |
| pair_deque.test | COMPILE | 0.096741 | 0.220876 | 0.259902 | — | — | — |
| pair_list.test | COMPILE | 0.094423 | 0.221481 | 0.264055 | — | — | — |
| pair_map.test | COMPILE | 0.100283 | 0.230110 | 0.259710 | — | — | — |
| pair_set.test | COMPILE | 0.102747 | 0.232335 | 0.263059 | — | — | — |
| pair_vector.test | COMPILE | 0.099219 | 0.227361 | 0.255415 | — | — | — |
| pair_nest.test | COMPILE | 0.039030 | 0.091381 | 0.098208 | — | — | — |
| index_sequence.test | COMPILE | 0.034056 | 0.063269 | 0.074388 | — | — | — |
| and.test | COMPILE | 0.026352 | 0.049142 | 0.052925 | — | — | — |
| tag_of.test | COMPILE | 0.043605 | 0.095022 | 0.101471 | — | — | — |
| unused.test | COMPILE | 0.021660 | 0.060911 | 0.059621 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.043709 | 0.095809 | 0.083585 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.036630 | 0.089883 | 0.082721 | — | — | — |
| quick.test | RUN | 0.130007 | 0.312558 | 0.329157 | 0.000358 | 0.000887 | 0.000812 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.004×, 0.996× | 1.000× |
| clang | 1.001× | 0.997×, 1.004× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000840s | 0.000853s | 0.000806s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000819s | 0.000846s | 0.000835s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000803s | 0.000860s | 0.000820s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000830s | 0.000851s | 0.000831s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000806s | 0.000846s | 0.000851s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000832s | 0.000817s | 0.000820s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000808s | 0.000834s | 0.000819s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000847s | 0.000833s | 0.000826s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000851s | 0.000842s | 0.000822s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000860s | 0.000847s | 0.000811s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000855s | 0.000850s | 0.000822s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000837s | 0.000845s | 0.000800s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000865s | 0.000875s | 0.000816s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000858s | 0.000834s | 0.000803s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000873s | 0.000861s | 0.000827s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000804s | 0.000858s | 0.000815s | byte equality observed |
| adapt_struct.test | 10 | 0.000847s | 0.000833s | 0.000800s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000827s | 0.000838s | 0.000823s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000827s | 0.000836s | 0.000856s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000845s | 0.000854s | 0.000838s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000837s | 0.000847s | 0.000811s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000819s | 0.000808s | 0.000830s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000830s | 0.000836s | 0.000858s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000842s | 0.000835s | 0.000832s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000844s | 0.000835s | 0.000818s | byte equality observed |
| all.test | 10 | 0.000787s | 0.000814s | 0.000833s | byte equality observed |
| any.test | 10 | 0.000803s | 0.000840s | 0.000829s | byte equality observed |
| array.test | 10 | 0.000811s | 0.000821s | 0.000797s | byte equality observed |
| as_deque.test | 10 | 0.000810s | 0.000808s | 0.000806s | byte equality observed |
| as_list.test | 10 | 0.000858s | 0.000854s | 0.000826s | byte equality observed |
| as_map.test | 10 | 0.000850s | 0.000839s | 0.000811s | byte equality observed |
| as_map_assoc.test | 10 | 0.000847s | 0.000843s | 0.000796s | byte equality observed |
| as_set.test | 10 | 0.000842s | 0.000864s | 0.000810s | byte equality observed |
| as_vector.test | 10 | 0.000843s | 0.000817s | 0.000835s | byte equality observed |
| back_extended_deque.test | 10 | 0.000809s | 0.000813s | 0.000834s | byte equality observed |
| boost_array.test | 10 | 0.000812s | 0.000802s | 0.000838s | byte equality observed |
| boost_tuple.test | 10 | 0.000829s | 0.000832s | 0.000827s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000835s | 0.000841s | 0.000811s | byte equality observed |
| clear.test | 10 | 0.000836s | 0.000820s | 0.000810s | byte equality observed |
| cons.test | 10 | 0.000848s | 0.000846s | 0.000862s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000803s | 0.000791s | 0.000834s | byte equality observed |
| convert_deque.test | 10 | 0.000806s | 0.000803s | 0.000796s | byte equality observed |
| convert_list.test | 10 | 0.000808s | 0.000829s | 0.000806s | byte equality observed |
| convert_std_pair.test | 10 | 0.000821s | 0.000833s | 0.000787s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000847s | 0.000856s | 0.000807s | byte equality observed |
| convert_vector.test | 10 | 0.000831s | 0.000813s | 0.000782s | byte equality observed |
| copy.test | 10 | 0.000842s | 0.000811s | 0.000815s | byte equality observed |
| count.test | 10 | 0.000826s | 0.000841s | 0.000772s | byte equality observed |
| count_if.test | 10 | 0.000817s | 0.000831s | 0.000793s | byte equality observed |
| deduce_sequence.test | 10 | 0.000815s | 0.000802s | 0.000797s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000820s | 0.000812s | 0.000806s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000838s | 0.000814s | 0.000841s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000806s | 0.000834s | 0.000820s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000830s | 0.000859s | 0.000848s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000832s | 0.000837s | 0.000793s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000798s | 0.000821s | 0.000792s | byte equality observed |
| define_struct.test | 10 | 0.000821s | 0.000855s | 0.000793s | byte equality observed |
| define_struct_empty.test | 10 | 0.000844s | 0.000863s | 0.000831s | byte equality observed |
| define_struct_inline.test | 10 | 0.000841s | 0.000843s | 0.000848s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000817s | 0.000830s | 0.000811s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000819s | 0.000792s | 0.000800s | byte equality observed |
| define_struct_move.test | 10 | 0.000786s | 0.000809s | 0.000814s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000816s | 0.000830s | 0.000827s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000804s | 0.000820s | 0.000844s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000835s | 0.000847s | 0.000845s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000831s | 0.000831s | 0.000826s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000819s | 0.000835s | 0.000830s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000836s | 0.000828s | 0.000813s | byte equality observed |
| deque_comparison.test | 10 | 0.000837s | 0.000790s | 0.000800s | byte equality observed |
| deque_construction.test | 10 | 0.000817s | 0.000781s | 0.000789s | byte equality observed |
| deque_copy.test | 10 | 0.000813s | 0.000815s | 0.000828s | byte equality observed |
| deque_hash.test | 10 | 0.000816s | 0.000786s | 0.000809s | byte equality observed |
| deque_iterator.test | 10 | 0.000812s | 0.000817s | 0.000842s | byte equality observed |
| deque_make.test | 10 | 0.000821s | 0.000805s | 0.000843s | byte equality observed |
| deque_misc.test | 10 | 0.000816s | 0.000803s | 0.000832s | byte equality observed |
| deque_move.test | 10 | 0.000843s | 0.000831s | 0.000834s | byte equality observed |
| deque_mutate.test | 10 | 0.000803s | 0.000801s | 0.000796s | byte equality observed |
| deque_nest.test | 10 | 0.000816s | 0.000826s | 0.000802s | byte equality observed |
| deque_tie.test | 10 | 0.000827s | 0.000830s | 0.000818s | byte equality observed |
| deque_value_at.test | 10 | 0.000830s | 0.000827s | 0.000822s | byte equality observed |
| erase.test | 10 | 0.000832s | 0.000835s | 0.000813s | byte equality observed |
| erase_key.test | 10 | 0.000833s | 0.000852s | 0.000849s | byte equality observed |
| filter.test | 10 | 0.000840s | 0.000815s | 0.000861s | byte equality observed |
| filter_if.test | 10 | 0.000841s | 0.000845s | 0.000860s | byte equality observed |
| filter_view.test | 10 | 0.000854s | 0.000862s | 0.000841s | byte equality observed |
| find.test | 10 | 0.000861s | 0.000840s | 0.000804s | byte equality observed |
| find_if.test | 10 | 0.000828s | 0.000838s | 0.000835s | byte equality observed |
| flatten.test | 10 | 0.000834s | 0.000836s | 0.000840s | byte equality observed |
| flatten_view.test | 10 | 0.000819s | 0.000836s | 0.000825s | byte equality observed |
| fold.test | 10 | 0.000846s | 0.000840s | 0.000812s | byte equality observed |
| for_each.test | 10 | 0.000840s | 0.000814s | 0.000843s | byte equality observed |
| front_extended_deque.test | 10 | 0.000824s | 0.000786s | 0.000815s | byte equality observed |
| fused.test | 10 | 0.000823s | 0.000805s | 0.000826s | byte equality observed |
| fused_function_object.test | 10 | 0.000841s | 0.000801s | 0.000832s | byte equality observed |
| fused_procedure.test | 10 | 0.000805s | 0.000820s | 0.000824s | byte equality observed |
| github-176.test | 10 | 0.000809s | 0.000843s | 0.000787s | byte equality observed |
| hash.test | 10 | 0.000820s | 0.000843s | 0.000796s | byte equality observed |
| identity_view.test | 10 | 0.000829s | 0.000849s | 0.000824s | byte equality observed |
| insert.test | 10 | 0.000857s | 0.000862s | 0.000867s | byte equality observed |
| insert_range.test | 10 | 0.000838s | 0.000843s | 0.000835s | byte equality observed |
| invoke.test | 10 | 0.000814s | 0.000816s | 0.000814s | byte equality observed |
| invoke_function_object.test | 10 | 0.000801s | 0.000817s | 0.000791s | byte equality observed |
| invoke_procedure.test | 10 | 0.000817s | 0.000802s | 0.000814s | byte equality observed |
| io.test | 10 | 0.000909s | 0.000904s | 0.000895s | byte equality observed |
| iter_fold.test | 10 | 0.000804s | 0.000793s | 0.000825s | byte equality observed |
| iterator_range.test | 10 | 0.000835s | 0.000831s | 0.000841s | byte equality observed |
| join.test | 10 | 0.000793s | 0.000833s | 0.000772s | byte equality observed |
| joint_view.test | 10 | 0.000846s | 0.000862s | 0.000817s | byte equality observed |
| list_comparison.test | 10 | 0.000816s | 0.000824s | 0.000799s | byte equality observed |
| list_construction.test | 10 | 0.000786s | 0.000839s | 0.000830s | byte equality observed |
| list_copy.test | 10 | 0.000809s | 0.000828s | 0.000832s | byte equality observed |
| list_hash.test | 10 | 0.000818s | 0.000800s | 0.000781s | byte equality observed |
| list_iterator.test | 10 | 0.000814s | 0.000825s | 0.000815s | byte equality observed |
| list_make.test | 10 | 0.000812s | 0.000820s | 0.000860s | byte equality observed |
| list_misc.test | 10 | 0.000810s | 0.000823s | 0.000858s | byte equality observed |
| list_mutate.test | 10 | 0.000817s | 0.000824s | 0.000840s | byte equality observed |
| list_nest.test | 10 | 0.000828s | 0.000797s | 0.000816s | byte equality observed |
| list_tie.test | 10 | 0.000821s | 0.000819s | 0.000828s | byte equality observed |
| list_value_at.test | 10 | 0.000821s | 0.000813s | 0.000820s | byte equality observed |
| make_fused.test | 10 | 0.000825s | 0.000806s | 0.000790s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000828s | 0.000788s | 0.000795s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000826s | 0.000784s | 0.000833s | byte equality observed |
| make_list.test | 10 | 0.000846s | 0.000794s | 0.000833s | byte equality observed |
| make_unfused.test | 10 | 0.000830s | 0.000820s | 0.000789s | byte equality observed |
| make_vector.test | 10 | 0.000817s | 0.000806s | 0.000822s | byte equality observed |
| map.test | 10 | 0.000822s | 0.000814s | 0.000827s | byte equality observed |
| map_comparison.test | 10 | 0.000832s | 0.000791s | 0.000826s | byte equality observed |
| map_construction.test | 10 | 0.000816s | 0.000806s | 0.000852s | byte equality observed |
| map_copy.test | 10 | 0.000817s | 0.000829s | 0.000837s | byte equality observed |
| map_misc.test | 10 | 0.000831s | 0.000820s | 0.000827s | byte equality observed |
| map_move.test | 10 | 0.000811s | 0.000804s | 0.000802s | byte equality observed |
| map_mutate.test | 10 | 0.000836s | 0.000802s | 0.000831s | byte equality observed |
| map_tie.test | 10 | 0.000814s | 0.000798s | 0.000818s | byte equality observed |
| move.test | 10 | 0.000837s | 0.000809s | 0.000813s | byte equality observed |
| nil.test | 10 | 0.000841s | 0.000829s | 0.000815s | byte equality observed |
| none.test | 10 | 0.000806s | 0.000811s | 0.000816s | byte equality observed |
| nview.test | 10 | 0.000835s | 0.000820s | 0.000800s | byte equality observed |
| pop_back.test | 10 | 0.000841s | 0.000847s | 0.000811s | byte equality observed |
| pop_front.test | 10 | 0.000846s | 0.000870s | 0.000803s | byte equality observed |
| push_back.test | 10 | 0.000864s | 0.000858s | 0.000837s | byte equality observed |
| push_front.test | 10 | 0.000848s | 0.000846s | 0.000834s | byte equality observed |
| quick.test | 10 | 0.000370s | 0.000769s | 0.000798s | byte equality observed |
| ref_vector.test | 10 | 0.000807s | 0.000826s | 0.000802s | byte equality observed |
| remove.test | 10 | 0.000834s | 0.000832s | 0.000822s | byte equality observed |
| remove_if.test | 10 | 0.000805s | 0.000836s | 0.000809s | byte equality observed |
| repetitive_view.test | 10 | 0.000812s | 0.000799s | 0.000834s | byte equality observed |
| replace.test | 10 | 0.000840s | 0.000829s | 0.000846s | byte equality observed |
| replace_if.test | 10 | 0.000834s | 0.000805s | 0.000853s | byte equality observed |
| reverse.test | 10 | 0.000837s | 0.000821s | 0.000845s | byte equality observed |
| reverse_fold.test | 10 | 0.000817s | 0.000837s | 0.000821s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000806s | 0.000846s | 0.000826s | byte equality observed |
| reverse_view.test | 10 | 0.000838s | 0.000884s | 0.000822s | byte equality observed |
| segmented_find.test | 10 | 0.000828s | 0.000817s | 0.000833s | byte equality observed |
| segmented_find_if.test | 10 | 0.000801s | 0.000810s | 0.000797s | byte equality observed |
| segmented_fold.test | 10 | 0.000832s | 0.000851s | 0.000838s | byte equality observed |
| segmented_for_each.test | 10 | 0.000848s | 0.000827s | 0.000847s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000860s | 0.000861s | 0.000818s | byte equality observed |
| set.test | 10 | 0.000823s | 0.000836s | 0.000825s | byte equality observed |
| single_view.test | 10 | 0.000834s | 0.000840s | 0.000825s | byte equality observed |
| std_array.test | 10 | 0.000820s | 0.000789s | 0.000814s | byte equality observed |
| std_pair.test | 10 | 0.000816s | 0.000845s | 0.000815s | byte equality observed |
| std_tuple.test | 10 | 0.000821s | 0.000835s | 0.000811s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000810s | 0.000839s | 0.000805s | byte equality observed |
| swap.test | 10 | 0.000802s | 0.000853s | 0.000790s | byte equality observed |
| transform.test | 10 | 0.000825s | 0.000839s | 0.000814s | byte equality observed |
| transform_view.test | 10 | 0.000824s | 0.000847s | 0.000842s | byte equality observed |
| tuple_comparison.test | 10 | 0.000804s | 0.000828s | 0.000787s | byte equality observed |
| tuple_construction.test | 10 | 0.000786s | 0.000805s | 0.000787s | byte equality observed |
| tuple_conversion.test | 10 | 0.000820s | 0.000815s | 0.000796s | byte equality observed |
| tuple_copy.test | 10 | 0.000831s | 0.000834s | 0.000797s | byte equality observed |
| tuple_element.test | 10 | 0.000817s | 0.000814s | 0.000828s | byte equality observed |
| tuple_hash.test | 10 | 0.000838s | 0.000833s | 0.000825s | byte equality observed |
| tuple_make.test | 10 | 0.000837s | 0.000835s | 0.000802s | byte equality observed |
| tuple_misc.test | 10 | 0.000839s | 0.000847s | 0.000846s | byte equality observed |
| tuple_mutate.test | 10 | 0.000820s | 0.000801s | 0.000854s | byte equality observed |
| tuple_nest.test | 10 | 0.000839s | 0.000814s | 0.000852s | byte equality observed |
| tuple_tie.test | 10 | 0.000782s | 0.000813s | 0.000831s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000808s | 0.000826s | 0.000788s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000800s | 0.000813s | 0.000845s | byte equality observed |
| unfused.test | 10 | 0.000811s | 0.000800s | 0.000835s | byte equality observed |
| unfused_typed.test | 10 | 0.000796s | 0.000796s | 0.000822s | byte equality observed |
| vector_comparison.test | 10 | 0.000805s | 0.000804s | 0.000793s | byte equality observed |
| vector_construction.test | 10 | 0.000813s | 0.000828s | 0.000782s | byte equality observed |
| vector_conversion.test | 10 | 0.000828s | 0.000819s | 0.000822s | byte equality observed |
| vector_copy.test | 10 | 0.000821s | 0.000845s | 0.000841s | byte equality observed |
| vector_hash.test | 10 | 0.000830s | 0.000829s | 0.000809s | byte equality observed |
| vector_iterator.test | 10 | 0.000804s | 0.000843s | 0.000815s | byte equality observed |
| vector_make.test | 10 | 0.000814s | 0.000848s | 0.000799s | byte equality observed |
| vector_misc.test | 10 | 0.000805s | 0.000818s | 0.000844s | byte equality observed |
| vector_move.test | 10 | 0.000814s | 0.000796s | 0.000830s | byte equality observed |
| vector_mutate.test | 10 | 0.000820s | 0.000820s | 0.000825s | byte equality observed |
| vector_n.test | 10 | 0.000827s | 0.000816s | 0.000845s | byte equality observed |
| vector_nest.test | 10 | 0.000820s | 0.000811s | 0.000809s | byte equality observed |
| vector_tie.test | 10 | 0.000811s | 0.000780s | 0.000811s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000819s | 0.000807s | 0.000824s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000820s | 0.000797s | 0.000825s | byte equality observed |
| vector_value_at.test | 10 | 0.000807s | 0.000811s | 0.000842s | byte equality observed |
| zip.test | 10 | 0.000814s | 0.000830s | 0.000854s | byte equality observed |
| zip2.test | 10 | 0.000835s | 0.000808s | 0.000804s | byte equality observed |
| zip_ignore.test | 10 | 0.000810s | 0.000843s | 0.000785s | byte equality observed |
| zip_view.test | 10 | 0.000789s | 0.000790s | 0.000792s | byte equality observed |
| zip_view2.test | 10 | 0.000798s | 0.000804s | 0.000820s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000788s | 0.000776s | 0.000791s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
