# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.306162 | 6.551349 | 6.757329 | 0.003582 | 0.003063 | 0.003625 |
| basic_parser.test | RUN | 8.028845 | 146.858587 | 98.608466 | 0.696632 | 0.272403 | 1.135185 |
| conversion.test | RUN | 0.947894 | 2.513230 | 3.512391 | 0.001847 | 0.002080 | 0.002107 |
| doc_background.test | RUN | 0.932027 | 2.531945 | 3.543516 | 0.002047 | 0.002205 | 0.002190 |
| doc_forward_conversion.test | RUN | 0.939979 | 2.942022 | 3.861960 | 0.001998 | 0.001810 | 0.001962 |
| doc_parsing.test | RUN | 0.943265 | 2.626921 | 3.588443 | 0.002130 | 0.002188 | 0.002120 |
| doc_quick_look.test | RUN | 1.250808 | 3.285574 | 4.891157 | 0.002105 | 0.002020 | 0.002132 |
| doc_serializing.test | RUN | 0.867850 | 2.393928 | 3.434863 | 0.002042 | 0.002096 | 0.002137 |
| doc_storage_ptr.test | RUN | 0.869779 | 2.504618 | 3.437611 | 0.002056 | 0.002088 | 0.002066 |
| doc_uses_allocator.test | RUN | 0.876396 | 2.374108 | 3.382161 | 0.002042 | 0.001962 | 0.001983 |
| doc_using_numbers.test | RUN | 0.985575 | 2.496397 | 3.722395 | 0.001798 | 0.002210 | 0.002015 |
| double.test | RUN | 1.004789 | 4.012042 | 4.426700 | 1.940651 | 1.825211 | 1.913257 |
| error.test | RUN | 0.738104 | 2.430304 | 2.705622 | 0.002089 | 0.002250 | 0.002048 |
| fwd.test | RUN | 0.872291 | 2.450972 | 3.734316 | 0.002092 | 0.002108 | 0.002049 |
| json.test | RUN | 0.927972 | 2.913205 | 3.844998 | 0.002060 | 0.002340 | 0.002002 |
| kind.test | RUN | 0.718685 | 2.139555 | 2.769997 | 0.002042 | 0.001998 | 0.002166 |
| memory_resource.test | RUN | 0.925404 | 2.834150 | 3.572585 | 0.001828 | 0.002280 | 0.001846 |
| monotonic_resource.test | RUN | 0.814260 | 2.653742 | 3.500765 | 0.003190 | 0.002931 | 0.002690 |
| natvis.test | RUN | 0.903432 | 2.549161 | 3.202317 | 0.002148 | 0.002060 | 0.002156 |
| null_resource.test | RUN | 0.738240 | 2.259788 | 2.645635 | 0.002106 | 0.002342 | 0.002266 |
| object.test | RUN | 1.486682 | 7.667748 | 7.243052 | 0.009387 | 0.007430 | 0.007973 |
| parse.test | RUN | 0.992409 | 3.915540 | 4.047897 | 0.002774 | 0.003012 | 0.003049 |
| parser.test | RUN | 0.964681 | 3.354746 | 3.859665 | 0.002354 | 0.002218 | 0.002660 |
| pilfer.test | RUN | 0.487508 | 1.527517 | 1.838537 | 0.001788 | 0.001929 | 0.002168 |
| pointer.test | RUN | 1.077924 | 4.448942 | 4.719023 | 0.002526 | 0.002474 | 0.002086 |
| result_for.test | RUN | 0.917274 | 2.687117 | 3.381840 | 0.001874 | 0.002236 | 0.001976 |
| serialize.test | RUN | 0.893139 | 2.823248 | 3.519144 | 0.002171 | 0.002328 | 0.002153 |
| serializer.test | RUN | 1.442069 | 8.047524 | 7.571170 | 0.003484 | 0.003462 | 0.003525 |
| snippets.test | RUN | 2.282527 | 10.697732 | 9.962119 | 0.002344 | 0.002508 | 0.002204 |
| static_resource.test | RUN | 0.910639 | 2.438062 | 3.321013 | 0.002292 | 0.002056 | 0.002247 |
| storage_ptr.test | RUN | 0.903889 | 2.647720 | 3.576887 | 0.002259 | 0.002343 | 0.002150 |
| stream_parser.test | RUN | 1.124099 | 4.725604 | 5.178872 | 0.132407 | 0.145747 | 0.122753 |
| string.test | RUN | 1.975069 | 11.778667 | 10.272579 | 0.003240 | 0.002962 | 0.003517 |
| string_view.test | RUN | 0.553941 | 1.501680 | 2.038372 | 0.002058 | 0.002229 | 0.002082 |
| value.test | RUN | 1.837030 | 12.725032 | 10.026176 | 0.004593 | 0.004422 | 0.005186 |
| value_from.test | RUN | 1.817501 | 6.909777 | 8.814078 | 0.002442 | 0.002250 | 0.002338 |
| value_stack.test | RUN | 0.892199 | 2.271026 | 3.209135 | 0.002071 | 0.002022 | 0.001886 |
| value_to.test | RUN | 4.015968 | 22.319347 | 20.803882 | 0.004017 | 0.003321 | 0.004092 |
| value_ref.test | RUN | 1.034762 | 3.431911 | 4.275504 | 0.002110 | 0.002113 | 0.001982 |
| utf8.test | RUN | 0.775271 | 2.220922 | 2.720489 | 0.002175 | 0.001935 | 0.001966 |
| visit.test | RUN | 1.013226 | 3.535802 | 3.909051 | 0.002371 | 0.002116 | 0.002058 |
| d2s_intrinsics_test.test | RUN | 0.743884 | 2.172097 | 2.550017 | 0.002030 | 0.002057 | 0.001793 |
| d2s_table_test.test | RUN | 0.751612 | 2.382719 | 2.878812 | 0.002088 | 0.002114 | 0.002058 |
| d2s_test.test | RUN | 0.826796 | 2.925608 | 3.268498 | 0.002259 | 0.002211 | 0.002104 |
| parse_into.test | RUN | 24.976227 | 183.322218 | 120.038573 | 0.003424 | 0.003259 | 0.003058 |
| limits.test | RUN | 3.042053 | 17.473641 | 14.416341 | 0.002383 | 0.002528 | 0.002368 |
| header_only.test | RUN | 2.082694 | 12.116151 | 10.132875 | 0.002122 | 0.001862 | 0.001895 |
| no_exceptions.test | RUN | 2.858131 | 14.890186 | 12.911910 | 0.002211 | 0.002225 | 0.002122 |
| intrusive_macros.test | RUN | 2.358500 | 14.263547 | 12.057809 | 0.001947 | 0.002312 | 0.002038 |
| _gdb-printers.test | RUN | 0.433980 | 1.038610 | 1.543191 | 0.237647 | 0.383053 | 0.263273 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.954× | 0.948×, 0.961× | 1.002× |
| clang | 1.136× | 1.134×, 1.137× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.002056s | 0.001825s | 0.001952s | native test oracle; output varies |
| basic_parser.test | 1 | 0.403243s | 0.301878s | 0.644863s | native test oracle; output varies |
| conversion.test | 10 | 0.001135s | 0.001115s | 0.001135s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001150s | 0.001106s | 0.001137s | byte equality observed |
| d2s_table_test.test | 10 | 0.001156s | 0.001130s | 0.001141s | byte equality observed |
| d2s_test.test | 10 | 0.001214s | 0.001189s | 0.001193s | byte equality observed |
| doc_background.test | 10 | 0.001156s | 0.001120s | 0.001147s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001185s | 0.001168s | 0.001175s | byte equality observed |
| doc_parsing.test | 10 | 0.001204s | 0.001176s | 0.001182s | byte equality observed |
| doc_quick_look.test | 10 | 0.001173s | 0.001153s | 0.001162s | byte equality observed |
| doc_serializing.test | 10 | 0.001157s | 0.001111s | 0.001128s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001161s | 0.001154s | 0.001155s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001164s | 0.001140s | 0.001135s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001177s | 0.001126s | 0.001130s | byte equality observed |
| double.test | 1 | 1.180924s | 1.208987s | 1.193499s | native test oracle; output varies |
| error.test | 10 | 0.001235s | 0.001181s | 0.001181s | byte equality observed |
| fwd.test | 10 | 0.001142s | 0.001107s | 0.001115s | byte equality observed |
| header_only.test | 10 | 0.001128s | 0.001091s | 0.001087s | byte equality observed |
| intrusive_macros.test | 10 | 0.001197s | 0.001149s | 0.001145s | byte equality observed |
| json.test | 10 | 0.001148s | 0.001143s | 0.001154s | byte equality observed |
| kind.test | 10 | 0.001184s | 0.001170s | 0.001164s | byte equality observed |
| limits.test | 10 | 0.001381s | 0.001328s | 0.001382s | byte equality observed |
| memory_resource.test | 10 | 0.001179s | 0.001145s | 0.001162s | byte equality observed |
| monotonic_resource.test | 10 | 0.001763s | 0.001506s | 0.001656s | native test oracle; output varies |
| natvis.test | 10 | 0.001209s | 0.001153s | 0.001182s | byte equality observed |
| no_exceptions.test | 10 | 0.001189s | 0.001141s | 0.001183s | byte equality observed |
| null_resource.test | 10 | 0.001220s | 0.001173s | 0.001214s | byte equality observed |
| object.test | 3 | 0.004916s | 0.003989s | 0.004820s | native test oracle; output varies |
| parse.test | 10 | 0.001655s | 0.001602s | 0.001656s | byte equality observed |
| parse_into.test | 7 | 0.002638s | 0.002470s | 0.002418s | native test oracle; output varies |
| parser.test | 10 | 0.001309s | 0.001262s | 0.001315s | byte equality observed |
| pilfer.test | 10 | 0.001159s | 0.001112s | 0.001152s | byte equality observed |
| pointer.test | 10 | 0.001383s | 0.001331s | 0.001366s | byte equality observed |
| result_for.test | 10 | 0.001147s | 0.001134s | 0.001147s | byte equality observed |
| serialize.test | 10 | 0.001211s | 0.001200s | 0.001180s | byte equality observed |
| serializer.test | 9 | 0.001970s | 0.001934s | 0.001908s | native test oracle; output varies |
| snippets.test | 10 | 0.001392s | 0.001344s | 0.001331s | byte equality observed |
| static_resource.test | 10 | 0.001253s | 0.001223s | 0.001192s | byte equality observed |
| storage_ptr.test | 10 | 0.001223s | 0.001197s | 0.001167s | byte equality observed |
| stream_parser.test | 1 | 0.081378s | 0.077389s | 0.056886s | native test oracle; output varies |
| string.test | 9 | 0.001997s | 0.001712s | 0.001895s | native test oracle; output varies |
| string_view.test | 10 | 0.001153s | 0.001146s | 0.001120s | byte equality observed |
| utf8.test | 10 | 0.001152s | 0.001149s | 0.001118s | byte equality observed |
| value.test | 7 | 0.002576s | 0.002310s | 0.002880s | native test oracle; output varies |
| value_from.test | 10 | 0.001345s | 0.001345s | 0.001315s | byte equality observed |
| value_ref.test | 10 | 0.001210s | 0.001210s | 0.001192s | byte equality observed |
| value_stack.test | 10 | 0.001185s | 0.001183s | 0.001156s | byte equality observed |
| value_to.test | 9 | 0.002073s | 0.002086s | 0.002073s | native test oracle; output varies |
| visit.test | 10 | 0.001189s | 0.001160s | 0.001139s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
