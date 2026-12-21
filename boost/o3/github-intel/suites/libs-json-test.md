# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.783140 | 4.374773 | 3.570929 | 0.001948 | 0.001834 | 0.001886 |
| basic_parser.test | RUN | 5.958214 | 102.508437 | 59.446765 | 0.346693 | 0.181072 | 0.589329 |
| conversion.test | RUN | 0.530669 | 1.568879 | 1.754129 | 0.001222 | 0.001345 | 0.001083 |
| doc_background.test | RUN | 0.536150 | 1.560089 | 1.732412 | 0.001188 | 0.001218 | 0.001057 |
| doc_forward_conversion.test | RUN | 0.566806 | 1.843102 | 1.964715 | 0.001515 | 0.001278 | 0.001072 |
| doc_parsing.test | RUN | 0.556874 | 1.719665 | 1.784189 | 0.001338 | 0.001244 | 0.001149 |
| doc_quick_look.test | RUN | 0.740534 | 2.095110 | 2.434557 | 0.001264 | 0.001269 | 0.001190 |
| doc_serializing.test | RUN | 0.500021 | 1.524235 | 1.674794 | 0.001202 | 0.001169 | 0.001131 |
| doc_storage_ptr.test | RUN | 0.506029 | 1.577940 | 1.691569 | 0.001211 | 0.001212 | 0.001268 |
| doc_uses_allocator.test | RUN | 0.508467 | 1.531347 | 1.667120 | 0.001304 | 0.001368 | 0.001077 |
| doc_using_numbers.test | RUN | 0.572035 | 1.585356 | 1.838032 | 0.001298 | 0.001279 | 0.001223 |
| double.test | RUN | 0.612915 | 2.714576 | 2.167404 | 1.250937 | 1.180064 | 1.377621 |
| error.test | RUN | 0.427625 | 1.534033 | 1.415300 | 0.001446 | 0.001405 | 0.001259 |
| fwd.test | RUN | 0.496372 | 1.557347 | 1.602094 | 0.001274 | 0.001123 | 0.001150 |
| json.test | RUN | 0.506914 | 1.766025 | 1.878453 | 0.001156 | 0.001370 | 0.001069 |
| kind.test | RUN | 0.362999 | 1.374601 | 1.349898 | 0.001219 | 0.001482 | 0.001122 |
| memory_resource.test | RUN | 0.576106 | 1.855580 | 1.838931 | 0.001117 | 0.001388 | 0.001158 |
| monotonic_resource.test | RUN | 0.516117 | 1.743068 | 1.719458 | 0.001865 | 0.001716 | 0.001716 |
| natvis.test | RUN | 0.510116 | 1.602517 | 1.715690 | 0.001214 | 0.001229 | 0.001114 |
| null_resource.test | RUN | 0.415433 | 1.417268 | 1.407607 | 0.001360 | 0.001296 | 0.001315 |
| object.test | RUN | 0.914978 | 5.100246 | 4.085372 | 0.004732 | 0.004369 | 0.004945 |
| parse.test | RUN | 0.538348 | 2.525405 | 2.044841 | 0.001452 | 0.001647 | 0.001741 |
| parser.test | RUN | 0.539652 | 2.144153 | 1.913792 | 0.001331 | 0.001525 | 0.001174 |
| pilfer.test | RUN | 0.284395 | 0.963157 | 0.944115 | 0.001196 | 0.001363 | 0.001103 |
| pointer.test | RUN | 0.641178 | 2.913421 | 2.429799 | 0.001512 | 0.001468 | 0.001375 |
| result_for.test | RUN | 0.514461 | 1.717403 | 1.796981 | 0.001228 | 0.001283 | 0.001087 |
| serialize.test | RUN | 0.523863 | 1.785668 | 1.768276 | 0.001284 | 0.001391 | 0.001181 |
| serializer.test | RUN | 0.895239 | 5.170567 | 4.082712 | 0.002207 | 0.002213 | 0.002040 |
| snippets.test | RUN | 1.512975 | 7.660418 | 6.104350 | 0.001571 | 0.001668 | 0.001511 |
| static_resource.test | RUN | 0.503227 | 1.558323 | 1.673773 | 0.001235 | 0.001356 | 0.001374 |
| storage_ptr.test | RUN | 0.522366 | 1.719516 | 1.832131 | 0.001415 | 0.001360 | 0.001293 |
| stream_parser.test | RUN | 0.668502 | 3.236778 | 2.562714 | 0.074682 | 0.071001 | 0.066804 |
| string.test | RUN | 1.334511 | 8.152311 | 6.365617 | 0.002124 | 0.002103 | 0.001956 |
| string_view.test | RUN | 0.308485 | 1.042156 | 1.049725 | 0.001264 | 0.001492 | 0.001166 |
| value.test | RUN | 1.158681 | 8.270759 | 5.480731 | 0.002735 | 0.002711 | 0.003049 |
| value_from.test | RUN | 1.108879 | 5.332607 | 4.599232 | 0.001434 | 0.001516 | 0.001310 |
| value_stack.test | RUN | 0.504029 | 1.556719 | 1.655926 | 0.001424 | 0.001297 | 0.001249 |
| value_to.test | RUN | 2.756465 | 16.753224 | 12.003934 | 0.002423 | 0.002364 | 0.002288 |
| value_ref.test | RUN | 0.578735 | 2.279272 | 2.077539 | 0.001323 | 0.001264 | 0.001144 |
| utf8.test | RUN | 0.431151 | 1.461148 | 1.437911 | 0.001243 | 0.001215 | 0.001151 |
| visit.test | RUN | 0.579005 | 2.336436 | 2.009129 | 0.001342 | 0.001420 | 0.001289 |
| d2s_intrinsics_test.test | RUN | 0.410095 | 1.367904 | 1.405976 | 0.001267 | 0.001211 | 0.001259 |
| d2s_table_test.test | RUN | 0.432228 | 1.515789 | 1.459369 | 0.001234 | 0.001216 | 0.001256 |
| d2s_test.test | RUN | 0.461551 | 1.844184 | 1.678188 | 0.001262 | 0.001456 | 0.001246 |
| parse_into.test | RUN | 19.686414 | 134.364748 | 80.935013 | 0.002426 | 0.002392 | 0.002274 |
| limits.test | RUN | 1.933072 | 12.094582 | 7.829398 | 0.001401 | 0.001610 | 0.001316 |
| header_only.test | RUN | 1.329792 | 8.762861 | 5.858064 | 0.001274 | 0.001237 | 0.001084 |
| no_exceptions.test | RUN | 1.878367 | 10.094172 | 7.530730 | 0.001100 | 0.001592 | 0.001226 |
| intrusive_macros.test | RUN | 1.567956 | 9.759915 | 6.452906 | 0.001334 | 0.001278 | 0.001239 |
| _gdb-printers.test | RUN | 0.233417 | 0.660819 | 0.817344 | 0.145949 | 0.174649 | 0.163811 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.933× | 0.931×, 0.935× | 1.010× |
| clang | 1.184× | 1.187×, 1.181× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001359s | 0.001261s | 0.001343s | byte equality observed |
| basic_parser.test | 1 | 0.237846s | 0.188728s | 0.429372s | native test oracle; output varies |
| conversion.test | 10 | 0.000739s | 0.000746s | 0.000760s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000719s | 0.000737s | 0.000750s | byte equality observed |
| d2s_table_test.test | 10 | 0.000750s | 0.000762s | 0.000764s | byte equality observed |
| d2s_test.test | 10 | 0.000788s | 0.000781s | 0.000778s | byte equality observed |
| doc_background.test | 10 | 0.000761s | 0.000749s | 0.000736s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000772s | 0.000768s | 0.000758s | byte equality observed |
| doc_parsing.test | 10 | 0.000769s | 0.000768s | 0.000774s | byte equality observed |
| doc_quick_look.test | 10 | 0.000745s | 0.000760s | 0.000745s | byte equality observed |
| doc_serializing.test | 10 | 0.000746s | 0.000748s | 0.000715s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000748s | 0.000769s | 0.000747s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000748s | 0.000740s | 0.000725s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000771s | 0.000742s | 0.000723s | byte equality observed |
| double.test | 1 | 0.836978s | 0.813293s | 0.862127s | native test oracle; output varies |
| error.test | 10 | 0.000775s | 0.000834s | 0.000797s | byte equality observed |
| fwd.test | 10 | 0.000722s | 0.000755s | 0.000731s | byte equality observed |
| header_only.test | 10 | 0.000727s | 0.000752s | 0.000721s | byte equality observed |
| intrusive_macros.test | 10 | 0.000751s | 0.000779s | 0.000762s | byte equality observed |
| json.test | 10 | 0.000753s | 0.000756s | 0.000755s | byte equality observed |
| kind.test | 10 | 0.000766s | 0.000784s | 0.000764s | byte equality observed |
| limits.test | 10 | 0.000907s | 0.000914s | 0.000899s | byte equality observed |
| memory_resource.test | 10 | 0.000774s | 0.000784s | 0.000760s | byte equality observed |
| monotonic_resource.test | 10 | 0.001148s | 0.001144s | 0.001126s | byte equality observed |
| natvis.test | 10 | 0.000771s | 0.000792s | 0.000778s | byte equality observed |
| no_exceptions.test | 10 | 0.000749s | 0.000785s | 0.000742s | byte equality observed |
| null_resource.test | 10 | 0.000786s | 0.000812s | 0.000779s | byte equality observed |
| object.test | 6 | 0.003328s | 0.002835s | 0.003284s | native test oracle; output varies |
| parse.test | 10 | 0.001081s | 0.001105s | 0.001066s | byte equality observed |
| parse_into.test | 8 | 0.001834s | 0.001818s | 0.001709s | native test oracle; output varies |
| parser.test | 10 | 0.000854s | 0.000865s | 0.000844s | byte equality observed |
| pilfer.test | 10 | 0.000740s | 0.000748s | 0.000736s | byte equality observed |
| pointer.test | 10 | 0.000899s | 0.000910s | 0.000901s | byte equality observed |
| result_for.test | 10 | 0.000757s | 0.000758s | 0.000755s | byte equality observed |
| serialize.test | 10 | 0.000779s | 0.000799s | 0.000766s | byte equality observed |
| serializer.test | 10 | 0.001343s | 0.001386s | 0.001335s | byte equality observed |
| snippets.test | 10 | 0.000902s | 0.000901s | 0.000892s | byte equality observed |
| static_resource.test | 10 | 0.000811s | 0.000816s | 0.000801s | byte equality observed |
| storage_ptr.test | 10 | 0.000774s | 0.000793s | 0.000774s | byte equality observed |
| stream_parser.test | 1 | 0.043372s | 0.040380s | 0.042939s | native test oracle; output varies |
| string.test | 10 | 0.001318s | 0.001152s | 0.001322s | byte equality observed |
| string_view.test | 10 | 0.000744s | 0.000755s | 0.000752s | byte equality observed |
| utf8.test | 10 | 0.000751s | 0.000755s | 0.000741s | byte equality observed |
| value.test | 9 | 0.001682s | 0.001588s | 0.001948s | native test oracle; output varies |
| value_from.test | 10 | 0.000887s | 0.000885s | 0.000881s | byte equality observed |
| value_ref.test | 10 | 0.000789s | 0.000792s | 0.000795s | byte equality observed |
| value_stack.test | 10 | 0.000777s | 0.000782s | 0.000779s | byte equality observed |
| value_to.test | 10 | 0.001394s | 0.001424s | 0.001408s | byte equality observed |
| visit.test | 10 | 0.000773s | 0.000780s | 0.000782s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
