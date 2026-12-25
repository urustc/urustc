# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.157163 | 6.256159 | 5.446514 | 0.002980 | 0.002805 | 0.002880 |
| basic_parser.test | RUN | 8.028109 | 152.966004 | 90.059740 | 0.584866 | 0.242121 | 0.558936 |
| conversion.test | RUN | 0.785674 | 2.381930 | 2.744539 | 0.001638 | 0.001730 | 0.001882 |
| doc_background.test | RUN | 0.796837 | 2.335374 | 2.711724 | 0.001776 | 0.001676 | 0.001668 |
| doc_forward_conversion.test | RUN | 0.843095 | 2.692655 | 3.058608 | 0.001781 | 0.001766 | 0.001760 |
| doc_parsing.test | RUN | 0.845069 | 2.556929 | 2.772416 | 0.001707 | 0.001585 | 0.001697 |
| doc_quick_look.test | RUN | 1.097736 | 3.114861 | 3.762798 | 0.001732 | 0.001708 | 0.001698 |
| doc_serializing.test | RUN | 0.756087 | 2.292399 | 2.567068 | 0.001723 | 0.001681 | 0.001544 |
| doc_storage_ptr.test | RUN | 0.765723 | 2.266376 | 2.602567 | 0.001595 | 0.001717 | 0.001698 |
| doc_uses_allocator.test | RUN | 0.770484 | 2.294285 | 2.571724 | 0.001748 | 0.001674 | 0.001676 |
| doc_using_numbers.test | RUN | 0.844737 | 2.284050 | 2.845658 | 0.001598 | 0.001742 | 0.001625 |
| double.test | RUN | 0.896570 | 3.898133 | 3.463907 | 1.912522 | 1.711662 | 1.897604 |
| error.test | RUN | 0.649007 | 2.253830 | 2.157391 | 0.001866 | 0.001248 | 0.001564 |
| fwd.test | RUN | 0.756392 | 2.338894 | 2.581150 | 0.001650 | 0.001704 | 0.001648 |
| json.test | RUN | 0.811151 | 2.698820 | 3.054211 | 0.001906 | 0.001802 | 0.001747 |
| kind.test | RUN | 0.618068 | 2.015542 | 2.120557 | 0.001701 | 0.001792 | 0.001669 |
| memory_resource.test | RUN | 0.854297 | 2.679054 | 2.817713 | 0.001663 | 0.001693 | 0.001668 |
| monotonic_resource.test | RUN | 0.783268 | 2.574310 | 2.629324 | 0.002922 | 0.002636 | 0.002593 |
| natvis.test | RUN | 0.773679 | 2.422092 | 2.610471 | 0.001649 | 0.001711 | 0.001636 |
| null_resource.test | RUN | 0.612019 | 2.109761 | 2.175901 | 0.001798 | 0.001838 | 0.001704 |
| object.test | RUN | 1.348197 | 7.428164 | 6.531149 | 0.008613 | 0.007035 | 0.006672 |
| parse.test | RUN | 0.859315 | 3.686930 | 3.104234 | 0.002650 | 0.002574 | 0.002285 |
| parser.test | RUN | 0.809947 | 3.167896 | 2.785468 | 0.001968 | 0.001884 | 0.001780 |
| pilfer.test | RUN | 0.433521 | 1.418285 | 1.234184 | 0.001768 | 0.001731 | 0.001637 |
| pointer.test | RUN | 0.961116 | 4.300204 | 3.593752 | 0.002064 | 0.002060 | 0.002126 |
| result_for.test | RUN | 0.784188 | 2.559583 | 2.841908 | 0.001603 | 0.001733 | 0.001584 |
| serialize.test | RUN | 0.785971 | 2.659195 | 2.668697 | 0.001770 | 0.001866 | 0.001708 |
| serializer.test | RUN | 1.307188 | 7.631529 | 6.371454 | 0.003022 | 0.003081 | 0.002915 |
| snippets.test | RUN | 2.094301 | 10.454137 | 8.847365 | 0.001959 | 0.002088 | 0.001876 |
| static_resource.test | RUN | 0.762021 | 2.347818 | 2.597304 | 0.001836 | 0.001848 | 0.001740 |
| storage_ptr.test | RUN | 0.798265 | 2.474533 | 2.778966 | 0.001666 | 0.001856 | 0.001772 |
| stream_parser.test | RUN | 0.994224 | 5.007560 | 4.084178 | 0.139749 | 0.136358 | 0.109819 |
| string.test | RUN | 1.843945 | 11.503721 | 9.513483 | 0.003018 | 0.002609 | 0.002827 |
| string_view.test | RUN | 0.471069 | 1.634203 | 1.425050 | 0.001620 | 0.001814 | 0.001504 |
| value.test | RUN | 1.688553 | 12.130332 | 8.220053 | 0.003750 | 0.003704 | 0.004650 |
| value_from.test | RUN | 1.604610 | 7.619677 | 6.578030 | 0.002084 | 0.001986 | 0.001926 |
| value_stack.test | RUN | 0.754989 | 2.378388 | 2.499229 | 0.001828 | 0.001715 | 0.001661 |
| value_to.test | RUN | 3.718486 | 22.876126 | 17.868824 | 0.003362 | 0.003525 | 0.002727 |
| value_ref.test | RUN | 0.881614 | 3.299898 | 3.271337 | 0.001772 | 0.001746 | 0.001747 |
| utf8.test | RUN | 0.646756 | 2.103706 | 2.128955 | 0.001676 | 0.001743 | 0.001632 |
| visit.test | RUN | 0.875277 | 3.308252 | 3.008584 | 0.001773 | 0.001702 | 0.001690 |
| d2s_intrinsics_test.test | RUN | 0.637507 | 1.905102 | 2.094291 | 0.001684 | 0.001674 | 0.001571 |
| d2s_table_test.test | RUN | 0.654730 | 2.142031 | 2.170312 | 0.001801 | 0.001810 | 0.001630 |
| d2s_test.test | RUN | 0.696492 | 2.793927 | 2.597931 | 0.001802 | 0.002006 | 0.001768 |
| parse_into.test | RUN | 24.760801 | 178.493944 | 109.973522 | 0.002973 | 0.002788 | 0.002749 |
| limits.test | RUN | 2.732956 | 16.225301 | 11.325449 | 0.002080 | 0.002100 | 0.001977 |
| header_only.test | RUN | 1.804039 | 12.724942 | 8.556829 | 0.001682 | 0.001695 | 0.001555 |
| no_exceptions.test | RUN | 2.676797 | 14.651721 | 11.076240 | 0.001770 | 0.001828 | 0.001760 |
| intrusive_macros.test | RUN | 2.160227 | 13.316218 | 9.254903 | 0.001780 | 0.001684 | 0.001701 |
| _gdb-printers.test | RUN | 0.353964 | 1.009322 | 1.238063 | 0.215268 | 0.288088 | 0.233655 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.937× | 0.935×, 0.938× | 1.002× |
| clang | 1.138× | 1.139×, 1.136× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001698s | 0.001508s | 0.001643s | native test oracle; output varies |
| basic_parser.test | 1 | 0.337203s | 0.259273s | 0.572325s | native test oracle; output varies |
| conversion.test | 10 | 0.000893s | 0.000915s | 0.000922s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000898s | 0.000918s | 0.000938s | byte equality observed |
| d2s_table_test.test | 10 | 0.000920s | 0.000951s | 0.000962s | byte equality observed |
| d2s_test.test | 10 | 0.000983s | 0.000988s | 0.000982s | byte equality observed |
| doc_background.test | 10 | 0.000929s | 0.000932s | 0.000933s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000968s | 0.000968s | 0.000983s | byte equality observed |
| doc_parsing.test | 10 | 0.000973s | 0.000983s | 0.001007s | byte equality observed |
| doc_quick_look.test | 10 | 0.000939s | 0.000950s | 0.000949s | byte equality observed |
| doc_serializing.test | 10 | 0.000946s | 0.000969s | 0.000938s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000957s | 0.000946s | 0.000949s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000953s | 0.000920s | 0.000975s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000957s | 0.000941s | 0.000959s | byte equality observed |
| double.test | 1 | 1.181949s | 1.136359s | 1.179532s | native test oracle; output varies |
| error.test | 10 | 0.001005s | 0.001025s | 0.001006s | byte equality observed |
| fwd.test | 10 | 0.000922s | 0.000941s | 0.000916s | byte equality observed |
| header_only.test | 10 | 0.000921s | 0.000925s | 0.000891s | byte equality observed |
| intrusive_macros.test | 10 | 0.000960s | 0.000974s | 0.000942s | byte equality observed |
| json.test | 10 | 0.000909s | 0.000957s | 0.000961s | byte equality observed |
| kind.test | 10 | 0.000933s | 0.000989s | 0.000944s | byte equality observed |
| limits.test | 10 | 0.001126s | 0.001145s | 0.001106s | byte equality observed |
| memory_resource.test | 10 | 0.000928s | 0.000973s | 0.000977s | byte equality observed |
| monotonic_resource.test | 10 | 0.001645s | 0.001576s | 0.001580s | native test oracle; output varies |
| natvis.test | 10 | 0.000954s | 0.000988s | 0.000947s | byte equality observed |
| no_exceptions.test | 10 | 0.000940s | 0.000965s | 0.000933s | byte equality observed |
| null_resource.test | 10 | 0.000968s | 0.000993s | 0.000957s | byte equality observed |
| object.test | 4 | 0.004431s | 0.003674s | 0.004458s | native test oracle; output varies |
| parse.test | 10 | 0.001398s | 0.001424s | 0.001371s | byte equality observed |
| parse_into.test | 8 | 0.002203s | 0.002168s | 0.002055s | native test oracle; output varies |
| parser.test | 10 | 0.001089s | 0.001074s | 0.001088s | byte equality observed |
| pilfer.test | 10 | 0.000919s | 0.000948s | 0.000934s | byte equality observed |
| pointer.test | 10 | 0.001120s | 0.001122s | 0.001125s | byte equality observed |
| result_for.test | 10 | 0.000917s | 0.000948s | 0.000931s | byte equality observed |
| serialize.test | 10 | 0.000957s | 0.000999s | 0.000974s | byte equality observed |
| serializer.test | 10 | 0.001742s | 0.001723s | 0.001706s | native test oracle; output varies |
| snippets.test | 10 | 0.001117s | 0.001120s | 0.001121s | byte equality observed |
| static_resource.test | 10 | 0.001003s | 0.001028s | 0.001008s | byte equality observed |
| storage_ptr.test | 10 | 0.000972s | 0.000995s | 0.000989s | byte equality observed |
| stream_parser.test | 1 | 0.067275s | 0.075481s | 0.058163s | native test oracle; output varies |
| string.test | 9 | 0.001712s | 0.001544s | 0.001708s | native test oracle; output varies |
| string_view.test | 10 | 0.000930s | 0.000942s | 0.000941s | byte equality observed |
| utf8.test | 10 | 0.000933s | 0.000937s | 0.000945s | byte equality observed |
| value.test | 7 | 0.002212s | 0.002115s | 0.002593s | native test oracle; output varies |
| value_from.test | 10 | 0.001133s | 0.001093s | 0.001123s | byte equality observed |
| value_ref.test | 10 | 0.001002s | 0.000969s | 0.000997s | byte equality observed |
| value_stack.test | 10 | 0.000980s | 0.000935s | 0.000978s | byte equality observed |
| value_to.test | 7 | 0.001819s | 0.001804s | 0.001822s | native test oracle; output varies |
| visit.test | 10 | 0.000978s | 0.000945s | 0.000994s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
