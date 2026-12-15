# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.286733 | 6.694591 | 6.904372 | 0.003498 | 0.003273 | 0.003690 |
| basic_parser.test | RUN | 6.692529 | 153.719443 | 103.826062 | 0.810795 | 0.271325 | 1.109427 |
| conversion.test | RUN | 0.936095 | 2.530377 | 3.658134 | 0.001729 | 0.002109 | 0.002158 |
| doc_background.test | RUN | 0.916174 | 2.547384 | 3.543317 | 0.002096 | 0.002178 | 0.002088 |
| doc_forward_conversion.test | RUN | 0.945132 | 2.967805 | 3.881434 | 0.002123 | 0.002012 | 0.001796 |
| doc_parsing.test | RUN | 0.940243 | 2.803653 | 3.673756 | 0.002202 | 0.002326 | 0.002524 |
| doc_quick_look.test | RUN | 1.235863 | 3.353195 | 4.891809 | 0.001837 | 0.001972 | 0.002138 |
| doc_serializing.test | RUN | 0.878906 | 2.437008 | 3.361556 | 0.002292 | 0.001875 | 0.001806 |
| doc_storage_ptr.test | RUN | 0.855058 | 2.521688 | 3.399841 | 0.001892 | 0.002224 | 0.002206 |
| doc_uses_allocator.test | RUN | 0.848712 | 2.334814 | 3.327900 | 0.002063 | 0.002253 | 0.002268 |
| doc_using_numbers.test | RUN | 0.958340 | 2.406449 | 3.762479 | 0.002022 | 0.002117 | 0.002179 |
| double.test | RUN | 0.986582 | 4.183987 | 4.448737 | 1.870893 | 1.955716 | 1.827243 |
| error.test | RUN | 0.726876 | 2.250487 | 2.868619 | 0.002196 | 0.002128 | 0.002280 |
| fwd.test | RUN | 0.840756 | 2.351340 | 3.631808 | 0.001998 | 0.002238 | 0.002296 |
| json.test | RUN | 0.914474 | 2.708594 | 3.921420 | 0.002166 | 0.001878 | 0.002264 |
| kind.test | RUN | 0.698170 | 2.212157 | 2.696588 | 0.002014 | 0.002144 | 0.001944 |
| memory_resource.test | RUN | 0.943084 | 2.857882 | 3.683916 | 0.002161 | 0.002208 | 0.001959 |
| monotonic_resource.test | RUN | 0.908857 | 2.674658 | 3.366187 | 0.003108 | 0.002641 | 0.003117 |
| natvis.test | RUN | 0.872318 | 2.569856 | 3.442572 | 0.002202 | 0.002277 | 0.002526 |
| null_resource.test | RUN | 0.745353 | 2.118856 | 2.618519 | 0.002260 | 0.002065 | 0.002011 |
| object.test | RUN | 1.476153 | 7.648708 | 8.352285 | 0.009755 | 0.008222 | 0.008322 |
| parse.test | RUN | 0.992150 | 3.884803 | 3.709310 | 0.002558 | 0.002924 | 0.003046 |
| parser.test | RUN | 0.921617 | 3.354891 | 3.393929 | 0.002457 | 0.002233 | 0.002374 |
| pilfer.test | RUN | 0.487664 | 1.529586 | 1.711822 | 0.002031 | 0.002130 | 0.001901 |
| pointer.test | RUN | 1.066848 | 4.629897 | 4.310024 | 0.002374 | 0.002830 | 0.002179 |
| result_for.test | RUN | 0.893379 | 2.757889 | 3.388299 | 0.001933 | 0.002178 | 0.001949 |
| serialize.test | RUN | 0.911193 | 2.847174 | 3.665683 | 0.002092 | 0.002230 | 0.002192 |
| serializer.test | RUN | 1.363954 | 8.118907 | 7.416462 | 0.003354 | 0.003319 | 0.003508 |
| snippets.test | RUN | 2.123137 | 10.943562 | 11.450452 | 0.002510 | 0.002440 | 0.001994 |
| static_resource.test | RUN | 0.894455 | 2.456570 | 3.500016 | 0.002280 | 0.002080 | 0.002150 |
| storage_ptr.test | RUN | 0.897697 | 2.626185 | 3.415978 | 0.002312 | 0.002374 | 0.002135 |
| stream_parser.test | RUN | 1.078275 | 4.566682 | 4.352744 | 0.124418 | 0.127681 | 0.103954 |
| string.test | RUN | 1.867600 | 11.982203 | 11.479664 | 0.003714 | 0.003625 | 0.003133 |
| string_view.test | RUN | 0.555450 | 1.674325 | 2.097617 | 0.002082 | 0.002129 | 0.001888 |
| value.test | RUN | 1.772682 | 12.017717 | 9.191067 | 0.004738 | 0.003850 | 0.005323 |
| value_from.test | RUN | 1.717645 | 7.909463 | 8.571988 | 0.002416 | 0.002324 | 0.002656 |
| value_stack.test | RUN | 0.861478 | 2.540882 | 3.160206 | 0.001944 | 0.002322 | 0.002116 |
| value_to.test | RUN | 3.876104 | 23.485038 | 22.093364 | 0.003783 | 0.003892 | 0.003838 |
| value_ref.test | RUN | 1.015797 | 3.364662 | 4.083421 | 0.002452 | 0.002218 | 0.002250 |
| utf8.test | RUN | 0.778409 | 2.255006 | 2.770666 | 0.002122 | 0.002002 | 0.002096 |
| visit.test | RUN | 0.971174 | 3.731632 | 3.988030 | 0.002275 | 0.002178 | 0.002267 |
| d2s_intrinsics_test.test | RUN | 0.709055 | 2.040234 | 2.674254 | 0.002140 | 0.002204 | 0.002113 |
| d2s_table_test.test | RUN | 0.728388 | 2.264232 | 2.539503 | 0.002096 | 0.002104 | 0.001922 |
| d2s_test.test | RUN | 0.778920 | 2.933325 | 3.013825 | 0.002284 | 0.002129 | 0.002108 |
| parse_into.test | RUN | 21.909745 | 187.865895 | 123.651194 | 0.003300 | 0.003210 | 0.003313 |
| limits.test | RUN | 2.852559 | 17.457169 | 13.274332 | 0.002388 | 0.002248 | 0.002164 |
| header_only.test | RUN | 1.821003 | 13.210529 | 10.553752 | 0.002056 | 0.002068 | 0.002037 |
| no_exceptions.test | RUN | 2.910894 | 14.924255 | 12.402985 | 0.002098 | 0.001925 | 0.002074 |
| intrusive_macros.test | RUN | 2.246742 | 13.630124 | 11.480813 | 0.002052 | 0.002050 | 0.002262 |
| _gdb-printers.test | RUN | 0.433015 | 1.081517 | 1.420172 | 0.238829 | 0.392150 | 0.273811 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.912× | 0.911×, 0.914× | 1.016× |
| clang | 1.106× | 1.096×, 1.115× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 7 | 0.002162s | 0.001981s | 0.002035s | native test oracle; output varies |
| basic_parser.test | 1 | 0.481563s | 0.298725s | 0.651957s | native test oracle; output varies |
| conversion.test | 10 | 0.001153s | 0.001176s | 0.001137s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001158s | 0.001183s | 0.001134s | byte equality observed |
| d2s_table_test.test | 10 | 0.001180s | 0.001170s | 0.001152s | byte equality observed |
| d2s_test.test | 10 | 0.001242s | 0.001220s | 0.001191s | byte equality observed |
| doc_background.test | 10 | 0.001206s | 0.001205s | 0.001118s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001213s | 0.001267s | 0.001196s | byte equality observed |
| doc_parsing.test | 10 | 0.001235s | 0.001290s | 0.001190s | byte equality observed |
| doc_quick_look.test | 10 | 0.001201s | 0.001220s | 0.001160s | byte equality observed |
| doc_serializing.test | 10 | 0.001184s | 0.001181s | 0.001140s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001193s | 0.001196s | 0.001170s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001189s | 0.001174s | 0.001151s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001211s | 0.001180s | 0.001138s | byte equality observed |
| double.test | 1 | 1.152169s | 1.186616s | 1.180370s | native test oracle; output varies |
| error.test | 10 | 0.001281s | 0.001302s | 0.001306s | byte equality observed |
| fwd.test | 10 | 0.001150s | 0.001176s | 0.001178s | byte equality observed |
| header_only.test | 10 | 0.001139s | 0.001135s | 0.001140s | byte equality observed |
| intrusive_macros.test | 10 | 0.001199s | 0.001194s | 0.001196s | byte equality observed |
| json.test | 10 | 0.001179s | 0.001165s | 0.001202s | byte equality observed |
| kind.test | 10 | 0.001199s | 0.001199s | 0.001202s | byte equality observed |
| limits.test | 10 | 0.001426s | 0.001406s | 0.001391s | byte equality observed |
| memory_resource.test | 10 | 0.001208s | 0.001204s | 0.001186s | byte equality observed |
| monotonic_resource.test | 10 | 0.001758s | 0.001572s | 0.001660s | byte equality observed |
| natvis.test | 10 | 0.001230s | 0.001210s | 0.001184s | byte equality observed |
| no_exceptions.test | 10 | 0.001209s | 0.001233s | 0.001173s | byte equality observed |
| null_resource.test | 10 | 0.001232s | 0.001223s | 0.001199s | byte equality observed |
| object.test | 4 | 0.004979s | 0.004033s | 0.004983s | native test oracle; output varies |
| parse.test | 10 | 0.001703s | 0.001660s | 0.001752s | byte equality observed |
| parse_into.test | 7 | 0.002725s | 0.002595s | 0.002548s | native test oracle; output varies |
| parser.test | 10 | 0.001372s | 0.001353s | 0.001321s | byte equality observed |
| pilfer.test | 10 | 0.001154s | 0.001151s | 0.001164s | byte equality observed |
| pointer.test | 10 | 0.001387s | 0.001361s | 0.001376s | byte equality observed |
| result_for.test | 10 | 0.001182s | 0.001181s | 0.001150s | byte equality observed |
| serialize.test | 10 | 0.001231s | 0.001253s | 0.001208s | byte equality observed |
| serializer.test | 8 | 0.002014s | 0.002032s | 0.001998s | native test oracle; output varies |
| snippets.test | 10 | 0.001418s | 0.001417s | 0.001397s | byte equality observed |
| static_resource.test | 10 | 0.001264s | 0.001266s | 0.001228s | byte equality observed |
| storage_ptr.test | 10 | 0.001237s | 0.001248s | 0.001214s | byte equality observed |
| stream_parser.test | 1 | 0.080185s | 0.078115s | 0.056693s | native test oracle; output varies |
| string.test | 8 | 0.002066s | 0.001808s | 0.002035s | native test oracle; output varies |
| string_view.test | 10 | 0.001161s | 0.001176s | 0.001160s | byte equality observed |
| utf8.test | 10 | 0.001164s | 0.001167s | 0.001159s | byte equality observed |
| value.test | 7 | 0.002603s | 0.002349s | 0.002925s | native test oracle; output varies |
| value_from.test | 10 | 0.001379s | 0.001374s | 0.001367s | byte equality observed |
| value_ref.test | 10 | 0.001244s | 0.001230s | 0.001211s | byte equality observed |
| value_stack.test | 10 | 0.001226s | 0.001216s | 0.001196s | byte equality observed |
| value_to.test | 9 | 0.002196s | 0.002150s | 0.002113s | native test oracle; output varies |
| visit.test | 10 | 0.001230s | 0.001213s | 0.001183s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
