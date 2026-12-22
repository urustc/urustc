# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.954236 | 4.763327 | 4.469288 | 0.002836 | 0.002782 | 0.002404 |
| basic_parser.test | RUN | 6.089026 | 120.146111 | 71.042283 | 0.447212 | 0.198018 | 0.696475 |
| conversion.test | RUN | 0.688292 | 1.781240 | 2.314452 | 0.001684 | 0.001755 | 0.001454 |
| doc_background.test | RUN | 0.662966 | 1.816378 | 2.285751 | 0.001766 | 0.001786 | 0.001741 |
| doc_forward_conversion.test | RUN | 0.685365 | 2.120161 | 2.569793 | 0.001852 | 0.001844 | 0.001614 |
| doc_parsing.test | RUN | 0.709397 | 1.981976 | 2.254680 | 0.001887 | 0.001928 | 0.001785 |
| doc_quick_look.test | RUN | 0.904263 | 2.384636 | 3.196110 | 0.001823 | 0.001718 | 0.001754 |
| doc_serializing.test | RUN | 0.644227 | 1.741785 | 2.196021 | 0.001703 | 0.001474 | 0.001524 |
| doc_storage_ptr.test | RUN | 0.645745 | 1.794472 | 2.247293 | 0.001662 | 0.001774 | 0.001808 |
| doc_uses_allocator.test | RUN | 0.641778 | 1.670909 | 2.143157 | 0.001850 | 0.001715 | 0.001649 |
| doc_using_numbers.test | RUN | 0.721355 | 1.869775 | 2.441461 | 0.001886 | 0.001854 | 0.001730 |
| double.test | RUN | 0.741591 | 3.050197 | 2.826681 | 1.326163 | 1.252896 | 1.327464 |
| error.test | RUN | 0.552432 | 1.701191 | 1.857872 | 0.001854 | 0.001783 | 0.001688 |
| fwd.test | RUN | 0.632263 | 1.720103 | 2.249259 | 0.001833 | 0.001860 | 0.001753 |
| json.test | RUN | 0.697203 | 2.069593 | 2.541006 | 0.001768 | 0.001898 | 0.001611 |
| kind.test | RUN | 0.513135 | 1.612061 | 1.668580 | 0.001445 | 0.001973 | 0.001621 |
| memory_resource.test | RUN | 0.695876 | 2.039903 | 2.423901 | 0.001749 | 0.001851 | 0.001710 |
| monotonic_resource.test | RUN | 0.598591 | 1.989340 | 2.166966 | 0.002763 | 0.002359 | 0.002400 |
| natvis.test | RUN | 0.656981 | 1.953447 | 2.113552 | 0.001799 | 0.001784 | 0.001656 |
| null_resource.test | RUN | 0.524796 | 1.577557 | 1.840424 | 0.001771 | 0.001898 | 0.001838 |
| object.test | RUN | 1.110413 | 5.707944 | 4.811695 | 0.006322 | 0.005477 | 0.006076 |
| parse.test | RUN | 0.710479 | 2.860705 | 2.673157 | 0.002439 | 0.002334 | 0.002375 |
| parser.test | RUN | 0.681528 | 2.463931 | 2.478482 | 0.001988 | 0.002024 | 0.001946 |
| pilfer.test | RUN | 0.366306 | 1.080498 | 1.078322 | 0.001680 | 0.001716 | 0.001530 |
| pointer.test | RUN | 0.788947 | 3.314878 | 3.177018 | 0.001977 | 0.002252 | 0.002008 |
| result_for.test | RUN | 0.656610 | 1.992643 | 2.177450 | 0.001638 | 0.001882 | 0.001600 |
| serialize.test | RUN | 0.656042 | 2.063650 | 2.297156 | 0.001846 | 0.002083 | 0.001901 |
| serializer.test | RUN | 1.047134 | 5.926382 | 5.141883 | 0.002713 | 0.002887 | 0.002542 |
| snippets.test | RUN | 1.729245 | 7.769856 | 7.204260 | 0.002019 | 0.002116 | 0.002038 |
| static_resource.test | RUN | 0.647554 | 1.875604 | 2.237155 | 0.001942 | 0.001984 | 0.001936 |
| storage_ptr.test | RUN | 0.664658 | 1.997068 | 2.363103 | 0.001709 | 0.001988 | 0.001882 |
| stream_parser.test | RUN | 0.827894 | 3.718463 | 3.384933 | 0.086790 | 0.119195 | 0.091131 |
| string.test | RUN | 1.474087 | 8.072469 | 7.464095 | 0.003210 | 0.002434 | 0.002893 |
| string_view.test | RUN | 0.406549 | 1.184747 | 1.352212 | 0.001842 | 0.001906 | 0.001795 |
| value.test | RUN | 1.342966 | 9.643780 | 6.630008 | 0.003649 | 0.003567 | 0.003945 |
| value_from.test | RUN | 1.305643 | 5.530803 | 5.885189 | 0.002070 | 0.002126 | 0.001798 |
| value_stack.test | RUN | 0.620645 | 1.676201 | 2.025316 | 0.001775 | 0.001897 | 0.001808 |
| value_to.test | RUN | 3.058093 | 16.826691 | 14.663056 | 0.003105 | 0.002853 | 0.002811 |
| value_ref.test | RUN | 0.727113 | 2.605887 | 2.682929 | 0.001789 | 0.002056 | 0.001826 |
| utf8.test | RUN | 0.540364 | 1.675566 | 1.822696 | 0.001878 | 0.001868 | 0.001379 |
| visit.test | RUN | 0.736415 | 2.713500 | 2.572337 | 0.001746 | 0.001990 | 0.001689 |
| d2s_intrinsics_test.test | RUN | 0.520636 | 1.541548 | 1.764347 | 0.001794 | 0.001819 | 0.001608 |
| d2s_table_test.test | RUN | 0.544938 | 1.793619 | 1.782273 | 0.001831 | 0.001788 | 0.001874 |
| d2s_test.test | RUN | 0.581315 | 2.129981 | 1.904755 | 0.001926 | 0.001981 | 0.001840 |
| parse_into.test | RUN | 20.062589 | 149.618326 | 88.405632 | 0.003081 | 0.002953 | 0.002763 |
| limits.test | RUN | 2.222440 | 12.804718 | 9.633701 | 0.002208 | 0.002150 | 0.001872 |
| header_only.test | RUN | 1.526515 | 9.244407 | 6.507796 | 0.001643 | 0.001840 | 0.001720 |
| no_exceptions.test | RUN | 2.107559 | 11.270097 | 8.837715 | 0.001846 | 0.001892 | 0.001808 |
| intrusive_macros.test | RUN | 1.735856 | 10.024360 | 7.981536 | 0.001697 | 0.001840 | 0.001746 |
| _gdb-printers.test | RUN | 0.288763 | 0.792198 | 1.091085 | 0.179540 | 0.307531 | 0.203689 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.909× | 0.910×, 0.908× | 1.032× |
| clang | 1.113× | 1.104×, 1.121× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001619s | 0.001465s | 0.001607s | byte equality observed |
| basic_parser.test | 1 | 0.297794s | 0.208297s | 0.448156s | native test oracle; output varies |
| conversion.test | 10 | 0.000942s | 0.000960s | 0.000966s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000953s | 0.000976s | 0.000968s | byte equality observed |
| d2s_table_test.test | 10 | 0.000960s | 0.000988s | 0.000983s | byte equality observed |
| d2s_test.test | 10 | 0.001021s | 0.001041s | 0.001022s | byte equality observed |
| doc_background.test | 10 | 0.000967s | 0.000979s | 0.000958s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000985s | 0.001014s | 0.000998s | byte equality observed |
| doc_parsing.test | 10 | 0.001011s | 0.001014s | 0.001002s | byte equality observed |
| doc_quick_look.test | 10 | 0.000975s | 0.000995s | 0.000974s | byte equality observed |
| doc_serializing.test | 10 | 0.000964s | 0.000981s | 0.000961s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000974s | 0.001002s | 0.000996s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000964s | 0.000996s | 0.000969s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000970s | 0.000974s | 0.000967s | byte equality observed |
| double.test | 1 | 0.871387s | 0.822604s | 0.875979s | native test oracle; output varies |
| error.test | 10 | 0.001032s | 0.000994s | 0.001021s | byte equality observed |
| fwd.test | 10 | 0.000963s | 0.000950s | 0.000957s | byte equality observed |
| header_only.test | 10 | 0.000955s | 0.000934s | 0.000935s | byte equality observed |
| intrusive_macros.test | 10 | 0.000998s | 0.000983s | 0.000979s | byte equality observed |
| json.test | 10 | 0.000984s | 0.000982s | 0.000981s | byte equality observed |
| kind.test | 10 | 0.000990s | 0.001003s | 0.001007s | byte equality observed |
| limits.test | 10 | 0.001158s | 0.001136s | 0.001158s | byte equality observed |
| memory_resource.test | 10 | 0.000988s | 0.000987s | 0.000995s | byte equality observed |
| monotonic_resource.test | 10 | 0.001434s | 0.001304s | 0.001360s | byte equality observed |
| natvis.test | 10 | 0.001011s | 0.001002s | 0.000990s | byte equality observed |
| no_exceptions.test | 10 | 0.000991s | 0.000999s | 0.000986s | byte equality observed |
| null_resource.test | 10 | 0.001013s | 0.001009s | 0.001007s | byte equality observed |
| object.test | 6 | 0.003747s | 0.003185s | 0.003753s | native test oracle; output varies |
| parse.test | 10 | 0.001396s | 0.001377s | 0.001379s | byte equality observed |
| parse_into.test | 7 | 0.002256s | 0.002155s | 0.002087s | native test oracle; output varies |
| parser.test | 10 | 0.001095s | 0.001092s | 0.001098s | byte equality observed |
| pilfer.test | 6 | 0.000946s | 0.000955s | 0.000961s | byte equality observed |
| pointer.test | 10 | 0.001153s | 0.001134s | 0.001154s | byte equality observed |
| result_for.test | 10 | 0.000970s | 0.000965s | 0.000958s | byte equality observed |
| serialize.test | 10 | 0.001022s | 0.001012s | 0.000995s | byte equality observed |
| serializer.test | 10 | 0.001608s | 0.001612s | 0.001597s | byte equality observed |
| snippets.test | 10 | 0.001158s | 0.001134s | 0.001142s | byte equality observed |
| static_resource.test | 10 | 0.001060s | 0.001037s | 0.001027s | byte equality observed |
| storage_ptr.test | 10 | 0.001018s | 0.001003s | 0.001005s | byte equality observed |
| stream_parser.test | 1 | 0.050300s | 0.064837s | 0.046168s | native test oracle; output varies |
| string.test | 10 | 0.001616s | 0.001419s | 0.001615s | byte equality observed |
| string_view.test | 10 | 0.000965s | 0.000951s | 0.000964s | byte equality observed |
| utf8.test | 10 | 0.000966s | 0.000958s | 0.000981s | byte equality observed |
| value.test | 9 | 0.002041s | 0.001872s | 0.002300s | native test oracle; output varies |
| value_from.test | 10 | 0.001138s | 0.001144s | 0.001127s | byte equality observed |
| value_ref.test | 10 | 0.001021s | 0.001030s | 0.001030s | byte equality observed |
| value_stack.test | 10 | 0.001014s | 0.001013s | 0.001014s | byte equality observed |
| value_to.test | 10 | 0.001706s | 0.001722s | 0.001719s | native test oracle; output varies |
| visit.test | 10 | 0.001009s | 0.001034s | 0.000989s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
