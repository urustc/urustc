# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.025234 | 5.690271 | 4.811886 | 0.002479 | 0.002406 | 0.002661 |
| basic_parser.test | RUN | 7.431989 | 125.755407 | 76.323447 | 0.477354 | 0.263141 | 0.862456 |
| conversion.test | RUN | 0.669599 | 2.082828 | 2.375625 | 0.001369 | 0.001550 | 0.001471 |
| doc_background.test | RUN | 0.674361 | 2.122984 | 2.326410 | 0.001461 | 0.001462 | 0.001384 |
| doc_forward_conversion.test | RUN | 0.713217 | 2.408308 | 2.657317 | 0.001503 | 0.001952 | 0.001449 |
| doc_parsing.test | RUN | 0.721883 | 2.266718 | 2.399117 | 0.001658 | 0.001665 | 0.001525 |
| doc_quick_look.test | RUN | 0.947032 | 2.747300 | 3.232739 | 0.001563 | 0.001676 | 0.001462 |
| doc_serializing.test | RUN | 0.649518 | 1.989854 | 2.188856 | 0.001397 | 0.001472 | 0.001330 |
| doc_storage_ptr.test | RUN | 0.645980 | 2.086092 | 2.273044 | 0.001387 | 0.001353 | 0.001456 |
| doc_uses_allocator.test | RUN | 0.680310 | 2.008924 | 2.220261 | 0.001639 | 0.001547 | 0.001525 |
| doc_using_numbers.test | RUN | 0.727142 | 2.118837 | 2.393047 | 0.001587 | 0.001565 | 0.001540 |
| double.test | RUN | 0.756473 | 3.554924 | 2.818834 | 1.708971 | 1.719168 | 1.820744 |
| error.test | RUN | 0.556504 | 2.016779 | 1.935461 | 0.001459 | 0.001593 | 0.001468 |
| fwd.test | RUN | 0.659525 | 1.988270 | 2.263331 | 0.001425 | 0.001642 | 0.001512 |
| json.test | RUN | 0.685609 | 2.240843 | 2.507946 | 0.001360 | 0.001569 | 0.001644 |
| kind.test | RUN | 0.525663 | 1.799139 | 1.830718 | 0.001485 | 0.001676 | 0.001478 |
| memory_resource.test | RUN | 0.734387 | 2.418308 | 2.411035 | 0.001245 | 0.001584 | 0.001495 |
| monotonic_resource.test | RUN | 0.667667 | 2.263500 | 2.273674 | 0.002339 | 0.002180 | 0.002253 |
| natvis.test | RUN | 0.680632 | 2.204773 | 2.259628 | 0.001458 | 0.001754 | 0.001530 |
| null_resource.test | RUN | 0.564566 | 1.896553 | 1.914176 | 0.001600 | 0.001601 | 0.001412 |
| object.test | RUN | 1.160157 | 6.648064 | 5.282605 | 0.006857 | 0.005564 | 0.006606 |
| parse.test | RUN | 0.745592 | 3.320441 | 2.709065 | 0.002170 | 0.002260 | 0.002152 |
| parser.test | RUN | 0.696249 | 2.843019 | 2.495840 | 0.001700 | 0.001954 | 0.001733 |
| pilfer.test | RUN | 0.362694 | 1.266057 | 1.219225 | 0.001522 | 0.001541 | 0.001503 |
| pointer.test | RUN | 0.856510 | 3.849050 | 3.220372 | 0.001794 | 0.001794 | 0.001577 |
| result_for.test | RUN | 0.680513 | 2.293807 | 2.300794 | 0.001514 | 0.001630 | 0.001480 |
| serialize.test | RUN | 0.697429 | 2.389343 | 2.383888 | 0.001632 | 0.001696 | 0.001523 |
| serializer.test | RUN | 1.175639 | 6.870123 | 5.377240 | 0.002703 | 0.002592 | 0.002538 |
| snippets.test | RUN | 1.942605 | 9.352994 | 8.089811 | 0.001910 | 0.001928 | 0.001880 |
| static_resource.test | RUN | 0.666108 | 2.098802 | 2.223647 | 0.001636 | 0.001795 | 0.001711 |
| storage_ptr.test | RUN | 0.694747 | 2.201726 | 2.337513 | 0.001586 | 0.001571 | 0.001573 |
| stream_parser.test | RUN | 0.885075 | 4.423693 | 3.268023 | 0.102779 | 0.116990 | 0.084394 |
| string.test | RUN | 1.744232 | 10.564336 | 8.743699 | 0.002628 | 0.002264 | 0.002680 |
| string_view.test | RUN | 0.417926 | 1.311886 | 1.254687 | 0.001566 | 0.001680 | 0.001542 |
| value.test | RUN | 1.515481 | 10.509565 | 7.137830 | 0.003499 | 0.003219 | 0.004279 |
| value_from.test | RUN | 1.442975 | 6.670013 | 6.053187 | 0.001908 | 0.001808 | 0.001665 |
| value_stack.test | RUN | 0.656611 | 1.947252 | 2.114207 | 0.001484 | 0.001538 | 0.001517 |
| value_to.test | RUN | 3.546707 | 20.972447 | 15.804027 | 0.003722 | 0.002693 | 0.003067 |
| value_ref.test | RUN | 0.768793 | 2.995560 | 2.719960 | 0.001598 | 0.001562 | 0.001566 |
| utf8.test | RUN | 0.563705 | 1.840467 | 1.899269 | 0.001531 | 0.001534 | 0.001433 |
| visit.test | RUN | 0.777470 | 2.983572 | 2.626482 | 0.001426 | 0.001706 | 0.001524 |
| d2s_intrinsics_test.test | RUN | 0.550813 | 1.749441 | 1.870319 | 0.001586 | 0.001386 | 0.001602 |
| d2s_table_test.test | RUN | 0.583148 | 1.975650 | 1.954832 | 0.001499 | 0.001576 | 0.001552 |
| d2s_test.test | RUN | 0.614527 | 2.460953 | 2.165473 | 0.001776 | 0.002000 | 0.001652 |
| parse_into.test | RUN | 24.717246 | 169.046202 | 102.266948 | 0.002980 | 0.002721 | 0.002707 |
| limits.test | RUN | 2.566461 | 15.463540 | 10.817057 | 0.002044 | 0.001846 | 0.001782 |
| header_only.test | RUN | 1.777732 | 11.281602 | 7.758880 | 0.001468 | 0.001528 | 0.001467 |
| no_exceptions.test | RUN | 2.409778 | 13.354053 | 10.033131 | 0.001518 | 0.001802 | 0.001471 |
| intrusive_macros.test | RUN | 2.034848 | 12.878026 | 8.792357 | 0.001656 | 0.001572 | 0.001588 |
| _gdb-printers.test | RUN | 0.315626 | 0.886329 | 1.071449 | 0.193490 | 0.319811 | 0.220704 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.952× | 0.941×, 0.964× | 1.000× |
| clang | 1.190× | 1.172×, 1.209× | 1.034× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001659s | 0.001559s | 0.001700s | native test oracle; output varies |
| basic_parser.test | 1 | 0.333574s | 0.277705s | 0.617280s | native test oracle; output varies |
| conversion.test | 10 | 0.000920s | 0.000929s | 0.000928s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000909s | 0.000949s | 0.000911s | byte equality observed |
| d2s_table_test.test | 10 | 0.000965s | 0.000953s | 0.000932s | byte equality observed |
| d2s_test.test | 10 | 0.000989s | 0.000971s | 0.000964s | byte equality observed |
| doc_background.test | 10 | 0.000941s | 0.000921s | 0.000904s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000960s | 0.000993s | 0.000941s | byte equality observed |
| doc_parsing.test | 10 | 0.000994s | 0.001005s | 0.000963s | byte equality observed |
| doc_quick_look.test | 10 | 0.000970s | 0.000933s | 0.000950s | byte equality observed |
| doc_serializing.test | 10 | 0.000952s | 0.000927s | 0.000948s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000961s | 0.000973s | 0.000981s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000967s | 0.000980s | 0.000954s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000961s | 0.000953s | 0.000947s | byte equality observed |
| double.test | 1 | 1.091230s | 1.055954s | 1.108408s | native test oracle; output varies |
| error.test | 10 | 0.001043s | 0.001011s | 0.001073s | byte equality observed |
| fwd.test | 10 | 0.000946s | 0.000969s | 0.000990s | byte equality observed |
| header_only.test | 10 | 0.000915s | 0.000924s | 0.000925s | byte equality observed |
| intrusive_macros.test | 10 | 0.001001s | 0.000989s | 0.000959s | byte equality observed |
| json.test | 10 | 0.000975s | 0.001000s | 0.000953s | byte equality observed |
| kind.test | 10 | 0.001022s | 0.001011s | 0.000970s | byte equality observed |
| limits.test | 10 | 0.001175s | 0.001170s | 0.001175s | byte equality observed |
| memory_resource.test | 10 | 0.000977s | 0.000991s | 0.000987s | byte equality observed |
| monotonic_resource.test | 10 | 0.001426s | 0.001433s | 0.001430s | byte equality observed |
| natvis.test | 10 | 0.001003s | 0.000983s | 0.000992s | byte equality observed |
| no_exceptions.test | 10 | 0.000991s | 0.000954s | 0.000968s | byte equality observed |
| null_resource.test | 10 | 0.001000s | 0.001051s | 0.001014s | byte equality observed |
| object.test | 5 | 0.004161s | 0.003605s | 0.004273s | native test oracle; output varies |
| parse.test | 10 | 0.001394s | 0.001404s | 0.001403s | byte equality observed |
| parse_into.test | 7 | 0.002280s | 0.002321s | 0.002137s | native test oracle; output varies |
| parser.test | 10 | 0.001074s | 0.001099s | 0.001127s | byte equality observed |
| pilfer.test | 10 | 0.000932s | 0.000954s | 0.000964s | byte equality observed |
| pointer.test | 10 | 0.001146s | 0.001156s | 0.001145s | byte equality observed |
| result_for.test | 10 | 0.000957s | 0.000948s | 0.000943s | byte equality observed |
| serialize.test | 10 | 0.001012s | 0.001028s | 0.001018s | byte equality observed |
| serializer.test | 10 | 0.001693s | 0.001768s | 0.001748s | native test oracle; output varies |
| snippets.test | 10 | 0.001165s | 0.001148s | 0.001140s | byte equality observed |
| static_resource.test | 10 | 0.001049s | 0.001032s | 0.001026s | byte equality observed |
| storage_ptr.test | 10 | 0.001016s | 0.001050s | 0.000982s | byte equality observed |
| stream_parser.test | 1 | 0.055349s | 0.076794s | 0.055394s | native test oracle; output varies |
| string.test | 10 | 0.001684s | 0.001461s | 0.001724s | native test oracle; output varies |
| string_view.test | 10 | 0.000946s | 0.000980s | 0.000968s | byte equality observed |
| utf8.test | 10 | 0.000960s | 0.000950s | 0.000956s | byte equality observed |
| value.test | 7 | 0.002173s | 0.002050s | 0.002627s | native test oracle; output varies |
| value_from.test | 10 | 0.001150s | 0.001105s | 0.001195s | byte equality observed |
| value_ref.test | 10 | 0.001008s | 0.001020s | 0.001030s | byte equality observed |
| value_stack.test | 10 | 0.000998s | 0.001015s | 0.000991s | byte equality observed |
| value_to.test | 7 | 0.001789s | 0.001834s | 0.001858s | native test oracle; output varies |
| visit.test | 10 | 0.000975s | 0.000975s | 0.000977s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
