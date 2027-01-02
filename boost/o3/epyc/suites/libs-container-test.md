# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.277095 | 28.973152 | 21.486174 | 0.004602 | 0.004872 | 0.005829 |
| vector_options_test.test | RUN | 0.273407 | 1.256659 | 0.840883 | 0.001728 | 0.001983 | 0.001809 |
| uses_allocator_test.test | RUN | 0.049606 | 0.102909 | 0.109699 | 0.000662 | 0.000732 | 0.001670 |
| uses_allocator_construction_test.test | RUN | 0.143844 | 0.374125 | 0.394825 | 0.001847 | 0.001734 | 0.001538 |
| unsynchronized_pool_resource_test.test | RUN | 0.177354 | 1.088829 | 0.527890 | 0.001698 | 0.001463 | 0.001611 |
| tree_test.test | RUN | 0.807652 | 4.255476 | 2.954994 | 0.001657 | 0.001736 | 0.001586 |
| throw_exception_test.test | RUN | 0.100366 | 0.238181 | 0.261045 | 0.001388 | 0.001660 | 0.001546 |
| synchronized_pool_resource_test.test | RUN | 0.191202 | 1.107425 | 0.513788 | 0.001788 | 0.001932 | 0.001695 |
| string_view_compat_test.test | RUN | 0.322345 | 2.231478 | 0.986597 | 0.001300 | 0.001854 | 0.001611 |
| string_test.test | RUN | 1.490216 | 8.781412 | 5.592981 | 0.012512 | 0.012487 | 0.011645 |
| string_options_test.test | RUN | 0.252672 | 1.853518 | 0.904317 | 0.001670 | 0.002013 | 0.001680 |
| static_vector_test.test | RUN | 1.394805 | 7.311671 | 5.848512 | 0.002310 | 0.002298 | 0.001962 |
| static_vector_options_test.test | RUN | 0.190865 | 0.480871 | 0.480330 | 0.001910 | 0.001924 | 0.001676 |
| stable_vector_test.test | RUN | 3.238557 | 15.937948 | 11.067437 | 0.024694 | 0.025724 | 0.024342 |
| small_vector_test.test | RUN | 2.179520 | 11.415395 | 7.873931 | 0.003046 | 0.003181 | 0.004176 |
| small_vector_options_test.test | RUN | 0.311407 | 1.318887 | 0.996665 | 0.001860 | 0.002145 | 0.001629 |
| slist_test.test | RUN | 1.843240 | 10.325170 | 6.828093 | 0.018336 | 0.019381 | 0.018601 |
| set_test.test | RUN | 2.606283 | 20.379119 | 12.352162 | 0.012147 | 0.011667 | 0.011902 |
| segtor_test.test | RUN | 3.691159 | 21.307968 | 14.418159 | 0.497648 | 0.441662 | 0.405941 |
| segtor_options_test.test | RUN | 0.211883 | 0.581289 | 0.607382 | 0.001673 | 0.001894 | 0.001652 |
| scoped_allocator_usage_test.test | RUN | 0.662405 | 3.158123 | 2.331471 | 0.001648 | 0.001810 | 0.001568 |
| scoped_allocator_adaptor_test.test | RUN | 0.321346 | 0.801546 | 1.015374 | 0.001698 | 0.001615 | 0.001538 |
| resource_adaptor_test.test | RUN | 0.165789 | 0.472184 | 0.433024 | 0.001733 | 0.001813 | 0.001537 |
| polymorphic_allocator_test.test | RUN | 0.133870 | 0.418361 | 0.341971 | 0.001677 | 0.001763 | 0.001372 |
| pmr_vector_test.test | RUN | 0.074862 | 0.160855 | 0.185132 | 0.000740 | 0.000816 | 0.001452 |
| pmr_string_test.test | RUN | 0.148741 | 0.331961 | 0.351755 | 0.000735 | 0.000838 | 0.001462 |
| pmr_stable_vector_test.test | RUN | 0.164666 | 0.532664 | 0.532716 | 0.001705 | 0.001535 | 0.001563 |
| pmr_small_vector_test.test | RUN | 0.089334 | 0.211701 | 0.227088 | 0.001456 | 0.001880 | 0.001533 |
| pmr_slist_test.test | RUN | 0.125924 | 0.707002 | 0.537913 | 0.001530 | 0.001649 | 0.001573 |
| pmr_set_test.test | RUN | 0.137705 | 0.369146 | 0.316081 | 0.001442 | 0.001856 | 0.001381 |
| pmr_nest_test.test | RUN | 0.104924 | 0.253667 | 0.247065 | 0.001485 | 0.001910 | 0.001528 |
| pmr_map_test.test | RUN | 0.135643 | 0.353393 | 0.365682 | 0.001477 | 0.001684 | 0.001529 |
| pmr_list_test.test | RUN | 0.096387 | 0.221188 | 0.261472 | 0.001376 | 0.001739 | 0.001457 |
| pmr_hub_test.test | RUN | 0.133412 | 0.309553 | 0.337027 | 0.001395 | 0.001751 | 0.001463 |
| pmr_flat_set_test.test | RUN | 0.103261 | 0.248480 | 0.254304 | 0.001666 | 0.001603 | 0.001416 |
| pmr_flat_map_test.test | RUN | 0.126978 | 0.296333 | 0.355097 | 0.001329 | 0.001589 | 0.001363 |
| pmr_devector_test.test | RUN | 0.082676 | 0.240412 | 0.245062 | 0.001572 | 0.001577 | 0.001651 |
| pmr_deque_test.test | RUN | 0.084331 | 0.208186 | 0.255949 | 0.001814 | 0.001773 | 0.001558 |
| pair_test.test | RUN | 0.208998 | 0.505309 | 0.515343 | 0.001402 | 0.001935 | 0.001471 |
| null_iterators_test.test | RUN | 0.312713 | 1.006266 | 0.927963 | 0.001606 | 0.001848 | 0.001605 |
| node_handle_test.test | RUN | 0.145171 | 1.177105 | 0.386672 | 0.001477 | 0.001968 | 0.001562 |
| node_allocator_test.test | RUN | 2.116246 | 13.056245 | 9.013163 | 0.008523 | 0.009106 | 0.008368 |
| new_delete_resource_test.test | RUN | 0.193383 | 0.698933 | 0.523126 | 0.002426 | 0.002569 | 0.002204 |
| nest_test.test | RUN | 0.466985 | 3.264675 | 1.843446 | 0.001616 | 0.002028 | 0.001623 |
| nest_api_test.test | RUN | 0.783430 | 6.531923 | 3.654018 | 0.002481 | 0.002620 | 0.002464 |
| monotonic_buffer_resource_test.test | RUN | 0.191074 | 1.351403 | 0.471963 | 0.001535 | 0.001812 | 0.001540 |
| memory_resource_test.test | RUN | 0.108059 | 0.360524 | 0.299276 | 0.001378 | 0.001877 | 0.001644 |
| map_test.test | RUN | 3.714317 | 22.889649 | 18.638929 | 0.008890 | 0.009935 | 0.008605 |
| list_test.test | RUN | 1.988547 | 11.967238 | 8.025503 | 0.019153 | 0.020117 | 0.018650 |
| is_constructible_test.test | RUN | 0.067556 | 0.134273 | 0.151017 | 0.000746 | 0.000836 | 0.001657 |
| insert_vs_emplace_test.test | RUN | 0.237315 | 0.906712 | 1.054946 | 0.001754 | 0.002063 | 0.001793 |
| hub_uses_allocator_test.test | RUN | 0.241189 | 0.743383 | 0.726790 | 0.001756 | 0.001848 | 0.001560 |
| hub_stability_test.test | RUN | 0.497781 | 3.870686 | 2.670076 | 0.001921 | 0.002072 | 0.001675 |
| hub_sort_test.test | RUN | 0.305469 | 1.595178 | 1.305738 | 0.468485 | 0.496252 | 0.450420 |
| hub_pocxx_test.test | RUN | 0.298092 | 2.063966 | 0.866889 | 0.001729 | 0.002010 | 0.001644 |
| hub_new_extended_alignment_test.test | RUN | 0.167390 | 0.615049 | 0.483227 | 0.001748 | 0.001968 | 0.001563 |
| hub_exception_safety_test.test | RUN | 0.653278 | 4.683102 | 2.668710 | 0.075991 | 0.081811 | 0.081288 |
| hub_empty_sort_test.test | RUN | 0.182150 | 0.557553 | 0.539693 | 0.001704 | 0.001800 | 0.001592 |
| hub_api_test.test | RUN | 2.021159 | 22.000667 | 8.275839 | 0.003333 | 0.003666 | 0.002965 |
| global_resource_test.test | RUN | 0.107473 | 0.367714 | 0.271112 | 0.001750 | 0.001916 | 0.001748 |
| flat_tree_test.test | RUN | 3.506823 | 28.444295 | 15.698004 | 0.001560 | 0.002061 | 0.001606 |
| flat_set_test.test | RUN | 4.260909 | 37.524964 | 20.406674 | 0.007170 | 0.006860 | 0.007084 |
| flat_set_adaptor_test.test | RUN | 3.193084 | 32.852182 | 15.732089 | 0.007100 | 0.006162 | 0.006708 |
| flat_map_test.test | RUN | 6.756298 | 53.325637 | 33.719353 | 0.008132 | 0.008312 | 0.007373 |
| flat_map_adaptor_test.test | RUN | 4.454085 | 38.640960 | 23.390296 | 0.007360 | 0.007609 | 0.007268 |
| explicit_inst_vector_test.test | RUN | 0.692081 | 5.318830 | 3.488406 | 0.001745 | 0.001734 | 0.001496 |
| explicit_inst_string_test.test | RUN | 1.004335 | 8.920640 | 4.776471 | 0.001713 | 0.001892 | 0.001556 |
| explicit_inst_static_vector_test.test | RUN | 0.096798 | 0.339590 | 0.308810 | 0.001603 | 0.001847 | 0.001511 |
| explicit_inst_stable_vector_test.test | RUN | 0.614245 | 3.282961 | 2.113054 | 0.001681 | 0.001822 | 0.001559 |
| explicit_inst_small_vector_test.test | RUN | 0.528338 | 2.948536 | 2.059325 | 0.001570 | 0.001754 | 0.001461 |
| explicit_inst_slist_test.test | RUN | 0.384124 | 2.705977 | 1.554682 | 0.001604 | 0.001775 | 0.001428 |
| explicit_inst_set_test.test | RUN | 0.520957 | 3.115296 | 1.782699 | 0.001715 | 0.001978 | 0.001485 |
| explicit_inst_map_test.test | RUN | 0.581687 | 3.259019 | 1.993898 | 0.001699 | 0.001998 | 0.001658 |
| explicit_inst_list_test.test | RUN | 0.135766 | 0.763654 | 0.509774 | 0.001840 | 0.001791 | 0.001576 |
| explicit_inst_flat_set_test.test | RUN | 2.817198 | 23.394850 | 12.272904 | 0.002042 | 0.001783 | 0.001609 |
| explicit_inst_flat_map_test.test | RUN | 3.136960 | 24.546134 | 13.819772 | 0.001638 | 0.001594 | 0.001423 |
| explicit_inst_devector_test.test | RUN | 0.384357 | 2.795299 | 1.693366 | 0.001714 | 0.001778 | 0.001528 |
| explicit_inst_deque_test.test | RUN | 0.418040 | 3.028885 | 1.794578 | 0.001761 | 0.001857 | 0.001658 |
| devector_test.test | RUN | 6.075724 | 34.962402 | 25.155901 | 0.003120 | 0.003622 | 0.003773 |
| devector_options_test.test | RUN | 0.288177 | 1.670644 | 0.995076 | 0.001950 | 0.002010 | 0.001859 |
| deque_test.test | RUN | 3.574034 | 23.632081 | 13.471426 | 0.352323 | 0.315204 | 0.328055 |
| deque_options_test.test | RUN | 0.210693 | 0.662535 | 0.666385 | 0.001505 | 0.001923 | 0.001650 |
| copy_move_algo_test.test | RUN | 0.190235 | 0.736940 | 0.595980 | 0.002032 | 0.002034 | 0.001806 |
| common_iterator_test.test | RUN | 0.016813 | 0.043927 | 0.033978 | 0.000640 | 0.000861 | 0.001334 |
| boost_iterator_comp_test.test | RUN | 0.276269 | 0.911236 | 0.849736 | 0.001413 | 0.001947 | 0.001647 |
| allocator_traits_test.test | RUN | 0.163041 | 0.405592 | 0.420972 | 0.001592 | 0.001822 | 0.001531 |
| alloc_full_test.test | RUN | 0.173998 | 0.805743 | 0.651403 | 0.003629 | 0.003692 | 0.003773 |
| alloc_basic_test.test | RUN | 0.147619 | 0.531937 | 0.475519 | 0.001846 | 0.001925 | 0.001798 |
| adaptive_pool_test.test | RUN | 2.143614 | 13.413622 | 8.861673 | 0.007322 | 0.011046 | 0.010650 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.995×, 0.982× | 0.971× |
| clang | 0.934× | 0.930×, 0.938× | 1.031× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.007995s | 0.007329s | 0.008330s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000970s | 0.000936s | 0.001005s | byte equality observed |
| alloc_full_test.test | 8 | 0.002662s | 0.002618s | 0.002858s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000887s | 0.000872s | 0.000908s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000940s | 0.000901s | 0.000943s | byte equality observed |
| common_iterator_test.test | 10 | 0.000437s | 0.000425s | 0.000893s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001060s | 0.000949s | 0.001008s | byte equality observed |
| deque_options_test.test | 10 | 0.000966s | 0.000926s | 0.000956s | byte equality observed |
| deque_test.test | 1 | 0.363775s | 0.359411s | 0.328655s | byte equality observed |
| devector_options_test.test | 10 | 0.001045s | 0.000983s | 0.001023s | byte equality observed |
| devector_test.test | 6 | 0.002959s | 0.002784s | 0.003926s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000901s | 0.000849s | 0.000995s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000852s | 0.000836s | 0.000943s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000865s | 0.000830s | 0.000898s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000858s | 0.000834s | 0.000888s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000847s | 0.000830s | 0.000878s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000867s | 0.000824s | 0.000886s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000858s | 0.000829s | 0.000891s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000864s | 0.000841s | 0.000881s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000866s | 0.000824s | 0.000870s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000880s | 0.000837s | 0.000891s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000854s | 0.000827s | 0.000874s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000883s | 0.000820s | 0.000873s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000874s | 0.000841s | 0.000885s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005237s | 0.004683s | 0.005132s | byte equality observed |
| flat_map_test.test | 4 | 0.005737s | 0.005093s | 0.005495s | byte equality observed |
| flat_set_adaptor_test.test | 5 | 0.005003s | 0.004530s | 0.004992s | byte equality observed |
| flat_set_test.test | 5 | 0.004998s | 0.004392s | 0.004999s | byte equality observed |
| flat_tree_test.test | 10 | 0.000983s | 0.000912s | 0.001014s | byte equality observed |
| global_resource_test.test | 10 | 0.000914s | 0.000902s | 0.000940s | byte equality observed |
| hub_api_test.test | 9 | 0.002090s | 0.001946s | 0.002094s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000891s | 0.000872s | 0.000906s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.061507s | 0.060871s | 0.062241s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000991s | 0.001036s | 0.000921s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000944s | 0.000942s | 0.001015s | byte equality observed |
| hub_sort_test.test | 1 | 0.420202s | 0.426013s | 0.416632s | byte equality observed |
| hub_stability_test.test | 10 | 0.001275s | 0.001201s | 0.001354s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000889s | 0.000889s | 0.000949s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000896s | 0.000897s | 0.000932s | byte equality observed |
| is_constructible_test.test | 10 | 0.000409s | 0.000425s | 0.000862s | byte equality observed |
| list_test.test | 2 | 0.013386s | 0.014277s | 0.013787s | byte equality observed |
| map_test.test | 4 | 0.006673s | 0.006737s | 0.006814s | byte equality observed |
| memory_resource_test.test | 10 | 0.000971s | 0.001033s | 0.001070s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000895s | 0.000936s | 0.001046s | byte equality observed |
| nest_api_test.test | 10 | 0.001450s | 0.001477s | 0.001634s | byte equality observed |
| nest_test.test | 10 | 0.000970s | 0.000954s | 0.000974s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001330s | 0.001310s | 0.001429s | byte equality observed |
| node_allocator_test.test | 4 | 0.006150s | 0.006064s | 0.006492s | byte equality observed |
| node_handle_test.test | 10 | 0.001003s | 0.000988s | 0.001120s | byte equality observed |
| null_iterators_test.test | 10 | 0.000870s | 0.000891s | 0.000937s | byte equality observed |
| pair_test.test | 10 | 0.000850s | 0.000864s | 0.000950s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000856s | 0.000858s | 0.000894s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000876s | 0.000844s | 0.000872s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000848s | 0.000852s | 0.000897s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000853s | 0.000850s | 0.000903s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000884s | 0.000869s | 0.000909s | byte equality observed |
| pmr_list_test.test | 10 | 0.000876s | 0.000884s | 0.000929s | byte equality observed |
| pmr_map_test.test | 10 | 0.000864s | 0.000888s | 0.000903s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000855s | 0.000872s | 0.000913s | byte equality observed |
| pmr_set_test.test | 10 | 0.000848s | 0.000859s | 0.000911s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000854s | 0.000874s | 0.000913s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000851s | 0.000883s | 0.000904s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000852s | 0.000875s | 0.000904s | byte equality observed |
| pmr_string_test.test | 10 | 0.000427s | 0.000427s | 0.000899s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000441s | 0.000430s | 0.000900s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000934s | 0.000956s | 0.000937s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000908s | 0.000898s | 0.000913s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000908s | 0.000879s | 0.000924s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000907s | 0.000892s | 0.000933s | byte equality observed |
| segtor_options_test.test | 10 | 0.000918s | 0.000923s | 0.000947s | byte equality observed |
| segtor_test.test | 1 | 0.306947s | 0.277884s | 0.275937s | byte equality observed |
| set_test.test | 3 | 0.008754s | 0.007880s | 0.009046s | byte equality observed |
| slist_test.test | 2 | 0.013474s | 0.013452s | 0.013943s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001149s | 0.001085s | 0.001186s | byte equality observed |
| small_vector_test.test | 7 | 0.001716s | 0.001631s | 0.002949s | byte equality observed |
| stable_vector_test.test | 1 | 0.020908s | 0.021498s | 0.022417s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001050s | 0.001047s | 0.001126s | byte equality observed |
| static_vector_test.test | 10 | 0.001160s | 0.001115s | 0.001217s | byte equality observed |
| string_options_test.test | 10 | 0.000901s | 0.000907s | 0.000943s | byte equality observed |
| string_test.test | 3 | 0.008045s | 0.008611s | 0.009033s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000956s | 0.000963s | 0.001055s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000926s | 0.000930s | 0.000974s | byte equality observed |
| throw_exception_test.test | 10 | 0.000876s | 0.000868s | 0.000909s | byte equality observed |
| tree_test.test | 10 | 0.000861s | 0.000855s | 0.000881s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000905s | 0.000905s | 0.000994s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000847s | 0.000849s | 0.000932s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000409s | 0.000419s | 0.000903s | byte equality observed |
| vector_options_test.test | 10 | 0.001070s | 0.001022s | 0.001039s | byte equality observed |
| vector_test.test | 5 | 0.002860s | 0.003114s | 0.004096s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
