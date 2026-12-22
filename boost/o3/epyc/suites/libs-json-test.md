# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.001570 | 5.060674 | 4.641147 | 0.002846 | 0.002919 | 0.002958 |
| basic_parser.test | RUN | 6.250980 | 129.406563 | 78.947180 | 0.447631 | 0.191916 | 0.648490 |
| conversion.test | RUN | 0.709927 | 1.934276 | 2.387981 | 0.001681 | 0.002061 | 0.001815 |
| doc_background.test | RUN | 0.693052 | 1.914132 | 2.354975 | 0.001954 | 0.001978 | 0.001562 |
| doc_forward_conversion.test | RUN | 0.730344 | 2.218803 | 2.587082 | 0.001668 | 0.001938 | 0.001876 |
| doc_parsing.test | RUN | 0.708945 | 2.074613 | 2.411575 | 0.001924 | 0.001763 | 0.001919 |
| doc_quick_look.test | RUN | 0.943237 | 2.524355 | 3.305252 | 0.001880 | 0.001634 | 0.001914 |
| doc_serializing.test | RUN | 0.654386 | 1.854882 | 2.254229 | 0.001910 | 0.001829 | 0.001723 |
| doc_storage_ptr.test | RUN | 0.643775 | 1.817568 | 2.280328 | 0.001705 | 0.001880 | 0.001900 |
| doc_uses_allocator.test | RUN | 0.662033 | 1.764088 | 2.279800 | 0.001880 | 0.001881 | 0.001855 |
| doc_using_numbers.test | RUN | 0.711458 | 1.952263 | 2.508243 | 0.001810 | 0.001939 | 0.001822 |
| double.test | RUN | 0.770839 | 3.133829 | 2.957071 | 1.389575 | 1.318750 | 1.410189 |
| error.test | RUN | 0.546333 | 1.733873 | 1.739354 | 0.001916 | 0.001932 | 0.001754 |
| fwd.test | RUN | 0.631697 | 1.767809 | 2.083004 | 0.001997 | 0.001764 | 0.001857 |
| json.test | RUN | 0.676063 | 2.025991 | 2.560739 | 0.001853 | 0.001833 | 0.001674 |
| kind.test | RUN | 0.522547 | 1.710777 | 1.849218 | 0.001853 | 0.002021 | 0.001891 |
| memory_resource.test | RUN | 0.706194 | 2.133085 | 2.381213 | 0.001929 | 0.001655 | 0.001868 |
| monotonic_resource.test | RUN | 0.625012 | 1.990390 | 2.118538 | 0.002718 | 0.002248 | 0.002509 |
| natvis.test | RUN | 0.664153 | 2.031757 | 2.282168 | 0.001945 | 0.001908 | 0.001749 |
| null_resource.test | RUN | 0.554239 | 1.669823 | 1.878616 | 0.001964 | 0.001988 | 0.001935 |
| object.test | RUN | 1.118555 | 5.869079 | 5.513134 | 0.006673 | 0.005585 | 0.006894 |
| parse.test | RUN | 0.736839 | 3.000858 | 2.629382 | 0.002445 | 0.002491 | 0.002623 |
| parser.test | RUN | 0.695440 | 2.531112 | 2.226015 | 0.002088 | 0.002165 | 0.002164 |
| pilfer.test | RUN | 0.358767 | 1.124267 | 0.984866 | 0.001589 | 0.001856 | 0.001640 |
| pointer.test | RUN | 0.811436 | 3.457789 | 3.047075 | 0.002233 | 0.002448 | 0.002231 |
| result_for.test | RUN | 0.675872 | 2.084143 | 2.258041 | 0.001595 | 0.002027 | 0.001606 |
| serialize.test | RUN | 0.675073 | 2.155973 | 2.189792 | 0.001941 | 0.002209 | 0.002080 |
| serializer.test | RUN | 1.144812 | 6.070880 | 5.539656 | 0.002898 | 0.002785 | 0.002846 |
| snippets.test | RUN | 1.822049 | 8.502046 | 7.593245 | 0.002257 | 0.002366 | 0.002055 |
| static_resource.test | RUN | 0.677879 | 1.991650 | 2.009053 | 0.001973 | 0.002109 | 0.001838 |
| storage_ptr.test | RUN | 0.691524 | 2.011757 | 2.317401 | 0.002141 | 0.001964 | 0.001787 |
| stream_parser.test | RUN | 0.831915 | 3.705100 | 3.436202 | 0.086544 | 0.117685 | 0.090854 |
| string.test | RUN | 1.513987 | 9.074290 | 7.705383 | 0.002968 | 0.002432 | 0.003064 |
| string_view.test | RUN | 0.411375 | 1.174058 | 1.401297 | 0.001677 | 0.001951 | 0.001837 |
| value.test | RUN | 1.419537 | 10.378218 | 6.293503 | 0.003682 | 0.003658 | 0.003783 |
| value_from.test | RUN | 1.367304 | 5.541777 | 6.102197 | 0.002112 | 0.002102 | 0.002090 |
| value_stack.test | RUN | 0.658381 | 1.684917 | 2.043955 | 0.001865 | 0.001897 | 0.001813 |
| value_to.test | RUN | 3.103586 | 18.705763 | 14.812915 | 0.003002 | 0.003348 | 0.003193 |
| value_ref.test | RUN | 0.746109 | 2.510067 | 2.865977 | 0.001974 | 0.001842 | 0.002084 |
| utf8.test | RUN | 0.554742 | 1.719474 | 1.860963 | 0.001958 | 0.001785 | 0.001840 |
| visit.test | RUN | 0.754209 | 2.645014 | 2.465310 | 0.001665 | 0.001869 | 0.001888 |
| d2s_intrinsics_test.test | RUN | 0.555003 | 1.581627 | 1.687071 | 0.001918 | 0.001990 | 0.001927 |
| d2s_table_test.test | RUN | 0.555468 | 1.533486 | 1.865725 | 0.001943 | 0.001782 | 0.002178 |
| d2s_test.test | RUN | 0.592620 | 2.073509 | 2.039528 | 0.002114 | 0.001926 | 0.001956 |
| parse_into.test | RUN | 20.419894 | 150.976532 | 94.478251 | 0.003217 | 0.003191 | 0.002970 |
| limits.test | RUN | 2.277493 | 12.734553 | 9.827285 | 0.002120 | 0.002430 | 0.002066 |
| header_only.test | RUN | 1.560737 | 9.553982 | 7.451547 | 0.001866 | 0.001982 | 0.001656 |
| no_exceptions.test | RUN | 2.165468 | 11.232948 | 9.124953 | 0.001930 | 0.001987 | 0.002078 |
| intrusive_macros.test | RUN | 1.761278 | 10.750149 | 8.249534 | 0.001727 | 0.002599 | 0.001518 |
| _gdb-printers.test | RUN | 0.306702 | 0.822004 | 1.119473 | 0.188659 | 0.309935 | 0.214399 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.891× | 0.897×, 0.884× | 1.035× |
| clang | 1.113× | 1.125×, 1.102× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001630s | 0.001546s | 0.001615s | byte equality observed |
| basic_parser.test | 1 | 0.296055s | 0.213487s | 0.444585s | native test oracle; output varies |
| conversion.test | 10 | 0.000989s | 0.000984s | 0.000989s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000985s | 0.000980s | 0.000978s | byte equality observed |
| d2s_table_test.test | 10 | 0.001019s | 0.000986s | 0.000995s | byte equality observed |
| d2s_test.test | 10 | 0.001060s | 0.001047s | 0.001040s | byte equality observed |
| doc_background.test | 10 | 0.001006s | 0.000966s | 0.000970s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001053s | 0.001011s | 0.001034s | byte equality observed |
| doc_parsing.test | 10 | 0.001054s | 0.001022s | 0.001021s | byte equality observed |
| doc_quick_look.test | 10 | 0.001026s | 0.000980s | 0.001014s | byte equality observed |
| doc_serializing.test | 10 | 0.001012s | 0.000964s | 0.000988s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001004s | 0.000994s | 0.001000s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001022s | 0.000967s | 0.001005s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001015s | 0.001030s | 0.000984s | byte equality observed |
| double.test | 1 | 0.869655s | 0.807277s | 0.868484s | native test oracle; output varies |
| error.test | 10 | 0.001074s | 0.001056s | 0.001044s | byte equality observed |
| fwd.test | 10 | 0.000959s | 0.000979s | 0.000969s | byte equality observed |
| header_only.test | 10 | 0.000946s | 0.000955s | 0.000949s | byte equality observed |
| intrusive_macros.test | 10 | 0.001002s | 0.001027s | 0.001001s | byte equality observed |
| json.test | 10 | 0.000984s | 0.001002s | 0.001002s | byte equality observed |
| kind.test | 10 | 0.001020s | 0.001054s | 0.001023s | byte equality observed |
| limits.test | 10 | 0.001170s | 0.001229s | 0.001188s | byte equality observed |
| memory_resource.test | 10 | 0.001011s | 0.001023s | 0.001004s | byte equality observed |
| monotonic_resource.test | 10 | 0.001479s | 0.001345s | 0.001387s | byte equality observed |
| natvis.test | 10 | 0.001021s | 0.001042s | 0.001023s | byte equality observed |
| no_exceptions.test | 10 | 0.001021s | 0.001011s | 0.000994s | byte equality observed |
| null_resource.test | 10 | 0.001041s | 0.001031s | 0.001027s | byte equality observed |
| object.test | 6 | 0.003786s | 0.003233s | 0.003858s | native test oracle; output varies |
| parse.test | 10 | 0.001456s | 0.001407s | 0.001418s | byte equality observed |
| parse_into.test | 7 | 0.002315s | 0.002364s | 0.002209s | native test oracle; output varies |
| parser.test | 10 | 0.001144s | 0.001151s | 0.001220s | byte equality observed |
| pilfer.test | 10 | 0.000998s | 0.000972s | 0.000971s | byte equality observed |
| pointer.test | 10 | 0.001186s | 0.001165s | 0.001156s | byte equality observed |
| result_for.test | 10 | 0.000985s | 0.001022s | 0.000996s | byte equality observed |
| serialize.test | 10 | 0.001048s | 0.001072s | 0.001011s | byte equality observed |
| serializer.test | 10 | 0.001650s | 0.001651s | 0.001635s | native test oracle; output varies |
| snippets.test | 10 | 0.001195s | 0.001173s | 0.001176s | byte equality observed |
| static_resource.test | 10 | 0.001070s | 0.001068s | 0.001047s | byte equality observed |
| storage_ptr.test | 10 | 0.001047s | 0.001032s | 0.001049s | byte equality observed |
| stream_parser.test | 1 | 0.050271s | 0.064799s | 0.046310s | native test oracle; output varies |
| string.test | 9 | 0.001693s | 0.001484s | 0.001661s | byte equality observed |
| string_view.test | 10 | 0.000988s | 0.000995s | 0.001000s | byte equality observed |
| utf8.test | 10 | 0.000990s | 0.000994s | 0.000985s | byte equality observed |
| value.test | 8 | 0.002194s | 0.001955s | 0.002384s | native test oracle; output varies |
| value_from.test | 10 | 0.001185s | 0.001173s | 0.001158s | byte equality observed |
| value_ref.test | 10 | 0.001057s | 0.001065s | 0.001080s | byte equality observed |
| value_stack.test | 10 | 0.001077s | 0.001045s | 0.001080s | byte equality observed |
| value_to.test | 10 | 0.001804s | 0.001830s | 0.001842s | native test oracle; output varies |
| visit.test | 10 | 0.001075s | 0.001021s | 0.001055s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
