# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.811614 | 4.472824 | 3.684045 | 0.002172 | 0.002221 | 0.001812 |
| basic_parser.test | RUN | 4.858874 | 113.685076 | 63.736078 | 0.424129 | 0.182327 | 0.425687 |
| conversion.test | RUN | 0.555122 | 1.649555 | 1.820455 | 0.001228 | 0.001579 | 0.001168 |
| doc_background.test | RUN | 0.570606 | 1.637716 | 1.807579 | 0.001270 | 0.001602 | 0.001172 |
| doc_forward_conversion.test | RUN | 0.584956 | 1.924183 | 2.016577 | 0.001350 | 0.001389 | 0.001318 |
| doc_parsing.test | RUN | 0.614223 | 1.806809 | 1.835782 | 0.001654 | 0.001206 | 0.001336 |
| doc_quick_look.test | RUN | 0.786874 | 2.143720 | 2.489960 | 0.001549 | 0.001288 | 0.001130 |
| doc_serializing.test | RUN | 0.526136 | 1.586752 | 1.698898 | 0.001360 | 0.001277 | 0.001148 |
| doc_storage_ptr.test | RUN | 0.537697 | 1.647282 | 1.727492 | 0.001682 | 0.001565 | 0.001298 |
| doc_uses_allocator.test | RUN | 0.551852 | 1.588082 | 1.728043 | 0.001704 | 0.001530 | 0.001167 |
| doc_using_numbers.test | RUN | 0.583175 | 1.637653 | 1.868820 | 0.001363 | 0.001534 | 0.001184 |
| double.test | RUN | 0.645348 | 2.792436 | 2.179168 | 1.222048 | 1.205991 | 1.288981 |
| error.test | RUN | 0.443854 | 1.578165 | 1.422170 | 0.001621 | 0.001559 | 0.001299 |
| fwd.test | RUN | 0.528950 | 1.572979 | 1.654153 | 0.001437 | 0.001657 | 0.001251 |
| json.test | RUN | 0.567083 | 1.761081 | 1.990533 | 0.001578 | 0.001394 | 0.001365 |
| kind.test | RUN | 0.434598 | 1.452855 | 1.380740 | 0.001302 | 0.001706 | 0.001243 |
| memory_resource.test | RUN | 0.581931 | 1.899895 | 1.889758 | 0.001597 | 0.001467 | 0.001370 |
| monotonic_resource.test | RUN | 0.539560 | 1.780343 | 1.759556 | 0.002094 | 0.002110 | 0.001821 |
| natvis.test | RUN | 0.546387 | 1.724000 | 1.754978 | 0.001545 | 0.001430 | 0.001491 |
| null_resource.test | RUN | 0.446495 | 1.478059 | 1.451891 | 0.001441 | 0.001729 | 0.001429 |
| object.test | RUN | 0.949589 | 5.202797 | 4.230607 | 0.005329 | 0.004425 | 0.004810 |
| parse.test | RUN | 0.593375 | 2.622525 | 2.110260 | 0.002054 | 0.002213 | 0.001770 |
| parser.test | RUN | 0.569174 | 2.246767 | 1.970325 | 0.001623 | 0.001860 | 0.001524 |
| pilfer.test | RUN | 0.302524 | 1.007113 | 0.969453 | 0.001425 | 0.001508 | 0.001426 |
| pointer.test | RUN | 0.662093 | 3.024702 | 2.537086 | 0.001714 | 0.001808 | 0.001538 |
| result_for.test | RUN | 0.541683 | 1.785424 | 1.857165 | 0.001356 | 0.001605 | 0.001209 |
| serialize.test | RUN | 0.549947 | 1.874545 | 1.848362 | 0.001557 | 0.001653 | 0.001445 |
| serializer.test | RUN | 0.892586 | 5.333207 | 4.115175 | 0.002366 | 0.002376 | 0.002320 |
| snippets.test | RUN | 1.413897 | 7.578817 | 6.411011 | 0.001696 | 0.001895 | 0.001553 |
| static_resource.test | RUN | 0.524056 | 1.702652 | 1.735814 | 0.001439 | 0.001569 | 0.001412 |
| storage_ptr.test | RUN | 0.547560 | 1.788596 | 1.877161 | 0.001347 | 0.001543 | 0.001479 |
| stream_parser.test | RUN | 0.674489 | 3.436384 | 2.644785 | 0.075243 | 0.066033 | 0.073118 |
| string.test | RUN | 1.280772 | 8.515557 | 6.853957 | 0.002568 | 0.002476 | 0.002226 |
| string_view.test | RUN | 0.321320 | 1.156539 | 0.984526 | 0.001362 | 0.001618 | 0.001328 |
| value.test | RUN | 1.181030 | 8.771392 | 5.631339 | 0.003126 | 0.002766 | 0.003334 |
| value_from.test | RUN | 1.101697 | 5.613305 | 4.851919 | 0.001589 | 0.001634 | 0.001504 |
| value_stack.test | RUN | 0.525319 | 1.684481 | 1.683301 | 0.001606 | 0.001558 | 0.001441 |
| value_to.test | RUN | 2.585151 | 17.005860 | 12.731135 | 0.002659 | 0.002724 | 0.002554 |
| value_ref.test | RUN | 0.587945 | 2.358316 | 2.132835 | 0.001442 | 0.001617 | 0.001467 |
| utf8.test | RUN | 0.439262 | 1.520862 | 1.439572 | 0.001294 | 0.001529 | 0.001410 |
| visit.test | RUN | 0.587564 | 2.413332 | 2.024619 | 0.001293 | 0.001648 | 0.001304 |
| d2s_intrinsics_test.test | RUN | 0.432254 | 1.362561 | 1.407505 | 0.001340 | 0.001414 | 0.001420 |
| d2s_table_test.test | RUN | 0.441860 | 1.494887 | 1.452865 | 0.001324 | 0.001502 | 0.001233 |
| d2s_test.test | RUN | 0.468423 | 1.971097 | 1.744250 | 0.001524 | 0.001967 | 0.001348 |
| parse_into.test | RUN | 16.964159 | 140.522093 | 84.289055 | 0.002755 | 0.002526 | 0.002416 |
| limits.test | RUN | 1.891128 | 12.579874 | 7.938587 | 0.001585 | 0.001734 | 0.001628 |
| header_only.test | RUN | 1.257964 | 9.510776 | 6.091897 | 0.001264 | 0.001418 | 0.001324 |
| no_exceptions.test | RUN | 1.841623 | 10.590508 | 7.791606 | 0.001473 | 0.001509 | 0.001360 |
| intrusive_macros.test | RUN | 1.502464 | 9.959555 | 6.643039 | 0.001516 | 0.001610 | 0.001393 |
| _gdb-printers.test | RUN | 0.244122 | 0.647289 | 0.845068 | 0.155127 | 0.188590 | 0.171150 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.909× | 0.907×, 0.911× | 1.008× |
| clang | 1.146× | 1.140×, 1.152× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001365s | 0.001218s | 0.001334s | byte equality observed |
| basic_parser.test | 1 | 0.287379s | 0.190121s | 0.431515s | native test oracle; output varies |
| conversion.test | 10 | 0.000723s | 0.000720s | 0.000732s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000722s | 0.000722s | 0.000737s | byte equality observed |
| d2s_table_test.test | 10 | 0.000762s | 0.000757s | 0.000761s | byte equality observed |
| d2s_test.test | 10 | 0.000788s | 0.000772s | 0.000762s | byte equality observed |
| doc_background.test | 10 | 0.000749s | 0.000738s | 0.000739s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000773s | 0.000779s | 0.000766s | byte equality observed |
| doc_parsing.test | 10 | 0.000782s | 0.000768s | 0.000760s | byte equality observed |
| doc_quick_look.test | 10 | 0.000746s | 0.000746s | 0.000755s | byte equality observed |
| doc_serializing.test | 10 | 0.000764s | 0.000728s | 0.000743s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000744s | 0.000774s | 0.000736s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000757s | 0.000749s | 0.000735s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000768s | 0.000739s | 0.000738s | byte equality observed |
| double.test | 1 | 0.832690s | 0.822666s | 0.870628s | native test oracle; output varies |
| error.test | 10 | 0.000857s | 0.000859s | 0.000858s | byte equality observed |
| fwd.test | 10 | 0.000755s | 0.000757s | 0.000767s | byte equality observed |
| header_only.test | 10 | 0.000741s | 0.000758s | 0.000735s | byte equality observed |
| intrusive_macros.test | 10 | 0.000771s | 0.000765s | 0.000763s | byte equality observed |
| json.test | 10 | 0.000772s | 0.000773s | 0.000764s | byte equality observed |
| kind.test | 10 | 0.000783s | 0.000765s | 0.000803s | byte equality observed |
| limits.test | 10 | 0.000923s | 0.000893s | 0.000906s | byte equality observed |
| memory_resource.test | 10 | 0.000777s | 0.000778s | 0.000766s | byte equality observed |
| monotonic_resource.test | 10 | 0.001158s | 0.001137s | 0.001137s | byte equality observed |
| natvis.test | 10 | 0.000777s | 0.000791s | 0.000776s | byte equality observed |
| no_exceptions.test | 10 | 0.000774s | 0.000767s | 0.000756s | byte equality observed |
| null_resource.test | 10 | 0.000786s | 0.000792s | 0.000788s | byte equality observed |
| object.test | 6 | 0.003342s | 0.002852s | 0.003296s | native test oracle; output varies |
| parse.test | 10 | 0.001084s | 0.001090s | 0.001093s | byte equality observed |
| parse_into.test | 8 | 0.001891s | 0.001814s | 0.001734s | native test oracle; output varies |
| parser.test | 10 | 0.000870s | 0.000851s | 0.000863s | byte equality observed |
| pilfer.test | 10 | 0.000739s | 0.000749s | 0.000760s | byte equality observed |
| pointer.test | 10 | 0.000905s | 0.000900s | 0.000913s | byte equality observed |
| result_for.test | 10 | 0.000742s | 0.000748s | 0.000749s | byte equality observed |
| serialize.test | 10 | 0.000791s | 0.000780s | 0.000787s | byte equality observed |
| serializer.test | 10 | 0.001353s | 0.001364s | 0.001353s | byte equality observed |
| snippets.test | 10 | 0.000918s | 0.000893s | 0.000898s | byte equality observed |
| static_resource.test | 10 | 0.000803s | 0.000791s | 0.000814s | byte equality observed |
| storage_ptr.test | 10 | 0.000786s | 0.000788s | 0.000796s | byte equality observed |
| stream_parser.test | 1 | 0.043050s | 0.040488s | 0.043247s | native test oracle; output varies |
| string.test | 10 | 0.001347s | 0.001171s | 0.001374s | byte equality observed |
| string_view.test | 10 | 0.000749s | 0.000763s | 0.000755s | byte equality observed |
| utf8.test | 10 | 0.000760s | 0.000760s | 0.000769s | byte equality observed |
| value.test | 10 | 0.001693s | 0.001599s | 0.001980s | native test oracle; output varies |
| value_from.test | 10 | 0.000888s | 0.000893s | 0.000901s | byte equality observed |
| value_ref.test | 10 | 0.000789s | 0.000794s | 0.000794s | byte equality observed |
| value_stack.test | 10 | 0.000784s | 0.000775s | 0.000781s | byte equality observed |
| value_to.test | 10 | 0.001426s | 0.001430s | 0.001427s | byte equality observed |
| visit.test | 10 | 0.000777s | 0.000792s | 0.000763s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
