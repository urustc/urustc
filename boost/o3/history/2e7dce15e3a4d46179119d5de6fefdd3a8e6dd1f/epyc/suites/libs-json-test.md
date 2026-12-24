# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.196857 | 6.105471 | 5.928895 | 0.003034 | 0.003346 | 0.003453 |
| basic_parser.test | RUN | 7.456068 | 143.404456 | 94.553232 | 0.585875 | 0.255777 | 0.897179 |
| conversion.test | RUN | 0.852805 | 2.288641 | 3.042573 | 0.001865 | 0.002242 | 0.002182 |
| doc_background.test | RUN | 0.828206 | 2.320601 | 3.001056 | 0.002148 | 0.002203 | 0.002236 |
| doc_forward_conversion.test | RUN | 0.867429 | 2.719614 | 3.350932 | 0.002068 | 0.002194 | 0.001908 |
| doc_parsing.test | RUN | 0.860492 | 2.539578 | 2.927718 | 0.002239 | 0.002074 | 0.002328 |
| doc_quick_look.test | RUN | 1.114475 | 3.017699 | 4.184737 | 0.002160 | 0.001814 | 0.002306 |
| doc_serializing.test | RUN | 0.798760 | 2.151604 | 2.908789 | 0.002170 | 0.002039 | 0.002230 |
| doc_storage_ptr.test | RUN | 0.795302 | 2.201109 | 2.842522 | 0.002212 | 0.002204 | 0.002271 |
| doc_uses_allocator.test | RUN | 0.825705 | 2.168368 | 2.837359 | 0.002228 | 0.001942 | 0.002144 |
| doc_using_numbers.test | RUN | 0.867280 | 2.368659 | 3.158321 | 0.002182 | 0.002272 | 0.002040 |
| double.test | RUN | 0.946575 | 3.872104 | 3.716970 | 1.802108 | 1.742948 | 1.885959 |
| error.test | RUN | 0.654882 | 2.120813 | 2.165446 | 0.002112 | 0.002196 | 0.002120 |
| fwd.test | RUN | 0.781255 | 2.181000 | 2.696478 | 0.002052 | 0.002272 | 0.002198 |
| json.test | RUN | 0.816667 | 2.504435 | 3.341572 | 0.002023 | 0.002072 | 0.002012 |
| kind.test | RUN | 0.634220 | 2.103804 | 2.270555 | 0.002064 | 0.002238 | 0.002328 |
| memory_resource.test | RUN | 0.881517 | 2.598968 | 3.014181 | 0.002287 | 0.002321 | 0.002320 |
| monotonic_resource.test | RUN | 0.746657 | 2.470570 | 2.752034 | 0.003202 | 0.002816 | 0.003001 |
| natvis.test | RUN | 0.793707 | 2.442232 | 2.785411 | 0.002152 | 0.002356 | 0.002367 |
| null_resource.test | RUN | 0.664952 | 2.036268 | 2.203645 | 0.002262 | 0.002366 | 0.002121 |
| object.test | RUN | 1.384363 | 7.085200 | 7.233552 | 0.007394 | 0.007159 | 0.008470 |
| parse.test | RUN | 0.896364 | 3.606509 | 3.148426 | 0.003022 | 0.002971 | 0.002762 |
| parser.test | RUN | 0.850752 | 3.079921 | 2.983172 | 0.002292 | 0.002252 | 0.002622 |
| pilfer.test | RUN | 0.442827 | 1.409764 | 1.296023 | 0.002144 | 0.002082 | 0.002099 |
| pointer.test | RUN | 0.989062 | 4.194972 | 3.898332 | 0.002605 | 0.002554 | 0.002274 |
| result_for.test | RUN | 0.823185 | 2.503478 | 2.929605 | 0.001998 | 0.002288 | 0.001984 |
| serialize.test | RUN | 0.827394 | 2.603216 | 3.064284 | 0.002114 | 0.002309 | 0.002197 |
| serializer.test | RUN | 1.320493 | 7.315461 | 6.641491 | 0.003238 | 0.003622 | 0.003394 |
| snippets.test | RUN | 2.093819 | 9.834474 | 10.149518 | 0.002536 | 0.002490 | 0.002562 |
| static_resource.test | RUN | 0.799891 | 2.410394 | 2.868977 | 0.002279 | 0.002408 | 0.002291 |
| storage_ptr.test | RUN | 0.842634 | 2.568443 | 2.974294 | 0.002122 | 0.002322 | 0.002311 |
| stream_parser.test | RUN | 1.020253 | 4.626269 | 3.750733 | 0.120557 | 0.157379 | 0.108325 |
| string.test | RUN | 1.818756 | 10.951605 | 10.264085 | 0.003480 | 0.003151 | 0.003453 |
| string_view.test | RUN | 0.494488 | 1.443501 | 1.776624 | 0.002095 | 0.002012 | 0.002108 |
| value.test | RUN | 1.668071 | 11.316785 | 7.821204 | 0.004601 | 0.003660 | 0.004513 |
| value_from.test | RUN | 1.636045 | 7.093950 | 7.541294 | 0.002462 | 0.002438 | 0.002248 |
| value_stack.test | RUN | 0.804352 | 2.342167 | 2.748821 | 0.002310 | 0.002370 | 0.002244 |
| value_to.test | RUN | 3.625938 | 22.164115 | 19.024520 | 0.003718 | 0.003944 | 0.003229 |
| value_ref.test | RUN | 0.901206 | 3.264261 | 3.513399 | 0.002128 | 0.002280 | 0.002254 |
| utf8.test | RUN | 0.677309 | 2.128702 | 2.364690 | 0.002152 | 0.002234 | 0.002258 |
| visit.test | RUN | 0.929109 | 3.237132 | 3.195512 | 0.002083 | 0.002280 | 0.002328 |
| d2s_intrinsics_test.test | RUN | 0.672037 | 1.931456 | 2.246964 | 0.002188 | 0.002307 | 0.002258 |
| d2s_table_test.test | RUN | 0.679680 | 2.147909 | 2.397498 | 0.002158 | 0.002159 | 0.002021 |
| d2s_test.test | RUN | 0.727923 | 2.613123 | 2.735985 | 0.002174 | 0.002319 | 0.002328 |
| parse_into.test | RUN | 24.527188 | 184.320067 | 115.481718 | 0.003562 | 0.003512 | 0.003518 |
| limits.test | RUN | 2.748827 | 15.642035 | 12.347564 | 0.002570 | 0.002515 | 0.002534 |
| header_only.test | RUN | 1.814764 | 12.151156 | 8.119138 | 0.002024 | 0.001950 | 0.001876 |
| no_exceptions.test | RUN | 2.711372 | 14.205194 | 12.098541 | 0.002266 | 0.002124 | 0.002281 |
| intrusive_macros.test | RUN | 2.151977 | 13.144528 | 9.610017 | 0.002184 | 0.002142 | 0.002310 |
| _gdb-printers.test | RUN | 0.367061 | 1.012743 | 1.322437 | 0.232313 | 0.363710 | 0.258119 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.904× | 0.913×, 0.895× | 0.992× |
| clang | 1.102× | 1.098×, 1.106× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 8 | 0.002120s | 0.001924s | 0.002071s | native test oracle; output varies |
| basic_parser.test | 1 | 0.380054s | 0.270536s | 0.581361s | native test oracle; output varies |
| conversion.test | 10 | 0.001244s | 0.001221s | 0.001263s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001246s | 0.001224s | 0.001248s | byte equality observed |
| d2s_table_test.test | 10 | 0.001269s | 0.001267s | 0.001263s | byte equality observed |
| d2s_test.test | 10 | 0.001339s | 0.001322s | 0.001307s | byte equality observed |
| doc_background.test | 10 | 0.001299s | 0.001234s | 0.001262s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001315s | 0.001297s | 0.001328s | byte equality observed |
| doc_parsing.test | 10 | 0.001317s | 0.001307s | 0.001300s | byte equality observed |
| doc_quick_look.test | 10 | 0.001281s | 0.001291s | 0.001285s | byte equality observed |
| doc_serializing.test | 10 | 0.001267s | 0.001259s | 0.001249s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001279s | 0.001283s | 0.001278s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001278s | 0.001254s | 0.001247s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001315s | 0.001256s | 0.001258s | byte equality observed |
| double.test | 1 | 1.156459s | 1.095495s | 1.132986s | native test oracle; output varies |
| error.test | 10 | 0.001350s | 0.001318s | 0.001382s | byte equality observed |
| fwd.test | 10 | 0.001240s | 0.001218s | 0.001247s | byte equality observed |
| header_only.test | 10 | 0.001232s | 0.001240s | 0.001250s | byte equality observed |
| intrusive_macros.test | 10 | 0.001307s | 0.001308s | 0.001288s | byte equality observed |
| json.test | 10 | 0.001268s | 0.001273s | 0.001286s | byte equality observed |
| kind.test | 10 | 0.001300s | 0.001308s | 0.001292s | byte equality observed |
| limits.test | 10 | 0.001500s | 0.001482s | 0.001514s | byte equality observed |
| memory_resource.test | 10 | 0.001290s | 0.001295s | 0.001285s | byte equality observed |
| monotonic_resource.test | 10 | 0.001848s | 0.001720s | 0.001764s | native test oracle; output varies |
| natvis.test | 10 | 0.001312s | 0.001288s | 0.001293s | byte equality observed |
| no_exceptions.test | 10 | 0.001285s | 0.001273s | 0.001267s | byte equality observed |
| null_resource.test | 10 | 0.001324s | 0.001304s | 0.001307s | byte equality observed |
| object.test | 4 | 0.004926s | 0.004138s | 0.004872s | native test oracle; output varies |
| parse.test | 10 | 0.001821s | 0.001782s | 0.001817s | byte equality observed |
| parse_into.test | 6 | 0.002890s | 0.002825s | 0.002751s | native test oracle; output varies |
| parser.test | 10 | 0.001421s | 0.001412s | 0.001424s | byte equality observed |
| pilfer.test | 10 | 0.001246s | 0.001231s | 0.001263s | byte equality observed |
| pointer.test | 10 | 0.001482s | 0.001474s | 0.001470s | byte equality observed |
| result_for.test | 10 | 0.001250s | 0.001260s | 0.001226s | byte equality observed |
| serialize.test | 10 | 0.001305s | 0.001299s | 0.001281s | byte equality observed |
| serializer.test | 9 | 0.002060s | 0.002088s | 0.002083s | native test oracle; output varies |
| snippets.test | 10 | 0.001508s | 0.001468s | 0.001483s | byte equality observed |
| static_resource.test | 10 | 0.001362s | 0.001331s | 0.001318s | byte equality observed |
| storage_ptr.test | 10 | 0.001306s | 0.001319s | 0.001293s | byte equality observed |
| stream_parser.test | 1 | 0.064696s | 0.083395s | 0.058981s | native test oracle; output varies |
| string.test | 8 | 0.002121s | 0.001881s | 0.002101s | native test oracle; output varies |
| string_view.test | 10 | 0.001231s | 0.001255s | 0.001208s | byte equality observed |
| utf8.test | 10 | 0.001240s | 0.001260s | 0.001240s | byte equality observed |
| value.test | 7 | 0.002633s | 0.002412s | 0.002943s | byte equality observed |
| value_from.test | 10 | 0.001467s | 0.001450s | 0.001433s | byte equality observed |
| value_ref.test | 10 | 0.001328s | 0.001324s | 0.001310s | byte equality observed |
| value_stack.test | 10 | 0.001308s | 0.001337s | 0.001271s | byte equality observed |
| value_to.test | 8 | 0.002204s | 0.002212s | 0.002219s | native test oracle; output varies |
| visit.test | 10 | 0.001302s | 0.001281s | 0.001256s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
