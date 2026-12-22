# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.298367 | 0.621590 | 0.798140 | 0.001217 | 0.001124 | 0.001077 |
| any.test | RUN | 0.286417 | 0.586063 | 0.765075 | 0.001440 | 0.001121 | 0.001241 |
| clear.test | RUN | 0.211493 | 0.568525 | 0.628655 | 0.001034 | 0.001260 | 0.001168 |
| copy.test | RUN | 0.176915 | 0.410355 | 0.504654 | 0.001256 | 0.001322 | 0.001158 |
| count.test | RUN | 0.198110 | 0.458531 | 0.573468 | 0.001212 | 0.001322 | 0.001143 |
| count_if.test | RUN | 0.184307 | 0.418047 | 0.517878 | 0.001459 | 0.001168 | 0.001187 |
| erase.test | RUN | 0.268239 | 0.741050 | 0.861740 | 0.001167 | 0.001212 | 0.001103 |
| erase_key.test | RUN | 0.261066 | 0.745942 | 0.799481 | 0.001159 | 0.001220 | 0.001233 |
| filter.test | RUN | 0.232265 | 0.617849 | 0.748695 | 0.001482 | 0.001211 | 0.001194 |
| filter_if.test | RUN | 0.264210 | 0.741188 | 0.856005 | 0.001221 | 0.000911 | 0.001159 |
| find.test | RUN | 0.219654 | 0.511307 | 0.661197 | 0.001153 | 0.001279 | 0.001123 |
| find_if.test | RUN | 0.208172 | 0.452198 | 0.596935 | 0.001380 | 0.001319 | 0.001160 |
| fold.test | RUN | 0.233623 | 0.583660 | 0.733466 | 0.001308 | 0.001253 | 0.001168 |
| for_each.test | RUN | 0.209047 | 0.539274 | 0.636368 | 0.001101 | 0.001256 | 0.001100 |
| insert.test | RUN | 0.309410 | 0.923709 | 1.030005 | 0.001419 | 0.001678 | 0.001243 |
| insert_range.test | RUN | 0.307254 | 0.948274 | 1.048202 | 0.001449 | 0.001170 | 0.001250 |
| iter_fold.test | RUN | 0.354009 | 0.875045 | 1.226673 | 0.001432 | 0.001314 | 0.001135 |
| move.test | RUN | 0.177079 | 0.425722 | 0.540067 | 0.001324 | 0.001284 | 0.001189 |
| none.test | RUN | 0.288766 | 0.606174 | 0.786585 | 0.001214 | 0.001152 | 0.001198 |
| pop_back.test | RUN | 0.291062 | 0.840652 | 0.921153 | 0.001304 | 0.001188 | 0.000922 |
| pop_front.test | RUN | 0.240781 | 0.663113 | 0.745552 | 0.001512 | 0.001209 | 0.001266 |
| push_back.test | RUN | 0.302945 | 0.937380 | 1.002115 | 0.001376 | 0.001270 | 0.001165 |
| push_front.test | RUN | 0.269084 | 0.782513 | 0.854888 | 0.001296 | 0.001290 | 0.001221 |
| remove.test | RUN | 0.304297 | 0.895430 | 1.025244 | 0.001260 | 0.001210 | 0.001175 |
| remove_if.test | RUN | 0.266121 | 0.721735 | 0.864207 | 0.001344 | 0.001233 | 0.001180 |
| replace.test | RUN | 0.262746 | 0.713127 | 0.813510 | 0.001539 | 0.001325 | 0.001252 |
| replace_if.test | RUN | 0.251086 | 0.709123 | 0.800369 | 0.001626 | 0.001383 | 0.001149 |
| reverse_fold.test | RUN | 0.387829 | 0.981897 | 1.367880 | 0.001422 | 0.001259 | 0.001236 |
| reverse_iter_fold.test | RUN | 0.401077 | 1.023053 | 1.422277 | 0.001316 | 0.001358 | 0.001244 |
| reverse.test | RUN | 0.257817 | 0.748177 | 0.819530 | 0.001466 | 0.001132 | 0.001226 |
| segmented_for_each.test | RUN | 0.438633 | 1.384269 | 1.664422 | 0.001398 | 0.001191 | 0.001337 |
| segmented_find.test | RUN | 0.274428 | 0.736299 | 0.921789 | 0.001406 | 0.001273 | 0.001154 |
| segmented_find_if.test | RUN | 0.270716 | 0.735976 | 0.926794 | 0.001532 | 0.001337 | 0.001178 |
| segmented_fold.test | RUN | 0.339226 | 0.941964 | 1.194480 | 0.001352 | 0.001238 | 0.001269 |
| transform.test | RUN | 0.265005 | 0.776024 | 0.884254 | 0.001254 | 0.001270 | 0.001191 |
| join.test | RUN | 0.199378 | 0.476004 | 0.583168 | 0.001521 | 0.001431 | 0.001141 |
| zip.test | RUN | 0.348992 | 0.885262 | 1.122858 | 0.001481 | 0.001385 | 0.001176 |
| zip2.test | RUN | 0.339782 | 0.847553 | 1.097211 | 0.001243 | 0.001164 | 0.001162 |
| zip_ignore.test | RUN | 0.249082 | 0.591800 | 0.723535 | 0.001255 | 0.001091 | 0.001220 |
| flatten.test | RUN | 0.231894 | 0.635547 | 0.757621 | 0.001348 | 0.001321 | 0.001157 |
| ticket-5490.test | COMPILE | 0.127257 | 0.279431 | 0.337974 | — | — | — |
| as_deque.test | RUN | 0.237679 | 0.623812 | 0.787890 | 0.001281 | 0.001264 | 0.001233 |
| as_list.test | RUN | 0.268567 | 0.786765 | 0.850784 | 0.001228 | 0.001184 | 0.001231 |
| as_map.test | RUN | 0.271626 | 0.764185 | 0.853149 | 0.001246 | 0.001221 | 0.001275 |
| as_map_assoc.test | RUN | 0.258566 | 0.711666 | 0.833149 | 0.001329 | 0.001268 | 0.001147 |
| as_set.test | RUN | 0.301415 | 0.885488 | 1.005979 | 0.001282 | 0.001276 | 0.001056 |
| as_vector.test | RUN | 0.269107 | 0.796323 | 0.882069 | 0.001218 | 0.001211 | 0.001045 |
| boost_tuple.test | RUN | 0.277183 | 0.784039 | 0.866912 | 0.001334 | 0.001155 | 0.001067 |
| boost_tuple_iterator.test | RUN | 0.184360 | 0.450274 | 0.533408 | 0.001290 | 0.001236 | 0.001125 |
| cons.test | RUN | 0.345652 | 0.867179 | 1.021066 | 0.001297 | 0.001081 | 0.001254 |
| convert_boost_tuple.test | RUN | 0.216235 | 0.669344 | 0.676806 | 0.001257 | 0.001173 | 0.001097 |
| convert_deque.test | RUN | 0.217838 | 0.670820 | 0.672423 | 0.001175 | 0.001161 | 0.001109 |
| convert_list.test | RUN | 0.218172 | 0.670141 | 0.676686 | 0.001438 | 0.001214 | 0.001066 |
| convert_std_pair.test | RUN | 0.224838 | 0.674307 | 0.696449 | 0.001141 | 0.001354 | 0.001200 |
| convert_std_tuple.test | RUN | 0.213221 | 0.663192 | 0.671398 | 0.000984 | 0.001249 | 0.001223 |
| convert_vector.test | RUN | 0.214201 | 0.670754 | 0.682667 | 0.001333 | 0.001268 | 0.001080 |
| filter_view.test | RUN | 0.258709 | 0.695478 | 0.818491 | 0.001314 | 0.001191 | 0.001243 |
| hash.test | RUN | 0.256795 | 0.627683 | 0.765365 | 0.001238 | 0.001191 | 0.001210 |
| io.test | RUN | 0.285895 | 0.904644 | 0.926323 | 0.001394 | 0.001627 | 0.001358 |
| iterator_range.test | RUN | 0.248070 | 0.665777 | 0.754619 | 0.001198 | 0.001220 | 0.001186 |
| joint_view.test | RUN | 0.337413 | 1.118368 | 1.157319 | 0.001443 | 0.001418 | 0.001320 |
| list_comparison.test | RUN | 0.188778 | 0.470629 | 0.547946 | 0.001225 | 0.001181 | 0.001245 |
| list_construction.test | RUN | 0.181726 | 0.436681 | 0.551724 | 0.001207 | 0.001196 | 0.001239 |
| list_copy.test | RUN | 0.278982 | 0.822034 | 0.959209 | 0.001251 | 0.001147 | 0.001184 |
| list_iterator.test | RUN | 0.184812 | 0.477917 | 0.540294 | 0.001310 | 0.001282 | 0.001159 |
| list_hash.test | RUN | 0.255398 | 0.918986 | 0.766588 | 0.001427 | 0.001403 | 0.001137 |
| list_make.test | RUN | 0.196698 | 0.491262 | 0.582120 | 0.001548 | 0.001109 | 0.001145 |
| list_misc.test | RUN | 0.254468 | 0.588023 | 0.724161 | 0.001272 | 0.001185 | 0.001254 |
| list_mutate.test | RUN | 0.178471 | 0.388784 | 0.479015 | 0.001165 | 0.001215 | 0.001160 |
| list_nest.test | RUN | 0.344847 | 1.122140 | 1.337223 | 0.001237 | 0.001154 | 0.001184 |
| list_tie.test | RUN | 0.189301 | 0.456038 | 0.543128 | 0.001237 | 0.001270 | 0.001213 |
| list_value_at.test | RUN | 0.179568 | 0.407303 | 0.502826 | 0.001367 | 0.001186 | 0.001193 |
| deque_comparison.test | RUN | 0.184079 | 0.467403 | 0.552007 | 0.001288 | 0.001207 | 0.001315 |
| deque_construction.test | RUN | 0.188692 | 0.435620 | 0.576857 | 0.001217 | 0.001381 | 0.001216 |
| deque_copy.test | RUN | 0.263318 | 0.753890 | 0.873467 | 0.001128 | 0.001258 | 0.001230 |
| deque_iterator.test | RUN | 0.187349 | 0.466153 | 0.544489 | 0.001411 | 0.001260 | 0.001046 |
| deque_hash.test | RUN | 0.253260 | 0.890725 | 0.759957 | 0.001217 | 0.001187 | 0.001183 |
| deque_is_constructible.test | COMPILE | 0.098884 | 0.205911 | 0.246600 | — | — | — |
| deque_make.test | RUN | 0.188036 | 0.455094 | 0.570121 | 0.001428 | 0.001320 | 0.001266 |
| deque_misc.test | RUN | 0.238593 | 0.586044 | 0.704278 | 0.001267 | 0.001356 | 0.000949 |
| deque_move.test | RUN | 0.192744 | 0.492400 | 0.551293 | 0.001386 | 0.001229 | 0.001136 |
| deque_mutate.test | RUN | 0.168966 | 0.390968 | 0.471924 | 0.001180 | 0.001317 | 0.001122 |
| deque_nest.test | RUN | 0.507199 | 1.816817 | 2.140323 | 0.001437 | 0.001048 | 0.001284 |
| deque_tie.test | RUN | 0.181418 | 0.416439 | 0.501649 | 0.001229 | 0.001166 | 0.001078 |
| deque_value_at.test | RUN | 0.172446 | 0.405342 | 0.487309 | 0.001187 | 0.001136 | 0.001146 |
| front_extended_deque.test | RUN | 0.250656 | 0.607994 | 0.737643 | 0.001287 | 0.001191 | 0.001212 |
| back_extended_deque.test | RUN | 0.252788 | 0.602095 | 0.727729 | 0.001274 | 0.001120 | 0.001089 |
| make_list.test | RUN | 0.195819 | 0.496117 | 0.599504 | 0.001451 | 0.001174 | 0.001171 |
| make_vector.test | RUN | 0.194824 | 0.485479 | 0.552429 | 0.001248 | 0.001363 | 0.001332 |
| map.test | RUN | 0.283756 | 0.753815 | 0.853191 | 0.001438 | 0.001249 | 0.001144 |
| map_comparison.test | RUN | 0.193027 | 0.476562 | 0.556177 | 0.001269 | 0.001333 | 0.001258 |
| map_construction.test | RUN | 0.192723 | 0.454310 | 0.549240 | 0.001291 | 0.001317 | 0.001300 |
| map_copy.test | RUN | 0.230089 | 0.579867 | 0.706288 | 0.001313 | 0.001234 | 0.001242 |
| map_misc.test | RUN | 0.244493 | 0.582482 | 0.693580 | 0.001204 | 0.001167 | 0.001079 |
| map_move.test | RUN | 0.193797 | 0.493185 | 0.549909 | 0.001233 | 0.001234 | 0.001206 |
| map_mutate.test | RUN | 0.172407 | 0.399723 | 0.485441 | 0.001380 | 0.001249 | 0.001202 |
| map_tie.test | RUN | 0.179144 | 0.394390 | 0.497910 | 0.001217 | 0.001278 | 0.001289 |
| nil.test | RUN | 0.121209 | 0.274211 | 0.349776 | 0.001384 | 0.001171 | 0.001125 |
| nview.test | RUN | 0.242584 | 0.580885 | 0.717892 | 0.001317 | 0.001391 | 0.001193 |
| reverse_view.test | RUN | 0.336331 | 0.954578 | 1.065047 | 0.001320 | 0.001424 | 0.001175 |
| segmented_iterator_range.test | RUN | 0.375349 | 1.158598 | 1.349256 | 0.001449 | 0.001333 | 0.001190 |
| set.test | RUN | 0.237062 | 0.664577 | 0.732838 | 0.001310 | 0.001175 | 0.001250 |
| single_view.test | RUN | 0.224788 | 0.607473 | 0.669342 | 0.001283 | 0.001394 | 0.001279 |
| std_pair.test | RUN | 0.274639 | 0.759459 | 0.891671 | 0.001381 | 0.001148 | 0.001138 |
| boost_array.test | RUN | 0.227966 | 0.527354 | 0.632119 | 0.001261 | 0.001240 | 0.001196 |
| array.test | RUN | 0.227756 | 0.513556 | 0.622664 | 0.001283 | 0.001266 | 0.001260 |
| std_array.test | RUN | 0.222833 | 0.512883 | 0.647295 | 0.001346 | 0.001277 | 0.001136 |
| tuple_comparison.test | RUN | 0.206129 | 0.482071 | 0.576549 | 0.001442 | 0.001309 | 0.001226 |
| tuple_construction.test | RUN | 0.203064 | 0.489757 | 0.595285 | 0.001381 | 0.001194 | 0.001171 |
| tuple_conversion.test | RUN | 0.437322 | 1.546871 | 1.974614 | 0.001214 | 0.001330 | 0.001127 |
| tuple_copy.test | RUN | 0.287266 | 0.869428 | 1.025169 | 0.001385 | 0.001218 | 0.001092 |
| tuple_element.test | RUN | 0.187991 | 0.445260 | 0.553592 | 0.001135 | 0.001282 | 0.001152 |
| tuple_make.test | RUN | 0.206668 | 0.511621 | 0.609809 | 0.001175 | 0.001289 | 0.001079 |
| tuple_misc.test | RUN | 0.257871 | 0.614465 | 0.745255 | 0.001253 | 0.001116 | 0.001302 |
| tuple_mutate.test | RUN | 0.183161 | 0.417926 | 0.573359 | 0.001390 | 0.001137 | 0.001309 |
| tuple_nest.test | RUN | 0.724406 | 3.182290 | 3.715650 | 0.001356 | 0.001244 | 0.001304 |
| tuple_hash.test | RUN | 0.264077 | 0.895776 | 0.788502 | 0.001353 | 0.001245 | 0.001184 |
| tuple_tie.test | RUN | 0.193398 | 0.457269 | 0.559682 | 0.001686 | 0.001100 | 0.001386 |
| tuple_traits__maybe_variadic.test | RUN | 0.204453 | 0.573213 | 0.596275 | 0.001235 | 0.001179 | 0.001161 |
| tuple_traits__no_variadic.test | RUN | 0.234936 | 0.587042 | 0.664225 | 0.001214 | 0.001159 | 0.001259 |
| transform_view.test | RUN | 0.324571 | 0.966941 | 1.046835 | 0.001345 | 0.001221 | 0.001381 |
| identity_view.test | RUN | 0.303786 | 0.873473 | 0.988520 | 0.001208 | 0.001314 | 0.001125 |
| vector_comparison.test | RUN | 0.188454 | 0.465001 | 0.618009 | 0.001104 | 0.000988 | 0.001160 |
| vector_construction.test | RUN | 0.189423 | 0.444818 | 0.543315 | 0.001202 | 0.001191 | 0.001148 |
| vector_conversion.test | RUN | 0.516104 | 2.018307 | 2.488552 | 0.001364 | 0.001144 | 0.001083 |
| vector_copy.test | RUN | 0.285305 | 0.874332 | 1.032948 | 0.001230 | 0.001297 | 0.001192 |
| vector_iterator.test | RUN | 0.183447 | 0.450736 | 0.538329 | 0.001392 | 0.001146 | 0.001223 |
| vector_make.test | RUN | 0.196545 | 0.478934 | 0.589134 | 0.001456 | 0.001178 | 0.001323 |
| vector_misc.test | RUN | 0.244495 | 0.593541 | 0.707425 | 0.001238 | 0.001247 | 0.001062 |
| vector_move.test | RUN | 0.193019 | 0.491985 | 0.555761 | 0.001290 | 0.001261 | 0.001252 |
| vector_mutate.test | RUN | 0.172125 | 0.387283 | 0.530298 | 0.001157 | 0.001194 | 0.001172 |
| vector_n.test | RUN | 0.212196 | 0.489705 | 0.649543 | 0.001341 | 0.001189 | 0.001321 |
| vector_nest.test | RUN | 0.743868 | 3.377287 | 3.755703 | 0.001318 | 0.001011 | 0.001186 |
| vector_hash.test | RUN | 0.250338 | 0.885556 | 0.737040 | 0.001273 | 0.001328 | 0.001106 |
| vector_tie.test | RUN | 0.186860 | 0.441444 | 0.527029 | 0.001468 | 0.001153 | 0.001244 |
| vector_traits__maybe_variadic.test | RUN | 0.196739 | 0.477649 | 0.561909 | 0.001281 | 0.001230 | 0.001303 |
| vector_traits__no_variadic.test | RUN | 0.209121 | 0.549092 | 0.574632 | 0.001258 | 0.001304 | 0.001166 |
| vector_value_at.test | RUN | 0.176827 | 0.402188 | 0.495719 | 0.001200 | 0.001289 | 0.001215 |
| zip_view.test | RUN | 0.354217 | 0.955719 | 1.332849 | 0.001348 | 0.001294 | 0.001220 |
| zip_view2.test | RUN | 0.295935 | 0.777468 | 0.948206 | 0.001311 | 0.001271 | 0.001057 |
| zip_view_ignore.test | RUN | 0.266953 | 0.687695 | 0.854314 | 0.001167 | 0.001184 | 0.001324 |
| repetitive_view.test | RUN | 0.460043 | 1.245835 | 1.658282 | 0.001537 | 0.001221 | 0.001183 |
| deduce_sequence.test | RUN | 0.219592 | 0.545417 | 0.650411 | 0.001206 | 0.001287 | 0.001324 |
| adapt_adt_named.test | RUN | 0.272221 | 0.773615 | 0.885242 | 0.001227 | 0.001192 | 0.001196 |
| adapt_adt_named_empty.test | RUN | 0.236597 | 0.621300 | 0.699119 | 0.001304 | 0.001231 | 0.001298 |
| adapt_adt.test | RUN | 0.313121 | 1.009125 | 1.033794 | 0.001239 | 0.001301 | 0.001119 |
| adapt_adt_empty.test | RUN | 0.230393 | 0.614437 | 0.711947 | 0.001341 | 0.001277 | 0.001376 |
| adapt_assoc_adt_named.test | RUN | 0.300994 | 0.801867 | 0.905553 | 0.001378 | 0.001233 | 0.001308 |
| adapt_assoc_adt_named_empty.test | RUN | 0.236645 | 0.627407 | 0.695995 | 0.001343 | 0.001297 | 0.001181 |
| adapt_assoc_adt.test | RUN | 0.303813 | 0.827175 | 0.964335 | 0.001210 | 0.001239 | 0.001246 |
| adapt_assoc_adt_empty.test | RUN | 0.233370 | 0.629107 | 0.702870 | 0.001270 | 0.001301 | 0.001301 |
| adapt_assoc_struct_named.test | RUN | 0.297533 | 0.795386 | 0.888400 | 0.001270 | 0.001360 | 0.001138 |
| adapt_assoc_struct_named_empty.test | RUN | 0.236091 | 0.625240 | 0.683530 | 0.001337 | 0.001304 | 0.001232 |
| adapt_assoc_struct.test | RUN | 0.268949 | 0.744292 | 0.849500 | 0.001163 | 0.001270 | 0.001466 |
| adapt_assoc_struct_empty.test | RUN | 0.231028 | 0.612524 | 0.698794 | 0.001322 | 0.001349 | 0.001125 |
| adapt_assoc_tpl_adt.test | RUN | 0.320643 | 0.866111 | 0.970404 | 0.001191 | 0.001171 | 0.001164 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.242397 | 0.629577 | 0.694945 | 0.001310 | 0.001295 | 0.001251 |
| adapt_assoc_tpl_struct.test | RUN | 0.257991 | 0.724204 | 0.812535 | 0.001383 | 0.001320 | 0.001132 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.231480 | 0.615372 | 0.696402 | 0.001396 | 0.001459 | 0.001267 |
| adapt_struct_named.test | RUN | 0.267504 | 0.765104 | 0.822290 | 0.001418 | 0.001198 | 0.001269 |
| adapt_struct_named_empty.test | RUN | 0.238488 | 0.631899 | 0.691884 | 0.001201 | 0.001212 | 0.001118 |
| adapt_struct.test | RUN | 0.298124 | 0.855057 | 0.935386 | 0.001290 | 0.001296 | 0.001218 |
| adapt_struct_empty.test | RUN | 0.232767 | 0.623541 | 0.699473 | 0.001376 | 0.001346 | 0.001281 |
| adapt_tpl_adt.test | RUN | 0.314589 | 1.000569 | 0.971728 | 0.001215 | 0.001264 | 0.001183 |
| adapt_tpl_adt_empty.test | RUN | 0.241288 | 0.624485 | 0.686584 | 0.001324 | 0.001253 | 0.001138 |
| adapt_tpl_struct.test | RUN | 0.253229 | 0.686745 | 0.769260 | 0.001294 | 0.001348 | 0.001217 |
| adapt_tpl_struct_empty.test | RUN | 0.232256 | 0.627927 | 0.706752 | 0.001166 | 0.001162 | 0.001157 |
| adt_attribute_proxy.test | RUN | 0.260600 | 0.596858 | 0.731009 | 0.001287 | 0.001248 | 0.001095 |
| define_struct.test | RUN | 0.325311 | 0.848343 | 0.972292 | 0.001431 | 0.001223 | 0.001238 |
| define_struct_empty.test | RUN | 0.277349 | 0.692008 | 0.781666 | 0.001280 | 0.001279 | 0.001143 |
| define_struct_move.test | RUN | 0.174285 | 0.389583 | 0.472528 | 0.001285 | 0.001233 | 0.001068 |
| define_struct_inline.test | RUN | 0.339802 | 1.024900 | 1.087722 | 0.001324 | 0.001183 | 0.001254 |
| define_struct_inline_empty.test | RUN | 0.276650 | 0.687635 | 0.796768 | 0.001245 | 0.001423 | 0.001126 |
| define_struct_inline_move.test | RUN | 0.175606 | 0.401764 | 0.476669 | 0.001194 | 0.001111 | 0.001184 |
| define_assoc_struct.test | RUN | 0.306489 | 0.805740 | 0.934091 | 0.001342 | 0.001264 | 0.001187 |
| define_assoc_struct_empty.test | RUN | 0.272972 | 0.694794 | 0.798174 | 0.001328 | 0.001242 | 0.001220 |
| define_assoc_struct_move.test | RUN | 0.174404 | 0.387609 | 0.473361 | 0.001498 | 0.001196 | 0.001304 |
| define_tpl_struct.test | RUN | 0.304067 | 0.813265 | 0.915102 | 0.001298 | 0.001263 | 0.001167 |
| define_tpl_struct_empty.test | RUN | 0.278693 | 0.713984 | 0.809953 | 0.001558 | 0.001175 | 0.001142 |
| define_tpl_struct_move.test | RUN | 0.182652 | 0.390230 | 0.484235 | 0.001560 | 0.001223 | 0.001127 |
| define_tpl_struct_inline.test | RUN | 0.318554 | 0.962559 | 1.019819 | 0.001204 | 0.001168 | 0.001113 |
| define_tpl_struct_inline_empty.test | RUN | 0.276223 | 0.692550 | 0.793600 | 0.001310 | 0.001254 | 0.001110 |
| define_tpl_struct_inline_move.test | RUN | 0.181129 | 0.403674 | 0.497521 | 0.001526 | 0.001352 | 0.001158 |
| define_assoc_tpl_struct.test | RUN | 0.315089 | 0.813459 | 0.932875 | 0.001340 | 0.001275 | 0.001137 |
| define_assoc_tpl_struct_empty.test | RUN | 0.279245 | 0.695250 | 0.813589 | 0.001375 | 0.001618 | 0.001177 |
| define_assoc_tpl_struct_move.test | RUN | 0.174589 | 0.394632 | 0.478731 | 0.001186 | 0.001452 | 0.001145 |
| std_tuple.test | RUN | 0.188548 | 0.436785 | 0.533548 | 0.001174 | 0.001278 | 0.001129 |
| std_tuple_iterator.test | RUN | 0.188159 | 0.466653 | 0.539596 | 0.001089 | 0.001393 | 0.001158 |
| ref_vector.test | RUN | 0.204980 | 0.478987 | 0.580857 | 0.001270 | 0.001322 | 0.001289 |
| flatten_view.test | RUN | 0.225209 | 0.596091 | 0.696706 | 0.001565 | 0.001207 | 0.001335 |
| github-159.test | COMPILE | 0.102443 | 0.211560 | 0.248109 | — | — | — |
| github-176.test | RUN | 0.210650 | 0.519861 | 0.567767 | 0.001398 | 0.001287 | 0.001141 |
| size.test | COMPILE | 0.169824 | 0.364132 | 0.456359 | — | — | — |
| fused.test | RUN | 0.244267 | 0.550570 | 0.670693 | 0.001492 | 0.001379 | 0.001217 |
| fused_function_object.test | RUN | 0.182548 | 0.411148 | 0.511549 | 0.001372 | 0.001175 | 0.001212 |
| fused_procedure.test | RUN | 0.234660 | 0.536577 | 0.644082 | 0.001286 | 0.001190 | 0.001201 |
| unfused.test | RUN | 0.187674 | 0.423826 | 0.521452 | 0.001451 | 0.001206 | 0.001288 |
| unfused_typed.test | RUN | 0.197392 | 0.458597 | 0.545691 | 0.001298 | 0.001217 | 0.001148 |
| make_fused.test | RUN | 0.242692 | 0.542911 | 0.672493 | 0.001238 | 0.001346 | 0.001178 |
| make_fused_function_object.test | RUN | 0.181335 | 0.424120 | 0.517402 | 0.001266 | 0.001168 | 0.001237 |
| make_fused_procedure.test | RUN | 0.241888 | 0.526355 | 0.638106 | 0.001410 | 0.001272 | 0.001124 |
| make_unfused.test | RUN | 0.185668 | 0.415930 | 0.520164 | 0.001380 | 0.001208 | 0.001126 |
| invoke.test | RUN | 0.469317 | 1.523247 | 1.776484 | 0.001444 | 0.001258 | 0.001147 |
| invoke_function_object.test | RUN | 0.235860 | 0.548774 | 0.677732 | 0.001370 | 0.001164 | 0.001288 |
| invoke_procedure.test | RUN | 0.377913 | 1.142077 | 1.349032 | 0.001313 | 0.001209 | 0.001108 |
| swap.test | RUN | 0.284008 | 0.680242 | 0.842524 | 0.001426 | 0.001328 | 0.001271 |
| is_sequence.test | COMPILE | 0.046591 | 0.097757 | 0.107478 | — | — | — |
| is_view.test | COMPILE | 0.047308 | 0.097784 | 0.107162 | — | — | — |
| pair_deque.test | COMPILE | 0.100330 | 0.218539 | 0.277400 | — | — | — |
| pair_list.test | COMPILE | 0.100577 | 0.218415 | 0.255948 | — | — | — |
| pair_map.test | COMPILE | 0.103067 | 0.223632 | 0.257867 | — | — | — |
| pair_set.test | COMPILE | 0.105813 | 0.220518 | 0.260181 | — | — | — |
| pair_vector.test | COMPILE | 0.101700 | 0.217837 | 0.259380 | — | — | — |
| pair_nest.test | COMPILE | 0.040632 | 0.085291 | 0.098112 | — | — | — |
| index_sequence.test | COMPILE | 0.035565 | 0.062084 | 0.071555 | — | — | — |
| and.test | COMPILE | 0.026395 | 0.045395 | 0.056628 | — | — | — |
| tag_of.test | COMPILE | 0.046947 | 0.093075 | 0.100510 | — | — | — |
| unused.test | COMPILE | 0.024968 | 0.058051 | 0.059904 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.045775 | 0.064583 | 0.071650 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.032802 | 0.084134 | 0.087944 | — | — | — |
| quick.test | RUN | 0.134315 | 0.316948 | 0.355465 | 0.000484 | 0.000809 | 0.000865 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.003×, 1.001× | 1.005× |
| clang | 1.007× | 1.006×, 1.009× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000812s | 0.000824s | 0.000824s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000798s | 0.000798s | 0.000824s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000808s | 0.000801s | 0.000820s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000823s | 0.000815s | 0.000825s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000822s | 0.000801s | 0.000830s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000814s | 0.000831s | 0.000802s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000817s | 0.000793s | 0.000816s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000799s | 0.000835s | 0.000843s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000814s | 0.000817s | 0.000849s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000815s | 0.000795s | 0.000815s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000818s | 0.000816s | 0.000856s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000816s | 0.000823s | 0.000824s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000825s | 0.000810s | 0.000808s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000849s | 0.000826s | 0.000824s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000856s | 0.000849s | 0.000831s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000798s | 0.000820s | 0.000811s | byte equality observed |
| adapt_struct.test | 10 | 0.000820s | 0.000847s | 0.000818s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000822s | 0.000803s | 0.000802s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000832s | 0.000828s | 0.000814s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000830s | 0.000829s | 0.000855s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000824s | 0.000834s | 0.000854s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000829s | 0.000820s | 0.000848s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000841s | 0.000846s | 0.000846s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000823s | 0.000839s | 0.000843s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000804s | 0.000809s | 0.000845s | byte equality observed |
| all.test | 10 | 0.000813s | 0.000814s | 0.000810s | byte equality observed |
| any.test | 10 | 0.000824s | 0.000776s | 0.000810s | byte equality observed |
| array.test | 5 | 0.000820s | 0.000778s | 0.000827s | byte equality observed |
| as_deque.test | 10 | 0.000821s | 0.000825s | 0.000828s | byte equality observed |
| as_list.test | 10 | 0.000836s | 0.000830s | 0.000858s | byte equality observed |
| as_map.test | 10 | 0.000820s | 0.000849s | 0.000805s | byte equality observed |
| as_map_assoc.test | 10 | 0.000804s | 0.000811s | 0.000822s | byte equality observed |
| as_set.test | 10 | 0.000843s | 0.000854s | 0.000803s | byte equality observed |
| as_vector.test | 10 | 0.000843s | 0.000870s | 0.000829s | byte equality observed |
| back_extended_deque.test | 10 | 0.000833s | 0.000810s | 0.000829s | byte equality observed |
| boost_array.test | 10 | 0.000823s | 0.000821s | 0.000807s | byte equality observed |
| boost_tuple.test | 10 | 0.000843s | 0.000810s | 0.000848s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000813s | 0.000790s | 0.000837s | byte equality observed |
| clear.test | 10 | 0.000806s | 0.000813s | 0.000830s | byte equality observed |
| cons.test | 10 | 0.000815s | 0.000816s | 0.000852s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000812s | 0.000801s | 0.000817s | byte equality observed |
| convert_deque.test | 10 | 0.000824s | 0.000812s | 0.000804s | byte equality observed |
| convert_list.test | 10 | 0.000803s | 0.000841s | 0.000801s | byte equality observed |
| convert_std_pair.test | 10 | 0.000792s | 0.000844s | 0.000816s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000798s | 0.000822s | 0.000827s | byte equality observed |
| convert_vector.test | 10 | 0.000790s | 0.000824s | 0.000800s | byte equality observed |
| copy.test | 10 | 0.000792s | 0.000792s | 0.000800s | byte equality observed |
| count.test | 10 | 0.000795s | 0.000811s | 0.000814s | byte equality observed |
| count_if.test | 10 | 0.000784s | 0.000806s | 0.000811s | byte equality observed |
| deduce_sequence.test | 10 | 0.000776s | 0.000785s | 0.000784s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000806s | 0.000825s | 0.000799s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000818s | 0.000830s | 0.000785s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000801s | 0.000777s | 0.000816s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000805s | 0.000796s | 0.000828s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000809s | 0.000795s | 0.000840s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000809s | 0.000797s | 0.000829s | byte equality observed |
| define_struct.test | 10 | 0.000814s | 0.000796s | 0.000828s | byte equality observed |
| define_struct_empty.test | 10 | 0.000835s | 0.000810s | 0.000832s | byte equality observed |
| define_struct_inline.test | 10 | 0.000817s | 0.000815s | 0.000808s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000826s | 0.000798s | 0.000827s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000800s | 0.000796s | 0.000837s | byte equality observed |
| define_struct_move.test | 10 | 0.000785s | 0.000790s | 0.000816s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000809s | 0.000789s | 0.000790s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000815s | 0.000809s | 0.000848s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000814s | 0.000797s | 0.000841s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000815s | 0.000793s | 0.000825s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000797s | 0.000793s | 0.000797s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000775s | 0.000793s | 0.000836s | byte equality observed |
| deque_comparison.test | 10 | 0.000786s | 0.000800s | 0.000826s | byte equality observed |
| deque_construction.test | 10 | 0.000782s | 0.000823s | 0.000812s | byte equality observed |
| deque_copy.test | 10 | 0.000791s | 0.000821s | 0.000785s | byte equality observed |
| deque_hash.test | 10 | 0.000808s | 0.000795s | 0.000806s | byte equality observed |
| deque_iterator.test | 10 | 0.000817s | 0.000803s | 0.000812s | byte equality observed |
| deque_make.test | 10 | 0.000800s | 0.000777s | 0.000811s | byte equality observed |
| deque_misc.test | 10 | 0.000804s | 0.000797s | 0.000774s | byte equality observed |
| deque_move.test | 10 | 0.000825s | 0.000796s | 0.000795s | byte equality observed |
| deque_mutate.test | 10 | 0.000814s | 0.000772s | 0.000815s | byte equality observed |
| deque_nest.test | 10 | 0.000818s | 0.000789s | 0.000820s | byte equality observed |
| deque_tie.test | 10 | 0.000785s | 0.000789s | 0.000799s | byte equality observed |
| deque_value_at.test | 10 | 0.000809s | 0.000796s | 0.000783s | byte equality observed |
| erase.test | 10 | 0.000834s | 0.000815s | 0.000803s | byte equality observed |
| erase_key.test | 10 | 0.000843s | 0.000804s | 0.000829s | byte equality observed |
| filter.test | 10 | 0.000801s | 0.000822s | 0.000821s | byte equality observed |
| filter_if.test | 10 | 0.000830s | 0.000826s | 0.000797s | byte equality observed |
| filter_view.test | 10 | 0.000848s | 0.000820s | 0.000820s | byte equality observed |
| find.test | 10 | 0.000847s | 0.000835s | 0.000845s | byte equality observed |
| find_if.test | 10 | 0.000835s | 0.000817s | 0.000817s | byte equality observed |
| flatten.test | 10 | 0.000817s | 0.000820s | 0.000810s | byte equality observed |
| flatten_view.test | 10 | 0.000813s | 0.000773s | 0.000817s | byte equality observed |
| fold.test | 10 | 0.000849s | 0.000808s | 0.000828s | byte equality observed |
| for_each.test | 10 | 0.000817s | 0.000845s | 0.000817s | byte equality observed |
| front_extended_deque.test | 10 | 0.000796s | 0.000831s | 0.000815s | byte equality observed |
| fused.test | 10 | 0.000787s | 0.000783s | 0.000814s | byte equality observed |
| fused_function_object.test | 10 | 0.000806s | 0.000789s | 0.000794s | byte equality observed |
| fused_procedure.test | 10 | 0.000814s | 0.000811s | 0.000780s | byte equality observed |
| github-176.test | 10 | 0.000798s | 0.000814s | 0.000804s | byte equality observed |
| hash.test | 10 | 0.000801s | 0.000813s | 0.000823s | byte equality observed |
| identity_view.test | 10 | 0.000815s | 0.000827s | 0.000819s | byte equality observed |
| insert.test | 10 | 0.000816s | 0.000808s | 0.000851s | byte equality observed |
| insert_range.test | 10 | 0.000830s | 0.000821s | 0.000836s | byte equality observed |
| invoke.test | 10 | 0.000822s | 0.000803s | 0.000788s | byte equality observed |
| invoke_function_object.test | 10 | 0.000804s | 0.000786s | 0.000793s | byte equality observed |
| invoke_procedure.test | 10 | 0.000813s | 0.000811s | 0.000792s | byte equality observed |
| io.test | 10 | 0.000890s | 0.000877s | 0.000885s | byte equality observed |
| iter_fold.test | 10 | 0.000797s | 0.000813s | 0.000774s | byte equality observed |
| iterator_range.test | 10 | 0.000810s | 0.000828s | 0.000818s | byte equality observed |
| join.test | 10 | 0.000808s | 0.000780s | 0.000793s | byte equality observed |
| joint_view.test | 10 | 0.000814s | 0.000820s | 0.000807s | byte equality observed |
| list_comparison.test | 10 | 0.000781s | 0.000785s | 0.000829s | byte equality observed |
| list_construction.test | 10 | 0.000802s | 0.000787s | 0.000805s | byte equality observed |
| list_copy.test | 10 | 0.000815s | 0.000807s | 0.000824s | byte equality observed |
| list_hash.test | 10 | 0.000794s | 0.000810s | 0.000837s | byte equality observed |
| list_iterator.test | 10 | 0.000822s | 0.000794s | 0.000799s | byte equality observed |
| list_make.test | 10 | 0.000835s | 0.000816s | 0.000806s | byte equality observed |
| list_misc.test | 10 | 0.000807s | 0.000806s | 0.000808s | byte equality observed |
| list_mutate.test | 10 | 0.000814s | 0.000826s | 0.000822s | byte equality observed |
| list_nest.test | 10 | 0.000769s | 0.000837s | 0.000794s | byte equality observed |
| list_tie.test | 10 | 0.000778s | 0.000822s | 0.000833s | byte equality observed |
| list_value_at.test | 10 | 0.000786s | 0.000797s | 0.000812s | byte equality observed |
| make_fused.test | 10 | 0.000798s | 0.000790s | 0.000786s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000806s | 0.000810s | 0.000798s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000790s | 0.000800s | 0.000815s | byte equality observed |
| make_list.test | 10 | 0.000794s | 0.000808s | 0.000822s | byte equality observed |
| make_unfused.test | 10 | 0.000809s | 0.000792s | 0.000842s | byte equality observed |
| make_vector.test | 10 | 0.000815s | 0.000779s | 0.000823s | byte equality observed |
| map.test | 10 | 0.000832s | 0.000809s | 0.000831s | byte equality observed |
| map_comparison.test | 10 | 0.000799s | 0.000795s | 0.000827s | byte equality observed |
| map_construction.test | 10 | 0.000781s | 0.000827s | 0.000819s | byte equality observed |
| map_copy.test | 10 | 0.000785s | 0.000821s | 0.000835s | byte equality observed |
| map_misc.test | 10 | 0.000793s | 0.000809s | 0.000805s | byte equality observed |
| map_move.test | 10 | 0.000831s | 0.000780s | 0.000797s | byte equality observed |
| map_mutate.test | 10 | 0.000802s | 0.000780s | 0.000825s | byte equality observed |
| map_tie.test | 10 | 0.000788s | 0.000792s | 0.000821s | byte equality observed |
| move.test | 10 | 0.000796s | 0.000810s | 0.000817s | byte equality observed |
| nil.test | 10 | 0.000788s | 0.000784s | 0.000800s | byte equality observed |
| none.test | 10 | 0.000783s | 0.000786s | 0.000810s | byte equality observed |
| nview.test | 10 | 0.000800s | 0.000797s | 0.000806s | byte equality observed |
| pop_back.test | 10 | 0.000818s | 0.000808s | 0.000834s | byte equality observed |
| pop_front.test | 10 | 0.000816s | 0.000801s | 0.000828s | byte equality observed |
| push_back.test | 10 | 0.000832s | 0.000846s | 0.000821s | byte equality observed |
| push_front.test | 10 | 0.000820s | 0.000823s | 0.000830s | byte equality observed |
| quick.test | 10 | 0.000370s | 0.000779s | 0.000783s | byte equality observed |
| ref_vector.test | 10 | 0.000804s | 0.000785s | 0.000802s | byte equality observed |
| remove.test | 10 | 0.000820s | 0.000806s | 0.000818s | byte equality observed |
| remove_if.test | 10 | 0.000827s | 0.000809s | 0.000835s | byte equality observed |
| repetitive_view.test | 10 | 0.000792s | 0.000790s | 0.000811s | byte equality observed |
| replace.test | 10 | 0.000817s | 0.000805s | 0.000821s | byte equality observed |
| replace_if.test | 10 | 0.000857s | 0.000812s | 0.000810s | byte equality observed |
| reverse.test | 10 | 0.000854s | 0.000824s | 0.000827s | byte equality observed |
| reverse_fold.test | 10 | 0.000839s | 0.000779s | 0.000829s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000824s | 0.000815s | 0.000819s | byte equality observed |
| reverse_view.test | 10 | 0.000838s | 0.000813s | 0.000839s | byte equality observed |
| segmented_find.test | 10 | 0.000781s | 0.000803s | 0.000838s | byte equality observed |
| segmented_find_if.test | 10 | 0.000784s | 0.000771s | 0.000809s | byte equality observed |
| segmented_fold.test | 10 | 0.000813s | 0.000830s | 0.000816s | byte equality observed |
| segmented_for_each.test | 10 | 0.000817s | 0.000843s | 0.000812s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000855s | 0.000865s | 0.000812s | byte equality observed |
| set.test | 10 | 0.000823s | 0.000860s | 0.000785s | byte equality observed |
| single_view.test | 10 | 0.000813s | 0.000820s | 0.000815s | byte equality observed |
| std_array.test | 10 | 0.000820s | 0.000823s | 0.000830s | byte equality observed |
| std_pair.test | 10 | 0.000834s | 0.000817s | 0.000861s | byte equality observed |
| std_tuple.test | 10 | 0.000819s | 0.000816s | 0.000791s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000798s | 0.000800s | 0.000815s | byte equality observed |
| swap.test | 10 | 0.000775s | 0.000825s | 0.000803s | byte equality observed |
| transform.test | 10 | 0.000818s | 0.000847s | 0.000825s | byte equality observed |
| transform_view.test | 10 | 0.000843s | 0.000861s | 0.000827s | byte equality observed |
| tuple_comparison.test | 10 | 0.000807s | 0.000811s | 0.000829s | byte equality observed |
| tuple_construction.test | 10 | 0.000795s | 0.000822s | 0.000808s | byte equality observed |
| tuple_conversion.test | 10 | 0.000786s | 0.000805s | 0.000836s | byte equality observed |
| tuple_copy.test | 10 | 0.000783s | 0.000819s | 0.000827s | byte equality observed |
| tuple_element.test | 10 | 0.000778s | 0.000812s | 0.000820s | byte equality observed |
| tuple_hash.test | 10 | 0.000786s | 0.000819s | 0.000846s | byte equality observed |
| tuple_make.test | 10 | 0.000791s | 0.000777s | 0.000843s | byte equality observed |
| tuple_misc.test | 10 | 0.000809s | 0.000803s | 0.000827s | byte equality observed |
| tuple_mutate.test | 10 | 0.000833s | 0.000809s | 0.000815s | byte equality observed |
| tuple_nest.test | 10 | 0.000832s | 0.000828s | 0.000816s | byte equality observed |
| tuple_tie.test | 10 | 0.000806s | 0.000802s | 0.000817s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000806s | 0.000795s | 0.000836s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000806s | 0.000812s | 0.000841s | byte equality observed |
| unfused.test | 10 | 0.000807s | 0.000770s | 0.000819s | byte equality observed |
| unfused_typed.test | 10 | 0.000814s | 0.000759s | 0.000819s | byte equality observed |
| vector_comparison.test | 10 | 0.000821s | 0.000783s | 0.000785s | byte equality observed |
| vector_construction.test | 10 | 0.000824s | 0.000794s | 0.000801s | byte equality observed |
| vector_conversion.test | 10 | 0.000804s | 0.000776s | 0.000797s | byte equality observed |
| vector_copy.test | 10 | 0.000798s | 0.000785s | 0.000816s | byte equality observed |
| vector_hash.test | 10 | 0.000790s | 0.000824s | 0.000827s | byte equality observed |
| vector_iterator.test | 10 | 0.000831s | 0.000815s | 0.000793s | byte equality observed |
| vector_make.test | 10 | 0.000834s | 0.000826s | 0.000813s | byte equality observed |
| vector_misc.test | 10 | 0.000798s | 0.000807s | 0.000803s | byte equality observed |
| vector_move.test | 10 | 0.000804s | 0.000829s | 0.000832s | byte equality observed |
| vector_mutate.test | 10 | 0.000789s | 0.000790s | 0.000782s | byte equality observed |
| vector_n.test | 10 | 0.000804s | 0.000840s | 0.000824s | byte equality observed |
| vector_nest.test | 10 | 0.000800s | 0.000822s | 0.000777s | byte equality observed |
| vector_tie.test | 10 | 0.000791s | 0.000811s | 0.000824s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000800s | 0.000804s | 0.000813s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000809s | 0.000814s | 0.000806s | byte equality observed |
| vector_value_at.test | 10 | 0.000813s | 0.000797s | 0.000804s | byte equality observed |
| zip.test | 10 | 0.000826s | 0.000817s | 0.000786s | byte equality observed |
| zip2.test | 10 | 0.000812s | 0.000761s | 0.000790s | byte equality observed |
| zip_ignore.test | 10 | 0.000813s | 0.000782s | 0.000788s | byte equality observed |
| zip_view.test | 10 | 0.000818s | 0.000777s | 0.000793s | byte equality observed |
| zip_view2.test | 10 | 0.000805s | 0.000798s | 0.000813s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000789s | 0.000780s | 0.000789s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
