# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.780148 | 4.374457 | 3.601565 | 0.002026 | 0.001931 | 0.001864 |
| basic_parser.test | RUN | 4.778481 | 108.066128 | 59.547838 | 0.413144 | 0.182577 | 0.591226 |
| conversion.test | RUN | 0.532484 | 1.562069 | 1.780711 | 0.001506 | 0.001376 | 0.001013 |
| doc_background.test | RUN | 0.544687 | 1.551898 | 1.747680 | 0.001260 | 0.001203 | 0.001006 |
| doc_forward_conversion.test | RUN | 0.577267 | 1.851249 | 1.971333 | 0.001357 | 0.001382 | 0.001134 |
| doc_parsing.test | RUN | 0.574929 | 1.740681 | 1.777272 | 0.001364 | 0.001381 | 0.001063 |
| doc_quick_look.test | RUN | 0.738743 | 2.076606 | 2.428351 | 0.001216 | 0.001238 | 0.001142 |
| doc_serializing.test | RUN | 0.518788 | 1.516116 | 1.665908 | 0.001218 | 0.001274 | 0.001129 |
| doc_storage_ptr.test | RUN | 0.510892 | 1.566309 | 1.688516 | 0.001367 | 0.001329 | 0.001141 |
| doc_uses_allocator.test | RUN | 0.525237 | 1.544526 | 1.670416 | 0.001449 | 0.001226 | 0.001084 |
| doc_using_numbers.test | RUN | 0.568026 | 1.605695 | 1.820446 | 0.001284 | 0.001310 | 0.001259 |
| double.test | RUN | 0.613190 | 2.752997 | 2.251970 | 1.233347 | 1.205770 | 1.296198 |
| error.test | RUN | 0.439267 | 1.536398 | 1.281653 | 0.001244 | 0.001280 | 0.001062 |
| fwd.test | RUN | 0.495214 | 1.526870 | 1.668688 | 0.001172 | 0.001142 | 0.001077 |
| json.test | RUN | 0.519438 | 1.728532 | 1.914073 | 0.001314 | 0.001346 | 0.001138 |
| kind.test | RUN | 0.395824 | 1.370637 | 1.384714 | 0.001235 | 0.001308 | 0.001157 |
| memory_resource.test | RUN | 0.520921 | 1.850390 | 1.851204 | 0.001341 | 0.001382 | 0.001096 |
| monotonic_resource.test | RUN | 0.512429 | 1.736732 | 1.716421 | 0.001884 | 0.001818 | 0.001696 |
| natvis.test | RUN | 0.522402 | 1.623756 | 1.703202 | 0.001302 | 0.001187 | 0.001181 |
| null_resource.test | RUN | 0.431715 | 1.422067 | 1.411860 | 0.001323 | 0.001301 | 0.001320 |
| object.test | RUN | 0.917557 | 5.099414 | 4.181831 | 0.005334 | 0.004542 | 0.004937 |
| parse.test | RUN | 0.572627 | 2.524043 | 2.031381 | 0.001915 | 0.001757 | 0.001823 |
| parser.test | RUN | 0.552960 | 2.146467 | 1.882028 | 0.001440 | 0.001343 | 0.001483 |
| pilfer.test | RUN | 0.294745 | 0.982695 | 0.911265 | 0.001431 | 0.001180 | 0.001049 |
| pointer.test | RUN | 0.646143 | 2.920749 | 2.396863 | 0.001570 | 0.001646 | 0.001404 |
| result_for.test | RUN | 0.527791 | 1.748969 | 1.830532 | 0.001349 | 0.001451 | 0.001131 |
| serialize.test | RUN | 0.538609 | 1.822497 | 1.772900 | 0.001463 | 0.001444 | 0.001285 |
| serializer.test | RUN | 0.867627 | 5.245368 | 4.133019 | 0.002197 | 0.002403 | 0.002031 |
| snippets.test | RUN | 1.392833 | 7.285458 | 5.854186 | 0.001609 | 0.001600 | 0.001410 |
| static_resource.test | RUN | 0.512927 | 1.666279 | 1.714029 | 0.001254 | 0.001590 | 0.001244 |
| storage_ptr.test | RUN | 0.534450 | 1.746433 | 1.775324 | 0.001530 | 0.001394 | 0.001175 |
| stream_parser.test | RUN | 0.661864 | 3.550638 | 2.636690 | 0.074531 | 0.074226 | 0.065117 |
| string.test | RUN | 1.246874 | 8.301091 | 6.513250 | 0.002345 | 0.001966 | 0.002024 |
| string_view.test | RUN | 0.323625 | 1.055974 | 1.025853 | 0.001217 | 0.001619 | 0.001208 |
| value.test | RUN | 1.165041 | 8.690627 | 5.254786 | 0.002803 | 0.002473 | 0.002992 |
| value_from.test | RUN | 1.089881 | 5.462499 | 4.678192 | 0.001442 | 0.001643 | 0.001410 |
| value_stack.test | RUN | 0.513331 | 1.563178 | 1.666826 | 0.001368 | 0.001309 | 0.001274 |
| value_to.test | RUN | 2.542486 | 16.769483 | 11.971019 | 0.002490 | 0.002128 | 0.002152 |
| value_ref.test | RUN | 0.594582 | 2.233904 | 2.117210 | 0.001453 | 0.001396 | 0.001315 |
| utf8.test | RUN | 0.436986 | 1.453562 | 1.414253 | 0.001190 | 0.001346 | 0.001178 |
| visit.test | RUN | 0.574182 | 2.516161 | 2.006433 | 0.001238 | 0.001352 | 0.001273 |
| d2s_intrinsics_test.test | RUN | 0.419616 | 1.306791 | 1.378552 | 0.001374 | 0.001465 | 0.001169 |
| d2s_table_test.test | RUN | 0.440024 | 1.583260 | 1.478727 | 0.001402 | 0.001432 | 0.001245 |
| d2s_test.test | RUN | 0.462785 | 1.905005 | 1.660610 | 0.001339 | 0.001295 | 0.001317 |
| parse_into.test | RUN | 16.811630 | 136.453262 | 80.068123 | 0.002484 | 0.002182 | 0.002012 |
| limits.test | RUN | 1.858360 | 12.245280 | 8.067621 | 0.001699 | 0.001504 | 0.001310 |
| header_only.test | RUN | 1.280168 | 8.882452 | 5.852545 | 0.001294 | 0.001545 | 0.001127 |
| no_exceptions.test | RUN | 1.767525 | 9.981252 | 7.460252 | 0.001463 | 0.001728 | 0.001185 |
| intrusive_macros.test | RUN | 1.511915 | 10.069451 | 6.750743 | 0.001212 | 0.001491 | 0.001131 |
| _gdb-printers.test | RUN | 0.236236 | 0.666913 | 0.785991 | 0.155405 | 0.256278 | 0.166150 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.908× | 0.909×, 0.906× | 0.999× |
| clang | 1.146× | 1.141×, 1.150× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.001353s | 0.001172s | 0.001338s | byte equality observed |
| basic_parser.test | 1 | 0.284816s | 0.189406s | 0.429238s | native test oracle; output varies |
| conversion.test | 10 | 0.000714s | 0.000714s | 0.000721s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000713s | 0.000708s | 0.000718s | byte equality observed |
| d2s_table_test.test | 10 | 0.000740s | 0.000728s | 0.000735s | byte equality observed |
| d2s_test.test | 10 | 0.000769s | 0.000762s | 0.000754s | byte equality observed |
| doc_background.test | 10 | 0.000730s | 0.000711s | 0.000730s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000747s | 0.000744s | 0.000748s | byte equality observed |
| doc_parsing.test | 10 | 0.000773s | 0.000767s | 0.000749s | byte equality observed |
| doc_quick_look.test | 10 | 0.000751s | 0.000738s | 0.000731s | byte equality observed |
| doc_serializing.test | 10 | 0.000750s | 0.000727s | 0.000725s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000736s | 0.000728s | 0.000735s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000749s | 0.000712s | 0.000724s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000751s | 0.000715s | 0.000717s | byte equality observed |
| double.test | 1 | 0.829927s | 0.820163s | 0.865087s | native test oracle; output varies |
| error.test | 10 | 0.000787s | 0.000767s | 0.000831s | byte equality observed |
| fwd.test | 10 | 0.000732s | 0.000726s | 0.000724s | byte equality observed |
| header_only.test | 10 | 0.000721s | 0.000724s | 0.000717s | byte equality observed |
| intrusive_macros.test | 10 | 0.000761s | 0.000748s | 0.000742s | byte equality observed |
| json.test | 10 | 0.000741s | 0.000735s | 0.000758s | byte equality observed |
| kind.test | 10 | 0.000760s | 0.000743s | 0.000771s | byte equality observed |
| limits.test | 10 | 0.000902s | 0.000889s | 0.000891s | byte equality observed |
| memory_resource.test | 10 | 0.000762s | 0.000759s | 0.000759s | byte equality observed |
| monotonic_resource.test | 10 | 0.001125s | 0.001122s | 0.001122s | byte equality observed |
| natvis.test | 10 | 0.000768s | 0.000765s | 0.000770s | byte equality observed |
| no_exceptions.test | 10 | 0.000758s | 0.000750s | 0.000741s | byte equality observed |
| null_resource.test | 10 | 0.000782s | 0.000769s | 0.000775s | byte equality observed |
| object.test | 6 | 0.003325s | 0.002783s | 0.003260s | native test oracle; output varies |
| parse.test | 10 | 0.001073s | 0.001074s | 0.001069s | byte equality observed |
| parse_into.test | 8 | 0.001846s | 0.001789s | 0.001706s | native test oracle; output varies |
| parser.test | 10 | 0.000869s | 0.000832s | 0.000850s | byte equality observed |
| pilfer.test | 10 | 0.000739s | 0.000724s | 0.000737s | byte equality observed |
| pointer.test | 10 | 0.000884s | 0.000880s | 0.000888s | byte equality observed |
| result_for.test | 10 | 0.000747s | 0.000746s | 0.000738s | byte equality observed |
| serialize.test | 10 | 0.000758s | 0.000770s | 0.000755s | byte equality observed |
| serializer.test | 10 | 0.001335s | 0.001342s | 0.001351s | byte equality observed |
| snippets.test | 10 | 0.000898s | 0.000873s | 0.000884s | byte equality observed |
| static_resource.test | 10 | 0.000803s | 0.000784s | 0.000794s | byte equality observed |
| storage_ptr.test | 10 | 0.000785s | 0.000772s | 0.000778s | byte equality observed |
| stream_parser.test | 1 | 0.042615s | 0.040199s | 0.042693s | native test oracle; output varies |
| string.test | 10 | 0.001311s | 0.001127s | 0.001304s | byte equality observed |
| string_view.test | 10 | 0.000738s | 0.000742s | 0.000719s | byte equality observed |
| utf8.test | 10 | 0.000735s | 0.000732s | 0.000730s | byte equality observed |
| value.test | 10 | 0.001665s | 0.001564s | 0.001988s | native test oracle; output varies |
| value_from.test | 10 | 0.000873s | 0.000876s | 0.000862s | byte equality observed |
| value_ref.test | 10 | 0.000784s | 0.000766s | 0.000772s | byte equality observed |
| value_stack.test | 10 | 0.000768s | 0.000762s | 0.000758s | byte equality observed |
| value_to.test | 10 | 0.001410s | 0.001406s | 0.001409s | byte equality observed |
| visit.test | 10 | 0.000767s | 0.000751s | 0.000769s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
