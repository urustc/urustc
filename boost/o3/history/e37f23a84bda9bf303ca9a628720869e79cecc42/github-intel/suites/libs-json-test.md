# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.122181 | 5.961806 | 5.138813 | 0.002589 | 0.002727 | 0.002925 |
| basic_parser.test | RUN | 7.796709 | 147.626527 | 86.784018 | 0.521099 | 0.268757 | 0.877001 |
| conversion.test | RUN | 0.752913 | 2.184941 | 2.511872 | 0.001771 | 0.001896 | 0.001724 |
| doc_background.test | RUN | 0.751553 | 2.215369 | 2.458142 | 0.001773 | 0.001763 | 0.001707 |
| doc_forward_conversion.test | RUN | 0.793443 | 2.575350 | 2.797811 | 0.001899 | 0.001969 | 0.001767 |
| doc_parsing.test | RUN | 0.804971 | 2.418703 | 2.627094 | 0.001954 | 0.001760 | 0.001863 |
| doc_quick_look.test | RUN | 1.057838 | 2.904986 | 3.450103 | 0.001896 | 0.001794 | 0.001635 |
| doc_serializing.test | RUN | 0.721282 | 2.098404 | 2.360231 | 0.001764 | 0.001664 | 0.001692 |
| doc_storage_ptr.test | RUN | 0.719818 | 2.164818 | 2.399998 | 0.001582 | 0.001774 | 0.001824 |
| doc_uses_allocator.test | RUN | 0.730675 | 2.116133 | 2.392580 | 0.001830 | 0.001812 | 0.001757 |
| doc_using_numbers.test | RUN | 0.796017 | 2.238266 | 2.618211 | 0.001615 | 0.001808 | 0.001718 |
| double.test | RUN | 0.849770 | 3.787899 | 2.992658 | 1.807646 | 1.789024 | 1.864815 |
| error.test | RUN | 0.615028 | 2.118106 | 2.079266 | 0.001919 | 0.001812 | 0.001838 |
| fwd.test | RUN | 0.730544 | 2.110763 | 2.550697 | 0.001755 | 0.001752 | 0.001660 |
| json.test | RUN | 0.763456 | 2.392145 | 2.675463 | 0.001914 | 0.001813 | 0.001856 |
| kind.test | RUN | 0.590381 | 1.946736 | 1.960719 | 0.001750 | 0.001832 | 0.001808 |
| memory_resource.test | RUN | 0.795945 | 2.554033 | 2.570992 | 0.001811 | 0.001726 | 0.001710 |
| monotonic_resource.test | RUN | 0.730926 | 2.460678 | 2.419472 | 0.002701 | 0.002557 | 0.002594 |
| natvis.test | RUN | 0.717965 | 2.267743 | 2.492980 | 0.001602 | 0.001864 | 0.001810 |
| null_resource.test | RUN | 0.583401 | 1.983133 | 1.924534 | 0.001824 | 0.001843 | 0.001828 |
| object.test | RUN | 1.322572 | 7.037720 | 5.706674 | 0.007843 | 0.006519 | 0.006658 |
| parse.test | RUN | 0.806139 | 3.551693 | 2.912678 | 0.002516 | 0.002500 | 0.002425 |
| parser.test | RUN | 0.771041 | 3.001180 | 2.691907 | 0.002158 | 0.002068 | 0.001982 |
| pilfer.test | RUN | 0.405396 | 1.354567 | 1.320975 | 0.001845 | 0.001530 | 0.001772 |
| pointer.test | RUN | 0.936611 | 4.072666 | 3.371933 | 0.002338 | 0.002094 | 0.002060 |
| result_for.test | RUN | 0.741515 | 2.410211 | 2.584233 | 0.001591 | 0.001801 | 0.001697 |
| serialize.test | RUN | 0.760992 | 2.486308 | 2.448999 | 0.001917 | 0.001884 | 0.001794 |
| serializer.test | RUN | 1.278074 | 7.280649 | 5.867748 | 0.003189 | 0.002994 | 0.003126 |
| snippets.test | RUN | 2.096279 | 10.202860 | 8.618322 | 0.002244 | 0.001813 | 0.002176 |
| static_resource.test | RUN | 0.719398 | 2.214628 | 2.333872 | 0.001939 | 0.001948 | 0.001819 |
| storage_ptr.test | RUN | 0.756443 | 2.425453 | 2.566896 | 0.001615 | 0.001853 | 0.001860 |
| stream_parser.test | RUN | 0.951821 | 4.518723 | 3.631822 | 0.115477 | 0.133361 | 0.104182 |
| string.test | RUN | 1.840493 | 11.366242 | 8.907326 | 0.003112 | 0.002682 | 0.002962 |
| string_view.test | RUN | 0.444861 | 1.454225 | 1.479193 | 0.001707 | 0.001872 | 0.001822 |
| value.test | RUN | 1.622670 | 11.513303 | 7.883508 | 0.003757 | 0.003395 | 0.004554 |
| value_from.test | RUN | 1.560935 | 7.076923 | 6.546307 | 0.002023 | 0.002064 | 0.002054 |
| value_stack.test | RUN | 0.711269 | 2.177395 | 2.305447 | 0.001870 | 0.001802 | 0.001814 |
| value_to.test | RUN | 3.663623 | 22.122957 | 17.322495 | 0.003290 | 0.003153 | 0.003426 |
| value_ref.test | RUN | 0.844937 | 3.170245 | 2.948443 | 0.001840 | 0.001926 | 0.002076 |
| utf8.test | RUN | 0.604757 | 2.061992 | 2.002744 | 0.001792 | 0.001796 | 0.001735 |
| visit.test | RUN | 0.842242 | 3.262254 | 2.791717 | 0.001628 | 0.001900 | 0.001729 |
| d2s_intrinsics_test.test | RUN | 0.606678 | 1.918766 | 1.940563 | 0.001810 | 0.001758 | 0.001785 |
| d2s_table_test.test | RUN | 0.615703 | 2.126387 | 2.056801 | 0.001800 | 0.001716 | 0.001878 |
| d2s_test.test | RUN | 0.654810 | 2.584287 | 2.386133 | 0.001888 | 0.001814 | 0.001833 |
| parse_into.test | RUN | 25.601952 | 177.799831 | 111.127458 | 0.003360 | 0.003031 | 0.002961 |
| limits.test | RUN | 2.771570 | 16.206231 | 11.668736 | 0.002215 | 0.002072 | 0.002110 |
| header_only.test | RUN | 1.805064 | 12.416934 | 7.880344 | 0.001690 | 0.001706 | 0.001720 |
| no_exceptions.test | RUN | 2.550677 | 14.101723 | 10.680990 | 0.001839 | 0.001800 | 0.001796 |
| intrusive_macros.test | RUN | 2.165274 | 13.471678 | 9.031961 | 0.001788 | 0.001867 | 0.001808 |
| _gdb-printers.test | RUN | 0.337444 | 0.930479 | 1.088325 | 0.206680 | 0.319961 | 0.231373 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.921× | 0.919×, 0.923× | 0.992× |
| clang | 1.194× | 1.194×, 1.194× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001829s | 0.001635s | 0.001732s | native test oracle; output varies |
| basic_parser.test | 1 | 0.351710s | 0.287739s | 0.653664s | native test oracle; output varies |
| conversion.test | 10 | 0.001008s | 0.001003s | 0.000955s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000995s | 0.001009s | 0.000947s | byte equality observed |
| d2s_table_test.test | 10 | 0.001046s | 0.001006s | 0.000979s | byte equality observed |
| d2s_test.test | 10 | 0.001091s | 0.001034s | 0.001012s | byte equality observed |
| doc_background.test | 10 | 0.001046s | 0.000974s | 0.000949s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001069s | 0.001050s | 0.001027s | byte equality observed |
| doc_parsing.test | 10 | 0.001080s | 0.001050s | 0.001042s | byte equality observed |
| doc_quick_look.test | 10 | 0.001050s | 0.000994s | 0.001005s | byte equality observed |
| doc_serializing.test | 10 | 0.001048s | 0.000972s | 0.000988s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001044s | 0.000997s | 0.000997s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001043s | 0.000981s | 0.000966s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001060s | 0.000979s | 0.000976s | byte equality observed |
| double.test | 1 | 1.156208s | 1.095505s | 1.161329s | native test oracle; output varies |
| error.test | 10 | 0.001122s | 0.001141s | 0.001120s | byte equality observed |
| fwd.test | 10 | 0.001023s | 0.001041s | 0.001010s | byte equality observed |
| header_only.test | 10 | 0.000994s | 0.001019s | 0.000977s | byte equality observed |
| intrusive_macros.test | 10 | 0.001052s | 0.001058s | 0.001071s | byte equality observed |
| json.test | 10 | 0.001034s | 0.001038s | 0.001041s | byte equality observed |
| kind.test | 10 | 0.001057s | 0.001074s | 0.001052s | byte equality observed |
| limits.test | 10 | 0.001218s | 0.001226s | 0.001236s | byte equality observed |
| memory_resource.test | 10 | 0.001037s | 0.001056s | 0.001056s | byte equality observed |
| monotonic_resource.test | 10 | 0.001559s | 0.001537s | 0.001520s | byte equality observed |
| natvis.test | 10 | 0.001057s | 0.001070s | 0.001052s | byte equality observed |
| no_exceptions.test | 10 | 0.001028s | 0.001052s | 0.001032s | byte equality observed |
| null_resource.test | 10 | 0.001057s | 0.001068s | 0.001074s | byte equality observed |
| object.test | 5 | 0.004459s | 0.003791s | 0.004455s | native test oracle; output varies |
| parse.test | 10 | 0.001477s | 0.001479s | 0.001489s | byte equality observed |
| parse_into.test | 7 | 0.002493s | 0.002380s | 0.002293s | native test oracle; output varies |
| parser.test | 10 | 0.001159s | 0.001160s | 0.001180s | byte equality observed |
| pilfer.test | 10 | 0.001015s | 0.001014s | 0.001016s | byte equality observed |
| pointer.test | 10 | 0.001227s | 0.001237s | 0.001246s | byte equality observed |
| result_for.test | 10 | 0.001021s | 0.001040s | 0.001002s | byte equality observed |
| serialize.test | 10 | 0.001074s | 0.001091s | 0.001069s | byte equality observed |
| serializer.test | 10 | 0.001821s | 0.001837s | 0.001810s | native test oracle; output varies |
| snippets.test | 10 | 0.001233s | 0.001221s | 0.001224s | byte equality observed |
| static_resource.test | 10 | 0.001108s | 0.001109s | 0.001075s | byte equality observed |
| storage_ptr.test | 10 | 0.001067s | 0.001093s | 0.001044s | byte equality observed |
| stream_parser.test | 1 | 0.061865s | 0.080148s | 0.058653s | native test oracle; output varies |
| string.test | 9 | 0.001828s | 0.001636s | 0.001851s | native test oracle; output varies |
| string_view.test | 10 | 0.001010s | 0.001053s | 0.001012s | byte equality observed |
| utf8.test | 10 | 0.001010s | 0.001035s | 0.001005s | byte equality observed |
| value.test | 7 | 0.002324s | 0.002187s | 0.002786s | byte equality observed |
| value_from.test | 10 | 0.001209s | 0.001198s | 0.001207s | byte equality observed |
| value_ref.test | 10 | 0.001078s | 0.001081s | 0.001057s | byte equality observed |
| value_stack.test | 10 | 0.001042s | 0.001071s | 0.001054s | byte equality observed |
| value_to.test | 9 | 0.001926s | 0.001977s | 0.001971s | native test oracle; output varies |
| visit.test | 10 | 0.001050s | 0.001080s | 0.001054s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
