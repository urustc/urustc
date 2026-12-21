# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.482538 | 1.044626 | 1.641624 | 0.001541 | 0.001801 | 0.001805 |
| any.test | RUN | 0.473833 | 0.995004 | 1.476888 | 0.002066 | 0.001925 | 0.001915 |
| clear.test | RUN | 0.342627 | 0.895073 | 1.216913 | 0.001798 | 0.002046 | 0.002053 |
| copy.test | RUN | 0.294966 | 0.685139 | 0.984635 | 0.001855 | 0.001760 | 0.002056 |
| count.test | RUN | 0.326107 | 0.767472 | 1.080211 | 0.001970 | 0.002048 | 0.001704 |
| count_if.test | RUN | 0.308908 | 0.718232 | 0.996155 | 0.001934 | 0.002200 | 0.001978 |
| erase.test | RUN | 0.442919 | 1.264206 | 1.602730 | 0.001812 | 0.002360 | 0.002054 |
| erase_key.test | RUN | 0.428504 | 1.242198 | 1.512780 | 0.002054 | 0.002185 | 0.001939 |
| filter.test | RUN | 0.373257 | 1.041399 | 1.371791 | 0.002052 | 0.002268 | 0.001916 |
| filter_if.test | RUN | 0.440221 | 1.238939 | 1.594178 | 0.001866 | 0.002268 | 0.001898 |
| find.test | RUN | 0.363010 | 0.848597 | 1.256278 | 0.002128 | 0.001788 | 0.001526 |
| find_if.test | RUN | 0.358164 | 0.805727 | 1.155229 | 0.001770 | 0.002044 | 0.001959 |
| fold.test | RUN | 0.379684 | 0.977283 | 1.383930 | 0.002140 | 0.002380 | 0.001899 |
| for_each.test | RUN | 0.347718 | 0.899703 | 1.211261 | 0.002001 | 0.002292 | 0.001888 |
| insert.test | RUN | 0.511852 | 1.553862 | 1.918494 | 0.001780 | 0.001948 | 0.001503 |
| insert_range.test | RUN | 0.493863 | 1.583495 | 1.933818 | 0.001998 | 0.002000 | 0.001850 |
| iter_fold.test | RUN | 0.614438 | 1.539627 | 2.313601 | 0.001963 | 0.002282 | 0.002035 |
| move.test | RUN | 0.304525 | 0.739047 | 1.040021 | 0.002096 | 0.002222 | 0.002014 |
| none.test | RUN | 0.486717 | 0.998512 | 1.613980 | 0.001896 | 0.002269 | 0.001689 |
| pop_back.test | RUN | 0.466855 | 1.316793 | 1.756362 | 0.001604 | 0.002000 | 0.002007 |
| pop_front.test | RUN | 0.389692 | 1.081034 | 1.390337 | 0.002132 | 0.002012 | 0.001825 |
| push_back.test | RUN | 0.490922 | 1.602733 | 1.854177 | 0.002114 | 0.002094 | 0.001901 |
| push_front.test | RUN | 0.439388 | 1.320667 | 1.593119 | 0.001919 | 0.002246 | 0.002112 |
| remove.test | RUN | 0.483337 | 1.471420 | 1.891197 | 0.001854 | 0.002230 | 0.002038 |
| remove_if.test | RUN | 0.428160 | 1.213437 | 1.604402 | 0.002370 | 0.002112 | 0.002066 |
| replace.test | RUN | 0.432572 | 1.212072 | 1.474160 | 0.002130 | 0.002263 | 0.001822 |
| replace_if.test | RUN | 0.433190 | 1.203889 | 1.462831 | 0.002112 | 0.001983 | 0.002023 |
| reverse_fold.test | RUN | 0.660455 | 1.697216 | 2.486681 | 0.002164 | 0.002184 | 0.001960 |
| reverse_iter_fold.test | RUN | 0.663405 | 1.774189 | 2.671841 | 0.001799 | 0.001977 | 0.001729 |
| reverse.test | RUN | 0.429865 | 1.195752 | 1.527501 | 0.002041 | 0.002275 | 0.001730 |
| segmented_for_each.test | RUN | 0.700263 | 2.333284 | 3.040636 | 0.001874 | 0.002130 | 0.001820 |
| segmented_find.test | RUN | 0.461610 | 1.274594 | 1.771327 | 0.001794 | 0.002254 | 0.001597 |
| segmented_find_if.test | RUN | 0.447434 | 1.262771 | 1.770544 | 0.001681 | 0.002050 | 0.001912 |
| segmented_fold.test | RUN | 0.558201 | 1.639109 | 2.163369 | 0.001970 | 0.002330 | 0.002032 |
| transform.test | RUN | 0.428845 | 1.291140 | 1.592834 | 0.001806 | 0.002298 | 0.002028 |
| join.test | RUN | 0.327244 | 0.786464 | 1.132987 | 0.001929 | 0.002062 | 0.001929 |
| zip.test | RUN | 0.571735 | 1.549978 | 2.072849 | 0.001863 | 0.002254 | 0.001945 |
| zip2.test | RUN | 0.565286 | 1.441223 | 2.025241 | 0.002030 | 0.001876 | 0.001843 |
| zip_ignore.test | RUN | 0.422419 | 1.033856 | 1.367178 | 0.001353 | 0.001785 | 0.001846 |
| flatten.test | RUN | 0.385225 | 1.085836 | 1.390234 | 0.001948 | 0.001964 | 0.001896 |
| ticket-5490.test | COMPILE | 0.206762 | 0.493233 | 0.602586 | — | — | — |
| as_deque.test | RUN | 0.392006 | 1.046866 | 1.462253 | 0.001794 | 0.002270 | 0.001969 |
| as_list.test | RUN | 0.457163 | 1.267015 | 1.604527 | 0.002064 | 0.002106 | 0.001953 |
| as_map.test | RUN | 0.438968 | 1.239056 | 1.569806 | 0.001710 | 0.002140 | 0.001947 |
| as_map_assoc.test | RUN | 0.436520 | 1.200332 | 1.502746 | 0.001820 | 0.002024 | 0.001748 |
| as_set.test | RUN | 0.499541 | 1.450898 | 1.822882 | 0.001988 | 0.002184 | 0.001802 |
| as_vector.test | RUN | 0.453835 | 1.273356 | 1.617827 | 0.001866 | 0.002018 | 0.002100 |
| boost_tuple.test | RUN | 0.466584 | 1.298232 | 1.616423 | 0.001856 | 0.002148 | 0.001918 |
| boost_tuple_iterator.test | RUN | 0.316319 | 0.775182 | 1.019311 | 0.001814 | 0.002132 | 0.002004 |
| cons.test | RUN | 0.573144 | 1.440577 | 1.914930 | 0.001876 | 0.002281 | 0.001803 |
| convert_boost_tuple.test | RUN | 0.355192 | 1.116742 | 1.288562 | 0.001962 | 0.001917 | 0.001896 |
| convert_deque.test | RUN | 0.365014 | 1.083416 | 1.241221 | 0.001741 | 0.001787 | 0.001693 |
| convert_list.test | RUN | 0.358188 | 1.114259 | 1.264293 | 0.001905 | 0.001912 | 0.001844 |
| convert_std_pair.test | RUN | 0.377879 | 1.096512 | 1.275189 | 0.001859 | 0.002132 | 0.001701 |
| convert_std_tuple.test | RUN | 0.352616 | 1.068061 | 1.253243 | 0.001655 | 0.001992 | 0.001921 |
| convert_vector.test | RUN | 0.370550 | 1.091938 | 1.244191 | 0.002124 | 0.002192 | 0.002030 |
| filter_view.test | RUN | 0.420629 | 1.168047 | 1.478434 | 0.002015 | 0.002032 | 0.001944 |
| hash.test | RUN | 0.426932 | 1.040910 | 1.476672 | 0.001988 | 0.002184 | 0.002087 |
| io.test | RUN | 0.463264 | 1.463227 | 1.724289 | 0.002162 | 0.002369 | 0.002080 |
| iterator_range.test | RUN | 0.406764 | 1.139930 | 1.417600 | 0.001900 | 0.002266 | 0.001808 |
| joint_view.test | RUN | 0.547285 | 1.822710 | 2.087015 | 0.002465 | 0.002306 | 0.001678 |
| list_comparison.test | RUN | 0.307446 | 0.753947 | 1.040476 | 0.001867 | 0.002230 | 0.001844 |
| list_construction.test | RUN | 0.311042 | 0.739849 | 1.044376 | 0.002128 | 0.001959 | 0.001936 |
| list_copy.test | RUN | 0.463895 | 1.358403 | 1.713195 | 0.002095 | 0.002044 | 0.001997 |
| list_iterator.test | RUN | 0.301348 | 0.731564 | 0.984972 | 0.001852 | 0.002409 | 0.001887 |
| list_hash.test | RUN | 0.416158 | 1.422686 | 1.466931 | 0.002143 | 0.002270 | 0.001912 |
| list_make.test | RUN | 0.330672 | 0.839334 | 1.094718 | 0.001911 | 0.002001 | 0.002066 |
| list_misc.test | RUN | 0.433891 | 0.935752 | 1.344494 | 0.001765 | 0.002223 | 0.001813 |
| list_mutate.test | RUN | 0.292180 | 0.643903 | 0.914548 | 0.001836 | 0.002252 | 0.001904 |
| list_nest.test | RUN | 0.569069 | 1.803384 | 2.408911 | 0.001679 | 0.001830 | 0.001961 |
| list_tie.test | RUN | 0.307663 | 0.749632 | 1.002726 | 0.001825 | 0.001920 | 0.001931 |
| list_value_at.test | RUN | 0.295758 | 0.713773 | 0.951413 | 0.002111 | 0.002130 | 0.001968 |
| deque_comparison.test | RUN | 0.330821 | 0.814689 | 1.113368 | 0.001640 | 0.001933 | 0.001938 |
| deque_construction.test | RUN | 0.323157 | 0.736232 | 1.028208 | 0.001937 | 0.002256 | 0.001628 |
| deque_copy.test | RUN | 0.459379 | 1.266512 | 1.631586 | 0.001904 | 0.001788 | 0.001960 |
| deque_iterator.test | RUN | 0.292696 | 0.790572 | 0.966472 | 0.001870 | 0.002200 | 0.001911 |
| deque_hash.test | RUN | 0.447431 | 1.347461 | 1.556995 | 0.001854 | 0.002148 | 0.001829 |
| deque_is_constructible.test | COMPILE | 0.169327 | 0.354606 | 0.483656 | — | — | — |
| deque_make.test | RUN | 0.319689 | 0.777230 | 1.078009 | 0.001920 | 0.002195 | 0.001840 |
| deque_misc.test | RUN | 0.412167 | 0.990799 | 1.257109 | 0.001626 | 0.001915 | 0.001838 |
| deque_move.test | RUN | 0.318630 | 0.781425 | 1.029369 | 0.002052 | 0.002088 | 0.001909 |
| deque_mutate.test | RUN | 0.293300 | 0.656580 | 0.887971 | 0.001812 | 0.002258 | 0.001984 |
| deque_nest.test | RUN | 0.848223 | 2.886955 | 3.799951 | 0.002124 | 0.001982 | 0.002055 |
| deque_tie.test | RUN | 0.295384 | 0.687233 | 0.952789 | 0.001539 | 0.001982 | 0.001884 |
| deque_value_at.test | RUN | 0.308025 | 0.699515 | 1.003837 | 0.001868 | 0.002064 | 0.001952 |
| front_extended_deque.test | RUN | 0.419520 | 1.044806 | 1.393204 | 0.002076 | 0.002260 | 0.001979 |
| back_extended_deque.test | RUN | 0.414996 | 0.999455 | 1.347168 | 0.001807 | 0.001814 | 0.001773 |
| make_list.test | RUN | 0.324013 | 0.821687 | 1.126053 | 0.001761 | 0.001613 | 0.002028 |
| make_vector.test | RUN | 0.332008 | 0.820533 | 1.082475 | 0.001956 | 0.002277 | 0.001580 |
| map.test | RUN | 0.444611 | 1.224040 | 1.541416 | 0.002160 | 0.001727 | 0.001634 |
| map_comparison.test | RUN | 0.324008 | 0.798075 | 1.074699 | 0.001764 | 0.002208 | 0.001984 |
| map_construction.test | RUN | 0.320501 | 0.758931 | 1.039520 | 0.001740 | 0.002292 | 0.001864 |
| map_copy.test | RUN | 0.381836 | 0.979861 | 1.270804 | 0.002160 | 0.002231 | 0.001938 |
| map_misc.test | RUN | 0.408304 | 1.003656 | 1.352409 | 0.001914 | 0.002168 | 0.001530 |
| map_move.test | RUN | 0.325976 | 0.816223 | 1.074004 | 0.001780 | 0.002007 | 0.001571 |
| map_mutate.test | RUN | 0.295625 | 0.678551 | 0.923377 | 0.001756 | 0.001836 | 0.001760 |
| map_tie.test | RUN | 0.299080 | 0.679431 | 0.958918 | 0.001962 | 0.002090 | 0.001928 |
| nil.test | RUN | 0.206778 | 0.474302 | 0.686401 | 0.002151 | 0.002310 | 0.001792 |
| nview.test | RUN | 0.414216 | 0.948898 | 1.330291 | 0.002142 | 0.002230 | 0.002035 |
| reverse_view.test | RUN | 0.545671 | 1.593505 | 1.966491 | 0.002196 | 0.002206 | 0.001912 |
| segmented_iterator_range.test | RUN | 0.634958 | 1.923944 | 2.446485 | 0.002064 | 0.002266 | 0.002020 |
| set.test | RUN | 0.391730 | 1.073219 | 1.348562 | 0.002004 | 0.002085 | 0.002000 |
| single_view.test | RUN | 0.358229 | 0.974589 | 1.261357 | 0.002232 | 0.002001 | 0.001731 |
| std_pair.test | RUN | 0.456818 | 1.203817 | 1.592556 | 0.001954 | 0.002274 | 0.001834 |
| boost_array.test | RUN | 0.391968 | 0.866145 | 1.230108 | 0.002042 | 0.002256 | 0.001943 |
| array.test | RUN | 0.376114 | 0.877120 | 1.206341 | 0.001971 | 0.001970 | 0.002047 |
| std_array.test | RUN | 0.380465 | 0.900241 | 1.181623 | 0.002051 | 0.002086 | 0.001930 |
| tuple_comparison.test | RUN | 0.333066 | 0.809567 | 1.080099 | 0.001968 | 0.002255 | 0.002009 |
| tuple_construction.test | RUN | 0.354836 | 0.822667 | 1.135351 | 0.002072 | 0.002150 | 0.001823 |
| tuple_conversion.test | RUN | 0.718947 | 2.465906 | 3.512092 | 0.001599 | 0.002257 | 0.001854 |
| tuple_copy.test | RUN | 0.493402 | 1.456374 | 1.889092 | 0.002068 | 0.001664 | 0.001879 |
| tuple_element.test | RUN | 0.334389 | 0.763030 | 1.059917 | 0.001845 | 0.002320 | 0.002016 |
| tuple_make.test | RUN | 0.354996 | 0.877709 | 1.142150 | 0.001984 | 0.002078 | 0.001844 |
| tuple_misc.test | RUN | 0.430385 | 1.064988 | 1.398578 | 0.001892 | 0.002222 | 0.001974 |
| tuple_mutate.test | RUN | 0.307688 | 0.683497 | 1.058976 | 0.001957 | 0.002075 | 0.001754 |
| tuple_nest.test | RUN | 1.160793 | 4.953482 | 6.427852 | 0.001978 | 0.001744 | 0.001890 |
| tuple_hash.test | RUN | 0.465965 | 1.386033 | 1.499549 | 0.002188 | 0.002078 | 0.001508 |
| tuple_tie.test | RUN | 0.324903 | 0.750389 | 1.124348 | 0.001967 | 0.002272 | 0.001912 |
| tuple_traits__maybe_variadic.test | RUN | 0.348617 | 0.941306 | 1.186636 | 0.001926 | 0.002281 | 0.001790 |
| tuple_traits__no_variadic.test | RUN | 0.396101 | 0.990485 | 1.327953 | 0.002031 | 0.002131 | 0.001671 |
| transform_view.test | RUN | 0.540523 | 1.576549 | 1.935617 | 0.001993 | 0.002094 | 0.001677 |
| identity_view.test | RUN | 0.509820 | 1.480135 | 1.838180 | 0.001657 | 0.002169 | 0.001946 |
| vector_comparison.test | RUN | 0.320393 | 0.813720 | 1.120116 | 0.002018 | 0.001920 | 0.001905 |
| vector_construction.test | RUN | 0.319480 | 0.761523 | 1.043349 | 0.002174 | 0.001944 | 0.001445 |
| vector_conversion.test | RUN | 0.853064 | 3.230977 | 4.482014 | 0.001950 | 0.002036 | 0.001980 |
| vector_copy.test | RUN | 0.479265 | 1.455350 | 1.890862 | 0.001604 | 0.002109 | 0.001879 |
| vector_iterator.test | RUN | 0.312576 | 0.782510 | 1.064018 | 0.001954 | 0.001976 | 0.001983 |
| vector_make.test | RUN | 0.346858 | 0.813330 | 1.130412 | 0.001948 | 0.001818 | 0.001868 |
| vector_misc.test | RUN | 0.420328 | 1.053949 | 1.360735 | 0.001936 | 0.001902 | 0.001798 |
| vector_move.test | RUN | 0.318071 | 0.794884 | 1.047372 | 0.001766 | 0.002057 | 0.002092 |
| vector_mutate.test | RUN | 0.294458 | 0.660382 | 0.928146 | 0.001814 | 0.001862 | 0.001998 |
| vector_n.test | RUN | 0.356844 | 0.852063 | 1.216075 | 0.002113 | 0.002048 | 0.001945 |
| vector_nest.test | RUN | 1.207026 | 5.133105 | 6.578123 | 0.002042 | 0.001948 | 0.002005 |
| vector_hash.test | RUN | 0.430764 | 1.373557 | 1.531045 | 0.002098 | 0.002264 | 0.001876 |
| vector_tie.test | RUN | 0.313901 | 0.738528 | 0.993229 | 0.002106 | 0.001950 | 0.002038 |
| vector_traits__maybe_variadic.test | RUN | 0.340769 | 0.872226 | 1.018202 | 0.002162 | 0.001996 | 0.002144 |
| vector_traits__no_variadic.test | RUN | 0.359955 | 0.926737 | 1.199871 | 0.001884 | 0.001978 | 0.001755 |
| vector_value_at.test | RUN | 0.307700 | 0.690813 | 0.949132 | 0.001926 | 0.002002 | 0.001954 |
| zip_view.test | RUN | 0.601906 | 1.713275 | 2.343227 | 0.001849 | 0.002065 | 0.001892 |
| zip_view2.test | RUN | 0.511052 | 1.262088 | 1.875955 | 0.001694 | 0.001930 | 0.002028 |
| zip_view_ignore.test | RUN | 0.461514 | 1.174542 | 1.642921 | 0.002006 | 0.001910 | 0.001744 |
| repetitive_view.test | RUN | 0.786639 | 2.164078 | 3.099639 | 0.001967 | 0.001838 | 0.001939 |
| deduce_sequence.test | RUN | 0.399039 | 0.898198 | 1.249299 | 0.001736 | 0.002252 | 0.001830 |
| adapt_adt_named.test | RUN | 0.440596 | 1.261588 | 1.532391 | 0.001863 | 0.002050 | 0.001945 |
| adapt_adt_named_empty.test | RUN | 0.390245 | 1.035695 | 1.290693 | 0.001924 | 0.002330 | 0.001919 |
| adapt_adt.test | RUN | 0.511144 | 1.624321 | 1.917659 | 0.001793 | 0.002234 | 0.002224 |
| adapt_adt_empty.test | RUN | 0.395428 | 1.051203 | 1.276723 | 0.002010 | 0.001986 | 0.001956 |
| adapt_assoc_adt_named.test | RUN | 0.487774 | 1.283395 | 1.708029 | 0.001855 | 0.002096 | 0.002112 |
| adapt_assoc_adt_named_empty.test | RUN | 0.383224 | 0.984822 | 1.263161 | 0.002072 | 0.002202 | 0.002037 |
| adapt_assoc_adt.test | RUN | 0.505590 | 1.355979 | 1.770808 | 0.001873 | 0.002242 | 0.002011 |
| adapt_assoc_adt_empty.test | RUN | 0.389558 | 0.999000 | 1.310848 | 0.001948 | 0.002248 | 0.001791 |
| adapt_assoc_struct_named.test | RUN | 0.496066 | 1.276607 | 1.624528 | 0.001917 | 0.002402 | 0.001744 |
| adapt_assoc_struct_named_empty.test | RUN | 0.391471 | 0.991790 | 1.269329 | 0.002070 | 0.002158 | 0.001940 |
| adapt_assoc_struct.test | RUN | 0.455039 | 1.212214 | 1.554871 | 0.001794 | 0.002132 | 0.001726 |
| adapt_assoc_struct_empty.test | RUN | 0.382857 | 0.999858 | 1.273942 | 0.002092 | 0.002334 | 0.001634 |
| adapt_assoc_tpl_adt.test | RUN | 0.542502 | 1.416514 | 1.813659 | 0.001943 | 0.002457 | 0.001932 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.398498 | 0.980354 | 1.320651 | 0.001882 | 0.002184 | 0.002111 |
| adapt_assoc_tpl_struct.test | RUN | 0.431744 | 1.211765 | 1.541733 | 0.001877 | 0.002358 | 0.001876 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.383364 | 1.007160 | 1.350290 | 0.002102 | 0.002016 | 0.001938 |
| adapt_struct_named.test | RUN | 0.440452 | 1.223178 | 1.497824 | 0.001744 | 0.002162 | 0.002142 |
| adapt_struct_named_empty.test | RUN | 0.388989 | 0.991393 | 1.298955 | 0.001766 | 0.002361 | 0.001822 |
| adapt_struct.test | RUN | 0.478097 | 1.411577 | 1.733356 | 0.002038 | 0.002416 | 0.002016 |
| adapt_struct_empty.test | RUN | 0.380682 | 1.019924 | 1.315093 | 0.002280 | 0.002318 | 0.002196 |
| adapt_tpl_adt.test | RUN | 0.504344 | 1.635197 | 1.797857 | 0.001920 | 0.002234 | 0.001899 |
| adapt_tpl_adt_empty.test | RUN | 0.395220 | 1.011673 | 1.314097 | 0.001922 | 0.002340 | 0.001780 |
| adapt_tpl_struct.test | RUN | 0.412127 | 1.133374 | 1.410396 | 0.001964 | 0.001713 | 0.001994 |
| adapt_tpl_struct_empty.test | RUN | 0.378586 | 1.036570 | 1.370578 | 0.001989 | 0.001988 | 0.001892 |
| adt_attribute_proxy.test | RUN | 0.439123 | 1.016616 | 1.442979 | 0.001798 | 0.002320 | 0.001779 |
| define_struct.test | RUN | 0.522271 | 1.393598 | 1.836655 | 0.002079 | 0.002312 | 0.002127 |
| define_struct_empty.test | RUN | 0.446767 | 1.135453 | 1.531387 | 0.002026 | 0.002024 | 0.001741 |
| define_struct_move.test | RUN | 0.300065 | 0.660449 | 0.928227 | 0.002016 | 0.002094 | 0.001664 |
| define_struct_inline.test | RUN | 0.544118 | 1.676571 | 2.121863 | 0.001745 | 0.002297 | 0.002289 |
| define_struct_inline_empty.test | RUN | 0.467664 | 1.107731 | 1.563093 | 0.002126 | 0.001934 | 0.002220 |
| define_struct_inline_move.test | RUN | 0.303570 | 0.654213 | 0.949969 | 0.001724 | 0.001796 | 0.002200 |
| define_assoc_struct.test | RUN | 0.520871 | 1.327276 | 1.768656 | 0.002092 | 0.001902 | 0.002185 |
| define_assoc_struct_empty.test | RUN | 0.470965 | 1.143526 | 1.534439 | 0.002013 | 0.002192 | 0.002212 |
| define_assoc_struct_move.test | RUN | 0.291118 | 0.645275 | 0.945902 | 0.001822 | 0.002006 | 0.001711 |
| define_tpl_struct.test | RUN | 0.495312 | 1.332555 | 1.772524 | 0.001875 | 0.001830 | 0.001705 |
| define_tpl_struct_empty.test | RUN | 0.459511 | 1.132302 | 1.561275 | 0.001994 | 0.002016 | 0.001802 |
| define_tpl_struct_move.test | RUN | 0.299751 | 0.665988 | 0.951359 | 0.001884 | 0.002089 | 0.001837 |
| define_tpl_struct_inline.test | RUN | 0.532228 | 1.545801 | 1.933184 | 0.002006 | 0.002134 | 0.002194 |
| define_tpl_struct_inline_empty.test | RUN | 0.456749 | 1.180993 | 1.531976 | 0.001830 | 0.001962 | 0.002061 |
| define_tpl_struct_inline_move.test | RUN | 0.299426 | 0.625425 | 0.983353 | 0.001940 | 0.002146 | 0.001884 |
| define_assoc_tpl_struct.test | RUN | 0.507819 | 1.340302 | 1.760376 | 0.001932 | 0.002181 | 0.002202 |
| define_assoc_tpl_struct_empty.test | RUN | 0.455558 | 1.153268 | 1.553556 | 0.001904 | 0.001828 | 0.001712 |
| define_assoc_tpl_struct_move.test | RUN | 0.298144 | 0.649537 | 0.979464 | 0.001767 | 0.002021 | 0.001894 |
| std_tuple.test | RUN | 0.305033 | 0.732701 | 1.014166 | 0.001916 | 0.002000 | 0.001956 |
| std_tuple_iterator.test | RUN | 0.304227 | 0.785224 | 1.027932 | 0.001678 | 0.002250 | 0.001859 |
| ref_vector.test | RUN | 0.348992 | 0.800755 | 1.132900 | 0.001956 | 0.001996 | 0.001978 |
| flatten_view.test | RUN | 0.373409 | 0.977324 | 1.299752 | 0.002022 | 0.002299 | 0.002233 |
| github-159.test | COMPILE | 0.162387 | 0.350440 | 0.466576 | — | — | — |
| github-176.test | RUN | 0.342507 | 0.882018 | 1.155928 | 0.002006 | 0.002211 | 0.002148 |
| size.test | COMPILE | 0.289025 | 0.593469 | 0.927534 | — | — | — |
| fused.test | RUN | 0.405294 | 0.931744 | 1.299186 | 0.001859 | 0.002085 | 0.002142 |
| fused_function_object.test | RUN | 0.303068 | 0.689707 | 1.038047 | 0.001654 | 0.002014 | 0.001826 |
| fused_procedure.test | RUN | 0.389430 | 0.906565 | 1.311083 | 0.001906 | 0.001933 | 0.002228 |
| unfused.test | RUN | 0.313332 | 0.706961 | 1.026085 | 0.001862 | 0.002200 | 0.001946 |
| unfused_typed.test | RUN | 0.317528 | 0.776237 | 1.108550 | 0.001789 | 0.002050 | 0.002210 |
| make_fused.test | RUN | 0.409575 | 0.935146 | 1.280653 | 0.001927 | 0.001926 | 0.002288 |
| make_fused_function_object.test | RUN | 0.305473 | 0.722286 | 1.000722 | 0.001709 | 0.001805 | 0.002084 |
| make_fused_procedure.test | RUN | 0.393408 | 0.877278 | 1.304264 | 0.002026 | 0.002200 | 0.002092 |
| make_unfused.test | RUN | 0.308509 | 0.741965 | 1.003416 | 0.002102 | 0.002098 | 0.002141 |
| invoke.test | RUN | 0.791385 | 2.544142 | 3.499147 | 0.001843 | 0.001926 | 0.001918 |
| invoke_function_object.test | RUN | 0.384675 | 0.930056 | 1.363587 | 0.001954 | 0.002227 | 0.002123 |
| invoke_procedure.test | RUN | 0.656498 | 1.867046 | 2.578116 | 0.001856 | 0.002089 | 0.002019 |
| swap.test | RUN | 0.454548 | 1.188320 | 1.637858 | 0.001776 | 0.002144 | 0.002063 |
| is_sequence.test | COMPILE | 0.078189 | 0.171438 | 0.207316 | — | — | — |
| is_view.test | COMPILE | 0.078843 | 0.163126 | 0.211453 | — | — | — |
| pair_deque.test | COMPILE | 0.172653 | 0.394583 | 0.475006 | — | — | — |
| pair_list.test | COMPILE | 0.166785 | 0.354467 | 0.461946 | — | — | — |
| pair_map.test | COMPILE | 0.174567 | 0.380954 | 0.517145 | — | — | — |
| pair_set.test | COMPILE | 0.177813 | 0.383618 | 0.511007 | — | — | — |
| pair_vector.test | COMPILE | 0.173676 | 0.370075 | 0.498678 | — | — | — |
| pair_nest.test | COMPILE | 0.077314 | 0.163351 | 0.198764 | — | — | — |
| index_sequence.test | COMPILE | 0.058577 | 0.107576 | 0.140795 | — | — | — |
| and.test | COMPILE | 0.044895 | 0.083910 | 0.094112 | — | — | — |
| tag_of.test | COMPILE | 0.076995 | 0.154110 | 0.192190 | — | — | — |
| unused.test | COMPILE | 0.044823 | 0.104365 | 0.122305 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.070432 | 0.147884 | 0.182482 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.051908 | 0.118779 | 0.140003 | — | — | — |
| quick.test | RUN | 0.201870 | 0.467156 | 0.592294 | 0.000668 | 0.001564 | 0.001436 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.992×, 1.008× | 0.985× |
| clang | 1.001× | 1.007×, 0.994× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001295s | 0.001229s | 0.001195s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001269s | 0.001203s | 0.001172s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001289s | 0.001232s | 0.001244s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001251s | 0.001200s | 0.001271s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001263s | 0.001270s | 0.001289s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001219s | 0.001311s | 0.001259s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001249s | 0.001291s | 0.001289s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001267s | 0.001304s | 0.001253s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001245s | 0.001294s | 0.001268s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001232s | 0.001306s | 0.001259s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001259s | 0.001265s | 0.001280s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001270s | 0.001275s | 0.001276s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001228s | 0.001276s | 0.001190s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001256s | 0.001330s | 0.001179s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001257s | 0.001297s | 0.001255s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001250s | 0.001259s | 0.001216s | byte equality observed |
| adapt_struct.test | 10 | 0.001266s | 0.001237s | 0.001235s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001296s | 0.001246s | 0.001290s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001300s | 0.001272s | 0.001324s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001285s | 0.001239s | 0.001248s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001283s | 0.001246s | 0.001264s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001214s | 0.001300s | 0.001301s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001239s | 0.001248s | 0.001203s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001222s | 0.001250s | 0.001194s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001231s | 0.001208s | 0.001205s | byte equality observed |
| all.test | 10 | 0.001209s | 0.001176s | 0.001245s | byte equality observed |
| any.test | 10 | 0.001227s | 0.001234s | 0.001189s | byte equality observed |
| array.test | 10 | 0.001215s | 0.001262s | 0.001158s | byte equality observed |
| as_deque.test | 10 | 0.001202s | 0.001170s | 0.001159s | byte equality observed |
| as_list.test | 10 | 0.001261s | 0.001252s | 0.001273s | byte equality observed |
| as_map.test | 10 | 0.001270s | 0.001227s | 0.001300s | byte equality observed |
| as_map_assoc.test | 10 | 0.001286s | 0.001313s | 0.001284s | byte equality observed |
| as_set.test | 10 | 0.001253s | 0.001294s | 0.001288s | byte equality observed |
| as_vector.test | 10 | 0.001260s | 0.001259s | 0.001304s | byte equality observed |
| back_extended_deque.test | 10 | 0.001209s | 0.001218s | 0.001212s | byte equality observed |
| boost_array.test | 10 | 0.001272s | 0.001252s | 0.001306s | byte equality observed |
| boost_tuple.test | 10 | 0.001240s | 0.001230s | 0.001239s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001209s | 0.001280s | 0.001281s | byte equality observed |
| clear.test | 10 | 0.001226s | 0.001264s | 0.001263s | byte equality observed |
| cons.test | 10 | 0.001268s | 0.001286s | 0.001260s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001220s | 0.001277s | 0.001245s | byte equality observed |
| convert_deque.test | 10 | 0.001233s | 0.001248s | 0.001207s | byte equality observed |
| convert_list.test | 10 | 0.001261s | 0.001231s | 0.001186s | byte equality observed |
| convert_std_pair.test | 10 | 0.001269s | 0.001237s | 0.001244s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001220s | 0.001268s | 0.001181s | byte equality observed |
| convert_vector.test | 10 | 0.001190s | 0.001215s | 0.001167s | byte equality observed |
| copy.test | 10 | 0.001228s | 0.001252s | 0.001215s | byte equality observed |
| count.test | 10 | 0.001266s | 0.001286s | 0.001253s | byte equality observed |
| count_if.test | 9 | 0.001211s | 0.001268s | 0.001251s | byte equality observed |
| deduce_sequence.test | 10 | 0.001216s | 0.001209s | 0.001268s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001256s | 0.001212s | 0.001256s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001266s | 0.001216s | 0.001255s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001249s | 0.001263s | 0.001190s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001238s | 0.001252s | 0.001282s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001272s | 0.001250s | 0.001241s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001203s | 0.001259s | 0.001286s | byte equality observed |
| define_struct.test | 10 | 0.001252s | 0.001256s | 0.001222s | byte equality observed |
| define_struct_empty.test | 10 | 0.001228s | 0.001271s | 0.001299s | byte equality observed |
| define_struct_inline.test | 10 | 0.001308s | 0.001277s | 0.001290s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001258s | 0.001295s | 0.001269s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001193s | 0.001169s | 0.001198s | byte equality observed |
| define_struct_move.test | 10 | 0.001206s | 0.001206s | 0.001224s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001262s | 0.001232s | 0.001256s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001267s | 0.001234s | 0.001212s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001276s | 0.001312s | 0.001254s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001241s | 0.001302s | 0.001225s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001234s | 0.001212s | 0.001214s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001218s | 0.001229s | 0.001211s | byte equality observed |
| deque_comparison.test | 10 | 0.001233s | 0.001215s | 0.001222s | byte equality observed |
| deque_construction.test | 10 | 0.001236s | 0.001222s | 0.001235s | byte equality observed |
| deque_copy.test | 10 | 0.001229s | 0.001243s | 0.001207s | byte equality observed |
| deque_hash.test | 10 | 0.001246s | 0.001285s | 0.001244s | byte equality observed |
| deque_iterator.test | 10 | 0.001232s | 0.001234s | 0.001214s | byte equality observed |
| deque_make.test | 10 | 0.001241s | 0.001238s | 0.001225s | byte equality observed |
| deque_misc.test | 10 | 0.001264s | 0.001210s | 0.001251s | byte equality observed |
| deque_move.test | 8 | 0.001249s | 0.001219s | 0.001274s | byte equality observed |
| deque_mutate.test | 8 | 0.001232s | 0.001238s | 0.001300s | byte equality observed |
| deque_nest.test | 10 | 0.001242s | 0.001235s | 0.001209s | byte equality observed |
| deque_tie.test | 8 | 0.001203s | 0.001210s | 0.001187s | byte equality observed |
| deque_value_at.test | 10 | 0.001273s | 0.001189s | 0.001162s | byte equality observed |
| erase.test | 10 | 0.001251s | 0.001248s | 0.001232s | byte equality observed |
| erase_key.test | 10 | 0.001277s | 0.001285s | 0.001244s | byte equality observed |
| filter.test | 10 | 0.001281s | 0.001236s | 0.001216s | byte equality observed |
| filter_if.test | 10 | 0.001250s | 0.001275s | 0.001289s | byte equality observed |
| filter_view.test | 10 | 0.001329s | 0.001325s | 0.001318s | byte equality observed |
| find.test | 10 | 0.001320s | 0.001282s | 0.001315s | byte equality observed |
| find_if.test | 10 | 0.001258s | 0.001275s | 0.001289s | byte equality observed |
| flatten.test | 9 | 0.001292s | 0.001241s | 0.001259s | byte equality observed |
| flatten_view.test | 10 | 0.001252s | 0.001223s | 0.001292s | byte equality observed |
| fold.test | 10 | 0.001259s | 0.001278s | 0.001292s | byte equality observed |
| for_each.test | 10 | 0.001268s | 0.001278s | 0.001266s | byte equality observed |
| front_extended_deque.test | 10 | 0.001206s | 0.001198s | 0.001253s | byte equality observed |
| fused.test | 10 | 0.001281s | 0.001259s | 0.001224s | byte equality observed |
| fused_function_object.test | 10 | 0.001208s | 0.001264s | 0.001250s | byte equality observed |
| fused_procedure.test | 10 | 0.001231s | 0.001253s | 0.001243s | byte equality observed |
| github-176.test | 10 | 0.001253s | 0.001260s | 0.001279s | byte equality observed |
| hash.test | 10 | 0.001214s | 0.001231s | 0.001196s | byte equality observed |
| identity_view.test | 10 | 0.001245s | 0.001223s | 0.001257s | byte equality observed |
| insert.test | 10 | 0.001292s | 0.001226s | 0.001275s | byte equality observed |
| insert_range.test | 10 | 0.001290s | 0.001227s | 0.001270s | byte equality observed |
| invoke.test | 10 | 0.001272s | 0.001241s | 0.001241s | byte equality observed |
| invoke_function_object.test | 10 | 0.001201s | 0.001249s | 0.001193s | byte equality observed |
| invoke_procedure.test | 10 | 0.001220s | 0.001238s | 0.001220s | byte equality observed |
| io.test | 10 | 0.001417s | 0.001402s | 0.001385s | byte equality observed |
| iter_fold.test | 10 | 0.001320s | 0.001201s | 0.001251s | byte equality observed |
| iterator_range.test | 9 | 0.001285s | 0.001303s | 0.001253s | byte equality observed |
| join.test | 10 | 0.001221s | 0.001237s | 0.001220s | byte equality observed |
| joint_view.test | 10 | 0.001285s | 0.001270s | 0.001277s | byte equality observed |
| list_comparison.test | 10 | 0.001208s | 0.001229s | 0.001200s | byte equality observed |
| list_construction.test | 10 | 0.001219s | 0.001230s | 0.001211s | byte equality observed |
| list_copy.test | 8 | 0.001241s | 0.001256s | 0.001196s | byte equality observed |
| list_hash.test | 10 | 0.001222s | 0.001216s | 0.001238s | byte equality observed |
| list_iterator.test | 10 | 0.001248s | 0.001243s | 0.001246s | byte equality observed |
| list_make.test | 8 | 0.001229s | 0.001217s | 0.001308s | byte equality observed |
| list_misc.test | 10 | 0.001216s | 0.001222s | 0.001210s | byte equality observed |
| list_mutate.test | 10 | 0.001236s | 0.001209s | 0.001220s | byte equality observed |
| list_nest.test | 9 | 0.001240s | 0.001242s | 0.001226s | byte equality observed |
| list_tie.test | 10 | 0.001232s | 0.001226s | 0.001240s | byte equality observed |
| list_value_at.test | 10 | 0.001233s | 0.001244s | 0.001232s | byte equality observed |
| make_fused.test | 10 | 0.001233s | 0.001242s | 0.001254s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001265s | 0.001257s | 0.001245s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001278s | 0.001223s | 0.001221s | byte equality observed |
| make_list.test | 9 | 0.001211s | 0.001258s | 0.001290s | byte equality observed |
| make_unfused.test | 10 | 0.001257s | 0.001240s | 0.001248s | byte equality observed |
| make_vector.test | 10 | 0.001239s | 0.001230s | 0.001229s | byte equality observed |
| map.test | 10 | 0.001260s | 0.001232s | 0.001249s | byte equality observed |
| map_comparison.test | 10 | 0.001213s | 0.001192s | 0.001237s | byte equality observed |
| map_construction.test | 10 | 0.001271s | 0.001287s | 0.001212s | byte equality observed |
| map_copy.test | 10 | 0.001230s | 0.001222s | 0.001222s | byte equality observed |
| map_misc.test | 10 | 0.001235s | 0.001247s | 0.001199s | byte equality observed |
| map_move.test | 10 | 0.001240s | 0.001228s | 0.001201s | byte equality observed |
| map_mutate.test | 10 | 0.001212s | 0.001305s | 0.001264s | byte equality observed |
| map_tie.test | 10 | 0.001243s | 0.001231s | 0.001222s | byte equality observed |
| move.test | 10 | 0.001223s | 0.001246s | 0.001240s | byte equality observed |
| nil.test | 10 | 0.001225s | 0.001237s | 0.001258s | byte equality observed |
| none.test | 10 | 0.001254s | 0.001215s | 0.001236s | byte equality observed |
| nview.test | 10 | 0.001271s | 0.001301s | 0.001252s | byte equality observed |
| pop_back.test | 10 | 0.001269s | 0.001278s | 0.001286s | byte equality observed |
| pop_front.test | 10 | 0.001283s | 0.001316s | 0.001305s | byte equality observed |
| push_back.test | 10 | 0.001309s | 0.001284s | 0.001255s | byte equality observed |
| push_front.test | 10 | 0.001292s | 0.001279s | 0.001289s | byte equality observed |
| quick.test | 10 | 0.000574s | 0.001173s | 0.001220s | byte equality observed |
| ref_vector.test | 10 | 0.001232s | 0.001214s | 0.001206s | byte equality observed |
| remove.test | 10 | 0.001251s | 0.001285s | 0.001311s | byte equality observed |
| remove_if.test | 10 | 0.001269s | 0.001253s | 0.001322s | byte equality observed |
| repetitive_view.test | 10 | 0.001194s | 0.001272s | 0.001207s | byte equality observed |
| replace.test | 10 | 0.001240s | 0.001220s | 0.001228s | byte equality observed |
| replace_if.test | 10 | 0.001313s | 0.001275s | 0.001272s | byte equality observed |
| reverse.test | 10 | 0.001286s | 0.001321s | 0.001244s | byte equality observed |
| reverse_fold.test | 10 | 0.001266s | 0.001263s | 0.001282s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001305s | 0.001219s | 0.001279s | byte equality observed |
| reverse_view.test | 10 | 0.001296s | 0.001226s | 0.001229s | byte equality observed |
| segmented_find.test | 10 | 0.001215s | 0.001160s | 0.001193s | byte equality observed |
| segmented_find_if.test | 10 | 0.001208s | 0.001261s | 0.001224s | byte equality observed |
| segmented_fold.test | 10 | 0.001320s | 0.001245s | 0.001282s | byte equality observed |
| segmented_for_each.test | 10 | 0.001244s | 0.001254s | 0.001275s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001263s | 0.001315s | 0.001274s | byte equality observed |
| set.test | 10 | 0.001308s | 0.001372s | 0.001269s | byte equality observed |
| single_view.test | 10 | 0.001235s | 0.001272s | 0.001280s | byte equality observed |
| std_array.test | 10 | 0.001217s | 0.001204s | 0.001249s | byte equality observed |
| std_pair.test | 10 | 0.001258s | 0.001244s | 0.001253s | byte equality observed |
| std_tuple.test | 10 | 0.001251s | 0.001269s | 0.001302s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001216s | 0.001208s | 0.001204s | byte equality observed |
| swap.test | 10 | 0.001213s | 0.001251s | 0.001226s | byte equality observed |
| transform.test | 10 | 0.001260s | 0.001258s | 0.001279s | byte equality observed |
| transform_view.test | 9 | 0.001252s | 0.001266s | 0.001296s | byte equality observed |
| tuple_comparison.test | 10 | 0.001235s | 0.001249s | 0.001180s | byte equality observed |
| tuple_construction.test | 10 | 0.001243s | 0.001251s | 0.001242s | byte equality observed |
| tuple_conversion.test | 10 | 0.001223s | 0.001259s | 0.001224s | byte equality observed |
| tuple_copy.test | 8 | 0.001245s | 0.001204s | 0.001212s | byte equality observed |
| tuple_element.test | 10 | 0.001257s | 0.001253s | 0.001244s | byte equality observed |
| tuple_hash.test | 10 | 0.001237s | 0.001231s | 0.001223s | byte equality observed |
| tuple_make.test | 10 | 0.001204s | 0.001232s | 0.001248s | byte equality observed |
| tuple_misc.test | 10 | 0.001191s | 0.001193s | 0.001229s | byte equality observed |
| tuple_mutate.test | 10 | 0.001203s | 0.001202s | 0.001218s | byte equality observed |
| tuple_nest.test | 10 | 0.001217s | 0.001221s | 0.001227s | byte equality observed |
| tuple_tie.test | 10 | 0.001257s | 0.001207s | 0.001223s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001255s | 0.001216s | 0.001216s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001227s | 0.001237s | 0.001292s | byte equality observed |
| unfused.test | 10 | 0.001228s | 0.001275s | 0.001270s | byte equality observed |
| unfused_typed.test | 10 | 0.001260s | 0.001207s | 0.001228s | byte equality observed |
| vector_comparison.test | 10 | 0.001239s | 0.001232s | 0.001223s | byte equality observed |
| vector_construction.test | 10 | 0.001269s | 0.001236s | 0.001210s | byte equality observed |
| vector_conversion.test | 10 | 0.001222s | 0.001242s | 0.001229s | byte equality observed |
| vector_copy.test | 10 | 0.001220s | 0.001226s | 0.001241s | byte equality observed |
| vector_hash.test | 10 | 0.001255s | 0.001270s | 0.001210s | byte equality observed |
| vector_iterator.test | 10 | 0.001269s | 0.001226s | 0.001296s | byte equality observed |
| vector_make.test | 10 | 0.001251s | 0.001197s | 0.001228s | byte equality observed |
| vector_misc.test | 10 | 0.001243s | 0.001241s | 0.001303s | byte equality observed |
| vector_move.test | 10 | 0.001228s | 0.001239s | 0.001230s | byte equality observed |
| vector_mutate.test | 10 | 0.001231s | 0.001227s | 0.001189s | byte equality observed |
| vector_n.test | 9 | 0.001260s | 0.001251s | 0.001252s | byte equality observed |
| vector_nest.test | 10 | 0.001222s | 0.001275s | 0.001191s | byte equality observed |
| vector_tie.test | 10 | 0.001230s | 0.001188s | 0.001195s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001254s | 0.001211s | 0.001234s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001216s | 0.001202s | 0.001263s | byte equality observed |
| vector_value_at.test | 10 | 0.001200s | 0.001222s | 0.001237s | byte equality observed |
| zip.test | 10 | 0.001218s | 0.001232s | 0.001202s | byte equality observed |
| zip2.test | 10 | 0.001217s | 0.001246s | 0.001238s | byte equality observed |
| zip_ignore.test | 10 | 0.001230s | 0.001215s | 0.001228s | byte equality observed |
| zip_view.test | 10 | 0.001241s | 0.001257s | 0.001272s | byte equality observed |
| zip_view2.test | 10 | 0.001245s | 0.001261s | 0.001220s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001167s | 0.001213s | 0.001214s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
