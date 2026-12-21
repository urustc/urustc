# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.809914 | 4.289393 | 3.663811 | 0.002036 | 0.002108 | 0.002187 |
| basic_parser.test | RUN | 5.971384 | 100.353214 | 61.163200 | 0.344485 | 0.180286 | 0.596806 |
| conversion.test | RUN | 0.535368 | 1.554619 | 1.779473 | 0.001230 | 0.001192 | 0.001003 |
| doc_background.test | RUN | 0.544924 | 1.573020 | 1.764722 | 0.001345 | 0.001288 | 0.001093 |
| doc_forward_conversion.test | RUN | 0.565429 | 1.832493 | 1.995011 | 0.001316 | 0.001249 | 0.001063 |
| doc_parsing.test | RUN | 0.593639 | 1.715176 | 1.810191 | 0.001336 | 0.001270 | 0.001164 |
| doc_quick_look.test | RUN | 0.774057 | 2.028468 | 2.459322 | 0.001356 | 0.001252 | 0.001068 |
| doc_serializing.test | RUN | 0.506199 | 1.499606 | 1.655904 | 0.001325 | 0.001135 | 0.001064 |
| doc_storage_ptr.test | RUN | 0.518924 | 1.576590 | 1.714844 | 0.001531 | 0.001405 | 0.001153 |
| doc_uses_allocator.test | RUN | 0.529872 | 1.506581 | 1.707024 | 0.001550 | 0.001216 | 0.001291 |
| doc_using_numbers.test | RUN | 0.571976 | 1.575279 | 1.824553 | 0.001268 | 0.001256 | 0.001237 |
| double.test | RUN | 0.629632 | 2.678844 | 2.315627 | 1.250685 | 1.211098 | 1.300353 |
| error.test | RUN | 0.438428 | 1.529371 | 1.312295 | 0.001317 | 0.001358 | 0.001090 |
| fwd.test | RUN | 0.511762 | 1.494592 | 1.669539 | 0.001327 | 0.001193 | 0.001068 |
| json.test | RUN | 0.546890 | 1.680421 | 1.944153 | 0.001367 | 0.001393 | 0.001189 |
| kind.test | RUN | 0.421768 | 1.367098 | 1.397698 | 0.001399 | 0.001345 | 0.001415 |
| memory_resource.test | RUN | 0.585550 | 1.819795 | 1.860171 | 0.001331 | 0.001252 | 0.001078 |
| monotonic_resource.test | RUN | 0.519050 | 1.727407 | 1.774543 | 0.002017 | 0.001780 | 0.001745 |
| natvis.test | RUN | 0.522919 | 1.601316 | 1.738853 | 0.001172 | 0.001232 | 0.000974 |
| null_resource.test | RUN | 0.433471 | 1.374220 | 1.374813 | 0.001438 | 0.001301 | 0.001216 |
| object.test | RUN | 0.889659 | 5.027205 | 4.405039 | 0.005074 | 0.004552 | 0.004910 |
| parse.test | RUN | 0.573446 | 2.540533 | 1.950784 | 0.001735 | 0.001754 | 0.001698 |
| parser.test | RUN | 0.557201 | 2.123102 | 1.845808 | 0.001359 | 0.001371 | 0.001352 |
| pilfer.test | RUN | 0.286541 | 0.977639 | 0.899319 | 0.001321 | 0.001306 | 0.001324 |
| pointer.test | RUN | 0.664080 | 2.955150 | 2.446053 | 0.001612 | 0.001594 | 0.001366 |
| result_for.test | RUN | 0.524773 | 1.725073 | 1.806046 | 0.001234 | 0.001239 | 0.001254 |
| serialize.test | RUN | 0.529136 | 1.801354 | 1.798506 | 0.001438 | 0.001458 | 0.001133 |
| serializer.test | RUN | 0.914447 | 5.181642 | 3.987734 | 0.002243 | 0.002261 | 0.002054 |
| snippets.test | RUN | 1.536752 | 7.561574 | 6.212587 | 0.001506 | 0.001561 | 0.001595 |
| static_resource.test | RUN | 0.512848 | 1.551719 | 1.720275 | 0.001287 | 0.001282 | 0.001413 |
| storage_ptr.test | RUN | 0.533648 | 1.743697 | 1.826466 | 0.001257 | 0.001290 | 0.001327 |
| stream_parser.test | RUN | 0.683538 | 3.180499 | 2.547339 | 0.071660 | 0.070320 | 0.067752 |
| string.test | RUN | 1.345385 | 8.048574 | 6.782649 | 0.002259 | 0.002027 | 0.001983 |
| string_view.test | RUN | 0.319810 | 1.074477 | 0.981330 | 0.001274 | 0.001303 | 0.001349 |
| value.test | RUN | 1.187117 | 8.109190 | 5.521685 | 0.002796 | 0.002524 | 0.002924 |
| value_from.test | RUN | 1.132310 | 5.399943 | 4.716276 | 0.001447 | 0.001468 | 0.001502 |
| value_stack.test | RUN | 0.516882 | 1.547730 | 1.720210 | 0.001336 | 0.001238 | 0.001321 |
| value_to.test | RUN | 2.764374 | 17.073055 | 12.552302 | 0.002473 | 0.002445 | 0.002409 |
| value_ref.test | RUN | 0.593108 | 2.258932 | 2.087169 | 0.001315 | 0.001422 | 0.001242 |
| utf8.test | RUN | 0.440966 | 1.452326 | 1.459258 | 0.001355 | 0.001261 | 0.001366 |
| visit.test | RUN | 0.600370 | 2.306868 | 2.022387 | 0.001348 | 0.001326 | 0.001300 |
| d2s_intrinsics_test.test | RUN | 0.430061 | 1.360154 | 1.416285 | 0.001244 | 0.001245 | 0.001329 |
| d2s_table_test.test | RUN | 0.439658 | 1.491335 | 1.481525 | 0.001359 | 0.001349 | 0.001213 |
| d2s_test.test | RUN | 0.467604 | 1.821099 | 1.735959 | 0.001478 | 0.001331 | 0.001370 |
| parse_into.test | RUN | 19.886090 | 134.521250 | 82.741961 | 0.002491 | 0.002502 | 0.002290 |
| limits.test | RUN | 1.970979 | 11.841941 | 7.929473 | 0.001682 | 0.001573 | 0.001333 |
| header_only.test | RUN | 1.384098 | 8.867839 | 6.028437 | 0.001290 | 0.001350 | 0.001304 |
| no_exceptions.test | RUN | 1.850958 | 10.020367 | 7.313602 | 0.001330 | 0.001377 | 0.001249 |
| intrusive_macros.test | RUN | 1.583952 | 9.600076 | 6.961664 | 0.001465 | 0.001540 | 0.001357 |
| _gdb-printers.test | RUN | 0.239948 | 0.657446 | 0.792129 | 0.148696 | 0.169851 | 0.172201 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.932× | 0.927×, 0.938× | 1.000× |
| clang | 1.178× | 1.185×, 1.171× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001360s | 0.001198s | 0.001341s | byte equality observed |
| basic_parser.test | 1 | 0.239721s | 0.190562s | 0.429952s | native test oracle; output varies |
| conversion.test | 10 | 0.000731s | 0.000734s | 0.000723s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000725s | 0.000722s | 0.000710s | byte equality observed |
| d2s_table_test.test | 10 | 0.000757s | 0.000749s | 0.000745s | byte equality observed |
| d2s_test.test | 10 | 0.000785s | 0.000785s | 0.000772s | byte equality observed |
| doc_background.test | 10 | 0.000739s | 0.000731s | 0.000729s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000762s | 0.000772s | 0.000762s | byte equality observed |
| doc_parsing.test | 10 | 0.000774s | 0.000772s | 0.000760s | byte equality observed |
| doc_quick_look.test | 10 | 0.000768s | 0.000766s | 0.000727s | byte equality observed |
| doc_serializing.test | 10 | 0.000762s | 0.000732s | 0.000722s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000752s | 0.000759s | 0.000738s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000757s | 0.000726s | 0.000731s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000780s | 0.000727s | 0.000731s | byte equality observed |
| double.test | 1 | 0.845741s | 0.815204s | 0.866710s | native test oracle; output varies |
| error.test | 10 | 0.000828s | 0.000795s | 0.000871s | byte equality observed |
| fwd.test | 10 | 0.000759s | 0.000743s | 0.000760s | byte equality observed |
| header_only.test | 10 | 0.000745s | 0.000729s | 0.000739s | byte equality observed |
| intrusive_macros.test | 10 | 0.000765s | 0.000758s | 0.000764s | byte equality observed |
| json.test | 10 | 0.000762s | 0.000764s | 0.000762s | byte equality observed |
| kind.test | 10 | 0.000780s | 0.000772s | 0.000757s | byte equality observed |
| limits.test | 10 | 0.000920s | 0.000900s | 0.000903s | byte equality observed |
| memory_resource.test | 10 | 0.000790s | 0.000775s | 0.000782s | byte equality observed |
| monotonic_resource.test | 10 | 0.001172s | 0.001151s | 0.001140s | byte equality observed |
| natvis.test | 10 | 0.000784s | 0.000774s | 0.000782s | byte equality observed |
| no_exceptions.test | 10 | 0.000772s | 0.000755s | 0.000756s | byte equality observed |
| null_resource.test | 10 | 0.000795s | 0.000789s | 0.000792s | byte equality observed |
| object.test | 6 | 0.003343s | 0.002810s | 0.003302s | native test oracle; output varies |
| parse.test | 10 | 0.001099s | 0.001083s | 0.001084s | byte equality observed |
| parse_into.test | 8 | 0.001785s | 0.001815s | 0.001730s | native test oracle; output varies |
| parser.test | 10 | 0.000857s | 0.000856s | 0.000867s | byte equality observed |
| pilfer.test | 10 | 0.000759s | 0.000756s | 0.000754s | byte equality observed |
| pointer.test | 10 | 0.000909s | 0.000895s | 0.000907s | byte equality observed |
| result_for.test | 10 | 0.000758s | 0.000761s | 0.000752s | byte equality observed |
| serialize.test | 10 | 0.000783s | 0.000807s | 0.000777s | byte equality observed |
| serializer.test | 10 | 0.001353s | 0.001354s | 0.001332s | byte equality observed |
| snippets.test | 10 | 0.000911s | 0.000904s | 0.000899s | byte equality observed |
| static_resource.test | 10 | 0.000812s | 0.000806s | 0.000804s | byte equality observed |
| storage_ptr.test | 10 | 0.000796s | 0.000796s | 0.000770s | byte equality observed |
| stream_parser.test | 1 | 0.043522s | 0.040461s | 0.043092s | native test oracle; output varies |
| string.test | 10 | 0.001331s | 0.001148s | 0.001332s | byte equality observed |
| string_view.test | 10 | 0.000748s | 0.000757s | 0.000739s | byte equality observed |
| utf8.test | 10 | 0.000752s | 0.000749s | 0.000737s | byte equality observed |
| value.test | 10 | 0.001689s | 0.001593s | 0.001984s | native test oracle; output varies |
| value_from.test | 10 | 0.000891s | 0.000882s | 0.000882s | byte equality observed |
| value_ref.test | 10 | 0.000792s | 0.000804s | 0.000795s | byte equality observed |
| value_stack.test | 10 | 0.000786s | 0.000779s | 0.000778s | byte equality observed |
| value_to.test | 10 | 0.001413s | 0.001433s | 0.001430s | byte equality observed |
| visit.test | 10 | 0.000777s | 0.000770s | 0.000766s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
