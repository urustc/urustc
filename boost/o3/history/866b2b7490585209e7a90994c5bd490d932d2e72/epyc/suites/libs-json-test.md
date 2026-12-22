# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.285038 | 6.540741 | 6.570797 | 0.003610 | 0.003389 | 0.003397 |
| basic_parser.test | RUN | 8.471703 | 144.434439 | 96.009745 | 0.691026 | 0.273605 | 1.100934 |
| conversion.test | RUN | 0.981971 | 2.514205 | 3.474596 | 0.002078 | 0.002190 | 0.001833 |
| doc_background.test | RUN | 0.911018 | 2.465450 | 3.431108 | 0.002154 | 0.002160 | 0.002054 |
| doc_forward_conversion.test | RUN | 0.949864 | 2.804069 | 3.771027 | 0.002095 | 0.001959 | 0.002097 |
| doc_parsing.test | RUN | 1.010861 | 2.669791 | 3.480637 | 0.002266 | 0.002178 | 0.002002 |
| doc_quick_look.test | RUN | 1.211709 | 3.238015 | 4.786538 | 0.002260 | 0.001965 | 0.001896 |
| doc_serializing.test | RUN | 0.888912 | 2.309448 | 3.337319 | 0.002164 | 0.001850 | 0.001862 |
| doc_storage_ptr.test | RUN | 0.901629 | 2.380790 | 3.286064 | 0.002000 | 0.001960 | 0.002018 |
| doc_uses_allocator.test | RUN | 0.863191 | 2.316664 | 3.273928 | 0.002218 | 0.002166 | 0.002005 |
| doc_using_numbers.test | RUN | 0.978063 | 2.461288 | 3.529522 | 0.002118 | 0.001992 | 0.001921 |
| double.test | RUN | 1.005685 | 4.223642 | 4.354467 | 1.897153 | 1.956192 | 1.910950 |
| error.test | RUN | 0.735226 | 2.251997 | 2.783756 | 0.002119 | 0.002117 | 0.001980 |
| fwd.test | RUN | 0.861212 | 2.296452 | 3.501598 | 0.002034 | 0.001965 | 0.001926 |
| json.test | RUN | 0.938093 | 2.730961 | 3.921934 | 0.002109 | 0.002302 | 0.002064 |
| kind.test | RUN | 0.702694 | 2.101469 | 2.506790 | 0.002209 | 0.002270 | 0.001908 |
| memory_resource.test | RUN | 0.938369 | 2.831944 | 3.543717 | 0.001968 | 0.002551 | 0.002039 |
| monotonic_resource.test | RUN | 0.870743 | 2.591867 | 3.166779 | 0.003157 | 0.002832 | 0.002896 |
| natvis.test | RUN | 0.800755 | 2.633205 | 3.231054 | 0.002201 | 0.002202 | 0.001993 |
| null_resource.test | RUN | 0.730669 | 2.201850 | 2.750452 | 0.002202 | 0.002233 | 0.002184 |
| object.test | RUN | 1.556150 | 7.608110 | 7.357446 | 0.009325 | 0.007530 | 0.009529 |
| parse.test | RUN | 0.976879 | 3.862858 | 3.694086 | 0.003120 | 0.002872 | 0.002791 |
| parser.test | RUN | 0.924572 | 3.305697 | 3.742945 | 0.002436 | 0.002312 | 0.002443 |
| pilfer.test | RUN | 0.488858 | 1.471871 | 1.615562 | 0.002220 | 0.002120 | 0.002060 |
| pointer.test | RUN | 1.105653 | 4.490431 | 4.721709 | 0.002316 | 0.002357 | 0.002072 |
| result_for.test | RUN | 0.897820 | 2.649971 | 3.326008 | 0.002042 | 0.002244 | 0.001916 |
| serialize.test | RUN | 0.897019 | 2.801779 | 3.291700 | 0.002254 | 0.002316 | 0.002236 |
| serializer.test | RUN | 1.459974 | 7.800313 | 7.858921 | 0.003742 | 0.002986 | 0.003004 |
| snippets.test | RUN | 2.316034 | 10.965509 | 10.552542 | 0.002618 | 0.002424 | 0.002527 |
| static_resource.test | RUN | 0.892145 | 2.569170 | 2.950675 | 0.002277 | 0.002048 | 0.002014 |
| storage_ptr.test | RUN | 0.913324 | 2.538774 | 3.132146 | 0.002180 | 0.002104 | 0.002162 |
| stream_parser.test | RUN | 1.129472 | 4.728964 | 4.264764 | 0.132725 | 0.171963 | 0.110563 |
| string.test | RUN | 1.981173 | 10.843733 | 10.675159 | 0.003676 | 0.002967 | 0.003385 |
| string_view.test | RUN | 0.550067 | 1.659113 | 1.867259 | 0.002074 | 0.002222 | 0.002162 |
| value.test | RUN | 1.885134 | 12.959876 | 10.115721 | 0.004720 | 0.004606 | 0.005239 |
| value_from.test | RUN | 1.769031 | 7.015991 | 8.249284 | 0.002638 | 0.002179 | 0.002284 |
| value_stack.test | RUN | 0.833482 | 2.313745 | 3.289971 | 0.002314 | 0.001922 | 0.001934 |
| value_to.test | RUN | 4.112787 | 21.967092 | 20.909552 | 0.003966 | 0.004053 | 0.003977 |
| value_ref.test | RUN | 1.035908 | 3.538410 | 4.068192 | 0.002249 | 0.002201 | 0.002087 |
| utf8.test | RUN | 0.753914 | 2.284114 | 2.631717 | 0.002172 | 0.002152 | 0.001968 |
| visit.test | RUN | 0.992636 | 3.621655 | 3.764608 | 0.002035 | 0.002392 | 0.002064 |
| d2s_intrinsics_test.test | RUN | 0.731563 | 2.154260 | 2.585108 | 0.002060 | 0.002002 | 0.002049 |
| d2s_table_test.test | RUN | 0.760295 | 2.374424 | 2.494082 | 0.002044 | 0.001627 | 0.002240 |
| d2s_test.test | RUN | 0.812708 | 2.877031 | 3.209011 | 0.001990 | 0.002252 | 0.001903 |
| parse_into.test | RUN | 25.612913 | 184.452610 | 117.307911 | 0.003604 | 0.003308 | 0.002908 |
| limits.test | RUN | 3.048249 | 17.021329 | 12.734510 | 0.002521 | 0.002168 | 0.002148 |
| header_only.test | RUN | 1.959894 | 11.811983 | 10.124521 | 0.001895 | 0.001750 | 0.002102 |
| no_exceptions.test | RUN | 3.080756 | 14.264482 | 13.620259 | 0.002286 | 0.002267 | 0.001822 |
| intrusive_macros.test | RUN | 2.372132 | 13.595750 | 11.353908 | 0.002077 | 0.002166 | 0.002188 |
| _gdb-printers.test | RUN | 0.426932 | 1.033397 | 1.622585 | 0.245973 | 0.379321 | 0.258308 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.929× | 0.910×, 0.948× | 1.000× |
| clang | 1.142× | 1.157×, 1.128× | 1.022× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 8 | 0.002047s | 0.001881s | 0.002014s | native test oracle; output varies |
| basic_parser.test | 1 | 0.399495s | 0.302209s | 0.647789s | native test oracle; output varies |
| conversion.test | 10 | 0.001157s | 0.001142s | 0.001146s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001141s | 0.001136s | 0.001136s | byte equality observed |
| d2s_table_test.test | 10 | 0.001162s | 0.001164s | 0.001154s | byte equality observed |
| d2s_test.test | 10 | 0.001215s | 0.001213s | 0.001219s | byte equality observed |
| doc_background.test | 10 | 0.001163s | 0.001141s | 0.001138s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001190s | 0.001186s | 0.001196s | byte equality observed |
| doc_parsing.test | 10 | 0.001209s | 0.001203s | 0.001206s | byte equality observed |
| doc_quick_look.test | 10 | 0.001180s | 0.001180s | 0.001172s | byte equality observed |
| doc_serializing.test | 10 | 0.001176s | 0.001138s | 0.001168s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001169s | 0.001177s | 0.001210s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001188s | 0.001143s | 0.001168s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001180s | 0.001135s | 0.001160s | byte equality observed |
| double.test | 1 | 1.179540s | 1.169303s | 1.187738s | native test oracle; output varies |
| error.test | 10 | 0.001266s | 0.001287s | 0.001271s | byte equality observed |
| fwd.test | 10 | 0.001152s | 0.001176s | 0.001151s | byte equality observed |
| header_only.test | 10 | 0.001137s | 0.001148s | 0.001142s | byte equality observed |
| intrusive_macros.test | 10 | 0.001173s | 0.001213s | 0.001204s | byte equality observed |
| json.test | 10 | 0.001160s | 0.001237s | 0.001175s | byte equality observed |
| kind.test | 10 | 0.001204s | 0.001206s | 0.001214s | byte equality observed |
| limits.test | 10 | 0.001418s | 0.001388s | 0.001361s | byte equality observed |
| memory_resource.test | 10 | 0.001201s | 0.001213s | 0.001194s | byte equality observed |
| monotonic_resource.test | 10 | 0.001764s | 0.001598s | 0.001667s | byte equality observed |
| natvis.test | 10 | 0.001201s | 0.001203s | 0.001181s | byte equality observed |
| no_exceptions.test | 10 | 0.001195s | 0.001182s | 0.001167s | byte equality observed |
| null_resource.test | 10 | 0.001227s | 0.001218s | 0.001197s | byte equality observed |
| object.test | 4 | 0.004909s | 0.004108s | 0.004862s | native test oracle; output varies |
| parse.test | 10 | 0.001709s | 0.001673s | 0.001678s | byte equality observed |
| parse_into.test | 6 | 0.002758s | 0.002638s | 0.002514s | native test oracle; output varies |
| parser.test | 10 | 0.001355s | 0.001328s | 0.001308s | byte equality observed |
| pilfer.test | 10 | 0.001181s | 0.001149s | 0.001148s | byte equality observed |
| pointer.test | 10 | 0.001403s | 0.001364s | 0.001376s | byte equality observed |
| result_for.test | 10 | 0.001183s | 0.001165s | 0.001140s | byte equality observed |
| serialize.test | 10 | 0.001224s | 0.001219s | 0.001203s | byte equality observed |
| serializer.test | 9 | 0.002025s | 0.001962s | 0.001954s | native test oracle; output varies |
| snippets.test | 10 | 0.001408s | 0.001370s | 0.001366s | byte equality observed |
| static_resource.test | 10 | 0.001250s | 0.001220s | 0.001231s | byte equality observed |
| storage_ptr.test | 10 | 0.001215s | 0.001206s | 0.001196s | byte equality observed |
| stream_parser.test | 1 | 0.080894s | 0.078057s | 0.056431s | native test oracle; output varies |
| string.test | 8 | 0.002002s | 0.001805s | 0.001969s | byte equality observed |
| string_view.test | 10 | 0.001166s | 0.001171s | 0.001158s | byte equality observed |
| utf8.test | 10 | 0.001146s | 0.001153s | 0.001149s | byte equality observed |
| value.test | 7 | 0.002577s | 0.002335s | 0.002932s | native test oracle; output varies |
| value_from.test | 10 | 0.001370s | 0.001364s | 0.001387s | byte equality observed |
| value_ref.test | 10 | 0.001236s | 0.001238s | 0.001255s | byte equality observed |
| value_stack.test | 10 | 0.001210s | 0.001213s | 0.001228s | byte equality observed |
| value_to.test | 9 | 0.002146s | 0.002111s | 0.002195s | native test oracle; output varies |
| visit.test | 10 | 0.001186s | 0.001207s | 0.001194s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
