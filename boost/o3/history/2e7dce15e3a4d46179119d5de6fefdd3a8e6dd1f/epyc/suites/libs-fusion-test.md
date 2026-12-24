# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.444333 | 0.932213 | 1.376051 | 0.001864 | 0.001790 | 0.001994 |
| any.test | RUN | 0.436653 | 0.877401 | 1.279403 | 0.001916 | 0.001787 | 0.001850 |
| clear.test | RUN | 0.321560 | 0.816497 | 1.051673 | 0.001830 | 0.002112 | 0.002115 |
| copy.test | RUN | 0.272045 | 0.620131 | 0.844882 | 0.001822 | 0.001859 | 0.001724 |
| count.test | RUN | 0.300111 | 0.676081 | 0.938236 | 0.002246 | 0.002154 | 0.002006 |
| count_if.test | RUN | 0.283568 | 0.627016 | 0.866838 | 0.001890 | 0.002076 | 0.001821 |
| erase.test | RUN | 0.401107 | 1.103359 | 1.403169 | 0.002103 | 0.002172 | 0.002074 |
| erase_key.test | RUN | 0.387397 | 1.094861 | 1.320123 | 0.001868 | 0.001947 | 0.001882 |
| filter.test | RUN | 0.353430 | 0.922242 | 1.187437 | 0.002144 | 0.002144 | 0.002213 |
| filter_if.test | RUN | 0.394576 | 1.080345 | 1.393419 | 0.001984 | 0.002084 | 0.002200 |
| find.test | RUN | 0.352268 | 0.748310 | 1.091363 | 0.001952 | 0.001776 | 0.001749 |
| find_if.test | RUN | 0.316435 | 0.701767 | 1.007430 | 0.001932 | 0.002083 | 0.001970 |
| fold.test | RUN | 0.354226 | 0.852384 | 1.194959 | 0.002078 | 0.002164 | 0.001996 |
| for_each.test | RUN | 0.327510 | 0.776615 | 1.050984 | 0.001843 | 0.002232 | 0.002208 |
| insert.test | RUN | 0.468870 | 1.371245 | 1.694031 | 0.002183 | 0.001883 | 0.001917 |
| insert_range.test | RUN | 0.479113 | 1.374377 | 1.708511 | 0.002034 | 0.001830 | 0.001946 |
| iter_fold.test | RUN | 0.567887 | 1.327593 | 1.975446 | 0.002218 | 0.002193 | 0.002148 |
| move.test | RUN | 0.286417 | 0.639408 | 0.864633 | 0.002058 | 0.001892 | 0.001763 |
| none.test | RUN | 0.454620 | 0.909863 | 1.309494 | 0.002038 | 0.002004 | 0.001960 |
| pop_back.test | RUN | 0.441302 | 1.202781 | 1.499458 | 0.001936 | 0.002066 | 0.002002 |
| pop_front.test | RUN | 0.368846 | 0.970202 | 1.211712 | 0.002078 | 0.002071 | 0.001871 |
| push_back.test | RUN | 0.461990 | 1.397326 | 1.630667 | 0.002102 | 0.002231 | 0.002207 |
| push_front.test | RUN | 0.406498 | 1.136901 | 1.379909 | 0.001956 | 0.002094 | 0.002226 |
| remove.test | RUN | 0.455381 | 1.302006 | 1.654379 | 0.001896 | 0.002173 | 0.001952 |
| remove_if.test | RUN | 0.409267 | 1.095943 | 1.405478 | 0.002018 | 0.001702 | 0.001764 |
| replace.test | RUN | 0.381481 | 1.051271 | 1.328166 | 0.001980 | 0.002190 | 0.001910 |
| replace_if.test | RUN | 0.382761 | 1.037495 | 1.297106 | 0.002082 | 0.002180 | 0.002204 |
| reverse_fold.test | RUN | 0.589829 | 1.501900 | 2.240079 | 0.002084 | 0.001949 | 0.002124 |
| reverse_iter_fold.test | RUN | 0.610957 | 1.544936 | 2.333426 | 0.002146 | 0.001965 | 0.002032 |
| reverse.test | RUN | 0.378643 | 1.100978 | 1.311981 | 0.002026 | 0.002062 | 0.002040 |
| segmented_for_each.test | RUN | 0.637428 | 2.032921 | 2.637056 | 0.002101 | 0.002032 | 0.002304 |
| segmented_find.test | RUN | 0.411373 | 1.085030 | 1.511684 | 0.001940 | 0.001861 | 0.001892 |
| segmented_find_if.test | RUN | 0.414755 | 1.122149 | 1.512147 | 0.001902 | 0.001964 | 0.002068 |
| segmented_fold.test | RUN | 0.513989 | 1.423652 | 1.911258 | 0.002168 | 0.002200 | 0.002092 |
| transform.test | RUN | 0.401111 | 1.129645 | 1.388344 | 0.001908 | 0.002130 | 0.002208 |
| join.test | RUN | 0.305821 | 0.698062 | 0.983558 | 0.001887 | 0.002129 | 0.001998 |
| zip.test | RUN | 0.536641 | 1.313845 | 1.898717 | 0.002104 | 0.002153 | 0.002164 |
| zip2.test | RUN | 0.510673 | 1.279543 | 1.786256 | 0.001992 | 0.002042 | 0.002064 |
| zip_ignore.test | RUN | 0.406139 | 0.871145 | 1.189980 | 0.001786 | 0.002176 | 0.002092 |
| flatten.test | RUN | 0.358477 | 0.980685 | 1.193688 | 0.002036 | 0.002227 | 0.001889 |
| ticket-5490.test | COMPILE | 0.194181 | 0.417114 | 0.536239 | — | — | — |
| as_deque.test | RUN | 0.370490 | 0.907250 | 1.279370 | 0.002190 | 0.002203 | 0.002028 |
| as_list.test | RUN | 0.410300 | 1.123186 | 1.361878 | 0.001980 | 0.002074 | 0.002088 |
| as_map.test | RUN | 0.416255 | 1.098256 | 1.413530 | 0.001620 | 0.001874 | 0.001724 |
| as_map_assoc.test | RUN | 0.394149 | 1.028972 | 1.334319 | 0.001918 | 0.002091 | 0.001922 |
| as_set.test | RUN | 0.452680 | 1.286054 | 1.664067 | 0.002018 | 0.002071 | 0.001782 |
| as_vector.test | RUN | 0.415492 | 1.133332 | 1.474448 | 0.002018 | 0.001999 | 0.001902 |
| boost_tuple.test | RUN | 0.408221 | 1.119289 | 1.412093 | 0.001657 | 0.001797 | 0.002234 |
| boost_tuple_iterator.test | RUN | 0.280835 | 0.687312 | 0.877376 | 0.001784 | 0.002032 | 0.002253 |
| cons.test | RUN | 0.522309 | 1.304372 | 1.696903 | 0.001790 | 0.002049 | 0.001994 |
| convert_boost_tuple.test | RUN | 0.328430 | 0.997445 | 1.104356 | 0.001964 | 0.002081 | 0.002034 |
| convert_deque.test | RUN | 0.333245 | 0.989083 | 1.105287 | 0.001865 | 0.001812 | 0.001728 |
| convert_list.test | RUN | 0.332308 | 1.004397 | 1.098118 | 0.001586 | 0.001671 | 0.001505 |
| convert_std_pair.test | RUN | 0.340358 | 0.994562 | 1.116254 | 0.002018 | 0.002058 | 0.001785 |
| convert_std_tuple.test | RUN | 0.325561 | 0.956365 | 1.076022 | 0.002004 | 0.002838 | 0.002079 |
| convert_vector.test | RUN | 0.325530 | 0.975881 | 1.097973 | 0.001546 | 0.002024 | 0.002120 |
| filter_view.test | RUN | 0.391908 | 1.049675 | 1.280651 | 0.001906 | 0.002090 | 0.002203 |
| hash.test | RUN | 0.395982 | 0.926957 | 1.281484 | 0.002016 | 0.002157 | 0.001895 |
| io.test | RUN | 0.419807 | 1.286810 | 1.493506 | 0.001940 | 0.002456 | 0.002236 |
| iterator_range.test | RUN | 0.373447 | 0.978158 | 1.228252 | 0.002211 | 0.002221 | 0.002064 |
| joint_view.test | RUN | 0.502447 | 1.625737 | 1.858416 | 0.002125 | 0.002041 | 0.002197 |
| list_comparison.test | RUN | 0.289220 | 0.686858 | 0.890300 | 0.002038 | 0.002040 | 0.001883 |
| list_construction.test | RUN | 0.285726 | 0.675233 | 0.877216 | 0.001942 | 0.001833 | 0.002114 |
| list_copy.test | RUN | 0.419408 | 1.200410 | 1.516470 | 0.001875 | 0.002110 | 0.002053 |
| list_iterator.test | RUN | 0.288847 | 0.665935 | 0.869050 | 0.001792 | 0.001941 | 0.002028 |
| list_hash.test | RUN | 0.393891 | 1.290944 | 1.230766 | 0.001940 | 0.002138 | 0.002198 |
| list_make.test | RUN | 0.299927 | 0.740579 | 0.934574 | 0.001898 | 0.001904 | 0.002054 |
| list_misc.test | RUN | 0.385719 | 0.887586 | 1.133558 | 0.001824 | 0.002060 | 0.002047 |
| list_mutate.test | RUN | 0.269399 | 0.586380 | 0.783664 | 0.002008 | 0.002248 | 0.001928 |
| list_nest.test | RUN | 0.528025 | 1.619677 | 2.143411 | 0.001548 | 0.001998 | 0.002026 |
| list_tie.test | RUN | 0.295685 | 0.663222 | 0.901635 | 0.001916 | 0.001886 | 0.002150 |
| list_value_at.test | RUN | 0.272614 | 0.640869 | 0.831486 | 0.002031 | 0.001948 | 0.002181 |
| deque_comparison.test | RUN | 0.300814 | 0.728635 | 0.886113 | 0.001920 | 0.001830 | 0.002128 |
| deque_construction.test | RUN | 0.289832 | 0.655237 | 0.890393 | 0.002056 | 0.002131 | 0.002132 |
| deque_copy.test | RUN | 0.407270 | 1.127009 | 1.388085 | 0.001855 | 0.002106 | 0.001808 |
| deque_iterator.test | RUN | 0.281108 | 0.706951 | 0.857666 | 0.001950 | 0.001893 | 0.002122 |
| deque_hash.test | RUN | 0.399852 | 1.232532 | 1.249042 | 0.001838 | 0.002148 | 0.002224 |
| deque_is_constructible.test | COMPILE | 0.157896 | 0.311022 | 0.418693 | — | — | — |
| deque_make.test | RUN | 0.296639 | 0.709754 | 0.900095 | 0.002042 | 0.001788 | 0.002163 |
| deque_misc.test | RUN | 0.372711 | 0.845085 | 1.160742 | 0.001552 | 0.001822 | 0.001864 |
| deque_move.test | RUN | 0.293177 | 0.734087 | 0.904816 | 0.001741 | 0.001956 | 0.001841 |
| deque_mutate.test | RUN | 0.271247 | 0.598047 | 0.757480 | 0.001882 | 0.002092 | 0.002030 |
| deque_nest.test | RUN | 0.732614 | 2.612415 | 3.400651 | 0.002052 | 0.002126 | 0.002006 |
| deque_tie.test | RUN | 0.271467 | 0.633048 | 0.817687 | 0.001880 | 0.002210 | 0.001648 |
| deque_value_at.test | RUN | 0.272016 | 0.598115 | 0.803677 | 0.001763 | 0.001741 | 0.002052 |
| front_extended_deque.test | RUN | 0.388570 | 0.883282 | 1.265891 | 0.002109 | 0.002337 | 0.002162 |
| back_extended_deque.test | RUN | 0.378128 | 0.927166 | 1.211269 | 0.001840 | 0.002178 | 0.002120 |
| make_list.test | RUN | 0.301459 | 0.722457 | 0.959148 | 0.001882 | 0.002170 | 0.001992 |
| make_vector.test | RUN | 0.300523 | 0.712269 | 0.995600 | 0.002076 | 0.002178 | 0.002064 |
| map.test | RUN | 0.417956 | 1.105685 | 1.339014 | 0.002158 | 0.001860 | 0.002130 |
| map_comparison.test | RUN | 0.304054 | 0.711220 | 0.957195 | 0.001919 | 0.001918 | 0.001770 |
| map_construction.test | RUN | 0.299134 | 0.691607 | 0.932581 | 0.001840 | 0.002008 | 0.002025 |
| map_copy.test | RUN | 0.350734 | 0.852583 | 1.126939 | 0.002061 | 0.002092 | 0.002068 |
| map_misc.test | RUN | 0.381746 | 0.880816 | 1.119008 | 0.001716 | 0.002090 | 0.001912 |
| map_move.test | RUN | 0.306471 | 0.735738 | 0.898663 | 0.001573 | 0.001902 | 0.002036 |
| map_mutate.test | RUN | 0.274083 | 0.615026 | 0.783058 | 0.001884 | 0.001795 | 0.002154 |
| map_tie.test | RUN | 0.282454 | 0.586289 | 0.797016 | 0.002037 | 0.002012 | 0.002055 |
| nil.test | RUN | 0.192850 | 0.416256 | 0.530457 | 0.001774 | 0.002149 | 0.002159 |
| nview.test | RUN | 0.366975 | 0.850535 | 1.171430 | 0.002048 | 0.002162 | 0.002110 |
| reverse_view.test | RUN | 0.489800 | 1.418596 | 1.742346 | 0.001952 | 0.002131 | 0.001854 |
| segmented_iterator_range.test | RUN | 0.563044 | 1.662964 | 2.157706 | 0.002014 | 0.002017 | 0.002019 |
| set.test | RUN | 0.360598 | 0.941660 | 1.184956 | 0.002095 | 0.002173 | 0.001799 |
| single_view.test | RUN | 0.334281 | 0.870243 | 1.111758 | 0.002110 | 0.002073 | 0.002030 |
| std_pair.test | RUN | 0.427296 | 1.102991 | 1.365405 | 0.001942 | 0.002006 | 0.002036 |
| boost_array.test | RUN | 0.354313 | 0.757665 | 1.074145 | 0.001970 | 0.002188 | 0.002086 |
| array.test | RUN | 0.347230 | 0.783073 | 1.027997 | 0.002088 | 0.001879 | 0.002128 |
| std_array.test | RUN | 0.345184 | 0.777447 | 1.052491 | 0.001866 | 0.001790 | 0.002154 |
| tuple_comparison.test | RUN | 0.310029 | 0.727188 | 0.967134 | 0.001818 | 0.001953 | 0.002106 |
| tuple_construction.test | RUN | 0.313136 | 0.720345 | 0.961796 | 0.002026 | 0.002011 | 0.002130 |
| tuple_conversion.test | RUN | 0.642924 | 2.199387 | 3.098045 | 0.001788 | 0.002158 | 0.001727 |
| tuple_copy.test | RUN | 0.451182 | 1.321905 | 1.640812 | 0.002102 | 0.001998 | 0.002002 |
| tuple_element.test | RUN | 0.294479 | 0.646369 | 0.923395 | 0.001868 | 0.001838 | 0.002098 |
| tuple_make.test | RUN | 0.320918 | 0.760173 | 1.011523 | 0.001982 | 0.002013 | 0.001762 |
| tuple_misc.test | RUN | 0.394927 | 0.939197 | 1.271204 | 0.002093 | 0.001998 | 0.002004 |
| tuple_mutate.test | RUN | 0.282751 | 0.617638 | 0.858397 | 0.002136 | 0.002001 | 0.001983 |
| tuple_nest.test | RUN | 1.030495 | 4.441662 | 5.841408 | 0.001976 | 0.001957 | 0.002020 |
| tuple_hash.test | RUN | 0.406664 | 1.270380 | 1.296931 | 0.002048 | 0.001930 | 0.001990 |
| tuple_tie.test | RUN | 0.310864 | 0.715726 | 0.980836 | 0.002161 | 0.002040 | 0.001876 |
| tuple_traits__maybe_variadic.test | RUN | 0.322772 | 0.822713 | 1.026943 | 0.001952 | 0.002066 | 0.001867 |
| tuple_traits__no_variadic.test | RUN | 0.366721 | 0.834906 | 1.077109 | 0.002132 | 0.002220 | 0.002078 |
| transform_view.test | RUN | 0.483947 | 1.392184 | 1.689965 | 0.001629 | 0.002036 | 0.002036 |
| identity_view.test | RUN | 0.456768 | 1.288532 | 1.630525 | 0.001806 | 0.001840 | 0.002051 |
| vector_comparison.test | RUN | 0.296680 | 0.745678 | 0.900830 | 0.002076 | 0.001928 | 0.002096 |
| vector_construction.test | RUN | 0.297038 | 0.659079 | 0.968728 | 0.002026 | 0.002100 | 0.001954 |
| vector_conversion.test | RUN | 0.740707 | 2.903779 | 3.990747 | 0.002124 | 0.001974 | 0.002038 |
| vector_copy.test | RUN | 0.434096 | 1.274668 | 1.667774 | 0.002060 | 0.002122 | 0.001923 |
| vector_iterator.test | RUN | 0.284511 | 0.712028 | 0.856867 | 0.001956 | 0.001868 | 0.002172 |
| vector_make.test | RUN | 0.313400 | 0.729294 | 0.921685 | 0.001826 | 0.001789 | 0.002120 |
| vector_misc.test | RUN | 0.381992 | 0.926765 | 1.151941 | 0.001974 | 0.001892 | 0.001820 |
| vector_move.test | RUN | 0.299406 | 0.717417 | 0.930238 | 0.001613 | 0.001876 | 0.002183 |
| vector_mutate.test | RUN | 0.272542 | 0.585688 | 0.808332 | 0.001798 | 0.002071 | 0.002129 |
| vector_n.test | RUN | 0.335416 | 0.754898 | 1.067968 | 0.002176 | 0.002198 | 0.002100 |
| vector_nest.test | RUN | 1.058898 | 4.637763 | 5.849073 | 0.002116 | 0.001806 | 0.001913 |
| vector_hash.test | RUN | 0.393629 | 1.242856 | 1.212286 | 0.002141 | 0.002102 | 0.002167 |
| vector_tie.test | RUN | 0.277143 | 0.662007 | 0.894615 | 0.001937 | 0.001840 | 0.001851 |
| vector_traits__maybe_variadic.test | RUN | 0.301075 | 0.806042 | 0.920775 | 0.002216 | 0.001939 | 0.002164 |
| vector_traits__no_variadic.test | RUN | 0.332721 | 0.801332 | 0.985931 | 0.001833 | 0.001800 | 0.001908 |
| vector_value_at.test | RUN | 0.278820 | 0.604428 | 0.860584 | 0.001780 | 0.002052 | 0.001942 |
| zip_view.test | RUN | 0.550952 | 1.438059 | 2.082618 | 0.002000 | 0.001931 | 0.001902 |
| zip_view2.test | RUN | 0.442604 | 1.141728 | 1.603956 | 0.001993 | 0.001838 | 0.001835 |
| zip_view_ignore.test | RUN | 0.421168 | 1.091432 | 1.454754 | 0.001922 | 0.001748 | 0.002063 |
| repetitive_view.test | RUN | 0.718245 | 1.957776 | 2.759907 | 0.002132 | 0.002100 | 0.002108 |
| deduce_sequence.test | RUN | 0.353025 | 0.827335 | 1.073269 | 0.001948 | 0.001704 | 0.001854 |
| adapt_adt_named.test | RUN | 0.402519 | 1.157696 | 1.332697 | 0.001796 | 0.002260 | 0.002138 |
| adapt_adt_named_empty.test | RUN | 0.357146 | 0.920956 | 1.100796 | 0.001980 | 0.002070 | 0.002242 |
| adapt_adt.test | RUN | 0.459692 | 1.486811 | 1.646167 | 0.001850 | 0.002206 | 0.002167 |
| adapt_adt_empty.test | RUN | 0.351321 | 0.906367 | 1.096907 | 0.002095 | 0.002196 | 0.002150 |
| adapt_assoc_adt_named.test | RUN | 0.456906 | 1.157509 | 1.456503 | 0.002000 | 0.002025 | 0.001828 |
| adapt_assoc_adt_named_empty.test | RUN | 0.372275 | 0.890645 | 1.108960 | 0.002005 | 0.002284 | 0.001792 |
| adapt_assoc_adt.test | RUN | 0.461123 | 1.214106 | 1.558628 | 0.001836 | 0.001945 | 0.002004 |
| adapt_assoc_adt_empty.test | RUN | 0.356788 | 0.899012 | 1.123519 | 0.001942 | 0.002200 | 0.002155 |
| adapt_assoc_struct_named.test | RUN | 0.443815 | 1.147362 | 1.432968 | 0.001837 | 0.002135 | 0.002156 |
| adapt_assoc_struct_named_empty.test | RUN | 0.353399 | 0.892463 | 1.104903 | 0.001866 | 0.002016 | 0.002012 |
| adapt_assoc_struct.test | RUN | 0.399823 | 1.082059 | 1.348738 | 0.002154 | 0.002232 | 0.002098 |
| adapt_assoc_struct_empty.test | RUN | 0.352329 | 0.910870 | 1.089315 | 0.002153 | 0.002030 | 0.001965 |
| adapt_assoc_tpl_adt.test | RUN | 0.482213 | 1.251491 | 1.584076 | 0.002019 | 0.002206 | 0.002084 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.362185 | 0.900450 | 1.127055 | 0.001980 | 0.002160 | 0.002254 |
| adapt_assoc_tpl_struct.test | RUN | 0.400979 | 1.070330 | 1.291467 | 0.001832 | 0.001853 | 0.002159 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.347956 | 0.911101 | 1.144665 | 0.001982 | 0.002080 | 0.001986 |
| adapt_struct_named.test | RUN | 0.415146 | 1.124497 | 1.295782 | 0.002033 | 0.001835 | 0.002061 |
| adapt_struct_named_empty.test | RUN | 0.369125 | 0.926530 | 1.128869 | 0.001880 | 0.001916 | 0.001846 |
| adapt_struct.test | RUN | 0.433392 | 1.241529 | 1.505251 | 0.001908 | 0.002134 | 0.002163 |
| adapt_struct_empty.test | RUN | 0.352858 | 0.900818 | 1.112207 | 0.002048 | 0.002104 | 0.002192 |
| adapt_tpl_adt.test | RUN | 0.456073 | 1.441662 | 1.568267 | 0.001862 | 0.001878 | 0.002110 |
| adapt_tpl_adt_empty.test | RUN | 0.362860 | 0.930001 | 1.128641 | 0.002080 | 0.002074 | 0.002057 |
| adapt_tpl_struct.test | RUN | 0.373407 | 1.008939 | 1.216599 | 0.001790 | 0.002092 | 0.002046 |
| adapt_tpl_struct_empty.test | RUN | 0.356952 | 0.946397 | 1.114979 | 0.002156 | 0.002164 | 0.002027 |
| adt_attribute_proxy.test | RUN | 0.405632 | 0.895163 | 1.218826 | 0.002062 | 0.002226 | 0.002210 |
| define_struct.test | RUN | 0.486231 | 1.252953 | 1.558335 | 0.002126 | 0.001998 | 0.002140 |
| define_struct_empty.test | RUN | 0.418068 | 1.032187 | 1.268560 | 0.002004 | 0.002028 | 0.002132 |
| define_struct_move.test | RUN | 0.284091 | 0.584362 | 0.778698 | 0.001770 | 0.002208 | 0.001621 |
| define_struct_inline.test | RUN | 0.511089 | 1.475693 | 1.749292 | 0.002105 | 0.001937 | 0.002000 |
| define_struct_inline_empty.test | RUN | 0.436051 | 1.063704 | 1.254378 | 0.001832 | 0.002172 | 0.001863 |
| define_struct_inline_move.test | RUN | 0.275140 | 0.565386 | 0.803678 | 0.001898 | 0.002135 | 0.001912 |
| define_assoc_struct.test | RUN | 0.472424 | 1.170879 | 1.520746 | 0.002092 | 0.002122 | 0.002228 |
| define_assoc_struct_empty.test | RUN | 0.419822 | 1.027406 | 1.284297 | 0.002016 | 0.002038 | 0.002148 |
| define_assoc_struct_move.test | RUN | 0.272895 | 0.597795 | 0.772821 | 0.001707 | 0.001810 | 0.002135 |
| define_tpl_struct.test | RUN | 0.458765 | 1.217475 | 1.503350 | 0.002032 | 0.002229 | 0.001784 |
| define_tpl_struct_empty.test | RUN | 0.428250 | 1.074502 | 1.306473 | 0.002078 | 0.001688 | 0.001918 |
| define_tpl_struct_move.test | RUN | 0.279693 | 0.574812 | 0.779536 | 0.002078 | 0.002204 | 0.002037 |
| define_tpl_struct_inline.test | RUN | 0.483633 | 1.434576 | 1.647074 | 0.001856 | 0.002136 | 0.002110 |
| define_tpl_struct_inline_empty.test | RUN | 0.416520 | 1.077679 | 1.285991 | 0.001863 | 0.002004 | 0.002096 |
| define_tpl_struct_inline_move.test | RUN | 0.286097 | 0.573497 | 0.795397 | 0.001991 | 0.002096 | 0.002102 |
| define_assoc_tpl_struct.test | RUN | 0.468452 | 1.203067 | 1.555716 | 0.001868 | 0.002236 | 0.002051 |
| define_assoc_tpl_struct_empty.test | RUN | 0.418922 | 1.035548 | 1.277654 | 0.002088 | 0.001898 | 0.001950 |
| define_assoc_tpl_struct_move.test | RUN | 0.282923 | 0.591151 | 0.790958 | 0.001902 | 0.001925 | 0.002140 |
| std_tuple.test | RUN | 0.287052 | 0.659459 | 0.854801 | 0.001753 | 0.001875 | 0.002048 |
| std_tuple_iterator.test | RUN | 0.282881 | 0.699671 | 0.887115 | 0.001803 | 0.002234 | 0.001920 |
| ref_vector.test | RUN | 0.317682 | 0.716212 | 0.898257 | 0.001931 | 0.002030 | 0.002090 |
| flatten_view.test | RUN | 0.333296 | 0.873212 | 1.123756 | 0.001958 | 0.002010 | 0.001752 |
| github-159.test | COMPILE | 0.154647 | 0.322711 | 0.412133 | — | — | — |
| github-176.test | RUN | 0.318101 | 0.786123 | 0.932587 | 0.001934 | 0.002121 | 0.002174 |
| size.test | COMPILE | 0.272893 | 0.548352 | 0.748230 | — | — | — |
| fused.test | RUN | 0.373116 | 0.836628 | 1.115305 | 0.002028 | 0.001976 | 0.002000 |
| fused_function_object.test | RUN | 0.279619 | 0.627817 | 0.852075 | 0.001740 | 0.001804 | 0.002059 |
| fused_procedure.test | RUN | 0.360527 | 0.796008 | 1.060973 | 0.001968 | 0.002024 | 0.002083 |
| unfused.test | RUN | 0.290505 | 0.641242 | 0.852154 | 0.001796 | 0.002191 | 0.002106 |
| unfused_typed.test | RUN | 0.298205 | 0.702605 | 0.912253 | 0.002100 | 0.002074 | 0.002124 |
| make_fused.test | RUN | 0.385112 | 0.829307 | 1.078198 | 0.001978 | 0.001802 | 0.002154 |
| make_fused_function_object.test | RUN | 0.285163 | 0.643886 | 0.832702 | 0.002052 | 0.001943 | 0.001866 |
| make_fused_procedure.test | RUN | 0.363043 | 0.786003 | 1.060681 | 0.002023 | 0.002126 | 0.002445 |
| make_unfused.test | RUN | 0.285951 | 0.657590 | 0.850195 | 0.002116 | 0.002172 | 0.002082 |
| invoke.test | RUN | 0.697296 | 2.308663 | 2.898126 | 0.001868 | 0.001860 | 0.002054 |
| invoke_function_object.test | RUN | 0.360635 | 0.834940 | 1.087064 | 0.002000 | 0.002018 | 0.001966 |
| invoke_procedure.test | RUN | 0.573024 | 1.765318 | 2.219807 | 0.001862 | 0.001816 | 0.001764 |
| swap.test | RUN | 0.440835 | 1.024662 | 1.329926 | 0.001940 | 0.002127 | 0.002096 |
| is_sequence.test | COMPILE | 0.074105 | 0.154251 | 0.179042 | — | — | — |
| is_view.test | COMPILE | 0.074705 | 0.155648 | 0.178182 | — | — | — |
| pair_deque.test | COMPILE | 0.157519 | 0.333088 | 0.398828 | — | — | — |
| pair_list.test | COMPILE | 0.154935 | 0.327845 | 0.408437 | — | — | — |
| pair_map.test | COMPILE | 0.162267 | 0.346189 | 0.433751 | — | — | — |
| pair_set.test | COMPILE | 0.166988 | 0.340367 | 0.426028 | — | — | — |
| pair_vector.test | COMPILE | 0.159484 | 0.337340 | 0.400987 | — | — | — |
| pair_nest.test | COMPILE | 0.069953 | 0.138112 | 0.177051 | — | — | — |
| index_sequence.test | COMPILE | 0.057945 | 0.099719 | 0.124625 | — | — | — |
| and.test | COMPILE | 0.045495 | 0.074386 | 0.085695 | — | — | — |
| tag_of.test | COMPILE | 0.072657 | 0.145368 | 0.159542 | — | — | — |
| unused.test | COMPILE | 0.040733 | 0.094209 | 0.104889 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.072230 | 0.145099 | 0.166231 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.050986 | 0.117383 | 0.124031 | — | — | — |
| quick.test | RUN | 0.207352 | 0.476055 | 0.523790 | 0.000674 | 0.001586 | 0.001468 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.995×, 1.010× | 0.999× |
| clang | 1.013× | 1.017×, 1.009× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001338s | 0.001317s | 0.001380s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001322s | 0.001316s | 0.001328s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001301s | 0.001318s | 0.001329s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001311s | 0.001272s | 0.001307s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001302s | 0.001292s | 0.001338s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001318s | 0.001300s | 0.001342s | byte equality observed |
| adapt_assoc_adt_named.test | 8 | 0.001306s | 0.001334s | 0.001324s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001309s | 0.001319s | 0.001347s | byte equality observed |
| adapt_assoc_struct.test | 9 | 0.001317s | 0.001332s | 0.001326s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001317s | 0.001308s | 0.001289s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001319s | 0.001341s | 0.001298s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001353s | 0.001347s | 0.001316s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001362s | 0.001360s | 0.001347s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001294s | 0.001334s | 0.001320s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001328s | 0.001319s | 0.001339s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001296s | 0.001271s | 0.001333s | byte equality observed |
| adapt_struct.test | 9 | 0.001304s | 0.001315s | 0.001357s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001303s | 0.001299s | 0.001292s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001292s | 0.001325s | 0.001301s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001303s | 0.001318s | 0.001283s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001305s | 0.001279s | 0.001326s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001293s | 0.001306s | 0.001306s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001277s | 0.001322s | 0.001287s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001277s | 0.001296s | 0.001297s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001257s | 0.001307s | 0.001312s | byte equality observed |
| all.test | 10 | 0.001273s | 0.001278s | 0.001283s | byte equality observed |
| any.test | 10 | 0.001266s | 0.001266s | 0.001252s | byte equality observed |
| array.test | 10 | 0.001285s | 0.001287s | 0.001290s | byte equality observed |
| as_deque.test | 10 | 0.001269s | 0.001283s | 0.001292s | byte equality observed |
| as_list.test | 5 | 0.001303s | 0.001353s | 0.001335s | byte equality observed |
| as_map.test | 10 | 0.001339s | 0.001344s | 0.001347s | byte equality observed |
| as_map_assoc.test | 10 | 0.001308s | 0.001330s | 0.001333s | byte equality observed |
| as_set.test | 10 | 0.001335s | 0.001328s | 0.001355s | byte equality observed |
| as_vector.test | 10 | 0.001324s | 0.001366s | 0.001357s | byte equality observed |
| back_extended_deque.test | 10 | 0.001288s | 0.001263s | 0.001289s | byte equality observed |
| boost_array.test | 10 | 0.001294s | 0.001254s | 0.001308s | byte equality observed |
| boost_tuple.test | 9 | 0.001311s | 0.001278s | 0.001326s | byte equality observed |
| boost_tuple_iterator.test | 6 | 0.001286s | 0.001254s | 0.001288s | byte equality observed |
| clear.test | 10 | 0.001324s | 0.001333s | 0.001333s | byte equality observed |
| cons.test | 10 | 0.001336s | 0.001387s | 0.001358s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001274s | 0.001304s | 0.001297s | byte equality observed |
| convert_deque.test | 10 | 0.001272s | 0.001267s | 0.001298s | byte equality observed |
| convert_list.test | 10 | 0.001268s | 0.001306s | 0.001301s | byte equality observed |
| convert_std_pair.test | 10 | 0.001279s | 0.001289s | 0.001290s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001274s | 0.001322s | 0.001271s | byte equality observed |
| convert_vector.test | 10 | 0.001277s | 0.001285s | 0.001264s | byte equality observed |
| copy.test | 10 | 0.001269s | 0.001281s | 0.001244s | byte equality observed |
| count.test | 10 | 0.001278s | 0.001296s | 0.001236s | byte equality observed |
| count_if.test | 10 | 0.001262s | 0.001285s | 0.001278s | byte equality observed |
| deduce_sequence.test | 10 | 0.001255s | 0.001256s | 0.001281s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001299s | 0.001345s | 0.001298s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001315s | 0.001302s | 0.001297s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001296s | 0.001352s | 0.001304s | byte equality observed |
| define_assoc_tpl_struct.test | 8 | 0.001280s | 0.001279s | 0.001338s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001297s | 0.001297s | 0.001317s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001262s | 0.001290s | 0.001260s | byte equality observed |
| define_struct.test | 10 | 0.001339s | 0.001309s | 0.001352s | byte equality observed |
| define_struct_empty.test | 8 | 0.001330s | 0.001331s | 0.001313s | byte equality observed |
| define_struct_inline.test | 10 | 0.001315s | 0.001346s | 0.001363s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001319s | 0.001299s | 0.001300s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001271s | 0.001293s | 0.001318s | byte equality observed |
| define_struct_move.test | 10 | 0.001270s | 0.001278s | 0.001281s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001342s | 0.001278s | 0.001315s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001318s | 0.001288s | 0.001284s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001310s | 0.001324s | 0.001355s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001313s | 0.001310s | 0.001313s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001233s | 0.001296s | 0.001299s | byte equality observed |
| define_tpl_struct_move.test | 8 | 0.001275s | 0.001292s | 0.001332s | byte equality observed |
| deque_comparison.test | 8 | 0.001274s | 0.001283s | 0.001286s | byte equality observed |
| deque_construction.test | 8 | 0.001269s | 0.001259s | 0.001310s | byte equality observed |
| deque_copy.test | 10 | 0.001284s | 0.001311s | 0.001313s | byte equality observed |
| deque_hash.test | 10 | 0.001301s | 0.001276s | 0.001330s | byte equality observed |
| deque_iterator.test | 10 | 0.001290s | 0.001294s | 0.001316s | byte equality observed |
| deque_make.test | 10 | 0.001263s | 0.001348s | 0.001275s | byte equality observed |
| deque_misc.test | 9 | 0.001295s | 0.001317s | 0.001316s | byte equality observed |
| deque_move.test | 10 | 0.001288s | 0.001288s | 0.001330s | byte equality observed |
| deque_mutate.test | 10 | 0.001286s | 0.001277s | 0.001254s | byte equality observed |
| deque_nest.test | 10 | 0.001263s | 0.001268s | 0.001264s | byte equality observed |
| deque_tie.test | 10 | 0.001275s | 0.001284s | 0.001267s | byte equality observed |
| deque_value_at.test | 10 | 0.001284s | 0.001258s | 0.001264s | byte equality observed |
| erase.test | 10 | 0.001312s | 0.001353s | 0.001348s | byte equality observed |
| erase_key.test | 10 | 0.001337s | 0.001298s | 0.001332s | byte equality observed |
| filter.test | 10 | 0.001302s | 0.001274s | 0.001342s | byte equality observed |
| filter_if.test | 10 | 0.001355s | 0.001326s | 0.001326s | byte equality observed |
| filter_view.test | 10 | 0.001328s | 0.001323s | 0.001344s | byte equality observed |
| find.test | 10 | 0.001340s | 0.001387s | 0.001346s | byte equality observed |
| find_if.test | 10 | 0.001317s | 0.001318s | 0.001324s | byte equality observed |
| flatten.test | 10 | 0.001306s | 0.001331s | 0.001308s | byte equality observed |
| flatten_view.test | 10 | 0.001307s | 0.001301s | 0.001354s | byte equality observed |
| fold.test | 10 | 0.001315s | 0.001305s | 0.001345s | byte equality observed |
| for_each.test | 10 | 0.001311s | 0.001321s | 0.001333s | byte equality observed |
| front_extended_deque.test | 10 | 0.001275s | 0.001264s | 0.001304s | byte equality observed |
| fused.test | 10 | 0.001255s | 0.001302s | 0.001264s | byte equality observed |
| fused_function_object.test | 10 | 0.001303s | 0.001252s | 0.001289s | byte equality observed |
| fused_procedure.test | 9 | 0.001250s | 0.001253s | 0.001262s | byte equality observed |
| github-176.test | 9 | 0.001247s | 0.001347s | 0.001252s | byte equality observed |
| hash.test | 7 | 0.001262s | 0.001307s | 0.001314s | byte equality observed |
| identity_view.test | 10 | 0.001279s | 0.001340s | 0.001331s | byte equality observed |
| insert.test | 8 | 0.001330s | 0.001375s | 0.001377s | byte equality observed |
| insert_range.test | 10 | 0.001338s | 0.001339s | 0.001329s | byte equality observed |
| invoke.test | 9 | 0.001265s | 0.001299s | 0.001329s | byte equality observed |
| invoke_function_object.test | 10 | 0.001268s | 0.001259s | 0.001321s | byte equality observed |
| invoke_procedure.test | 10 | 0.001280s | 0.001253s | 0.001288s | byte equality observed |
| io.test | 10 | 0.001437s | 0.001461s | 0.001434s | byte equality observed |
| iter_fold.test | 10 | 0.001310s | 0.001319s | 0.001333s | byte equality observed |
| iterator_range.test | 10 | 0.001330s | 0.001346s | 0.001334s | byte equality observed |
| join.test | 10 | 0.001255s | 0.001348s | 0.001300s | byte equality observed |
| joint_view.test | 10 | 0.001358s | 0.001359s | 0.001338s | byte equality observed |
| list_comparison.test | 10 | 0.001249s | 0.001262s | 0.001290s | byte equality observed |
| list_construction.test | 10 | 0.001283s | 0.001295s | 0.001292s | byte equality observed |
| list_copy.test | 10 | 0.001284s | 0.001282s | 0.001309s | byte equality observed |
| list_hash.test | 10 | 0.001281s | 0.001301s | 0.001288s | byte equality observed |
| list_iterator.test | 10 | 0.001258s | 0.001263s | 0.001272s | byte equality observed |
| list_make.test | 10 | 0.001263s | 0.001311s | 0.001308s | byte equality observed |
| list_misc.test | 10 | 0.001270s | 0.001278s | 0.001251s | byte equality observed |
| list_mutate.test | 10 | 0.001283s | 0.001273s | 0.001299s | byte equality observed |
| list_nest.test | 10 | 0.001289s | 0.001305s | 0.001275s | byte equality observed |
| list_tie.test | 10 | 0.001277s | 0.001267s | 0.001276s | byte equality observed |
| list_value_at.test | 10 | 0.001295s | 0.001268s | 0.001301s | byte equality observed |
| make_fused.test | 10 | 0.001277s | 0.001301s | 0.001276s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001261s | 0.001276s | 0.001326s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001245s | 0.001264s | 0.001304s | byte equality observed |
| make_list.test | 10 | 0.001296s | 0.001308s | 0.001312s | byte equality observed |
| make_unfused.test | 10 | 0.001294s | 0.001241s | 0.001324s | byte equality observed |
| make_vector.test | 9 | 0.001260s | 0.001267s | 0.001267s | byte equality observed |
| map.test | 10 | 0.001307s | 0.001313s | 0.001315s | byte equality observed |
| map_comparison.test | 10 | 0.001249s | 0.001335s | 0.001307s | byte equality observed |
| map_construction.test | 10 | 0.001246s | 0.001287s | 0.001293s | byte equality observed |
| map_copy.test | 10 | 0.001302s | 0.001256s | 0.001324s | byte equality observed |
| map_misc.test | 10 | 0.001284s | 0.001279s | 0.001319s | byte equality observed |
| map_move.test | 10 | 0.001308s | 0.001307s | 0.001318s | byte equality observed |
| map_mutate.test | 10 | 0.001286s | 0.001281s | 0.001248s | byte equality observed |
| map_tie.test | 10 | 0.001282s | 0.001248s | 0.001263s | byte equality observed |
| move.test | 10 | 0.001297s | 0.001292s | 0.001276s | byte equality observed |
| nil.test | 10 | 0.001272s | 0.001272s | 0.001277s | byte equality observed |
| none.test | 8 | 0.001292s | 0.001274s | 0.001304s | byte equality observed |
| nview.test | 9 | 0.001309s | 0.001320s | 0.001321s | byte equality observed |
| pop_back.test | 10 | 0.001361s | 0.001352s | 0.001390s | byte equality observed |
| pop_front.test | 10 | 0.001357s | 0.001330s | 0.001353s | byte equality observed |
| push_back.test | 10 | 0.001408s | 0.001313s | 0.001353s | byte equality observed |
| push_front.test | 10 | 0.001344s | 0.001320s | 0.001362s | byte equality observed |
| quick.test | 10 | 0.000617s | 0.001236s | 0.001258s | byte equality observed |
| ref_vector.test | 10 | 0.001302s | 0.001290s | 0.001291s | byte equality observed |
| remove.test | 10 | 0.001331s | 0.001344s | 0.001328s | byte equality observed |
| remove_if.test | 10 | 0.001339s | 0.001326s | 0.001304s | byte equality observed |
| repetitive_view.test | 10 | 0.001260s | 0.001260s | 0.001287s | byte equality observed |
| replace.test | 10 | 0.001287s | 0.001289s | 0.001344s | byte equality observed |
| replace_if.test | 10 | 0.001319s | 0.001307s | 0.001365s | byte equality observed |
| reverse.test | 10 | 0.001333s | 0.001320s | 0.001309s | byte equality observed |
| reverse_fold.test | 10 | 0.001326s | 0.001293s | 0.001383s | byte equality observed |
| reverse_iter_fold.test | 8 | 0.001322s | 0.001301s | 0.001341s | byte equality observed |
| reverse_view.test | 8 | 0.001291s | 0.001262s | 0.001303s | byte equality observed |
| segmented_find.test | 7 | 0.001282s | 0.001249s | 0.001320s | byte equality observed |
| segmented_find_if.test | 10 | 0.001265s | 0.001281s | 0.001319s | byte equality observed |
| segmented_fold.test | 10 | 0.001286s | 0.001301s | 0.001308s | byte equality observed |
| segmented_for_each.test | 10 | 0.001302s | 0.001362s | 0.001331s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001308s | 0.001332s | 0.001389s | byte equality observed |
| set.test | 10 | 0.001303s | 0.001339s | 0.001327s | byte equality observed |
| single_view.test | 10 | 0.001337s | 0.001332s | 0.001294s | byte equality observed |
| std_array.test | 10 | 0.001293s | 0.001371s | 0.001323s | byte equality observed |
| std_pair.test | 10 | 0.001335s | 0.001289s | 0.001316s | byte equality observed |
| std_tuple.test | 10 | 0.001289s | 0.001277s | 0.001278s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001261s | 0.001263s | 0.001268s | byte equality observed |
| swap.test | 10 | 0.001280s | 0.001301s | 0.001281s | byte equality observed |
| transform.test | 10 | 0.001315s | 0.001286s | 0.001316s | byte equality observed |
| transform_view.test | 10 | 0.001359s | 0.001349s | 0.001370s | byte equality observed |
| tuple_comparison.test | 10 | 0.001279s | 0.001288s | 0.001279s | byte equality observed |
| tuple_construction.test | 10 | 0.001273s | 0.001309s | 0.001299s | byte equality observed |
| tuple_conversion.test | 10 | 0.001281s | 0.001284s | 0.001282s | byte equality observed |
| tuple_copy.test | 9 | 0.001279s | 0.001269s | 0.001297s | byte equality observed |
| tuple_element.test | 10 | 0.001273s | 0.001284s | 0.001322s | byte equality observed |
| tuple_hash.test | 9 | 0.001299s | 0.001280s | 0.001314s | byte equality observed |
| tuple_make.test | 10 | 0.001301s | 0.001291s | 0.001293s | byte equality observed |
| tuple_misc.test | 10 | 0.001278s | 0.001299s | 0.001260s | byte equality observed |
| tuple_mutate.test | 9 | 0.001259s | 0.001265s | 0.001273s | byte equality observed |
| tuple_nest.test | 10 | 0.001263s | 0.001236s | 0.001284s | byte equality observed |
| tuple_tie.test | 10 | 0.001268s | 0.001311s | 0.001319s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001256s | 0.001267s | 0.001263s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001320s | 0.001269s | 0.001276s | byte equality observed |
| unfused.test | 10 | 0.001267s | 0.001252s | 0.001309s | byte equality observed |
| unfused_typed.test | 10 | 0.001260s | 0.001273s | 0.001310s | byte equality observed |
| vector_comparison.test | 10 | 0.001279s | 0.001246s | 0.001292s | byte equality observed |
| vector_construction.test | 10 | 0.001274s | 0.001273s | 0.001307s | byte equality observed |
| vector_conversion.test | 10 | 0.001260s | 0.001282s | 0.001312s | byte equality observed |
| vector_copy.test | 10 | 0.001282s | 0.001303s | 0.001297s | byte equality observed |
| vector_hash.test | 10 | 0.001267s | 0.001312s | 0.001283s | byte equality observed |
| vector_iterator.test | 10 | 0.001289s | 0.001246s | 0.001333s | byte equality observed |
| vector_make.test | 10 | 0.001309s | 0.001262s | 0.001258s | byte equality observed |
| vector_misc.test | 10 | 0.001278s | 0.001266s | 0.001258s | byte equality observed |
| vector_move.test | 10 | 0.001306s | 0.001281s | 0.001319s | byte equality observed |
| vector_mutate.test | 10 | 0.001263s | 0.001261s | 0.001246s | byte equality observed |
| vector_n.test | 10 | 0.001315s | 0.001301s | 0.001322s | byte equality observed |
| vector_nest.test | 10 | 0.001283s | 0.001259s | 0.001267s | byte equality observed |
| vector_tie.test | 10 | 0.001316s | 0.001266s | 0.001284s | byte equality observed |
| vector_traits__maybe_variadic.test | 8 | 0.001277s | 0.001334s | 0.001318s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001283s | 0.001279s | 0.001281s | byte equality observed |
| vector_value_at.test | 10 | 0.001284s | 0.001279s | 0.001309s | byte equality observed |
| zip.test | 10 | 0.001279s | 0.001242s | 0.001289s | byte equality observed |
| zip2.test | 10 | 0.001242s | 0.001269s | 0.001273s | byte equality observed |
| zip_ignore.test | 10 | 0.001267s | 0.001248s | 0.001305s | byte equality observed |
| zip_view.test | 10 | 0.001249s | 0.001301s | 0.001264s | byte equality observed |
| zip_view2.test | 10 | 0.001287s | 0.001251s | 0.001286s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001260s | 0.001272s | 0.001295s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
