# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.796151 | 4.473488 | 3.690046 | 0.001678 | 0.002121 | 0.002117 |
| basic_parser.test | RUN | 5.806992 | 111.358129 | 62.385085 | 0.344641 | 0.181428 | 0.427488 |
| conversion.test | RUN | 0.530650 | 1.605481 | 1.801813 | 0.001288 | 0.001178 | 0.001279 |
| doc_background.test | RUN | 0.537223 | 1.585797 | 1.784056 | 0.001284 | 0.001282 | 0.001155 |
| doc_forward_conversion.test | RUN | 0.571605 | 1.878963 | 2.050769 | 0.001294 | 0.001260 | 0.001347 |
| doc_parsing.test | RUN | 0.602209 | 1.751343 | 1.880553 | 0.001375 | 0.001593 | 0.001332 |
| doc_quick_look.test | RUN | 0.747562 | 2.133545 | 2.535143 | 0.001254 | 0.001389 | 0.001337 |
| doc_serializing.test | RUN | 0.521188 | 1.549004 | 1.722421 | 0.001286 | 0.001077 | 0.001200 |
| doc_storage_ptr.test | RUN | 0.510613 | 1.591795 | 1.739795 | 0.001351 | 0.001344 | 0.001213 |
| doc_uses_allocator.test | RUN | 0.515655 | 1.555712 | 1.741204 | 0.001378 | 0.001323 | 0.001197 |
| doc_using_numbers.test | RUN | 0.589057 | 1.621670 | 1.885204 | 0.001638 | 0.001456 | 0.001331 |
| double.test | RUN | 0.598619 | 2.787660 | 2.221084 | 1.266952 | 1.212765 | 1.300350 |
| error.test | RUN | 0.442581 | 1.570086 | 1.440411 | 0.001256 | 0.001302 | 0.001298 |
| fwd.test | RUN | 0.503698 | 1.513044 | 1.655361 | 0.001137 | 0.001192 | 0.001200 |
| json.test | RUN | 0.545709 | 1.795166 | 1.985259 | 0.001357 | 0.001441 | 0.001192 |
| kind.test | RUN | 0.408590 | 1.407011 | 1.378021 | 0.001278 | 0.001389 | 0.001449 |
| memory_resource.test | RUN | 0.558487 | 1.899536 | 1.916427 | 0.001346 | 0.001470 | 0.001405 |
| monotonic_resource.test | RUN | 0.513105 | 1.785070 | 1.804143 | 0.001962 | 0.001860 | 0.002087 |
| natvis.test | RUN | 0.517679 | 1.681273 | 1.794993 | 0.001197 | 0.001340 | 0.001372 |
| null_resource.test | RUN | 0.412874 | 1.462913 | 1.429153 | 0.001385 | 0.001561 | 0.001472 |
| object.test | RUN | 0.901207 | 5.223580 | 4.268087 | 0.005271 | 0.004730 | 0.004858 |
| parse.test | RUN | 0.577948 | 2.596216 | 2.128777 | 0.001755 | 0.001881 | 0.001839 |
| parser.test | RUN | 0.539906 | 2.215480 | 1.966469 | 0.001406 | 0.001636 | 0.001517 |
| pilfer.test | RUN | 0.289681 | 0.991775 | 0.970270 | 0.001318 | 0.001244 | 0.001486 |
| pointer.test | RUN | 0.649309 | 3.028953 | 2.560116 | 0.001383 | 0.001707 | 0.001622 |
| result_for.test | RUN | 0.525354 | 1.772425 | 1.890043 | 0.001226 | 0.001359 | 0.001360 |
| serialize.test | RUN | 0.527732 | 1.848826 | 1.867155 | 0.001268 | 0.001571 | 0.001387 |
| serializer.test | RUN | 0.906390 | 5.318498 | 4.156565 | 0.002190 | 0.002340 | 0.002186 |
| snippets.test | RUN | 1.499202 | 7.817741 | 6.313443 | 0.001474 | 0.001932 | 0.001449 |
| static_resource.test | RUN | 0.515031 | 1.635698 | 1.728646 | 0.001206 | 0.001483 | 0.001278 |
| storage_ptr.test | RUN | 0.531799 | 1.797081 | 1.837235 | 0.001084 | 0.001411 | 0.001324 |
| stream_parser.test | RUN | 0.677256 | 3.369827 | 2.628081 | 0.078004 | 0.069705 | 0.072913 |
| string.test | RUN | 1.318438 | 8.476210 | 6.749647 | 0.002102 | 0.002208 | 0.002021 |
| string_view.test | RUN | 0.317064 | 1.159437 | 0.996994 | 0.001195 | 0.001392 | 0.001245 |
| value.test | RUN | 1.162993 | 8.630125 | 5.496505 | 0.002680 | 0.002623 | 0.002973 |
| value_from.test | RUN | 1.113387 | 5.729720 | 4.720243 | 0.001465 | 0.001552 | 0.001354 |
| value_stack.test | RUN | 0.514112 | 1.580355 | 1.700902 | 0.001443 | 0.001297 | 0.001343 |
| value_to.test | RUN | 2.665379 | 17.931299 | 12.461665 | 0.002446 | 0.002592 | 0.002204 |
| value_ref.test | RUN | 0.593393 | 2.346087 | 2.140402 | 0.001350 | 0.001660 | 0.001293 |
| utf8.test | RUN | 0.432037 | 1.515570 | 1.463079 | 0.001308 | 0.001390 | 0.001164 |
| visit.test | RUN | 0.596438 | 2.438506 | 2.048324 | 0.001280 | 0.001575 | 0.001237 |
| d2s_intrinsics_test.test | RUN | 0.427369 | 1.430069 | 1.412726 | 0.001302 | 0.001415 | 0.001171 |
| d2s_table_test.test | RUN | 0.437622 | 1.563715 | 1.452847 | 0.001117 | 0.001343 | 0.001276 |
| d2s_test.test | RUN | 0.470067 | 1.910370 | 1.742605 | 0.001359 | 0.001607 | 0.001111 |
| parse_into.test | RUN | 19.347713 | 141.406044 | 82.631829 | 0.002508 | 0.002594 | 0.001986 |
| limits.test | RUN | 1.960827 | 12.212986 | 8.023667 | 0.001475 | 0.001716 | 0.001484 |
| header_only.test | RUN | 1.362903 | 9.473844 | 6.037854 | 0.001255 | 0.001503 | 0.001309 |
| no_exceptions.test | RUN | 1.845250 | 10.134444 | 7.417281 | 0.001319 | 0.001533 | 0.001412 |
| intrusive_macros.test | RUN | 1.563121 | 10.083113 | 6.867905 | 0.001252 | 0.001406 | 0.001276 |
| _gdb-printers.test | RUN | 0.241130 | 0.684209 | 0.823721 | 0.151078 | 0.263330 | 0.177385 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.918× | 0.921×, 0.915× | 1.009× |
| clang | 1.181× | 1.178×, 1.184× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001362s | 0.001272s | 0.001330s | byte equality observed |
| basic_parser.test | 1 | 0.239450s | 0.188748s | 0.429597s | native test oracle; output varies |
| conversion.test | 10 | 0.000751s | 0.000739s | 0.000724s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000745s | 0.000756s | 0.000722s | byte equality observed |
| d2s_table_test.test | 10 | 0.000758s | 0.000764s | 0.000762s | byte equality observed |
| d2s_test.test | 10 | 0.000795s | 0.000796s | 0.000767s | byte equality observed |
| doc_background.test | 10 | 0.000780s | 0.000746s | 0.000722s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000789s | 0.000771s | 0.000759s | byte equality observed |
| doc_parsing.test | 10 | 0.000791s | 0.000809s | 0.000758s | byte equality observed |
| doc_quick_look.test | 10 | 0.000780s | 0.000780s | 0.000737s | byte equality observed |
| doc_serializing.test | 10 | 0.000763s | 0.000753s | 0.000721s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000777s | 0.000778s | 0.000749s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000777s | 0.000768s | 0.000729s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000774s | 0.000775s | 0.000728s | byte equality observed |
| double.test | 1 | 0.844118s | 0.808769s | 0.865031s | native test oracle; output varies |
| error.test | 10 | 0.000861s | 0.000873s | 0.000867s | byte equality observed |
| fwd.test | 10 | 0.000765s | 0.000769s | 0.000777s | byte equality observed |
| header_only.test | 10 | 0.000767s | 0.000766s | 0.000750s | byte equality observed |
| intrusive_macros.test | 10 | 0.000782s | 0.000778s | 0.000762s | byte equality observed |
| json.test | 10 | 0.000767s | 0.000760s | 0.000757s | byte equality observed |
| kind.test | 10 | 0.000787s | 0.000791s | 0.000757s | byte equality observed |
| limits.test | 10 | 0.000926s | 0.000928s | 0.000895s | byte equality observed |
| memory_resource.test | 10 | 0.000783s | 0.000794s | 0.000756s | byte equality observed |
| monotonic_resource.test | 10 | 0.001169s | 0.001161s | 0.001116s | byte equality observed |
| natvis.test | 10 | 0.000792s | 0.000799s | 0.000781s | byte equality observed |
| no_exceptions.test | 10 | 0.000787s | 0.000782s | 0.000768s | byte equality observed |
| null_resource.test | 10 | 0.000807s | 0.000813s | 0.000790s | byte equality observed |
| object.test | 6 | 0.003374s | 0.002839s | 0.003292s | native test oracle; output varies |
| parse.test | 10 | 0.001118s | 0.001115s | 0.001104s | byte equality observed |
| parse_into.test | 8 | 0.001881s | 0.001847s | 0.001762s | native test oracle; output varies |
| parser.test | 10 | 0.000866s | 0.000870s | 0.000871s | byte equality observed |
| pilfer.test | 10 | 0.000762s | 0.000766s | 0.000763s | byte equality observed |
| pointer.test | 10 | 0.000928s | 0.000914s | 0.000900s | byte equality observed |
| result_for.test | 10 | 0.000775s | 0.000771s | 0.000762s | byte equality observed |
| serialize.test | 10 | 0.000800s | 0.000810s | 0.000792s | byte equality observed |
| serializer.test | 10 | 0.001366s | 0.001384s | 0.001352s | byte equality observed |
| snippets.test | 10 | 0.000931s | 0.000922s | 0.000910s | byte equality observed |
| static_resource.test | 10 | 0.000819s | 0.000816s | 0.000807s | byte equality observed |
| storage_ptr.test | 10 | 0.000808s | 0.000811s | 0.000782s | byte equality observed |
| stream_parser.test | 1 | 0.044218s | 0.040182s | 0.042792s | native test oracle; output varies |
| string.test | 10 | 0.001367s | 0.001211s | 0.001337s | byte equality observed |
| string_view.test | 10 | 0.000765s | 0.000770s | 0.000760s | byte equality observed |
| utf8.test | 10 | 0.000760s | 0.000775s | 0.000780s | byte equality observed |
| value.test | 9 | 0.001713s | 0.001608s | 0.001968s | native test oracle; output varies |
| value_from.test | 10 | 0.000911s | 0.000899s | 0.000884s | byte equality observed |
| value_ref.test | 10 | 0.000813s | 0.000820s | 0.000797s | byte equality observed |
| value_stack.test | 10 | 0.000796s | 0.000805s | 0.000780s | byte equality observed |
| value_to.test | 10 | 0.001428s | 0.001444s | 0.001431s | byte equality observed |
| visit.test | 10 | 0.000794s | 0.000796s | 0.000780s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
