# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.818929 | 4.324568 | 3.685124 | 0.002123 | 0.002094 | 0.002003 |
| basic_parser.test | RUN | 6.169637 | 102.793080 | 60.084994 | 0.348297 | 0.181261 | 0.590521 |
| conversion.test | RUN | 0.560965 | 1.574127 | 1.812032 | 0.001278 | 0.001368 | 0.001220 |
| doc_background.test | RUN | 0.570403 | 1.589800 | 1.787679 | 0.001478 | 0.001312 | 0.001245 |
| doc_forward_conversion.test | RUN | 0.580824 | 1.858468 | 2.043720 | 0.001384 | 0.001343 | 0.001208 |
| doc_parsing.test | RUN | 0.616977 | 1.736565 | 1.885452 | 0.001465 | 0.001452 | 0.001283 |
| doc_quick_look.test | RUN | 0.789957 | 2.073328 | 2.465792 | 0.001493 | 0.001256 | 0.001137 |
| doc_serializing.test | RUN | 0.520021 | 1.522534 | 1.661441 | 0.001532 | 0.001448 | 0.001168 |
| doc_storage_ptr.test | RUN | 0.527822 | 1.595139 | 1.714801 | 0.001427 | 0.001245 | 0.001307 |
| doc_uses_allocator.test | RUN | 0.531882 | 1.561012 | 1.688002 | 0.001567 | 0.001277 | 0.001253 |
| doc_using_numbers.test | RUN | 0.605817 | 1.573637 | 1.852704 | 0.001575 | 0.001358 | 0.001211 |
| double.test | RUN | 0.639474 | 2.749345 | 2.209616 | 1.244956 | 1.206534 | 1.300998 |
| error.test | RUN | 0.458631 | 1.547037 | 1.419046 | 0.001508 | 0.001386 | 0.001160 |
| fwd.test | RUN | 0.517376 | 1.518441 | 1.629361 | 0.001651 | 0.001170 | 0.001206 |
| json.test | RUN | 0.535227 | 1.755021 | 1.943655 | 0.001364 | 0.001429 | 0.001098 |
| kind.test | RUN | 0.392475 | 1.366265 | 1.366821 | 0.001507 | 0.001424 | 0.001216 |
| memory_resource.test | RUN | 0.607697 | 1.864323 | 1.854869 | 0.001458 | 0.001451 | 0.001183 |
| monotonic_resource.test | RUN | 0.547438 | 1.748492 | 1.787291 | 0.002194 | 0.001817 | 0.001692 |
| natvis.test | RUN | 0.543514 | 1.626338 | 1.740991 | 0.001554 | 0.001326 | 0.001281 |
| null_resource.test | RUN | 0.449487 | 1.429632 | 1.390064 | 0.001498 | 0.001321 | 0.001348 |
| object.test | RUN | 0.942870 | 5.096958 | 4.410075 | 0.005420 | 0.004434 | 0.004828 |
| parse.test | RUN | 0.569582 | 2.552129 | 2.003531 | 0.001707 | 0.001826 | 0.001681 |
| parser.test | RUN | 0.562794 | 2.189191 | 1.863843 | 0.001624 | 0.001372 | 0.001337 |
| pilfer.test | RUN | 0.299623 | 0.986227 | 0.959816 | 0.001546 | 0.001259 | 0.001111 |
| pointer.test | RUN | 0.667528 | 2.943206 | 2.382794 | 0.001732 | 0.001652 | 0.001477 |
| result_for.test | RUN | 0.541170 | 1.719981 | 1.820787 | 0.001444 | 0.001347 | 0.001246 |
| serialize.test | RUN | 0.555533 | 1.809620 | 1.814385 | 0.001635 | 0.001457 | 0.001230 |
| serializer.test | RUN | 0.932165 | 5.226204 | 4.065466 | 0.002241 | 0.002207 | 0.001989 |
| snippets.test | RUN | 1.568597 | 7.744986 | 6.138976 | 0.001694 | 0.001824 | 0.001447 |
| static_resource.test | RUN | 0.531413 | 1.668495 | 1.716413 | 0.001493 | 0.001460 | 0.001241 |
| storage_ptr.test | RUN | 0.550556 | 1.735178 | 1.798662 | 0.001396 | 0.001491 | 0.001230 |
| stream_parser.test | RUN | 0.699867 | 3.247698 | 2.508507 | 0.076149 | 0.070227 | 0.066890 |
| string.test | RUN | 1.384113 | 8.213533 | 6.707832 | 0.002304 | 0.002184 | 0.002066 |
| string_view.test | RUN | 0.328834 | 1.047503 | 1.041370 | 0.001376 | 0.001147 | 0.001208 |
| value.test | RUN | 1.230267 | 8.609147 | 5.190754 | 0.002916 | 0.002394 | 0.002974 |
| value_from.test | RUN | 1.167274 | 5.251402 | 4.681423 | 0.001578 | 0.001629 | 0.001295 |
| value_stack.test | RUN | 0.525573 | 1.577279 | 1.675064 | 0.001596 | 0.001506 | 0.001349 |
| value_to.test | RUN | 2.847360 | 16.471300 | 12.196690 | 0.002755 | 0.002288 | 0.002050 |
| value_ref.test | RUN | 0.606095 | 2.260638 | 2.101818 | 0.001452 | 0.001945 | 0.001336 |
| utf8.test | RUN | 0.449952 | 1.614119 | 1.437002 | 0.001268 | 0.001365 | 0.001157 |
| visit.test | RUN | 0.603297 | 2.288217 | 2.002037 | 0.001306 | 0.001316 | 0.001194 |
| d2s_intrinsics_test.test | RUN | 0.443037 | 1.318434 | 1.414478 | 0.001658 | 0.001300 | 0.001240 |
| d2s_table_test.test | RUN | 0.445638 | 1.574412 | 1.458028 | 0.001376 | 0.001370 | 0.001162 |
| d2s_test.test | RUN | 0.477933 | 1.920224 | 1.690839 | 0.001547 | 0.001381 | 0.001273 |
| parse_into.test | RUN | 20.140171 | 137.108724 | 82.066248 | 0.002670 | 0.002709 | 0.002204 |
| limits.test | RUN | 2.022035 | 11.852593 | 7.828371 | 0.001688 | 0.001553 | 0.001433 |
| header_only.test | RUN | 1.415420 | 9.041757 | 5.956215 | 0.001397 | 0.001371 | 0.001106 |
| no_exceptions.test | RUN | 1.899956 | 10.296566 | 7.595945 | 0.001349 | 0.001385 | 0.001352 |
| intrusive_macros.test | RUN | 1.618679 | 9.864095 | 6.523509 | 0.001408 | 0.001353 | 0.001124 |
| _gdb-printers.test | RUN | 0.227934 | 0.682248 | 0.827696 | 0.154800 | 0.251634 | 0.174950 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.932× | 0.925×, 0.939× | 1.031× |
| clang | 1.181× | 1.182×, 1.180× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001357s | 0.001220s | 0.001332s | byte equality observed |
| basic_parser.test | 1 | 0.241083s | 0.190641s | 0.431041s | native test oracle; output varies |
| conversion.test | 10 | 0.000725s | 0.000728s | 0.000729s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000720s | 0.000722s | 0.000739s | byte equality observed |
| d2s_table_test.test | 10 | 0.000759s | 0.000738s | 0.000751s | byte equality observed |
| d2s_test.test | 10 | 0.000785s | 0.000779s | 0.000786s | byte equality observed |
| doc_background.test | 10 | 0.000747s | 0.000719s | 0.000750s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000774s | 0.000766s | 0.000759s | byte equality observed |
| doc_parsing.test | 10 | 0.000775s | 0.000765s | 0.000777s | byte equality observed |
| doc_quick_look.test | 10 | 0.000756s | 0.000741s | 0.000763s | byte equality observed |
| doc_serializing.test | 10 | 0.000742s | 0.000719s | 0.000731s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000748s | 0.000742s | 0.000744s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000748s | 0.000719s | 0.000744s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000756s | 0.000718s | 0.000743s | byte equality observed |
| double.test | 1 | 0.841938s | 0.806301s | 0.870232s | native test oracle; output varies |
| error.test | 10 | 0.000862s | 0.000792s | 0.000876s | byte equality observed |
| fwd.test | 10 | 0.000764s | 0.000746s | 0.000758s | byte equality observed |
| header_only.test | 10 | 0.000754s | 0.000742s | 0.000747s | byte equality observed |
| intrusive_macros.test | 10 | 0.000762s | 0.000766s | 0.000767s | byte equality observed |
| json.test | 10 | 0.000767s | 0.000766s | 0.000770s | byte equality observed |
| kind.test | 10 | 0.000777s | 0.000771s | 0.000784s | byte equality observed |
| limits.test | 10 | 0.000924s | 0.000895s | 0.000917s | byte equality observed |
| memory_resource.test | 10 | 0.000766s | 0.000761s | 0.000778s | byte equality observed |
| monotonic_resource.test | 10 | 0.001160s | 0.001151s | 0.001161s | byte equality observed |
| natvis.test | 10 | 0.000785s | 0.000764s | 0.000788s | byte equality observed |
| no_exceptions.test | 10 | 0.000774s | 0.000765s | 0.000775s | byte equality observed |
| null_resource.test | 10 | 0.000795s | 0.000776s | 0.000798s | byte equality observed |
| object.test | 6 | 0.003336s | 0.002811s | 0.003302s | native test oracle; output varies |
| parse.test | 10 | 0.001088s | 0.001083s | 0.001101s | byte equality observed |
| parse_into.test | 8 | 0.001889s | 0.001806s | 0.001752s | native test oracle; output varies |
| parser.test | 10 | 0.000864s | 0.000836s | 0.000881s | byte equality observed |
| pilfer.test | 10 | 0.000760s | 0.000725s | 0.000738s | byte equality observed |
| pointer.test | 10 | 0.000921s | 0.000888s | 0.000929s | byte equality observed |
| result_for.test | 10 | 0.000749s | 0.000739s | 0.000764s | byte equality observed |
| serialize.test | 10 | 0.000800s | 0.000785s | 0.000804s | byte equality observed |
| serializer.test | 10 | 0.001373s | 0.001361s | 0.001372s | byte equality observed |
| snippets.test | 10 | 0.000923s | 0.000894s | 0.000910s | byte equality observed |
| static_resource.test | 10 | 0.000821s | 0.000807s | 0.000812s | byte equality observed |
| storage_ptr.test | 10 | 0.000806s | 0.000783s | 0.000788s | byte equality observed |
| stream_parser.test | 1 | 0.043669s | 0.040244s | 0.043490s | native test oracle; output varies |
| string.test | 10 | 0.001385s | 0.001143s | 0.001357s | byte equality observed |
| string_view.test | 10 | 0.000764s | 0.000757s | 0.000773s | byte equality observed |
| utf8.test | 10 | 0.000768s | 0.000730s | 0.000755s | byte equality observed |
| value.test | 9 | 0.001706s | 0.001583s | 0.001988s | native test oracle; output varies |
| value_from.test | 10 | 0.000900s | 0.000879s | 0.000911s | byte equality observed |
| value_ref.test | 10 | 0.000808s | 0.000790s | 0.000794s | byte equality observed |
| value_stack.test | 10 | 0.000789s | 0.000780s | 0.000786s | byte equality observed |
| value_to.test | 10 | 0.001421s | 0.001426s | 0.001440s | byte equality observed |
| visit.test | 10 | 0.000789s | 0.000769s | 0.000785s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
