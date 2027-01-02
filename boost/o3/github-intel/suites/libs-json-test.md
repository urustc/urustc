# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.825521 | 4.432570 | 3.840348 | 0.002135 | 0.002260 | 0.002391 |
| basic_parser.test | RUN | 5.747869 | 113.282183 | 68.440194 | 0.348985 | 0.186102 | 0.422196 |
| conversion.test | RUN | 0.533505 | 1.635130 | 1.887574 | 0.001532 | 0.001386 | 0.001326 |
| doc_background.test | RUN | 0.543506 | 1.580608 | 1.864055 | 0.001349 | 0.001262 | 0.001415 |
| doc_forward_conversion.test | RUN | 0.582397 | 1.896944 | 2.106504 | 0.001448 | 0.001501 | 0.001324 |
| doc_parsing.test | RUN | 0.588388 | 1.749461 | 1.922575 | 0.001634 | 0.001388 | 0.001521 |
| doc_quick_look.test | RUN | 0.765263 | 2.153690 | 2.614571 | 0.001666 | 0.001147 | 0.001577 |
| doc_serializing.test | RUN | 0.537777 | 1.572602 | 1.762085 | 0.001450 | 0.001156 | 0.001296 |
| doc_storage_ptr.test | RUN | 0.526193 | 1.590590 | 1.804889 | 0.001594 | 0.001572 | 0.001573 |
| doc_uses_allocator.test | RUN | 0.535125 | 1.549260 | 1.779157 | 0.001454 | 0.001489 | 0.001434 |
| doc_using_numbers.test | RUN | 0.593320 | 1.633053 | 1.909671 | 0.001434 | 0.001490 | 0.001467 |
| double.test | RUN | 0.629153 | 2.800933 | 2.390758 | 1.291831 | 1.100695 | 1.292999 |
| error.test | RUN | 0.460713 | 1.567837 | 1.376545 | 0.001766 | 0.001652 | 0.001312 |
| fwd.test | RUN | 0.488879 | 1.623185 | 1.788035 | 0.001346 | 0.001494 | 0.001512 |
| json.test | RUN | 0.523760 | 1.869943 | 2.034426 | 0.001356 | 0.001518 | 0.001627 |
| kind.test | RUN | 0.409665 | 1.454823 | 1.458931 | 0.001358 | 0.001488 | 0.001454 |
| memory_resource.test | RUN | 0.553333 | 1.847039 | 1.950118 | 0.001377 | 0.001637 | 0.001473 |
| monotonic_resource.test | RUN | 0.519220 | 1.791611 | 1.828293 | 0.001948 | 0.002066 | 0.002076 |
| natvis.test | RUN | 0.526835 | 1.716715 | 1.799380 | 0.001346 | 0.001205 | 0.001501 |
| null_resource.test | RUN | 0.408155 | 1.409079 | 1.488976 | 0.001399 | 0.001336 | 0.001417 |
| object.test | RUN | 0.950338 | 5.238143 | 4.588168 | 0.005729 | 0.004483 | 0.005605 |
| parse.test | RUN | 0.590916 | 2.579224 | 2.126454 | 0.001967 | 0.002060 | 0.002164 |
| parser.test | RUN | 0.558833 | 2.222557 | 1.927482 | 0.001540 | 0.001516 | 0.001711 |
| pilfer.test | RUN | 0.293512 | 1.004625 | 0.965704 | 0.001458 | 0.001407 | 0.001317 |
| pointer.test | RUN | 0.663881 | 3.026683 | 2.534328 | 0.001638 | 0.001646 | 0.001751 |
| result_for.test | RUN | 0.539061 | 1.779622 | 1.935486 | 0.001363 | 0.001408 | 0.001442 |
| serialize.test | RUN | 0.548779 | 1.825190 | 1.880721 | 0.001504 | 0.001558 | 0.001422 |
| serializer.test | RUN | 0.895582 | 5.371325 | 4.414552 | 0.002336 | 0.002450 | 0.002300 |
| snippets.test | RUN | 1.529321 | 7.672529 | 6.377890 | 0.001746 | 0.001488 | 0.001806 |
| static_resource.test | RUN | 0.518069 | 1.687929 | 1.833456 | 0.001515 | 0.001738 | 0.001676 |
| storage_ptr.test | RUN | 0.546134 | 1.771531 | 1.899298 | 0.001409 | 0.001587 | 0.001604 |
| stream_parser.test | RUN | 0.688773 | 3.302072 | 2.830782 | 0.081202 | 0.072049 | 0.066139 |
| string.test | RUN | 1.270625 | 8.862904 | 6.967687 | 0.002512 | 0.002379 | 0.002282 |
| string_view.test | RUN | 0.322020 | 1.063062 | 1.074302 | 0.001423 | 0.001465 | 0.001417 |
| value.test | RUN | 1.197695 | 8.726785 | 5.765047 | 0.002818 | 0.002937 | 0.003523 |
| value_from.test | RUN | 1.123350 | 5.430323 | 5.066266 | 0.001750 | 0.001706 | 0.001908 |
| value_stack.test | RUN | 0.524391 | 1.637061 | 1.814881 | 0.001372 | 0.001601 | 0.001547 |
| value_to.test | RUN | 2.745799 | 17.664715 | 12.910855 | 0.002426 | 0.002729 | 0.002553 |
| value_ref.test | RUN | 0.599869 | 2.337790 | 2.302822 | 0.001520 | 0.001702 | 0.001641 |
| utf8.test | RUN | 0.444695 | 1.517408 | 1.544772 | 0.001477 | 0.001457 | 0.001512 |
| visit.test | RUN | 0.591464 | 2.425841 | 2.193121 | 0.001528 | 0.001587 | 0.001608 |
| d2s_intrinsics_test.test | RUN | 0.432904 | 1.424505 | 1.450099 | 0.001482 | 0.001594 | 0.001519 |
| d2s_table_test.test | RUN | 0.453341 | 1.582687 | 1.541739 | 0.001634 | 0.001590 | 0.001573 |
| d2s_test.test | RUN | 0.471068 | 1.909039 | 1.637775 | 0.001692 | 0.001577 | 0.001427 |
| parse_into.test | RUN | 18.939097 | 140.831612 | 85.828482 | 0.002784 | 0.002495 | 0.002431 |
| limits.test | RUN | 1.962732 | 12.405689 | 8.674376 | 0.001722 | 0.001616 | 0.001705 |
| header_only.test | RUN | 1.290629 | 9.257257 | 5.870711 | 0.001404 | 0.001357 | 0.001575 |
| no_exceptions.test | RUN | 1.781693 | 10.378828 | 8.109322 | 0.001311 | 0.001674 | 0.001393 |
| intrusive_macros.test | RUN | 1.539499 | 10.042127 | 6.866033 | 0.001300 | 0.001308 | 0.001448 |
| _gdb-printers.test | RUN | 0.242123 | 0.660664 | 0.827252 | 0.156519 | 0.255764 | 0.172328 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.900× | 0.898×, 0.903× | 0.995× |
| clang | 1.144× | 1.151×, 1.138× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001419s | 0.001239s | 0.001356s | byte equality observed |
| basic_parser.test | 1 | 0.241595s | 0.188595s | 0.432471s | native test oracle; output varies |
| conversion.test | 10 | 0.000757s | 0.000741s | 0.000756s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000771s | 0.000741s | 0.000771s | byte equality observed |
| d2s_table_test.test | 10 | 0.000786s | 0.000763s | 0.000779s | byte equality observed |
| d2s_test.test | 10 | 0.000808s | 0.000790s | 0.000780s | byte equality observed |
| doc_background.test | 10 | 0.000781s | 0.000750s | 0.000750s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000793s | 0.000790s | 0.000799s | byte equality observed |
| doc_parsing.test | 10 | 0.000803s | 0.000791s | 0.000804s | byte equality observed |
| doc_quick_look.test | 10 | 0.000789s | 0.000768s | 0.000762s | byte equality observed |
| doc_serializing.test | 10 | 0.000781s | 0.000762s | 0.000741s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000784s | 0.000776s | 0.000752s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000780s | 0.000752s | 0.000738s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000786s | 0.000762s | 0.000757s | byte equality observed |
| double.test | 1 | 0.868691s | 0.807148s | 0.866856s | native test oracle; output varies |
| error.test | 10 | 0.000874s | 0.000851s | 0.000872s | byte equality observed |
| fwd.test | 10 | 0.000780s | 0.000759s | 0.000787s | byte equality observed |
| header_only.test | 10 | 0.000763s | 0.000761s | 0.000763s | byte equality observed |
| intrusive_macros.test | 10 | 0.000801s | 0.000795s | 0.000796s | byte equality observed |
| json.test | 10 | 0.000779s | 0.000783s | 0.000777s | byte equality observed |
| kind.test | 10 | 0.000800s | 0.000798s | 0.000804s | byte equality observed |
| limits.test | 10 | 0.000944s | 0.000919s | 0.000937s | byte equality observed |
| memory_resource.test | 10 | 0.000785s | 0.000792s | 0.000788s | byte equality observed |
| monotonic_resource.test | 10 | 0.001173s | 0.001148s | 0.001153s | byte equality observed |
| natvis.test | 10 | 0.000806s | 0.000787s | 0.000799s | byte equality observed |
| no_exceptions.test | 10 | 0.000801s | 0.000809s | 0.000800s | byte equality observed |
| null_resource.test | 10 | 0.000815s | 0.000806s | 0.000811s | byte equality observed |
| object.test | 6 | 0.003530s | 0.002846s | 0.003350s | native test oracle; output varies |
| parse.test | 10 | 0.001118s | 0.001119s | 0.001120s | byte equality observed |
| parse_into.test | 8 | 0.001899s | 0.001786s | 0.001774s | native test oracle; output varies |
| parser.test | 10 | 0.000877s | 0.000860s | 0.000882s | byte equality observed |
| pilfer.test | 10 | 0.000768s | 0.000762s | 0.000771s | byte equality observed |
| pointer.test | 10 | 0.000936s | 0.000910s | 0.000930s | byte equality observed |
| result_for.test | 10 | 0.000766s | 0.000773s | 0.000767s | byte equality observed |
| serialize.test | 10 | 0.000815s | 0.000807s | 0.000803s | byte equality observed |
| serializer.test | 10 | 0.001395s | 0.001371s | 0.001380s | byte equality observed |
| snippets.test | 10 | 0.000943s | 0.000918s | 0.000927s | byte equality observed |
| static_resource.test | 10 | 0.000839s | 0.000817s | 0.000832s | byte equality observed |
| storage_ptr.test | 10 | 0.000805s | 0.000806s | 0.000807s | byte equality observed |
| stream_parser.test | 1 | 0.044904s | 0.040347s | 0.043188s | native test oracle; output varies |
| string.test | 10 | 0.001395s | 0.001198s | 0.001388s | byte equality observed |
| string_view.test | 10 | 0.000776s | 0.000776s | 0.000766s | byte equality observed |
| utf8.test | 10 | 0.000771s | 0.000779s | 0.000772s | byte equality observed |
| value.test | 9 | 0.001720s | 0.001611s | 0.001989s | native test oracle; output varies |
| value_from.test | 10 | 0.000916s | 0.000908s | 0.000892s | byte equality observed |
| value_ref.test | 10 | 0.000812s | 0.000822s | 0.000790s | byte equality observed |
| value_stack.test | 10 | 0.000802s | 0.000799s | 0.000777s | byte equality observed |
| value_to.test | 10 | 0.001425s | 0.001443s | 0.001440s | byte equality observed |
| visit.test | 10 | 0.000779s | 0.000784s | 0.000758s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
