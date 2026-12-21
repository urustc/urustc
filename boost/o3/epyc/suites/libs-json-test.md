# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.301761 | 6.726812 | 6.879536 | 0.003409 | 0.003405 | 0.003727 |
| basic_parser.test | RUN | 8.297301 | 159.443619 | 98.419685 | 0.693697 | 0.273439 | 1.114052 |
| conversion.test | RUN | 0.932791 | 2.568826 | 3.638054 | 0.001888 | 0.001973 | 0.002078 |
| doc_background.test | RUN | 0.899171 | 2.633157 | 3.633530 | 0.002018 | 0.002244 | 0.002096 |
| doc_forward_conversion.test | RUN | 0.931666 | 3.024442 | 3.949470 | 0.002138 | 0.002082 | 0.002332 |
| doc_parsing.test | RUN | 0.985423 | 2.827173 | 3.623826 | 0.002180 | 0.002301 | 0.001880 |
| doc_quick_look.test | RUN | 1.198273 | 3.416632 | 4.966062 | 0.002493 | 0.001772 | 0.002068 |
| doc_serializing.test | RUN | 0.858804 | 2.513857 | 3.450142 | 0.001919 | 0.001947 | 0.001944 |
| doc_storage_ptr.test | RUN | 0.851176 | 2.487904 | 3.420818 | 0.002120 | 0.002319 | 0.002014 |
| doc_uses_allocator.test | RUN | 0.904279 | 2.458116 | 3.321409 | 0.001999 | 0.002323 | 0.002114 |
| doc_using_numbers.test | RUN | 0.955500 | 2.499862 | 3.747096 | 0.002050 | 0.002274 | 0.001912 |
| double.test | RUN | 1.023727 | 4.318747 | 4.404972 | 2.040807 | 1.644183 | 2.117818 |
| error.test | RUN | 0.706960 | 2.396640 | 2.808085 | 0.001932 | 0.001907 | 0.002102 |
| fwd.test | RUN | 0.828312 | 2.580734 | 3.313919 | 0.001925 | 0.002338 | 0.001800 |
| json.test | RUN | 0.864015 | 2.965031 | 3.749306 | 0.001865 | 0.002187 | 0.001957 |
| kind.test | RUN | 0.667548 | 2.250050 | 2.748987 | 0.002178 | 0.002360 | 0.002102 |
| memory_resource.test | RUN | 0.925714 | 2.767895 | 3.678032 | 0.001849 | 0.002314 | 0.002208 |
| monotonic_resource.test | RUN | 0.812580 | 2.734390 | 3.270837 | 0.003187 | 0.002764 | 0.003043 |
| natvis.test | RUN | 0.866984 | 2.671417 | 3.247470 | 0.002068 | 0.002039 | 0.001884 |
| null_resource.test | RUN | 0.732644 | 2.209119 | 2.874347 | 0.002235 | 0.002198 | 0.002200 |
| object.test | RUN | 1.519385 | 7.885472 | 7.324488 | 0.008866 | 0.007590 | 0.008110 |
| parse.test | RUN | 0.991928 | 3.999845 | 4.088069 | 0.002708 | 0.003066 | 0.003124 |
| parser.test | RUN | 0.918973 | 3.409495 | 3.772897 | 0.002271 | 0.002445 | 0.002132 |
| pilfer.test | RUN | 0.491069 | 1.548658 | 1.601806 | 0.002070 | 0.002114 | 0.001918 |
| pointer.test | RUN | 1.078170 | 4.529813 | 4.940467 | 0.002450 | 0.002540 | 0.002446 |
| result_for.test | RUN | 0.897955 | 2.768601 | 3.363768 | 0.001643 | 0.002216 | 0.001935 |
| serialize.test | RUN | 0.910344 | 2.865387 | 3.352667 | 0.002146 | 0.002249 | 0.002283 |
| serializer.test | RUN | 1.443461 | 7.977676 | 7.952132 | 0.003438 | 0.003680 | 0.003442 |
| snippets.test | RUN | 2.311479 | 11.403343 | 10.422481 | 0.001968 | 0.002548 | 0.002457 |
| static_resource.test | RUN | 0.881845 | 2.558310 | 3.313966 | 0.002112 | 0.002324 | 0.002204 |
| storage_ptr.test | RUN | 0.935120 | 2.691143 | 3.436910 | 0.001994 | 0.002502 | 0.001932 |
| stream_parser.test | RUN | 1.090672 | 4.554959 | 4.522690 | 0.129418 | 0.128847 | 0.109693 |
| string.test | RUN | 2.009852 | 11.967350 | 11.164425 | 0.003649 | 0.002735 | 0.003212 |
| string_view.test | RUN | 0.531735 | 1.683454 | 1.849970 | 0.001892 | 0.002238 | 0.001916 |
| value.test | RUN | 1.894556 | 12.514553 | 9.809780 | 0.004831 | 0.003854 | 0.005595 |
| value_from.test | RUN | 1.804429 | 7.538339 | 8.169021 | 0.002376 | 0.002302 | 0.002644 |
| value_stack.test | RUN | 0.856506 | 2.352667 | 3.234597 | 0.002232 | 0.002002 | 0.001982 |
| value_to.test | RUN | 4.081536 | 23.824315 | 20.386517 | 0.003680 | 0.004078 | 0.003376 |
| value_ref.test | RUN | 1.005325 | 3.434332 | 4.211653 | 0.001998 | 0.002454 | 0.002166 |
| utf8.test | RUN | 0.751500 | 2.441630 | 2.801250 | 0.002074 | 0.002075 | 0.002188 |
| visit.test | RUN | 1.012756 | 3.815299 | 3.750621 | 0.001818 | 0.002120 | 0.002178 |
| d2s_intrinsics_test.test | RUN | 0.725254 | 2.244206 | 2.563590 | 0.002031 | 0.002144 | 0.001830 |
| d2s_table_test.test | RUN | 0.741454 | 2.398552 | 2.897493 | 0.002140 | 0.002166 | 0.002134 |
| d2s_test.test | RUN | 0.774311 | 2.743495 | 3.296026 | 0.002238 | 0.002173 | 0.002312 |
| parse_into.test | RUN | 25.359478 | 193.841195 | 119.901541 | 0.003109 | 0.003646 | 0.002905 |
| limits.test | RUN | 3.047916 | 16.840700 | 14.251734 | 0.002332 | 0.002566 | 0.002318 |
| header_only.test | RUN | 2.094962 | 12.708278 | 10.065687 | 0.002055 | 0.001826 | 0.002021 |
| no_exceptions.test | RUN | 2.846576 | 15.390829 | 12.833504 | 0.002222 | 0.002318 | 0.001938 |
| intrusive_macros.test | RUN | 2.343712 | 13.757026 | 11.647389 | 0.001760 | 0.002096 | 0.001938 |
| _gdb-printers.test | RUN | 0.422144 | 1.120100 | 1.537860 | 0.253516 | 0.386028 | 0.259238 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.944× | 0.932×, 0.956× | 0.989× |
| clang | 1.114× | 1.118×, 1.111× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 8 | 0.002109s | 0.001915s | 0.002041s | native test oracle; output varies |
| basic_parser.test | 1 | 0.406265s | 0.296216s | 0.642714s | native test oracle; output varies |
| conversion.test | 10 | 0.001129s | 0.001159s | 0.001172s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001127s | 0.001157s | 0.001171s | byte equality observed |
| d2s_table_test.test | 10 | 0.001160s | 0.001174s | 0.001183s | byte equality observed |
| d2s_test.test | 10 | 0.001224s | 0.001237s | 0.001228s | byte equality observed |
| doc_background.test | 10 | 0.001175s | 0.001152s | 0.001158s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001213s | 0.001213s | 0.001204s | byte equality observed |
| doc_parsing.test | 10 | 0.001236s | 0.001216s | 0.001213s | byte equality observed |
| doc_quick_look.test | 10 | 0.001189s | 0.001218s | 0.001185s | byte equality observed |
| doc_serializing.test | 10 | 0.001191s | 0.001147s | 0.001160s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001187s | 0.001185s | 0.001178s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001191s | 0.001146s | 0.001173s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001197s | 0.001140s | 0.001157s | byte equality observed |
| double.test | 1 | 1.194362s | 1.200797s | 1.188378s | native test oracle; output varies |
| error.test | 10 | 0.001273s | 0.001253s | 0.001296s | byte equality observed |
| fwd.test | 10 | 0.001152s | 0.001123s | 0.001172s | byte equality observed |
| header_only.test | 10 | 0.001146s | 0.001133s | 0.001141s | byte equality observed |
| intrusive_macros.test | 10 | 0.001209s | 0.001169s | 0.001226s | byte equality observed |
| json.test | 10 | 0.001179s | 0.001144s | 0.001196s | byte equality observed |
| kind.test | 10 | 0.001201s | 0.001178s | 0.001212s | byte equality observed |
| limits.test | 10 | 0.001393s | 0.001377s | 0.001391s | byte equality observed |
| memory_resource.test | 10 | 0.001198s | 0.001178s | 0.001224s | byte equality observed |
| monotonic_resource.test | 10 | 0.001786s | 0.001542s | 0.001687s | byte equality observed |
| natvis.test | 10 | 0.001219s | 0.001178s | 0.001201s | byte equality observed |
| no_exceptions.test | 10 | 0.001190s | 0.001168s | 0.001188s | byte equality observed |
| null_resource.test | 10 | 0.001217s | 0.001212s | 0.001218s | byte equality observed |
| object.test | 4 | 0.004876s | 0.004064s | 0.004868s | native test oracle; output varies |
| parse.test | 10 | 0.001656s | 0.001637s | 0.001704s | byte equality observed |
| parse_into.test | 5 | 0.002706s | 0.002603s | 0.002565s | native test oracle; output varies |
| parser.test | 10 | 0.001326s | 0.001294s | 0.001333s | byte equality observed |
| pilfer.test | 10 | 0.001162s | 0.001143s | 0.001159s | byte equality observed |
| pointer.test | 10 | 0.001391s | 0.001368s | 0.001386s | byte equality observed |
| result_for.test | 10 | 0.001180s | 0.001151s | 0.001159s | byte equality observed |
| serialize.test | 10 | 0.001239s | 0.001213s | 0.001208s | byte equality observed |
| serializer.test | 9 | 0.001990s | 0.001944s | 0.001934s | native test oracle; output varies |
| snippets.test | 10 | 0.001392s | 0.001359s | 0.001384s | byte equality observed |
| static_resource.test | 10 | 0.001253s | 0.001233s | 0.001244s | byte equality observed |
| storage_ptr.test | 10 | 0.001231s | 0.001202s | 0.001210s | byte equality observed |
| stream_parser.test | 1 | 0.080572s | 0.078293s | 0.056900s | native test oracle; output varies |
| string.test | 8 | 0.002013s | 0.001735s | 0.001994s | native test oracle; output varies |
| string_view.test | 10 | 0.001155s | 0.001138s | 0.001151s | byte equality observed |
| utf8.test | 10 | 0.001157s | 0.001147s | 0.001177s | byte equality observed |
| value.test | 7 | 0.002573s | 0.002326s | 0.002931s | native test oracle; output varies |
| value_from.test | 10 | 0.001377s | 0.001328s | 0.001365s | byte equality observed |
| value_ref.test | 10 | 0.001231s | 0.001201s | 0.001207s | byte equality observed |
| value_stack.test | 10 | 0.001204s | 0.001178s | 0.001193s | byte equality observed |
| value_to.test | 9 | 0.002092s | 0.002105s | 0.002130s | native test oracle; output varies |
| visit.test | 10 | 0.001211s | 0.001188s | 0.001199s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
