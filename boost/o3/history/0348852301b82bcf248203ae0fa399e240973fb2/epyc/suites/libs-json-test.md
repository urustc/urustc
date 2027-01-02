# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.773020 | 4.404598 | 3.440190 | 0.002310 | 0.002586 | 0.002520 |
| basic_parser.test | RUN | 4.548016 | 137.902218 | 66.101664 | 0.315066 | 0.140575 | 0.315453 |
| conversion.test | RUN | 0.548651 | 1.661559 | 1.618450 | 0.001535 | 0.001828 | 0.001540 |
| doc_background.test | RUN | 0.566211 | 1.650019 | 1.680677 | 0.001793 | 0.001798 | 0.001810 |
| doc_forward_conversion.test | RUN | 0.554604 | 1.940148 | 1.999153 | 0.001632 | 0.001792 | 0.001687 |
| doc_parsing.test | RUN | 0.540813 | 1.761557 | 1.778039 | 0.001811 | 0.001897 | 0.001567 |
| doc_quick_look.test | RUN | 0.701780 | 2.119196 | 2.380463 | 0.001708 | 0.001910 | 0.001467 |
| doc_serializing.test | RUN | 0.489938 | 1.607889 | 1.633776 | 0.001608 | 0.001974 | 0.001726 |
| doc_storage_ptr.test | RUN | 0.529932 | 1.575625 | 1.598243 | 0.001541 | 0.002043 | 0.001631 |
| doc_uses_allocator.test | RUN | 0.541847 | 1.471867 | 1.541264 | 0.001870 | 0.001918 | 0.001790 |
| doc_using_numbers.test | RUN | 0.575624 | 1.612495 | 1.812713 | 0.001624 | 0.001738 | 0.001712 |
| double.test | RUN | 0.623143 | 2.761421 | 1.993190 | 1.026730 | 0.957073 | 1.062127 |
| error.test | RUN | 0.432658 | 1.509856 | 1.243426 | 0.001740 | 0.002043 | 0.001768 |
| fwd.test | RUN | 0.495374 | 1.569226 | 1.667882 | 0.001750 | 0.001682 | 0.002047 |
| json.test | RUN | 0.527205 | 1.762925 | 1.871605 | 0.001637 | 0.001910 | 0.001744 |
| kind.test | RUN | 0.389298 | 1.487783 | 1.274663 | 0.001848 | 0.001902 | 0.001753 |
| memory_resource.test | RUN | 0.560605 | 1.838627 | 1.838826 | 0.001747 | 0.001849 | 0.001848 |
| monotonic_resource.test | RUN | 0.513235 | 1.731435 | 1.595169 | 0.002252 | 0.002309 | 0.002352 |
| natvis.test | RUN | 0.514836 | 1.757273 | 1.619959 | 0.001531 | 0.002128 | 0.001652 |
| null_resource.test | RUN | 0.423063 | 1.431730 | 1.386593 | 0.001550 | 0.001944 | 0.002009 |
| object.test | RUN | 0.879535 | 5.184125 | 3.975829 | 0.004913 | 0.004955 | 0.005319 |
| parse.test | RUN | 0.547126 | 2.649311 | 2.013163 | 0.002042 | 0.003007 | 0.002492 |
| parser.test | RUN | 0.538005 | 2.362521 | 1.900030 | 0.001827 | 0.002076 | 0.001918 |
| pilfer.test | RUN | 0.285894 | 1.018006 | 0.817004 | 0.001606 | 0.001866 | 0.001757 |
| pointer.test | RUN | 0.613913 | 3.004515 | 2.240156 | 0.001676 | 0.002224 | 0.002005 |
| result_for.test | RUN | 0.516617 | 1.797266 | 1.797951 | 0.001741 | 0.001945 | 0.001798 |
| serialize.test | RUN | 0.524757 | 1.842534 | 1.600191 | 0.003867 | 0.001952 | 0.001826 |
| serializer.test | RUN | 0.893314 | 5.127327 | 4.313149 | 0.002647 | 0.002753 | 0.002838 |
| snippets.test | RUN | 1.456857 | 7.356606 | 5.934143 | 0.002078 | 0.002030 | 0.002224 |
| static_resource.test | RUN | 0.496564 | 1.698662 | 1.602542 | 0.001808 | 0.002036 | 0.001927 |
| storage_ptr.test | RUN | 0.534730 | 1.749023 | 1.655406 | 0.001724 | 0.002054 | 0.001949 |
| stream_parser.test | RUN | 0.671098 | 3.326075 | 2.511168 | 0.065046 | 0.077581 | 0.069882 |
| string.test | RUN | 1.137344 | 8.010187 | 6.950968 | 0.002719 | 0.002794 | 0.002734 |
| string_view.test | RUN | 0.333720 | 1.062343 | 1.014250 | 0.001708 | 0.001890 | 0.001698 |
| value.test | RUN | 1.048312 | 8.675187 | 5.207265 | 0.003121 | 0.002790 | 0.003394 |
| value_from.test | RUN | 1.040666 | 5.298632 | 4.726055 | 0.001882 | 0.001942 | 0.001550 |
| value_stack.test | RUN | 0.520905 | 1.494778 | 1.497151 | 0.001648 | 0.002036 | 0.001858 |
| value_to.test | RUN | 2.365298 | 16.935458 | 10.368781 | 0.002842 | 0.003016 | 0.002512 |
| value_ref.test | RUN | 0.559879 | 2.097485 | 2.105414 | 0.001760 | 0.001990 | 0.001860 |
| utf8.test | RUN | 0.421592 | 1.417610 | 1.380571 | 0.001800 | 0.001715 | 0.001643 |
| visit.test | RUN | 0.558070 | 2.400435 | 1.972380 | 0.001600 | 0.001754 | 0.001827 |
| d2s_intrinsics_test.test | RUN | 0.409690 | 1.288764 | 1.307957 | 0.001700 | 0.001720 | 0.001738 |
| d2s_table_test.test | RUN | 0.421530 | 1.519117 | 1.366408 | 0.002095 | 0.001939 | 0.001765 |
| d2s_test.test | RUN | 0.457824 | 1.870384 | 1.511212 | 0.001740 | 0.001897 | 0.001809 |
| parse_into.test | RUN | 15.825037 | 138.496630 | 72.532240 | 0.003040 | 0.002988 | 0.002652 |
| limits.test | RUN | 1.767811 | 11.363491 | 7.696135 | 0.001960 | 0.002294 | 0.002048 |
| header_only.test | RUN | 1.163213 | 9.085161 | 5.020523 | 0.001428 | 0.001864 | 0.001631 |
| no_exceptions.test | RUN | 1.649148 | 10.191893 | 6.595289 | 0.001860 | 0.001784 | 0.001781 |
| intrusive_macros.test | RUN | 1.475803 | 9.367279 | 6.388995 | 0.001546 | 0.001602 | 0.001670 |
| _gdb-printers.test | RUN | 0.242096 | 0.640263 | 0.630109 | 0.155697 | 0.246402 | 0.214764 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.918× | 0.934×, 0.902× | 1.000× |
| clang | 1.153× | 1.129×, 1.176× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001464s | 0.001324s | 0.001487s | byte equality observed |
| basic_parser.test | 1 | 0.195190s | 0.156781s | 0.346486s | native test oracle; output varies |
| conversion.test | 10 | 0.000872s | 0.000881s | 0.000931s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000860s | 0.000882s | 0.000912s | byte equality observed |
| d2s_table_test.test | 10 | 0.000915s | 0.000890s | 0.000984s | byte equality observed |
| d2s_test.test | 10 | 0.000954s | 0.000953s | 0.001001s | byte equality observed |
| doc_background.test | 10 | 0.000954s | 0.000854s | 0.000906s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000942s | 0.000900s | 0.000934s | byte equality observed |
| doc_parsing.test | 10 | 0.000971s | 0.000931s | 0.000945s | byte equality observed |
| doc_quick_look.test | 10 | 0.000933s | 0.000884s | 0.000924s | byte equality observed |
| doc_serializing.test | 10 | 0.000919s | 0.000841s | 0.000896s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000921s | 0.000863s | 0.000970s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000933s | 0.000860s | 0.000962s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000919s | 0.000854s | 0.000954s | byte equality observed |
| double.test | 1 | 0.710112s | 0.654668s | 0.719784s | native test oracle; output varies |
| error.test | 10 | 0.001055s | 0.000873s | 0.001247s | byte equality observed |
| fwd.test | 10 | 0.000885s | 0.000821s | 0.000955s | byte equality observed |
| header_only.test | 10 | 0.000864s | 0.000818s | 0.000919s | byte equality observed |
| intrusive_macros.test | 10 | 0.000898s | 0.000883s | 0.000960s | byte equality observed |
| json.test | 10 | 0.000888s | 0.000869s | 0.000928s | byte equality observed |
| kind.test | 10 | 0.000923s | 0.000926s | 0.000966s | byte equality observed |
| limits.test | 10 | 0.001063s | 0.001056s | 0.001112s | byte equality observed |
| memory_resource.test | 10 | 0.000904s | 0.000897s | 0.000984s | byte equality observed |
| monotonic_resource.test | 10 | 0.001228s | 0.001186s | 0.001312s | byte equality observed |
| natvis.test | 10 | 0.000923s | 0.000926s | 0.000958s | byte equality observed |
| no_exceptions.test | 10 | 0.000902s | 0.000929s | 0.001108s | byte equality observed |
| null_resource.test | 10 | 0.000955s | 0.000919s | 0.001103s | byte equality observed |
| object.test | 6 | 0.003172s | 0.002544s | 0.003145s | native test oracle; output varies |
| parse.test | 10 | 0.001277s | 0.001249s | 0.001371s | byte equality observed |
| parse_into.test | 7 | 0.002301s | 0.002430s | 0.002597s | native test oracle; output varies |
| parser.test | 10 | 0.001039s | 0.001005s | 0.001108s | byte equality observed |
| pilfer.test | 10 | 0.000927s | 0.000879s | 0.000970s | byte equality observed |
| pointer.test | 10 | 0.001078s | 0.001054s | 0.001130s | byte equality observed |
| result_for.test | 10 | 0.000937s | 0.000892s | 0.000940s | byte equality observed |
| serialize.test | 10 | 0.000971s | 0.000926s | 0.001024s | byte equality observed |
| serializer.test | 10 | 0.001447s | 0.001422s | 0.001560s | native test oracle; output varies |
| snippets.test | 10 | 0.001079s | 0.001036s | 0.001148s | byte equality observed |
| static_resource.test | 10 | 0.000956s | 0.000919s | 0.001008s | byte equality observed |
| storage_ptr.test | 10 | 0.000925s | 0.000917s | 0.000964s | byte equality observed |
| stream_parser.test | 1 | 0.040446s | 0.044537s | 0.039885s | native test oracle; output varies |
| string.test | 7 | 0.001655s | 0.001469s | 0.001784s | byte equality observed |
| string_view.test | 10 | 0.000916s | 0.000875s | 0.000998s | byte equality observed |
| utf8.test | 10 | 0.000897s | 0.000862s | 0.000948s | byte equality observed |
| value.test | 8 | 0.001790s | 0.001599s | 0.002511s | native test oracle; output varies |
| value_from.test | 10 | 0.001047s | 0.001041s | 0.001296s | byte equality observed |
| value_ref.test | 10 | 0.000936s | 0.000950s | 0.001006s | byte equality observed |
| value_stack.test | 10 | 0.000936s | 0.000945s | 0.001005s | byte equality observed |
| value_to.test | 9 | 0.001560s | 0.001531s | 0.001664s | byte equality observed |
| visit.test | 10 | 0.000946s | 0.000953s | 0.000979s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
