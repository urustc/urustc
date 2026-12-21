# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.803151 | 4.392426 | 3.640147 | 0.001946 | 0.001883 | 0.001622 |
| basic_parser.test | RUN | 5.924938 | 105.530344 | 61.046648 | 0.348549 | 0.180892 | 0.499499 |
| conversion.test | RUN | 0.520286 | 1.571688 | 1.777047 | 0.001165 | 0.001299 | 0.001179 |
| doc_background.test | RUN | 0.528803 | 1.594905 | 1.743053 | 0.001173 | 0.001308 | 0.001058 |
| doc_forward_conversion.test | RUN | 0.551339 | 1.866565 | 1.954771 | 0.001305 | 0.001376 | 0.001049 |
| doc_parsing.test | RUN | 0.576532 | 1.740963 | 1.811658 | 0.001257 | 0.001341 | 0.001103 |
| doc_quick_look.test | RUN | 0.752909 | 2.094966 | 2.471135 | 0.001215 | 0.001340 | 0.001046 |
| doc_serializing.test | RUN | 0.490477 | 1.529043 | 1.654135 | 0.001250 | 0.001225 | 0.001165 |
| doc_storage_ptr.test | RUN | 0.503471 | 1.602236 | 1.716818 | 0.001308 | 0.001157 | 0.001387 |
| doc_uses_allocator.test | RUN | 0.511629 | 1.561634 | 1.680973 | 0.001192 | 0.001166 | 0.001119 |
| doc_using_numbers.test | RUN | 0.571853 | 1.615988 | 1.873476 | 0.001333 | 0.001182 | 0.001291 |
| double.test | RUN | 0.609959 | 2.740677 | 2.178180 | 1.257723 | 1.220429 | 1.320037 |
| error.test | RUN | 0.419410 | 1.577735 | 1.428520 | 0.001276 | 0.001518 | 0.001124 |
| fwd.test | RUN | 0.490844 | 1.517505 | 1.611990 | 0.001408 | 0.001199 | 0.001112 |
| json.test | RUN | 0.501009 | 1.723629 | 1.953296 | 0.001117 | 0.001241 | 0.001169 |
| kind.test | RUN | 0.365313 | 1.431312 | 1.337806 | 0.001216 | 0.001325 | 0.001238 |
| memory_resource.test | RUN | 0.571314 | 1.854104 | 1.920078 | 0.001296 | 0.001271 | 0.001221 |
| monotonic_resource.test | RUN | 0.512960 | 1.759531 | 1.740245 | 0.001920 | 0.001767 | 0.001683 |
| natvis.test | RUN | 0.503125 | 1.649963 | 1.768426 | 0.001262 | 0.001304 | 0.001205 |
| null_resource.test | RUN | 0.422797 | 1.430552 | 1.392472 | 0.001101 | 0.001338 | 0.001297 |
| object.test | RUN | 0.936086 | 5.164878 | 4.344881 | 0.005110 | 0.004377 | 0.005010 |
| parse.test | RUN | 0.544109 | 2.570771 | 1.997436 | 0.001821 | 0.001881 | 0.001710 |
| parser.test | RUN | 0.531076 | 2.181443 | 1.878696 | 0.001387 | 0.001569 | 0.001213 |
| pilfer.test | RUN | 0.282786 | 0.980811 | 0.902244 | 0.001171 | 0.001246 | 0.001182 |
| pointer.test | RUN | 0.646123 | 2.943312 | 2.473876 | 0.001591 | 0.001694 | 0.001482 |
| result_for.test | RUN | 0.510575 | 1.747293 | 1.811782 | 0.001223 | 0.001221 | 0.001181 |
| serialize.test | RUN | 0.521509 | 1.816785 | 1.795606 | 0.001344 | 0.001354 | 0.001417 |
| serializer.test | RUN | 0.901026 | 5.269208 | 4.197047 | 0.002005 | 0.002300 | 0.001956 |
| snippets.test | RUN | 1.502375 | 7.478859 | 5.934672 | 0.001488 | 0.001337 | 0.001425 |
| static_resource.test | RUN | 0.504168 | 1.659609 | 1.725662 | 0.001274 | 0.001345 | 0.001322 |
| storage_ptr.test | RUN | 0.524840 | 1.726255 | 1.810537 | 0.001260 | 0.001527 | 0.001299 |
| stream_parser.test | RUN | 0.668873 | 3.345734 | 2.648699 | 0.076516 | 0.073014 | 0.066226 |
| string.test | RUN | 1.335400 | 8.373328 | 6.540392 | 0.002228 | 0.001951 | 0.002097 |
| string_view.test | RUN | 0.298615 | 1.034891 | 1.002442 | 0.001242 | 0.001339 | 0.001190 |
| value.test | RUN | 1.165627 | 8.407567 | 5.393754 | 0.002636 | 0.002520 | 0.003138 |
| value_from.test | RUN | 1.110545 | 5.369165 | 4.684555 | 0.001246 | 0.001458 | 0.001289 |
| value_stack.test | RUN | 0.505013 | 1.529688 | 1.689843 | 0.001397 | 0.001197 | 0.001374 |
| value_to.test | RUN | 2.730895 | 17.196463 | 12.211776 | 0.002308 | 0.002546 | 0.002194 |
| value_ref.test | RUN | 0.584343 | 2.313164 | 2.140052 | 0.001258 | 0.001440 | 0.001340 |
| utf8.test | RUN | 0.426193 | 1.491069 | 1.464721 | 0.001256 | 0.001237 | 0.001357 |
| visit.test | RUN | 0.577191 | 2.374900 | 2.061360 | 0.001272 | 0.001378 | 0.001309 |
| d2s_intrinsics_test.test | RUN | 0.421747 | 1.387033 | 1.414572 | 0.001315 | 0.001222 | 0.001160 |
| d2s_table_test.test | RUN | 0.423112 | 1.540594 | 1.451599 | 0.001236 | 0.001422 | 0.001350 |
| d2s_test.test | RUN | 0.462395 | 1.875731 | 1.738085 | 0.001451 | 0.001291 | 0.001390 |
| parse_into.test | RUN | 19.659085 | 136.256272 | 81.084583 | 0.002209 | 0.002180 | 0.001849 |
| limits.test | RUN | 1.947666 | 12.199283 | 7.981525 | 0.001433 | 0.001480 | 0.001614 |
| header_only.test | RUN | 1.331638 | 8.827083 | 5.935512 | 0.001165 | 0.001270 | 0.001207 |
| no_exceptions.test | RUN | 1.873752 | 10.072585 | 7.588240 | 0.001071 | 0.001387 | 0.001189 |
| intrusive_macros.test | RUN | 1.566050 | 9.971921 | 6.783881 | 0.001236 | 0.001406 | 0.001278 |
| _gdb-printers.test | RUN | 0.231872 | 0.668207 | 0.826167 | 0.147564 | 0.180400 | 0.168853 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.928× | 0.928×, 0.928× | 1.001× |
| clang | 1.182× | 1.177×, 1.186× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001369s | 0.001213s | 0.001345s | byte equality observed |
| basic_parser.test | 1 | 0.239496s | 0.190173s | 0.430966s | native test oracle; output varies |
| conversion.test | 10 | 0.000725s | 0.000730s | 0.000742s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000729s | 0.000750s | 0.000749s | byte equality observed |
| d2s_table_test.test | 10 | 0.000758s | 0.000758s | 0.000770s | byte equality observed |
| d2s_test.test | 10 | 0.000792s | 0.000781s | 0.000784s | byte equality observed |
| doc_background.test | 10 | 0.000746s | 0.000738s | 0.000733s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000772s | 0.000777s | 0.000789s | byte equality observed |
| doc_parsing.test | 10 | 0.000790s | 0.000790s | 0.000765s | byte equality observed |
| doc_quick_look.test | 10 | 0.000765s | 0.000751s | 0.000749s | byte equality observed |
| doc_serializing.test | 10 | 0.000765s | 0.000746s | 0.000727s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000747s | 0.000751s | 0.000754s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000752s | 0.000727s | 0.000746s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000751s | 0.000741s | 0.000737s | byte equality observed |
| double.test | 1 | 0.844576s | 0.813718s | 0.868273s | native test oracle; output varies |
| error.test | 10 | 0.000791s | 0.000784s | 0.000812s | byte equality observed |
| fwd.test | 10 | 0.000755s | 0.000742s | 0.000752s | byte equality observed |
| header_only.test | 10 | 0.000749s | 0.000740s | 0.000731s | byte equality observed |
| intrusive_macros.test | 10 | 0.000775s | 0.000759s | 0.000761s | byte equality observed |
| json.test | 10 | 0.000763s | 0.000772s | 0.000765s | byte equality observed |
| kind.test | 10 | 0.000784s | 0.000781s | 0.000763s | byte equality observed |
| limits.test | 10 | 0.000921s | 0.000906s | 0.000907s | byte equality observed |
| memory_resource.test | 10 | 0.000770s | 0.000777s | 0.000768s | byte equality observed |
| monotonic_resource.test | 10 | 0.001169s | 0.001141s | 0.001117s | byte equality observed |
| natvis.test | 10 | 0.000779s | 0.000790s | 0.000770s | byte equality observed |
| no_exceptions.test | 10 | 0.000773s | 0.000769s | 0.000766s | byte equality observed |
| null_resource.test | 10 | 0.000788s | 0.000783s | 0.000783s | byte equality observed |
| object.test | 6 | 0.003346s | 0.002819s | 0.003296s | native test oracle; output varies |
| parse.test | 10 | 0.001079s | 0.001092s | 0.001076s | byte equality observed |
| parse_into.test | 8 | 0.001873s | 0.001746s | 0.001708s | native test oracle; output varies |
| parser.test | 10 | 0.000854s | 0.000848s | 0.000858s | byte equality observed |
| pilfer.test | 10 | 0.000751s | 0.000738s | 0.000743s | byte equality observed |
| pointer.test | 10 | 0.000908s | 0.000893s | 0.000895s | byte equality observed |
| result_for.test | 10 | 0.000748s | 0.000745s | 0.000742s | byte equality observed |
| serialize.test | 10 | 0.000779s | 0.000785s | 0.000780s | byte equality observed |
| serializer.test | 10 | 0.001347s | 0.001362s | 0.001342s | byte equality observed |
| snippets.test | 10 | 0.000903s | 0.000894s | 0.000910s | byte equality observed |
| static_resource.test | 10 | 0.000802s | 0.000810s | 0.000805s | byte equality observed |
| storage_ptr.test | 10 | 0.000795s | 0.000790s | 0.000779s | byte equality observed |
| stream_parser.test | 1 | 0.043587s | 0.040510s | 0.042958s | native test oracle; output varies |
| string.test | 10 | 0.001328s | 0.001148s | 0.001322s | byte equality observed |
| string_view.test | 10 | 0.000744s | 0.000737s | 0.000745s | byte equality observed |
| utf8.test | 10 | 0.000738s | 0.000759s | 0.000757s | byte equality observed |
| value.test | 10 | 0.001681s | 0.001575s | 0.001962s | native test oracle; output varies |
| value_from.test | 10 | 0.000886s | 0.000878s | 0.000880s | byte equality observed |
| value_ref.test | 10 | 0.000799s | 0.000803s | 0.000794s | byte equality observed |
| value_stack.test | 10 | 0.000775s | 0.000790s | 0.000780s | byte equality observed |
| value_to.test | 10 | 0.001415s | 0.001420s | 0.001431s | byte equality observed |
| visit.test | 10 | 0.000768s | 0.000784s | 0.000775s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
