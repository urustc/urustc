# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.775773 | 4.323903 | 3.631516 | 0.002138 | 0.001990 | 0.002010 |
| basic_parser.test | RUN | 4.788004 | 106.406716 | 62.348608 | 0.410792 | 0.180651 | 0.588608 |
| conversion.test | RUN | 0.538738 | 1.570602 | 1.810919 | 0.001280 | 0.001242 | 0.001293 |
| doc_background.test | RUN | 0.528399 | 1.595579 | 1.774117 | 0.001161 | 0.001372 | 0.001096 |
| doc_forward_conversion.test | RUN | 0.582242 | 1.857632 | 1.994233 | 0.001378 | 0.001415 | 0.001205 |
| doc_parsing.test | RUN | 0.562724 | 1.738323 | 1.826489 | 0.001342 | 0.001538 | 0.001158 |
| doc_quick_look.test | RUN | 0.741664 | 2.079529 | 2.457274 | 0.001295 | 0.001336 | 0.001261 |
| doc_serializing.test | RUN | 0.513369 | 1.512073 | 1.672640 | 0.001287 | 0.001139 | 0.001164 |
| doc_storage_ptr.test | RUN | 0.512363 | 1.574291 | 1.709361 | 0.001474 | 0.001297 | 0.001188 |
| doc_uses_allocator.test | RUN | 0.521708 | 1.530857 | 1.709118 | 0.001303 | 0.001316 | 0.001141 |
| doc_using_numbers.test | RUN | 0.560634 | 1.608743 | 1.872268 | 0.001444 | 0.001444 | 0.001347 |
| double.test | RUN | 0.615835 | 2.750526 | 2.162760 | 1.242539 | 1.154821 | 1.289632 |
| error.test | RUN | 0.436279 | 1.536277 | 1.401554 | 0.001410 | 0.001284 | 0.001347 |
| fwd.test | RUN | 0.474613 | 1.571329 | 1.640991 | 0.001322 | 0.001435 | 0.001238 |
| json.test | RUN | 0.504068 | 1.821538 | 1.975690 | 0.001255 | 0.001297 | 0.001419 |
| kind.test | RUN | 0.386460 | 1.391517 | 1.368078 | 0.001440 | 0.001351 | 0.001265 |
| memory_resource.test | RUN | 0.544722 | 1.838634 | 1.866194 | 0.001341 | 0.001310 | 0.001253 |
| monotonic_resource.test | RUN | 0.512698 | 1.745323 | 1.768353 | 0.001899 | 0.001887 | 0.001700 |
| natvis.test | RUN | 0.528638 | 1.636983 | 1.740543 | 0.001551 | 0.001127 | 0.001290 |
| null_resource.test | RUN | 0.433555 | 1.385455 | 1.399462 | 0.001386 | 0.001318 | 0.001283 |
| object.test | RUN | 0.916602 | 5.126375 | 4.441383 | 0.005266 | 0.004462 | 0.005109 |
| parse.test | RUN | 0.570949 | 2.536318 | 2.004237 | 0.001952 | 0.001996 | 0.001765 |
| parser.test | RUN | 0.551409 | 2.141343 | 1.871699 | 0.001712 | 0.001561 | 0.001660 |
| pilfer.test | RUN | 0.294324 | 0.977096 | 0.945826 | 0.001352 | 0.001338 | 0.001128 |
| pointer.test | RUN | 0.646840 | 2.914731 | 2.435503 | 0.001742 | 0.001588 | 0.001367 |
| result_for.test | RUN | 0.527372 | 1.747016 | 1.876566 | 0.001248 | 0.001362 | 0.001277 |
| serialize.test | RUN | 0.529752 | 1.794039 | 1.789762 | 0.001462 | 0.001553 | 0.001415 |
| serializer.test | RUN | 0.876807 | 5.265977 | 4.213204 | 0.002441 | 0.002154 | 0.002066 |
| snippets.test | RUN | 1.408304 | 7.422198 | 6.104682 | 0.001499 | 0.001858 | 0.001757 |
| static_resource.test | RUN | 0.520090 | 1.653756 | 1.748550 | 0.001416 | 0.001596 | 0.001361 |
| storage_ptr.test | RUN | 0.543161 | 1.714332 | 1.853945 | 0.001426 | 0.001639 | 0.001552 |
| stream_parser.test | RUN | 0.668244 | 3.348462 | 2.596641 | 0.071639 | 0.070401 | 0.068874 |
| string.test | RUN | 1.258815 | 8.297120 | 6.843863 | 0.002381 | 0.002008 | 0.002263 |
| string_view.test | RUN | 0.324377 | 1.030793 | 1.037335 | 0.001305 | 0.001423 | 0.001372 |
| value.test | RUN | 1.184027 | 8.878175 | 5.492007 | 0.002868 | 0.002840 | 0.003196 |
| value_from.test | RUN | 1.112780 | 5.218564 | 4.867878 | 0.001546 | 0.001812 | 0.001548 |
| value_stack.test | RUN | 0.515126 | 1.547650 | 1.710719 | 0.001366 | 0.001396 | 0.001333 |
| value_to.test | RUN | 2.573003 | 16.848081 | 12.474200 | 0.002480 | 0.002456 | 0.002347 |
| value_ref.test | RUN | 0.589476 | 2.237613 | 2.148471 | 0.001322 | 0.001526 | 0.001474 |
| utf8.test | RUN | 0.430987 | 1.582151 | 1.374731 | 0.001257 | 0.001365 | 0.001272 |
| visit.test | RUN | 0.581431 | 2.283760 | 2.023957 | 0.001316 | 0.001362 | 0.001331 |
| d2s_intrinsics_test.test | RUN | 0.423880 | 1.383328 | 1.384325 | 0.001259 | 0.001422 | 0.001414 |
| d2s_table_test.test | RUN | 0.442243 | 1.530285 | 1.425451 | 0.001304 | 0.001360 | 0.001254 |
| d2s_test.test | RUN | 0.460410 | 1.946301 | 1.741473 | 0.001324 | 0.001432 | 0.001362 |
| parse_into.test | RUN | 16.990588 | 136.840912 | 82.376635 | 0.002572 | 0.002560 | 0.002303 |
| limits.test | RUN | 1.869572 | 11.938689 | 7.852861 | 0.001656 | 0.001476 | 0.001602 |
| header_only.test | RUN | 1.243094 | 9.119874 | 6.004577 | 0.001348 | 0.001535 | 0.001296 |
| no_exceptions.test | RUN | 1.805742 | 10.136654 | 7.314557 | 0.001280 | 0.001385 | 0.001284 |
| intrusive_macros.test | RUN | 1.490556 | 9.901691 | 6.806874 | 0.001370 | 0.001412 | 0.001471 |
| _gdb-printers.test | RUN | 0.233061 | 0.674079 | 0.836569 | 0.167383 | 0.254286 | 0.180957 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.902× | 0.903×, 0.901× | 1.015× |
| clang | 1.144× | 1.142×, 1.146× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001361s | 0.001234s | 0.001353s | byte equality observed |
| basic_parser.test | 1 | 0.286960s | 0.188891s | 0.431031s | native test oracle; output varies |
| conversion.test | 10 | 0.000717s | 0.000719s | 0.000766s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000724s | 0.000717s | 0.000749s | byte equality observed |
| d2s_table_test.test | 10 | 0.000750s | 0.000741s | 0.000759s | byte equality observed |
| d2s_test.test | 10 | 0.000784s | 0.000764s | 0.000782s | byte equality observed |
| doc_background.test | 10 | 0.000747s | 0.000724s | 0.000755s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000753s | 0.000753s | 0.000769s | byte equality observed |
| doc_parsing.test | 10 | 0.000778s | 0.000764s | 0.000778s | byte equality observed |
| doc_quick_look.test | 10 | 0.000746s | 0.000736s | 0.000766s | byte equality observed |
| doc_serializing.test | 10 | 0.000741s | 0.000728s | 0.000726s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000746s | 0.000734s | 0.000761s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000742s | 0.000750s | 0.000735s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000746s | 0.000752s | 0.000737s | byte equality observed |
| double.test | 1 | 0.829288s | 0.815647s | 0.864185s | native test oracle; output varies |
| error.test | 10 | 0.000851s | 0.000802s | 0.000865s | byte equality observed |
| fwd.test | 10 | 0.000750s | 0.000735s | 0.000762s | byte equality observed |
| header_only.test | 10 | 0.000739s | 0.000737s | 0.000742s | byte equality observed |
| intrusive_macros.test | 10 | 0.000773s | 0.000766s | 0.000775s | byte equality observed |
| json.test | 10 | 0.000767s | 0.000758s | 0.000774s | byte equality observed |
| kind.test | 10 | 0.000773s | 0.000771s | 0.000782s | byte equality observed |
| limits.test | 10 | 0.000924s | 0.000892s | 0.000919s | byte equality observed |
| memory_resource.test | 10 | 0.000778s | 0.000767s | 0.000775s | byte equality observed |
| monotonic_resource.test | 10 | 0.001151s | 0.001129s | 0.001133s | byte equality observed |
| natvis.test | 10 | 0.000788s | 0.000760s | 0.000780s | byte equality observed |
| no_exceptions.test | 10 | 0.000779s | 0.000750s | 0.000782s | byte equality observed |
| null_resource.test | 10 | 0.000791s | 0.000776s | 0.000796s | byte equality observed |
| object.test | 6 | 0.003377s | 0.002802s | 0.003335s | native test oracle; output varies |
| parse.test | 10 | 0.001089s | 0.001074s | 0.001104s | byte equality observed |
| parse_into.test | 8 | 0.001894s | 0.001825s | 0.001725s | native test oracle; output varies |
| parser.test | 10 | 0.000871s | 0.000845s | 0.000870s | byte equality observed |
| pilfer.test | 10 | 0.000749s | 0.000740s | 0.000762s | byte equality observed |
| pointer.test | 10 | 0.000913s | 0.000885s | 0.000925s | byte equality observed |
| result_for.test | 10 | 0.000750s | 0.000744s | 0.000767s | byte equality observed |
| serialize.test | 10 | 0.000787s | 0.000778s | 0.000808s | byte equality observed |
| serializer.test | 10 | 0.001350s | 0.001357s | 0.001361s | byte equality observed |
| snippets.test | 10 | 0.000911s | 0.000879s | 0.000905s | byte equality observed |
| static_resource.test | 10 | 0.000818s | 0.000793s | 0.000812s | byte equality observed |
| storage_ptr.test | 10 | 0.000785s | 0.000772s | 0.000792s | byte equality observed |
| stream_parser.test | 1 | 0.042979s | 0.040287s | 0.043462s | native test oracle; output varies |
| string.test | 10 | 0.001372s | 0.001144s | 0.001398s | byte equality observed |
| string_view.test | 10 | 0.000743s | 0.000745s | 0.000771s | byte equality observed |
| utf8.test | 10 | 0.000743s | 0.000745s | 0.000758s | byte equality observed |
| value.test | 9 | 0.001702s | 0.001577s | 0.001982s | native test oracle; output varies |
| value_from.test | 10 | 0.000888s | 0.000869s | 0.000884s | byte equality observed |
| value_ref.test | 10 | 0.000805s | 0.000788s | 0.000797s | byte equality observed |
| value_stack.test | 10 | 0.000779s | 0.000755s | 0.000785s | byte equality observed |
| value_to.test | 10 | 0.001429s | 0.001420s | 0.001438s | native test oracle; output varies |
| visit.test | 10 | 0.000785s | 0.000777s | 0.000785s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
