# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.918825 | 4.961432 | 4.168433 | 0.002635 | 0.002652 | 0.002374 |
| basic_parser.test | RUN | 6.962292 | 130.765827 | 72.900253 | 0.369030 | 0.197510 | 0.486938 |
| conversion.test | RUN | 0.629718 | 1.813375 | 2.029067 | 0.001587 | 0.001915 | 0.001212 |
| doc_background.test | RUN | 0.656613 | 1.830045 | 2.020656 | 0.001700 | 0.001663 | 0.001318 |
| doc_forward_conversion.test | RUN | 0.652489 | 2.114543 | 2.253086 | 0.001842 | 0.001723 | 0.001419 |
| doc_parsing.test | RUN | 0.701365 | 2.000239 | 2.061850 | 0.001773 | 0.001830 | 0.001746 |
| doc_quick_look.test | RUN | 0.870061 | 2.379550 | 2.779802 | 0.001983 | 0.001396 | 0.001664 |
| doc_serializing.test | RUN | 0.598920 | 1.730591 | 1.910723 | 0.001567 | 0.001611 | 0.001371 |
| doc_storage_ptr.test | RUN | 0.604800 | 1.817758 | 1.901856 | 0.001676 | 0.001516 | 0.001654 |
| doc_uses_allocator.test | RUN | 0.608338 | 1.734804 | 1.927921 | 0.001680 | 0.001687 | 0.001614 |
| doc_using_numbers.test | RUN | 0.695112 | 1.842388 | 2.128689 | 0.001656 | 0.001814 | 0.001534 |
| double.test | RUN | 0.732951 | 3.087565 | 2.453798 | 1.329328 | 1.310775 | 1.392635 |
| error.test | RUN | 0.504524 | 1.761297 | 1.606829 | 0.001586 | 0.001548 | 0.001696 |
| fwd.test | RUN | 0.584213 | 1.725558 | 1.855188 | 0.001482 | 0.001719 | 0.001529 |
| json.test | RUN | 0.623537 | 1.951550 | 2.194868 | 0.001676 | 0.001686 | 0.001600 |
| kind.test | RUN | 0.452292 | 1.628420 | 1.552622 | 0.001838 | 0.001773 | 0.001617 |
| memory_resource.test | RUN | 0.676151 | 2.067163 | 2.138332 | 0.001579 | 0.002024 | 0.001641 |
| monotonic_resource.test | RUN | 0.605063 | 2.018885 | 2.002069 | 0.002376 | 0.002366 | 0.002240 |
| natvis.test | RUN | 0.603007 | 1.962631 | 1.955378 | 0.001852 | 0.001793 | 0.001731 |
| null_resource.test | RUN | 0.508712 | 1.605400 | 1.565538 | 0.001859 | 0.001522 | 0.001665 |
| object.test | RUN | 1.029916 | 5.846992 | 4.976365 | 0.005867 | 0.005050 | 0.005656 |
| parse.test | RUN | 0.668987 | 2.939359 | 2.241963 | 0.002507 | 0.002650 | 0.002412 |
| parser.test | RUN | 0.643975 | 2.462172 | 2.136459 | 0.002042 | 0.001796 | 0.001812 |
| pilfer.test | RUN | 0.340770 | 1.109912 | 1.019300 | 0.001772 | 0.001632 | 0.001661 |
| pointer.test | RUN | 0.756476 | 3.338811 | 2.777683 | 0.002094 | 0.002104 | 0.001838 |
| result_for.test | RUN | 0.606995 | 1.975897 | 2.029769 | 0.001490 | 0.001723 | 0.001617 |
| serialize.test | RUN | 0.610053 | 2.054271 | 2.018562 | 0.001680 | 0.001769 | 0.001952 |
| serializer.test | RUN | 1.059239 | 5.967727 | 4.678505 | 0.002592 | 0.002914 | 0.002640 |
| snippets.test | RUN | 1.800764 | 8.422216 | 7.048416 | 0.001556 | 0.002196 | 0.002038 |
| static_resource.test | RUN | 0.618215 | 1.876583 | 1.871935 | 0.001839 | 0.002026 | 0.001512 |
| storage_ptr.test | RUN | 0.640773 | 2.001388 | 2.116325 | 0.001856 | 0.001678 | 0.001790 |
| stream_parser.test | RUN | 0.790542 | 3.700859 | 3.024394 | 0.080520 | 0.078564 | 0.076742 |
| string.test | RUN | 1.531990 | 9.378277 | 7.544430 | 0.002797 | 0.002517 | 0.002453 |
| string_view.test | RUN | 0.370305 | 1.260540 | 1.104540 | 0.001548 | 0.001756 | 0.001869 |
| value.test | RUN | 1.391263 | 10.322240 | 6.264701 | 0.003322 | 0.003353 | 0.003441 |
| value_from.test | RUN | 1.323948 | 6.007157 | 5.421693 | 0.002040 | 0.002114 | 0.001786 |
| value_stack.test | RUN | 0.594746 | 1.866057 | 1.943169 | 0.001697 | 0.001795 | 0.001591 |
| value_to.test | RUN | 3.233127 | 18.843204 | 13.676661 | 0.002953 | 0.003027 | 0.002962 |
| value_ref.test | RUN | 0.698518 | 2.641667 | 2.437964 | 0.001725 | 0.002032 | 0.001730 |
| utf8.test | RUN | 0.493307 | 1.766317 | 1.646896 | 0.001700 | 0.001798 | 0.001546 |
| visit.test | RUN | 0.690732 | 2.681174 | 2.359932 | 0.001698 | 0.001743 | 0.001774 |
| d2s_intrinsics_test.test | RUN | 0.493309 | 1.512111 | 1.590408 | 0.001685 | 0.002100 | 0.001659 |
| d2s_table_test.test | RUN | 0.515840 | 1.712062 | 1.659132 | 0.001599 | 0.001722 | 0.001704 |
| d2s_test.test | RUN | 0.542282 | 2.091059 | 1.871441 | 0.001803 | 0.001805 | 0.001680 |
| parse_into.test | RUN | 22.422266 | 156.725688 | 93.599508 | 0.003333 | 0.003010 | 0.002758 |
| limits.test | RUN | 2.275941 | 14.242200 | 9.372384 | 0.002224 | 0.002273 | 0.001933 |
| header_only.test | RUN | 1.531073 | 10.020974 | 6.575781 | 0.001364 | 0.001586 | 0.001610 |
| no_exceptions.test | RUN | 2.227157 | 11.922279 | 8.507465 | 0.001883 | 0.001618 | 0.001455 |
| intrusive_macros.test | RUN | 1.858039 | 11.073460 | 7.306736 | 0.001673 | 0.001836 | 0.001424 |
| _gdb-printers.test | RUN | 0.276484 | 0.776346 | 0.930120 | 0.181697 | 0.291691 | 0.218077 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.906×† | 0.884×, 0.928× | 0.983× |
| clang | 1.197× | 1.203×, 1.191× | 0.981× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 6 | 0.001533s | 0.001371s | 0.001478s | byte equality observed |
| basic_parser.test | 1 | 0.265875s | 0.211048s | 0.468693s | native test oracle; output varies |
| conversion.test | 10 | 0.000811s | 0.000822s | 0.000841s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000816s | 0.000803s | 0.000848s | byte equality observed |
| d2s_table_test.test | 10 | 0.000829s | 0.000831s | 0.000872s | byte equality observed |
| d2s_test.test | 10 | 0.000875s | 0.000869s | 0.000900s | byte equality observed |
| doc_background.test | 10 | 0.000840s | 0.000810s | 0.000853s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000856s | 0.000855s | 0.000885s | byte equality observed |
| doc_parsing.test | 10 | 0.000874s | 0.000860s | 0.000890s | byte equality observed |
| doc_quick_look.test | 10 | 0.000847s | 0.000835s | 0.000884s | byte equality observed |
| doc_serializing.test | 10 | 0.000840s | 0.000813s | 0.000848s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000838s | 0.000852s | 0.000864s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000837s | 0.000829s | 0.000849s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000844s | 0.000809s | 0.000841s | byte equality observed |
| double.test | 1 | 0.917681s | 0.884056s | 0.966032s | native test oracle; output varies |
| error.test | 10 | 0.000991s | 0.000926s | 0.000952s | byte equality observed |
| fwd.test | 10 | 0.000862s | 0.000848s | 0.000831s | byte equality observed |
| header_only.test | 10 | 0.000841s | 0.000838s | 0.000828s | byte equality observed |
| intrusive_macros.test | 10 | 0.000889s | 0.000880s | 0.000838s | byte equality observed |
| json.test | 10 | 0.000869s | 0.000863s | 0.000830s | byte equality observed |
| kind.test | 10 | 0.000887s | 0.000878s | 0.000842s | byte equality observed |
| limits.test | 10 | 0.001041s | 0.001040s | 0.000999s | byte equality observed |
| memory_resource.test | 10 | 0.000885s | 0.000881s | 0.000841s | byte equality observed |
| monotonic_resource.test | 10 | 0.001349s | 0.001276s | 0.001302s | byte equality observed |
| natvis.test | 10 | 0.000897s | 0.000892s | 0.000858s | byte equality observed |
| no_exceptions.test | 10 | 0.000879s | 0.000870s | 0.000843s | byte equality observed |
| null_resource.test | 10 | 0.000910s | 0.000897s | 0.000870s | byte equality observed |
| object.test | 6 | 0.003664s | 0.003092s | 0.003592s | native test oracle; output varies |
| parse.test | 10 | 0.001227s | 0.001241s | 0.001205s | byte equality observed |
| parse_into.test | 7 | 0.002132s | 0.001998s | 0.002009s | native test oracle; output varies |
| parser.test | 10 | 0.000965s | 0.000973s | 0.000946s | byte equality observed |
| pilfer.test | 10 | 0.000846s | 0.000844s | 0.000838s | byte equality observed |
| pointer.test | 10 | 0.001040s | 0.001023s | 0.000992s | byte equality observed |
| result_for.test | 10 | 0.000862s | 0.000853s | 0.000811s | byte equality observed |
| serialize.test | 10 | 0.000896s | 0.000895s | 0.000877s | byte equality observed |
| serializer.test | 10 | 0.001512s | 0.001527s | 0.001497s | byte equality observed |
| snippets.test | 10 | 0.001035s | 0.001033s | 0.001020s | byte equality observed |
| static_resource.test | 10 | 0.000926s | 0.000921s | 0.000896s | byte equality observed |
| storage_ptr.test | 10 | 0.000897s | 0.000913s | 0.000886s | byte equality observed |
| stream_parser.test | 1 | 0.047930s | 0.044053s | 0.047397s | native test oracle; output varies |
| string.test | 10 | 0.001534s | 0.001341s | 0.001519s | byte equality observed |
| string_view.test | 10 | 0.000858s | 0.000841s | 0.000842s | byte equality observed |
| utf8.test | 10 | 0.000862s | 0.000831s | 0.000904s | byte equality observed |
| value.test | 8 | 0.001884s | 0.001752s | 0.002220s | native test oracle; output varies |
| value_from.test | 10 | 0.001013s | 0.000993s | 0.001018s | byte equality observed |
| value_ref.test | 10 | 0.000908s | 0.000894s | 0.000916s | byte equality observed |
| value_stack.test | 10 | 0.000885s | 0.000872s | 0.000885s | byte equality observed |
| value_to.test | 10 | 0.001579s | 0.001578s | 0.001592s | native test oracle; output varies |
| visit.test | 10 | 0.000881s | 0.000866s | 0.000859s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
