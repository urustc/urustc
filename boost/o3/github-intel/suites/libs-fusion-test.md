# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.282000 | 0.614385 | 0.785910 | 0.001133 | 0.001086 | 0.001001 |
| any.test | RUN | 0.273540 | 0.580300 | 0.763524 | 0.001163 | 0.001156 | 0.001038 |
| clear.test | RUN | 0.198640 | 0.548045 | 0.639682 | 0.001089 | 0.001402 | 0.001293 |
| copy.test | RUN | 0.166218 | 0.412886 | 0.500112 | 0.001136 | 0.001238 | 0.001161 |
| count.test | RUN | 0.183638 | 0.450075 | 0.556453 | 0.001190 | 0.001194 | 0.001080 |
| count_if.test | RUN | 0.175604 | 0.420735 | 0.506369 | 0.001197 | 0.001157 | 0.001117 |
| erase.test | RUN | 0.260327 | 0.748148 | 0.839481 | 0.001099 | 0.001202 | 0.001090 |
| erase_key.test | RUN | 0.251836 | 0.742730 | 0.786153 | 0.001184 | 0.001205 | 0.001173 |
| filter.test | RUN | 0.217593 | 0.621018 | 0.719542 | 0.001336 | 0.001262 | 0.001118 |
| filter_if.test | RUN | 0.248212 | 0.733992 | 0.848052 | 0.001095 | 0.001279 | 0.001122 |
| find.test | RUN | 0.209782 | 0.508631 | 0.638569 | 0.001174 | 0.001194 | 0.001119 |
| find_if.test | RUN | 0.200054 | 0.458150 | 0.578432 | 0.001213 | 0.001188 | 0.001097 |
| fold.test | RUN | 0.223079 | 0.572591 | 0.718987 | 0.001274 | 0.001220 | 0.001107 |
| for_each.test | RUN | 0.193852 | 0.520238 | 0.622836 | 0.001323 | 0.001229 | 0.001105 |
| insert.test | RUN | 0.299123 | 0.930172 | 1.015130 | 0.001318 | 0.001366 | 0.001200 |
| insert_range.test | RUN | 0.300693 | 0.926269 | 1.020365 | 0.001234 | 0.001191 | 0.001114 |
| iter_fold.test | RUN | 0.334480 | 0.865758 | 1.197756 | 0.001303 | 0.001355 | 0.001116 |
| move.test | RUN | 0.173695 | 0.413152 | 0.522037 | 0.001185 | 0.001043 | 0.001049 |
| none.test | RUN | 0.272680 | 0.598749 | 0.774301 | 0.001214 | 0.001211 | 0.001055 |
| pop_back.test | RUN | 0.280448 | 0.814890 | 0.887517 | 0.001178 | 0.001121 | 0.001121 |
| pop_front.test | RUN | 0.226882 | 0.663329 | 0.724698 | 0.001117 | 0.001297 | 0.001089 |
| push_back.test | RUN | 0.287870 | 0.951863 | 0.985297 | 0.001253 | 0.001410 | 0.001116 |
| push_front.test | RUN | 0.259797 | 0.782635 | 0.827340 | 0.001188 | 0.001375 | 0.001074 |
| remove.test | RUN | 0.284408 | 0.869881 | 0.999338 | 0.001249 | 0.001235 | 0.001043 |
| remove_if.test | RUN | 0.248313 | 0.742317 | 0.841495 | 0.001179 | 0.001348 | 0.001108 |
| replace.test | RUN | 0.245785 | 0.734442 | 0.798275 | 0.001217 | 0.001229 | 0.001085 |
| replace_if.test | RUN | 0.240851 | 0.726130 | 0.779310 | 0.001364 | 0.001419 | 0.001055 |
| reverse_fold.test | RUN | 0.363238 | 0.977583 | 1.304498 | 0.001100 | 0.001374 | 0.001124 |
| reverse_iter_fold.test | RUN | 0.367923 | 1.014853 | 1.362528 | 0.001197 | 0.001215 | 0.001036 |
| reverse.test | RUN | 0.240963 | 0.745074 | 0.799656 | 0.001118 | 0.001203 | 0.001087 |
| segmented_for_each.test | RUN | 0.402799 | 1.365832 | 1.615128 | 0.001279 | 0.001200 | 0.001067 |
| segmented_find.test | RUN | 0.248394 | 0.720851 | 0.882636 | 0.001143 | 0.001286 | 0.001204 |
| segmented_find_if.test | RUN | 0.250290 | 0.738732 | 0.908029 | 0.000831 | 0.001202 | 0.001043 |
| segmented_fold.test | RUN | 0.313914 | 0.954563 | 1.140847 | 0.001145 | 0.001393 | 0.001074 |
| transform.test | RUN | 0.253241 | 0.768460 | 0.842049 | 0.001329 | 0.001137 | 0.001144 |
| join.test | RUN | 0.184596 | 0.475297 | 0.594684 | 0.001278 | 0.001122 | 0.001130 |
| zip.test | RUN | 0.314969 | 0.863120 | 1.112250 | 0.001079 | 0.001377 | 0.001134 |
| zip2.test | RUN | 0.315221 | 0.843811 | 1.058919 | 0.001255 | 0.001193 | 0.001116 |
| zip_ignore.test | RUN | 0.243496 | 0.577841 | 0.723382 | 0.001152 | 0.001269 | 0.001007 |
| flatten.test | RUN | 0.220902 | 0.653903 | 0.732300 | 0.001211 | 0.001275 | 0.001018 |
| ticket-5490.test | COMPILE | 0.119838 | 0.278226 | 0.338134 | — | — | — |
| as_deque.test | RUN | 0.228156 | 0.608060 | 0.760277 | 0.001311 | 0.001143 | 0.001025 |
| as_list.test | RUN | 0.262358 | 0.767648 | 0.828025 | 0.001212 | 0.001196 | 0.001045 |
| as_map.test | RUN | 0.262005 | 0.743208 | 0.835450 | 0.001293 | 0.001089 | 0.001065 |
| as_map_assoc.test | RUN | 0.250400 | 0.696876 | 0.781582 | 0.001193 | 0.001321 | 0.001066 |
| as_set.test | RUN | 0.289219 | 0.867833 | 0.982375 | 0.001301 | 0.001179 | 0.000978 |
| as_vector.test | RUN | 0.256174 | 0.772978 | 0.848865 | 0.001218 | 0.001202 | 0.001078 |
| boost_tuple.test | RUN | 0.271832 | 0.762100 | 0.858488 | 0.001223 | 0.001185 | 0.001043 |
| boost_tuple_iterator.test | RUN | 0.176051 | 0.448759 | 0.504019 | 0.001165 | 0.001333 | 0.001149 |
| cons.test | RUN | 0.323885 | 0.868390 | 0.993298 | 0.001142 | 0.001144 | 0.001008 |
| convert_boost_tuple.test | RUN | 0.200656 | 0.668408 | 0.662248 | 0.001308 | 0.001052 | 0.000997 |
| convert_deque.test | RUN | 0.209992 | 0.658898 | 0.657734 | 0.001203 | 0.001184 | 0.000979 |
| convert_list.test | RUN | 0.209921 | 0.673887 | 0.668869 | 0.001166 | 0.001082 | 0.000974 |
| convert_std_pair.test | RUN | 0.212830 | 0.674063 | 0.672872 | 0.001279 | 0.001318 | 0.001046 |
| convert_std_tuple.test | RUN | 0.204220 | 0.656436 | 0.658886 | 0.001014 | 0.001087 | 0.001116 |
| convert_vector.test | RUN | 0.204639 | 0.656944 | 0.668261 | 0.001301 | 0.000823 | 0.001036 |
| filter_view.test | RUN | 0.250369 | 0.685322 | 0.781372 | 0.001233 | 0.001206 | 0.001072 |
| hash.test | RUN | 0.243330 | 0.626545 | 0.746294 | 0.001319 | 0.001172 | 0.001150 |
| io.test | RUN | 0.276133 | 0.890534 | 0.915681 | 0.001168 | 0.001488 | 0.001248 |
| iterator_range.test | RUN | 0.239072 | 0.669674 | 0.731275 | 0.001226 | 0.001208 | 0.001109 |
| joint_view.test | RUN | 0.323331 | 1.110553 | 1.122317 | 0.001139 | 0.001240 | 0.001175 |
| list_comparison.test | RUN | 0.182425 | 0.460463 | 0.531977 | 0.001108 | 0.001258 | 0.001014 |
| list_construction.test | RUN | 0.171144 | 0.444602 | 0.528465 | 0.001126 | 0.001175 | 0.000986 |
| list_copy.test | RUN | 0.267853 | 0.812704 | 0.923346 | 0.001101 | 0.001106 | 0.001102 |
| list_iterator.test | RUN | 0.173658 | 0.449797 | 0.495046 | 0.001177 | 0.001306 | 0.001137 |
| list_hash.test | RUN | 0.239139 | 0.914565 | 0.767594 | 0.001224 | 0.001105 | 0.001018 |
| list_make.test | RUN | 0.188453 | 0.490565 | 0.559955 | 0.001131 | 0.001142 | 0.001060 |
| list_misc.test | RUN | 0.240388 | 0.585935 | 0.691607 | 0.001171 | 0.001302 | 0.001092 |
| list_mutate.test | RUN | 0.164002 | 0.382124 | 0.466339 | 0.001125 | 0.001054 | 0.001036 |
| list_nest.test | RUN | 0.323938 | 1.115659 | 1.294647 | 0.001136 | 0.001130 | 0.000988 |
| list_tie.test | RUN | 0.174288 | 0.442287 | 0.512715 | 0.001314 | 0.001179 | 0.001087 |
| list_value_at.test | RUN | 0.170278 | 0.415190 | 0.489604 | 0.001107 | 0.001185 | 0.001011 |
| deque_comparison.test | RUN | 0.179040 | 0.459514 | 0.561483 | 0.000994 | 0.001334 | 0.001096 |
| deque_construction.test | RUN | 0.178847 | 0.434741 | 0.525661 | 0.001296 | 0.001217 | 0.001037 |
| deque_copy.test | RUN | 0.252844 | 0.760320 | 0.857957 | 0.001179 | 0.001122 | 0.001039 |
| deque_iterator.test | RUN | 0.176129 | 0.463766 | 0.515040 | 0.001167 | 0.001252 | 0.001041 |
| deque_hash.test | RUN | 0.240414 | 0.897215 | 0.750306 | 0.001010 | 0.001257 | 0.001114 |
| deque_is_constructible.test | COMPILE | 0.093394 | 0.200077 | 0.237620 | — | — | — |
| deque_make.test | RUN | 0.181356 | 0.477683 | 0.551068 | 0.001463 | 0.001041 | 0.001075 |
| deque_misc.test | RUN | 0.229787 | 0.573554 | 0.674151 | 0.001091 | 0.001193 | 0.001076 |
| deque_move.test | RUN | 0.183058 | 0.483500 | 0.540836 | 0.000755 | 0.001119 | 0.001113 |
| deque_mutate.test | RUN | 0.161949 | 0.384683 | 0.460249 | 0.001186 | 0.001196 | 0.001077 |
| deque_nest.test | RUN | 0.476555 | 1.809683 | 2.056665 | 0.001095 | 0.001188 | 0.001017 |
| deque_tie.test | RUN | 0.166557 | 0.408205 | 0.488108 | 0.001176 | 0.001208 | 0.001093 |
| deque_value_at.test | RUN | 0.165558 | 0.416410 | 0.478850 | 0.001202 | 0.001168 | 0.001018 |
| front_extended_deque.test | RUN | 0.241774 | 0.578326 | 0.723375 | 0.001156 | 0.001520 | 0.001101 |
| back_extended_deque.test | RUN | 0.240874 | 0.593006 | 0.728260 | 0.001106 | 0.001129 | 0.001077 |
| make_list.test | RUN | 0.192114 | 0.495039 | 0.572475 | 0.001137 | 0.001148 | 0.001158 |
| make_vector.test | RUN | 0.180912 | 0.487373 | 0.543435 | 0.001009 | 0.001144 | 0.001016 |
| map.test | RUN | 0.269803 | 0.747797 | 0.811751 | 0.001280 | 0.001218 | 0.001071 |
| map_comparison.test | RUN | 0.182872 | 0.473597 | 0.549049 | 0.001103 | 0.001340 | 0.001090 |
| map_construction.test | RUN | 0.178833 | 0.453210 | 0.528429 | 0.001168 | 0.001233 | 0.001004 |
| map_copy.test | RUN | 0.212857 | 0.587183 | 0.659860 | 0.001103 | 0.001400 | 0.000991 |
| map_misc.test | RUN | 0.227598 | 0.582461 | 0.672910 | 0.001249 | 0.001203 | 0.001049 |
| map_move.test | RUN | 0.182840 | 0.497027 | 0.541755 | 0.001287 | 0.001328 | 0.001051 |
| map_mutate.test | RUN | 0.162865 | 0.390399 | 0.462758 | 0.001259 | 0.001173 | 0.000960 |
| map_tie.test | RUN | 0.166067 | 0.384907 | 0.475535 | 0.000852 | 0.001176 | 0.001006 |
| nil.test | RUN | 0.111919 | 0.274120 | 0.334574 | 0.001232 | 0.001185 | 0.001105 |
| nview.test | RUN | 0.224821 | 0.570485 | 0.696595 | 0.001104 | 0.001318 | 0.001000 |
| reverse_view.test | RUN | 0.321575 | 0.960202 | 1.028183 | 0.001161 | 0.001107 | 0.001038 |
| segmented_iterator_range.test | RUN | 0.344932 | 1.123141 | 1.275878 | 0.001120 | 0.001144 | 0.001022 |
| set.test | RUN | 0.226986 | 0.652402 | 0.726076 | 0.001218 | 0.001175 | 0.001042 |
| single_view.test | RUN | 0.208488 | 0.598538 | 0.669834 | 0.001070 | 0.001374 | 0.001000 |
| std_pair.test | RUN | 0.260318 | 0.751007 | 0.830005 | 0.001184 | 0.001147 | 0.001043 |
| boost_array.test | RUN | 0.211049 | 0.528157 | 0.632969 | 0.001092 | 0.001149 | 0.001074 |
| array.test | RUN | 0.216164 | 0.510463 | 0.616593 | 0.001108 | 0.001420 | 0.001057 |
| std_array.test | RUN | 0.213525 | 0.517932 | 0.607148 | 0.001112 | 0.001218 | 0.001014 |
| tuple_comparison.test | RUN | 0.189046 | 0.486145 | 0.572536 | 0.001151 | 0.001392 | 0.001064 |
| tuple_construction.test | RUN | 0.194373 | 0.491316 | 0.569107 | 0.001094 | 0.001128 | 0.001152 |
| tuple_conversion.test | RUN | 0.405289 | 1.510197 | 1.893017 | 0.001139 | 0.001364 | 0.001131 |
| tuple_copy.test | RUN | 0.281158 | 0.873945 | 1.001877 | 0.001077 | 0.001195 | 0.001024 |
| tuple_element.test | RUN | 0.176333 | 0.424279 | 0.536778 | 0.000810 | 0.001218 | 0.001096 |
| tuple_make.test | RUN | 0.192557 | 0.502803 | 0.597374 | 0.001015 | 0.001181 | 0.001111 |
| tuple_misc.test | RUN | 0.247844 | 0.608627 | 0.733319 | 0.001224 | 0.001236 | 0.001032 |
| tuple_mutate.test | RUN | 0.173379 | 0.411666 | 0.546257 | 0.001256 | 0.000848 | 0.001193 |
| tuple_nest.test | RUN | 0.679418 | 3.152421 | 3.572199 | 0.001330 | 0.001192 | 0.001066 |
| tuple_hash.test | RUN | 0.255553 | 0.906286 | 0.751257 | 0.001191 | 0.001150 | 0.001101 |
| tuple_tie.test | RUN | 0.184386 | 0.454422 | 0.557921 | 0.001346 | 0.001080 | 0.001172 |
| tuple_traits__maybe_variadic.test | RUN | 0.197565 | 0.567835 | 0.585106 | 0.001283 | 0.001099 | 0.001078 |
| tuple_traits__no_variadic.test | RUN | 0.222748 | 0.569003 | 0.621955 | 0.001156 | 0.001193 | 0.001234 |
| transform_view.test | RUN | 0.302782 | 0.938502 | 1.025851 | 0.001556 | 0.001305 | 0.001192 |
| identity_view.test | RUN | 0.288562 | 0.888587 | 0.995449 | 0.001088 | 0.001229 | 0.001143 |
| vector_comparison.test | RUN | 0.181655 | 0.466619 | 0.546838 | 0.001278 | 0.001314 | 0.001061 |
| vector_construction.test | RUN | 0.178474 | 0.437880 | 0.525562 | 0.001068 | 0.001265 | 0.001095 |
| vector_conversion.test | RUN | 0.480927 | 2.024273 | 2.477631 | 0.001371 | 0.001243 | 0.001099 |
| vector_copy.test | RUN | 0.262759 | 0.861508 | 0.979805 | 0.001109 | 0.001306 | 0.001131 |
| vector_iterator.test | RUN | 0.173044 | 0.467068 | 0.542719 | 0.001271 | 0.001216 | 0.001003 |
| vector_make.test | RUN | 0.186055 | 0.489834 | 0.565080 | 0.001259 | 0.001283 | 0.001057 |
| vector_misc.test | RUN | 0.234353 | 0.585575 | 0.680825 | 0.001032 | 0.001072 | 0.001068 |
| vector_move.test | RUN | 0.185970 | 0.490894 | 0.537057 | 0.001212 | 0.001307 | 0.001053 |
| vector_mutate.test | RUN | 0.163396 | 0.393043 | 0.512532 | 0.001230 | 0.001057 | 0.001055 |
| vector_n.test | RUN | 0.202371 | 0.502816 | 0.633499 | 0.001283 | 0.001262 | 0.001121 |
| vector_nest.test | RUN | 0.710232 | 3.265992 | 3.603632 | 0.001221 | 0.001178 | 0.001011 |
| vector_hash.test | RUN | 0.243670 | 0.885820 | 0.737684 | 0.001267 | 0.001267 | 0.001061 |
| vector_tie.test | RUN | 0.172056 | 0.436405 | 0.517599 | 0.001239 | 0.001157 | 0.001064 |
| vector_traits__maybe_variadic.test | RUN | 0.185295 | 0.532541 | 0.550944 | 0.001076 | 0.001229 | 0.001043 |
| vector_traits__no_variadic.test | RUN | 0.201366 | 0.534434 | 0.562048 | 0.001249 | 0.001233 | 0.001082 |
| vector_value_at.test | RUN | 0.168111 | 0.388367 | 0.488344 | 0.001123 | 0.001178 | 0.000986 |
| zip_view.test | RUN | 0.329924 | 0.971686 | 1.262512 | 0.001332 | 0.001360 | 0.001021 |
| zip_view2.test | RUN | 0.271636 | 0.755299 | 0.936348 | 0.001154 | 0.001117 | 0.000984 |
| zip_view_ignore.test | RUN | 0.263319 | 0.697466 | 0.848228 | 0.001261 | 0.001158 | 0.001130 |
| repetitive_view.test | RUN | 0.425245 | 1.270946 | 1.594959 | 0.001305 | 0.001219 | 0.001084 |
| deduce_sequence.test | RUN | 0.210763 | 0.539131 | 0.643897 | 0.001115 | 0.001311 | 0.001159 |
| adapt_adt_named.test | RUN | 0.260486 | 0.760562 | 0.854632 | 0.001078 | 0.001207 | 0.001030 |
| adapt_adt_named_empty.test | RUN | 0.225919 | 0.629433 | 0.693277 | 0.001128 | 0.001171 | 0.001057 |
| adapt_adt.test | RUN | 0.298913 | 1.001361 | 0.981814 | 0.001202 | 0.001106 | 0.001107 |
| adapt_adt_empty.test | RUN | 0.218955 | 0.626070 | 0.673374 | 0.001271 | 0.001040 | 0.001057 |
| adapt_assoc_adt_named.test | RUN | 0.290255 | 0.790876 | 0.896312 | 0.001156 | 0.001235 | 0.001171 |
| adapt_assoc_adt_named_empty.test | RUN | 0.225863 | 0.615680 | 0.681190 | 0.001112 | 0.001301 | 0.001238 |
| adapt_assoc_adt.test | RUN | 0.292129 | 0.812262 | 0.937960 | 0.001133 | 0.001151 | 0.001014 |
| adapt_assoc_adt_empty.test | RUN | 0.221633 | 0.607140 | 0.672221 | 0.001184 | 0.001216 | 0.001036 |
| adapt_assoc_struct_named.test | RUN | 0.282119 | 0.789379 | 0.882739 | 0.001107 | 0.001308 | 0.001000 |
| adapt_assoc_struct_named_empty.test | RUN | 0.225807 | 0.624366 | 0.679838 | 0.001154 | 0.001129 | 0.000885 |
| adapt_assoc_struct.test | RUN | 0.254532 | 0.725204 | 0.807811 | 0.001199 | 0.001330 | 0.000911 |
| adapt_assoc_struct_empty.test | RUN | 0.219971 | 0.618297 | 0.676756 | 0.001223 | 0.001325 | 0.001115 |
| adapt_assoc_tpl_adt.test | RUN | 0.303914 | 0.845024 | 0.953399 | 0.001254 | 0.001387 | 0.001079 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.226232 | 0.608303 | 0.673658 | 0.001244 | 0.001329 | 0.001134 |
| adapt_assoc_tpl_struct.test | RUN | 0.251092 | 0.716989 | 0.792096 | 0.001116 | 0.001197 | 0.001063 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.221224 | 0.607626 | 0.685189 | 0.001268 | 0.001206 | 0.001168 |
| adapt_struct_named.test | RUN | 0.251650 | 0.749447 | 0.794528 | 0.001292 | 0.001261 | 0.001121 |
| adapt_struct_named_empty.test | RUN | 0.222512 | 0.607206 | 0.678134 | 0.001148 | 0.001250 | 0.001133 |
| adapt_struct.test | RUN | 0.276476 | 0.846531 | 0.913897 | 0.001106 | 0.001265 | 0.001065 |
| adapt_struct_empty.test | RUN | 0.221774 | 0.611636 | 0.684594 | 0.001374 | 0.001210 | 0.001088 |
| adapt_tpl_adt.test | RUN | 0.285724 | 0.994105 | 0.974524 | 0.001119 | 0.001310 | 0.001129 |
| adapt_tpl_adt_empty.test | RUN | 0.225741 | 0.617645 | 0.673531 | 0.001284 | 0.001254 | 0.001258 |
| adapt_tpl_struct.test | RUN | 0.235231 | 0.691457 | 0.760294 | 0.001312 | 0.001134 | 0.001040 |
| adapt_tpl_struct_empty.test | RUN | 0.222401 | 0.607264 | 0.680024 | 0.001266 | 0.001130 | 0.001050 |
| adt_attribute_proxy.test | RUN | 0.242385 | 0.596037 | 0.716327 | 0.001222 | 0.001315 | 0.001074 |
| define_struct.test | RUN | 0.302238 | 0.842607 | 0.979033 | 0.001179 | 0.001229 | 0.001056 |
| define_struct_empty.test | RUN | 0.261862 | 0.685724 | 0.785551 | 0.001153 | 0.001237 | 0.001122 |
| define_struct_move.test | RUN | 0.163590 | 0.391658 | 0.463740 | 0.001299 | 0.001248 | 0.001216 |
| define_struct_inline.test | RUN | 0.312677 | 1.000982 | 1.099604 | 0.001196 | 0.001174 | 0.001096 |
| define_struct_inline_empty.test | RUN | 0.260163 | 0.691149 | 0.782973 | 0.001270 | 0.001303 | 0.001114 |
| define_struct_inline_move.test | RUN | 0.169528 | 0.391505 | 0.469716 | 0.001166 | 0.001322 | 0.001162 |
| define_assoc_struct.test | RUN | 0.293771 | 0.801827 | 0.913598 | 0.001196 | 0.001354 | 0.001066 |
| define_assoc_struct_empty.test | RUN | 0.266445 | 0.695402 | 0.801094 | 0.001196 | 0.001131 | 0.001111 |
| define_assoc_struct_move.test | RUN | 0.165707 | 0.384951 | 0.463816 | 0.001088 | 0.001274 | 0.001066 |
| define_tpl_struct.test | RUN | 0.290098 | 0.810362 | 0.919299 | 0.001178 | 0.001245 | 0.001077 |
| define_tpl_struct_empty.test | RUN | 0.258172 | 0.695049 | 0.780549 | 0.001352 | 0.001154 | 0.001068 |
| define_tpl_struct_move.test | RUN | 0.170986 | 0.394961 | 0.466435 | 0.001204 | 0.001025 | 0.001061 |
| define_tpl_struct_inline.test | RUN | 0.303271 | 0.942917 | 1.002857 | 0.001399 | 0.001134 | 0.001072 |
| define_tpl_struct_inline_empty.test | RUN | 0.265110 | 0.711826 | 0.783871 | 0.001215 | 0.001413 | 0.001106 |
| define_tpl_struct_inline_move.test | RUN | 0.168059 | 0.382027 | 0.488844 | 0.001202 | 0.001492 | 0.001039 |
| define_assoc_tpl_struct.test | RUN | 0.297015 | 0.808749 | 0.915764 | 0.001139 | 0.001300 | 0.001055 |
| define_assoc_tpl_struct_empty.test | RUN | 0.268576 | 0.696717 | 0.796850 | 0.001200 | 0.001213 | 0.001066 |
| define_assoc_tpl_struct_move.test | RUN | 0.166074 | 0.395785 | 0.466066 | 0.001292 | 0.001193 | 0.001031 |
| std_tuple.test | RUN | 0.176477 | 0.442697 | 0.517461 | 0.001050 | 0.001083 | 0.001118 |
| std_tuple_iterator.test | RUN | 0.164447 | 0.459844 | 0.523044 | 0.001181 | 0.001222 | 0.001016 |
| ref_vector.test | RUN | 0.180016 | 0.461269 | 0.559160 | 0.001154 | 0.001301 | 0.001032 |
| flatten_view.test | RUN | 0.209915 | 0.585461 | 0.664983 | 0.001134 | 0.001243 | 0.001125 |
| github-159.test | COMPILE | 0.093727 | 0.213781 | 0.241900 | — | — | — |
| github-176.test | RUN | 0.195485 | 0.511618 | 0.564603 | 0.001192 | 0.001215 | 0.001066 |
| size.test | COMPILE | 0.161178 | 0.365471 | 0.449572 | — | — | — |
| fused.test | RUN | 0.230064 | 0.549882 | 0.647549 | 0.001155 | 0.001223 | 0.001216 |
| fused_function_object.test | RUN | 0.172184 | 0.413194 | 0.503313 | 0.001230 | 0.001354 | 0.001066 |
| fused_procedure.test | RUN | 0.219959 | 0.529944 | 0.626313 | 0.001107 | 0.001208 | 0.001148 |
| unfused.test | RUN | 0.175914 | 0.424533 | 0.505144 | 0.001160 | 0.001287 | 0.000969 |
| unfused_typed.test | RUN | 0.178203 | 0.470282 | 0.540364 | 0.001292 | 0.001242 | 0.001147 |
| make_fused.test | RUN | 0.231966 | 0.547978 | 0.660633 | 0.001094 | 0.001333 | 0.001006 |
| make_fused_function_object.test | RUN | 0.168383 | 0.424827 | 0.498962 | 0.001219 | 0.001172 | 0.001200 |
| make_fused_procedure.test | RUN | 0.227691 | 0.525785 | 0.629878 | 0.001083 | 0.001173 | 0.001031 |
| make_unfused.test | RUN | 0.170802 | 0.420127 | 0.511878 | 0.001262 | 0.001358 | 0.001121 |
| invoke.test | RUN | 0.446374 | 1.536501 | 1.750961 | 0.001333 | 0.001197 | 0.001027 |
| invoke_function_object.test | RUN | 0.219311 | 0.551514 | 0.653438 | 0.001250 | 0.001247 | 0.001130 |
| invoke_procedure.test | RUN | 0.357267 | 1.157010 | 1.300820 | 0.001203 | 0.001076 | 0.001091 |
| swap.test | RUN | 0.265520 | 0.678619 | 0.845094 | 0.001068 | 0.001344 | 0.001146 |
| is_sequence.test | COMPILE | 0.044871 | 0.097759 | 0.104030 | — | — | — |
| is_view.test | COMPILE | 0.044664 | 0.095061 | 0.104814 | — | — | — |
| pair_deque.test | COMPILE | 0.093683 | 0.217409 | 0.266390 | — | — | — |
| pair_list.test | COMPILE | 0.094058 | 0.218675 | 0.267534 | — | — | — |
| pair_map.test | COMPILE | 0.096961 | 0.223089 | 0.254602 | — | — | — |
| pair_set.test | COMPILE | 0.097201 | 0.226778 | 0.252956 | — | — | — |
| pair_vector.test | COMPILE | 0.094795 | 0.221837 | 0.248059 | — | — | — |
| pair_nest.test | COMPILE | 0.038899 | 0.087611 | 0.096719 | — | — | — |
| index_sequence.test | COMPILE | 0.033083 | 0.062422 | 0.070324 | — | — | — |
| and.test | COMPILE | 0.024718 | 0.046374 | 0.050628 | — | — | — |
| tag_of.test | COMPILE | 0.042479 | 0.094630 | 0.095221 | — | — | — |
| unused.test | COMPILE | 0.022553 | 0.059882 | 0.059366 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.043164 | 0.092620 | 0.086939 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.033211 | 0.087868 | 0.088474 | — | — | — |
| quick.test | RUN | 0.128966 | 0.308157 | 0.319832 | 0.000338 | 0.000959 | 0.000767 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.015× | 1.005×, 1.025× | 0.995× |
| clang | 1.001× | 1.008×, 0.995× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000794s | 0.000807s | 0.000812s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000796s | 0.000812s | 0.000801s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000805s | 0.000823s | 0.000780s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000802s | 0.000816s | 0.000799s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000815s | 0.000824s | 0.000812s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000803s | 0.000771s | 0.000810s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000800s | 0.000820s | 0.000809s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000795s | 0.000811s | 0.000826s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000806s | 0.000811s | 0.000814s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000809s | 0.000812s | 0.000795s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000808s | 0.000807s | 0.000782s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000799s | 0.000807s | 0.000797s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000812s | 0.000787s | 0.000804s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000815s | 0.000811s | 0.000826s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000796s | 0.000818s | 0.000825s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000773s | 0.000823s | 0.000825s | byte equality observed |
| adapt_struct.test | 10 | 0.000801s | 0.000822s | 0.000794s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000798s | 0.000799s | 0.000808s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000813s | 0.000800s | 0.000793s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000779s | 0.000815s | 0.000802s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000791s | 0.000825s | 0.000813s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000772s | 0.000818s | 0.000770s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000797s | 0.000793s | 0.000808s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000794s | 0.000841s | 0.000805s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000784s | 0.000798s | 0.000789s | byte equality observed |
| all.test | 10 | 0.000800s | 0.000797s | 0.000792s | byte equality observed |
| any.test | 10 | 0.000790s | 0.000805s | 0.000815s | byte equality observed |
| array.test | 10 | 0.000785s | 0.000791s | 0.000800s | byte equality observed |
| as_deque.test | 10 | 0.000801s | 0.000779s | 0.000783s | byte equality observed |
| as_list.test | 10 | 0.000815s | 0.000818s | 0.000800s | byte equality observed |
| as_map.test | 10 | 0.000814s | 0.000808s | 0.000812s | byte equality observed |
| as_map_assoc.test | 10 | 0.000794s | 0.000828s | 0.000803s | byte equality observed |
| as_set.test | 10 | 0.000804s | 0.000868s | 0.000827s | byte equality observed |
| as_vector.test | 10 | 0.000818s | 0.000840s | 0.000812s | byte equality observed |
| back_extended_deque.test | 10 | 0.000775s | 0.000811s | 0.000794s | byte equality observed |
| boost_array.test | 10 | 0.000774s | 0.000783s | 0.000794s | byte equality observed |
| boost_tuple.test | 10 | 0.000790s | 0.000796s | 0.000773s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000794s | 0.000784s | 0.000798s | byte equality observed |
| clear.test | 10 | 0.000808s | 0.000819s | 0.000802s | byte equality observed |
| cons.test | 10 | 0.000818s | 0.000841s | 0.000832s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000800s | 0.000823s | 0.000807s | byte equality observed |
| convert_deque.test | 10 | 0.000796s | 0.000776s | 0.000822s | byte equality observed |
| convert_list.test | 10 | 0.000817s | 0.000805s | 0.000808s | byte equality observed |
| convert_std_pair.test | 10 | 0.000791s | 0.000784s | 0.000829s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000780s | 0.000819s | 0.000808s | byte equality observed |
| convert_vector.test | 10 | 0.000793s | 0.000798s | 0.000805s | byte equality observed |
| copy.test | 10 | 0.000789s | 0.000790s | 0.000807s | byte equality observed |
| count.test | 10 | 0.000800s | 0.000805s | 0.000804s | byte equality observed |
| count_if.test | 10 | 0.000784s | 0.000812s | 0.000822s | byte equality observed |
| deduce_sequence.test | 10 | 0.000799s | 0.000795s | 0.000814s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000806s | 0.000813s | 0.000824s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000811s | 0.000823s | 0.000801s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000780s | 0.000780s | 0.000783s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000778s | 0.000800s | 0.000806s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000796s | 0.000834s | 0.000784s | byte equality observed |
| define_assoc_tpl_struct_move.test | 7 | 0.000792s | 0.000811s | 0.000800s | byte equality observed |
| define_struct.test | 10 | 0.000808s | 0.000795s | 0.000794s | byte equality observed |
| define_struct_empty.test | 10 | 0.000834s | 0.000822s | 0.000791s | byte equality observed |
| define_struct_inline.test | 10 | 0.000809s | 0.000819s | 0.000817s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000789s | 0.000832s | 0.000797s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000799s | 0.000810s | 0.000774s | byte equality observed |
| define_struct_move.test | 10 | 0.000787s | 0.000817s | 0.000796s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000794s | 0.000834s | 0.000804s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000780s | 0.000815s | 0.000819s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000815s | 0.000811s | 0.000805s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000809s | 0.000837s | 0.000821s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000787s | 0.000799s | 0.000802s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000803s | 0.000793s | 0.000775s | byte equality observed |
| deque_comparison.test | 10 | 0.000790s | 0.000797s | 0.000791s | byte equality observed |
| deque_construction.test | 10 | 0.000801s | 0.000775s | 0.000773s | byte equality observed |
| deque_copy.test | 10 | 0.000802s | 0.000800s | 0.000788s | byte equality observed |
| deque_hash.test | 10 | 0.000790s | 0.000788s | 0.000778s | byte equality observed |
| deque_iterator.test | 10 | 0.000771s | 0.000780s | 0.000809s | byte equality observed |
| deque_make.test | 10 | 0.000808s | 0.000756s | 0.000779s | byte equality observed |
| deque_misc.test | 10 | 0.000833s | 0.000811s | 0.000803s | byte equality observed |
| deque_move.test | 10 | 0.000802s | 0.000833s | 0.000776s | byte equality observed |
| deque_mutate.test | 10 | 0.000779s | 0.000831s | 0.000776s | byte equality observed |
| deque_nest.test | 10 | 0.000786s | 0.000828s | 0.000804s | byte equality observed |
| deque_tie.test | 10 | 0.000781s | 0.000775s | 0.000820s | byte equality observed |
| deque_value_at.test | 10 | 0.000806s | 0.000798s | 0.000804s | byte equality observed |
| erase.test | 10 | 0.000815s | 0.000825s | 0.000828s | byte equality observed |
| erase_key.test | 10 | 0.000804s | 0.000824s | 0.000817s | byte equality observed |
| filter.test | 10 | 0.000824s | 0.000833s | 0.000781s | byte equality observed |
| filter_if.test | 10 | 0.000802s | 0.000815s | 0.000808s | byte equality observed |
| filter_view.test | 10 | 0.000811s | 0.000846s | 0.000793s | byte equality observed |
| find.test | 10 | 0.000810s | 0.000832s | 0.000805s | byte equality observed |
| find_if.test | 10 | 0.000818s | 0.000813s | 0.000788s | byte equality observed |
| flatten.test | 10 | 0.000786s | 0.000819s | 0.000807s | byte equality observed |
| flatten_view.test | 10 | 0.000790s | 0.000798s | 0.000794s | byte equality observed |
| fold.test | 10 | 0.000803s | 0.000820s | 0.000790s | byte equality observed |
| for_each.test | 10 | 0.000801s | 0.000794s | 0.000821s | byte equality observed |
| front_extended_deque.test | 10 | 0.000775s | 0.000775s | 0.000762s | byte equality observed |
| fused.test | 10 | 0.000786s | 0.000799s | 0.000767s | byte equality observed |
| fused_function_object.test | 10 | 0.000793s | 0.000822s | 0.000791s | byte equality observed |
| fused_procedure.test | 10 | 0.000786s | 0.000826s | 0.000790s | byte equality observed |
| github-176.test | 10 | 0.000802s | 0.000796s | 0.000786s | byte equality observed |
| hash.test | 10 | 0.000782s | 0.000795s | 0.000796s | byte equality observed |
| identity_view.test | 10 | 0.000811s | 0.000817s | 0.000821s | byte equality observed |
| insert.test | 10 | 0.000799s | 0.000825s | 0.000818s | byte equality observed |
| insert_range.test | 10 | 0.000803s | 0.000805s | 0.000829s | byte equality observed |
| invoke.test | 10 | 0.000787s | 0.000803s | 0.000785s | byte equality observed |
| invoke_function_object.test | 10 | 0.000793s | 0.000800s | 0.000799s | byte equality observed |
| invoke_procedure.test | 10 | 0.000787s | 0.000785s | 0.000775s | byte equality observed |
| io.test | 10 | 0.000879s | 0.000882s | 0.000884s | byte equality observed |
| iter_fold.test | 10 | 0.000803s | 0.000783s | 0.000778s | byte equality observed |
| iterator_range.test | 10 | 0.000829s | 0.000800s | 0.000794s | byte equality observed |
| join.test | 10 | 0.000781s | 0.000774s | 0.000804s | byte equality observed |
| joint_view.test | 10 | 0.000828s | 0.000806s | 0.000826s | byte equality observed |
| list_comparison.test | 10 | 0.000795s | 0.000784s | 0.000770s | byte equality observed |
| list_construction.test | 10 | 0.000799s | 0.000784s | 0.000777s | byte equality observed |
| list_copy.test | 10 | 0.000824s | 0.000797s | 0.000790s | byte equality observed |
| list_hash.test | 10 | 0.000821s | 0.000777s | 0.000830s | byte equality observed |
| list_iterator.test | 10 | 0.000792s | 0.000806s | 0.000763s | byte equality observed |
| list_make.test | 10 | 0.000799s | 0.000822s | 0.000785s | byte equality observed |
| list_misc.test | 10 | 0.000793s | 0.000797s | 0.000804s | byte equality observed |
| list_mutate.test | 10 | 0.000790s | 0.000809s | 0.000793s | byte equality observed |
| list_nest.test | 10 | 0.000783s | 0.000799s | 0.000809s | byte equality observed |
| list_tie.test | 10 | 0.000786s | 0.000776s | 0.000769s | byte equality observed |
| list_value_at.test | 10 | 0.000791s | 0.000781s | 0.000773s | byte equality observed |
| make_fused.test | 10 | 0.000800s | 0.000789s | 0.000769s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000805s | 0.000801s | 0.000762s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000782s | 0.000802s | 0.000765s | byte equality observed |
| make_list.test | 10 | 0.000787s | 0.000775s | 0.000783s | byte equality observed |
| make_unfused.test | 10 | 0.000777s | 0.000804s | 0.000779s | byte equality observed |
| make_vector.test | 10 | 0.000785s | 0.000821s | 0.000794s | byte equality observed |
| map.test | 10 | 0.000808s | 0.000835s | 0.000801s | byte equality observed |
| map_comparison.test | 10 | 0.000787s | 0.000771s | 0.000775s | byte equality observed |
| map_construction.test | 10 | 0.000799s | 0.000800s | 0.000771s | byte equality observed |
| map_copy.test | 10 | 0.000784s | 0.000804s | 0.000770s | byte equality observed |
| map_misc.test | 10 | 0.000795s | 0.000789s | 0.000789s | byte equality observed |
| map_move.test | 10 | 0.000792s | 0.000796s | 0.000782s | byte equality observed |
| map_mutate.test | 10 | 0.000792s | 0.000782s | 0.000797s | byte equality observed |
| map_tie.test | 10 | 0.000776s | 0.000781s | 0.000800s | byte equality observed |
| move.test | 10 | 0.000791s | 0.000779s | 0.000792s | byte equality observed |
| nil.test | 10 | 0.000814s | 0.000794s | 0.000812s | byte equality observed |
| none.test | 10 | 0.000806s | 0.000768s | 0.000822s | byte equality observed |
| nview.test | 10 | 0.000797s | 0.000797s | 0.000796s | byte equality observed |
| pop_back.test | 10 | 0.000820s | 0.000824s | 0.000803s | byte equality observed |
| pop_front.test | 10 | 0.000825s | 0.000789s | 0.000780s | byte equality observed |
| push_back.test | 10 | 0.000819s | 0.000815s | 0.000822s | byte equality observed |
| push_front.test | 10 | 0.000798s | 0.000806s | 0.000782s | byte equality observed |
| quick.test | 10 | 0.000362s | 0.000762s | 0.000781s | byte equality observed |
| ref_vector.test | 10 | 0.000800s | 0.000800s | 0.000810s | byte equality observed |
| remove.test | 10 | 0.000811s | 0.000844s | 0.000780s | byte equality observed |
| remove_if.test | 10 | 0.000803s | 0.000836s | 0.000807s | byte equality observed |
| repetitive_view.test | 10 | 0.000771s | 0.000801s | 0.000788s | byte equality observed |
| replace.test | 10 | 0.000800s | 0.000815s | 0.000803s | byte equality observed |
| replace_if.test | 10 | 0.000813s | 0.000823s | 0.000812s | byte equality observed |
| reverse.test | 10 | 0.000821s | 0.000836s | 0.000831s | byte equality observed |
| reverse_fold.test | 10 | 0.000798s | 0.000801s | 0.000780s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000794s | 0.000785s | 0.000805s | byte equality observed |
| reverse_view.test | 10 | 0.000787s | 0.000815s | 0.000805s | byte equality observed |
| segmented_find.test | 10 | 0.000783s | 0.000791s | 0.000785s | byte equality observed |
| segmented_find_if.test | 10 | 0.000780s | 0.000790s | 0.000785s | byte equality observed |
| segmented_fold.test | 10 | 0.000821s | 0.000828s | 0.000806s | byte equality observed |
| segmented_for_each.test | 10 | 0.000814s | 0.000787s | 0.000783s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000809s | 0.000831s | 0.000821s | byte equality observed |
| set.test | 10 | 0.000801s | 0.000820s | 0.000817s | byte equality observed |
| single_view.test | 10 | 0.000805s | 0.000827s | 0.000813s | byte equality observed |
| std_array.test | 10 | 0.000781s | 0.000789s | 0.000813s | byte equality observed |
| std_pair.test | 10 | 0.000784s | 0.000805s | 0.000807s | byte equality observed |
| std_tuple.test | 10 | 0.000775s | 0.000795s | 0.000785s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000797s | 0.000778s | 0.000755s | byte equality observed |
| swap.test | 10 | 0.000800s | 0.000787s | 0.000805s | byte equality observed |
| transform.test | 10 | 0.000804s | 0.000786s | 0.000811s | byte equality observed |
| transform_view.test | 10 | 0.000806s | 0.000822s | 0.000818s | byte equality observed |
| tuple_comparison.test | 10 | 0.000783s | 0.000764s | 0.000805s | byte equality observed |
| tuple_construction.test | 10 | 0.000796s | 0.000792s | 0.000805s | byte equality observed |
| tuple_conversion.test | 10 | 0.000795s | 0.000790s | 0.000793s | byte equality observed |
| tuple_copy.test | 10 | 0.000795s | 0.000804s | 0.000802s | byte equality observed |
| tuple_element.test | 10 | 0.000794s | 0.000798s | 0.000788s | byte equality observed |
| tuple_hash.test | 10 | 0.000804s | 0.000808s | 0.000773s | byte equality observed |
| tuple_make.test | 10 | 0.000791s | 0.000822s | 0.000762s | byte equality observed |
| tuple_misc.test | 10 | 0.000802s | 0.000814s | 0.000776s | byte equality observed |
| tuple_mutate.test | 10 | 0.000802s | 0.000810s | 0.000769s | byte equality observed |
| tuple_nest.test | 10 | 0.000789s | 0.000807s | 0.000792s | byte equality observed |
| tuple_tie.test | 10 | 0.000793s | 0.000827s | 0.000806s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000779s | 0.000803s | 0.000810s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000784s | 0.000806s | 0.000782s | byte equality observed |
| unfused.test | 10 | 0.000765s | 0.000816s | 0.000802s | byte equality observed |
| unfused_typed.test | 10 | 0.000788s | 0.000793s | 0.000830s | byte equality observed |
| vector_comparison.test | 10 | 0.000780s | 0.000791s | 0.000776s | byte equality observed |
| vector_construction.test | 10 | 0.000788s | 0.000804s | 0.000802s | byte equality observed |
| vector_conversion.test | 10 | 0.000786s | 0.000796s | 0.000790s | byte equality observed |
| vector_copy.test | 10 | 0.000798s | 0.000811s | 0.000783s | byte equality observed |
| vector_hash.test | 10 | 0.000811s | 0.000817s | 0.000785s | byte equality observed |
| vector_iterator.test | 10 | 0.000770s | 0.000788s | 0.000801s | byte equality observed |
| vector_make.test | 10 | 0.000788s | 0.000787s | 0.000798s | byte equality observed |
| vector_misc.test | 10 | 0.000813s | 0.000798s | 0.000776s | byte equality observed |
| vector_move.test | 10 | 0.000808s | 0.000825s | 0.000776s | byte equality observed |
| vector_mutate.test | 10 | 0.000770s | 0.000803s | 0.000772s | byte equality observed |
| vector_n.test | 10 | 0.000789s | 0.000798s | 0.000817s | byte equality observed |
| vector_nest.test | 10 | 0.000790s | 0.000806s | 0.000767s | byte equality observed |
| vector_tie.test | 10 | 0.000798s | 0.000801s | 0.000774s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000800s | 0.000820s | 0.000793s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000791s | 0.000830s | 0.000776s | byte equality observed |
| vector_value_at.test | 10 | 0.000781s | 0.000818s | 0.000812s | byte equality observed |
| zip.test | 10 | 0.000773s | 0.000796s | 0.000777s | byte equality observed |
| zip2.test | 10 | 0.000766s | 0.000810s | 0.000809s | byte equality observed |
| zip_ignore.test | 10 | 0.000787s | 0.000791s | 0.000778s | byte equality observed |
| zip_view.test | 10 | 0.000776s | 0.000797s | 0.000794s | byte equality observed |
| zip_view2.test | 10 | 0.000763s | 0.000826s | 0.000810s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000756s | 0.000767s | 0.000772s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
