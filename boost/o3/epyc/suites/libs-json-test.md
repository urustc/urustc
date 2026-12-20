# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.946769 | 4.986876 | 4.503297 | 0.002843 | 0.002736 | 0.002769 |
| basic_parser.test | RUN | 6.088779 | 131.280578 | 72.302521 | 0.448232 | 0.221504 | 0.701378 |
| conversion.test | RUN | 0.684475 | 1.845236 | 2.259540 | 0.001796 | 0.001918 | 0.001726 |
| doc_background.test | RUN | 0.663658 | 1.878695 | 2.283313 | 0.001808 | 0.001868 | 0.001600 |
| doc_forward_conversion.test | RUN | 0.699385 | 2.158041 | 2.598762 | 0.001792 | 0.001905 | 0.001444 |
| doc_parsing.test | RUN | 0.698790 | 1.966805 | 2.412488 | 0.001938 | 0.001878 | 0.001816 |
| doc_quick_look.test | RUN | 0.913263 | 2.419870 | 3.201517 | 0.001811 | 0.001612 | 0.001738 |
| doc_serializing.test | RUN | 0.637087 | 1.767018 | 2.174561 | 0.001860 | 0.001370 | 0.001840 |
| doc_storage_ptr.test | RUN | 0.648452 | 1.736319 | 2.194339 | 0.001768 | 0.001990 | 0.001774 |
| doc_uses_allocator.test | RUN | 0.654061 | 1.687038 | 2.193237 | 0.001841 | 0.001881 | 0.001740 |
| doc_using_numbers.test | RUN | 0.695835 | 1.790856 | 2.431102 | 0.001637 | 0.001998 | 0.001806 |
| double.test | RUN | 0.749121 | 3.085150 | 2.778963 | 1.334142 | 1.319922 | 1.443640 |
| error.test | RUN | 0.538916 | 1.782726 | 1.653079 | 0.001752 | 0.001666 | 0.001802 |
| fwd.test | RUN | 0.627638 | 1.742772 | 2.066698 | 0.001742 | 0.001662 | 0.001759 |
| json.test | RUN | 0.685300 | 1.981523 | 2.566177 | 0.001793 | 0.001895 | 0.001842 |
| kind.test | RUN | 0.521827 | 1.642320 | 1.708557 | 0.001821 | 0.002001 | 0.001763 |
| memory_resource.test | RUN | 0.704677 | 2.019951 | 2.237183 | 0.001822 | 0.001871 | 0.001677 |
| monotonic_resource.test | RUN | 0.605901 | 2.044729 | 2.319512 | 0.002658 | 0.002411 | 0.002455 |
| natvis.test | RUN | 0.643185 | 1.854278 | 2.084095 | 0.002082 | 0.001908 | 0.001611 |
| null_resource.test | RUN | 0.540074 | 1.584456 | 1.702894 | 0.001833 | 0.001880 | 0.001755 |
| object.test | RUN | 1.096561 | 5.682243 | 5.553334 | 0.006280 | 0.005427 | 0.006495 |
| parse.test | RUN | 0.715634 | 2.877304 | 2.430504 | 0.002454 | 0.002536 | 0.002481 |
| parser.test | RUN | 0.669154 | 2.462849 | 2.235591 | 0.001967 | 0.002102 | 0.001992 |
| pilfer.test | RUN | 0.349719 | 1.120018 | 1.027916 | 0.001742 | 0.001791 | 0.001572 |
| pointer.test | RUN | 0.786388 | 3.260235 | 2.980534 | 0.002096 | 0.002178 | 0.002092 |
| result_for.test | RUN | 0.661133 | 1.988660 | 2.172339 | 0.001631 | 0.001974 | 0.001606 |
| serialize.test | RUN | 0.661478 | 2.093886 | 2.371204 | 0.001761 | 0.002009 | 0.001795 |
| serializer.test | RUN | 1.068359 | 5.913678 | 5.304853 | 0.002676 | 0.002682 | 0.002751 |
| snippets.test | RUN | 1.744741 | 8.282161 | 7.431078 | 0.001974 | 0.002446 | 0.002090 |
| static_resource.test | RUN | 0.664197 | 1.876869 | 2.108712 | 0.001932 | 0.001911 | 0.001742 |
| storage_ptr.test | RUN | 0.683298 | 1.896400 | 2.165081 | 0.001810 | 0.001890 | 0.001951 |
| stream_parser.test | RUN | 0.805453 | 3.501566 | 2.918740 | 0.086993 | 0.099588 | 0.084184 |
| string.test | RUN | 1.474538 | 8.789867 | 7.938477 | 0.002855 | 0.002728 | 0.002865 |
| string_view.test | RUN | 0.402340 | 1.051923 | 1.123529 | 0.001586 | 0.001727 | 0.001736 |
| value.test | RUN | 1.346178 | 9.735922 | 6.664790 | 0.003471 | 0.003544 | 0.004157 |
| value_from.test | RUN | 1.301188 | 5.847997 | 5.358745 | 0.001996 | 0.002174 | 0.002038 |
| value_stack.test | RUN | 0.627442 | 1.888428 | 2.089060 | 0.001745 | 0.001901 | 0.001725 |
| value_to.test | RUN | 3.047066 | 18.179965 | 13.813923 | 0.002892 | 0.003277 | 0.002620 |
| value_ref.test | RUN | 0.744107 | 2.704679 | 2.687179 | 0.001854 | 0.001946 | 0.001812 |
| utf8.test | RUN | 0.543422 | 1.740965 | 1.821254 | 0.001834 | 0.001866 | 0.001724 |
| visit.test | RUN | 0.724794 | 2.792695 | 2.525802 | 0.001716 | 0.001952 | 0.001820 |
| d2s_intrinsics_test.test | RUN | 0.525442 | 1.636404 | 1.814338 | 0.001776 | 0.001830 | 0.001788 |
| d2s_table_test.test | RUN | 0.537157 | 1.807028 | 1.889896 | 0.001837 | 0.001969 | 0.001698 |
| d2s_test.test | RUN | 0.583087 | 2.253308 | 2.141674 | 0.001937 | 0.002186 | 0.001947 |
| parse_into.test | RUN | 20.162842 | 153.950202 | 90.269891 | 0.003280 | 0.002993 | 0.002826 |
| limits.test | RUN | 2.235882 | 12.537896 | 9.865218 | 0.002146 | 0.002166 | 0.001942 |
| header_only.test | RUN | 1.443316 | 10.011361 | 6.751661 | 0.001439 | 0.001783 | 0.001684 |
| no_exceptions.test | RUN | 2.194635 | 10.491647 | 9.403930 | 0.001824 | 0.001838 | 0.001834 |
| intrusive_macros.test | RUN | 1.735090 | 10.648496 | 8.186030 | 0.001708 | 0.001759 | 0.001884 |
| _gdb-printers.test | RUN | 0.307631 | 0.693674 | 1.009222 | 0.182707 | 0.225457 | 0.208119 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.911× | 0.912×, 0.910× | 1.001× |
| clang | 1.106× | 1.113×, 1.099× | 0.975× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.001642s | 0.001547s | 0.001630s | byte equality observed |
| basic_parser.test | 1 | 0.294688s | 0.210943s | 0.441930s | native test oracle; output varies |
| conversion.test | 10 | 0.000968s | 0.000968s | 0.000993s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000959s | 0.000995s | 0.000972s | byte equality observed |
| d2s_table_test.test | 10 | 0.000980s | 0.000993s | 0.000987s | byte equality observed |
| d2s_test.test | 10 | 0.001032s | 0.001024s | 0.001039s | byte equality observed |
| doc_background.test | 10 | 0.000990s | 0.000966s | 0.000985s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001023s | 0.001004s | 0.001010s | byte equality observed |
| doc_parsing.test | 10 | 0.001024s | 0.001004s | 0.001036s | byte equality observed |
| doc_quick_look.test | 10 | 0.001017s | 0.000987s | 0.001001s | byte equality observed |
| doc_serializing.test | 10 | 0.000996s | 0.000965s | 0.001004s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000993s | 0.001010s | 0.001015s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000989s | 0.000962s | 0.000998s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000992s | 0.000971s | 0.000980s | byte equality observed |
| double.test | 1 | 0.864184s | 0.822914s | 0.863833s | native test oracle; output varies |
| error.test | 5 | 0.001170s | 0.001067s | 0.001076s | byte equality observed |
| fwd.test | 8 | 0.000972s | 0.000971s | 0.000979s | byte equality observed |
| header_only.test | 10 | 0.000944s | 0.000953s | 0.000945s | byte equality observed |
| intrusive_macros.test | 10 | 0.000998s | 0.001024s | 0.000995s | byte equality observed |
| json.test | 10 | 0.000969s | 0.000992s | 0.000996s | byte equality observed |
| kind.test | 10 | 0.000996s | 0.001025s | 0.000997s | byte equality observed |
| limits.test | 10 | 0.001172s | 0.001164s | 0.001152s | byte equality observed |
| memory_resource.test | 10 | 0.001000s | 0.001035s | 0.000999s | byte equality observed |
| monotonic_resource.test | 10 | 0.001462s | 0.001361s | 0.001378s | byte equality observed |
| natvis.test | 10 | 0.001016s | 0.001016s | 0.001005s | byte equality observed |
| no_exceptions.test | 10 | 0.001017s | 0.001001s | 0.000998s | byte equality observed |
| null_resource.test | 10 | 0.001028s | 0.001036s | 0.001014s | byte equality observed |
| object.test | 4 | 0.003839s | 0.003228s | 0.003762s | native test oracle; output varies |
| parse.test | 10 | 0.001422s | 0.001437s | 0.001470s | byte equality observed |
| parse_into.test | 7 | 0.002376s | 0.002235s | 0.002111s | native test oracle; output varies |
| parser.test | 10 | 0.001127s | 0.001106s | 0.001109s | byte equality observed |
| pilfer.test | 10 | 0.000970s | 0.000989s | 0.000965s | byte equality observed |
| pointer.test | 10 | 0.001170s | 0.001177s | 0.001174s | byte equality observed |
| result_for.test | 10 | 0.000971s | 0.000986s | 0.000988s | byte equality observed |
| serialize.test | 10 | 0.001026s | 0.001035s | 0.001031s | byte equality observed |
| serializer.test | 10 | 0.001637s | 0.001638s | 0.001626s | byte equality observed |
| snippets.test | 10 | 0.001172s | 0.001171s | 0.001146s | byte equality observed |
| static_resource.test | 10 | 0.001050s | 0.001055s | 0.001046s | byte equality observed |
| storage_ptr.test | 10 | 0.001037s | 0.001040s | 0.001038s | byte equality observed |
| stream_parser.test | 1 | 0.049739s | 0.064879s | 0.046433s | native test oracle; output varies |
| string.test | 9 | 0.001749s | 0.001477s | 0.001694s | byte equality observed |
| string_view.test | 10 | 0.000960s | 0.000978s | 0.000990s | byte equality observed |
| utf8.test | 10 | 0.000970s | 0.000977s | 0.000978s | byte equality observed |
| value.test | 8 | 0.002071s | 0.001900s | 0.002326s | native test oracle; output varies |
| value_from.test | 10 | 0.001161s | 0.001138s | 0.001151s | byte equality observed |
| value_ref.test | 10 | 0.001036s | 0.001036s | 0.001074s | byte equality observed |
| value_stack.test | 10 | 0.001019s | 0.001013s | 0.001049s | byte equality observed |
| value_to.test | 10 | 0.001746s | 0.001723s | 0.001791s | native test oracle; output varies |
| visit.test | 10 | 0.001028s | 0.001010s | 0.001030s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
