# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.739667 | 3.839240 | 3.347268 | 0.002711 | 0.002536 | 0.002459 |
| basic_parser.test | RUN | 4.704994 | 98.236105 | 60.547713 | 0.311262 | 0.148313 | 0.509267 |
| conversion.test | RUN | 0.538765 | 1.443052 | 1.645463 | 0.001524 | 0.001720 | 0.001559 |
| doc_background.test | RUN | 0.617287 | 1.420434 | 1.602540 | 0.001812 | 0.001833 | 0.001475 |
| doc_forward_conversion.test | RUN | 0.587356 | 1.646701 | 1.802847 | 0.001653 | 0.001620 | 0.001810 |
| doc_parsing.test | RUN | 0.574652 | 1.594238 | 1.661947 | 0.001870 | 0.001830 | 0.001577 |
| doc_quick_look.test | RUN | 0.738367 | 1.984049 | 2.200660 | 0.001588 | 0.001531 | 0.001707 |
| doc_serializing.test | RUN | 0.514821 | 1.399315 | 1.569638 | 0.001782 | 0.001358 | 0.001655 |
| doc_storage_ptr.test | RUN | 0.516687 | 1.401990 | 1.550545 | 0.001705 | 0.001704 | 0.001762 |
| doc_uses_allocator.test | RUN | 0.523360 | 1.480378 | 1.513988 | 0.001842 | 0.001657 | 0.001641 |
| doc_using_numbers.test | RUN | 0.570919 | 1.599549 | 1.639650 | 0.001700 | 0.001681 | 0.001654 |
| double.test | RUN | 0.654944 | 2.506640 | 2.066348 | 1.053962 | 1.016878 | 1.092477 |
| error.test | RUN | 0.435517 | 1.359302 | 1.314898 | 0.001825 | 0.001558 | 0.001743 |
| fwd.test | RUN | 0.516900 | 1.363109 | 1.539381 | 0.001754 | 0.001661 | 0.001674 |
| json.test | RUN | 0.554453 | 1.640352 | 1.784114 | 0.001777 | 0.001566 | 0.001758 |
| kind.test | RUN | 0.406703 | 1.304995 | 1.191514 | 0.001758 | 0.001838 | 0.001765 |
| memory_resource.test | RUN | 0.540233 | 1.640101 | 1.734394 | 0.001668 | 0.001802 | 0.001700 |
| monotonic_resource.test | RUN | 0.501031 | 1.611393 | 1.667889 | 0.002150 | 0.002166 | 0.002293 |
| natvis.test | RUN | 0.515584 | 1.521914 | 1.521472 | 0.001759 | 0.001744 | 0.001722 |
| null_resource.test | RUN | 0.421315 | 1.278617 | 1.234513 | 0.002194 | 0.001835 | 0.001746 |
| object.test | RUN | 0.878016 | 4.480024 | 4.123684 | 0.005491 | 0.004391 | 0.004887 |
| parse.test | RUN | 0.559218 | 2.249613 | 1.756149 | 0.002156 | 0.002270 | 0.002140 |
| parser.test | RUN | 0.541585 | 1.900442 | 1.677293 | 0.001918 | 0.001882 | 0.001932 |
| pilfer.test | RUN | 0.281816 | 0.889591 | 0.907533 | 0.001968 | 0.001660 | 0.001570 |
| pointer.test | RUN | 0.625045 | 2.591232 | 2.198841 | 0.001822 | 0.002030 | 0.002032 |
| result_for.test | RUN | 0.524949 | 1.572668 | 1.609509 | 0.001474 | 0.001744 | 0.001697 |
| serialize.test | RUN | 0.529863 | 1.624890 | 1.666822 | 0.001872 | 0.001828 | 0.001879 |
| serializer.test | RUN | 0.827784 | 4.548504 | 3.821419 | 0.002730 | 0.002642 | 0.002567 |
| snippets.test | RUN | 1.403747 | 6.637721 | 5.925858 | 0.002247 | 0.001964 | 0.002144 |
| static_resource.test | RUN | 0.528726 | 1.503594 | 1.560158 | 0.001997 | 0.001870 | 0.001826 |
| storage_ptr.test | RUN | 0.536775 | 1.558632 | 1.613740 | 0.001624 | 0.001915 | 0.001862 |
| stream_parser.test | RUN | 0.664343 | 2.692845 | 2.276680 | 0.068796 | 0.066093 | 0.067580 |
| string.test | RUN | 1.131057 | 7.230028 | 6.013494 | 0.003004 | 0.002442 | 0.002482 |
| string_view.test | RUN | 0.320283 | 0.944937 | 1.005260 | 0.001743 | 0.001753 | 0.001755 |
| value.test | RUN | 1.055121 | 6.960774 | 5.359741 | 0.003328 | 0.003097 | 0.003577 |
| value_from.test | RUN | 1.081085 | 4.738899 | 4.515760 | 0.002096 | 0.001747 | 0.002056 |
| value_stack.test | RUN | 0.520305 | 1.450850 | 1.509220 | 0.001732 | 0.001852 | 0.001732 |
| value_to.test | RUN | 2.536269 | 14.353796 | 11.584755 | 0.002683 | 0.002541 | 0.002859 |
| value_ref.test | RUN | 0.571469 | 1.977714 | 1.881951 | 0.001834 | 0.001874 | 0.001922 |
| utf8.test | RUN | 0.437556 | 1.229545 | 1.260812 | 0.001891 | 0.001671 | 0.001724 |
| visit.test | RUN | 0.573587 | 2.082287 | 1.840333 | 0.001653 | 0.001685 | 0.001878 |
| d2s_intrinsics_test.test | RUN | 0.441864 | 1.227187 | 1.279813 | 0.001843 | 0.002346 | 0.001693 |
| d2s_table_test.test | RUN | 0.451114 | 1.538272 | 1.271834 | 0.001874 | 0.001950 | 0.001864 |
| d2s_test.test | RUN | 0.478784 | 1.682712 | 1.647640 | 0.001947 | 0.001800 | 0.001777 |
| parse_into.test | RUN | 16.530330 | 121.860139 | 76.284433 | 0.003140 | 0.002935 | 0.002838 |
| limits.test | RUN | 1.825500 | 10.513892 | 8.170429 | 0.002276 | 0.002197 | 0.002048 |
| header_only.test | RUN | 1.197741 | 8.157962 | 5.239708 | 0.001717 | 0.001484 | 0.001820 |
| no_exceptions.test | RUN | 1.757632 | 8.481092 | 6.953846 | 0.001902 | 0.001699 | 0.001831 |
| intrusive_macros.test | RUN | 1.410692 | 8.926864 | 6.697301 | 0.001500 | 0.001894 | 0.001840 |
| _gdb-printers.test | RUN | 0.244874 | 0.601357 | 0.811283 | 0.157379 | 0.247907 | 0.175721 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.930× | 0.923×, 0.938× | 1.005× |
| clang | 1.123× | 1.144×, 1.102× | 1.046× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001473s | 0.001514s | 0.001377s | byte equality observed |
| basic_parser.test | 1 | 0.198029s | 0.162484s | 0.341952s | native test oracle; output varies |
| conversion.test | 10 | 0.000884s | 0.000971s | 0.000845s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000896s | 0.000923s | 0.000856s | byte equality observed |
| d2s_table_test.test | 10 | 0.000905s | 0.000959s | 0.000894s | byte equality observed |
| d2s_test.test | 10 | 0.000972s | 0.001028s | 0.000911s | byte equality observed |
| doc_background.test | 10 | 0.000936s | 0.000953s | 0.000853s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000937s | 0.000982s | 0.000900s | byte equality observed |
| doc_parsing.test | 10 | 0.000955s | 0.001051s | 0.000889s | byte equality observed |
| doc_quick_look.test | 10 | 0.000941s | 0.001033s | 0.000868s | byte equality observed |
| doc_serializing.test | 10 | 0.000943s | 0.000987s | 0.000861s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000939s | 0.001009s | 0.000861s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000936s | 0.000973s | 0.000860s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000937s | 0.000967s | 0.000851s | byte equality observed |
| double.test | 1 | 0.718924s | 0.679399s | 0.699744s | native test oracle; output varies |
| error.test | 10 | 0.000918s | 0.001096s | 0.000931s | byte equality observed |
| fwd.test | 10 | 0.000904s | 0.001007s | 0.000860s | byte equality observed |
| header_only.test | 10 | 0.000865s | 0.000926s | 0.000838s | byte equality observed |
| intrusive_macros.test | 10 | 0.000930s | 0.001013s | 0.000863s | byte equality observed |
| json.test | 10 | 0.000910s | 0.000979s | 0.000876s | byte equality observed |
| kind.test | 10 | 0.000930s | 0.001047s | 0.000881s | byte equality observed |
| limits.test | 10 | 0.001059s | 0.001170s | 0.001022s | byte equality observed |
| memory_resource.test | 10 | 0.000911s | 0.000978s | 0.000870s | byte equality observed |
| monotonic_resource.test | 10 | 0.001281s | 0.001271s | 0.001159s | byte equality observed |
| natvis.test | 10 | 0.000942s | 0.000994s | 0.000895s | byte equality observed |
| no_exceptions.test | 10 | 0.000921s | 0.000971s | 0.000892s | byte equality observed |
| null_resource.test | 10 | 0.000946s | 0.000992s | 0.000906s | byte equality observed |
| object.test | 7 | 0.003089s | 0.002886s | 0.002848s | native test oracle; output varies |
| parse.test | 10 | 0.001275s | 0.001457s | 0.001208s | byte equality observed |
| parse_into.test | 7 | 0.002314s | 0.002728s | 0.002076s | native test oracle; output varies |
| parser.test | 10 | 0.001025s | 0.001177s | 0.000979s | byte equality observed |
| pilfer.test | 10 | 0.000884s | 0.001028s | 0.000864s | byte equality observed |
| pointer.test | 10 | 0.001061s | 0.001175s | 0.001028s | byte equality observed |
| result_for.test | 10 | 0.000907s | 0.001016s | 0.000856s | byte equality observed |
| serialize.test | 10 | 0.000952s | 0.001070s | 0.000898s | byte equality observed |
| serializer.test | 10 | 0.001476s | 0.001609s | 0.001460s | byte equality observed |
| snippets.test | 10 | 0.001115s | 0.001283s | 0.001055s | byte equality observed |
| static_resource.test | 10 | 0.000990s | 0.001082s | 0.000933s | byte equality observed |
| storage_ptr.test | 10 | 0.000940s | 0.001031s | 0.000918s | byte equality observed |
| stream_parser.test | 1 | 0.041436s | 0.047382s | 0.038634s | native test oracle; output varies |
| string.test | 10 | 0.001562s | 0.001666s | 0.001379s | byte equality observed |
| string_view.test | 10 | 0.000916s | 0.001008s | 0.000867s | byte equality observed |
| utf8.test | 10 | 0.000900s | 0.000969s | 0.000874s | byte equality observed |
| value.test | 10 | 0.001742s | 0.001828s | 0.001908s | native test oracle; output varies |
| value_from.test | 10 | 0.001058s | 0.001192s | 0.001018s | byte equality observed |
| value_ref.test | 10 | 0.000969s | 0.001073s | 0.000906s | byte equality observed |
| value_stack.test | 10 | 0.000935s | 0.000999s | 0.000895s | byte equality observed |
| value_to.test | 10 | 0.001545s | 0.001702s | 0.001507s | native test oracle; output varies |
| visit.test | 10 | 0.000939s | 0.001058s | 0.000925s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
