# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.905832 | 4.768548 | 4.463532 | 0.002822 | 0.002639 | 0.002820 |
| basic_parser.test | RUN | 4.915953 | 115.832640 | 72.433155 | 0.535231 | 0.197661 | 0.697800 |
| conversion.test | RUN | 0.662180 | 1.767506 | 2.331141 | 0.001498 | 0.002005 | 0.001687 |
| doc_background.test | RUN | 0.668274 | 1.812200 | 2.298840 | 0.001444 | 0.001674 | 0.001746 |
| doc_forward_conversion.test | RUN | 0.670081 | 2.032635 | 2.516342 | 0.001616 | 0.001648 | 0.001778 |
| doc_parsing.test | RUN | 0.689191 | 1.955299 | 2.325009 | 0.001834 | 0.001789 | 0.001896 |
| doc_quick_look.test | RUN | 0.875119 | 2.391556 | 3.225514 | 0.001804 | 0.001652 | 0.001821 |
| doc_serializing.test | RUN | 0.623730 | 1.757437 | 2.180729 | 0.001839 | 0.001748 | 0.001706 |
| doc_storage_ptr.test | RUN | 0.631990 | 1.723022 | 2.150537 | 0.001610 | 0.001746 | 0.001659 |
| doc_uses_allocator.test | RUN | 0.622818 | 1.674063 | 2.189979 | 0.001902 | 0.001533 | 0.001718 |
| doc_using_numbers.test | RUN | 0.692253 | 1.793027 | 2.425033 | 0.001623 | 0.001846 | 0.001594 |
| double.test | RUN | 0.720942 | 3.026164 | 2.917442 | 1.359701 | 1.331674 | 1.451367 |
| error.test | RUN | 0.531533 | 1.679722 | 1.676071 | 0.001770 | 0.001799 | 0.001660 |
| fwd.test | RUN | 0.603985 | 1.683991 | 2.034282 | 0.001355 | 0.001774 | 0.001560 |
| json.test | RUN | 0.610904 | 1.981593 | 2.439970 | 0.001632 | 0.001800 | 0.001785 |
| kind.test | RUN | 0.467565 | 1.605067 | 1.688590 | 0.001756 | 0.001958 | 0.001793 |
| memory_resource.test | RUN | 0.692876 | 1.995568 | 2.246616 | 0.001633 | 0.001946 | 0.001752 |
| monotonic_resource.test | RUN | 0.621569 | 1.966873 | 2.143841 | 0.002572 | 0.002442 | 0.002382 |
| natvis.test | RUN | 0.643588 | 1.924064 | 2.132940 | 0.001767 | 0.001850 | 0.001810 |
| null_resource.test | RUN | 0.529196 | 1.539906 | 1.764032 | 0.001826 | 0.001874 | 0.001735 |
| object.test | RUN | 1.049223 | 5.551501 | 5.542700 | 0.006759 | 0.005672 | 0.006728 |
| parse.test | RUN | 0.698107 | 2.794956 | 2.392375 | 0.002348 | 0.002545 | 0.002312 |
| parser.test | RUN | 0.684352 | 2.412653 | 2.224544 | 0.002110 | 0.001847 | 0.001970 |
| pilfer.test | RUN | 0.363337 | 1.094094 | 1.104531 | 0.001788 | 0.001782 | 0.001690 |
| pointer.test | RUN | 0.772704 | 3.208837 | 2.969390 | 0.002112 | 0.002181 | 0.002209 |
| result_for.test | RUN | 0.647797 | 1.966598 | 2.225887 | 0.001818 | 0.001758 | 0.001779 |
| serialize.test | RUN | 0.659298 | 2.019686 | 2.315727 | 0.001779 | 0.002020 | 0.001764 |
| serializer.test | RUN | 1.005619 | 5.668398 | 5.497041 | 0.002682 | 0.002695 | 0.002509 |
| snippets.test | RUN | 1.556646 | 8.156563 | 7.018692 | 0.002140 | 0.002126 | 0.002012 |
| static_resource.test | RUN | 0.650062 | 1.884355 | 1.987274 | 0.001963 | 0.001958 | 0.001936 |
| storage_ptr.test | RUN | 0.675534 | 1.896137 | 2.404710 | 0.001844 | 0.001896 | 0.002008 |
| stream_parser.test | RUN | 0.808590 | 3.509338 | 3.407121 | 0.091758 | 0.111981 | 0.088762 |
| string.test | RUN | 1.350732 | 8.346297 | 7.663605 | 0.002826 | 0.002523 | 0.002824 |
| string_view.test | RUN | 0.397621 | 1.082790 | 1.284429 | 0.001855 | 0.001806 | 0.001778 |
| value.test | RUN | 1.304083 | 9.355191 | 6.174769 | 0.002938 | 0.003031 | 0.003386 |
| value_from.test | RUN | 1.269224 | 5.508423 | 5.887258 | 0.001995 | 0.002030 | 0.002082 |
| value_stack.test | RUN | 0.632320 | 1.802843 | 1.947594 | 0.001848 | 0.001990 | 0.001690 |
| value_to.test | RUN | 2.798375 | 17.691024 | 14.949132 | 0.003052 | 0.002820 | 0.003191 |
| value_ref.test | RUN | 0.730305 | 2.452831 | 2.608335 | 0.002017 | 0.001921 | 0.001907 |
| utf8.test | RUN | 0.535283 | 1.518651 | 1.829495 | 0.001846 | 0.001788 | 0.001718 |
| visit.test | RUN | 0.715195 | 2.777554 | 2.520664 | 0.001762 | 0.001786 | 0.001855 |
| d2s_intrinsics_test.test | RUN | 0.536854 | 1.518056 | 1.747832 | 0.001840 | 0.001793 | 0.001720 |
| d2s_table_test.test | RUN | 0.544264 | 1.687868 | 1.671713 | 0.001840 | 0.001850 | 0.001796 |
| d2s_test.test | RUN | 0.569717 | 2.032206 | 2.057248 | 0.001958 | 0.001936 | 0.001807 |
| parse_into.test | RUN | 17.120863 | 143.986947 | 88.735835 | 0.003031 | 0.002828 | 0.002776 |
| limits.test | RUN | 2.127859 | 12.482738 | 9.708052 | 0.002022 | 0.002134 | 0.002128 |
| header_only.test | RUN | 1.356282 | 9.375607 | 7.083068 | 0.001597 | 0.001794 | 0.001595 |
| no_exceptions.test | RUN | 2.090112 | 10.266403 | 8.678044 | 0.001820 | 0.001880 | 0.001821 |
| intrusive_macros.test | RUN | 1.646861 | 10.186321 | 8.175958 | 0.001881 | 0.001932 | 0.001686 |
| _gdb-printers.test | RUN | 0.305550 | 0.802865 | 1.042235 | 0.187480 | 0.295481 | 0.204248 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.864× | 0.865×, 0.864× | 1.000× |
| clang | 1.062× | 1.068×, 1.056× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001635s | 0.001458s | 0.001603s | byte equality observed |
| basic_parser.test | 1 | 0.352812s | 0.214239s | 0.441294s | native test oracle; output varies |
| conversion.test | 10 | 0.000957s | 0.000947s | 0.000941s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000955s | 0.000956s | 0.000953s | byte equality observed |
| d2s_table_test.test | 10 | 0.000976s | 0.000971s | 0.000972s | byte equality observed |
| d2s_test.test | 10 | 0.001037s | 0.001035s | 0.001006s | byte equality observed |
| doc_background.test | 10 | 0.000987s | 0.000961s | 0.000951s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001007s | 0.001000s | 0.000973s | byte equality observed |
| doc_parsing.test | 10 | 0.001020s | 0.001000s | 0.000992s | byte equality observed |
| doc_quick_look.test | 10 | 0.000994s | 0.000971s | 0.000966s | byte equality observed |
| doc_serializing.test | 10 | 0.000983s | 0.000950s | 0.000951s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000989s | 0.000983s | 0.000968s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000985s | 0.000980s | 0.000952s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001000s | 0.000959s | 0.000941s | byte equality observed |
| double.test | 1 | 0.861298s | 0.813363s | 0.854594s | native test oracle; output varies |
| error.test | 10 | 0.001040s | 0.001007s | 0.001041s | byte equality observed |
| fwd.test | 10 | 0.000962s | 0.000963s | 0.000995s | byte equality observed |
| header_only.test | 10 | 0.000939s | 0.000943s | 0.000956s | byte equality observed |
| intrusive_macros.test | 10 | 0.000991s | 0.000986s | 0.001009s | byte equality observed |
| json.test | 10 | 0.000968s | 0.000977s | 0.000982s | byte equality observed |
| kind.test | 10 | 0.001001s | 0.000994s | 0.001009s | byte equality observed |
| limits.test | 10 | 0.001167s | 0.001156s | 0.001154s | byte equality observed |
| memory_resource.test | 10 | 0.000991s | 0.000991s | 0.001001s | byte equality observed |
| monotonic_resource.test | 10 | 0.001432s | 0.001334s | 0.001375s | byte equality observed |
| natvis.test | 10 | 0.001007s | 0.000998s | 0.000996s | byte equality observed |
| no_exceptions.test | 10 | 0.000989s | 0.000987s | 0.001000s | byte equality observed |
| null_resource.test | 10 | 0.001016s | 0.001018s | 0.001029s | byte equality observed |
| object.test | 5 | 0.003803s | 0.003203s | 0.003792s | native test oracle; output varies |
| parse.test | 10 | 0.001381s | 0.001409s | 0.001431s | byte equality observed |
| parse_into.test | 7 | 0.002279s | 0.002204s | 0.002110s | native test oracle; output varies |
| parser.test | 10 | 0.001106s | 0.001083s | 0.001100s | byte equality observed |
| pilfer.test | 10 | 0.000948s | 0.000966s | 0.000991s | byte equality observed |
| pointer.test | 10 | 0.001138s | 0.001151s | 0.001156s | byte equality observed |
| result_for.test | 10 | 0.000958s | 0.000980s | 0.000958s | byte equality observed |
| serialize.test | 10 | 0.001017s | 0.001014s | 0.001007s | byte equality observed |
| serializer.test | 10 | 0.001617s | 0.001610s | 0.001620s | byte equality observed |
| snippets.test | 10 | 0.001161s | 0.001145s | 0.001166s | byte equality observed |
| static_resource.test | 10 | 0.001041s | 0.001042s | 0.001050s | byte equality observed |
| storage_ptr.test | 10 | 0.001021s | 0.001030s | 0.001017s | byte equality observed |
| stream_parser.test | 1 | 0.049824s | 0.064897s | 0.046161s | native test oracle; output varies |
| string.test | 9 | 0.001616s | 0.001450s | 0.001637s | byte equality observed |
| string_view.test | 10 | 0.000973s | 0.000977s | 0.000965s | byte equality observed |
| utf8.test | 10 | 0.000967s | 0.000971s | 0.000964s | byte equality observed |
| value.test | 9 | 0.002049s | 0.001877s | 0.002288s | native test oracle; output varies |
| value_from.test | 10 | 0.001128s | 0.001127s | 0.001118s | byte equality observed |
| value_ref.test | 10 | 0.001013s | 0.001034s | 0.001031s | byte equality observed |
| value_stack.test | 10 | 0.001005s | 0.001012s | 0.001018s | byte equality observed |
| value_to.test | 10 | 0.001738s | 0.001716s | 0.001766s | native test oracle; output varies |
| visit.test | 10 | 0.001012s | 0.000997s | 0.001031s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
