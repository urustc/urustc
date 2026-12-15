# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.904886 | 4.747846 | 4.466839 | 0.002529 | 0.002477 | 0.002719 |
| basic_parser.test | RUN | 4.887822 | 113.773481 | 69.898716 | 0.540104 | 0.197209 | 0.693762 |
| conversion.test | RUN | 0.673274 | 1.821777 | 2.251330 | 0.001697 | 0.001790 | 0.001670 |
| doc_background.test | RUN | 0.671712 | 1.784342 | 2.266035 | 0.001778 | 0.001732 | 0.001728 |
| doc_forward_conversion.test | RUN | 0.689848 | 2.123968 | 2.563804 | 0.001616 | 0.001956 | 0.001795 |
| doc_parsing.test | RUN | 0.687580 | 1.890477 | 2.400581 | 0.001948 | 0.001799 | 0.001789 |
| doc_quick_look.test | RUN | 0.878647 | 2.354345 | 3.199055 | 0.001826 | 0.001717 | 0.001723 |
| doc_serializing.test | RUN | 0.618591 | 1.738104 | 2.172772 | 0.001790 | 0.001576 | 0.001532 |
| doc_storage_ptr.test | RUN | 0.629275 | 1.811177 | 2.195123 | 0.001605 | 0.001780 | 0.001758 |
| doc_uses_allocator.test | RUN | 0.637998 | 1.679536 | 2.151621 | 0.001840 | 0.001778 | 0.001716 |
| doc_using_numbers.test | RUN | 0.695866 | 1.844676 | 2.435510 | 0.001635 | 0.001698 | 0.001813 |
| double.test | RUN | 0.735639 | 3.020693 | 2.775544 | 1.294184 | 1.338911 | 1.322890 |
| error.test | RUN | 0.533957 | 1.678441 | 1.881591 | 0.001740 | 0.001840 | 0.001675 |
| fwd.test | RUN | 0.629839 | 1.673200 | 2.368086 | 0.001694 | 0.001655 | 0.001680 |
| json.test | RUN | 0.663043 | 1.972661 | 2.541685 | 0.001674 | 0.001916 | 0.001819 |
| kind.test | RUN | 0.496828 | 1.512488 | 1.681819 | 0.001789 | 0.001797 | 0.001649 |
| memory_resource.test | RUN | 0.695010 | 2.012876 | 2.330203 | 0.001750 | 0.001896 | 0.001660 |
| monotonic_resource.test | RUN | 0.630354 | 1.984953 | 2.203700 | 0.002565 | 0.002382 | 0.002433 |
| natvis.test | RUN | 0.650839 | 1.839156 | 2.099565 | 0.001841 | 0.001793 | 0.001704 |
| null_resource.test | RUN | 0.522692 | 1.617369 | 1.837365 | 0.001855 | 0.001968 | 0.001963 |
| object.test | RUN | 1.049131 | 5.577239 | 4.811444 | 0.006627 | 0.005556 | 0.006093 |
| parse.test | RUN | 0.698880 | 2.796708 | 2.669983 | 0.002384 | 0.002515 | 0.002457 |
| parser.test | RUN | 0.681037 | 2.417025 | 2.477154 | 0.002002 | 0.002136 | 0.002032 |
| pilfer.test | RUN | 0.353749 | 1.066069 | 1.211400 | 0.001717 | 0.001824 | 0.001510 |
| pointer.test | RUN | 0.768797 | 3.266222 | 3.029476 | 0.002095 | 0.001989 | 0.002053 |
| result_for.test | RUN | 0.654536 | 1.971887 | 2.212295 | 0.001686 | 0.001840 | 0.001648 |
| serialize.test | RUN | 0.652195 | 2.018012 | 2.320490 | 0.001899 | 0.002006 | 0.001663 |
| serializer.test | RUN | 1.012687 | 5.828111 | 5.320791 | 0.002685 | 0.002980 | 0.002584 |
| snippets.test | RUN | 1.558392 | 7.615920 | 6.934616 | 0.002076 | 0.001951 | 0.001950 |
| static_resource.test | RUN | 0.638716 | 1.824620 | 1.967786 | 0.001890 | 0.002066 | 0.001872 |
| storage_ptr.test | RUN | 0.660898 | 1.982123 | 2.363262 | 0.001904 | 0.002044 | 0.001950 |
| stream_parser.test | RUN | 0.775441 | 3.598865 | 3.414659 | 0.092171 | 0.122687 | 0.091994 |
| string.test | RUN | 1.373227 | 8.416363 | 7.649219 | 0.003068 | 0.002752 | 0.002811 |
| string_view.test | RUN | 0.380376 | 1.119895 | 1.178878 | 0.001810 | 0.001848 | 0.001654 |
| value.test | RUN | 1.292578 | 9.053811 | 6.613971 | 0.003682 | 0.003381 | 0.003538 |
| value_from.test | RUN | 1.247039 | 5.530738 | 5.401543 | 0.001826 | 0.002186 | 0.002026 |
| value_stack.test | RUN | 0.633067 | 1.727156 | 2.061639 | 0.001932 | 0.001922 | 0.001648 |
| value_to.test | RUN | 2.759553 | 16.942566 | 15.020783 | 0.003126 | 0.003044 | 0.002974 |
| value_ref.test | RUN | 0.732678 | 2.500251 | 2.578890 | 0.001856 | 0.001897 | 0.001875 |
| utf8.test | RUN | 0.522253 | 1.652117 | 1.853734 | 0.001777 | 0.001858 | 0.001798 |
| visit.test | RUN | 0.727744 | 2.584593 | 2.508596 | 0.001758 | 0.001760 | 0.001762 |
| d2s_intrinsics_test.test | RUN | 0.528868 | 1.436920 | 1.731820 | 0.001849 | 0.001847 | 0.001609 |
| d2s_table_test.test | RUN | 0.544281 | 1.665023 | 1.684747 | 0.001935 | 0.001792 | 0.001642 |
| d2s_test.test | RUN | 0.560908 | 2.080724 | 2.040295 | 0.001909 | 0.001986 | 0.001814 |
| parse_into.test | RUN | 16.838002 | 144.775192 | 88.869465 | 0.002992 | 0.002913 | 0.002736 |
| limits.test | RUN | 2.091960 | 12.776843 | 8.908903 | 0.001960 | 0.001943 | 0.001892 |
| header_only.test | RUN | 1.327013 | 9.180855 | 7.119417 | 0.001761 | 0.001643 | 0.001523 |
| no_exceptions.test | RUN | 2.081576 | 10.439711 | 8.032881 | 0.001798 | 0.001906 | 0.001734 |
| intrusive_macros.test | RUN | 1.630594 | 10.079382 | 8.091860 | 0.001848 | 0.001772 | 0.001613 |
| _gdb-printers.test | RUN | 0.306876 | 0.717974 | 0.975542 | 0.185805 | 0.283682 | 0.203020 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.867× | 0.882×, 0.852× | 0.967× |
| clang | 1.066× | 1.075×, 1.057× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001630s | 0.001473s | 0.001592s | byte equality observed |
| basic_parser.test | 1 | 0.358272s | 0.210785s | 0.445175s | native test oracle; output varies |
| conversion.test | 10 | 0.000953s | 0.000956s | 0.000962s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000966s | 0.000945s | 0.000952s | byte equality observed |
| d2s_table_test.test | 10 | 0.000985s | 0.000960s | 0.000999s | byte equality observed |
| d2s_test.test | 10 | 0.001037s | 0.001015s | 0.001034s | byte equality observed |
| doc_background.test | 10 | 0.000989s | 0.000965s | 0.000960s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001014s | 0.001000s | 0.001011s | byte equality observed |
| doc_parsing.test | 10 | 0.001026s | 0.000998s | 0.001016s | byte equality observed |
| doc_quick_look.test | 10 | 0.001020s | 0.000984s | 0.001001s | byte equality observed |
| doc_serializing.test | 10 | 0.001007s | 0.000957s | 0.000972s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001004s | 0.000999s | 0.000986s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000999s | 0.000962s | 0.000967s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000995s | 0.000966s | 0.000963s | byte equality observed |
| double.test | 1 | 0.868106s | 0.832294s | 0.872050s | native test oracle; output varies |
| error.test | 10 | 0.001042s | 0.000993s | 0.001087s | byte equality observed |
| fwd.test | 10 | 0.000958s | 0.000938s | 0.000971s | byte equality observed |
| header_only.test | 10 | 0.000953s | 0.000920s | 0.000946s | byte equality observed |
| intrusive_macros.test | 10 | 0.001011s | 0.000984s | 0.001010s | byte equality observed |
| json.test | 10 | 0.000974s | 0.000960s | 0.000984s | byte equality observed |
| kind.test | 10 | 0.000996s | 0.000978s | 0.001018s | byte equality observed |
| limits.test | 10 | 0.001162s | 0.001129s | 0.001151s | byte equality observed |
| memory_resource.test | 10 | 0.001006s | 0.000962s | 0.000991s | byte equality observed |
| monotonic_resource.test | 10 | 0.001441s | 0.001285s | 0.001414s | byte equality observed |
| natvis.test | 10 | 0.001010s | 0.000982s | 0.001020s | byte equality observed |
| no_exceptions.test | 10 | 0.000989s | 0.000971s | 0.001006s | byte equality observed |
| null_resource.test | 10 | 0.001030s | 0.001016s | 0.001043s | byte equality observed |
| object.test | 5 | 0.003822s | 0.003166s | 0.003762s | native test oracle; output varies |
| parse.test | 10 | 0.001388s | 0.001376s | 0.001440s | byte equality observed |
| parse_into.test | 7 | 0.002248s | 0.002158s | 0.002117s | native test oracle; output varies |
| parser.test | 10 | 0.001118s | 0.001096s | 0.001118s | byte equality observed |
| pilfer.test | 10 | 0.000955s | 0.000982s | 0.000972s | byte equality observed |
| pointer.test | 10 | 0.001138s | 0.001149s | 0.001160s | byte equality observed |
| result_for.test | 10 | 0.000953s | 0.000971s | 0.000969s | byte equality observed |
| serialize.test | 10 | 0.000995s | 0.001058s | 0.001013s | byte equality observed |
| serializer.test | 10 | 0.001612s | 0.001623s | 0.001626s | byte equality observed |
| snippets.test | 10 | 0.001167s | 0.001157s | 0.001128s | byte equality observed |
| static_resource.test | 10 | 0.001028s | 0.001052s | 0.001013s | byte equality observed |
| storage_ptr.test | 10 | 0.001006s | 0.001017s | 0.000995s | byte equality observed |
| stream_parser.test | 1 | 0.050167s | 0.064850s | 0.046356s | native test oracle; output varies |
| string.test | 10 | 0.001609s | 0.001444s | 0.001601s | byte equality observed |
| string_view.test | 10 | 0.000959s | 0.000966s | 0.000932s | byte equality observed |
| utf8.test | 10 | 0.000959s | 0.000997s | 0.000929s | byte equality observed |
| value.test | 8 | 0.002039s | 0.001879s | 0.002418s | native test oracle; output varies |
| value_from.test | 10 | 0.001134s | 0.001128s | 0.001117s | byte equality observed |
| value_ref.test | 10 | 0.001023s | 0.001027s | 0.001039s | byte equality observed |
| value_stack.test | 10 | 0.001007s | 0.000992s | 0.001016s | byte equality observed |
| value_to.test | 10 | 0.001734s | 0.001766s | 0.001736s | native test oracle; output varies |
| visit.test | 10 | 0.001004s | 0.001007s | 0.001018s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
