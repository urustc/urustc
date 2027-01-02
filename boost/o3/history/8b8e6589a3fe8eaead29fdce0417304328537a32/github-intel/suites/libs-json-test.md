# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.796370 | 4.378501 | 3.660685 | 0.002089 | 0.002006 | 0.001947 |
| basic_parser.test | RUN | 5.495849 | 107.270813 | 59.925065 | 0.348112 | 0.182093 | 0.592809 |
| conversion.test | RUN | 0.512768 | 1.593017 | 1.802655 | 0.001252 | 0.001380 | 0.001141 |
| doc_background.test | RUN | 0.530564 | 1.612284 | 1.764556 | 0.001426 | 0.001348 | 0.001185 |
| doc_forward_conversion.test | RUN | 0.575157 | 1.887277 | 1.986575 | 0.001543 | 0.001421 | 0.001253 |
| doc_parsing.test | RUN | 0.560286 | 1.756213 | 1.820271 | 0.001318 | 0.001251 | 0.001251 |
| doc_quick_look.test | RUN | 0.757111 | 2.092620 | 2.502161 | 0.001255 | 0.001247 | 0.001219 |
| doc_serializing.test | RUN | 0.496862 | 1.535063 | 1.705020 | 0.001263 | 0.001358 | 0.001328 |
| doc_storage_ptr.test | RUN | 0.508078 | 1.621650 | 1.725695 | 0.001307 | 0.001398 | 0.001318 |
| doc_uses_allocator.test | RUN | 0.526728 | 1.552974 | 1.727762 | 0.001481 | 0.001446 | 0.001252 |
| doc_using_numbers.test | RUN | 0.560872 | 1.614811 | 1.870420 | 0.001247 | 0.001311 | 0.001305 |
| double.test | RUN | 0.613502 | 2.757811 | 2.221749 | 1.275771 | 1.215519 | 1.297817 |
| error.test | RUN | 0.436601 | 1.546961 | 1.430900 | 0.001283 | 0.001457 | 0.001273 |
| fwd.test | RUN | 0.498605 | 1.555866 | 1.647471 | 0.001317 | 0.001496 | 0.001317 |
| json.test | RUN | 0.536089 | 1.734636 | 1.947566 | 0.001230 | 0.001267 | 0.001304 |
| kind.test | RUN | 0.417638 | 1.387390 | 1.378662 | 0.001183 | 0.001356 | 0.001337 |
| memory_resource.test | RUN | 0.548382 | 1.882625 | 1.906149 | 0.001395 | 0.001569 | 0.001252 |
| monotonic_resource.test | RUN | 0.502495 | 1.761360 | 1.754925 | 0.001889 | 0.002023 | 0.001806 |
| natvis.test | RUN | 0.492536 | 1.667443 | 1.766151 | 0.001076 | 0.001253 | 0.001274 |
| null_resource.test | RUN | 0.393791 | 1.446622 | 1.425403 | 0.001398 | 0.001323 | 0.001424 |
| object.test | RUN | 0.911439 | 5.186019 | 4.215138 | 0.005430 | 0.004750 | 0.005266 |
| parse.test | RUN | 0.559402 | 2.580465 | 2.113748 | 0.001881 | 0.001948 | 0.001759 |
| parser.test | RUN | 0.535937 | 2.206665 | 1.965865 | 0.001549 | 0.001834 | 0.001640 |
| pilfer.test | RUN | 0.278692 | 0.970056 | 0.958746 | 0.001303 | 0.001141 | 0.001343 |
| pointer.test | RUN | 0.628012 | 2.992251 | 2.519861 | 0.001503 | 0.001666 | 0.001708 |
| result_for.test | RUN | 0.507199 | 1.762982 | 1.855210 | 0.001277 | 0.001462 | 0.001349 |
| serialize.test | RUN | 0.519683 | 1.840292 | 1.799007 | 0.001298 | 0.001624 | 0.001361 |
| serializer.test | RUN | 0.863509 | 5.318680 | 4.129669 | 0.002302 | 0.002347 | 0.002086 |
| snippets.test | RUN | 1.467803 | 7.614103 | 6.207546 | 0.001453 | 0.001624 | 0.001454 |
| static_resource.test | RUN | 0.506488 | 1.602066 | 1.667026 | 0.001471 | 0.001442 | 0.001332 |
| storage_ptr.test | RUN | 0.533158 | 1.763636 | 1.853318 | 0.001306 | 0.001392 | 0.001330 |
| stream_parser.test | RUN | 0.670993 | 3.358428 | 2.632865 | 0.082013 | 0.062227 | 0.066688 |
| string.test | RUN | 1.238640 | 8.707117 | 6.333310 | 0.002072 | 0.002160 | 0.002119 |
| string_view.test | RUN | 0.303799 | 1.061421 | 1.053819 | 0.001317 | 0.001425 | 0.001154 |
| value.test | RUN | 1.140634 | 8.662585 | 5.504001 | 0.002818 | 0.002628 | 0.003046 |
| value_from.test | RUN | 1.084591 | 5.395162 | 4.674245 | 0.001374 | 0.001581 | 0.001330 |
| value_stack.test | RUN | 0.497557 | 1.584594 | 1.640017 | 0.001426 | 0.001440 | 0.001104 |
| value_to.test | RUN | 2.621549 | 17.093902 | 11.998150 | 0.002289 | 0.002549 | 0.002226 |
| value_ref.test | RUN | 0.576394 | 2.312992 | 2.111066 | 0.001289 | 0.001706 | 0.001331 |
| utf8.test | RUN | 0.418786 | 1.509367 | 1.409188 | 0.001084 | 0.001498 | 0.001109 |
| visit.test | RUN | 0.569224 | 2.430729 | 1.991656 | 0.001354 | 0.001446 | 0.001145 |
| d2s_intrinsics_test.test | RUN | 0.416013 | 1.405224 | 1.383187 | 0.001267 | 0.001398 | 0.001394 |
| d2s_table_test.test | RUN | 0.427577 | 1.544752 | 1.427992 | 0.001333 | 0.001360 | 0.001250 |
| d2s_test.test | RUN | 0.456949 | 1.872716 | 1.695162 | 0.001366 | 0.001584 | 0.001193 |
| parse_into.test | RUN | 18.451479 | 136.329890 | 79.980804 | 0.002347 | 0.002334 | 0.001955 |
| limits.test | RUN | 1.866099 | 12.444200 | 8.022573 | 0.001727 | 0.001819 | 0.001370 |
| header_only.test | RUN | 1.284879 | 9.008913 | 5.881793 | 0.001234 | 0.001458 | 0.001079 |
| no_exceptions.test | RUN | 1.723741 | 10.323681 | 7.569948 | 0.001276 | 0.001475 | 0.001217 |
| intrusive_macros.test | RUN | 1.492845 | 10.007520 | 6.467896 | 0.001285 | 0.001514 | 0.001145 |
| _gdb-printers.test | RUN | 0.226104 | 0.680622 | 0.813222 | 0.148002 | 0.257501 | 0.166726 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.910× | 0.909×, 0.912× | 1.002× |
| clang | 1.143× | 1.122×, 1.165× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.001382s | 0.001200s | 0.001325s | byte equality observed |
| basic_parser.test | 1 | 0.240876s | 0.190925s | 0.430168s | native test oracle; output varies |
| conversion.test | 10 | 0.000739s | 0.000714s | 0.000728s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000735s | 0.000712s | 0.000729s | byte equality observed |
| d2s_table_test.test | 10 | 0.000748s | 0.000737s | 0.000739s | byte equality observed |
| d2s_test.test | 10 | 0.000781s | 0.000769s | 0.000771s | byte equality observed |
| doc_background.test | 10 | 0.000743s | 0.000726s | 0.000719s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000756s | 0.000759s | 0.000768s | byte equality observed |
| doc_parsing.test | 10 | 0.000767s | 0.000762s | 0.000768s | byte equality observed |
| doc_quick_look.test | 10 | 0.000757s | 0.000737s | 0.000747s | byte equality observed |
| doc_serializing.test | 10 | 0.000743s | 0.000718s | 0.000744s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000744s | 0.000740s | 0.000760s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000743s | 0.000712s | 0.000739s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000744s | 0.000717s | 0.000732s | byte equality observed |
| double.test | 1 | 0.863348s | 0.810604s | 0.864884s | native test oracle; output varies |
| error.test | 10 | 0.000812s | 0.000808s | 0.000844s | byte equality observed |
| fwd.test | 10 | 0.000733s | 0.000744s | 0.000743s | byte equality observed |
| header_only.test | 10 | 0.000721s | 0.000729s | 0.000728s | byte equality observed |
| intrusive_macros.test | 10 | 0.000756s | 0.000767s | 0.000757s | byte equality observed |
| json.test | 10 | 0.000756s | 0.000740s | 0.000765s | byte equality observed |
| kind.test | 10 | 0.000774s | 0.000780s | 0.000760s | byte equality observed |
| limits.test | 10 | 0.000911s | 0.000890s | 0.000899s | byte equality observed |
| memory_resource.test | 10 | 0.000769s | 0.000766s | 0.000780s | byte equality observed |
| monotonic_resource.test | 10 | 0.001145s | 0.001141s | 0.001132s | byte equality observed |
| natvis.test | 10 | 0.000780s | 0.000785s | 0.000774s | byte equality observed |
| no_exceptions.test | 10 | 0.000768s | 0.000777s | 0.000769s | byte equality observed |
| null_resource.test | 10 | 0.000790s | 0.000789s | 0.000787s | byte equality observed |
| object.test | 4 | 0.003483s | 0.002808s | 0.003348s | native test oracle; output varies |
| parse.test | 10 | 0.001081s | 0.001075s | 0.001081s | byte equality observed |
| parse_into.test | 8 | 0.001833s | 0.001763s | 0.001706s | native test oracle; output varies |
| parser.test | 10 | 0.000849s | 0.000848s | 0.000864s | byte equality observed |
| pilfer.test | 10 | 0.000749s | 0.000739s | 0.000739s | byte equality observed |
| pointer.test | 10 | 0.000906s | 0.000889s | 0.000892s | byte equality observed |
| result_for.test | 10 | 0.000754s | 0.000745s | 0.000744s | byte equality observed |
| serialize.test | 10 | 0.000783s | 0.000784s | 0.000792s | byte equality observed |
| serializer.test | 10 | 0.001341s | 0.001350s | 0.001347s | byte equality observed |
| snippets.test | 10 | 0.000892s | 0.000885s | 0.000894s | byte equality observed |
| static_resource.test | 10 | 0.000812s | 0.000794s | 0.000793s | byte equality observed |
| storage_ptr.test | 10 | 0.000782s | 0.000798s | 0.000770s | byte equality observed |
| stream_parser.test | 1 | 0.044591s | 0.040097s | 0.043050s | native test oracle; output varies |
| string.test | 10 | 0.001326s | 0.001139s | 0.001326s | byte equality observed |
| string_view.test | 10 | 0.000746s | 0.000741s | 0.000740s | byte equality observed |
| utf8.test | 10 | 0.000746s | 0.000724s | 0.000745s | byte equality observed |
| value.test | 10 | 0.001673s | 0.001573s | 0.001968s | native test oracle; output varies |
| value_from.test | 10 | 0.000880s | 0.000868s | 0.000892s | byte equality observed |
| value_ref.test | 10 | 0.000792s | 0.000788s | 0.000789s | byte equality observed |
| value_stack.test | 10 | 0.000773s | 0.000776s | 0.000778s | byte equality observed |
| value_to.test | 10 | 0.001402s | 0.001429s | 0.001414s | native test oracle; output varies |
| visit.test | 10 | 0.000763s | 0.000764s | 0.000751s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
