# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.961000 | 4.803504 | 4.460860 | 0.002770 | 0.002536 | 0.002727 |
| basic_parser.test | RUN | 6.052483 | 114.546882 | 72.282135 | 0.454167 | 0.195320 | 0.702907 |
| conversion.test | RUN | 0.681141 | 1.793356 | 2.267855 | 0.001755 | 0.001850 | 0.001693 |
| doc_background.test | RUN | 0.658181 | 1.836047 | 2.306173 | 0.001792 | 0.001875 | 0.001753 |
| doc_forward_conversion.test | RUN | 0.682608 | 2.138191 | 2.590650 | 0.001844 | 0.001937 | 0.001540 |
| doc_parsing.test | RUN | 0.684955 | 1.997608 | 2.261146 | 0.001900 | 0.001784 | 0.001842 |
| doc_quick_look.test | RUN | 0.906057 | 2.418950 | 3.202543 | 0.001786 | 0.001826 | 0.001762 |
| doc_serializing.test | RUN | 0.638642 | 1.769378 | 2.222446 | 0.001757 | 0.001654 | 0.001636 |
| doc_storage_ptr.test | RUN | 0.636847 | 1.791967 | 2.216987 | 0.001658 | 0.001822 | 0.001776 |
| doc_uses_allocator.test | RUN | 0.635865 | 1.679748 | 2.188714 | 0.001834 | 0.001670 | 0.001714 |
| doc_using_numbers.test | RUN | 0.692725 | 1.851146 | 2.432366 | 0.001596 | 0.001976 | 0.001679 |
| double.test | RUN | 0.739761 | 2.978314 | 2.936398 | 1.328574 | 1.235009 | 1.433352 |
| error.test | RUN | 0.537049 | 1.678823 | 1.632721 | 0.001828 | 0.002182 | 0.001634 |
| fwd.test | RUN | 0.621883 | 1.688567 | 2.015339 | 0.001734 | 0.001638 | 0.001784 |
| json.test | RUN | 0.668771 | 2.053047 | 2.518483 | 0.001764 | 0.001890 | 0.001806 |
| kind.test | RUN | 0.506306 | 1.584940 | 1.799857 | 0.001559 | 0.001821 | 0.001826 |
| memory_resource.test | RUN | 0.686389 | 1.987839 | 2.290574 | 0.001662 | 0.001830 | 0.001806 |
| monotonic_resource.test | RUN | 0.610430 | 1.995043 | 2.092873 | 0.002604 | 0.002484 | 0.002457 |
| natvis.test | RUN | 0.637522 | 1.888130 | 2.224835 | 0.001815 | 0.001814 | 0.001626 |
| null_resource.test | RUN | 0.528340 | 1.565809 | 1.865203 | 0.001884 | 0.001918 | 0.001924 |
| object.test | RUN | 1.080971 | 5.579427 | 4.950546 | 0.006426 | 0.005406 | 0.006777 |
| parse.test | RUN | 0.715331 | 2.821771 | 2.666378 | 0.002396 | 0.002477 | 0.002456 |
| parser.test | RUN | 0.667210 | 2.405935 | 2.240567 | 0.002059 | 0.002054 | 0.001789 |
| pilfer.test | RUN | 0.341805 | 1.096663 | 1.155683 | 0.001778 | 0.001588 | 0.001739 |
| pointer.test | RUN | 0.778641 | 3.208429 | 2.863859 | 0.002090 | 0.002120 | 0.001888 |
| result_for.test | RUN | 0.643689 | 1.944078 | 2.416152 | 0.001616 | 0.001804 | 0.001814 |
| serialize.test | RUN | 0.646551 | 2.026323 | 2.147905 | 0.001914 | 0.001954 | 0.001700 |
| serializer.test | RUN | 1.044077 | 5.802671 | 5.594680 | 0.002782 | 0.002828 | 0.002398 |
| snippets.test | RUN | 1.691627 | 7.971713 | 7.048674 | 0.002057 | 0.002266 | 0.002090 |
| static_resource.test | RUN | 0.638407 | 1.786338 | 1.983872 | 0.001915 | 0.001898 | 0.001607 |
| storage_ptr.test | RUN | 0.661427 | 1.957431 | 2.411885 | 0.001906 | 0.001911 | 0.001801 |
| stream_parser.test | RUN | 0.813679 | 3.359740 | 3.053398 | 0.086948 | 0.099612 | 0.089930 |
| string.test | RUN | 1.456221 | 8.372090 | 7.115141 | 0.002997 | 0.002606 | 0.002799 |
| string_view.test | RUN | 0.402798 | 1.072563 | 1.355640 | 0.001507 | 0.001721 | 0.001770 |
| value.test | RUN | 1.323854 | 9.313746 | 6.939818 | 0.003621 | 0.003468 | 0.003937 |
| value_from.test | RUN | 1.273880 | 5.522657 | 5.609374 | 0.001886 | 0.002032 | 0.002058 |
| value_stack.test | RUN | 0.641683 | 1.641999 | 2.061961 | 0.001889 | 0.001814 | 0.001888 |
| value_to.test | RUN | 2.985471 | 17.477326 | 14.386405 | 0.003094 | 0.002973 | 0.003214 |
| value_ref.test | RUN | 0.741972 | 2.459324 | 2.836832 | 0.001832 | 0.001861 | 0.001903 |
| utf8.test | RUN | 0.529427 | 1.719062 | 1.885601 | 0.001840 | 0.001798 | 0.001777 |
| visit.test | RUN | 0.735446 | 2.532155 | 2.628188 | 0.001794 | 0.001746 | 0.001914 |
| d2s_intrinsics_test.test | RUN | 0.528386 | 1.498047 | 1.821103 | 0.001812 | 0.001735 | 0.001591 |
| d2s_table_test.test | RUN | 0.536866 | 1.644140 | 1.806090 | 0.001876 | 0.001804 | 0.001777 |
| d2s_test.test | RUN | 0.573602 | 1.930379 | 2.049838 | 0.001932 | 0.001800 | 0.001860 |
| parse_into.test | RUN | 19.902107 | 145.345736 | 87.826675 | 0.003027 | 0.002843 | 0.002734 |
| limits.test | RUN | 2.271041 | 12.147552 | 9.744766 | 0.002211 | 0.002110 | 0.001915 |
| header_only.test | RUN | 1.428390 | 9.078321 | 6.951168 | 0.001725 | 0.001741 | 0.001807 |
| no_exceptions.test | RUN | 2.064010 | 10.727762 | 9.116480 | 0.001914 | 0.001920 | 0.001813 |
| intrusive_macros.test | RUN | 1.729397 | 9.934785 | 8.180498 | 0.001850 | 0.001694 | 0.001660 |
| _gdb-printers.test | RUN | 0.304165 | 0.786944 | 0.986820 | 0.187438 | 0.288260 | 0.201895 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.907× | 0.897×, 0.917× | 0.962× |
| clang | 1.122× | 1.129×, 1.115× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001631s | 0.001521s | 0.001606s | byte equality observed |
| basic_parser.test | 1 | 0.292031s | 0.210379s | 0.449103s | native test oracle; output varies |
| conversion.test | 10 | 0.000969s | 0.000972s | 0.000965s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000964s | 0.000973s | 0.000964s | byte equality observed |
| d2s_table_test.test | 10 | 0.000991s | 0.000998s | 0.000999s | byte equality observed |
| d2s_test.test | 10 | 0.001045s | 0.001062s | 0.001029s | byte equality observed |
| doc_background.test | 10 | 0.001005s | 0.000981s | 0.000967s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001010s | 0.001025s | 0.001021s | byte equality observed |
| doc_parsing.test | 10 | 0.001034s | 0.001030s | 0.001023s | byte equality observed |
| doc_quick_look.test | 10 | 0.001005s | 0.001017s | 0.001009s | byte equality observed |
| doc_serializing.test | 10 | 0.000995s | 0.000983s | 0.000964s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000996s | 0.001006s | 0.000999s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000994s | 0.000974s | 0.000957s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001011s | 0.000971s | 0.000968s | byte equality observed |
| double.test | 1 | 0.864213s | 0.822689s | 0.875156s | native test oracle; output varies |
| error.test | 10 | 0.001049s | 0.001018s | 0.001103s | byte equality observed |
| fwd.test | 10 | 0.000958s | 0.000944s | 0.000971s | byte equality observed |
| header_only.test | 10 | 0.000935s | 0.000928s | 0.000948s | byte equality observed |
| intrusive_macros.test | 10 | 0.001004s | 0.001013s | 0.001000s | byte equality observed |
| json.test | 10 | 0.000976s | 0.000982s | 0.000967s | byte equality observed |
| kind.test | 10 | 0.001002s | 0.001025s | 0.000980s | byte equality observed |
| limits.test | 10 | 0.001158s | 0.001147s | 0.001137s | byte equality observed |
| memory_resource.test | 10 | 0.000984s | 0.000992s | 0.000983s | byte equality observed |
| monotonic_resource.test | 10 | 0.001435s | 0.001323s | 0.001371s | byte equality observed |
| natvis.test | 10 | 0.001015s | 0.000999s | 0.000996s | byte equality observed |
| no_exceptions.test | 10 | 0.001002s | 0.000986s | 0.000998s | byte equality observed |
| null_resource.test | 10 | 0.001022s | 0.001009s | 0.001003s | byte equality observed |
| object.test | 6 | 0.003763s | 0.003154s | 0.003733s | native test oracle; output varies |
| parse.test | 10 | 0.001394s | 0.001381s | 0.001410s | byte equality observed |
| parse_into.test | 7 | 0.002268s | 0.002200s | 0.002134s | native test oracle; output varies |
| parser.test | 10 | 0.001094s | 0.001105s | 0.001107s | byte equality observed |
| pilfer.test | 10 | 0.000959s | 0.000977s | 0.000954s | byte equality observed |
| pointer.test | 10 | 0.001155s | 0.001158s | 0.001137s | byte equality observed |
| result_for.test | 10 | 0.000969s | 0.000986s | 0.000964s | byte equality observed |
| serialize.test | 10 | 0.001026s | 0.001041s | 0.000994s | byte equality observed |
| serializer.test | 10 | 0.001617s | 0.001656s | 0.001602s | byte equality observed |
| snippets.test | 10 | 0.001174s | 0.001171s | 0.001131s | byte equality observed |
| static_resource.test | 10 | 0.001047s | 0.001052s | 0.001024s | native test oracle; output varies |
| storage_ptr.test | 10 | 0.001029s | 0.001027s | 0.000978s | byte equality observed |
| stream_parser.test | 1 | 0.049753s | 0.064766s | 0.046239s | native test oracle; output varies |
| string.test | 10 | 0.001650s | 0.001534s | 0.001614s | native test oracle; output varies |
| string_view.test | 10 | 0.000972s | 0.000969s | 0.000954s | byte equality observed |
| utf8.test | 10 | 0.000984s | 0.000962s | 0.000964s | byte equality observed |
| value.test | 7 | 0.002050s | 0.001934s | 0.002357s | native test oracle; output varies |
| value_from.test | 10 | 0.001141s | 0.001124s | 0.001118s | byte equality observed |
| value_ref.test | 10 | 0.001025s | 0.001028s | 0.001022s | byte equality observed |
| value_stack.test | 10 | 0.001012s | 0.001097s | 0.001001s | byte equality observed |
| value_to.test | 10 | 0.001712s | 0.001763s | 0.001746s | native test oracle; output varies |
| visit.test | 10 | 0.001003s | 0.001008s | 0.001017s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
