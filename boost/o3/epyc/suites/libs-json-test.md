# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.688608 | 3.599324 | 3.244710 | 0.002289 | 0.002246 | 0.002383 |
| basic_parser.test | RUN | 3.740228 | 93.065572 | 54.109541 | 0.367435 | 0.137712 | 0.537023 |
| conversion.test | RUN | 0.512769 | 1.374128 | 1.623043 | 0.001471 | 0.001572 | 0.001497 |
| doc_background.test | RUN | 0.504021 | 1.356552 | 1.576628 | 0.001500 | 0.001753 | 0.001583 |
| doc_forward_conversion.test | RUN | 0.512133 | 1.568663 | 1.806140 | 0.001456 | 0.001897 | 0.001638 |
| doc_parsing.test | RUN | 0.518741 | 1.523037 | 1.684682 | 0.001783 | 0.001839 | 0.001578 |
| doc_quick_look.test | RUN | 0.654126 | 1.886350 | 2.177863 | 0.001572 | 0.001752 | 0.001696 |
| doc_serializing.test | RUN | 0.470538 | 1.311366 | 1.532205 | 0.001393 | 0.001496 | 0.001470 |
| doc_storage_ptr.test | RUN | 0.479594 | 1.406459 | 1.539116 | 0.001968 | 0.001802 | 0.001629 |
| doc_uses_allocator.test | RUN | 0.514692 | 1.311634 | 1.526225 | 0.001756 | 0.001746 | 0.001562 |
| doc_using_numbers.test | RUN | 0.514571 | 1.381776 | 1.612886 | 0.001343 | 0.001676 | 0.001643 |
| double.test | RUN | 0.554060 | 2.330715 | 1.901475 | 0.960771 | 1.002644 | 1.098007 |
| error.test | RUN | 0.388363 | 1.307272 | 1.241253 | 0.001470 | 0.001615 | 0.001588 |
| fwd.test | RUN | 0.458010 | 1.335603 | 1.508465 | 0.001398 | 0.001545 | 0.001520 |
| json.test | RUN | 0.485213 | 1.489957 | 1.813805 | 0.001428 | 0.001494 | 0.001728 |
| kind.test | RUN | 0.367423 | 1.158543 | 1.194247 | 0.001733 | 0.001621 | 0.001787 |
| memory_resource.test | RUN | 0.523993 | 1.602387 | 1.683962 | 0.001600 | 0.001624 | 0.001579 |
| monotonic_resource.test | RUN | 0.479301 | 1.506693 | 1.641852 | 0.002213 | 0.001980 | 0.002215 |
| natvis.test | RUN | 0.468867 | 1.430910 | 1.510563 | 0.001573 | 0.001715 | 0.001462 |
| null_resource.test | RUN | 0.416499 | 1.232674 | 1.307549 | 0.001786 | 0.001676 | 0.001700 |
| object.test | RUN | 0.856406 | 4.227465 | 3.846212 | 0.005266 | 0.003684 | 0.005021 |
| parse.test | RUN | 0.558185 | 2.107101 | 1.776488 | 0.002254 | 0.002090 | 0.002209 |
| parser.test | RUN | 0.535493 | 1.783414 | 1.667432 | 0.001872 | 0.001821 | 0.001856 |
| pilfer.test | RUN | 0.279864 | 0.848806 | 0.817948 | 0.001526 | 0.001668 | 0.001552 |
| pointer.test | RUN | 0.617096 | 2.473102 | 2.243680 | 0.001749 | 0.001904 | 0.001742 |
| result_for.test | RUN | 0.520226 | 1.504257 | 1.549627 | 0.001571 | 0.001646 | 0.001558 |
| serialize.test | RUN | 0.507055 | 1.550525 | 1.566192 | 0.001462 | 0.001804 | 0.001761 |
| serializer.test | RUN | 0.787535 | 4.396498 | 3.824113 | 0.002437 | 0.002351 | 0.002604 |
| snippets.test | RUN | 1.232080 | 6.273978 | 5.545048 | 0.002095 | 0.001959 | 0.002050 |
| static_resource.test | RUN | 0.476049 | 1.390720 | 1.541579 | 0.001842 | 0.001800 | 0.001559 |
| storage_ptr.test | RUN | 0.516914 | 1.454291 | 1.543965 | 0.001633 | 0.001600 | 0.001705 |
| stream_parser.test | RUN | 0.642135 | 2.693461 | 2.253509 | 0.063668 | 0.062351 | 0.065590 |
| string.test | RUN | 1.130853 | 6.695970 | 5.782629 | 0.002533 | 0.002205 | 0.002280 |
| string_view.test | RUN | 0.315148 | 0.814682 | 0.977272 | 0.001656 | 0.001594 | 0.001668 |
| value.test | RUN | 0.974701 | 6.623973 | 4.998037 | 0.002777 | 0.002805 | 0.003366 |
| value_from.test | RUN | 0.943388 | 4.383448 | 4.151086 | 0.001853 | 0.001900 | 0.001650 |
| value_stack.test | RUN | 0.467203 | 1.359511 | 1.480644 | 0.001522 | 0.001466 | 0.001604 |
| value_to.test | RUN | 2.092893 | 13.564487 | 11.084172 | 0.002637 | 0.002385 | 0.002684 |
| value_ref.test | RUN | 0.537119 | 1.875578 | 1.817952 | 0.001591 | 0.001708 | 0.001571 |
| utf8.test | RUN | 0.396894 | 1.235468 | 1.229041 | 0.001641 | 0.001699 | 0.001623 |
| visit.test | RUN | 0.539857 | 1.909802 | 1.821817 | 0.001506 | 0.001664 | 0.001619 |
| d2s_intrinsics_test.test | RUN | 0.391752 | 1.145138 | 1.259848 | 0.001834 | 0.001646 | 0.001709 |
| d2s_table_test.test | RUN | 0.413600 | 1.375389 | 1.258310 | 0.001688 | 0.001866 | 0.001556 |
| d2s_test.test | RUN | 0.443984 | 1.612713 | 1.517007 | 0.001756 | 0.001831 | 0.001776 |
| parse_into.test | RUN | 13.376467 | 114.251344 | 70.568463 | 0.002764 | 0.002817 | 0.002707 |
| limits.test | RUN | 1.612687 | 10.129350 | 7.035508 | 0.001934 | 0.002050 | 0.001834 |
| header_only.test | RUN | 1.055069 | 7.721477 | 5.486254 | 0.001532 | 0.001629 | 0.001635 |
| no_exceptions.test | RUN | 1.518492 | 8.617523 | 6.256422 | 0.001669 | 0.001700 | 0.001644 |
| intrusive_macros.test | RUN | 1.267485 | 7.952037 | 6.203925 | 0.001528 | 0.001790 | 0.001711 |
| _gdb-printers.test | RUN | 0.222863 | 0.607308 | 0.705074 | 0.145031 | 0.227470 | 0.171220 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.925× | 0.927×, 0.923× | 1.023× |
| clang | 1.126× | 1.151×, 1.101× | 0.986× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001393s | 0.001302s | 0.001365s | byte equality observed |
| basic_parser.test | 1 | 0.232695s | 0.155686s | 0.353178s | native test oracle; output varies |
| conversion.test | 10 | 0.000857s | 0.000870s | 0.000852s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000841s | 0.000879s | 0.000851s | byte equality observed |
| d2s_table_test.test | 10 | 0.000869s | 0.000894s | 0.000878s | byte equality observed |
| d2s_test.test | 10 | 0.000927s | 0.000946s | 0.000922s | byte equality observed |
| doc_background.test | 10 | 0.000901s | 0.000880s | 0.000860s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000894s | 0.000929s | 0.000911s | byte equality observed |
| doc_parsing.test | 10 | 0.000916s | 0.000934s | 0.000905s | byte equality observed |
| doc_quick_look.test | 10 | 0.000893s | 0.000899s | 0.000874s | byte equality observed |
| doc_serializing.test | 10 | 0.000897s | 0.000871s | 0.000867s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000880s | 0.000898s | 0.000884s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000875s | 0.000860s | 0.000864s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000857s | 0.000869s | 0.000851s | byte equality observed |
| double.test | 1 | 0.690989s | 0.664157s | 0.711402s | native test oracle; output varies |
| error.test | 10 | 0.000901s | 0.000897s | 0.000910s | byte equality observed |
| fwd.test | 10 | 0.000835s | 0.000865s | 0.000887s | byte equality observed |
| header_only.test | 10 | 0.000835s | 0.000866s | 0.000904s | byte equality observed |
| intrusive_macros.test | 10 | 0.000875s | 0.000922s | 0.000946s | byte equality observed |
| json.test | 10 | 0.000853s | 0.000904s | 0.000919s | byte equality observed |
| kind.test | 10 | 0.000885s | 0.000903s | 0.000916s | byte equality observed |
| limits.test | 10 | 0.001012s | 0.001007s | 0.001042s | byte equality observed |
| memory_resource.test | 10 | 0.000869s | 0.000878s | 0.000918s | byte equality observed |
| monotonic_resource.test | 10 | 0.001201s | 0.001157s | 0.001230s | byte equality observed |
| natvis.test | 10 | 0.000869s | 0.000890s | 0.000938s | byte equality observed |
| no_exceptions.test | 10 | 0.000889s | 0.000867s | 0.000919s | byte equality observed |
| null_resource.test | 10 | 0.000918s | 0.000919s | 0.000953s | byte equality observed |
| object.test | 7 | 0.002912s | 0.002569s | 0.002888s | native test oracle; output varies |
| parse.test | 10 | 0.001206s | 0.001202s | 0.001213s | byte equality observed |
| parse_into.test | 7 | 0.002192s | 0.002124s | 0.002045s | native test oracle; output varies |
| parser.test | 10 | 0.000980s | 0.000977s | 0.000976s | byte equality observed |
| pilfer.test | 10 | 0.000837s | 0.000832s | 0.000855s | byte equality observed |
| pointer.test | 10 | 0.001011s | 0.000996s | 0.001030s | byte equality observed |
| result_for.test | 10 | 0.000841s | 0.000840s | 0.000868s | byte equality observed |
| serialize.test | 10 | 0.000888s | 0.000904s | 0.000916s | byte equality observed |
| serializer.test | 10 | 0.001419s | 0.001403s | 0.001420s | byte equality observed |
| snippets.test | 10 | 0.001065s | 0.001022s | 0.001072s | byte equality observed |
| static_resource.test | 10 | 0.000928s | 0.000923s | 0.000957s | byte equality observed |
| storage_ptr.test | 10 | 0.000909s | 0.000907s | 0.000920s | byte equality observed |
| stream_parser.test | 1 | 0.042221s | 0.045235s | 0.039127s | native test oracle; output varies |
| string.test | 10 | 0.001388s | 0.001243s | 0.001400s | byte equality observed |
| string_view.test | 10 | 0.000837s | 0.000840s | 0.000876s | byte equality observed |
| utf8.test | 10 | 0.000841s | 0.000860s | 0.000885s | byte equality observed |
| value.test | 10 | 0.001673s | 0.001607s | 0.001862s | native test oracle; output varies |
| value_from.test | 10 | 0.001027s | 0.001028s | 0.001036s | byte equality observed |
| value_ref.test | 10 | 0.000944s | 0.000917s | 0.000951s | byte equality observed |
| value_stack.test | 10 | 0.000934s | 0.000901s | 0.000911s | byte equality observed |
| value_to.test | 9 | 0.001551s | 0.001515s | 0.001527s | byte equality observed |
| visit.test | 10 | 0.000919s | 0.000902s | 0.000918s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
