# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.785490 | 4.400649 | 3.681215 | 0.001918 | 0.002254 | 0.001843 |
| basic_parser.test | RUN | 5.836676 | 102.369252 | 63.524270 | 0.344229 | 0.180041 | 0.424709 |
| conversion.test | RUN | 0.536463 | 1.578044 | 1.817923 | 0.001155 | 0.001374 | 0.001121 |
| doc_background.test | RUN | 0.532691 | 1.573673 | 1.794597 | 0.001291 | 0.001428 | 0.001164 |
| doc_forward_conversion.test | RUN | 0.574893 | 1.858460 | 2.004004 | 0.001456 | 0.001328 | 0.001188 |
| doc_parsing.test | RUN | 0.559640 | 1.732676 | 1.841792 | 0.001325 | 0.001473 | 0.001238 |
| doc_quick_look.test | RUN | 0.742630 | 2.130095 | 2.504175 | 0.001247 | 0.001533 | 0.001227 |
| doc_serializing.test | RUN | 0.513181 | 1.521756 | 1.701804 | 0.001268 | 0.001213 | 0.001206 |
| doc_storage_ptr.test | RUN | 0.510815 | 1.576939 | 1.724387 | 0.001276 | 0.001420 | 0.001277 |
| doc_uses_allocator.test | RUN | 0.519856 | 1.550234 | 1.690418 | 0.001334 | 0.001502 | 0.001246 |
| doc_using_numbers.test | RUN | 0.567877 | 1.623684 | 1.835074 | 0.001261 | 0.001372 | 0.001174 |
| double.test | RUN | 0.608924 | 2.754664 | 2.276064 | 1.242353 | 1.217058 | 1.303978 |
| error.test | RUN | 0.437093 | 1.545736 | 1.302422 | 0.001336 | 0.001352 | 0.001186 |
| fwd.test | RUN | 0.504854 | 1.526796 | 1.713729 | 0.001207 | 0.001330 | 0.001338 |
| json.test | RUN | 0.541969 | 1.737091 | 1.967693 | 0.001327 | 0.001422 | 0.001258 |
| kind.test | RUN | 0.415729 | 1.447572 | 1.413798 | 0.001310 | 0.001617 | 0.001293 |
| memory_resource.test | RUN | 0.576422 | 1.862732 | 1.886118 | 0.001222 | 0.001542 | 0.001310 |
| monotonic_resource.test | RUN | 0.514596 | 1.790583 | 1.781915 | 0.002233 | 0.002090 | 0.001891 |
| natvis.test | RUN | 0.511877 | 1.707790 | 1.761931 | 0.001093 | 0.001458 | 0.001193 |
| null_resource.test | RUN | 0.423235 | 1.390865 | 1.409270 | 0.001388 | 0.001433 | 0.001432 |
| object.test | RUN | 0.890658 | 5.200145 | 4.483701 | 0.005131 | 0.004517 | 0.005571 |
| parse.test | RUN | 0.568599 | 2.584274 | 2.019542 | 0.001640 | 0.001860 | 0.001898 |
| parser.test | RUN | 0.541005 | 2.182837 | 1.889336 | 0.001535 | 0.001682 | 0.001543 |
| pilfer.test | RUN | 0.287028 | 0.981396 | 0.969674 | 0.001299 | 0.001389 | 0.001228 |
| pointer.test | RUN | 0.646884 | 2.985109 | 2.505354 | 0.001750 | 0.001672 | 0.001678 |
| result_for.test | RUN | 0.518039 | 1.767447 | 1.892393 | 0.001168 | 0.001347 | 0.001389 |
| serialize.test | RUN | 0.522802 | 1.833902 | 1.823237 | 0.001305 | 0.001508 | 0.001418 |
| serializer.test | RUN | 0.900290 | 5.285732 | 4.252100 | 0.002115 | 0.002431 | 0.002332 |
| snippets.test | RUN | 1.505546 | 7.485190 | 6.161797 | 0.001503 | 0.001474 | 0.001669 |
| static_resource.test | RUN | 0.505950 | 1.639622 | 1.770861 | 0.001222 | 0.001539 | 0.001587 |
| storage_ptr.test | RUN | 0.529398 | 1.714167 | 1.869986 | 0.001283 | 0.001533 | 0.001568 |
| stream_parser.test | RUN | 0.672860 | 3.311495 | 2.741188 | 0.075898 | 0.072642 | 0.066495 |
| string.test | RUN | 1.317639 | 8.534653 | 6.813060 | 0.002140 | 0.001955 | 0.002104 |
| string_view.test | RUN | 0.316108 | 1.039372 | 1.066976 | 0.001208 | 0.001403 | 0.001470 |
| value.test | RUN | 1.163690 | 8.500095 | 5.597175 | 0.002686 | 0.002622 | 0.002979 |
| value_from.test | RUN | 1.104488 | 5.298325 | 4.899736 | 0.001377 | 0.001538 | 0.001665 |
| value_stack.test | RUN | 0.503563 | 1.561017 | 1.696458 | 0.001304 | 0.001423 | 0.001418 |
| value_to.test | RUN | 2.729187 | 16.922411 | 12.635991 | 0.002471 | 0.002303 | 0.002398 |
| value_ref.test | RUN | 0.590478 | 2.296897 | 2.186668 | 0.001284 | 0.001664 | 0.001294 |
| utf8.test | RUN | 0.424815 | 1.493690 | 1.384351 | 0.001319 | 0.001471 | 0.001504 |
| visit.test | RUN | 0.591092 | 2.362763 | 2.046327 | 0.001310 | 0.001390 | 0.001381 |
| d2s_intrinsics_test.test | RUN | 0.423161 | 1.387990 | 1.400875 | 0.001346 | 0.001314 | 0.001347 |
| d2s_table_test.test | RUN | 0.435721 | 1.534880 | 1.465691 | 0.001247 | 0.001264 | 0.001231 |
| d2s_test.test | RUN | 0.461082 | 1.859894 | 1.721281 | 0.001434 | 0.001314 | 0.001413 |
| parse_into.test | RUN | 19.612552 | 134.704180 | 83.280965 | 0.002094 | 0.002458 | 0.002337 |
| limits.test | RUN | 1.997112 | 12.084389 | 7.945355 | 0.001522 | 0.001498 | 0.001604 |
| header_only.test | RUN | 1.333761 | 8.944676 | 6.067456 | 0.001214 | 0.001179 | 0.001253 |
| no_exceptions.test | RUN | 1.827997 | 10.179805 | 7.426845 | 0.001253 | 0.001412 | 0.001447 |
| intrusive_macros.test | RUN | 1.576354 | 9.768950 | 6.816101 | 0.001130 | 0.001244 | 0.001441 |
| _gdb-printers.test | RUN | 0.228611 | 0.662883 | 0.837005 | 0.147232 | 0.247364 | 0.171333 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.919× | 0.917×, 0.921× | 0.998× |
| clang | 1.179× | 1.177×, 1.182× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001340s | 0.001240s | 0.001323s | byte equality observed |
| basic_parser.test | 1 | 0.238286s | 0.189173s | 0.429494s | native test oracle; output varies |
| conversion.test | 10 | 0.000747s | 0.000722s | 0.000728s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000732s | 0.000716s | 0.000723s | byte equality observed |
| d2s_table_test.test | 10 | 0.000756s | 0.000733s | 0.000731s | byte equality observed |
| d2s_test.test | 10 | 0.000800s | 0.000770s | 0.000764s | byte equality observed |
| doc_background.test | 10 | 0.000751s | 0.000735s | 0.000731s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000749s | 0.000761s | 0.000749s | byte equality observed |
| doc_parsing.test | 10 | 0.000765s | 0.000758s | 0.000754s | byte equality observed |
| doc_quick_look.test | 10 | 0.000767s | 0.000735s | 0.000735s | byte equality observed |
| doc_serializing.test | 10 | 0.000750s | 0.000721s | 0.000739s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000749s | 0.000735s | 0.000745s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000764s | 0.000714s | 0.000744s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000758s | 0.000728s | 0.000744s | byte equality observed |
| double.test | 1 | 0.848788s | 0.808396s | 0.860898s | native test oracle; output varies |
| error.test | 10 | 0.000849s | 0.000803s | 0.000836s | byte equality observed |
| fwd.test | 10 | 0.000748s | 0.000751s | 0.000764s | byte equality observed |
| header_only.test | 10 | 0.000740s | 0.000745s | 0.000741s | byte equality observed |
| intrusive_macros.test | 10 | 0.000767s | 0.000763s | 0.000757s | byte equality observed |
| json.test | 10 | 0.000761s | 0.000760s | 0.000767s | byte equality observed |
| kind.test | 10 | 0.000772s | 0.000766s | 0.000766s | byte equality observed |
| limits.test | 10 | 0.000919s | 0.000896s | 0.000903s | byte equality observed |
| memory_resource.test | 10 | 0.000773s | 0.000759s | 0.000775s | byte equality observed |
| monotonic_resource.test | 10 | 0.001160s | 0.001133s | 0.001134s | byte equality observed |
| natvis.test | 10 | 0.000780s | 0.000772s | 0.000782s | byte equality observed |
| no_exceptions.test | 10 | 0.000760s | 0.000774s | 0.000763s | byte equality observed |
| null_resource.test | 10 | 0.000784s | 0.000774s | 0.000791s | byte equality observed |
| object.test | 6 | 0.003314s | 0.002788s | 0.003284s | native test oracle; output varies |
| parse.test | 10 | 0.001079s | 0.001082s | 0.001095s | byte equality observed |
| parse_into.test | 8 | 0.001843s | 0.001789s | 0.001724s | native test oracle; output varies |
| parser.test | 10 | 0.000852s | 0.000844s | 0.000871s | byte equality observed |
| pilfer.test | 10 | 0.000737s | 0.000731s | 0.000749s | byte equality observed |
| pointer.test | 10 | 0.000896s | 0.000894s | 0.000915s | byte equality observed |
| result_for.test | 10 | 0.000738s | 0.000741s | 0.000756s | byte equality observed |
| serialize.test | 10 | 0.000779s | 0.000796s | 0.000780s | byte equality observed |
| serializer.test | 10 | 0.001348s | 0.001349s | 0.001339s | byte equality observed |
| snippets.test | 10 | 0.000903s | 0.000888s | 0.000899s | byte equality observed |
| static_resource.test | 10 | 0.000808s | 0.000800s | 0.000813s | byte equality observed |
| storage_ptr.test | 10 | 0.000791s | 0.000790s | 0.000782s | byte equality observed |
| stream_parser.test | 1 | 0.044212s | 0.040313s | 0.043012s | native test oracle; output varies |
| string.test | 10 | 0.001328s | 0.001194s | 0.001352s | byte equality observed |
| string_view.test | 10 | 0.000745s | 0.000741s | 0.000741s | byte equality observed |
| utf8.test | 10 | 0.000731s | 0.000725s | 0.000740s | byte equality observed |
| value.test | 7 | 0.001680s | 0.001570s | 0.001965s | native test oracle; output varies |
| value_from.test | 10 | 0.000884s | 0.000874s | 0.000875s | byte equality observed |
| value_ref.test | 10 | 0.000785s | 0.000795s | 0.000793s | byte equality observed |
| value_stack.test | 10 | 0.000789s | 0.000774s | 0.000766s | byte equality observed |
| value_to.test | 10 | 0.001413s | 0.001418s | 0.001408s | byte equality observed |
| visit.test | 10 | 0.000780s | 0.000776s | 0.000784s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
