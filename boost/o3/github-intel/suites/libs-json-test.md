# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.774092 | 4.422027 | 3.650555 | 0.002071 | 0.002198 | 0.002104 |
| basic_parser.test | RUN | 4.737535 | 110.169280 | 60.126949 | 0.406925 | 0.180952 | 0.590114 |
| conversion.test | RUN | 0.512950 | 1.625467 | 1.780369 | 0.001437 | 0.001261 | 0.001301 |
| doc_background.test | RUN | 0.527232 | 1.632509 | 1.777341 | 0.001576 | 0.001359 | 0.001089 |
| doc_forward_conversion.test | RUN | 0.564006 | 1.906179 | 2.000902 | 0.001368 | 0.001443 | 0.001035 |
| doc_parsing.test | RUN | 0.579049 | 1.776164 | 1.856192 | 0.001413 | 0.001254 | 0.001114 |
| doc_quick_look.test | RUN | 0.731449 | 2.097661 | 2.448972 | 0.001276 | 0.001425 | 0.001269 |
| doc_serializing.test | RUN | 0.515885 | 1.550809 | 1.681298 | 0.001341 | 0.001159 | 0.001218 |
| doc_storage_ptr.test | RUN | 0.508585 | 1.628285 | 1.695094 | 0.001401 | 0.001525 | 0.001262 |
| doc_uses_allocator.test | RUN | 0.517889 | 1.565145 | 1.706871 | 0.001411 | 0.001401 | 0.001314 |
| doc_using_numbers.test | RUN | 0.573851 | 1.622704 | 1.852185 | 0.001398 | 0.001454 | 0.001173 |
| double.test | RUN | 0.598765 | 2.754803 | 2.172806 | 1.240299 | 1.120525 | 1.285835 |
| error.test | RUN | 0.436448 | 1.561310 | 1.433144 | 0.001204 | 0.001370 | 0.001248 |
| fwd.test | RUN | 0.483499 | 1.596455 | 1.802098 | 0.001283 | 0.001573 | 0.001305 |
| json.test | RUN | 0.504027 | 1.854812 | 1.946932 | 0.001162 | 0.001516 | 0.001151 |
| kind.test | RUN | 0.373800 | 1.432458 | 1.352738 | 0.001258 | 0.001487 | 0.001269 |
| memory_resource.test | RUN | 0.521220 | 1.824112 | 1.884251 | 0.001271 | 0.001496 | 0.001181 |
| monotonic_resource.test | RUN | 0.486186 | 1.752660 | 1.740325 | 0.001865 | 0.001862 | 0.001698 |
| natvis.test | RUN | 0.514733 | 1.692297 | 1.717150 | 0.001287 | 0.001435 | 0.001218 |
| null_resource.test | RUN | 0.428410 | 1.374096 | 1.424050 | 0.001292 | 0.001508 | 0.001308 |
| object.test | RUN | 0.904195 | 5.174660 | 4.118945 | 0.005328 | 0.004487 | 0.004960 |
| parse.test | RUN | 0.564764 | 2.591238 | 2.073305 | 0.001768 | 0.001969 | 0.001654 |
| parser.test | RUN | 0.547395 | 2.198309 | 1.930970 | 0.001573 | 0.001478 | 0.001314 |
| pilfer.test | RUN | 0.285510 | 0.982669 | 0.949813 | 0.001238 | 0.001381 | 0.001134 |
| pointer.test | RUN | 0.640920 | 2.994275 | 2.466755 | 0.001779 | 0.001730 | 0.001421 |
| result_for.test | RUN | 0.525378 | 1.757641 | 1.808633 | 0.001410 | 0.001256 | 0.001169 |
| serialize.test | RUN | 0.530943 | 1.823149 | 1.762143 | 0.001354 | 0.001372 | 0.001229 |
| serializer.test | RUN | 0.877020 | 5.242476 | 4.201346 | 0.002139 | 0.002270 | 0.001859 |
| snippets.test | RUN | 1.377990 | 7.655329 | 5.877929 | 0.001579 | 0.001844 | 0.001558 |
| static_resource.test | RUN | 0.506949 | 1.595849 | 1.752669 | 0.001357 | 0.001555 | 0.001390 |
| storage_ptr.test | RUN | 0.530557 | 1.754997 | 1.821797 | 0.001402 | 0.001561 | 0.001278 |
| stream_parser.test | RUN | 0.647909 | 3.284286 | 2.640403 | 0.073157 | 0.070162 | 0.065195 |
| string.test | RUN | 1.232121 | 8.345711 | 6.558523 | 0.002278 | 0.002320 | 0.002074 |
| string_view.test | RUN | 0.313194 | 1.168912 | 0.994957 | 0.001250 | 0.001320 | 0.001274 |
| value.test | RUN | 1.128061 | 8.564610 | 5.439420 | 0.002754 | 0.002656 | 0.003168 |
| value_from.test | RUN | 1.073869 | 5.702554 | 4.662016 | 0.001500 | 0.001600 | 0.001708 |
| value_stack.test | RUN | 0.499665 | 1.635786 | 1.708302 | 0.001336 | 0.001566 | 0.001231 |
| value_to.test | RUN | 2.503366 | 17.580256 | 12.266906 | 0.002353 | 0.002671 | 0.002394 |
| value_ref.test | RUN | 0.569562 | 2.346949 | 2.068007 | 0.001352 | 0.001496 | 0.001321 |
| utf8.test | RUN | 0.431492 | 1.517191 | 1.465162 | 0.001300 | 0.001379 | 0.001189 |
| visit.test | RUN | 0.575296 | 2.413048 | 1.996126 | 0.001231 | 0.001543 | 0.001207 |
| d2s_intrinsics_test.test | RUN | 0.421365 | 1.406206 | 1.377393 | 0.001245 | 0.001601 | 0.001206 |
| d2s_table_test.test | RUN | 0.427939 | 1.583199 | 1.472459 | 0.001183 | 0.001521 | 0.001190 |
| d2s_test.test | RUN | 0.457356 | 1.914721 | 1.686700 | 0.001461 | 0.001487 | 0.001275 |
| parse_into.test | RUN | 16.682341 | 138.227638 | 81.680762 | 0.002708 | 0.002376 | 0.002291 |
| limits.test | RUN | 1.855830 | 12.087194 | 7.777238 | 0.001558 | 0.001868 | 0.001684 |
| header_only.test | RUN | 1.263710 | 9.544862 | 5.972730 | 0.001181 | 0.001416 | 0.001117 |
| no_exceptions.test | RUN | 1.735832 | 10.187028 | 7.676139 | 0.001274 | 0.001268 | 0.001258 |
| intrusive_macros.test | RUN | 1.478172 | 10.034623 | 6.780203 | 0.001186 | 0.001531 | 0.001369 |
| _gdb-printers.test | RUN | 0.229484 | 0.681310 | 0.834323 | 0.149307 | 0.254515 | 0.169455 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.905× | 0.901×, 0.908× | 1.013× |
| clang | 1.146× | 1.150×, 1.142× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001363s | 0.001215s | 0.001344s | byte equality observed |
| basic_parser.test | 1 | 0.286350s | 0.190242s | 0.430320s | native test oracle; output varies |
| conversion.test | 10 | 0.000727s | 0.000714s | 0.000726s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000726s | 0.000719s | 0.000733s | byte equality observed |
| d2s_table_test.test | 10 | 0.000748s | 0.000734s | 0.000741s | byte equality observed |
| d2s_test.test | 10 | 0.000776s | 0.000779s | 0.000763s | byte equality observed |
| doc_background.test | 10 | 0.000751s | 0.000728s | 0.000719s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000772s | 0.000751s | 0.000753s | byte equality observed |
| doc_parsing.test | 10 | 0.000776s | 0.000756s | 0.000761s | byte equality observed |
| doc_quick_look.test | 10 | 0.000755s | 0.000735s | 0.000746s | byte equality observed |
| doc_serializing.test | 10 | 0.000750s | 0.000717s | 0.000737s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000747s | 0.000747s | 0.000742s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000750s | 0.000723s | 0.000733s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000751s | 0.000716s | 0.000749s | byte equality observed |
| double.test | 1 | 0.827338s | 0.810120s | 0.862092s | native test oracle; output varies |
| error.test | 10 | 0.000842s | 0.000777s | 0.000852s | byte equality observed |
| fwd.test | 10 | 0.000746s | 0.000728s | 0.000755s | byte equality observed |
| header_only.test | 10 | 0.000730s | 0.000722s | 0.000753s | byte equality observed |
| intrusive_macros.test | 10 | 0.000767s | 0.000758s | 0.000765s | byte equality observed |
| json.test | 10 | 0.000756s | 0.000743s | 0.000743s | byte equality observed |
| kind.test | 10 | 0.000779s | 0.000775s | 0.000771s | byte equality observed |
| limits.test | 10 | 0.000920s | 0.000897s | 0.000900s | byte equality observed |
| memory_resource.test | 10 | 0.000772s | 0.000762s | 0.000769s | byte equality observed |
| monotonic_resource.test | 10 | 0.001144s | 0.001132s | 0.001126s | byte equality observed |
| natvis.test | 10 | 0.000776s | 0.000780s | 0.000774s | byte equality observed |
| no_exceptions.test | 10 | 0.000754s | 0.000750s | 0.000761s | byte equality observed |
| null_resource.test | 10 | 0.000783s | 0.000770s | 0.000781s | byte equality observed |
| object.test | 6 | 0.003342s | 0.002796s | 0.003293s | native test oracle; output varies |
| parse.test | 10 | 0.001077s | 0.001083s | 0.001081s | byte equality observed |
| parse_into.test | 8 | 0.001854s | 0.001776s | 0.001678s | native test oracle; output varies |
| parser.test | 10 | 0.000865s | 0.000837s | 0.000852s | byte equality observed |
| pilfer.test | 10 | 0.000731s | 0.000731s | 0.000738s | byte equality observed |
| pointer.test | 10 | 0.000896s | 0.000889s | 0.000898s | byte equality observed |
| result_for.test | 10 | 0.000749s | 0.000729s | 0.000745s | byte equality observed |
| serialize.test | 10 | 0.000777s | 0.000777s | 0.000772s | byte equality observed |
| serializer.test | 10 | 0.001341s | 0.001352s | 0.001344s | byte equality observed |
| snippets.test | 10 | 0.000909s | 0.000888s | 0.000894s | byte equality observed |
| static_resource.test | 10 | 0.000806s | 0.000800s | 0.000799s | byte equality observed |
| storage_ptr.test | 10 | 0.000791s | 0.000796s | 0.000788s | byte equality observed |
| stream_parser.test | 1 | 0.042720s | 0.040314s | 0.043035s | native test oracle; output varies |
| string.test | 10 | 0.001326s | 0.001138s | 0.001318s | byte equality observed |
| string_view.test | 10 | 0.000752s | 0.000747s | 0.000743s | byte equality observed |
| utf8.test | 10 | 0.000754s | 0.000743s | 0.000756s | byte equality observed |
| value.test | 10 | 0.001682s | 0.001572s | 0.001962s | native test oracle; output varies |
| value_from.test | 10 | 0.000883s | 0.000872s | 0.000879s | byte equality observed |
| value_ref.test | 10 | 0.000785s | 0.000785s | 0.000794s | byte equality observed |
| value_stack.test | 10 | 0.000783s | 0.000771s | 0.000769s | byte equality observed |
| value_to.test | 10 | 0.001417s | 0.001415s | 0.001419s | byte equality observed |
| visit.test | 10 | 0.000772s | 0.000780s | 0.000770s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
